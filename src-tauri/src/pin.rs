// Pinned selections are native image surfaces, not WebViews. The only pixels
// supplied here are the crop already composited by the export renderer.
use crate::preferences::InterfaceLanguage;
use std::{
    io::Cursor,
    sync::atomic::{AtomicU64, Ordering},
};
const MAX_PIN_COST: u64 = 384 * 1024 * 1024;
static PIN_COST: AtomicU64 = AtomicU64::new(0);

// Include PNG storage, a decoded bitmap, and a floor for each native surface.
// The reservation stays with the window until it closes, including on failure.
struct Lease(u64);
impl Lease {
    fn reserve(pixels: u64, encoded: usize) -> Result<Self, String> {
        let cost = (pixels * 4 + encoded as u64).max(8 * 1024 * 1024);
        PIN_COST
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                used.checked_add(cost).filter(|&new| new <= MAX_PIN_COST)
            })
            .map(|_| Self(cost))
            .map_err(|_| "Yeni görüntü sabitlemek için önce bir sabit görüntüyü kapat.".to_owned())
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        release(self.0);
    }
}
extern "C" fn release(cost: u64) {
    PIN_COST.fetch_sub(cost, Ordering::Relaxed);
}
use tauri::WebviewWindow;

#[derive(Clone, Copy)]
pub struct Region {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Region {
    pub fn parse(raw: &str) -> Option<Self> {
        let mut it = raw.split(',');
        let mut read = || {
            it.next()?
                .parse::<f64>()
                .ok()
                .filter(|v| (0.0..=1.0).contains(v))
        };
        let (x, y, w, h) = (read()?, read()?, read()?, read()?);
        (it.next().is_none() && w > 0.0 && h > 0.0 && x + w <= 1.000001 && y + h <= 1.000001)
            .then_some(Self { x, y, w, h })
    }
}

pub async fn open(
    window: WebviewWindow,
    png: Vec<u8>,
    region: Region,
    language: InterfaceLanguage,
) -> Result<String, String> {
    let error = "Görüntü sabitlenemedi.";
    // Limit allocations before involving a platform image decoder.
    let (w, h) = image::ImageReader::with_format(Cursor::new(&png), image::ImageFormat::Png)
        .into_dimensions()
        .map_err(|_| error)?;
    if w == 0
        || h == 0
        || w > 16_384
        || h > 16_384
        || u64::from(w) * u64::from(h) > super::MAX_FRAME_PIXELS
    {
        return Err("Görüntü geçersiz veya çok büyük.".into());
    }
    let lease = Lease::reserve(u64::from(w) * u64::from(h), png.len())?;
    #[cfg(windows)]
    let bitmap = tauri::async_runtime::spawn_blocking(move || {
        let mut rgba = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
            .ok()?
            .into_rgba8()
            .into_raw();
        for pixel in rgba.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
        Some(windows::Bitmap {
            pixels: rgba,
            width: w as i32,
            height: h as i32,
            _lease: lease,
        })
    })
    .await
    .map_err(|_| error)?
    .ok_or(error)?;
    // AppKit and CreateWindowEx must run on the app's UI thread. The async
    // command waits outside it so an error leaves the editor intact.
    let (tx, mut rx) = tauri::async_runtime::channel(1);
    let source = window.clone();
    window
        .run_on_main_thread(move || {
            #[cfg(target_os = "macos")]
            let ok = source.ns_window().is_ok_and(|parent| unsafe {
                capture_show_pin(
                    parent,
                    png.as_ptr(),
                    png.len(),
                    region.x,
                    region.y,
                    region.w,
                    region.h,
                    matches!(language, InterfaceLanguage::English),
                    lease.0,
                    release,
                )
            });
            #[cfg(target_os = "macos")]
            if ok {
                std::mem::forget(lease);
            } // the panel now owns the reservation
            #[cfg(windows)]
            let ok = source.hwnd().is_ok_and(|parent| {
                windows::show(
                    parent.0,
                    bitmap,
                    region,
                    language,
                    source.scale_factor().unwrap_or(1.0),
                )
            });
            #[cfg(not(any(windows, target_os = "macos")))]
            let ok = false;
            let _ = tx.try_send(ok);
        })
        .map_err(|_| error)?;
    if rx.recv().await.unwrap_or(false) {
        Ok("Görüntü sabitlendi".into())
    } else {
        Err(error.into())
    }
}

#[cfg(target_os = "macos")]
extern "C" {
    fn capture_show_pin(
        parent: *mut std::ffi::c_void,
        png: *const u8,
        len: usize,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        english: bool,
        cost: u64,
        release: extern "C" fn(u64),
    ) -> bool;
}

#[cfg(windows)]
#[path = "windows_pin.rs"]
mod windows;
