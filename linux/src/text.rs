//! Chuỗi chữ riêng của bản Linux. Chuỗi dùng chung nằm trong `snapvn_core::theme`.

pub const SETUP_TITLE: &str = "Thiết lập SnapVN";
pub const ROW_SHORTCUT: &str = "Phím chụp";
pub const ROW_SCREENSHOT: &str = "Chụp màn hình";
pub const ROW_SHARE: &str = "Chia sẻ màn hình";
pub const GRANT: &str = "Cấp quyền";
pub const GRANTED: &str = "Đã cấp";
pub const DONE: &str = "Xong";
pub const SHARE_NOTE: &str = "GNOME hiện biểu tượng cam trên thanh trên vài giây sau mỗi lần chụp. Biểu tượng này không có trong ảnh.";
pub const SHARE_NO_TOKEN: &str =
    "GNOME chưa ghi nhớ quyền này. Bấm lại và đánh dấu Remember this selection.";
pub const SHARE_FAILED: &str = "Chưa có quyền chia sẻ màn hình. Bấm lại để thử lần nữa.";
pub const NO_SHORTCUT: &str =
    "Chưa có phím chụp. Bấm biểu tượng SnapVN trên thanh trên rồi chọn Chụp ngay.";
pub const DENIED: &str =
    "Quyền chụp màn hình đang tắt. Bấm Cấp quyền ở dòng Chụp màn hình rồi chọn Allow.";
pub const SHORTCUT_DESC: &str = "Chụp màn hình bằng SnapVN";
pub const MENU_QUIT: &str = "Thoát";
pub const NO_KEY: &str = "Chưa có";
pub const CHANGE_KEY: &str = "Đổi phím…";
pub const SET_KEY: &str = "Đặt phím…";
pub const SETTINGS_HINT: &str =
    "Đổi phím trong Cài đặt của GNOME: bấm Global Shortcuts rồi bấm biểu tượng bút chì.";
pub const GNOME_SETTINGS_FAILED: &str = "Không mở được Cài đặt của GNOME.";
pub const BOOT: &str = "Khởi động cùng máy";

pub fn boot_failed(why: &str) -> String {
    format!("Không đổi được tự khởi động: {why}.")
}

pub fn missing(name: &str) -> String {
    format!("Còn thiếu quyền: {name}. Bấm Cấp quyền ở dòng đó để chụp được.")
}
