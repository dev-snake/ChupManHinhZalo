# SnapVN

![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4)
![Rust](https://img.shields.io/badge/rust-stable%20MSVC-orange)
![License](https://img.shields.io/badge/license-MIT-green)

Công cụ chụp màn hình cho Windows, chạy nền và gọi bằng phím tắt. Chụp một vùng, chú thích, rồi copy hoặc lưu thành PNG. Giao diện và thao tác theo phần chụp màn hình của Zalo PC, nhưng chạy độc lập, không cần cài hay mở Zalo.

Một tệp `.exe` duy nhất, viết bằng Rust, chỉ phụ thuộc crate [`windows`](https://crates.io/crates/windows). Ảnh chụp không bao giờ rời khỏi máy.

## Cài đặt

Chưa có bản phát hành dựng sẵn. Build từ mã nguồn (xem [Build](#build)), sau đó chạy `snapvn.exe`. Biểu tượng SnapVN sẽ hiện ở khay hệ thống.

Yêu cầu: Windows 11 x64. Windows 10 chưa được hỗ trợ chính thức.

## Sử dụng

Nhấn `Ctrl+Alt+Z` (hoặc chuột phải vào biểu tượng ở khay, chọn **Chụp ngay**), kéo chuột chọn vùng cần chụp, dùng thanh công cụ để chú thích, rồi `Enter` để copy và thoát.

| Phím | Tác dụng |
| --- | --- |
| `Ctrl+Alt+Z` | Bắt đầu chụp (đổi được trong Cài đặt) |
| `Alt+T` | Ghi chú văn bản |
| `Alt+D` | Vẽ tay |
| `Alt+A` / `Alt+C` / `Alt+R` | Mũi tên / hình tròn / hình chữ nhật |
| `Alt+B` | Làm mờ (mosaic) |
| `Ctrl+Z` | Hoàn tác |
| `Ctrl+C` | Copy ảnh vào clipboard |
| `Ctrl+S` | Lưu thành PNG |
| `Enter` | Copy và thoát |
| `Esc` | Thoát, không làm gì |

Giữ `Shift` khi đang chọn vùng để di chuyển vùng đó. Ảnh chỉ được ghi ra clipboard hoặc tệp khi bạn chọn Copy, Lưu hoặc nhấn `Enter`.

### Cài đặt

Mở từ menu khay, mục **Cài đặt…**:

- Đổi phím chụp. Tổ hợp phải có `Ctrl` hoặc `Alt`; nếu bị ứng dụng khác chiếm, SnapVN giữ phím cũ.
- Bật hoặc tắt khởi động cùng Windows (ghi vào `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, không cần quyền quản trị).

Cấu hình lưu tại `%APPDATA%\SnapVN\config.toml`:

```toml
version = 1
hotkey = "Ctrl+Alt+Z"
```

## Build

Cần Rust stable với toolchain MSVC.

```powershell
cargo build --release --manifest-path windows/Cargo.toml
```

Kết quả: `windows/target/release/snapvn.exe`.

Kiểm tra trước khi gửi thay đổi:

```powershell
cargo clippy --manifest-path windows/Cargo.toml -- -D warnings
cargo test --manifest-path windows/Cargo.toml
```

Hai feature dùng khi phát triển:

| Feature | Tác dụng |
| --- | --- |
| `timing` | Ghi độ trễ mở lớp phủ vào `%LOCALAPPDATA%\SnapVN\timing.log` |
| `fault` | Bấm `F` trong lớp phủ để cố ý gây panic, dùng thử xử lý lỗi |

```powershell
cargo build --release --features timing --manifest-path windows/Cargo.toml
```

## Mục tiêu hiệu năng

| Chỉ số | Mục tiêu |
| --- | --- |
| Bộ nhớ khi chờ | ≤ 100 MB |
| Từ lúc nhấn phím đến lúc lớp phủ hiện | ≤ 300 ms |
| Độ lệch giao diện so với Zalo PC 26.12.10 | ≤ 1 px |

Kết quả đối chiếu giao diện: [okr1-results.md](_bmad-output/epic-chup-man-hinh/tickets/okr1-results.md).

## Cấu trúc mã nguồn

```text
windows/src/
  main.rs         vòng lặp thông điệp, phím tắt toàn cục, một bản chạy duy nhất
  overlay.rs      lớp phủ chọn vùng, kính lúp, xử lý phím và chuột
  capture.rs      chụp và đóng băng màn hình
  annot.rs        các dấu vẽ
  toolbar.rs      thanh công cụ và thanh hành động
  save.rs         ghép ảnh kết quả (WIC), hộp thoại lưu
  output.rs       clipboard, cắt ảnh
  tray.rs         biểu tượng và menu khay
  settings.rs     cửa sổ cài đặt
  config.rs       đọc và ghi config.toml
  autostart.rs    khởi động cùng Windows
  theme.rs        màu, kích thước, chuỗi chữ
```

Tài liệu thiết kế (PRD, UX, kiến trúc, danh sách yêu cầu) nằm trong [`_bmad-output/`](_bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md).

## Đóng góp

Mở issue hoặc pull request. Trước khi gửi, chạy `cargo clippy` và `cargo test` như ở trên và đảm bảo không có cảnh báo.

Dự án không dùng file, icon, ảnh hay dịch vụ nào của Zalo, và chỉ nhằm tái tạo trải nghiệm chụp màn hình. Vui lòng giữ nguyên điều này khi đóng góp.

## Giấy phép

[MIT](LICENSE)
