//! Ảnh kết quả và clipboard (AD-7).

use crate::capture::Frozen;
use crate::geom::Rect;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BITMAPV5HEADER, BI_RGB};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const CF_DIB: u32 = 8;
const CF_DIBV5: u32 = 17;
const LCS_SRGB: u32 = 0x7352_4742;

/// Ảnh kết quả BGRA top-down.
pub struct Image {
    pub bgra: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// Cắt phần Ảnh đóng băng trong Vùng chọn, giữ kích thước vật lý (REQ-67, REQ-69).
pub fn crop(f: &Frozen, r: &Rect) -> Image {
    let r = r.clamp(f.w as i32, f.h as i32);
    let (w, h) = (r.width(), r.height());
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for y in r.t..=r.b {
        let start = ((y as u32 * f.w + r.l as u32) * 4) as usize;
        bgra.extend_from_slice(&f.bgra[start..start + (w * 4) as usize]);
    }
    Image { bgra, w, h }
}

/// Điểm ảnh bottom-up cho DIB.
fn bottom_up(img: &Image) -> Vec<u8> {
    let row = (img.w * 4) as usize;
    img.bgra
        .chunks_exact(row)
        .rev()
        .flatten()
        .copied()
        .collect()
}

fn dib(img: &Image) -> Vec<u8> {
    let hdr = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: img.w as i32,
        biHeight: img.h as i32,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        biSizeImage: img.w * img.h * 4,
        ..Default::default()
    };
    let mut out = unsafe {
        std::slice::from_raw_parts(&hdr as *const _ as *const u8, size_of::<BITMAPINFOHEADER>())
    }
    .to_vec();
    out.extend(bottom_up(img));
    out
}

fn dibv5(img: &Image) -> Vec<u8> {
    let hdr = BITMAPV5HEADER {
        bV5Size: size_of::<BITMAPV5HEADER>() as u32,
        bV5Width: img.w as i32,
        bV5Height: img.h as i32,
        bV5Planes: 1,
        bV5BitCount: 32,
        bV5Compression: BI_RGB,
        bV5SizeImage: img.w * img.h * 4,
        bV5CSType: LCS_SRGB,
        bV5Intent: 4,
        ..Default::default()
    };
    let mut out = unsafe {
        std::slice::from_raw_parts(&hdr as *const _ as *const u8, size_of::<BITMAPV5HEADER>())
    }
    .to_vec();
    out.extend(bottom_up(img));
    out
}

unsafe fn global(bytes: &[u8]) -> Option<HGLOBAL> {
    let h = GlobalAlloc(GMEM_MOVEABLE, bytes.len()).ok()?;
    let p = GlobalLock(h) as *mut u8;
    if p.is_null() {
        let _ = GlobalFree(Some(h));
        return None;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
    let _ = GlobalUnlock(h);
    Some(h)
}

/// Đặt ảnh vào clipboard; thử 5 lần cách 20 ms khi clipboard bị khoá (REQ-85).
pub fn to_clipboard(owner: HWND, img: &Image) -> bool {
    unsafe {
        let opened = (0..5).any(|i| {
            if i > 0 {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            OpenClipboard(Some(owner)).is_ok()
        });
        if !opened {
            return false;
        }
        let mut ok = EmptyClipboard().is_ok();
        for (fmt, bytes) in [(CF_DIBV5, dibv5(img)), (CF_DIB, dib(img))] {
            match global(&bytes) {
                Some(h) if ok => {
                    if SetClipboardData(fmt, Some(HANDLE(h.0))).is_err() {
                        let _ = GlobalFree(Some(h));
                        ok = false;
                    }
                }
                Some(h) => {
                    let _ = GlobalFree(Some(h));
                }
                None => ok = false,
            }
        }
        let _ = CloseClipboard();
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frozen(w: u32, h: u32) -> Frozen {
        let bgra = (0..w * h)
            .flat_map(|i| [i as u8, (i >> 8) as u8, 0, 255])
            .collect();
        Frozen { bgra, w, h }
    }

    #[test]
    fn crop_counts_both_edges_and_copies_pixels() {
        let f = frozen(10, 8);
        let img = crop(
            &f,
            &Rect {
                l: 2,
                t: 3,
                r: 5,
                b: 4,
            },
        );
        assert_eq!((img.w, img.h), (4, 2));
        assert_eq!(img.bgra[0], (3 * 10 + 2) as u8);
        assert_eq!(img.bgra[4 * 4], (4 * 10 + 2) as u8);
    }

    #[test]
    fn dib_is_bottom_up_with_header() {
        let f = frozen(3, 2);
        let img = crop(
            &f,
            &Rect {
                l: 0,
                t: 0,
                r: 2,
                b: 1,
            },
        );
        let d = dib(&img);
        let off = size_of::<BITMAPINFOHEADER>();
        assert_eq!(d.len(), off + 3 * 2 * 4);
        assert_eq!(d[off], 3, "first DIB row is the bottom screen row");
        assert_eq!(dibv5(&img).len(), size_of::<BITMAPV5HEADER>() + 24);
    }
}
