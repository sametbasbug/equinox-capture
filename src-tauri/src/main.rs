#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod preferences;
#[cfg(windows)]
mod windows_keypad;
use preferences::{OcrLanguage, Preferences, SaveFormat, Settings};

use image::{ImageFormat, RgbaImage};
#[cfg(target_os = "macos")]
mod macos_capture;
use std::{
    borrow::Cow,
    io::{Cursor, Write},
    path::PathBuf,
    process::{Command, Stdio},
    time::Instant,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::sync_channel,
        Mutex,
    },
};
use tauri::{
    image::Image,
    ipc::{InvokeBody, Request, Response},
    menu::MenuBuilder,
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State,
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const MAX_PNG: usize = 48 * 1024 * 1024;


fn diagnostic(stage: &str) {
    if cfg!(debug_assertions) {
        eprintln!("capture: {stage}");
    }
}

#[cfg(target_os = "macos")]
fn capture_monitor(_: &tauri::WebviewWindow) -> Result<xcap::Monitor, String> {
    use core_graphics::{
        event::CGEvent,
        event_source::{CGEventSource, CGEventSourceStateID},
    };
    let position = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)
        .and_then(CGEvent::new)
        .map(|e| e.location());
    if let Ok(p) = position {
        if let Ok(monitor) = xcap::Monitor::from_point(p.x.floor() as i32, p.y.floor() as i32) {
            return Ok(monitor);
        }
    }
    primary_capture_monitor()
}
#[cfg(not(target_os = "macos"))]
fn capture_monitor(window: &tauri::WebviewWindow) -> Result<xcap::Monitor, String> {
    if let Ok(p) = window.cursor_position() {
        if let Ok(monitor) = xcap::Monitor::from_point(p.x.floor() as i32, p.y.floor() as i32) {
            return Ok(monitor);
        }
    }
    primary_capture_monitor()
}
fn primary_capture_monitor() -> Result<xcap::Monitor, String> {
    xcap::Monitor::all()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|screen| screen.is_primary().unwrap_or(false))
        .ok_or("Ana ekran yakalanamadı.".into())
}
#[derive(Default)]
struct Capture {
    serial: AtomicU64,
    busy: AtomicBool,
    saving: AtomicBool,
    ready: AtomicBool,
    frame: Mutex<Option<PendingFrame>>,
}

struct PendingFrame {
    serial: u64,
    rgba: Option<Vec<u8>>,
    requested: Instant,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct FrameInfo {
    serial: u64,
    width: u32,
    height: u32,
    copy_on_select: bool,
}

const MAX_FRAME_PIXELS: u64 = 64_000_000;

fn validate_frame(image: &RgbaImage) -> Result<(), String> {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 || width > 16_384 || height > 16_384
        || u64::from(width) * u64::from(height) > MAX_FRAME_PIXELS
    {
        return Err("Ekran boyutu desteklenmiyor.".into());
    }
    Ok(())
}

fn begin(app: AppHandle) {
    let s = app.state::<Capture>();
    if !s.ready.load(Ordering::Acquire) || s.saving.load(Ordering::Acquire) || s.busy.swap(true, Ordering::AcqRel) {
        return;
    }
    let Some(window) = app.get_webview_window("capture") else {
        s.busy.store(false, Ordering::Release);
        return;
    };
    if window.is_visible().unwrap_or(false) {
        s.busy.store(false, Ordering::Release);
        return;
    }
    let requested = Instant::now();
    std::thread::spawn(move || {
        let result = (|| -> Result<(), String> {
            let s = app.state::<Capture>();
            let serial = s.serial.fetch_add(1, Ordering::AcqRel) + 1;
            let demo = cfg!(debug_assertions) && std::env::var_os("EQUINOX_CAPTURE_DEMO").is_some();
            diagnostic("capture started");
            let image = if demo {
                let bounds = window
                    .primary_monitor()
                    .map_err(|e| e.to_string())?
                    .ok_or("Ana ekran bulunamadı.")?;
                window
                    .set_position(PhysicalPosition::new(
                        bounds.position().x + 80,
                        bounds.position().y + 120,
                    ))
                    .map_err(|e| e.to_string())?;
                window
                    .set_size(PhysicalSize::new(960, 600))
                    .map_err(|e| e.to_string())?;
                image::load_from_memory(include_bytes!("../fixtures/ocr-demo.png"))
                    .map_err(|e| e.to_string())?.into_rgba8()
            } else {
                let source = capture_monitor(&window)?;
                let x = source.x().map_err(|e| e.to_string())?;
                let y = source.y().map_err(|e| e.to_string())?;
                let w = source.width().map_err(|e| e.to_string())?;
                let h = source.height().map_err(|e| e.to_string())?;
                #[cfg(target_os = "macos")]
                {
                    window
                        .set_position(tauri::LogicalPosition::new(x as f64, y as f64))
                        .map_err(|e| e.to_string())?;
                    window
                        .set_size(tauri::LogicalSize::new(w as f64, h as f64))
                        .map_err(|e| e.to_string())?;
                }
                #[cfg(not(target_os = "macos"))]
                {
                    window
                        .set_position(PhysicalPosition::new(x, y))
                        .map_err(|e| e.to_string())?;
                    window
                        .set_size(PhysicalSize::new(w, h))
                        .map_err(|e| e.to_string())?;
                }
                #[cfg(target_os = "macos")]
                let frame = macos_capture::screenshot(&source)?;
                #[cfg(not(target_os = "macos"))]
                let frame = source.capture_image().map_err(|_| "Ekran görüntüsü alınamadı.")?;
                frame
            };
            validate_frame(&image)?;
            let (width, height) = image.dimensions();
            let copy_on_select = app.try_state::<Settings>().is_some_and(|settings| settings.preferences().copy_on_select);
            *s.frame.lock().map_err(|e| e.to_string())? = Some(PendingFrame {
                serial, rgba: Some(image.into_raw()), requested,
            });
            if cfg!(debug_assertions) {
                eprintln!("capture: frame ready after {} ms", requested.elapsed().as_millis());
            }
            window
                .emit("capture-frame", FrameInfo { serial, width, height, copy_on_select })
                .map_err(|e| e.to_string())
        })();
        if let Err(message) = result {
            let s = app.state::<Capture>();
            diagnostic("capture failed");
            if let Ok(mut frame) = s.frame.lock() {
                *frame = None;
            }
            s.busy.store(false, Ordering::Release);
            app.dialog()
                .message(message)
                .title("Equinox Capture")
                .show(|_| {});
        }
    });
}

#[tauri::command]
fn ready(app: AppHandle, window: tauri::WebviewWindow, state: State<Capture>) {
    if window.label() != "capture" { return; }
    diagnostic("webview ready");
    if !state.ready.swap(true, Ordering::AcqRel)
        && cfg!(debug_assertions)
        && (std::env::var_os("EQUINOX_CAPTURE_DEMO").is_some()
            || std::env::var_os("EQUINOX_CAPTURE_SMOKE").is_some())
    {
        begin(app);
    }
}
#[tauri::command]
fn get_frame(serial: u64, window: tauri::WebviewWindow, state: State<Capture>) -> Result<Response, String> {
    ensure_capture(&window)?;
    diagnostic("frame requested");
    let mut lock = state.frame.lock().map_err(|e| e.to_string())?;
    lock.as_mut()
        .filter(|frame| frame.serial == serial)
        .and_then(|frame| frame.rgba.take())
        .map(Response::new)
        .ok_or_else(|| "Yakalama artık mevcut değil.".into())
}
#[tauri::command]
fn show_capture(
    serial: u64,
    window: tauri::WebviewWindow,
    state: State<Capture>,
) -> Result<(), String> {
    ensure_capture(&window)?;
    let requested = state.frame.lock().map_err(|e| e.to_string())?
        .as_ref().filter(|frame| frame.serial == serial && frame.rgba.is_none())
        .map(|frame| frame.requested)
        .ok_or("Yakalama artık mevcut değil.")?;
    let result = window.show().and_then(|_| window.set_focus()).map_err(|e| e.to_string());
    state.busy.store(false, Ordering::Release);
    if cfg!(debug_assertions) && result.is_ok() {
        eprintln!("capture: overlay ready after {} ms", requested.elapsed().as_millis());
    }
    result
}

#[tauri::command]
fn abort_capture(serial: u64, window: tauri::WebviewWindow, state: State<Capture>) -> Result<(), String> {
    ensure_capture(&window)?;
    let mut frame = state.frame.lock().map_err(|e| e.to_string())?;
    if frame.as_ref().is_some_and(|frame| frame.serial == serial) {
        *frame = None;
        drop(frame);
        let result = window.hide().map_err(|e| e.to_string());
        state.busy.store(false, Ordering::Release);
        result?;
        window.app_handle().dialog().message("Ekran görüntüsü gösterilemedi. Tekrar dene.")
            .title("Equinox Capture").show(|_| {});
    }
    Ok(())
}

#[tauri::command]
fn dismiss(window: tauri::WebviewWindow, state: State<Capture>) -> Result<(), String> {
    ensure_capture(&window)?;
    window.hide().map_err(|e| e.to_string())?;
    *state.frame.lock().map_err(|e| e.to_string())? = None;
    state.busy.store(false, Ordering::Release);
    Ok(())
}

fn bundled_ocr_paths(app: &AppHandle) -> Option<(PathBuf, PathBuf)> {
    let bundled = app.path().resource_dir().ok()?.join("ocr");
    let name = if cfg!(windows) {
        "tesseract.exe"
    } else {
        "tesseract"
    };
    let engine = bundled.join("engine").join(name);
    let data = bundled.join("tessdata");
    (engine.is_file() && has_ocr_models(&data)).then_some((engine, data))
}

fn has_ocr_models(data: &std::path::Path) -> bool {
    data.join("eng.traineddata").is_file() && data.join("tur.traineddata").is_file()
}

fn ocr_paths(app: &AppHandle) -> Option<(PathBuf, PathBuf)> {
    // Packaged apps must use their own engine and models, on both platforms.
    let bundled = bundled_ocr_paths(app);
    #[cfg(all(target_os = "macos", debug_assertions))]
    return bundled.or_else(|| {
        // Only a source checkout can use Homebrew during development.
        let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ocr/tessdata");
        if !has_ocr_models(&data) {
            return None;
        }
        ["/opt/homebrew/bin/tesseract", "/usr/local/bin/tesseract"]
            .into_iter()
            .map(PathBuf::from)
            .find(|engine| engine.is_file())
            .map(|engine| (engine, data))
    });
    #[cfg(not(all(target_os = "macos", debug_assertions)))]
    bundled
}

fn recognize_text(bin: PathBuf, data: PathBuf, png: Vec<u8>, language: OcrLanguage) -> Result<String, String> {
    let mut process = Command::new(bin);
    process
        // The Windows CLI uses narrow file APIs for its language models.
        // Set the Unicode directory through Rust, then pass only an ASCII relative path.
        .current_dir(data)
        .args(["stdin", "stdout", "--tessdata-dir", "."])
        .args(["-l", language.tesseract(), "--psm", "11"])
        .env("OMP_THREAD_LIMIT", "2")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(0x08000000);
    }
    let mut child = process.spawn().map_err(|_| "OCR başlatılamadı.")?;
    let mut stdin = child.stdin.take().ok_or("OCR girişi açılamadı.")?;
    let writer = std::thread::spawn(move || stdin.write_all(&png));
    let result = child.wait_with_output().map_err(|_| "OCR tamamlanamadı.")?;
    let written = writer.join().map_err(|_| "OCR girişi tamamlanamadı.")?;
    let errors = String::from_utf8_lossy(&result.stderr);
    if errors.contains("Error opening data file") || errors.contains("Failed loading language") {
        return Err("OCR dil dosyalarını yükleyemedi.".into());
    }
    if !result.status.success() {
        let code = result.status.code().map_or_else(|| "?".into(), |n| n.to_string());
        return Err(format!("OCR işlemi görüntüyü işleyemedi (kod: {code})."));
    }
    written.map_err(|_| "Görüntü OCR motoruna gönderilemedi.")?;
    let content = String::from_utf8_lossy(&result.stdout).trim().to_string();
    if content.is_empty() {
        return Err("Seçimde okunabilir metin bulunamadı.".into());
    }
    Ok(content)
}

fn recognize(app: AppHandle, png: Vec<u8>) -> Result<String, String> {
    let (bin, data) =
        ocr_paths(&app).ok_or("Türkçe ve İngilizce OCR motoru bu kurulumda hazır değil.")?;
    let language = app.state::<Settings>().preferences().ocr_language;
    let content = recognize_text(bin, data, png, language)?;
    if cfg!(debug_assertions) && std::env::var_os("EQUINOX_CAPTURE_DEMO").is_some() {
        return Ok(format!(
            "Deneme: {} karakter okundu; pano değiştirilmedi.",
            content.chars().count()
        ));
    }
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(content))
        .map_err(|_| "Metin panoya kopyalanamadı.".to_string())?;
    Ok("Metin panoya kopyalandı".into())
}

struct SaveGuard<'a>(&'a AtomicBool);

impl Drop for SaveGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CaptureOptions {
    copy_on_select: bool,
    save_format: SaveFormat,
    jpeg_quality: u8,
}

#[tauri::command]
async fn capture_options(window: tauri::WebviewWindow) -> Result<CaptureOptions, String> {
    ensure_capture(&window)?;
    let prefs = window.state::<Settings>().preferences();
    Ok(CaptureOptions {
        copy_on_select: prefs.copy_on_select,
        save_format: prefs.save_format,
        jpeg_quality: prefs.jpeg_quality,
    })
}

fn save_unique(directory: &std::path::Path, name: &str, extension: &str, bytes: &[u8]) -> Result<String, String> {
    if !directory.is_dir() {
        return Err("Kayıt klasörü bulunamadı. Ayarlar’dan yeniden seç.".into());
    }
    let error = |_| "Görüntü kaydedilemedi. Klasöre yazma iznini kontrol et.".to_string();
    let mut output = tempfile::NamedTempFile::new_in(directory).map_err(error)?;
    output.write_all(bytes).map_err(error)?;
    for suffix in 0..100 {
        let file = if suffix == 0 {
            format!("{name}.{extension}")
        } else {
            format!("{name}-{suffix}.{extension}")
        };
        match output.persist_noclobber(directory.join(file)) {
            Ok(_) => return Ok("Görüntü kaydedildi".into()),
            Err(e) if e.error.kind() == std::io::ErrorKind::AlreadyExists => output = e.file,
            Err(e) => return Err(error(e.error)),
        }
    }
    Err("Görüntü için benzersiz bir dosya adı bulunamadı.".into())
}

async fn save_image(
    app: AppHandle,
    window: tauri::WebviewWindow,
    bytes: Vec<u8>,
    prefs: Preferences,
    name: String,
) -> Result<String, String> {
    let state = app.state::<Capture>();
    if state.saving.swap(true, Ordering::AcqRel) {
        return Err("Bir kayıt işlemi zaten açık.".into());
    }
    let _saving = SaveGuard(&state.saving);

    let extension = prefs.save_format.extension();
    if prefs.quick_save {
        let directory = prefs.save_directory.ok_or("Ayarlar’dan bir kayıt klasörü seç.")?;
        return tauri::async_runtime::spawn_blocking(move || save_unique(&directory, &name, extension, &bytes))
            .await.map_err(|_| "Kaydetme işlemi tamamlanamadı.".to_string())?;
    }

    // A standalone Windows picker must never be obscured by the frozen always-on-top overlay.
    // Its selection and editor state stay alive in the hidden webview.
    #[cfg(target_os = "windows")]
    window.hide().map_err(|_| "Yakalama penceresi gizlenemedi.")?;

    let (tx, rx) = sync_channel(1);
    let picker = app.dialog().file().set_title("Equinox Capture | Görüntüyü kaydet")
        .set_file_name(format!("{name}.{extension}")).add_filter(prefs.save_format.label(), &[extension]);
    let directory = prefs.save_directory;
    let picker = if let Some(folder) = directory.filter(|p| p.is_dir()) {
        picker.set_directory(folder)
    } else {
        picker
    };
    #[cfg(not(target_os = "windows"))]
    let picker = picker.set_parent(&window);
    picker.save_file(move |file| { let _ = tx.try_send(file); });

    let result = tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = rx.recv().map_err(|_| "Kaydetme penceresi kapanırken hata oluştu.")? else {
            return Ok(String::new());
        };
        let path = file.into_path().map_err(|_| "Dosya yolu geçersiz.")?;
        std::fs::write(path, bytes).map_err(|_| "Görüntü kaydedilemedi.")?;
        Ok("Görüntü kaydedildi".into())
    }).await.map_err(|_| "Kaydetme işlemi tamamlanamadı.".to_string()).and_then(|output| output);

    #[cfg(target_os = "windows")]
    if !matches!(&result, Ok(message) if !message.is_empty()) {
        window.show().and_then(|_| window.set_focus())
            .map_err(|_| "Kaydetme penceresi kapandı ama seçim yeniden gösterilemedi.")?;
    }
    result
}

#[tauri::command]
async fn export_png(app: AppHandle, window: tauri::WebviewWindow, request: Request<'_>) -> Result<String, String> {
    ensure_capture(&window)?;
    let action = request
        .headers()
        .get("x-capture-action")
        .and_then(|v| v.to_str().ok())
        .ok_or("İşlem belirtilmedi.")?
        .to_string();
    let prefs = app.state::<Settings>().preferences();
    let is_jpeg = action == "save" && prefs.save_format == SaveFormat::Jpeg;
    let header: &[u8] = if is_jpeg { b"\xff\xd8\xff" } else { b"\x89PNG\r\n\x1a\n" };
    let png = match request.body() {
        InvokeBody::Raw(bytes) if bytes.len() <= MAX_PNG && bytes.starts_with(header) => bytes.clone(),
        _ => return Err("Görüntü geçersiz veya çok büyük.".into()),
    };
    if action == "save" {
        let time = request.headers().get("x-capture-timestamp").and_then(|v| v.to_str().ok())
            .filter(|value| value.len() == 19 && value.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'-' | b'_')));
        let name = time.map_or_else(|| "Equinox Capture".into(), |time| format!("Capture {time}"));
        return save_image(app, window, png, prefs, name).await;
    }
    tauri::async_runtime::spawn_blocking(move || match action.as_str() {
        "copy" => {
            let mut reader = image::ImageReader::with_format(Cursor::new(&png), ImageFormat::Png);
            let mut limits = image::Limits::default();
            limits.max_image_width = Some(16_384);
            limits.max_image_height = Some(16_384);
            limits.max_alloc = Some(256 * 1024 * 1024);
            reader.limits(limits);
            let rgba = reader
                .decode()
                .map_err(|_| "Görüntü okunamadı.")?
                .into_rgba8();
            let (w, h) = rgba.dimensions();
            arboard::Clipboard::new()
                .and_then(|mut c| {
                    c.set_image(arboard::ImageData {
                        width: w as usize,
                        height: h as usize,
                        bytes: Cow::Owned(rgba.into_raw()),
                    })
                })
                .map_err(|_| "Görüntü panoya kopyalanamadı.")?;
            Ok("Görüntü panoya kopyalandı".into())
        }
        "ocr" => recognize(app, png),
        _ => Err("Bilinmeyen işlem.".into()),
    })
    .await
    .map_err(|_| "İşlem tamamlanamadı.".to_string())?
}

fn ensure_capture(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() == "capture" {
        Ok(())
    } else {
        Err("Bu işlem yalnızca yakalama penceresinde kullanılabilir.".into())
    }
}

fn activate_capture_shortcut(app: &AppHandle) {
    if !app.get_webview_window("settings").is_some_and(|window| window.is_focused().unwrap_or(false)) {
        begin(app.clone());
    }
}

fn register_primary_shortcut(app: &AppHandle, shortcut: Shortcut) -> Result<(), String> {
    app.global_shortcut().on_shortcut(shortcut, |app, _, event| {
        if event.state() == ShortcutState::Pressed {
            activate_capture_shortcut(app);
        }
    }).map_err(|error| error.to_string())
}

fn register_capture_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let key = shortcut.parse::<Shortcut>().map_err(|error| error.to_string())?;
    #[cfg(windows)]
    windows_keypad::set_alias(app, &key, true)?;
    if let Err(error) = register_primary_shortcut(app, key) {
        #[cfg(windows)]
        let _ = windows_keypad::set_alias(app, &key, false);
        return Err(error);
    }
    Ok(())
}

fn unregister_capture_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let key = shortcut.parse::<Shortcut>().map_err(|error| error.to_string())?;
    app.global_shortcut().unregister(key).map_err(|error| error.to_string())?;
    #[cfg(windows)]
    if let Err(error) = windows_keypad::set_alias(app, &key, false) {
        let _ = register_primary_shortcut(app, key);
        return Err(error);
    }
    Ok(())
}

#[cfg(windows)]
fn disable_capture_animation(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED};
    if let Ok(hwnd) = window.hwnd() {
        let disabled: i32 = 1;
        // Per-window DWM preference. User animation settings remain unchanged.
        unsafe {
            DwmSetWindowAttribute(
                hwnd.0, DWMWA_TRANSITIONS_FORCEDISABLED as u32,
                (&disabled as *const i32).cast(), std::mem::size_of::<i32>() as u32,
            );
        }
    }
}

fn main() {
    tauri::Builder::default()
        .manage(Capture::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Exercise the packaged executable with its own resource lookup and
            // PNG pipe without opening the overlay or touching the user's clipboard.
            #[cfg(debug_assertions)]
            if std::env::args_os().nth(1).is_some_and(|arg| arg == "--test-bundled-ocr") {
                let result = bundled_ocr_paths(app.handle())
                    .ok_or_else(|| "Packaged resources not found.".to_string())
                    .and_then(|(bin, data)| {
                        recognize_text(bin, data, include_bytes!("../fixtures/ocr-demo.png").to_vec(), OcrLanguage::Both)
                    });
                match result {
                    Ok(text) if text.contains("English: Capture the moment.") && text.contains("Sağlıklı") => {
                        std::process::exit(0);
                    }
                    Err(error) if error == "OCR dil dosyalarını yükleyemedi." => std::process::exit(2),
                    Err(_) => std::process::exit(3),
                    Ok(_) => std::process::exit(4),
                }
            }
            #[cfg(all(windows, debug_assertions))]
            if std::env::args_os().nth(1).is_some_and(|arg| arg == "--test-capture-preferences") {
                if let Err(error) = preferences::verify_windows_preview(app.handle()) {
                    eprintln!("{error}");
                    std::process::exit(6);
                }
                std::process::exit(0);
            }
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                diagnostic(if core_graphics::access::ScreenCaptureAccess.preflight() {
                    "screen recording permission granted"
                } else {
                    "screen recording permission missing"
                });
            }
            #[cfg(windows)]
            if let Some(window) = app.get_webview_window("capture") {
                disable_capture_animation(&window);
            }
            let menu = MenuBuilder::new(app)
                .text("capture-area", "Alan yakala")
                .separator()
                .text("settings", "Ayarlar…")
                .text("quit", "Çık")
                .build()?;
            let tray = TrayIconBuilder::new().menu(&menu);
            #[cfg(windows)]
            let tray = tray.show_menu_on_left_click(false).on_tray_icon_event(|tray, event| {
                use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
                if matches!(event, TrayIconEvent::Click {
                    button: MouseButton::Left, button_state: MouseButtonState::Up, ..
                }) {
                    begin(tray.app_handle().clone());
                }
            });
            let _tray = tray
                .icon(Image::from_bytes(include_bytes!("../icons/icon.png"))?)
                .tooltip("Equinox Capture")
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "capture-area" => begin(app.clone()),
                    "settings" => {
                        if let Some(window) = app.get_webview_window("settings") {
                            let _ = window.show().and_then(|_| window.set_focus());
                        }
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            app.manage(Settings::start(app.handle()));
            if let Some(window) = app.get_webview_window("settings") {
                let settings = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = settings.hide();
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ready,
            get_frame,
            show_capture,
            abort_capture,
            dismiss,
            export_png,
            capture_options,
            preferences::get_preferences,
            preferences::save_preferences,
            preferences::choose_save_directory
        ])
        .run(tauri::generate_context!())
        .expect("Equinox Capture could not start");
}
