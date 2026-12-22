---
title: 'SnapVN trên Ubuntu GNOME: khả thi và tiêu chí bản thử kỹ thuật'
created: '2026-12-22'
author: 'Mary (Business Analyst)'
status: draft
---

# SnapVN trên Ubuntu GNOME

## Kết luận

Làm được trên GNOME 50. Bản thử chạy đủ luồng phím tắt, chụp, chọn vùng, copy, dán trong máy ảo (2026-12-22). Ghép hai đường chụp đưa độ trễ ở 1920x1200 xuống trung vị 234 đến 285 ms, đạt mục tiêu ≤ 300 ms của OKR-3 xét theo trung vị. Còn một lỗi phải xử lý: chụp lại trong vòng khoảng 5 giây thì biểu tượng chia sẻ của GNOME lọt vào ảnh.

**Đã chốt (2026-12-22):** chủ dự án muốn phát hành bản Linux, môi trường đầu tiên là Ubuntu GNOME.

**Giả định:** nhắm Ubuntu 26.04 LTS (GNOME 50) trở lên; chưa làm Ubuntu 24.04. Chủ dự án chưa duyệt điểm này.

## Hiện trạng mã

`geom.rs`, `theme.rs`, `toolbar.rs`, `config.rs` không gọi crate `windows`: 785 trên 4.146 dòng (khoảng 19%). Chụp, lớp phủ, vẽ, chữ, clipboard, khay, cài đặt, hộp thoại lưu phải viết lại.

## Năm điểm kỹ thuật

| Phần | Tài liệu nói | Bản thử cho thấy |
| --- | --- | --- |
| Chụp màn hình | Portal Screenshot có chế độ không tương tác, trả về URI của ảnh [1]. Portal hỏi quyền một lần rồi nhớ; đã từ chối thì các lần sau thất bại [2] | Đúng. **Hộp hỏi quyền chỉ hiện khi ứng dụng đang có cửa sổ được chọn**; xin từ nền thì bị từ chối ngay, không hiện gì. Cần cửa sổ thiết lập lần đầu. Portal để lại `~/Pictures/Screenshot.png`, ứng dụng phải tự xoá (liên quan INV-6) |
| Định danh ứng dụng | Đăng ký app id khớp tệp `.desktop` trước mọi lời gọi portal khác [3] | Bắt buộc, thiếu thì portal phím tắt từ chối. Phải đăng ký trước khi nạp GTK và giữ kết nối D-Bus đó |
| Phím tắt toàn cục | Có từ GNOME 48 [4]; ứng dụng chỉ đề nghị tổ hợp [5] | `Ctrl+Alt+Z` được điền sẵn, người dùng bấm Add một lần. Chạy khi ứng dụng khác đang được chọn, còn nhớ sau khi khởi động lại ứng dụng |
| Lớp phủ | Mutter không hỗ trợ `wlr-layer-shell` [6] | Không cần: cửa sổ toàn màn hình thường che cả thanh trên và dock |
| Khay | Ubuntu cài sẵn AppIndicator [7] | Tiện ích đang bật trên bản live 26.04.1. Chưa thử biểu tượng của SnapVN |

## Bản thử kỹ thuật

Mã thử (Python/GTK4, bỏ đi sau khi quyết định) nằm trong [`spike/`](spike/). Máy ảo 6 nhân, dựng hình bằng CPU.

| Tiêu chí | Kết quả |
| --- | --- |
| Phím tắt gọi được khi ứng dụng khác đang được chọn | Đạt |
| Phím tắt còn sau khi đăng nhập lại | Chưa thử (bản live không giữ dữ liệu) |
| Chỉ hỏi quyền ở lần đầu | Đạt, với điều kiện xin từ cửa sổ thiết lập |
| Nhấn phím đến lớp phủ hiện ≤ 500 ms, 20 lần | Chỉ dùng portal Screenshot: đạt ở 1280x800, trượt ở 1920x1200. **Ghép hai đường: đạt khi chụp liên tiếp (lớn nhất 293 ms); chụp nguội có 1 trong 7 lần là 707 ms** |
| Lớp phủ che thanh trên và dock | Đạt |
| Ảnh dán đúng điểm ảnh ở 100% và 150% | Đạt: khớp bên trong vùng chọn; số điểm lệch cỡ đường viền 1 px (toạ độ lẻ, bản thử chưa làm tròn) |

### Độ trễ khi chỉ dùng portal Screenshot (ms, trung vị 20 lần)

| Đoạn | 1280x800, 100% | 1920x1200, 100% |
| --- | --- | --- |
| Phím đến tín hiệu | 5 | 5 |
| Portal Screenshot | 225 | 581 |
| Nạp ảnh | 17 | 35 |
| Hiện cửa sổ | 59 | 83 |
| **Tổng (nhỏ nhất đến lớn nhất)** | **309 (284 đến 649)** | **704 (674 đến 1.346)** |

Riêng nén PNG một ảnh 1920x1200 mất 381 ms trong cùng máy ảo. Phần này chạy trên CPU nên máy thật cũng chịu, và màn hình 2560x1600 có thể còn lâu hơn. Lần đo ở 150% chỉ có một mẫu (600 ms).

### Hai đường chụp

| | Portal Screenshot | Portal ScreenCast (PipeWire) |
| --- | --- | --- |
| Lấy ảnh ở 1920x1200 | 581 ms | 67 ms ở 150% (20 lần liên tiếp); một lần sau khi nghỉ 10 giây: 231 ms |
| Tổng ước tính đến khi lớp phủ hiện | 704 ms (đo) | khoảng 160 đến 320 ms (cộng từng đoạn, chưa đo liền mạch) |
| Người dùng thấy | Hỏi quyền một lần | Hộp "Share Screen" lần đầu; mỗi lần chụp thanh trên nháy biểu tượng chia sẻ màu cam |
| Chất lượng ảnh | Sạch | **Biểu tượng màu cam lọt vào ảnh**, kể cả khi trước đó màn hình đã sạch |

### Ghép hai đường (đã thử, đề xuất chọn)

Gọi Screenshot trước, ScreenCast ngay sau. Lớp phủ mở bằng khung ScreenCast, rồi thay bằng ảnh Screenshot khi nén xong. Nhấn Enter trước lúc đó thì ứng dụng đợi ảnh sạch rồi mới copy (đã thử với ảnh sạch trễ thêm 2 giây).

| 1920x1200, 150% (ms) | Liên tiếp, 20 lần | Nguội, 7 lần, cách nhau hơn 7 giây |
| --- | --- | --- |
| Có ảnh đầu | 116 | 144 |
| Hiện cửa sổ | 114 | 133 |
| **Nhấn phím đến lớp phủ hiện (nhỏ nhất đến lớn nhất)** | **234 (202 đến 293)** | **285 (254 đến 707)** |
| Nhấn phím đến khi có ảnh sạch | 495 | 548 |

- Chụp nguội: hai ảnh chỉ khác nhau trong ô biểu tượng chia sẻ (84x40 px trên thanh trên), ảnh sạch không có màu cam.
- **Lỗi còn lại:** GNOME giữ biểu tượng chia sẻ đến khoảng 4,6 giây sau khi nhấn phím. Chụp lại trong khoảng đó thì ảnh sạch cũng dính biểu tượng, nếu vùng chọn chạm chỗ đó trên thanh trên.
- Hướng xử lý, chưa thử: vá ô đó bằng điểm ảnh của lần chụp sạch trước, hoặc trong 5 giây đó báo cho người dùng biết.
- Người dùng luôn thấy biểu tượng cam nháy trên thanh trên sau mỗi lần chụp.
- Lần đầu phải qua ba hộp thoại của GNOME: phím tắt, quyền chụp, chia sẻ màn hình.

### Thử thêm cho thiết kế kỹ thuật (2026-12-22, Winston)

Cùng máy ảo, 1920x1200, 150%. Mã: `spike/probe.py`, `probe_diff.py`, `probe_mem.py`, `probe.sh`.

- **Khay chạy được:** biểu tượng gửi qua D-Bus (StatusNotifierItem) hiện trên thanh trên. Khi biểu tượng chia sẻ xuất hiện, nó **đẩy biểu tượng Khay sang trái 93 px**, nên vùng dính rộng 126x40 px chứ không phải 84x40 px.
- **Vá bằng ảnh sạch trước đó đúng từng điểm ảnh:** lấy vùng khác nhau giữa ảnh sạch và khung ScreenCast của lần chụp nguội, chép đè lên ảnh của lần chụp sau. Đúng ở các lần chụp cách 1 giây. Khi đồng hồ nhảy phút, vùng vá không đụng tới đồng hồ. Mới thử với Khay đứng yên.
- **Cuộc đua giữa hai đường:** gọi Screenshot muộn hơn ScreenCast 25 ms thì ảnh "sạch" của lần chụp nguội đã dính biểu tượng (thử 25, 50, 75, 100 ms, mỗi mức một lần). Trong lần chụp bình thường, lệnh `Start` của ScreenCast đi sau lệnh Screenshot 44 đến 65 ms và ảnh sạch không dính. Ép `Start` không sớm hơn 60 ms (`GUARD=60`) thì bốn lần chụp nguội đều sạch, khung đầu vẫn đến sau 120 đến 131 ms.
- **API riêng `org.gnome.Mutter.ScreenCast` không dùng được:** khung hình đến sau 91 đến 134 ms, nhưng ảnh sạch vẫn bị dính vì cuộc đua trên. Mutter ghi rõ API này không hứa tương thích.
- **Cổng GNOME có thể sập:** `xdg-desktop-portal-gnome` bị segfault một lần khi script thoát giữa chừng. Sau đó phím tắt mất tác dụng dù ứng dụng vẫn chạy, và ScreenCast báo lỗi `Unavailable cursor mode` cho tới khi khởi động lại `xdg-desktop-portal`; Screenshot vẫn chạy.
- **Đổi phím và tra quyền:** portal GlobalShortcuts có `ConfigureShortcuts`; quyền chụp đọc được từ PermissionStore (`yes`). Mới kiểm là có, chưa thử hộp đổi phím.

| Bộ vẽ của GTK4 (PSS, gồm cả Python) | Đang mở | Sau khi đóng cửa sổ |
| --- | --- | --- |
| `cairo` (CPU) | 47 MB | 43 MB |
| `vulkan` (giả lập bằng CPU) | 77 MB | 73 MB |
| `ngl` (OpenGL, giả lập bằng CPU) | 118 MB | 114 MB |

Bản thử với `GSK_RENDERER=cairo`, 10 lần liên tiếp: nhấn phím đến lớp phủ hiện trung vị 267 ms (217 đến 707), PSS sau đó 29 MB. Với bộ vẽ mặc định, bản thử giữ 113 MB.

### Chưa thử

Đăng nhập lại, bấm từ chối quyền, nhiều màn hình, biểu tượng khay, tiếng chụp, bộ gõ tiếng Việt, máy thật, đóng gói.

## Môi trường thử

- Máy phát triển có Ubuntu 26.04 trên WSL2: chưa cài cargo, không có GNOME Shell. Dùng để build được, không dùng để đánh giá.
- Máy ảo QEMU/KVM chạy trong WSL2 bằng [`vm/run-vm.sh`](vm/run-vm.sh), đang dùng bản live 26.04.1, chưa cài lên đĩa ảo. `vm/vm.py` điều khiển và chụp màn hình máy ảo qua QMP; `vm/agent.sh` nhận lệnh bên trong.
- Máy ảo đủ để thử hành vi. Độ trễ cần đo trên máy thật hoặc khởi động từ USB.

## Trước khi phát hành

- PRD đang để Linux ngoài phạm vi và ghi là dùng riêng. Phát hành cho người khác phải xem lại OQ-5 (sở hữu trí tuệ).
- Không tìm thấy Zalo chính thức cho Linux [8], nên chuẩn đối chiếu là ảnh và số đo của bản Windows.
- Flameshot đã có trên Linux [9]. Chưa có bằng chứng ai ngoài chủ dự án cần thao tác kiểu Zalo trên Linux.

## Nguồn

Đọc ngày 2026-12-22.

1. [Screenshot portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Screenshot.html)
2. [Mã nguồn `screenshot.c`, nhánh main](https://github.com/flatpak/xdg-desktop-portal/blob/main/desktop-portal/screenshot.c) (có thể mới hơn bản Ubuntu đang phát hành)
3. [Registry portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.host.portal.Registry.html)
4. [GNOME 48 cho nhà phát triển](https://release.gnome.org/48/developers/)
5. [GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html)
6. [wlr-layer-shell, bảng hỗ trợ](https://wayland.app/protocols/wlr-layer-shell-unstable-v1)
7. [OMG Ubuntu về biểu tượng khay](https://www.omgubuntu.co.uk/2024/08/gnome-official-status-icons-extension)
8. [Snap Zalo Desktop, gói không chính thức](https://snapcraft.io/zalo-desktop)
9. [Flameshot](https://flameshot.org/)
