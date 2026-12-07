// Windows reports the center keypad key as VK_CLEAR when Num Lock is off.
// Add just that alias to the registered shortcut, without a global keyboard hook.
use std::sync::mpsc;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    UI::{
        Input::KeyboardAndMouse::{
            RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
            MOD_WIN, VK_CLEAR,
        },
        Shell::{DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::{WM_HOTKEY, WM_NCDESTROY},
    },
};

const SUBCLASS: usize = 0x4341_5035;
const HOTKEY_BASE: usize = 0x5B00;
const MODIFIER_MASK: usize = 0x0F;
const FULLSCREEN_FLAG: usize = 0x10;

fn alias(shortcut: &Shortcut) -> Option<(usize, u32)> {
    if shortcut.key != Code::Numpad5 {
        return None;
    }
    let mut modifiers = 0;
    for (from, to) in [
        (Modifiers::CONTROL, MOD_CONTROL),
        (Modifiers::ALT, MOD_ALT),
        (Modifiers::SHIFT, MOD_SHIFT),
        (Modifiers::SUPER | Modifiers::META, MOD_WIN),
    ] {
        if shortcut.mods.intersects(from) {
            modifiers |= to;
        }
    }
    Some((HOTKEY_BASE | modifiers as usize, modifiers))
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    subclass: usize,
    data: usize,
) -> LRESULT {
    if message == WM_HOTKEY
        && (HOTKEY_BASE..=HOTKEY_BASE + (MODIFIER_MASK | FULLSCREEN_FLAG)).contains(&wparam)
        && (lparam as usize >> 16) & 0xFFFF == VK_CLEAR as usize
    {
        // SetWindowSubclass owns this Box until it sees WM_NCDESTROY.
        let app = &*(data as *const AppHandle);
        crate::activate_shortcut(app, wparam & FULLSCREEN_FLAG != 0);
        return 0;
    }
    if message == WM_NCDESTROY {
        for id in HOTKEY_BASE..=HOTKEY_BASE + (MODIFIER_MASK | FULLSCREEN_FLAG) {
            UnregisterHotKey(hwnd, id as i32);
        }
        RemoveWindowSubclass(hwnd, Some(window_proc), subclass);
        drop(Box::from_raw(data as *mut AppHandle));
    }
    DefSubclassProc(hwnd, message, wparam, lparam)
}

pub fn set_alias(app: &AppHandle, shortcut: &Shortcut, register: bool, fullscreen: bool) -> Result<(), String> {
    let Some((id, modifiers)) = alias(shortcut) else {
        return Ok(());
    };
    let id = id | if fullscreen { FULLSCREEN_FLAG } else { 0 };
    let (tx, rx) = mpsc::sync_channel(1);
    let handle = app.clone();
    app.run_on_main_thread(move || {
        // The runtime HWND is exclusively used on its owner's UI thread.
        let result = (|| {
            let window = handle.get_webview_window("capture").ok_or("Yakalama penceresi bulunamadı.")?;
            let hwnd = window.hwnd().map_err(|err| err.to_string())?.0;
            unsafe {
                if register {
                    let mut data = 0;
                    if GetWindowSubclass(hwnd, Some(window_proc), SUBCLASS, &mut data) == 0 {
                        let ptr = Box::into_raw(Box::new(handle.clone()));
                        if SetWindowSubclass(hwnd, Some(window_proc), SUBCLASS, ptr as usize) == 0 {
                            drop(Box::from_raw(ptr));
                            return Err("Windows kısayol dinleyicisi başlatılamadı.".into());
                        }
                    }
                    if RegisterHotKey(hwnd, id as i32, modifiers | MOD_NOREPEAT, VK_CLEAR as u32) == 0 {
                        return Err(format!("Num Lock kapalı eşlemesi kaydedilemedi: {}", std::io::Error::last_os_error()));
                    }
                } else if UnregisterHotKey(hwnd, id as i32) == 0 {
                    return Err(format!("Num Lock kapalı eşlemesi kaldırılamadı: {}", std::io::Error::last_os_error()));
                }
            }
            Ok(())
        })();
        let _ = tx.send(result);
    }).map_err(|err| err.to_string())?;
    rx.recv().map_err(|err| err.to_string())?
}

#[cfg(debug_assertions)]
pub fn verify_alias_is_reserved() -> Result<(), String> {
    use windows_sys::Win32::Foundation::ERROR_HOTKEY_ALREADY_REGISTERED;
    const PROBE_ID: i32 = 0x5C00;
    let thread = std::ptr::null_mut();
    unsafe {
        if RegisterHotKey(thread, PROBE_ID, MOD_NOREPEAT, VK_CLEAR as u32) != 0 {
            UnregisterHotKey(thread, PROBE_ID);
            return Err("Num Lock-off virtual key was not reserved.".into());
        }
    }
    let error = std::io::Error::last_os_error();
    if error.raw_os_error() != Some(ERROR_HOTKEY_ALREADY_REGISTERED as i32) {
        return Err(format!("Could not verify the Num Lock-off reservation: {error}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_only_the_center_key_and_preserves_modifiers() {
        assert_eq!(alias(&"Digit5".parse().unwrap()), None);
        assert_eq!(alias(&"Numpad5".parse().unwrap()), Some((HOTKEY_BASE, 0)));
        let flags = MOD_CONTROL | MOD_ALT;
        assert_eq!(alias(&"Control+Alt+Numpad5".parse().unwrap()), Some((HOTKEY_BASE | flags as usize, flags)));
    }
}
