//! Ảnh kết quả: cắt, nén PNG, đặt vào clipboard, ghi tệp (REQ-67, REQ-69, REQ-70, REQ-77, REQ-111).

use crate::fault;
use gtk4::prelude::*;
use gtk4::{gdk, gio, glib};
use snapvn_core::geom::Rect;
use std::path::{Path, PathBuf};

/// Ảnh RGB 24 bit liền dòng.
pub struct Image {
    pub rgb: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// Cắt `r` khỏi ảnh BGRx rộng `w` điểm. `r` phải nằm trong ảnh.
pub fn crop(bgrx: &[u8], w: u32, r: &Rect) -> Image {
    let mut rgb = Vec::with_capacity((r.width() * r.height() * 3) as usize);
    for y in r.t..=r.b {
        let start = (y as usize * w as usize + r.l as usize) * 4;
        for p in bgrx[start..start + r.width() as usize * 4].chunks_exact(4) {
            rgb.extend_from_slice(&[p[2], p[1], p[0]]);
        }
    }
    Image {
        rgb,
        w: r.width(),
        h: r.height(),
    }
}

/// PNG 24 bit có ghi dpi (AD-19).
///
/// Dùng bộ ghi PNG của GTK: từ Ubuntu 26.04, gdk-pixbuf giao việc nén cho tiến trình glycin và bỏ
/// dpi. GTK không ghi dpi, nên khối `pHYs` được chèn thêm ngay sau `IHDR`.
pub fn png(img: Image, dpi: u32) -> Vec<u8> {
    let tex = gdk::MemoryTexture::new(
        img.w as i32,
        img.h as i32,
        gdk::MemoryFormat::R8g8b8,
        &glib::Bytes::from_owned(img.rgb),
        img.w as usize * 3,
    );
    let png = tex.save_to_png_bytes();
    let (head, rest) = png.split_at(IHDR_END);
    [head, &phys(dpi), rest].concat()
}

/// Chữ ký 8 byte, rồi khối IHDR 25 byte.
const IHDR_END: usize = 33;

fn phys(dpi: u32) -> Vec<u8> {
    let per_metre = (dpi as f64 / 0.0254).round() as u32;
    let mut body = b"pHYs".to_vec();
    body.extend(per_metre.to_be_bytes());
    body.extend(per_metre.to_be_bytes());
    body.push(1); // đơn vị: mét
    let crc = !body.iter().fold(!0u32, |c, b| {
        (0..8).fold(c ^ *b as u32, |c, _| {
            (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg())
        })
    });
    [&9u32.to_be_bytes()[..], &body, &crc.to_be_bytes()].concat()
}

pub fn to_clipboard(cb: &gdk::Clipboard, png: Vec<u8>) -> Result<(), String> {
    if fault::on("clip") {
        return Err("lỗi giả lập".into());
    }
    let provider = gdk::ContentProvider::for_bytes("image/png", &glib::Bytes::from_owned(png));
    cb.set_content(Some(&provider)).map_err(|e| e.to_string())
}

/// Đường dẫn có đuôi `.png`. Hộp thoại chỉ hỏi ghi đè với đúng tên người dùng gõ, nên khi phải thêm
/// đuôi mà tệp đó đã có thì báo lỗi.
pub fn png_path(chosen: PathBuf) -> Result<PathBuf, String> {
    let has = |e: &std::ffi::OsStr| e.eq_ignore_ascii_case("png");
    if chosen.extension().is_some_and(has) {
        return Ok(chosen);
    }
    let mut name = chosen.into_os_string();
    name.push(".png");
    let path = PathBuf::from(name);
    if path.exists() {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        return Err(format!("đã có tệp {name}"));
    }
    Ok(path)
}

/// Ghi tệp (REQ-77). GLib ghi qua tệp tạm nếu được, nên lỗi giữa chừng không làm hỏng tệp cũ; nó cũng
/// giữ quyền của tệp cũ và ghi xuyên qua liên kết.
pub fn save(path: &Path, png: &[u8]) -> Result<(), String> {
    let new = !path.exists();
    let r = gio::File::for_path(path).replace_contents(
        png,
        None,
        false,
        gio::FileCreateFlags::NONE,
        gio::Cancellable::NONE,
    );
    r.map(|_| ()).map_err(|e| {
        if new {
            let _ = std::fs::remove_file(path); // không để lại tệp dở
        }
        match e.kind() {
            Some(gio::IOErrorEnum::PermissionDenied) => "không có quyền ghi vào thư mục này".into(),
            Some(gio::IOErrorEnum::NoSpace) => "ổ đĩa đã đầy".into(),
            Some(gio::IOErrorEnum::NotFound) => "không tìm thấy thư mục".into(),
            _ => e.message().to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_keeps_both_edges_and_swaps_channels() {
        let px: Vec<u8> = (0..4 * 3).flat_map(|i| [i, 100 + i, 200 + i, 0]).collect();
        let r = Rect {
            l: 1,
            t: 1,
            r: 2,
            b: 2,
        };
        let i = crop(&px, 4, &r);
        assert_eq!((i.w, i.h), (2, 2));
        assert_eq!(i.rgb, [205, 105, 5, 206, 106, 6, 209, 109, 9, 210, 110, 10]);
    }

    #[test]
    fn png_has_size_dpi_and_24_bits() {
        let img = Image {
            rgb: vec![7; 5 * 2 * 3],
            w: 5,
            h: 2,
        };
        let b = png(img, 144);
        assert_eq!(&b[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&b[16..26], [0, 0, 0, 5, 0, 0, 0, 2, 8, 2]); // 8 bit, RGB
        assert_eq!(&b[37..41], b"pHYs");
        assert_eq!(&b[41..50], [0, 0, 0x16, 0x25, 0, 0, 0x16, 0x25, 1]); // 5669 điểm mỗi mét
                                                                         // Bộ đọc kiểm CRC của từng khối.
        let t = gdk::Texture::from_bytes(&glib::Bytes::from_owned(b)).unwrap();
        assert_eq!((t.width(), t.height()), (5, 2));
    }

    #[test]
    fn crc_matches_the_png_reference() {
        // Khối pHYs của ảnh 96 dpi do libpng ghi.
        assert_eq!(phys(96)[17..], [0x95, 0x2B, 0x0E, 0x1B]);
    }

    #[test]
    fn a_missing_suffix_is_added_and_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("snapvn-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = |n: &str| dir.join(n);
        assert_eq!(png_path(p("a.PNG")), Ok(p("a.PNG")));
        assert_eq!(png_path(p("a.b")), Ok(p("a.b.png")));
        save(&p("a.b.png"), b"1").unwrap();
        assert_eq!(png_path(p("a.b")), Err("đã có tệp a.b.png".into()));
        save(&p("a.b.png"), b"22").unwrap(); // hộp thoại đã hỏi ghi đè
        assert_eq!(std::fs::read(p("a.b.png")).unwrap(), b"22");
        std::os::unix::fs::symlink(p("a.b.png"), p("lk.png")).unwrap();
        save(&p("lk.png"), b"333").unwrap(); // ghi vào tệp được trỏ tới
        assert_eq!(std::fs::read(p("a.b.png")).unwrap(), b"333");
        assert!(p("lk.png").is_symlink());
        assert_eq!(
            save(&p("khong/co.png"), b"1"),
            Err("không tìm thấy thư mục".into())
        );
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2); // không để lại tệp tạm
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
