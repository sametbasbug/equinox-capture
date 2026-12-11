// One lightweight Win32 surface per pin, without a WebView, clipboard or file.
// The window never activates, including during drag/resize.
use super::{InterfaceLanguage, Lease, Region};
use std::{
    cell::Cell,
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::{
        GetLastError, ERROR_CLASS_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
    },
    Graphics::Gdi::*,
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_LBUTTON,
        },
        WindowsAndMessaging::*,
    },
};

pub(super) struct Bitmap {
    pub pixels: Vec<u8>,
    pub width: i32,
    pub height: i32,
    pub _lease: Lease,
}
#[derive(Clone, Copy)]
enum Hit {
    Image,
    Grip,
    Close,
}
#[derive(Clone, Copy)]
struct Drag {
    hit: Hit,
    point: POINT,
    rect: RECT,
}
struct Surface {
    bitmap: Bitmap,
    scale: Cell<f64>,
    hover: Cell<bool>,
    drag: Cell<Option<Drag>>,
}
impl Surface {
    fn px(&self, n: i32) -> i32 {
        (n as f64 * self.scale.get()).round() as i32
    }
    fn hit(&self, b: RECT, p: POINT) -> Hit {
        if p.x >= b.right - self.px(30) && p.y < self.px(30) {
            Hit::Close
        } else if p.x >= b.right - self.px(18) && p.y >= b.bottom - self.px(18) {
            Hit::Grip
        } else {
            Hit::Image
        }
    }
}
// Paint inside the client rectangle without changing the image or hit areas.
unsafe fn paint_frame(dc: HDC, mut b: RECT, thickness: i32) {
    let brush = GetStockObject(DC_BRUSH);
    let previous_color = SetDCBrushColor(dc, 0x1a1a1a);
    for color in [0x1a1a1a, 0xebebeb] {
        SetDCBrushColor(dc, color);
        for _ in 0..thickness {
            FrameRect(dc, &b, brush);
            b.left += 1;
            b.top += 1;
            b.right -= 1;
            b.bottom -= 1;
        }
    }
    SetDCBrushColor(dc, previous_color);
}

unsafe fn paint(hwnd: HWND, s: &Surface) {
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(hwnd, &mut ps);
    if dc.is_null() {
        return;
    }
    let mut b = RECT::default();
    GetClientRect(hwnd, &mut b);
    let bitmap = &s.bitmap;
    let fit = (b.right as f64 / bitmap.width as f64).min(b.bottom as f64 / bitmap.height as f64);
    let (w, h) = (
        (fit * bitmap.width as f64).round() as i32,
        (fit * bitmap.height as f64).round() as i32,
    );
    if w < b.right || h < b.bottom {
        FillRect(dc, &b, GetStockObject(BLACK_BRUSH));
    }
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = bitmap.width;
    info.bmiHeader.biHeight = -bitmap.height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    SetStretchBltMode(dc, HALFTONE);
    SetBrushOrgEx(dc, 0, 0, null_mut());
    StretchDIBits(
        dc,
        (b.right - w) / 2,
        (b.bottom - h) / 2,
        w,
        h,
        0,
        0,
        bitmap.width,
        bitmap.height,
        bitmap.pixels.as_ptr().cast(),
        &info,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
    paint_frame(dc, b, s.px(1).max(1));
    if s.hover.get() || s.drag.get().is_some() {
        let brush = SelectObject(dc, GetStockObject(DC_BRUSH));
        let pen = SelectObject(dc, GetStockObject(DC_PEN));
        SetDCBrushColor(dc, 0x242024);
        SetDCPenColor(dc, 0xcccccc);
        let cx = b.right - s.px(16);
        let cy = s.px(16);
        let radius = s.px(12);
        Ellipse(dc, cx - radius, cy - radius, cx + radius, cy + radius);
        let v = s.px(4);
        SetDCPenColor(dc, 0xffffff);
        MoveToEx(dc, cx - v, cy - v, null_mut());
        LineTo(dc, cx + v + 1, cy + v + 1);
        MoveToEx(dc, cx - v, cy + v, null_mut());
        LineTo(dc, cx + v + 1, cy - v - 1);
        for length in [5, 10] {
            let x = b.right - s.px(3);
            let y = b.bottom - s.px(3);
            let d = s.px(length);
            SetDCPenColor(dc, 0x222222);
            MoveToEx(dc, x - d, y - 1, null_mut());
            LineTo(dc, x, y - d - 1);
            SetDCPenColor(dc, 0xffffff);
            MoveToEx(dc, x - d, y, null_mut());
            LineTo(dc, x, y - d);
        }
        SelectObject(dc, pen);
        SelectObject(dc, brush);
    }
    EndPaint(hwnd, &ps);
}

unsafe fn update_drag(hwnd: HWND, state: &Surface, drag: Drag, p: POINT) {
    if matches!(drag.hit, Hit::Close) {
        return;
    }
    let (dx, dy) = (p.x - drag.point.x, p.y - drag.point.y);
    let (x, y) = (drag.rect.left, drag.rect.top);
    let (ow, oh) = (drag.rect.right - x, drag.rect.bottom - y);
    if matches!(drag.hit, Hit::Grip) {
        let ratio = ow as f64 / oh.max(1) as f64;
        let target = ow as f64
            + if dx.abs() >= dy.abs() {
                dx as f64
            } else {
                dy as f64 * ratio
            };
        let w = target
            .max(state.px(36) as f64)
            .max(state.px(36) as f64 * ratio)
            .round() as i32;
        let h = (w as f64 / ratio).round() as i32;
        SetWindowPos(
            hwnd,
            null_mut(),
            0,
            0,
            w,
            h,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOMOVE,
        );
    } else {
        SetWindowPos(
            hwnd,
            null_mut(),
            x + dx,
            y + dy,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOSIZE,
        );
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_MOUSEACTIVATE {
        return MA_NOACTIVATE as LRESULT;
    }
    let pointer = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Surface;
    if pointer.is_null() {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    if msg == WM_NCDESTROY {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(Box::from_raw(pointer));
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let state = &*pointer;
    let hit_at_cursor = || {
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        ScreenToClient(hwnd, &mut p);
        let mut b = RECT::default();
        GetClientRect(hwnd, &mut b);
        state.hit(b, p)
    };
    match msg {
        WM_PAINT => {
            paint(hwnd, state);
            0
        }
        WM_ERASEBKGND => 1,
        WM_SETCURSOR => {
            let cursor = match hit_at_cursor() {
                Hit::Grip => IDC_SIZENWSE,
                Hit::Close => IDC_HAND,
                Hit::Image => IDC_SIZEALL,
            };
            SetCursor(LoadCursorW(null_mut(), cursor));
            1
        }
        WM_MOUSEMOVE => {
            if let Some(drag) = state.drag.get() {
                let mut p = POINT::default();
                if GetCursorPos(&mut p) != 0 {
                    update_drag(hwnd, state, drag, p);
                }
            }
            if !state.hover.replace(true) {
                let mut tracking = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tracking);
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        // WM_MOUSELEAVE; defined in Win32_UI_Controls, no new dependency needed.
        0x02A3 => {
            state.hover.set(false);
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_LBUTTONDOWN => {
            let hit = hit_at_cursor();
            let mut point = POINT::default();
            let mut rect = RECT::default();
            if GetCursorPos(&mut point) != 0 && GetWindowRect(hwnd, &mut rect) != 0 {
                state.drag.set(Some(Drag { hit, point, rect }));
                // Background windows have limited mouse capture. Poll only during
                // an active pointer gesture, never steal foreground ownership.
                if SetTimer(hwnd, 1, 16, None) == 0 {
                    state.drag.set(None);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(drag) = state.drag.take() {
                let mut p = POINT::default();
                if GetCursorPos(&mut p) != 0 {
                    if matches!(drag.hit, Hit::Close) && matches!(hit_at_cursor(), Hit::Close) {
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    } else {
                        update_drag(hwnd, state, drag, p);
                    }
                }
            }
            KillTimer(hwnd, 1);
            0
        }
        WM_CANCELMODE => {
            state.drag.set(None);
            KillTimer(hwnd, 1);
            0
        }
        WM_TIMER if wp == 1 => {
            let Some(drag) = state.drag.get() else {
                return 0;
            };
            let mut p = POINT::default();
            let have_point = GetCursorPos(&mut p) != 0;
            if GetAsyncKeyState(VK_LBUTTON as i32) >= 0 || !have_point {
                state.drag.set(None);
                KillTimer(hwnd, 1);
                if have_point {
                    if matches!(drag.hit, Hit::Close)
                        && WindowFromPoint(p) == hwnd
                        && matches!(hit_at_cursor(), Hit::Close)
                    {
                        PostMessageW(hwnd, WM_CLOSE, 0, 0);
                    } else {
                        update_drag(hwnd, state, drag, p);
                    }
                }
            } else {
                update_drag(hwnd, state, drag, p);
            }
            0
        }
        WM_DPICHANGED => {
            state.scale.set((wp as u32 & 0xffff) as f64 / 96.);
            let r = &*(lp as *const RECT);
            SetWindowPos(
                hwnd,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOACTIVATE | SWP_NOZORDER,
            );
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub(super) fn show(
    parent: HWND,
    bitmap: Bitmap,
    r: Region,
    language: InterfaceLanguage,
    scale: f64,
) -> bool {
    unsafe {
        let instance = GetWindowLongPtrW(parent, GWLP_HINSTANCE) as _;
        let name = windows_sys::w!("EquinoxCapturePinnedImage");
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: name,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return false;
        }
        let mut area = RECT::default();
        let mut origin = POINT::default();
        if GetClientRect(parent, &mut area) == 0 || ClientToScreen(parent, &mut origin) == 0 {
            return false;
        }
        let size = |f: f64, limit: i32| {
            (f * limit as f64)
                .round()
                .max(36. * scale)
                .min(limit as f64) as i32
        };
        let (w, h) = (size(r.w, area.right), size(r.h, area.bottom));
        let x = origin.x + ((r.x * area.right as f64).round() as i32).min(area.right - w);
        let y = origin.y + ((r.y * area.bottom as f64).round() as i32).min(area.bottom - h);
        let title: Vec<u16> = language
            .label("Sabit görüntü", "Pinned image")
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let hwnd = CreateWindowExW(
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            name,
            title.as_ptr(),
            WS_POPUP,
            x,
            y,
            w,
            h,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if hwnd.is_null() {
            return false;
        }
        let state = Box::new(Surface {
            bitmap,
            scale: Cell::new(scale),
            hover: Cell::new(false),
            drag: Cell::new(None),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);
        if SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        ) == 0
        {
            DestroyWindow(hwnd);
            return false;
        }
        true
    }
}
