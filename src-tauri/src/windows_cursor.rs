// Optional Windows capture path: the desktop bitmap and the system cursor
// are composed on a DIB before the overlay is shown.
use image::RgbaImage;
use windows_sys::Win32::{
    Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC,
        SelectObject, BITMAPINFO, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, SRCCOPY,
    },
    UI::WindowsAndMessaging::{DrawIconEx, GetCursorInfo, GetIconInfo, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, ICONINFO},
};

pub fn capture(x: i32, y: i32, w: u32, h: u32) -> Option<RgbaImage> {
    if w == 0 || h == 0 || w > 16_384 || h > 16_384 || u64::from(w) * u64::from(h) > super::MAX_FRAME_PIXELS {
        return None;
    }
    unsafe {
        let desktop = GetDC(std::ptr::null_mut());
        if desktop.is_null() { return None; }
        let memory = CreateCompatibleDC(desktop);
        let result = if memory.is_null() { None } else {
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = std::mem::size_of_val(&info.bmiHeader) as u32;
            info.bmiHeader.biWidth = w as i32;
            info.bmiHeader.biHeight = -(h as i32);
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut pixels = std::ptr::null_mut();
            let bitmap = CreateDIBSection(desktop, &info, DIB_RGB_COLORS, &mut pixels, std::ptr::null_mut(), 0);
            let output = if bitmap.is_null() { None } else {
                let old = SelectObject(memory, bitmap);
                let image = if !old.is_null() && !pixels.is_null()
                    && BitBlt(memory, 0, 0, w as i32, h as i32, desktop, x, y, SRCCOPY | CAPTUREBLT) != 0
                {
                    let mut cursor: CURSORINFO = std::mem::zeroed();
                    cursor.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
                    let mut icon: ICONINFO = std::mem::zeroed();
                    if GetCursorInfo(&mut cursor) != 0 && cursor.flags == CURSOR_SHOWING
                        && GetIconInfo(cursor.hCursor, &mut icon) != 0 {
                        DrawIconEx(memory, cursor.ptScreenPos.x - x - icon.xHotspot as i32,
                            cursor.ptScreenPos.y - y - icon.yHotspot as i32, cursor.hCursor,
                            0, 0, 0, std::ptr::null_mut(), DI_NORMAL);
                        if !icon.hbmMask.is_null() { DeleteObject(icon.hbmMask); }
                        if !icon.hbmColor.is_null() { DeleteObject(icon.hbmColor); }
                    }
                    windows_sys::Win32::Graphics::Gdi::GdiFlush();
                    let mut rgba = std::slice::from_raw_parts(pixels.cast::<u8>(), w as usize * h as usize * 4).to_vec();
                    for pixel in rgba.chunks_exact_mut(4) { pixel.swap(0, 2); pixel[3] = 255; }
                    RgbaImage::from_raw(w, h, rgba)
                } else { None };
                if !old.is_null() { SelectObject(memory, old); }
                DeleteObject(bitmap);
                image
            };
            DeleteDC(memory);
            output
        };
        ReleaseDC(std::ptr::null_mut(), desktop);
        result
    }
}
