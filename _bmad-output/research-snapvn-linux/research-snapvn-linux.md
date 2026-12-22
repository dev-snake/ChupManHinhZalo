---
title: 'SnapVN trên Ubuntu GNOME: khả thi và tiêu chí bản thử kỹ thuật'
created: '2026-12-22'
author: 'Mary (Business Analyst)'
status: draft
---

# SnapVN trên Ubuntu GNOME

## Kết luận

Chưa thấy điểm chặn cứng nào, nhưng chưa thử gì trên máy chạy GNOME. Làm bản thử kỹ thuật trước, đạt tiêu chí mới mở epic Linux.

**Đã chốt (2026-12-22):** chủ dự án muốn phát hành bản Linux, môi trường đầu tiên là Ubuntu GNOME.

**Giả định:** nhắm Ubuntu 26.04 LTS (GNOME 50) trở lên; chưa làm Ubuntu 24.04. Chủ dự án chưa duyệt điểm này.

## Hiện trạng mã

`geom.rs`, `theme.rs`, `toolbar.rs`, `config.rs` không gọi crate `windows`: 785 trên 4.146 dòng (khoảng 19%). Chụp, lớp phủ, vẽ, chữ, clipboard, khay, cài đặt, hộp thoại lưu phải viết lại.

## Năm điểm kỹ thuật

| Phần | Điều đã biết | Còn phải thử |
| --- | --- | --- |
| Chụp màn hình | Portal Screenshot có chế độ không tương tác, trả về URI của ảnh [1]. Lần đầu portal hỏi quyền rồi nhớ câu trả lời; đã từ chối thì các lần sau thất bại cho đến khi đổi trong cài đặt quyền riêng tư [2] | Độ trễ thật; GNOME có nháy màn hình hay phát tiếng không |
| Định danh ứng dụng | Ứng dụng không sandbox đăng ký app id khớp tên tệp `.desktop`, trước mọi lời gọi portal khác [3]. Không có app id thì quyền dùng chung với mọi ứng dụng không xác định được [2] | Đăng ký chạy được với tệp nhị phân cài tay |
| Phím tắt toàn cục | GNOME 48 trở lên có portal GlobalShortcuts [4]. Ứng dụng chỉ đề nghị tổ hợp phím, người dùng thường xác nhận qua hộp thoại [5] | `Ctrl+Alt+Z` có được nhận không; phím còn sau khi đăng nhập lại không |
| Lớp phủ | Mutter không hỗ trợ `wlr-layer-shell` theo bảng tương thích [6] (ký hiệu "x", trang không chú giải) | Cửa sổ toàn màn hình thường có che được thanh trên và dock, và hiện đủ nhanh không |
| Khay | Ubuntu cài sẵn tiện ích AppIndicator theo nguồn năm 2024 [7] | Có bật sẵn trên 26.04 không |

Chưa kiểm: clipboard trên Wayland, tỉ lệ phóng 150%, nhiều màn hình, đóng gói và phân phối.

## Bản thử kỹ thuật

Một chương trình tối thiểu: nhấn phím, chụp, hiện ảnh đóng băng toàn màn hình, kéo chọn vùng, Enter để copy.

| Tiêu chí (đề xuất) | Đạt khi |
| --- | --- |
| Phím tắt | Gọi được khi ứng dụng khác đang được chọn, còn hiệu lực sau khi đăng nhập lại |
| Hỏi quyền | Chỉ hỏi ở lần đầu |
| Độ trễ nhấn phím đến lớp phủ hiện | ≤ 500 ms qua 20 lần (mức Passable của OKR-3) |
| Lớp phủ | Che cả thanh trên và dock |
| Điểm ảnh | Ảnh dán ra đúng kích thước vùng chọn ở 100% và 150% |

Trượt tiêu chí nào thì cân nhắc tiện ích GNOME Shell hoặc dừng.

## Môi trường thử

- Máy phát triển có Ubuntu 26.04 trên WSL2: chưa cài cargo, không có GNOME Shell. Dùng để build được, không dùng để đánh giá.
- Máy ảo QEMU/KVM chạy trong WSL2 bằng [`vm/run-vm.sh`](vm/run-vm.sh), đã khởi động ISO 26.04.1 vào desktop GNOME ở 1280x800 (2026-12-22). Chưa cài hệ điều hành lên đĩa ảo. `vm/shot.py` chụp màn hình máy ảo.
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
