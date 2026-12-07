// The callbacks run outside the event loop; no screenshot is persisted to disk.
use block2::RcBlock;
use core_graphics::{
    access::ScreenCaptureAccess,
    base::{kCGBitmapByteOrder32Big, kCGImageAlphaPremultipliedLast},
    color_space::CGColorSpace,
    context::CGContext,
    geometry::{CGPoint, CGRect, CGSize},
    image::CGImageRef,
};
use foreign_types::ForeignTypeRef;
use image::RgbaImage;
use objc2::{rc::Retained, AnyThread};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSArray, NSError};
use objc2_screen_capture_kit::{
    SCContentFilter, SCScreenshotManager, SCShareableContent, SCStreamConfiguration,
};
use std::{sync::mpsc::sync_channel, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(4);

pub fn screenshot(monitor: &xcap::Monitor, include_cursor: bool) -> Result<RgbaImage, String> {
    if !ScreenCaptureAccess.preflight() && !ScreenCaptureAccess.request() {
        return Err("Ekran Kaydı izni yok. Sistem Ayarları → Gizlilik ve Güvenlik → Ekran ve Sistem Sesi Kaydı bölümünden Equinox Capture’a izin ver.".into());
    }
    let id = monitor.id().map_err(|e| e.to_string())?;
    let (tx, rx) = sync_channel(1);
    let content_callback = RcBlock::new(
        move |content: *mut SCShareableContent, error: *mut NSError| {
            let result = if !error.is_null() {
                Err("Ekran listesi alınamadı.".to_string())
            } else {
                // The completion handler owns the borrow; retain until the caller has used it.
                unsafe { Retained::retain(content) }.ok_or("Ekran listesi boş.".into())
            };
            let _ = tx.try_send(result);
        },
    );
    unsafe { SCShareableContent::getShareableContentWithCompletionHandler(&content_callback) };
    let content = rx
        .recv_timeout(TIMEOUT)
        .map_err(|_| "Ekran listesi zamanında alınamadı.")??;
    let monitor_width = monitor.width().map_err(|e| e.to_string())?;
    let monitor_height = monitor.height().map_err(|e| e.to_string())?;
    let scale = monitor.scale_factor().map_err(|e| e.to_string())?;
    let config;
    let filter;
    unsafe {
        let displays = content.displays();
        let display = displays
            .iter()
            .find(|d| d.displayID() == id)
            .ok_or("Seçili ekran artık mevcut değil.")?;
        filter = SCContentFilter::initWithDisplay_excludingWindows(
            SCContentFilter::alloc(),
            &display,
            &NSArray::new(),
        );
        config = SCStreamConfiguration::new();
        config.setWidth((monitor_width as f32 * scale).round() as usize);
        config.setHeight((monitor_height as f32 * scale).round() as usize);
        config.setShowsCursor(include_cursor);
    }
    let (tx, rx) = sync_channel(1);
    let image_callback = RcBlock::new(move |raw: *mut CGImage, error: *mut NSError| {
        let result = if !error.is_null() || raw.is_null() {
            Err("macOS ekran görüntüsü veremedi.".into())
        } else {
            // Both libraries wrap the same CoreGraphics type; this borrow ends in the callback.
            let image = unsafe { CGImageRef::from_ptr(raw.cast()) }.to_owned();
            let (w, h) = (image.width(), image.height());
            if w == 0 || h == 0 || w.saturating_mul(h) > 64_000_000 {
                Err("Ekran boyutu desteklenmiyor.".into())
            } else {
                let mut bitmap = CGContext::create_bitmap_context(
                    None,
                    w,
                    h,
                    8,
                    w * 4,
                    &CGColorSpace::create_device_rgb(),
                    kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big,
                );
                bitmap.draw_image(
                    CGRect::new(&CGPoint::new(0.0, 0.0), &CGSize::new(w as f64, h as f64)),
                    &image,
                );
                RgbaImage::from_raw(w as u32, h as u32, bitmap.data().to_vec())
                    .ok_or("Piksel verisi okunamadı.".into())
            }
        };
        let _ = tx.try_send(result);
    });
    unsafe {
        SCScreenshotManager::captureImageWithFilter_configuration_completionHandler(
            &filter,
            &config,
            Some(&image_callback),
        );
    }
    rx.recv_timeout(TIMEOUT)
        .map_err(|_| "Ekran görüntüsü zamanında alınamadı.".into())
        .and_then(|value| value)
}
