use crate::preferences::{ensure_settings, Settings};
use std::path::PathBuf;
use tauri::{AppHandle, Manager, WebviewWindow};

const NOT_MANAGED: &str = "Bu kurulum uygulama içinden kaldırılamıyor.";
const FAILED: &str = "Capture kaldırılamadı.";
const SAVE_FOLDER: &str = "Önce kayıt klasörünü Capture’ın kendi klasörünün dışına taşı.";

fn protect_save_directory(window: &WebviewWindow, roots: &[PathBuf]) -> Result<(), String> {
    let Some(folder) = window.state::<Settings>().preferences().save_directory else {
        return Ok(());
    };
    let real_folder = folder.canonicalize().unwrap_or_else(|_| folder.clone());
    if roots.iter().any(|p| {
        folder.starts_with(p)
            || real_folder.starts_with(p.canonicalize().unwrap_or_else(|_| p.clone()))
    }) {
        return Err(SAVE_FOLDER.into());
    }
    Ok(())
}

#[tauri::command]
pub async fn uninstall_capture(window: WebviewWindow) -> Result<(), String> {
    ensure_settings(&window)?;
    let app = window.app_handle();
    uninstall(&window, app)?;
    app.exit(0);
    Ok(())
}

#[cfg(windows)]
mod windows {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::{
        os::windows::{fs::MetadataExt, process::CommandExt},
        path::Path,
        process::{Child, Command, Stdio},
    };

    const CORE: &str = include_str!("../../scripts/distribution/windows-install-core.ps1");
    const APP_ID: &str = "dev.sametbasbug.equinox-capture";
    const MARKER: &str = ".capture-uninstall-v4";
    const REPARSE: u32 = 0x400;

    pub(crate) fn managed_dir(app: &AppHandle) -> Option<PathBuf> {
        let local = app.path().local_data_dir().ok()?;
        let programs = local.join("Programs");
        let dest = programs.join("Equinox Capture");
        for dir in [&local, &programs, &dest] {
            let info = dir.symlink_metadata().ok()?;
            if !info.is_dir() || info.file_attributes() & REPARSE != 0 {
                return None;
            }
        }
        let marker = dest.join(".capture-managed");
        let info = marker.symlink_metadata().ok()?;
        if !info.is_file() || info.file_attributes() & REPARSE != 0 {
            return None;
        }
        let exe = dest.join("equinox-capture.exe");
        let info = exe.symlink_metadata().ok()?;
        if !info.is_file()
            || info.file_attributes() & REPARSE != 0
            || std::env::current_exe().ok()?.canonicalize().ok()? != exe.canonicalize().ok()?
            || std::fs::read_to_string(marker).ok()?.as_str() != APP_ID
        {
            return None;
        }
        Some(dest)
    }

    pub(super) fn launch(
        script: &str,
        version: Option<&str>,
        install_dir: Option<&Path>,
    ) -> std::io::Result<Child> {
        let system_root = PathBuf::from(std::env::var_os("SystemRoot").ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "SystemRoot unavailable")
        })?);
        let system32 = system_root.join("System32");
        let powershell = system32
            .join("WindowsPowerShell")
            .join("v1.0")
            .join("powershell.exe");
        let encoded = STANDARD.encode(
            script
                .encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<_>>(),
        );
        let mut command = Command::new(powershell);
        command
            .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
            .arg(encoded)
            .current_dir(system32)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(0x0800_0000);
        if let (Some(version), Some(install_dir)) = (version, install_dir) {
            command.env("CAPTURE_REGISTER_VERSION", version);
            command.env("CAPTURE_REGISTER_DIR", install_dir);
        }
        command.spawn()
    }

    pub(super) fn payload() -> Option<String> {
        let mut lines = CORE.lines().skip_while(|line| line.trim() != "@'");
        lines.next()?;
        let script = lines.take_while(|line| line.trim() != "'@").collect::<Vec<_>>().join("\n");
        (!script.is_empty()).then_some(script)
    }

    pub(super) fn refresh(app: &AppHandle) {
        let Some(dest) = managed_dir(app) else { return };
        if std::fs::read_to_string(dest.join(MARKER)).is_ok_and(|m| m == "v4") {
            return;
        }
        let Some((register, _)) = CORE.split_once("\nfunction Install-CaptureArchive") else { return };
        let script = format!(
            "{register}\n$ErrorActionPreference='Stop'; Register-CaptureUninstall -Version $env:CAPTURE_REGISTER_VERSION -dest $env:CAPTURE_REGISTER_DIR"
        );
        let version = app.package_info().version.to_string();
        let _ = std::thread::Builder::new()
            .name("capture-uninstall-registration".into())
            .spawn(move || {
                if let Ok(mut child) = launch(&script, Some(&version), Some(&dest)) {
                    let _ = child.wait();
                }
            });
    }
}

#[cfg(windows)]
pub(crate) use windows::managed_dir as managed_windows_dir;

#[cfg(windows)]
pub fn refresh_windows_entry(app: &AppHandle) {
    windows::refresh(app);
}

#[cfg(windows)]
fn uninstall(window: &WebviewWindow, app: &AppHandle) -> Result<(), String> {
    let dest = windows::managed_dir(app).ok_or(NOT_MANAGED)?;
    let mut roots = vec![dest];
    roots.extend(app.path().app_config_dir());
    roots.extend(app.path().app_local_data_dir());
    protect_save_directory(window, &roots)?;
    windows::launch(&windows::payload().ok_or(FAILED)?, None, None).map_err(|_| FAILED)?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn uninstall(window: &WebviewWindow, app: &AppHandle) -> Result<(), String> {
    use std::process::{Command, Stdio};
    const ID: &str = "dev.sametbasbug.equinox-capture";

    let home = app.path().home_dir().map_err(|_| NOT_MANAGED)?;
    let bundle = home.join("Applications/Equinox Capture.app");
    let info = bundle.symlink_metadata().map_err(|_| NOT_MANAGED)?;
    let exe = bundle.join("Contents/MacOS/equinox-capture");
    if !info.is_dir()
        || info.file_type().is_symlink()
        || std::env::current_exe().map_err(|_| NOT_MANAGED)?.canonicalize().map_err(|_| NOT_MANAGED)?
            != exe.canonicalize().map_err(|_| NOT_MANAGED)?
    {
        return Err(NOT_MANAGED.into());
    }
    let mut roots = vec![bundle];
    let library = home.join("Library");
    for dir in ["Application Support", "Caches", "Logs", "WebKit", "HTTPStorages"] {
        roots.push(library.join(dir).join(ID));
    }
    protect_save_directory(window, &roots)?;
    let settings = window.state::<Settings>().preferences();
    let language = settings.interface_language.label("tr", "en");
    let save = settings
        .save_directory
        .map(|p| p.canonicalize().unwrap_or(p))
        .unwrap_or_default();
    if crate::startup::status(app).registered() {
        crate::startup::set(app, false).map_err(|_| FAILED)?;
    }
    Command::new("/bin/bash")
        .args(["-c", include_str!("../../scripts/distribution/macos-uninstall.sh"), "capture-uninstall"])
        .arg(&home)
        .arg(std::process::id().to_string())
        .arg(language)
        .arg(save)
        .current_dir(&home)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| FAILED)?;
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn uninstall(_: &WebviewWindow, _: &AppHandle) -> Result<(), String> {
    Err(NOT_MANAGED.into())
}
