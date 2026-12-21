# SnapVN

Công cụ chụp màn hình độc lập cho Windows. Chạy nền ở Khay hệ thống, bấm **Ctrl+Alt+Z** để chụp một vùng màn hình, chú thích rồi Copy hoặc Lưu. Giao diện và hành vi bám sát phần chụp màn hình của Zalo PC 26.12.10, nhưng không cần mở Zalo.

> Ứng dụng là một tệp `.exe` nhỏ, viết bằng Rust, chỉ phụ thuộc crate `windows`. Không gửi ảnh hay dữ liệu nào ra khỏi máy.

## Tính năng

- **Chụp vùng**: kéo chuột chọn vùng, có Kính lúp 4x và nhãn toạ độ. Giữ Shift để di chuyển vùng chọn, kéo các chấm để đổi cỡ.
- **Chú thích**: văn bản, nét vẽ tay, hình (mũi tên, ellipse, chữ nhật), làm mờ (mosaic), chọn màu và độ dày nét, Undo.
- **Xuất ảnh**: Copy vào clipboard, hoặc Lưu thành PNG qua hộp thoại Save (mặc định thư mục Documents, tên `screenshot_<giây Unix>`).
- **Sống cùng Windows**: biểu tượng Khay với menu `Chụp ngay` / `Cài đặt…` / `Thoát SnapVN`, đổi Phím chụp, tuỳ chọn khởi động cùng Windows (ghi vào `HKCU\...\Run`, không cần quyền quản trị).
- **Một bản duy nhất**: mở lần hai thì giữ nguyên bản đang chạy.

## Phím tắt

Trong Lớp phủ chụp màn hình:

| Phím | Tác dụng |
| --- | --- |
| `Ctrl+Alt+Z` | Bắt đầu chụp (đổi được trong Cài đặt) |
| `Alt+T` | Công cụ Chú thích (văn bản) |
| `Alt+D` | Vẽ tay |
| `Alt+A` / `Alt+C` / `Alt+R` | Vẽ mũi tên / hình tròn / hình chữ nhật |
| `Alt+B` | Làm mờ |
| `Ctrl+Z` | Undo |
| `Ctrl+C` | Copy |
| `Ctrl+S` | Lưu thành PNG |
| `Enter` | Copy và thoát |
| `Esc` | Thoát |

Phím chụp phải có Ctrl hoặc Alt. Nếu tổ hợp đã bị ứng dụng khác chiếm, SnapVN từ chối và giữ phím cũ.

## Yêu cầu

- Windows 11 x64 (Windows 10 sẽ làm sau).
- Để build: Rust stable, toolchain MSVC (`x86_64-pc-windows-msvc`).

## Build và chạy

```powershell
cargo build --release --manifest-path snapvn/Cargo.toml
```

Tệp chạy nằm ở `snapvn/target/release/snapvn.exe`. Chạy tệp này, biểu tượng SnapVN xuất hiện ở Khay; bấm `Ctrl+Alt+Z` để chụp.

### Kiểm tra chất lượng

```powershell
cargo clippy --manifest-path snapvn/Cargo.toml -- -D warnings
cargo test --manifest-path snapvn/Cargo.toml
```

### Feature để phát triển

| Feature | Dùng để |
| --- | --- |
| `timing` | Ghi độ trễ mở Lớp phủ vào `%LOCALAPPDATA%\SnapVN\timing.log` |
| `fault` | Thử panic: bấm `F` trong Lớp phủ |

```powershell
cargo build --release --features timing --manifest-path snapvn/Cargo.toml
```

## Cấu hình

Cài đặt lưu ở `%APPDATA%\SnapVN\config.toml`:

```toml
version = 1
hotkey = "Ctrl+Alt+Z"
```

Nên đổi phím trong cửa sổ `Cài đặt…` ở Khay thay vì sửa tay.

## Mục tiêu chất lượng

| OKR | Mục tiêu |
| --- | --- |
| Độ giống Zalo | Lệch tối đa 1 px, hành vi khớp. Kết quả đối chiếu: [okr1-results.md](_bmad-output/epic-chup-man-hinh/tickets/okr1-results.md) |
| Bộ nhớ khi chờ | ≤ 100 MB |
| Độ trễ mở Lớp phủ | ≤ 300 ms |

## Nguyên tắc bất biến

SnapVN không phụ thuộc Zalo: chạy được khi Zalo không chạy, không chứa tài sản (file, icon, ảnh) của Zalo, không gọi dịch vụ của Zalo, dùng tên và biểu tượng riêng. Ứng dụng chỉ ghi clipboard hoặc tệp khi người dùng chọn Copy, Lưu hoặc nhấn Enter.

## Cấu trúc thư mục

```text
snapvn/                      Mã nguồn Rust
  src/main.rs                Vòng lặp thông điệp, phím tắt toàn cục, một bản duy nhất
  src/overlay.rs             Lớp phủ chọn vùng, Kính lúp, xử lý phím và chuột
  src/capture.rs             Chụp và đóng băng màn hình
  src/annot.rs, toolbar.rs   Dấu vẽ và hai thanh công cụ
  src/save.rs, output.rs     Ghép ảnh kết quả (WIC), hộp thoại Lưu, clipboard
  src/tray.rs, settings.rs   Khay hệ thống và cửa sổ Cài đặt
  src/config.rs, autostart.rs  Cấu hình và khởi động cùng Windows
  src/theme.rs               Hằng số giao diện và chuỗi chữ
_bmad-output/                Tài liệu dự án
  epic-chup-man-hinh/        PRD, UX, kiến trúc, các story và kết quả OKR
  research-zalo-screenshot-tool/  Nghiên cứu và số đo chuẩn của Zalo
```

## Tài liệu

- [Epic](_bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md): mục tiêu, yêu cầu (REQ) và bất biến (INV)
- [Kiến trúc](_bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md)
- [Danh sách kiểm OKR-1](_bmad-output/research-zalo-screenshot-tool/okr1-checklist.md)
