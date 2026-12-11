// Snapshot only front-to-back geometry. Pixels always come from the frozen display,
// never from an app's private/off-screen window surface.
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
pub struct Bounds { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }

#[derive(Serialize)]
pub struct Snapshot { pub display: Bounds, windows: Vec<Bounds>, pointer: Option<[f64; 2]> }

impl Snapshot {
    // Only send the intersection with this monitor; neither titles nor PIDs leave native code.
    fn push(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let d = self.display;
        let (left, top) = (x.max(d.x), y.max(d.y));
        let (right, bottom) = ((x + w).min(d.x + d.w), (y + h).min(d.y + d.h));
        if right - left >= 4.0 && bottom - top >= 4.0 {
            self.windows.push(Bounds { x: left, y: top, w: right - left, h: bottom - top });
        }
    }
}

pub fn collect(display: Bounds, _overlay_id: usize) -> Snapshot {
    let mut snapshot = Snapshot { display, windows: Vec::new(), pointer: None };
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn capture_window_rects(excluded: u32, context: *mut std::ffi::c_void,
                visit: unsafe extern "C" fn(*mut std::ffi::c_void, f64, f64, f64, f64));
        }
        unsafe extern "C" fn visit(ctx: *mut std::ffi::c_void, x: f64, y: f64, w: f64, h: f64) {
            (*ctx.cast::<Snapshot>()).push(x, y, w, h);
        }
        unsafe { capture_window_rects(_overlay_id as u32, (&mut snapshot as *mut Snapshot).cast(), visit); }
        use core_graphics::{event::CGEvent, event_source::{CGEventSource, CGEventSourceStateID}};
        snapshot.pointer = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
            .and_then(CGEvent::new).ok().map(|e| { let p = e.location(); [p.x, p.y] });
    }
    #[cfg(windows)]
    windows::collect(&mut snapshot, _overlay_id);
    snapshot
}

// Called on the app's main thread once, so the picker never selects its own overlay.
pub fn overlay_id(_window: &tauri::WebviewWindow) -> usize {
    #[cfg(target_os = "macos")]
    if let Ok(ptr) = _window.ns_window() {
        let id: isize = unsafe { objc2::msg_send![ptr.cast::<objc2::runtime::AnyObject>(), windowNumber] };
        return id as usize;
    }
    #[cfg(windows)]
    if let Ok(hwnd) = _window.hwnd() { return hwnd.0 as usize; }
    0
}

#[cfg(windows)]
mod windows {
    use super::Snapshot;
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM, POINT, RECT},
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
        UI::WindowsAndMessaging::{EnumWindows, GetClassNameW, GetCursorPos, GetDesktopWindow,
            GetShellWindow, GetWindowRect, IsIconic, IsWindowVisible},
    };

    struct Visit<'a> { snapshot: &'a mut Snapshot, overlay: HWND }

    // EnumWindows delivers the desktop's top-level HWNDs in stacking order.
    unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> i32 {
        let v = &mut *(data as *mut Visit<'_>);
        if hwnd == v.overlay || hwnd == GetShellWindow() || hwnd == GetDesktopWindow()
            || IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 { return 1; }
        let mut cloaked = 0u32;
        if DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, (&mut cloaked as *mut u32).cast(), 4) >= 0
            && cloaked != 0 { return 1; }
        let mut class = [0u16; 64];
        let len = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32).max(0) as usize;
        if ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd", "tooltips_class32"]
            .iter().any(|name| class[..len].iter().copied().eq(name.encode_utf16())) { return 1; }

        // Unlike GetWindowRect, the DWM frame excludes invisible resize borders.
        let mut r: RECT = std::mem::zeroed();
        if DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&mut r as *mut RECT).cast(), std::mem::size_of::<RECT>() as u32) < 0
            && GetWindowRect(hwnd, &mut r) == 0 { return 1; }
        v.snapshot.push(r.left.into(), r.top.into(), f64::from(r.right) - f64::from(r.left),
            f64::from(r.bottom) - f64::from(r.top));
        1
    }

    pub(super) fn collect(snapshot: &mut Snapshot, overlay_id: usize) {
        let mut ctx = Visit { snapshot, overlay: overlay_id as HWND };
        unsafe {
            EnumWindows(Some(visit), (&mut ctx as *mut Visit<'_>) as LPARAM);
            let mut p: POINT = std::mem::zeroed();
            if GetCursorPos(&mut p) != 0 { ctx.snapshot.pointer = Some([p.x.into(), p.y.into()]); }
        }
    }
}
