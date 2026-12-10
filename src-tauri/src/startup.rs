// Login registration is an OS preference. Never recreate it from preferences.json on launch.
use serde::Serialize;
use tauri::AppHandle;

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status { Off, On, NeedsApproval, Unavailable }

impl Status {
    pub fn registered(self) -> bool { matches!(self, Self::On | Self::NeedsApproval) }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    extern "C" {
        fn capture_login_status() -> i32;
        fn capture_set_login(enabled: bool) -> bool;
    }
    pub fn status(_: &AppHandle) -> Status {
        match unsafe { capture_login_status() } {
            0 | 3 => Status::Off, // NotFound is also normal before first registration.
            1 => Status::On,
            2 => Status::NeedsApproval,
            _ => Status::Unavailable,
        }
    }
    pub fn set(app: &AppHandle, enabled: bool) -> Result<(), ()> {
        let before = status(app);
        if before == Status::Unavailable { return Err(()); }
        if before.registered() == enabled { return Ok(()); }
        let ok = unsafe { capture_set_login(enabled) };
        let after = status(app);
        if (ok || after == Status::NeedsApproval) && after != Status::Unavailable && after.registered() == enabled {
            Ok(())
        } else { Err(()) }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{
        ffi::{c_void, OsStr, OsString},
        io,
        os::windows::{ffi::{OsStrExt, OsStringExt}, io::FromRawHandle},
        ptr::{null, null_mut},
    };

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    const NAME: &str = "EquinoxCaptureManaged";
    const HKCU: *mut c_void = 0x8000_0001u32 as i32 as isize as *mut c_void;
    const RRF_RT_REG_SZ: u32 = 2;
    const RRF_RT_REG_BINARY: u32 = 8;
    const REG_SZ: u32 = 1;
    const ERROR_FILE_NOT_FOUND: i32 = 2;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegGetValueW(key: *mut c_void, subkey: *const u16, name: *const u16, flags: u32,
            kind: *mut u32, data: *mut c_void, size: *mut u32) -> i32;
        fn RegSetKeyValueW(key: *mut c_void, subkey: *const u16, name: *const u16, kind: u32,
            data: *const c_void, size: u32) -> i32;
        fn RegDeleteKeyValueW(key: *mut c_void, subkey: *const u16, name: *const u16) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attrs: *const c_void, initial_owner: i32, name: *const u16) -> *mut c_void;
    }
    fn wide(s: &OsStr) -> Vec<u16> { s.encode_wide().chain(Some(0)).collect() }
    fn text(s: &str) -> Vec<u16> { wide(OsStr::new(s)) }

    // Local namespace isolates interactive sessions; Windows closes the handle on exit/crash.
    pub fn instance() -> Result<std::os::windows::io::OwnedHandle, io::Error> {
        let name = text(r"Local\dev.sametbasbug.equinox-capture.tray");
        let handle = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
        let error = io::Error::last_os_error();
        if handle.is_null() { return Err(error); }
        let handle = unsafe { std::os::windows::io::OwnedHandle::from_raw_handle(handle) };
        if error.raw_os_error() == Some(183) { return Err(io::ErrorKind::AlreadyExists.into()); }
        Ok(handle)
    }

    fn read(key: &str, flags: u32) -> Result<Option<Vec<u8>>, ()> {
        let key = text(key);
        let name = text(NAME);
        let mut size = 0;
        let get = |data: *mut c_void, size: &mut u32| unsafe {
            RegGetValueW(HKCU, key.as_ptr(), name.as_ptr(), flags, null_mut(), data, size)
        };
        match get(null_mut(), &mut size) {
            ERROR_FILE_NOT_FOUND => return Ok(None),
            0 if size <= 65536 => (),
            _ => return Err(()),
        }
        let mut bytes = vec![0u8; size as usize];
        match get(bytes.as_mut_ptr().cast(), &mut size) {
            0 => { bytes.truncate(size as usize); Ok(Some(bytes)) }
            ERROR_FILE_NOT_FOUND => Ok(None),
            _ => Err(()),
        }
    }
    fn command(app: &AppHandle) -> Option<OsString> {
        let exe = crate::uninstall::managed_windows_dir(app)?.join("equinox-capture.exe");
        let mut s = OsString::from("\""); s.push(exe); s.push("\""); Some(s)
    }
    fn state(command: &OsStr) -> Result<Status, ()> {
        let Some(bytes) = read(RUN, RRF_RT_REG_SZ)? else { return Ok(Status::Off) };
        if bytes.len() % 2 != 0 { return Err(()); }
        let chars: Vec<_> = bytes.chunks_exact(2).map(|v| u16::from_le_bytes([v[0],v[1]])).collect();
        let value = OsString::from_wide(chars.strip_suffix(&[0]).unwrap_or(&chars));
        if !value.eq_ignore_ascii_case(command) { return Ok(Status::Unavailable); }
        // Read Explorer's decision, never modify it to override the user's choice.
        if read(APPROVED, RRF_RT_REG_BINARY)?.is_some_and(|v| matches!(v.first(), Some(3 | 7))) {
            return Ok(Status::NeedsApproval);
        }
        Ok(Status::On)
    }
    pub fn status(app: &AppHandle) -> Status {
        let Some(cmd) = command(app) else { return Status::Unavailable };
        state(&cmd).unwrap_or(Status::Unavailable)
    }
    pub fn set(app: &AppHandle, enabled: bool) -> Result<(), ()> {
        let cmd = command(app).ok_or(())?;
        let before = state(&cmd)?;
        if before == Status::Unavailable { return Err(()); }
        if before.registered() == enabled { return Ok(()); }
        let key = text(RUN);
        let name = text(NAME);
        let result = if enabled {
            let cmd = wide(&cmd);
            unsafe { RegSetKeyValueW(HKCU, key.as_ptr(), name.as_ptr(), REG_SZ, cmd.as_ptr().cast(), (cmd.len()*2) as u32) }
        } else {
            unsafe { RegDeleteKeyValueW(HKCU, key.as_ptr(), name.as_ptr()) }
        };
        if result == 0 { Ok(()) } else { Err(()) }
    }
}

#[cfg(windows)]
pub use platform::instance;
#[cfg(not(any(windows, target_os = "macos")))]
mod platform {
    use super::*;
    pub fn status(_: &AppHandle) -> Status { Status::Unavailable }
    pub fn set(_: &AppHandle, _: bool) -> Result<(), ()> { Err(()) }
}
pub use platform::{set, status};
