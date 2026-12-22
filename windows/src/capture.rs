//! Chụp màn hình chính bằng GDI BitBlt (AD-3).

use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

/// Ảnh đóng băng BGRA 32 bit, top-down, theo px vật lý. Chỉ nằm trong RAM (AD-5).
pub struct Frozen {
    pub bgra: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

pub fn grab() -> Option<Frozen> {
    unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        if w <= 0 || h <= 0 {
            return None;
        }
        let screen = GetDC(None);
        if screen.is_invalid() {
            return None;
        }
        let mem = CreateCompatibleDC(Some(screen));
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let result = CreateDIBSection(Some(mem), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
            .ok()
            .and_then(|dib| {
                let old = SelectObject(mem, dib.into());
                let ok = BitBlt(mem, 0, 0, w, h, Some(screen), 0, 0, SRCCOPY | CAPTUREBLT).is_ok();
                SelectObject(mem, old);
                let len = (w * h * 4) as usize;
                let out = ok.then(|| {
                    let mut v = std::slice::from_raw_parts(bits as *const u8, len).to_vec();
                    v.iter_mut().skip(3).step_by(4).for_each(|a| *a = 255);
                    Frozen {
                        bgra: v,
                        w: w as u32,
                        h: h as u32,
                    }
                });
                let _ = DeleteObject(dib.into());
                out
            });
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        result
    }
}
