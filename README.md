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

Không hỗ trợ: OCR, nhiều màn hình, giao diện ngoài tiếng Việt. Riêng Linux không hỗ trợ Ubuntu 24.04 trở về trước, KDE và desktop khác, phiên X11, Flatpak, Snap.

## Cài đặt

### Windows 11

**[⬇ Tải snapvn.exe](https://github.com/dev-snake/ChupManHinhZalo/releases/latest/download/snapvn.exe)** rồi bấm đúp để chạy. Không cần cài đặt.

Windows hiện "Windows protected your PC" (tệp chưa ký số) thì bấm **More info** → **Run anyway**. Biểu tượng SnapVN nằm ở khay hệ thống, góc phải dưới; nhấn `Ctrl+Alt+Z` để chụp.

### Ubuntu 26.04

Mở Terminal (`Ctrl+Alt+T`), dán lệnh này rồi Enter:

```bash
wget -O /tmp/snapvn.deb https://github.com/dev-snake/ChupManHinhZalo/releases/latest/download/snapvn_amd64.deb && sudo apt install -y /tmp/snapvn.deb
```

Sau đó mở **SnapVN** từ danh sách ứng dụng. Lần đầu GNOME hỏi ba quyền: bấm **Add**, **Allow**, rồi giữ dấu **Remember this selection** và bấm **Share**. Bấm **Xong**, rồi nhấn `Ctrl+Alt+Z` để chụp.

Cần GNOME phiên Wayland (mặc định của Ubuntu), một màn hình. Bản Ubuntu còn mới, chưa được kiểm trên nhiều máy thật.

Gỡ cài đặt, cập nhật và build từ mã nguồn: xem [INSTALL.md](INSTALL.md).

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
