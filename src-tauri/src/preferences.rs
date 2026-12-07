use serde::{Deserialize, Serialize};
use std::{io::Write, path::PathBuf, sync::Mutex};
use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::GlobalShortcutExt;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub shortcut_key: String,
    pub save_directory: Option<PathBuf>,
    pub ocr_language: OcrLanguage,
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
            shortcut_key: "2".into(),
            save_directory: None,
            ocr_language: OcrLanguage::Both,
        }
    }
}

fn valid_key(key: &str) -> bool {
    matches!(key.as_bytes(), [b'0'..=b'9' | b'A'..=b'Z'])
}

impl Preferences {
    fn shortcut(&self) -> String {
        format!("CommandOrControl+Shift+{}", self.shortcut_key)
    }

    fn load(app: &AppHandle) -> Self {
        config_path(app)
            .ok()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|data| serde_json::from_slice::<Self>(&data).ok())
            .filter(|prefs| valid_key(&prefs.shortcut_key))
            .unwrap_or_default()
    }

    fn write(&self, app: &AppHandle) -> Result<(), String> {
        let path = config_path(app)?;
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
        let registered = crate::register_capture_shortcut(app, &prefs.shortcut()).is_ok();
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
    if !valid_key(&preferences.shortcut_key) {
        return Err("Kısayol için A–Z veya 0–9 arasından bir tuş seç.".into());
    }
    if let Some(directory) = &preferences.save_directory {
        if !directory.is_absolute() || !directory.is_dir() {
            return Err("Kayıt klasörü bulunamadı. Başka bir klasör seç.".into());
        }
    }
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<Settings>();
        let mut current = state.0.lock().map_err(|_| "Ayarlar okunamadı.")?;
        let old = current.0.shortcut();
        let new = preferences.shortcut();
        let was_registered = current.1;
        let changed = !was_registered || old != new;
        if changed {
            crate::register_capture_shortcut(&app, &new)
                .map_err(|_| "Bu kısayol kullanılamıyor. Başka bir tuş seç.".to_string())?;
            if was_registered && app.global_shortcut().unregister(old.as_str()).is_err() {
                let _ = app.global_shortcut().unregister(new.as_str());
                return Err("Önceki kısayol kaldırılamadı. Ayarlar değişmedi.".into());
            }
        }
        if let Err(error) = preferences.write(&app) {
            if changed {
                let _ = app.global_shortcut().unregister(new.as_str());
                current.1 = was_registered && crate::register_capture_shortcut(&app, &old).is_ok();
            }
            return Err(error);
        }
        *current = (preferences.clone(), true);
        Ok(SettingsSnapshot { preferences, shortcut_available: true })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_round_trip() {
        let prefs: Preferences = serde_json::from_str("{}").unwrap();
        assert_eq!(prefs, Preferences::default());
        assert_eq!(prefs.shortcut(), "CommandOrControl+Shift+2");
        assert_eq!(prefs.ocr_language.tesseract(), "tur+eng");
        let other = Preferences {
            shortcut_key: "C".into(),
            save_directory: Some(PathBuf::from("Türkçe")),
            ocr_language: OcrLanguage::Turkish,
        };
        assert_eq!(serde_json::from_str::<Preferences>(&serde_json::to_string(&other).unwrap()).unwrap(), other);
    }

    #[test]
    fn shortcut_only_accepts_a_single_supported_key() {
        for key in ["C", "0", "9"] {
            assert!(valid_key(key));
        }
        for key in ["", "c", "Ç", "22", "Control+A"] {
            assert!(!valid_key(key));
        }
    }
}
