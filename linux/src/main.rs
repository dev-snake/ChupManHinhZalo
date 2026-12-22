//! SnapVN cho Ubuntu GNOME: chụp vùng màn hình trên Wayland.

mod annot;
mod app;
mod autostart;
mod board;
mod capture;
mod cast;
mod entry;
mod fault;
mod mem;
mod output;
mod overlay;
mod paint;
mod patch;
mod portal;
mod settings;
mod setup;
mod shortcut;
mod state;
mod task;
mod text;
mod timing;
mod tray;

/// Mã ứng dụng dùng cho tệp `.desktop`, biểu tượng, tên D-Bus và quyền của portal (AD-12).
pub const APP_ID: &str = "io.github.dev_snake.SnapVN";

fn main() -> gtk4::glib::ExitCode {
    // Vẽ bằng CPU để giữ bộ nhớ dưới mốc OKR-2 (AD-10). Đặt trước khi có luồng nào khác.
    std::env::set_var("GSK_RENDERER", "cairo");
    mem::init();
    app::run()
}
