use serde::{Deserialize, Serialize};
use std::{io::Write, path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::Shortcut;

const DEFAULT_SHORTCUT: &str = "CommandOrControl+Shift+2";

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub shortcut: String,
    pub copy_on_select: bool,
    pub quick_save: bool,
    pub save_format: SaveFormat,
    pub jpeg_quality: u8,
    pub save_directory: Option<PathBuf>,
    pub ocr_language: OcrLanguage,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SaveFormat {
    #[default]
    Png,
    Jpeg,
}

impl SaveFormat {
    pub fn extension(self) -> &'static str {
        match self { Self::Png => "png", Self::Jpeg => "jpg" }
    }
    pub fn label(self) -> &'static str {
        match self { Self::Png => "PNG", Self::Jpeg => "JPEG" }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OcrLanguage {
    #[default]
    Both,
    Turkish,
    English,
}

impl OcrLanguage {
    pub fn tesseract(self) -> &'static str {
        match self {
            Self::Both => "tur+eng",
            Self::Turkish => "tur",
            Self::English => "eng",
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            shortcut: DEFAULT_SHORTCUT.into(),
            copy_on_select: false,
            quick_save: false,
            save_format: SaveFormat::Png,
            jpeg_quality: 90,
            save_directory: None,
            ocr_language: OcrLanguage::Both,
        }
    }
}

fn parse_shortcut(text: &str) -> Result<Shortcut, String> {
    if text.is_empty() || text.len() > 100 {
        return Err("Geçerli bir kısayol seç.".into());
    }
    text.parse::<Shortcut>().map_err(|_| "Bu tuş kısayol olarak kullanılamıyor.".into())
}

impl Preferences {
    fn from_disk(data: &[u8]) -> Option<Self> {
        let mut value: serde_json::Value = serde_json::from_slice(data).ok()?;
        if value.get("shortcut").is_none() {
            if let Some(old) = value.get("shortcutKey").and_then(|v| v.as_str()) {
                let shortcut = format!("CommandOrControl+Shift+{old}");
                if parse_shortcut(&shortcut).is_ok() {
                    value.as_object_mut()?.insert("shortcut".into(), shortcut.into());
                }
            }
        }
        let mut prefs = serde_json::from_value::<Self>(value).ok()?;
        if parse_shortcut(&prefs.shortcut).is_err() {
            prefs.shortcut = DEFAULT_SHORTCUT.into();
        }
        prefs.jpeg_quality = prefs.jpeg_quality.clamp(50, 100);
        Some(prefs)
    }

    fn load(app: &AppHandle) -> Self {
        config_path(app)
            .ok()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|data| Self::from_disk(&data))
            .unwrap_or_default()
    }

    fn write(&self, app: &AppHandle) -> Result<(), String> {
        self.write_to(&config_path(app)?)
    }

    fn write_to(&self, path: &std::path::Path) -> Result<(), String> {
        let directory = path.parent().ok_or("Ayar klasörü bulunamadı.")?;
        let error = |_| "Ayarlar diske yazılamadı.".to_string();
        std::fs::create_dir_all(directory).map_err(error)?;
        let mut file = tempfile::NamedTempFile::new_in(directory).map_err(error)?;
        serde_json::to_writer_pretty(&mut file, self)
            .map_err(|_| "Ayarlar hazırlanamadı.")?;
        file.flush().map_err(error)?;
        file.persist(path).map_err(|_| "Ayarlar diske yazılamadı.")?;
        Ok(())
    }
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|directory| directory.join("preferences.json"))
        .map_err(|_| "Ayar klasörü bulunamadı.".into())
}

pub struct Settings(Mutex<(Preferences, bool)>);

impl Settings {
    pub fn start(app: &AppHandle) -> Self {
        let prefs = Preferences::load(app);
        let registered = crate::register_capture_shortcut(app, &prefs.shortcut).is_ok();
        if !registered {
            eprintln!("Global shortcut unavailable; use the tray menu.");
        }
        Self(Mutex::new((prefs, registered)))
    }

    pub fn preferences(&self) -> Preferences {
        self.0.lock().map(|state| state.0.clone()).unwrap_or_default()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSnapshot {
    preferences: Preferences,
    shortcut_available: bool,
}

fn ensure_settings(window: &WebviewWindow) -> Result<(), String> {
    if window.label() != "settings" {
        return Err("Bu işlem yalnızca Ayarlar penceresinde kullanılabilir.".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn get_preferences(window: WebviewWindow) -> Result<SettingsSnapshot, String> {
    ensure_settings(&window)?;
    let state = window.state::<Settings>();
    let current = state.0.lock().map_err(|_| "Ayarlar okunamadı.")?;
    Ok(SettingsSnapshot { preferences: current.0.clone(), shortcut_available: current.1 })
}

#[tauri::command]
pub async fn save_preferences(
    app: AppHandle,
    window: WebviewWindow,
    preferences: Preferences,
) -> Result<SettingsSnapshot, String> {
    ensure_settings(&window)?;
    let new_key = parse_shortcut(&preferences.shortcut)?;
    if !(50..=100).contains(&preferences.jpeg_quality) {
        return Err("JPEG kalitesi %50 ile %100 arasında olmalı.".into());
    }
    if preferences.quick_save && preferences.save_directory.is_none() {
        return Err("Doğrudan kaydetmek için önce bir klasör seç.".into());
    }
    if let Some(directory) = &preferences.save_directory {
        if !directory.is_absolute() || !directory.is_dir() {
            return Err("Kayıt klasörü bulunamadı. Başka bir klasör seç.".into());
        }
    }
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Settings>();
        let mut current = state.0.lock().map_err(|_| "Ayarlar okunamadı.")?;
        let old = current.0.shortcut.clone();
        let new = &preferences.shortcut;
        let was_registered = current.1;
        let equivalent = parse_shortcut(&old).is_ok_and(|key| key == new_key);
        let changed = !equivalent || (!was_registered && current.0 == preferences);
        if changed {
            crate::register_capture_shortcut(&app, new)
                .map_err(|_| "Bu kısayol kullanılamıyor. Başka bir tuş seç.".to_string())?;
            if was_registered && crate::unregister_capture_shortcut(&app, &old).is_err() {
                let _ = crate::unregister_capture_shortcut(&app, new);
                return Err("Önceki kısayol kaldırılamadı. Ayarlar değişmedi.".into());
            }
        }
        if let Err(error) = preferences.write(&app) {
            if changed {
                let _ = crate::unregister_capture_shortcut(&app, new);
                current.1 = was_registered && crate::register_capture_shortcut(&app, &old).is_ok();
            }
            return Err(error);
        }
        let shortcut_available = was_registered || changed;
        *current = (preferences.clone(), shortcut_available);
        Ok(SettingsSnapshot { preferences, shortcut_available })
    })
    .await
    .map_err(|_| "Ayarlar kaydedilemedi.".to_string())?
}

#[tauri::command]
pub async fn choose_save_directory(window: WebviewWindow) -> Result<Option<PathBuf>, String> {
    ensure_settings(&window)?;
    let app = window.app_handle();
    let current = app.state::<Settings>().preferences();
    let mut picker = app.dialog().file().set_title("Kayıt klasörü seç").set_parent(&window);
    if let Some(directory) = current.save_directory.filter(|p| p.is_dir()) {
        picker = picker.set_directory(directory);
    }
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    picker.pick_folder(move |folder| { let _ = tx.try_send(folder); });
    tauri::async_runtime::spawn_blocking(move || {
        rx.recv()
            .map_err(|_| "Klasör seçici kapanırken hata oluştu.".to_string())?
            .map(|folder| folder.into_path().map_err(|_| "Klasör yolu geçersiz.".to_string()))
            .transpose()
    })
    .await
    .map_err(|_| "Klasör seçilemedi.".to_string())?
}

#[cfg(all(windows, debug_assertions))]
pub fn verify_windows_preview(app: &AppHandle) -> Result<(), String> {
    let fixture = tempfile::tempdir().map_err(|error| error.to_string())?;
    let path = fixture.path().join("preferences.json");
    let prefs = Preferences {
        shortcut: "Numpad5".into(),
        save_directory: Some(fixture.path().to_path_buf()),
        quick_save: true,
        copy_on_select: true,
        save_format: SaveFormat::Jpeg,
        jpeg_quality: 84,
        ..Preferences::default()
    };
    prefs.write_to(&path)?;
    let data = std::fs::read(path).map_err(|error| error.to_string())?;
    if Preferences::from_disk(&data).as_ref() != Some(&prefs)
        || parse_shortcut("Numpad5")? == parse_shortcut("Digit5")? {
        return Err("Preference round-trip or keypad identity mismatch.".into());
    }
    crate::register_capture_shortcut(app, &prefs.shortcut)?;
    let alias_result = crate::windows_keypad::verify_alias_is_reserved();
    crate::unregister_capture_shortcut(app, &prefs.shortcut)?;
    alias_result?;

    crate::save_unique(fixture.path(), "Capture", "png", b"first")?;
    crate::save_unique(fixture.path(), "Capture", "png", b"second")?;
    let first = std::fs::read(fixture.path().join("Capture.png")).map_err(|error| error.to_string())?;
    let second = std::fs::read(fixture.path().join("Capture-1.png")).map_err(|error| error.to_string())?;
    if first != b"first" || second != b"second" {
        return Err("Quick save overwrote an earlier file.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migration_preserves_existing_preferences() {
        let old = br#"{"shortcutKey":"7","saveDirectory":"/captures","ocrLanguage":"turkish"}"#;
        let prefs = Preferences::from_disk(old).unwrap();
        assert_eq!(prefs.shortcut, "CommandOrControl+Shift+7");
        assert_eq!(prefs.save_directory, Some(PathBuf::from("/captures")));
        assert_eq!(prefs.ocr_language, OcrLanguage::Turkish);
        assert_eq!(prefs.save_format, SaveFormat::Png);
        assert!(!prefs.quick_save);
    }

    #[test]
    fn bare_numpad_and_top_row_are_distinct_and_persist() {
        assert_ne!(parse_shortcut("Numpad5").unwrap(), parse_shortcut("Digit5").unwrap());
        assert!(parse_shortcut("PrintScreen").is_ok());
        assert!(parse_shortcut("Alt+F8").is_ok());
        assert!(parse_shortcut("Control+Shift").is_err());
        let prefs = Preferences { shortcut: "Numpad5".into(), ..Preferences::default() };
        let saved = serde_json::to_vec(&prefs).unwrap();
        assert_eq!(Preferences::from_disk(&saved).unwrap(), prefs);
    }
}
