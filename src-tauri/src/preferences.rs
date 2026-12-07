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
    pub fullscreen_shortcut: Option<String>,
    pub remember_selection: bool,
    pub include_cursor: bool,
    pub interface_language: InterfaceLanguage,
    pub copy_on_select: bool,
    pub quick_save: bool,
    pub save_format: SaveFormat,
    pub jpeg_quality: u8,
    pub save_directory: Option<PathBuf>,
    pub ocr_language: OcrLanguage,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InterfaceLanguage {
    #[default]
    Turkish,
    English,
}

impl InterfaceLanguage {
    pub fn label(self, tr: &'static str, en: &'static str) -> &'static str {
        match self { Self::Turkish => tr, Self::English => en }
    }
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
    Japanese,
    Korean,
    #[serde(rename = "chineseSimplified")]
    ChineseSimplified,
    #[serde(rename = "chineseTraditional")]
    ChineseTraditional,
}

impl OcrLanguage {
    pub fn tesseract(self) -> &'static str {
        match self {
            Self::Both => "tur+eng",
            Self::Turkish => "tur",
            Self::English => "eng",
            Self::Japanese => "jpn",
            Self::Korean => "kor",
            Self::ChineseSimplified => "chi_sim",
            Self::ChineseTraditional => "chi_tra",
        }
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            shortcut: DEFAULT_SHORTCUT.into(),
            fullscreen_shortcut: None,
            remember_selection: false,
            include_cursor: false,
            interface_language: InterfaceLanguage::Turkish,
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
        if prefs.fullscreen_shortcut.as_deref().is_some_and(|key| {
            parse_shortcut(key).map_or(true, |full| parse_shortcut(&prefs.shortcut).is_ok_and(|area| area == full))
        }) {
            prefs.fullscreen_shortcut = None;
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

pub struct Settings(Mutex<(Preferences, [bool; 2])>);

impl Settings {
    pub fn start(app: &AppHandle) -> Self {
        let prefs = Preferences::load(app);
        let registered = crate::register_shortcut(app, &prefs.shortcut, false).is_ok();
        if !registered {
            eprintln!("Global shortcut unavailable; use the tray menu.");
        }
        let full = prefs.fullscreen_shortcut.as_deref()
            .is_some_and(|key| crate::register_shortcut(app, key, true).is_ok());
        Self(Mutex::new((prefs, [registered, full])))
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
    fullscreen_shortcut_available: bool,
}

pub(crate) fn ensure_settings(window: &WebviewWindow) -> Result<(), String> {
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
    Ok(SettingsSnapshot { preferences: current.0.clone(), shortcut_available: current.1[0], fullscreen_shortcut_available: current.1[1] })
}

#[tauri::command]
pub async fn save_preferences(
    app: AppHandle,
    window: WebviewWindow,
    preferences: Preferences,
) -> Result<SettingsSnapshot, String> {
    ensure_settings(&window)?;
    crate::ocr::ensure_language_installed(&app, preferences.ocr_language)?;
    let language = window.state::<Settings>().preferences().interface_language;
    let l = move |tr, en| language.label(tr, en);
    let invalid = |_| l("Bu tuş kısayol olarak kullanılamıyor.", "This key cannot be used as a shortcut.");
    let area = parse_shortcut(&preferences.shortcut).map_err(invalid)?;
    let full = preferences.fullscreen_shortcut.as_deref().map(parse_shortcut).transpose().map_err(invalid)?;
    if full == Some(area) {
        return Err(l("İki işlem için farklı kısayollar seç.", "Choose different shortcuts for the two actions.").into());
    }
    if !(50..=100).contains(&preferences.jpeg_quality) {
        return Err(l("JPEG kalitesi %50 ile %100 arasında olmalı.", "JPEG quality must be between 50% and 100%.").into());
    }
    if (preferences.quick_save || full.is_some()) && preferences.save_directory.is_none() {
        return Err(l("Doğrudan kaydetmek için önce bir klasör seç.", "Choose a save folder before enabling direct save.").into());
    }
    if let Some(directory) = &preferences.save_directory {
        if !directory.is_absolute() || !directory.is_dir() {
            return Err(l("Kayıt klasörü bulunamadı. Başka bir klasör seç.", "The save folder was not found. Choose another folder.").into());
        }
    }
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Settings>();
        let mut current = state.0.lock().map_err(|_| "Ayarlar okunamadı.")?;
        let old = [Some(current.0.shortcut.as_str()), current.0.fullscreen_shortcut.as_deref()];
        let new = [Some(preferences.shortcut.as_str()), preferences.fullscreen_shortcut.as_deref()];
        let available = current.1;
        let changed = std::array::from_fn::<_, 2, _>(|i| {
            let key = |value: Option<&str>| value.and_then(|value| parse_shortcut(value).ok());
            key(old[i]) != key(new[i]) || (new[i].is_some() && !available[i])
        });
        let mut removed = [false; 2];
        let mut added = [false; 2];
        let result = (|| -> Result<(), String> {
            for i in 0..2 {
                if changed[i] && available[i] {
                    crate::unregister_shortcut(&app, old[i].unwrap(), i == 1)
                        .map_err(|_| l("Önceki kısayol kaldırılamadı.", "The previous shortcut could not be removed."))?;
                    removed[i] = true;
                }
            }
            for i in 0..2 {
                if changed[i] {
                    if let Some(key) = new[i] {
                        crate::register_shortcut(&app, key, i == 1)
                            .map_err(|_| l("Bu kısayol kullanılamıyor. Başka bir tuş seç.", "That shortcut is unavailable. Choose another key."))?;
                        added[i] = true;
                    }
                }
            }
            preferences.write(&app).map_err(|_| l("Ayarlar diske yazılamadı.", "Settings could not be written to disk."))?;
            Ok(())
        })();
        if let Err(error) = result {
            let mut restored = available;
            for i in 0..2 {
                if added[i] { let _ = crate::unregister_shortcut(&app, new[i].unwrap(), i == 1); }
            }
            for i in 0..2 {
                if removed[i] { restored[i] = crate::register_shortcut(&app, old[i].unwrap(), i == 1).is_ok(); }
            }
            current.1 = restored;
            return Err(error);
        }
        let available = std::array::from_fn(|i| if changed[i] { added[i] } else { available[i] });
        *current = (preferences.clone(), available);
        drop(current);
        if !preferences.remember_selection {
            crate::clear_remembered_selection(&app);
        }
        crate::refresh_language(&app, preferences.interface_language);
        Ok(SettingsSnapshot { preferences, shortcut_available: available[0], fullscreen_shortcut_available: available[1] })
    })
    .await
    .map_err(|_| "Ayarlar kaydedilemedi.".to_string())?
}

#[tauri::command]
pub async fn choose_save_directory(window: WebviewWindow) -> Result<Option<PathBuf>, String> {
    ensure_settings(&window)?;
    let app = window.app_handle();
    let current = app.state::<Settings>().preferences();
    let mut picker = app.dialog().file().set_title(current.interface_language.label("Kayıt klasörü seç", "Choose a save folder")).set_parent(&window);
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
        fullscreen_shortcut: Some("Insert".into()),
        remember_selection: true,
        include_cursor: true,
        interface_language: InterfaceLanguage::English,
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
    crate::register_shortcut(app, &prefs.shortcut, false)?;
    crate::register_shortcut(app, "Insert", true)?;
    let alias_result = crate::windows_keypad::verify_alias_is_reserved();
    crate::unregister_shortcut(app, "Insert", true)?;
    crate::unregister_shortcut(app, &prefs.shortcut, false)?;
    alias_result?;

    // Exercise the move from area capture to full screen with the same key.
    // Both native reservations must be reusable for the second action.
    crate::register_shortcut(app, &prefs.shortcut, true)?;
    let alias_result = crate::windows_keypad::verify_alias_is_reserved();
    crate::unregister_shortcut(app, &prefs.shortcut, true)?;
    alias_result?;
    let jpeg = crate::encode_fullscreen(image::RgbaImage::new(19, 13), &prefs)?;
    assert_eq!(image::load_from_memory(&jpeg).map_err(|e| e.to_string())?.width(), 19);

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
        assert!(!prefs.include_cursor);
        assert!(!prefs.remember_selection);
        assert_eq!(prefs.fullscreen_shortcut, None);
        assert_eq!(prefs.interface_language, InterfaceLanguage::Turkish);
    }

    #[test]
    fn conflicting_fullscreen_key_does_not_displace_the_area_key() {
        let src = br#"{"shortcut":"Numpad5","fullscreenShortcut":"Numpad5","interfaceLanguage":"english","ocrLanguage":"turkish"}"#;
        let prefs = Preferences::from_disk(src).unwrap();
        assert_eq!(prefs.shortcut, "Numpad5");
        assert_eq!(prefs.fullscreen_shortcut, None);
        assert_eq!(prefs.interface_language, InterfaceLanguage::English);
        assert_eq!(prefs.ocr_language, OcrLanguage::Turkish);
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
