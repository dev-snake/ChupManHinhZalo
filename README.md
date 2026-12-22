# SnapVN

![Windows](https://img.shields.io/badge/Windows-11%20x64-0078D4)
![Ubuntu](https://img.shields.io/badge/Ubuntu-26.04%20GNOME%20Wayland-E95420)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![License](https://img.shields.io/badge/license-MIT-green)

Công cụ chụp màn hình chạy nền, gọi bằng phím tắt. Chụp một vùng, chú thích, rồi copy hoặc lưu thành PNG. Giao diện và thao tác theo phần chụp màn hình của Zalo PC, nhưng chạy độc lập, không cần cài hay mở Zalo. Ảnh chụp không rời khỏi máy.

## Tình trạng

| Bản | Thư mục | Tình trạng |
| --- | --- | --- |
| Windows 11 x64 | [`windows/`](windows) | Đủ chức năng. Windows 10 chưa được hỗ trợ |
| Ubuntu 26.04, GNOME Wayland | [`linux/`](linux) | Đang phát triển: chụp, chú thích, lưu, Khay, Cài đặt và tự khởi động đã kiểm trong máy ảo, chưa kiểm trên máy thật |

Chưa có bản đăng công khai để tải về. Cách dựng gói cài (`.zip` cho Windows, `.deb` cho Ubuntu), cài, chạy thử và gỡ: **[INSTALL.md](INSTALL.md)**.

Không hỗ trợ: OCR, nhiều màn hình, giao diện ngoài tiếng Việt. Riêng Linux không hỗ trợ Ubuntu 24.04 trở về trước, KDE và desktop khác, phiên X11, Flatpak, Snap.

## Cài đặt

### Windows

Cần Rust stable với toolchain MSVC.

```powershell
cargo build --release --manifest-path windows/Cargo.toml
```

Chạy `windows/target/release/snapvn.exe`. Ứng dụng chỉ là một tệp `.exe`; biểu tượng SnapVN hiện ở khay hệ thống.

### Ubuntu 26.04

Cài công cụ build từ kho Ubuntu:

```bash
sudo apt install cargo libgtk-4-dev libpipewire-0.3-dev clang pkg-config
```

Build rồi cài cho người dùng hiện tại:

```bash
cargo build --release --manifest-path linux/Cargo.toml
bash linux/install-dev.sh
```

Script chép tệp chạy vào `~/.local/bin/snapvn` cùng tệp `.desktop` và biểu tượng. Đây là cách cài nhanh khi phát triển; để dùng thật thì dựng gói `.deb` theo [INSTALL.md](INSTALL.md). Gỡ bằng `bash linux/install-dev.sh --remove`. Nếu đặt `CARGO_TARGET_DIR`, truyền đường dẫn tệp chạy: `bash linux/install-dev.sh "$CARGO_TARGET_DIR/release/snapvn"`.

Mở **SnapVN** từ danh sách ứng dụng. Lần đầu, cửa sổ **Thiết lập SnapVN** xin ba quyền của GNOME:

1. Phím chụp: bấm **Add** ở hộp phím tắt (điền sẵn `Ctrl+Alt+Z`).
2. Chụp màn hình: bấm **Allow**.
3. Chia sẻ màn hình: giữ dấu **Remember this selection**, chọn màn hình, bấm **Share**.

Sau mỗi lần chụp, GNOME hiện biểu tượng chia sẻ màu cam trên thanh trên vài giây; biểu tượng này không có trong ảnh.

## Sử dụng

Nhấn `Ctrl+Alt+Z` (hoặc mở menu của biểu tượng Khay, chọn **Chụp ngay**), kéo chuột chọn vùng, chú thích bằng thanh công cụ, rồi `Enter` để copy và thoát. Kéo 8 điểm trên viền để đổi cỡ vùng đã chọn.

| Phím | Tác dụng |
| --- | --- |
| `Ctrl+Alt+Z` | Bắt đầu chụp (đổi được) |
| `Alt+T` | Ghi chú văn bản |
| `Alt+D` | Vẽ tay |
| `Alt+A` / `Alt+C` / `Alt+R` | Mũi tên / hình tròn / hình chữ nhật |
| `Alt+B` | Làm mờ (mosaic) |
| `Ctrl+Z` | Hoàn tác |
| `Ctrl+C` | Copy ảnh vào clipboard rồi thoát |
| `Ctrl+S` | Lưu thành PNG rồi thoát |
| `Enter` | Copy và thoát; khi đang gõ ghi chú thì xuống dòng |
| `Esc` | Thoát, không làm gì |

Hộp thoại lưu mở ở thư mục Documents với tên `screenshot_<giây Unix>.png`. Ảnh chỉ được ghi ra clipboard hoặc tệp khi bạn chọn Copy, Lưu hoặc nhấn `Enter`.

## Cài đặt trong ứng dụng

Mở từ menu Khay, mục **Cài đặt…**.

### Windows

- Đổi phím chụp. Tổ hợp phải có `Ctrl` hoặc `Alt`; nếu bị ứng dụng khác chiếm, SnapVN giữ phím cũ.
- **Khởi động cùng Windows**: ghi vào `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, không cần quyền quản trị.

Cấu hình lưu tại `%APPDATA%\SnapVN\config.toml`.

### Ubuntu

- **Đổi phím…** mở trang SnapVN trong Cài đặt của GNOME; bấm **Global Shortcuts** rồi biểu tượng bút chì.
- **Khởi động cùng máy**: ghi `~/.config/autostart/io.github.dev_snake.SnapVN.desktop`, không cần quyền quản trị.

Trạng thái thiết lập lưu tại `~/.local/state/snapvn/state.toml`.

## Phát triển

```text
core/       phần dùng chung (crate snapvn-core, không phụ thuộc crate nào): hình học, số đo,
            bố cục hai thanh, dấu vẽ, biểu tượng, chuỗi chữ
windows/    bản Windows (crate windows và windows-numerics)
linux/      bản Linux (gtk4 và pipewire)
```

Kiểm tra trước khi gửi thay đổi. Sửa `core/` thì chạy lại kiểm tra của cả hai bản.

```powershell
cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path core/Cargo.toml
cargo clippy --manifest-path windows/Cargo.toml -- -D warnings
cargo test --manifest-path windows/Cargo.toml
```

Trên Ubuntu (cần thêm `rust-clippy rustfmt`):

```bash
cargo clippy --manifest-path linux/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path linux/Cargo.toml
```

Hai feature dùng khi phát triển, thêm bằng `--features`:

| Feature | Tác dụng |
| --- | --- |
| `timing` | Ghi độ trễ mở lớp phủ vào `%LOCALAPPDATA%\SnapVN\timing.log` (Windows) hoặc `~/.local/state/snapvn/timing.log` (Linux) |
| `fault` | Bấm `F` trong lớp phủ để cố ý gây panic, dùng thử xử lý lỗi. Trên Linux còn giả lập lỗi qua biến `SNAPVN_FAULT=slow,shot,cast,clip` |

### Mục tiêu

| Chỉ số | Mục tiêu |
| --- | --- |
| Bộ nhớ khi chờ | ≤ 100 MB |
| Từ lúc nhấn phím đến lúc lớp phủ hiện | ≤ 300 ms |
| Độ lệch giao diện, Windows so với Zalo PC 26.12.10 | ≤ 1 px |
| Độ lệch giao diện, Linux so với bản Windows (trừ nét chữ) | ≤ 1 px, chưa nghiệm thu |

Kết quả đối chiếu bản Windows: [okr1-results.md](_bmad-output/epic-chup-man-hinh/tickets/okr1-results.md).

### Tài liệu thiết kế

- Bản Windows: [epic-chup-man-hinh](_bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md)
- Bản Linux: [epic-snapvn-linux](_bmad-output/epic-snapvn-linux/epic-snapvn-linux.md)

## Đóng góp

Mở issue hoặc pull request. Trước khi gửi, chạy các lệnh kiểm tra ở trên và đảm bảo không có cảnh báo.

Dự án không dùng file, icon, ảnh hay dịch vụ nào của Zalo, và chỉ nhằm tái tạo trải nghiệm chụp màn hình. Vui lòng giữ nguyên điều này khi đóng góp.

## Giấy phép

[MIT](LICENSE)
