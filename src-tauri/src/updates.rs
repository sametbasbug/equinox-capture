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
const TARGETS: [&str; 3] = ["darwin-arm64", "darwin-x64", "win32-x64"];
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
    let (header_name, targets): (&str, &[&str]) = if target == ARM_TARGET {
        ("equinox-capture-arm64-v1", &[ARM_TARGET])
    } else {
        ("equinox-capture-v1", &TARGETS)
    };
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
    let pointer = if target == ARM_TARGET { "latest/capture-arm64.txt" } else { "latest/capture.txt" };
    let mut response = get(&client(20)?, pointer).await?;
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
    let (suffix, filename) = if target.starts_with("win32-") {
        ("exe", "Equinox Capture Setup.exe")
    } else {
        ("zip", "capture.zip")
    };
    let path = format!("snapshots/{}/capture-{target}.{suffix}", offer.sha);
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
    let file = dir.path().join(filename);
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
    tauri::async_runtime::spawn_blocking(move || install(file, &version))
        .await
        .map_err(|_| INSTALL)??;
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
fn install(package: DownloadPath, _: &str) -> Result<(), &'static str> {
    use std::{
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    let powershell = PathBuf::from(std::env::var_os("SystemRoot").ok_or(INSTALL)?)
        .join(r"System32\WindowsPowerShell\v1.0\powershell.exe");
    // Only the private staged, already verified setup path is handed to the helper.
    // Wait for this Capture process to release its files before starting normal NSIS.
    // Keep the temporary file until NSIS exits, then clean it even on cancel.
    let script = r#"
$ErrorActionPreference='Stop'
$setup=$env:CAPTURE_UPDATE_SETUP
$parent=[int]$env:CAPTURE_UPDATE_PARENT
try {
  $running=Get-Process -Id $parent -ErrorAction SilentlyContinue
  if ($running -and !$running.WaitForExit(20000)) { throw 'Capture did not exit for update.' }
  $p=Start-Process -FilePath $setup -WorkingDirectory ([IO.Path]::GetDirectoryName($setup)) -PassThru -Wait
  exit $p.ExitCode
} finally {
  Remove-Item -LiteralPath $setup -Force -ErrorAction SilentlyContinue
  [IO.Directory]::Delete([IO.Path]::GetDirectoryName($setup))
}
"#;
    Command::new(powershell)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .current_dir(package.dir.path().parent().ok_or(INSTALL)?)
        .env("CAPTURE_UPDATE_SETUP", &package.file)
        .env("CAPTURE_UPDATE_PARENT", std::process::id().to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000)
        .spawn()
        .map_err(|_| INSTALL)?;
    let _ = package.dir.keep();
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos")))]
fn install(_: DownloadPath, _: &str) -> Result<(), &'static str> {
    Err(UNSUPPORTED)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &[u8] = include_bytes!("../fixtures/capture-channel-v1.txt");
    #[test]
    fn official_manifest_is_verified_for_every_platform() {
        for target in TARGETS {
            let offer = parse_manifest(FIXTURE, PUBLIC_KEY, target).unwrap();
            assert!(is_hex(&offer.sha, 40));
            assert!(is_hex(&offer.hash, 64));
            assert!(newer(&offer, "0.0.1").unwrap());
            assert!(!newer(&offer, &offer.version).unwrap());
            assert!(!newer(&offer, "80.0.0").unwrap());
        }
        let mut changed = FIXTURE.to_owned();
        changed[1] = if changed[1] == b'A' { b'B' } else { b'A' };
        assert!(parse_manifest(&changed, PUBLIC_KEY, "win32-x64").is_err());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn full_bundle_replaces_an_old_build_without_using_its_contents() {
        use std::{fs, process::Command};
        fn bundle(path: &std::path::Path, version: &str) {
            let contents = path.join("Contents");
            fs::create_dir_all(contents.join("MacOS")).unwrap();
            fs::copy("/usr/bin/true", contents.join("MacOS/equinox-capture")).unwrap();
            fs::write(contents.join("Info.plist"), format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><plist version="1.0"><dict><key>CFBundleIdentifier</key><string>dev.sametbasbug.equinox-capture</string><key>CFBundleShortVersionString</key><string>{version}</string><key>CFBundleExecutable</key><string>equinox-capture</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>"#,
            )).unwrap();
            assert!(Command::new("/usr/bin/codesign")
                .args(["--force", "--sign", "-"])
                .arg(path)
                .status()
                .unwrap()
                .success());
        }
        let root = tempfile::TempDir::new().unwrap();
        let old = root.path().join("Equinox Capture installé.app");
        bundle(&old, "0.0.1");
        let settings = root.path().join("settings.json");
        fs::write(&settings, b"existing settings").unwrap();
        let fixture = root.path().join("fixture/Equinox Capture.app");
        bundle(&fixture, "50.0.1");
        let copied_package = || {
            let dir = tempfile::TempDir::new().unwrap();
            let file = dir.path().join("archive.zip");
            assert!(Command::new("/usr/bin/ditto")
                .args(["-c", "-k", "--keepParent"])
                .arg(&fixture)
                .arg(&file)
                .status()
                .unwrap()
                .success());
            DownloadPath { dir, file }
        };
        assert!(install_macos_at(copied_package(), "49.0.0", &old).is_err());
        assert!(fs::read_to_string(old.join("Contents/Info.plist"))
            .unwrap()
            .contains("0.0.1"));
        install_macos_at(copied_package(), "50.0.1", &old).unwrap();
        assert!(fs::read_to_string(old.join("Contents/Info.plist"))
            .unwrap()
            .contains("50.0.1"));
        assert_eq!(fs::read(&settings).unwrap(), b"existing settings");
        assert!(fs::read_dir(root.path()).unwrap().all(|f| !f
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".capture-swap-")));
    }

    #[test]
    fn arm64_uses_its_own_manifest_without_changing_the_legacy_contract() {
        let identity = format!("equinox-capture-arm64-v1 {} 80.0.1\nwin32-arm64 100 {}\n", "a".repeat(40), "b".repeat(64));
        let offer = parse_signed_payload(identity.as_bytes(), ARM_TARGET).unwrap();
        assert!(newer(&offer, "0.2.0").unwrap());
        assert_eq!(offer.bytes, 100);
        assert!(parse_signed_payload(identity.as_bytes(), "win32-x64").is_err());
        assert!(parse_manifest(FIXTURE, PUBLIC_KEY, ARM_TARGET).is_err());
    }

    #[test]
    fn sparse_version_jumps_need_no_intermediate_release() {
        assert!(version("50.0.1").unwrap() > version("0.1.0").unwrap());
        for bad in [
            "0.2",
            "0.2.0.1",
            "00.1.0",
            "+1.2.0",
            "1.0.0\n",
            "1.2.3-beta",
        ] {
            assert!(version(bad).is_none(), "{bad}");
        }
    }
}
