//! Windows-only touches for the Slint window: the app icon (the Gravingine logo, scaled to
//! each size Windows asks for), which icon font is installed, and a title bar
//! tinted to match the window background.

use std::sync::OnceLock;

use winapi::shared::minwindef::DWORD;
use winapi::shared::windef::{HBITMAP, HFONT, HICON, HWND};
use winapi::um::wingdi::*;
use winapi::um::winuser::*;

type Rgb = (u8, u8, u8);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Restore the window if it's minimized and bring it to the front. (Windows only lets it take
/// the foreground when allowed: the copy of the app that forwarded paths allows it.)
pub fn bring_to_front(hwnd: HWND) {
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
    }
}

/// The installed icon font: Segoe Fluent Icons (Windows 11) or Segoe MDL2 Assets (Windows 10).
pub fn icon_font_face() -> &'static str {
    static FACE: OnceLock<&'static str> = OnceLock::new();
    FACE.get_or_init(|| {
        for face in ["Segoe Fluent Icons", "Segoe MDL2 Assets"] {
            unsafe {
                let font = create_font(face, 16);
                let dc = CreateCompatibleDC(std::ptr::null_mut());
                let old = SelectObject(dc, font as _);
                let mut buf = [0u16; 64];
                let n = GetTextFaceW(dc, buf.len() as i32, buf.as_mut_ptr());
                SelectObject(dc, old);
                DeleteDC(dc);
                DeleteObject(font as _);
                if n > 0 && String::from_utf16_lossy(&buf[..(n as usize - 1)]).eq_ignore_ascii_case(face) {
                    return face;
                }
            }
        }
        "Segoe MDL2 Assets"
    })
}

unsafe fn create_font(face: &str, height: i32) -> HFONT {
    let face = wide(face);
    unsafe {
        CreateFontW(
            -height, 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET, OUT_TT_PRECIS, CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY, DEFAULT_PITCH, face.as_ptr(),
        )
    }
}

/// A zeroed top-down 32-bit DIB section.
unsafe fn dib(size: i32) -> (winapi::shared::windef::HDC, HBITMAP, *mut u8) {
    unsafe {
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = size;
        info.bmiHeader.biHeight = -size;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut winapi::ctypes::c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        (dc, bmp, bits as *mut u8)
    }
}

/// Build an HICON from straight-alpha BGRA rows.
fn icon_from_bgra(size: i32, bgra: &[u8]) -> HICON {
    unsafe {
        let (dc, color, bits) = dib(size);
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits, bgra.len());
        let mask_bits = vec![0u8; (((size + 15) / 16) * 2 * size) as usize];
        let mask = CreateBitmap(size, size, 1, 1, mask_bits.as_ptr() as _);
        let mut info = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
        let icon = CreateIconIndirect(&mut info);
        DeleteObject(mask as _);
        DeleteObject(color as _);
        DeleteDC(dc);
        icon
    }
}

/// The app icon: the Gravingine logo at the exact pixel size Windows asks for.
fn app_icon(physical_size: i32) -> HICON {
    let size = physical_size.max(16);
    icon_from_bgra(size, &logo_bgra(size as u32))
}

/// The Gravingine logo (256 x 256, the largest image in res/gravingine.ico) scaled to `size` x
/// `size` straight-alpha BGRA pixels, top row first.
fn logo_bgra(size: u32) -> Vec<u8> {
    let png = include_bytes!("../res/gravingine-logo.png");
    let mut logo = image::load_from_memory_with_format(png, image::ImageFormat::Png).expect("the logo is a PNG").to_rgba8();
    // Scaled with premultiplied alpha, so clear pixels don't darken the edge of the circle.
    for px in logo.pixels_mut() {
        let a = px.0[3] as u32;
        for c in &mut px.0[..3] {
            *c = ((*c as u32 * a + 127) / 255) as u8;
        }
    }
    let scaled = image::imageops::resize(&logo, size, size, image::imageops::FilterType::Lanczos3);
    let mut bgra = scaled.into_raw();
    for px in bgra.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        for c in &mut px[..3] {
            *c = (*c as u32 * 255).checked_div(a).unwrap_or(0).min(255) as u8;
        }
        px.swap(0, 2);
    }
    bgra
}

/// Set the window's title bar / taskbar / Alt+Tab icons.
pub fn set_window_icon(hwnd: HWND) {
    unsafe {
        let small = app_icon(GetSystemMetrics(SM_CXSMICON));
        let big = app_icon(GetSystemMetrics(SM_CXICON));
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small as isize);
        SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big as isize);
    }
}

/// Dark or light title bar, tinted to the window background `bg` (Windows 11).
pub fn tint_title_bar(hwnd: HWND, dark: bool, bg: Rgb, fg: Rgb) {
    use winapi::um::dwmapi::DwmSetWindowAttribute;
    const DWMWA_USE_IMMERSIVE_DARK_MODE: DWORD = 20;
    const DWMWA_CAPTION_COLOR: DWORD = 35;
    const DWMWA_TEXT_COLOR: DWORD = 36;
    let colorref = |c: Rgb| c.0 as DWORD | (c.1 as DWORD) << 8 | (c.2 as DWORD) << 16;
    unsafe {
        let set = |attr: DWORD, value: DWORD| {
            DwmSetWindowAttribute(hwnd, attr, &value as *const _ as _, std::mem::size_of::<DWORD>() as DWORD);
        };
        set(DWMWA_USE_IMMERSIVE_DARK_MODE, dark as DWORD);
        set(DWMWA_CAPTION_COLOR, colorref(bg));
        set(DWMWA_TEXT_COLOR, colorref(fg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logo_is_an_orange_circle_with_clear_corners() {
        for size in [16, 20, 32, 40] {
            let bgra = logo_bgra(size);
            assert_eq!(bgra.len(), (size * size * 4) as usize);
            let pixel = |x: u32, y: u32| &bgra[((y * size + x) * 4) as usize..][..4];
            assert_eq!(pixel(0, 0)[3], 0);
            assert_eq!(pixel(size - 1, size - 1)[3], 0);
            // Near the top: solid (the artwork's alpha is 253 there), and more red than blue
            // (so the channels aren't swapped).
            let top = pixel(size / 2, size / 8);
            assert!(top[3] >= 250, "{top:?}");
            assert!(top[2] > 200 && top[0] < 100, "{top:?}");
        }
    }
}
