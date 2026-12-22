---
title: 'Story 4 — kết quả kiểm gói .deb'
created: '2026-12-23'
status: cài và gỡ đã kiểm trong máy ảo; đối chiếu OKR-1 và máy thật chưa làm; story chờ chủ dự án
---

# Kết quả kiểm story 4

Máy ảo: Ubuntu 26.04.1 live. Gói dựng bằng `linux/build-deb.sh`.

| Ca | Kết quả |
| --- | --- |
| REQ-125 | Đạt. `apt install` xong, mở từ tệp `.desktop` chạy `/usr/bin/snapvn`; phím chụp mở Lớp phủ, ảnh dán 451x301 lệch 0 điểm; công tắc tự khởi động ghi `Exec="/usr/bin/snapvn" --autostart`. Máy ảo đã có sẵn quyền từ bản cài trước, nên chưa thử thiết lập lần đầu từ gói |
| REQ-126 | Đạt. `apt remove` xong không còn tệp nào của gói |
| REQ-122 (OKR-1) | Chưa làm: cần chủ dự án duyệt danh sách kiểm cạnh ảnh chuẩn |
| OKR-2, OKR-3 trên bản cài từ gói, máy sạch | Chưa làm: cần máy thật |
| INV-7 | Chủ dự án chốt OQ-5 ngày 2026-12-23, đăng trên GitHub Releases |

Khác với kiến trúc: AD-20 ghi dùng `cargo deb`, nhưng công cụ đó chưa cài nên script dùng `dpkg-deb` có sẵn. Nội dung gói theo AD-20; danh sách phụ thuộc ghi tay theo thư viện tệp chạy cần, nên thêm thư viện mới thì phải sửa script. Trường `Maintainer` (arch T-5) đang dùng tên tài khoản GitHub `dev-snake` với địa chỉ noreply, chờ chủ dự án chốt.
