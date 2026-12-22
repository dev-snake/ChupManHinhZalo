# Cài đặt SnapVN

## Windows 11

**[⬇ Tải snapvn.exe](https://github.com/dev-snake/ChupManHinhZalo/releases/latest/download/snapvn.exe)** rồi bấm đúp để chạy. Không cần cài đặt.

Windows hiện "Windows protected your PC" (tệp chưa ký số) thì bấm **More info** → **Run anyway**. Biểu tượng SnapVN nằm ở khay hệ thống, góc phải dưới; nhấn `Ctrl+Alt+Z` để chụp.

## Ubuntu 26.04

Mở Terminal (`Ctrl+Alt+T`), dán lệnh này rồi Enter:

```bash
wget -O /tmp/snapvn.deb https://github.com/dev-snake/ChupManHinhZalo/releases/latest/download/snapvn_amd64.deb && sudo apt install -y /tmp/snapvn.deb
```

Sau đó mở **SnapVN** từ danh sách ứng dụng. Lần đầu GNOME hỏi ba quyền: bấm **Add**, **Allow**, rồi giữ dấu **Remember this selection** và bấm **Share**. Bấm **Xong**, rồi nhấn `Ctrl+Alt+Z` để chụp.

Cần GNOME phiên Wayland (mặc định của Ubuntu), một màn hình. Bản Ubuntu còn mới, chưa được kiểm trên nhiều máy thật.

## Cập nhật

Windows: thoát SnapVN từ khay, tải `snapvn.exe` mới chép đè. Ubuntu: chạy lại đúng lệnh cài ở trên, rồi thoát SnapVN và mở lại.

## Gỡ cài đặt

**Windows:** mở **Cài đặt…** từ khay, tắt **Khởi động cùng Windows**, thoát SnapVN, rồi xoá `snapvn.exe` và thư mục `%APPDATA%\SnapVN`.

**Ubuntu:** tắt **Khởi động cùng máy**, thoát SnapVN, rồi:

```bash
sudo apt remove -y snapvn && rm -rf ~/.local/state/snapvn
```

## Khi gặp lỗi

Ghi lại hệ điều hành, việc vừa bấm, điều thấy trên màn hình, kèm ảnh chụp bằng điện thoại nếu SnapVN không chụp được. Trên Ubuntu, chạy `snapvn` từ Terminal để xem dòng báo lỗi.

## Danh sách chạy thử

### Windows

- [ ] `Ctrl+Alt+Z` mở lớp phủ; kéo chọn vùng; `Enter`; dán vào Paint đúng vùng đã chọn.
- [ ] Vẽ mũi tên, hình, chữ tiếng Việt, làm mờ; `Ctrl+Z` hoàn tác.
- [ ] `Ctrl+S` lưu PNG, mở được; `Esc` thoát mà clipboard không đổi.
- [ ] Khay → **Cài đặt…**: đổi phím, chụp được bằng phím mới.
- [ ] Bật khởi động cùng Windows, đăng xuất, đăng nhập: SnapVN chạy im lặng.
- [ ] Khay → **Thoát SnapVN**: biểu tượng biến mất.

### Ubuntu

- [ ] `Ctrl+Alt+Z` mở lớp phủ; kéo chọn vùng; `Enter`; dán đúng vùng đã chọn, nét như màn hình.
- [ ] Vẽ mũi tên, hình, chữ tiếng Việt bằng bộ gõ, làm mờ; `Ctrl+Z` hoàn tác.
- [ ] `Ctrl+S` mở hộp thoại Lưu, lưu được; `Esc` thoát.
- [ ] Chụp vùng phủ thanh trên nhiều lần liên tiếp: ảnh không có biểu tượng chia sẻ màu cam.
- [ ] Khay → **Cài đặt…** → **Đổi phím…** → **Global Shortcuts** → bút chì: phím mới chụp được ngay.
- [ ] Bật **Khởi động cùng máy**, đăng xuất, đăng nhập: không thông báo, không cửa sổ, phím chụp được.
- [ ] Tắt công tắc, đăng xuất, đăng nhập: không có biểu tượng SnapVN.
- [ ] Khay → **Thoát**: biểu tượng biến mất.

Đo tốc độ (tối đa 300 ms) và bộ nhớ (tối đa 100 MB) làm theo [hướng dẫn đo](_bmad-output/epic-snapvn-linux/tickets/s1-may-that/huong-dan.md), phần 3 đến 5.

## Build từ mã nguồn (cho người phát triển)

Windows, cần Rust stable MSVC:

```powershell
powershell -ExecutionPolicy Bypass -File windows\package.ps1
```

Ubuntu 26.04:

```bash
sudo apt install git cargo libgtk-4-dev libpipewire-0.3-dev clang pkg-config
git clone https://github.com/dev-snake/ChupManHinhZalo.git
cd ChupManHinhZalo && bash linux/build-deb.sh
```

Đã từng cài tạm bằng `install-dev.sh` thì gỡ trước, kẻo bản cũ che bản từ gói: `bash linux/install-dev.sh --remove`.
