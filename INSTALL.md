# Cài đặt và chạy thử SnapVN

Chưa có bản đăng công khai để tải về: dự án chưa chốt câu hỏi sở hữu trí tuệ (OQ-5), nên gói cài chỉ dùng trên máy của chủ dự án. Bạn dựng gói từ mã nguồn rồi chép sang máy cần thử.

| Hệ điều hành | Tệp cài | Dựng bằng |
| --- | --- | --- |
| Windows 11 x64 | `windows/target/snapvn-0.1.0-windows-x64.zip` | `windows/package.ps1` |
| Ubuntu 26.04 GNOME Wayland | `linux/target/snapvn_0.1.0_amd64.deb` | `linux/build-deb.sh` |

## Windows 11

### Dựng gói

Cần Git, Rust stable MSVC (cài từ https://rustup.rs, kèm Visual Studio Build Tools) và PowerShell.

```powershell
git clone https://github.com/dev-snake/ChupManHinhZalo.git
```

```powershell
powershell -ExecutionPolicy Bypass -File ChupManHinhZalo\windows\package.ps1
```

### Cài và chạy

1. Giải nén tệp zip vào một thư mục cố định, ví dụ `C:\Tools\SnapVN`. Công tắc khởi động cùng Windows nhớ đường dẫn này, chuyển tệp đi thì phải bật lại.
2. Chạy `snapvn.exe`. Tệp chưa ký số nên Windows có thể hiện SmartScreen: chọn **More info** rồi **Run anyway**.
3. Biểu tượng SnapVN hiện ở khay hệ thống (có thể nằm trong mũi tên ẩn).

### Thử

- [ ] `Ctrl+Alt+Z` mở lớp phủ; kéo chọn vùng; `Enter`; dán vào Paint đúng vùng đã chọn.
- [ ] Vẽ mũi tên, hình, chữ tiếng Việt, làm mờ; `Ctrl+Z` hoàn tác.
- [ ] `Ctrl+S` lưu PNG, mở được; `Esc` thoát mà clipboard không đổi.
- [ ] Khay → **Cài đặt…**: đổi phím, chụp được bằng phím mới.
- [ ] Bật khởi động cùng Windows, đăng xuất, đăng nhập: SnapVN chạy im lặng.
- [ ] Khay → **Thoát SnapVN**: biểu tượng biến mất.

### Gỡ

Tắt **Khởi động cùng Windows** trong Cài đặt, thoát SnapVN, rồi xoá thư mục đã giải nén và `%APPDATA%\SnapVN`.

## Ubuntu 26.04

Yêu cầu: GNOME phiên Wayland (phiên mặc định), một màn hình. Kiểm máy:

```bash
lsb_release -ds; echo $XDG_CURRENT_DESKTOP $XDG_SESSION_TYPE
```

Kết quả cần là Ubuntu 26.04, `ubuntu:GNOME`, `wayland`.

### Dựng gói (ngay trên máy Ubuntu)

```bash
sudo apt install git cargo libgtk-4-dev libpipewire-0.3-dev clang pkg-config
git clone https://github.com/dev-snake/ChupManHinhZalo.git
cd ChupManHinhZalo
bash linux/build-deb.sh
```

### Cài

Đã từng cài tạm bằng `install-dev.sh` thì gỡ trước, kẻo bản cũ che bản mới: `bash linux/install-dev.sh --remove`.

```bash
sudo apt install ./linux/target/snapvn_0.1.0_amd64.deb
```

Chép tệp `.deb` sang máy khác thì chạy `sudo apt install ./snapvn_0.1.0_amd64.deb` ở thư mục chứa tệp.

### Thiết lập lần đầu

Mở **SnapVN** từ danh sách ứng dụng.

1. Hộp phím tắt: bấm **Add** (điền sẵn `Ctrl+Alt+Z`).
2. Hộp chụp màn hình: bấm **Allow**.
3. Hộp chia sẻ màn hình: giữ dấu **Remember this selection**, chọn màn hình, bấm **Share**.
4. Đợi nút **Xong** sáng rồi bấm.

### Thử

- [ ] `Ctrl+Alt+Z` mở lớp phủ; kéo chọn vùng; `Enter`; dán đúng vùng đã chọn, nét như màn hình.
- [ ] Vẽ mũi tên, hình, chữ tiếng Việt bằng bộ gõ, làm mờ; `Ctrl+Z` hoàn tác.
- [ ] `Ctrl+S` mở hộp thoại Lưu, lưu được; `Esc` thoát.
- [ ] Chụp vùng phủ thanh trên nhiều lần liên tiếp: ảnh không có biểu tượng chia sẻ màu cam.
- [ ] Khay → **Cài đặt…** → **Đổi phím…** → **Global Shortcuts** → bút chì: phím mới chụp được ngay.
- [ ] Bật **Khởi động cùng máy**, đăng xuất, đăng nhập: không thông báo, không cửa sổ, phím chụp được.
- [ ] Tắt công tắc, đăng xuất, đăng nhập: không có biểu tượng SnapVN.
- [ ] Khay → **Thoát**: biểu tượng biến mất.

Đo tốc độ (tối đa 300 ms) và bộ nhớ (tối đa 100 MB) làm theo [hướng dẫn đo](_bmad-output/epic-snapvn-linux/tickets/s1-may-that/huong-dan.md), phần 3 đến 5.

### Gỡ

Tắt **Khởi động cùng máy**, thoát SnapVN, rồi:

```bash
sudo apt remove snapvn
rm -rf ~/.local/state/snapvn
```

## Khi gặp lỗi

Ghi lại hệ điều hành, việc vừa bấm, điều thấy trên màn hình, kèm ảnh chụp bằng điện thoại nếu SnapVN không chụp được. Trên Ubuntu, chạy `snapvn` từ Terminal để xem dòng báo lỗi.
