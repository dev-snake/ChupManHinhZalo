//! Lỗi giả lập để kiểm thử, chỉ có tác dụng với `--features fault`.
//!
//! `SNAPVN_FAULT` nhận danh sách cách nhau bằng dấu phẩy: `slow` (ảnh sạch trễ 2 giây),
//! `shot` (Screenshot lỗi), `cast` (ScreenCast lỗi), `clip` (clipboard lỗi).

pub fn on(name: &str) -> bool {
    cfg!(feature = "fault")
        && std::env::var("SNAPVN_FAULT").is_ok_and(|v| v.split(',').any(|x| x == name))
}
