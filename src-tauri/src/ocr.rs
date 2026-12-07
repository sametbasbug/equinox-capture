use crate::preferences::{ensure_settings, OcrLanguage};
use image::{imageops::FilterType, ImageFormat, ImageReader};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    io::{Cursor, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use tauri::{AppHandle, Manager, WebviewWindow};

const MODEL_REVISION: &str = "87416418657359cb625c412a48b6e1d6d41c29bd";
const NOT_INSTALLED: &str = "Bu OCR dilini önce Ayarlar’dan indir.";
const STORE_ERROR: &str = "OCR dil dosyası kaydedilemedi.";
const DOWNLOAD_ERROR: &str = "Dil indirilemedi. Bağlantını kontrol edip tekrar dene.";
const INVALID_MODEL: &str = "İndirilen OCR dil dosyası doğrulanamadı.";
static DOWNLOADING: AtomicBool = AtomicBool::new(false);

struct Model {
    language: OcrLanguage,
    bytes: usize,
    sha256: &'static str,
}

const MODELS: [Model; 4] = [
    Model {
        language: OcrLanguage::Japanese,
        bytes: 2_471_260,
        sha256: "1f5de9236d2e85f5fdf4b3c500f2d4926f8d9449f28f5394472d9e8d83b91b4d",
    },
    Model {
        language: OcrLanguage::Korean,
        bytes: 1_677_415,
        sha256: "6b85e11d9bbf07863b97b3523b1b112844c43e713df8b66418a081fd1060b3b2",
    },
    Model {
        language: OcrLanguage::ChineseSimplified,
        bytes: 2_469_156,
        sha256: "a5fcb6f0db1e1d6d8522f39db4e848f05984669172e584e8d76b6b3141e1f730",
    },
    Model {
        language: OcrLanguage::ChineseTraditional,
        bytes: 2_366_642,
        sha256: "529c5b5797d64b126065cd55f2bb4c7fd7b15790798091b1ff259941a829330b",
    },
];

impl Model {
    fn filename(&self) -> String {
        format!("{}.traineddata", self.language.tesseract())
    }

    fn is_installed(&self, dir: &Path) -> bool {
        dir.join(self.filename())
            .metadata()
            .is_ok_and(|file| file.is_file() && file.len() == self.bytes as u64)
    }

    fn verify(&self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() != self.bytes || hex::encode(Sha256::digest(bytes)) != self.sha256 {
            return Err(INVALID_MODEL.into());
        }
        Ok(())
    }
}

fn model_for(language: OcrLanguage) -> Option<&'static Model> {
    MODELS.iter().find(|model| model.language == language)
}

fn model_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(|dir| dir.join("ocr").join(MODEL_REVISION))
        .map_err(|_| STORE_ERROR.into())
}

pub fn language_directory(
    app: &AppHandle,
    language: OcrLanguage,
) -> Result<Option<PathBuf>, String> {
    let Some(model) = model_for(language) else {
        return Ok(None);
    };
    let dir = model_dir(app)?;
    if !model.is_installed(&dir) {
        return Err(NOT_INSTALLED.into());
    }
    Ok(Some(dir))
}

pub fn ensure_language_installed(app: &AppHandle, language: OcrLanguage) -> Result<(), String> {
    language_directory(app, language).map(|_| ())
}

#[derive(Serialize)]
pub struct PackStatus {
    language: OcrLanguage,
    bytes: usize,
    installed: bool,
}

fn pack_status(model: &Model, dir: &Path) -> PackStatus {
    PackStatus {
        language: model.language,
        bytes: model.bytes,
        installed: model.is_installed(dir),
    }
}

#[tauri::command]
pub async fn ocr_language_packs(window: WebviewWindow) -> Result<Vec<PackStatus>, String> {
    ensure_settings(&window)?;
    let dir = model_dir(window.app_handle())?;
    Ok(MODELS
        .iter()
        .map(|model| pack_status(model, &dir))
        .collect())
}

struct DownloadGuard;
impl Drop for DownloadGuard {
    fn drop(&mut self) {
        DOWNLOADING.store(false, Ordering::Release);
    }
}

async fn install_model(dir: &Path, model: &Model) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|_| DOWNLOAD_ERROR)?;
    let mut response = client
        .get(format!(
            "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/{MODEL_REVISION}/{}",
            model.filename()
        ))
        .send()
        .await
        .map_err(|_| DOWNLOAD_ERROR)?;
    if !response.status().is_success() {
        return Err(DOWNLOAD_ERROR.into());
    }
    if response
        .content_length()
        .is_some_and(|len| len != model.bytes as u64)
    {
        return Err(INVALID_MODEL.into());
    }
    let mut bytes = Vec::with_capacity(model.bytes);
    while let Some(chunk) = response.chunk().await.map_err(|_| DOWNLOAD_ERROR)? {
        if chunk.len() > model.bytes - bytes.len() {
            return Err(INVALID_MODEL.into());
        }
        bytes.extend_from_slice(&chunk);
    }
    model.verify(&bytes)?;
    std::fs::create_dir_all(dir).map_err(|_| STORE_ERROR)?;
    let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|_| STORE_ERROR)?;
    file.write_all(&bytes).map_err(|_| STORE_ERROR)?;
    file.persist(dir.join(model.filename()))
        .map_err(|_| STORE_ERROR)?;
    Ok(())
}

#[tauri::command]
pub async fn download_ocr_language(
    window: WebviewWindow,
    language: OcrLanguage,
) -> Result<PackStatus, String> {
    ensure_settings(&window)?;
    let model = model_for(language).ok_or("Bu OCR dili zaten uygulamaya dahil.")?;
    let dir = model_dir(window.app_handle())?;
    if model.is_installed(&dir) {
        return Ok(pack_status(model, &dir));
    }
    DOWNLOADING
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .map_err(|_| "Başka bir OCR dili indiriliyor.")?;
    let _guard = DownloadGuard;
    install_model(&dir, model).await?;
    Ok(pack_status(model, &dir))
}

fn scale_dimensions(w: u32, h: u32) -> Option<(u32, u32)> {
    (w > 0 && h > 0 && w <= 1_600 && h <= 450 && w * h <= 400_000).then(|| (w * 2, h * 2))
}

/// OCR gets its own bounded resample. Image save/copy use the original pixels.
pub fn prepare_image(png: Vec<u8>) -> Vec<u8> {
    let reader = || ImageReader::with_format(Cursor::new(png.as_slice()), ImageFormat::Png);
    let Ok((width, height)) = reader().into_dimensions() else {
        return png;
    };
    let Some((width, height)) = scale_dimensions(width, height) else {
        return png;
    };
    let Ok(source) = reader().decode() else {
        return png;
    };
    let enlarged = source.resize_exact(width, height, FilterType::Lanczos3);
    let mut output = Cursor::new(Vec::new());
    match enlarged.write_to(&mut output, ImageFormat::Png) {
        Ok(()) => output.into_inner(),
        Err(_) => png,
    }
}

#[cfg(debug_assertions)]
pub async fn verify_optional_ocr(engine: PathBuf) -> Result<(), String> {
    let tmp = tempfile::tempdir().map_err(|error| error.to_string())?;
    // Exercise the same Windows Unicode paths used for installed language packs.
    let dir = tmp.path().join("Capture Türkçe 字");
    let samples: [(&[u8], &str); 4] = [
        (include_bytes!("../fixtures/ocr-jpn.png"), "日本語の文章"),
        (include_bytes!("../fixtures/ocr-kor.png"), "한국어문장"),
        (include_bytes!("../fixtures/ocr-chi_sim.png"), "简体中文"),
        (include_bytes!("../fixtures/ocr-chi_tra.png"), "繁體中文"),
    ];
    for (model, (png, sample)) in MODELS.iter().zip(samples) {
        if model.is_installed(&dir) {
            return Err("An optional pack was present before download.".into());
        }
        install_model(&dir, model).await?;
        if !model.is_installed(&dir) {
            return Err("The optional pack was not stored.".into());
        }
        let text =
            crate::recognize_text(engine.clone(), dir.clone(), png.to_vec(), model.language)?;
        let compact: String = text.chars().filter(|ch| !ch.is_whitespace()).collect();
        if !compact.contains(sample) {
            return Err(format!(
                "{} did not recognize the sample: {text}",
                model.filename()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resizes_small_selections_and_preserves_large_or_invalid_bytes() {
        fn png(w: u32, h: u32) -> Vec<u8> {
            let mut bytes = Cursor::new(Vec::new());
            image::DynamicImage::new_rgb8(w, h)
                .write_to(&mut bytes, ImageFormat::Png)
                .unwrap();
            bytes.into_inner()
        }
        let small = prepare_image(png(300, 100));
        let dimensions = ImageReader::with_format(Cursor::new(&small), ImageFormat::Png)
            .into_dimensions()
            .unwrap();
        assert_eq!(dimensions, (600, 200));
        for (w, h) in [(1920, 1080), (1601, 20), (100, 451), (1000, 401)] {
            let original = png(w, h);
            assert_eq!(prepare_image(original.clone()), original);
        }
        assert_eq!(prepare_image(vec![0]), vec![0]);
    }

    #[test]
    #[ignore = "requires network and a local Tesseract executable"]
    fn official_download_and_offline_recognition() {
        let bin = std::env::var_os("CAPTURE_TEST_TESSERACT").expect("Set CAPTURE_TEST_TESSERACT");
        tauri::async_runtime::block_on(verify_optional_ocr(PathBuf::from(bin))).unwrap();
    }

    #[test]
    fn pack_manifest_is_unambiguous_and_rejects_bad_bytes() {
        assert!(model_for(OcrLanguage::Both).is_none());
        let dir = tempfile::tempdir().unwrap();
        for model in &MODELS {
            let model_file = dir.path().join(model.filename());
            assert_ne!(model.filename(), "eng.traineddata");
            assert!(!model.is_installed(dir.path()));
            std::fs::write(&model_file, [0_u8]).unwrap();
            assert!(!model.is_installed(dir.path()));
            assert!(model.verify(&[0]).is_err());
            assert!(model.verify(&vec![0; model.bytes]).is_err());
        }
    }
}
