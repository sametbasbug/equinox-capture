use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{redirect::Policy, Client, Response, StatusCode};
use ring::signature::{UnparsedPublicKey, RSA_PKCS1_2048_8192_SHA256};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::{ipc::Channel, Manager, WebviewWindow};
use tempfile::TempDir;

const ORIGIN: &str = "https://capture.sametbasbug.dev";
const MAX_MANIFEST: usize = 4096;
const MAX_PACKAGE: u64 = 256 * 1024 * 1024;
const PUBLIC_KEY: &[u8] = include_bytes!("../../scripts/distribution/public-key-rsa.der");
const ARM_TARGET: &str = "win32-arm64";
const TARGETS: [&str; 4] = ["darwin-arm64", "darwin-x64", "win32-x64", ARM_TARGET];
const NETWORK: &str = "Güncelleme sunucusuna ulaşılamadı.";
const INTEGRITY: &str = "Güncellemenin imzası veya dosya doğrulaması geçersiz.";
const DISK: &str = "Güncelleme dosyası yazılamadı. Boş alanı ve izinleri kontrol et.";
const INSTALL: &str = "Güncelleme kurulamadı. Mevcut sürüm korunuyor.";
const STALE: &str = "Yayımlanan sürüm değişti. Güncellemeleri yeniden kontrol et.";
const UNSUPPORTED: &str = "Bu kurulumda otomatik güncelleme desteklenmiyor.";
static INSTALLING: AtomicBool = AtomicBool::new(false);

type Version = (u32, u32, u32);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Update {
    version: String,
    sha: String,
    bytes: u64,
    #[serde(skip)]
    hash: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Discovery {
    current: String,
    latest: Option<Update>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "phase", rename_all = "camelCase")]
pub enum Progress {
    Download { received: u64, total: u64 },
    Installing,
}

fn version(value: &str) -> Option<Version> {
    let mut v = value.split('.');
    let mut part = || {
        let s = v.next()?;
        if s.is_empty()
            || s.len() > 5
            || !s.bytes().all(|b| b.is_ascii_digit())
            || (s.len() > 1 && s.starts_with('0'))
        {
            return None;
        }
        s.parse::<u32>().ok()
    };
    let result = (part()?, part()?, part()?);
    v.next().is_none().then_some(result)
}

fn is_hex(value: &str, count: usize) -> bool {
    value.len() == count
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn target() -> Result<&'static str, &'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Ok("darwin-arm64"),
        ("macos", "x86_64") => {
            // An Intel build running via Rosetta should migrate to the native app.
            let translated = std::process::Command::new("/usr/sbin/sysctl")
                .args(["-n", "sysctl.proc_translated"])
                .output()
                .is_ok_and(|out| out.status.success() && out.stdout == b"1\n");
            Ok(if translated {
                "darwin-arm64"
            } else {
                "darwin-x64"
            })
        }
        ("windows", "x86_64") => Ok("win32-x64"),
        ("windows", "aarch64") => Ok(ARM_TARGET),
        _ => Err(UNSUPPORTED),
    }
}

fn app_version(window: &WebviewWindow) -> String {
    window.app_handle().package_info().version.to_string()
}

fn ensure_settings(window: &WebviewWindow) -> Result<(), &'static str> {
    if window.label() == "settings" {
        Ok(())
    } else {
        Err(UNSUPPORTED)
    }
}

fn parse_manifest(body: &[u8], key: &[u8], target: &str) -> Result<Update, &'static str> {
    if body.len() > MAX_MANIFEST || !body.is_ascii() {
        return Err(INTEGRITY);
    }
    let wire = std::str::from_utf8(body).map_err(|_| INTEGRITY)?;
    let wire = wire.strip_suffix('\n').ok_or(INTEGRITY)?;
    let (payload, signature) = wire.split_once('.').ok_or(INTEGRITY)?;
    let payload = STANDARD.decode(payload).map_err(|_| INTEGRITY)?;
    let signature = STANDARD.decode(signature).map_err(|_| INTEGRITY)?;
    if signature.len() != 384 || !payload.is_ascii() {
        return Err(INTEGRITY);
    }
    UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, key)
        .verify(&payload, &signature)
        .map_err(|_| INTEGRITY)?;
    parse_signed_payload(&payload, target)
}

fn parse_signed_payload(payload: &[u8], target: &str) -> Result<Update, &'static str> {
    let payload = std::str::from_utf8(payload).map_err(|_| INTEGRITY)?;
    let mut rows = payload.split('\n');
    let mut header = rows.next().ok_or(INTEGRITY)?.split(' ');
    let (header_name, targets) = ("equinox-capture-zip-v2", &TARGETS);
    if header.next() != Some(header_name) {
        return Err(INTEGRITY);
    }
    let sha = header.next().filter(|v| is_hex(v, 40)).ok_or(INTEGRITY)?;
    let rel = header
        .next()
        .filter(|v| version(v).is_some())
        .ok_or(INTEGRITY)?;
    if header.next().is_some() {
        return Err(INTEGRITY);
    }
    let mut result = None;
    for &expected in targets {
        let mut row = rows.next().ok_or(INTEGRITY)?.split(' ');
        if row.next() != Some(expected) {
            return Err(INTEGRITY);
        }
        let decimal = row.next().ok_or(INTEGRITY)?;
        let bytes: u64 = decimal.parse().map_err(|_| INTEGRITY)?;
        let hash = row.next().filter(|v| is_hex(v, 64)).ok_or(INTEGRITY)?;
        if bytes == 0 || bytes > MAX_PACKAGE || bytes.to_string() != decimal || row.next().is_some()
        {
            return Err(INTEGRITY);
        }
        if target == expected {
            result = Some(Update {
                version: rel.to_owned(),
                sha: sha.to_owned(),
                bytes,
                hash: hash.to_owned(),
            });
        }
    }
    if rows.next() != Some("") || rows.next().is_some() {
        return Err(INTEGRITY);
    }
    result.ok_or(UNSUPPORTED)
}

fn client(timeout: u64) -> Result<Client, &'static str> {
    Client::builder()
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(timeout))
        .build()
        .map_err(|_| NETWORK)
}

async fn get(client: &Client, path: &str) -> Result<Response, &'static str> {
    let response = client
        .get(format!("{ORIGIN}/{path}"))
        .send()
        .await
        .map_err(|_| NETWORK)?;
    if response.status() != StatusCode::OK {
        return Err(NETWORK);
    }
    Ok(response)
}

async fn discover(target: &str) -> Result<Update, &'static str> {
    let mut response = get(&client(20)?, "latest/capture-zip.txt").await?;
    if response
        .content_length()
        .is_some_and(|len| len > MAX_MANIFEST as u64)
    {
        return Err(INTEGRITY);
    }
    let mut body = Vec::with_capacity(1024);
    while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
        if chunk.len() > MAX_MANIFEST - body.len() {
            return Err(INTEGRITY);
        }
        body.extend_from_slice(&chunk);
    }
    parse_manifest(&body, PUBLIC_KEY, target)
}

struct UpdateLaunch(std::sync::Mutex<Option<String>>);

pub fn initialize_update_launch(app: &tauri::AppHandle) -> bool {
    let current = app.package_info().version.to_string();
    #[cfg(windows)]
    let completed = launched_by_windows_updater(app, &current);
    #[cfg(target_os = "macos")]
    let completed = take_macos_update_marker(app, &current);
    #[cfg(not(any(windows, target_os = "macos")))]
    let completed = false;

    #[cfg(windows)]
    if std::env::var_os("CAPTURE_UPDATE_VERSION").is_some() {
        eprintln!("capture: update launch {}", if completed { "accepted" } else { "not recognized" });
    }
    app.manage(UpdateLaunch(std::sync::Mutex::new(completed.then_some(current))));
    completed
}

#[tauri::command]
pub fn capture_update_completed(window: WebviewWindow) -> Result<Option<String>, String> {
    ensure_settings(&window)?;
    let update = window.state::<UpdateLaunch>();
    let version = update.0.lock().ok().and_then(|mut version| version.take());
    if let Some(version) = &version {
        eprintln!("capture: update tab received v{version}");
    }
    Ok(version)
}

#[cfg(windows)]
fn launched_by_windows_updater(app: &tauri::AppHandle, current: &str) -> bool {
    use std::{env, fs};
    // Start-Process in the managed archive installer inherits the update
    // helper's environment. The public bootstrap does not set these values.
    let valid_signal = env::var("CAPTURE_UPDATE_VERSION").as_deref() == Ok(current)
        && env::var("CAPTURE_UPDATE_PARENT").ok()
            .and_then(|pid| pid.parse::<u32>().ok())
            .is_some_and(|pid| pid != 0 && pid != std::process::id());
    if !valid_signal {
        return false;
    }
    let Some(archive) = env::var_os("CAPTURE_UPDATE_ARCHIVE").map(PathBuf::from) else { return false; };
    // The previous PowerShell process may have already deleted the staging
    // folder. Its spelling can also differ from Rust's resolved temp folder.
    // This is a cosmetic launch hint, not a path we read or trust for I/O.
    let expected_archive = archive.is_absolute()
        && archive.file_name().is_some_and(|name| name == "capture.zip")
        && archive.parent().and_then(|dir| dir.file_name()).and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("equinox-capture-update-"));
    if !expected_archive {
        return false;
    }
    let Some(directory) = app.path().app_local_data_dir().ok().and_then(|path| {
        path.parent().map(|parent| parent.join("Programs").join("Equinox Capture"))
    }) else { return false; };
    if fs::read(directory.join(".capture-managed")).as_deref().ok() != Some(b"dev.sametbasbug.equinox-capture") {
        return false;
    }
    let expected = fs::canonicalize(directory.join("equinox-capture.exe"));
    let actual = env::current_exe().and_then(fs::canonicalize);
    matches!((expected, actual), (Ok(expected), Ok(actual)) if expected == actual)
}

#[cfg(target_os = "macos")]
fn macos_update_marker(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join("updated-version"))
}

#[cfg(target_os = "macos")]
fn remember_macos_update(app: &tauri::AppHandle, version: &str) -> std::io::Result<()> {
    use std::fs;
    let marker = macos_update_marker(app).ok_or(std::io::ErrorKind::NotFound)?;
    let directory = marker.parent().ok_or(std::io::ErrorKind::NotFound)?;
    fs::create_dir_all(directory)?;
    let mut file = tempfile::NamedTempFile::new_in(directory)?;
    file.write_all(version.as_bytes())?;
    file.persist(marker).map_err(|err| err.error)?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn take_macos_update_marker(app: &tauri::AppHandle, current: &str) -> bool {
    use std::fs;
    let Some(marker) = macos_update_marker(app) else { return false; };
    let Ok(metadata) = fs::symlink_metadata(&marker) else { return false; };
    let matches = metadata.is_file()
        && metadata.len() == current.len() as u64
        && metadata.modified().ok().and_then(|time| time.elapsed().ok())
            .is_some_and(|age| age <= Duration::from_secs(300))
        && fs::read_to_string(&marker).as_deref().ok() == Some(current);
    fs::remove_file(marker).is_ok() && matches
}

fn newer(offer: &Update, current: &str) -> Result<bool, &'static str> {
    Ok(version(&offer.version).ok_or(INTEGRITY)? > version(current).ok_or(UNSUPPORTED)?)
}

#[tauri::command]
pub fn capture_version(window: WebviewWindow) -> Result<String, String> {
    ensure_settings(&window)?;
    Ok(app_version(&window))
}

#[tauri::command]
pub async fn check_capture_update(window: WebviewWindow) -> Result<Discovery, String> {
    ensure_settings(&window)?;
    let current = app_version(&window);
    let offer = discover(target()?).await?;
    let latest = newer(&offer, &current)?.then_some(offer);
    Ok(Discovery { current, latest })
}

struct InstallGuard;
impl Drop for InstallGuard {
    fn drop(&mut self) {
        INSTALLING.store(false, Ordering::Release);
    }
}

struct DownloadPath {
    dir: TempDir,
    file: PathBuf,
}

async fn download(
    target: &str,
    offer: &Update,
    progress: &Channel<Progress>,
) -> Result<DownloadPath, &'static str> {
    let path = format!("snapshots/{}/capture-{target}.zip", offer.sha);
    // Allow a large release on slow connections without buffering it in memory.
    let mut response = get(&client(900)?, &path).await?;
    if response
        .content_length()
        .is_some_and(|len| len != offer.bytes)
    {
        return Err(INTEGRITY);
    }
    let dir = tempfile::Builder::new()
        .prefix("equinox-capture-update-")
        .tempdir()
        .map_err(|_| DISK)?;
    let file = dir.path().join("capture.zip");
    let mut output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&file)
        .map_err(|_| DISK)?;
    let mut digest = Sha256::new();
    let mut received = 0_u64;
    let mut shown = 0;
    let _ = progress.send(Progress::Download {
        received,
        total: offer.bytes,
    });
    while let Some(chunk) = response.chunk().await.map_err(|_| NETWORK)? {
        if chunk.len() as u64 > offer.bytes - received {
            return Err(INTEGRITY);
        }
        output.write_all(&chunk).map_err(|_| DISK)?;
        digest.update(&chunk);
        received += chunk.len() as u64;
        let percent = received * 100 / offer.bytes;
        if percent > shown {
            shown = percent;
            let _ = progress.send(Progress::Download {
                received,
                total: offer.bytes,
            });
        }
    }
    if received != offer.bytes || hex::encode(digest.finalize()) != offer.hash {
        return Err(INTEGRITY);
    }
    output.sync_all().map_err(|_| DISK)?;
    drop(output);
    Ok(DownloadPath { dir, file })
}

#[tauri::command]
pub async fn install_capture_update(
    window: WebviewWindow,
    sha: String,
    progress: Channel<Progress>,
) -> Result<(), String> {
    ensure_settings(&window)?;
    if !is_hex(&sha, 40) {
        return Err(STALE.into());
    }
    INSTALLING
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .map_err(|_| "Bir güncelleme zaten sürüyor.")?;
    let _lock = InstallGuard;
    let target = target()?;
    let current = app_version(&window);
    let offer = discover(target).await?;
    if offer.sha != sha || !newer(&offer, &current)? {
        return Err(STALE.into());
    }
    let file = download(target, &offer, &progress).await?;
    let _ = progress.send(Progress::Installing);
    let version = offer.version;
    #[cfg(target_os = "macos")]
    let app = window.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move || {
        install(file, &version)?;
        #[cfg(target_os = "macos")]
        if let Err(error) = remember_macos_update(&app, &version) {
            // The bundle was successfully replaced; only the reopen is optional.
            eprintln!("Could not store Capture update completion: {error}");
        }
        Ok::<(), &'static str>(())
    }).await.map_err(|_| INSTALL)??;
    #[cfg(target_os = "macos")]
    window.app_handle().request_restart();
    #[cfg(windows)]
    window.app_handle().exit(0);
    #[allow(unreachable_code)]
    Ok(())
}

#[cfg(target_os = "macos")]
fn install(package: DownloadPath, version: &str) -> Result<(), &'static str> {
    let exe = std::env::current_exe().map_err(|_| UNSUPPORTED)?;
    let app = exe
        .ancestors()
        .nth(3)
        .filter(|p| p.extension().is_some_and(|e| e == "app"))
        .ok_or(UNSUPPORTED)?;
    install_macos_at(package, version, app)
}

#[cfg(target_os = "macos")]
fn install_macos_at(
    package: DownloadPath,
    version: &str,
    app: &std::path::Path,
) -> Result<(), &'static str> {
    use std::{ffi::CString, fs, os::unix::ffi::OsStrExt, path::Path, process::Command};
    fn plist(bundle: &Path, key: &str) -> Option<String> {
        let result = Command::new("/usr/bin/plutil")
            .args(["-extract", key, "raw", "-o", "-"])
            .arg(bundle.join("Contents/Info.plist"))
            .output()
            .ok()?;
        if !result.status.success() {
            return None;
        }
        Some(String::from_utf8(result.stdout).ok()?.trim().to_owned())
    }
    if plist(app, "CFBundleIdentifier").as_deref() != Some("dev.sametbasbug.equinox-capture") {
        return Err(UNSUPPORTED);
    }
    let stage = tempfile::Builder::new()
        .prefix(".capture-swap-")
        .tempdir_in(app.parent().ok_or(UNSUPPORTED)?)
        .map_err(|_| DISK)?;
    let extract = Command::new("/usr/bin/ditto")
        .args(["-x", "-k"])
        .arg(&package.file)
        .arg(stage.path())
        .status()
        .map_err(|_| INSTALL)?;
    let next = stage.path().join("Equinox Capture.app");
    if !extract.success()
        || fs::symlink_metadata(&next)
            .map_err(|_| INSTALL)?
            .is_symlink()
        || plist(&next, "CFBundleIdentifier").as_deref() != Some("dev.sametbasbug.equinox-capture")
        || plist(&next, "CFBundleShortVersionString").as_deref() != Some(version)
    {
        return Err(INTEGRITY);
    }
    if !Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(&next)
        .output()
        .map_err(|_| INSTALL)?
        .status
        .success()
    {
        return Err(INTEGRITY);
    }
    let a = CString::new(app.as_os_str().as_bytes()).map_err(|_| INSTALL)?;
    let b = CString::new(next.as_os_str().as_bytes()).map_err(|_| INSTALL)?;
    extern "C" {
        fn renamex_np(
            from: *const std::ffi::c_char,
            to: *const std::ffi::c_char,
            flags: u32,
        ) -> i32;
    }
    // Both bundles are on the same volume; RENAME_SWAP is atomic. On error neither path moves.
    if unsafe { renamex_np(a.as_ptr(), b.as_ptr(), 0x02) } != 0 {
        return Err(INSTALL);
    }
    // The staged path now contains the previous app, and is removed by TempDir.
    drop(package.dir);
    Ok(())
}

#[cfg(windows)]
fn install(package: DownloadPath, version: &str) -> Result<(), &'static str> {
    use std::{
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    let powershell = PathBuf::from(std::env::var_os("SystemRoot").ok_or(INSTALL)?)
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    let script = concat!(
        include_str!("../../scripts/distribution/windows-install-core.ps1"),
        r#"
$ErrorActionPreference = 'Stop'
$archive = $env:CAPTURE_UPDATE_ARCHIVE
try {
    Install-CaptureArchive -Archive $archive -Version $env:CAPTURE_UPDATE_VERSION -ParentId ([int]$env:CAPTURE_UPDATE_PARENT)
} catch {
    Add-Type -AssemblyName System.Windows.Forms
    [void][Windows.Forms.MessageBox]::Show($_.Exception.Message, 'Equinox Capture update')
    exit 1
} finally {
    Remove-Item -LiteralPath ([IO.Path]::GetDirectoryName($archive)) -Recurse -Force
}
"#
    );
    // Only the small loader goes on the Windows command line. The installer
    // grows over time, and encoding it as a single argument can exceed the
    // CreateProcess limit before PowerShell even starts. The input is the
    // embedded, trusted script, not anything from the network or ZIP.
    const LOADER: &str = r#"
$reader = [IO.StreamReader]::new([Console]::OpenStandardInput(), [Text.Encoding]::UTF8)
try { $source = $reader.ReadToEnd() } finally { $reader.Dispose() }
& ([ScriptBlock]::Create($source))
"#;
    let encoded = STANDARD.encode(
        LOADER
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    let mut child = Command::new(powershell)
        .args(["-NoProfile", "-NonInteractive", "-EncodedCommand"])
        .arg(encoded)
        .current_dir(package.dir.path().parent().ok_or(INSTALL)?)
        .env("CAPTURE_UPDATE_ARCHIVE", &package.file)
        .env("CAPTURE_UPDATE_VERSION", version)
        .env("CAPTURE_UPDATE_PARENT", std::process::id().to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000)
        .spawn()
        .map_err(|_| INSTALL)?;
    // Closing stdin signals EOF; the script then waits for this process to
    // exit. If the handoff fails, keep the current app running.
    let sent = child.stdin.take().is_some_and(|mut input| {
        input.write_all(script.as_bytes()).is_ok()
    });
    if !sent {
        let _ = child.kill();
        let _ = child.wait();
        return Err(INSTALL);
    }
    let _ = package.dir.keep();
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn install(_: DownloadPath, _: &str) -> Result<(), &'static str> {
    Err(UNSUPPORTED)
}
