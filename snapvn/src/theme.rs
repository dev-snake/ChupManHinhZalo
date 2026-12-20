//! Số đo lấy từ danh sách kiểm OKR-1 (Zalo PC 26.12.10, px vật lý ở 150% DPI).

pub const BASE_DPI: f32 = 144.0;

pub const APP_NAME: &str = "SnapVN";

// 0x34 (không phải 0x33) để Direct2D cho đúng ra = 0,5 x vào + 26 như Zalo.
pub const DIM_RGB: u32 = 0x343434;
pub const DIM_ALPHA: f32 = 0.5;

pub const BLUE: u32 = 0x0068FF;
pub const BORDER_W: f32 = 2.0;
pub const DASH_ON: f32 = 4.0;
pub const DASH_OFF: f32 = 2.0;
pub const HANDLE_D: f32 = 8.0;
pub const HANDLE_HIT: f32 = 8.0;
pub const DRAG_THRESHOLD: f32 = 2.0;

pub const HINT_W: f32 = 619.0;
pub const HINT_H: f32 = 225.0;
pub const HINT_TOP: f32 = 32.0;
pub const HINT_RGB: u32 = 0x333333;
pub const HINT_ALPHA: f32 = 0.75;
pub const HINT_MS: u32 = 5000;
pub const HINT_PAD_X: f32 = 16.0;
pub const HINT_LINE_SIZE: f32 = 24.5;
pub const HINT_TIP_SIZE: f32 = 20.2;
pub const HINT_ESC_SIZE: f32 = 32.0;
pub const HINT_LINES: [&str; 2] = [
    "- Nhấn và kéo chuột để chọn vùng màn hình cần chụp",
    "- Giữ Shift và di chuột để di chuyển hình",
];
pub const HINT_ESC: &str = "Nhấn ESC để thoát";
pub const TIPS: [&str; 5] = [
    "Mẹo: Bấm Alt+A để vẽ mũi tên",
    "Mẹo: Bấm Alt+C để vẽ hình tròn",
    "Mẹo: Bấm Alt+R để vẽ hình chữ nhật",
    "Mẹo: Bấm Alt+T để ghi chú",
    "Mẹo: Bấm Alt+D để vẽ",
];

pub const MAG_SIZE: f32 = 129.0;
pub const MAG_ZOOM: f32 = 4.0;
pub const MAG_OFFSET: f32 = 16.0;
pub const MAG_LABEL_H: f32 = 36.0;
pub const MAG_LABEL_W: f32 = 139.0;
pub const MAG_LABEL_RGB: u32 = 0x2B2B2B;
pub const MAG_LABEL_SIZE: f32 = 20.0;

pub const TRAY_RGB: u32 = 0x0F7B6C;

pub const MSG_CAPTURE_FAIL: &str = "Không chụp được màn hình.";
pub const MSG_CLIPBOARD_FAIL: &str = "Không chép được ảnh vào clipboard. Thử lại.";
pub const MENU_SNAP: &str = "Chụp ngay";
pub const MENU_SETTINGS: &str = "Cài đặt…";
pub const MENU_QUIT: &str = "Thoát SnapVN";

pub fn hotkey_taken(name: &str) -> String {
    format!("{name} đang bị ứng dụng khác dùng. Bấm biểu tượng SnapVN ở Khay để chụp, hoặc đổi phím trong Cài đặt.")
}

/// Đổi số đo ở 150% sang px của màn hình hiện tại.
pub fn px(v: f32, dpi: u32) -> f32 {
    v * dpi as f32 / BASE_DPI
}

// ---- Story 2: Bảng công cụ, Thanh hành động, chú thích (danh sách kiểm C, D, E) ----
pub const CELL: f32 = 68.0;
pub const BAR_GAP: f32 = 6.0;
pub const POPUP_GAP: f32 = 6.0;
/// Icon của Zalo rộng khoảng 31 px trên ô 68 px (đo từ `obs-r2/12`).
pub const ICON_SCALE: f32 = 1.45;
pub const BAR_RGB: u32 = 0x222222;
pub const CELL_ON_RGB: u32 = 0x000000;
pub const POPUP_HOVER_RGB: u32 = 0xEDEDED;
pub const OK_RGB: u32 = 0x00B64D;
pub const DOT_RGB: u32 = 0xFF3B30;
pub const DIVIDER_RGB: u32 = 0xF1F3F4;
pub const SLIDER_MAX_RGB: u32 = 0xD7D7D7;
pub const SWATCHES: [u32; 4] = [0xFF0000, 0x7ED321, 0x0000FF, 0x000000];
pub const SWATCH_D: f32 = 24.0;
pub const DEFAULT_COLOR: u32 = 0xFF0000;
pub const DEFAULT_WIDTH: f32 = 4.0;
pub const WIDTH_MIN: f32 = 2.0;
pub const WIDTH_MAX: f32 = 12.0;
pub const MOSAIC_BLOCK: f32 = 8.0;
pub const MOSAIC_RADIUS_BLOCKS: i32 = 3;
pub const TEXT_SIZE: f32 = 48.0;
pub const TEXT_PAD: f32 = 5.0;
pub const TEXT_BORDER_RGB: u32 = 0xECECEC;
// Chỉnh theo đo pixel: trên nền 37, Zalo cho (174,174,142).
pub const TEXT_BG_RGB: u32 = 0xF3F3C3;
pub const TEXT_DY: f32 = 2.0;
pub const TEXT_BG_ALPHA: f32 = 0.67;
pub const TOOLTIP_SIZE: f32 = 20.0;
pub const TOOLTIP_MS: u32 = 700;
pub const TOOL_TIPS: [&str; 6] = [
    "Chú thích (Alt+T)",
    "Vẽ (Alt+D)",
    "Vẽ hình",
    "Làm mờ (Alt+B)",
    "Chọn màu, nét vẽ",
    "Undo (Ctrl+Z)",
];
pub const ACTION_TIPS: [&str; 4] = [
    "Thoát (ESC)",
    "Lưu (Ctrl+S)",
    "Copy (Ctrl+C)",
    "Copy và thoát (Enter)",
];
pub const SAVE_FILTER: &str = "PNG image (*.png)";

pub fn save_failed(reason: &str) -> String {
    format!("Không lưu được tệp: {reason}.")
}

pub fn default_file_name(unix_secs: u64) -> String {
    format!("screenshot_{unix_secs}")
}

// ---- Story 3: Cài đặt và khởi động cùng Windows ----
pub const SETTINGS_TITLE: &str = "Cài đặt SnapVN";
pub const LBL_HOTKEY: &str = "Phím chụp";
pub const LBL_BOOT: &str = "Khởi động cùng Windows";
pub const BTN_CLOSE: &str = "Đóng";
pub const BTN_SAVE: &str = "Lưu";
pub const ERR_NEED_MOD: &str = "Phím chụp phải có Ctrl hoặc Alt. Phím cũ vẫn dùng.";
pub const ERR_NO_KEY: &str = "Chọn một phím.";
pub const ERR_RGB: u32 = 0xC42B1C;
pub const AUTOSTART_ARG: &str = "--autostart";

pub fn err_taken(name: &str) -> String {
    format!("{name} đang được ứng dụng khác dùng. Phím cũ vẫn dùng.")
}

pub fn running(name: &str) -> String {
    format!("SnapVN đang chạy. Nhấn {name} để chụp.")
}

pub fn hotkey_saved(name: &str, boot: bool) -> String {
    let extra = if boot {
        " SnapVN sẽ khởi động cùng Windows."
    } else {
        ""
    };
    format!("Phím chụp mới: {name}.{extra}")
}
