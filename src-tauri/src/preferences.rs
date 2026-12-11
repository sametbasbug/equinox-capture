use crate::{ShortcutAction, SHORTCUT_ACTIONS};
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
    pub window_shortcut: Option<String>,
    pub remember_selection: bool,
    pub include_cursor: bool,
    pub interface_language: InterfaceLanguage,
    pub copy_on_select: bool,
    pub quick_save: bool,
    pub save_format: SaveFormat,
    pub filename_mode: FilenameMode,
    pub filename_prefix: String,
    pub jpeg_quality: u8,
    pub save_directory: Option<PathBuf>,
    pub ocr_language: OcrLanguage,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InterfaceLanguage {
    Turkish,
    #[default]
    English,
}

impl InterfaceLanguage {
    fn system() -> Self {
        #[cfg(target_os = "macos")]
        {
            extern "C" { fn capture_prefers_turkish() -> bool; }
            if unsafe { capture_prefers_turkish() } { return Self::Turkish; }
        }
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            extern "system" {
                fn GetUserPreferredUILanguages(flags: u32, count: *mut u32, names: *mut u16, size: *mut u32) -> i32;
            }
            const MUI_LANGUAGE_NAME: u32 = 0x8;
            let (mut count, mut size) = (0, 0);
            if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size) } != 0
                && (1..=32768).contains(&size)
            {
                let mut names = vec![0; size as usize];
                if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut size) } != 0 {
                    for name in names.split(|unit| *unit == 0).filter(|name| !name.is_empty()) {
                        let locale = String::from_utf16_lossy(name);
                        match locale.split('-').next().unwrap_or("").to_ascii_lowercase().as_str() {
                            "tr" => return Self::Turkish,
                            "en" => return Self::English,
                            _ => {}
                        }
                    }
                }
            }
        }
        Self::English
    }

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
pub enum FilenameMode {
    #[default]
    Timestamp,
    Numbered,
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
            window_shortcut: None,
            remember_selection: false,
            include_cursor: false,
            interface_language: InterfaceLanguage::system(),
            copy_on_select: false,
            quick_save: false,
            save_format: SaveFormat::Png,
            filename_mode: FilenameMode::Timestamp,
            filename_prefix: crate::naming::DEFAULT_PREFIX.into(),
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
        if prefs.window_shortcut.as_deref().is_some_and(|key| {
            parse_shortcut(key).map_or(true, |win| [Some(prefs.shortcut.as_str()), prefs.fullscreen_shortcut.as_deref()]
                .into_iter().flatten().any(|reserved| parse_shortcut(reserved).is_ok_and(|r| r == win)))
        }) { prefs.window_shortcut = None; }
        prefs.jpeg_quality = prefs.jpeg_quality.clamp(50, 100);
        if !crate::naming::valid_prefix(&prefs.filename_prefix) {
            prefs.filename_prefix = crate::naming::DEFAULT_PREFIX.into();
        }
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

pub struct Settings(Mutex<(Preferences, [bool; 3])>);

impl Settings {
    pub fn start(app: &AppHandle) -> Self {
        let prefs = Preferences::load(app);
        let registered = crate::register_shortcut(app, &prefs.shortcut, ShortcutAction::Area).is_ok();
        if !registered {
            eprintln!("Global shortcut unavailable; use the tray menu.");
        }
        let full = prefs.fullscreen_shortcut.as_deref()
            .is_some_and(|key| crate::register_shortcut(app, key, ShortcutAction::Fullscreen).is_ok());
        let win = prefs.window_shortcut.as_deref()
            .is_some_and(|key| crate::register_shortcut(app, key, ShortcutAction::Window).is_ok());
        Self(Mutex::new((prefs, [registered, full, win])))
    }

    pub fn preferences(&self) -> Preferences {
        self.0.lock().map(|state| state.0.clone()).unwrap_or_default()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsSnapshot {
    preferences: Preferences,
    default_interface_language: InterfaceLanguage,
    startup: crate::startup::Status,
    shortcut_available: bool,
    fullscreen_shortcut_available: bool,
    window_shortcut_available: bool,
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
    Ok(SettingsSnapshot { default_interface_language: InterfaceLanguage::system(), startup: crate::startup::status(window.app_handle()), preferences: current.0.clone(), shortcut_available: current.1[0], fullscreen_shortcut_available: current.1[1], window_shortcut_available: current.1[2] })
}

#[tauri::command]
pub async fn save_preferences(
    app: AppHandle,
    window: WebviewWindow,
    mut preferences: Preferences,
    start_at_login: Option<bool>,
) -> Result<SettingsSnapshot, String> {
    ensure_settings(&window)?;
    crate::ocr::ensure_language_installed(&app, preferences.ocr_language)?;
    let language = window.state::<Settings>().preferences().interface_language;
    let l = move |tr, en| language.label(tr, en);
    let invalid = |_| l("Bu tuş kısayol olarak kullanılamıyor.", "This key cannot be used as a shortcut.");
    let area = parse_shortcut(&preferences.shortcut).map_err(invalid)?;
    let full = preferences.fullscreen_shortcut.as_deref().map(parse_shortcut).transpose().map_err(invalid)?;
    let win = preferences.window_shortcut.as_deref().map(parse_shortcut).transpose().map_err(invalid)?;
    if full == Some(area) || win == Some(area) || (win.is_some() && win == full) {
        return Err(l("Her işlem için farklı bir kısayol seç.", "Choose a different shortcut for each action.").into());
    }
    if !(50..=100).contains(&preferences.jpeg_quality) {
        return Err(l("JPEG kalitesi %50 ile %100 arasında olmalı.", "JPEG quality must be between 50% and 100%.").into());
    }
    preferences.filename_prefix = preferences.filename_prefix.trim().to_owned();
    if !crate::naming::valid_prefix(&preferences.filename_prefix) {
        if preferences.filename_mode == FilenameMode::Numbered {
            return Err(l("Dosya adı olarak geçerli bir özel ad yaz.", "Enter a valid custom filename.").into());
        }
        preferences.filename_prefix = crate::naming::DEFAULT_PREFIX.into();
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
        let old = [Some(current.0.shortcut.as_str()), current.0.fullscreen_shortcut.as_deref(), current.0.window_shortcut.as_deref()];
        let new = [Some(preferences.shortcut.as_str()), preferences.fullscreen_shortcut.as_deref(), preferences.window_shortcut.as_deref()];
        let available = current.1;
        // A login-only edit must work even when another app owns the capture key.
        let retry_shortcuts = start_at_login.is_none() || current.0 != preferences;
        let changed = std::array::from_fn::<_, 3, _>(|i| {
            let key = |value: Option<&str>| value.and_then(|value| parse_shortcut(value).ok());
            key(old[i]) != key(new[i]) || (retry_shortcuts && new[i].is_some() && !available[i])
        });
        let previous_startup = start_at_login.map(|_| crate::startup::status(&app));
        let mut changed_startup = false;
        let mut removed = [false; 3];
        let mut added = [false; 3];
        let result = (|| -> Result<(), String> {
            for i in 0..3 {
                if changed[i] && available[i] {
                    crate::unregister_shortcut(&app, old[i].unwrap(), SHORTCUT_ACTIONS[i])
                        .map_err(|_| l("Önceki kısayol kaldırılamadı.", "The previous shortcut could not be removed."))?;
                    removed[i] = true;
                }
            }
            for i in 0..3 {
                if changed[i] {
                    if let Some(key) = new[i] {
                        crate::register_shortcut(&app, key, SHORTCUT_ACTIONS[i])
                            .map_err(|_| l("Bu kısayol kullanılamıyor. Başka bir tuş seç.", "That shortcut is unavailable. Choose another key."))?;
                        added[i] = true;
                    }
                }
            }
            if let (Some(desired), Some(previous)) = (start_at_login, previous_startup) {
                crate::startup::set(&app, desired).map_err(|_| l("Başlangıç ayarı değiştirilemedi.", "Could not change the startup setting."))?;
                changed_startup = previous.registered() != desired;
            }
            preferences.write(&app).map_err(|_| l("Ayarlar diske yazılamadı.", "Settings could not be written to disk."))?;
            Ok(())
        })();
        if let Err(error) = result {
            if changed_startup {
                if let Some(previous) = previous_startup {
                    let _ = crate::startup::set(&app, previous.registered());
                }
            }
            let mut restored = available;
            for i in 0..3 {
                if added[i] { let _ = crate::unregister_shortcut(&app, new[i].unwrap(), SHORTCUT_ACTIONS[i]); }
            }
            for i in 0..3 {
                if removed[i] { restored[i] = crate::register_shortcut(&app, old[i].unwrap(), SHORTCUT_ACTIONS[i]).is_ok(); }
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
        Ok(SettingsSnapshot { default_interface_language: InterfaceLanguage::system(), startup: crate::startup::status(&app), preferences, shortcut_available: available[0], fullscreen_shortcut_available: available[1], window_shortcut_available: available[2] })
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
