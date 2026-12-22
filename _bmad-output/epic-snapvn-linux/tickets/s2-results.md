---
title: 'Story 2 — kết quả kiểm chú thích và Lưu trên GNOME'
created: '2026-12-22'
status: mọi ca đã chạy trong máy ảo và đạt; story chờ chủ dự án nghiệm thu
---

# Kết quả kiểm story 2

Mọi ca trong bảng Verification đã chạy và đạt. Máy ảo: Ubuntu 26.04.1 live, GNOME Shell 50.1, 1920x1200, 150%, dựng hình bằng CPU. Ảnh màn hình lấy từ QEMU, bên ngoài SnapVN. Chưa chạy trên máy thật (để S4); các ca "Thật" của story 1 cũng vẫn chưa chạy.

## Bản Windows (AD-11)

| Ca | Kết quả |
| --- | --- |
| Commit `7f26327` | clippy sạch; 13 + 9 = 22 kiểm thử đạt; build release được. Hai bản dựng trước và sau khi chuyển, cùng chuỗi thao tác: 3 ảnh Lớp phủ và ảnh clipboard 801x601 trùng nhau, 0 điểm lệch. [Ảnh](s2-evidence/01-ban-windows-sau-khi-tach.png) |

## Máy ảo

| Ca | Kết quả | Bằng chứng |
| --- | --- | --- |
| REQ-42, 44, 46, 47, 50, 51 | Đạt, lệch 0 px. Vùng (900,500) đến (1200,1000): Bảng công cụ x 1206 đến 1273, y 592 đến 999; Thanh hành động x 928 đến 1199, y 1006 đến 1073; bút đang chọn, nền #000000, biểu tượng #0068FF | |
| So với bản Windows | Hai thanh và dải hình: tối đa 4 điểm lệch quá 40 mức, lớn nhất 58, đều ở mép khử răng cưa. Dải màu chỉ khác vị trí thanh trượt, vì ảnh Windows chụp ở độ dày khác | [trái: Ubuntu, phải: Windows](s2-evidence/05-so-voi-windows.jpg) |
| REQ-43, 120 | Đạt. Sát mép phải thì Bảng công cụ sang trái; Thanh hành động nằm trong màn hình | [ảnh](s2-evidence/04-sat-mep.jpg) |
| REQ-49 | Đạt. Đủ 10 ô, đúng tên và phím | [ảnh](s2-evidence/02-tooltip.jpg) |
| REQ-41, 52 đến 54 | Đạt | [Alt+A, C, R, T, D, B](s2-evidence/03-phim-cong-cu.jpg) |
| REQ-55 đến 57 | Đạt. Mặc định #FF0000 dày 4 px; sau khi đổi #7ED321 dày 12 px | [ảnh](s2-evidence/06-mau-va-do-day.jpg) |
| REQ-58 đến 61 | Đạt. Kéo ra ngoài: mọi nét dừng ở mép Vùng chọn | [ảnh](s2-evidence/07-net-dung-o-mep.jpg) |
| REQ-62, 64, 74, 119 | Đạt. Khung #ECECEC tới mép phải; Enter xuống dòng; chữ hoa cao 34 px; nền chữ lệch 1 mức so với công thức | |
| REQ-62, 68, Unikey Telex | Đạt. `Tiếng Việt có dấu` + Ctrl+C khi từ cuối còn gạch chân: đủ chữ. `việt` còn gạch chân + Ctrl+S, Cancel, gõ tiếp ` nam đất`, Ctrl+S, Save: tệp có `việt nam đất`, không mất và không lặp chữ | [đang ghép, sau Cancel, gõ tiếp](s2-evidence/12-unikey-dang-ghep.jpg) |
| REQ-65 | Đạt. 93 ô 8x8 trên lưới màn hình, đúng màu trung bình; mũi tên có trước vẫn liền, nằm trên | [ảnh](s2-evidence/08-lam-mo-duoi-mui-ten.jpg) |
| REQ-66 | Đạt. Undo phần làm mờ trả đúng ảnh gốc, mờ lại được chỗ đó; hết Dấu vẽ thì không có gì xảy ra | |
| REQ-48, 68, 72, 73 | Đạt với Ctrl+C, `Copy`, `Copy và thoát`, Enter: Lớp phủ đóng, ảnh dán đúng cỡ, so Lớp phủ lệch tối đa 1 mức màu | |
| REQ-76, 121 | Đạt. Mở ở Documents, tên `screenshot_<giây Unix>.png` | [ảnh](s2-evidence/10-hop-thoai-luu.jpg) |
| REQ-77, 79 | Đạt. PNG 24 bit, 144 dpi, có Dấu vẽ; Lớp phủ đóng | |
| REQ-78 | Đạt. Sau Cancel màn hình không khác điểm nào; Enter chép được ngay | |
| REQ-84 | Đạt. `Không lưu được tệp: không có quyền ghi vào thư mục này.`; Lớp phủ còn mở, lưu lại được | [ảnh](s2-evidence/13-khong-co-quyen-ghi.jpg) |
| REQ-77, tên thiếu `.png` | Đạt. `moi` thành `moi.png`; `trung` khi đã có `trung.png`: báo `đã có tệp trung.png`, tệp cũ còn nguyên | [ảnh](s2-evidence/14-trung-ten.jpg) |
| REQ-107, 108 | Đạt (`slow`). Lưu trước khi có ảnh sạch: tệp lấy từ ảnh sạch, Dấu vẽ và ô mờ giữ nguyên. Alt+Tab trong lúc đợi: tệp vẫn được lưu. ESC trong lúc đợi: huỷ, không có tệp | |
| REQ-39 | Đạt. Kéo Tay nắm: Dấu vẽ giữ chỗ, hai thanh đi theo | |
| REQ-80, 123 | Đạt sau khi sửa: 13,5 MB lên 17,8 MB sau 10 lần (+4,3; mức cho phép 5). Lần đầu là 131 MB, do glibc không trả bộ nhớ của ảnh | |
| INV-5, 6 | Đạt sau khi sửa. ESC và `Thoát`: clipboard và Documents không đổi, không có socket mạng. Review phát hiện Ctrl+X trong ô chữ đổi clipboard; đã chặn và thử lại | |
| UJ-2 | Đạt. Tệp mở ra khớp Lớp phủ, lệch tối đa 1 mức màu | [Lớp phủ](s2-evidence/09-uj2-lop-phu.jpg), [tệp đã lưu](s2-evidence/11-uj2-tep-da-luu.png) |

## Hồi quy story 1

| Ca | Kết quả |
| --- | --- |
| `slow`, `shot`, `cast`, `clip`, panic | Như `s1-results.md` |
| Chụp nóng, cách 0; 1,2; 3; 5,35 s; video toàn màn hình | 0 ảnh sai |
| Khay, Pictures, cổng treo, cổng chết, thiếu ảnh nền | Như `s1-results.md` |
| Hộp gợi ý | 4,63 s theo đồng hồ máy này. Đồng hồ máy ảo lúc đó chạy nhanh 7,7%, nên là 4,99 s theo máy ảo |
| Chụp nguội | Đo xen kẽ, mỗi bản 14 lần: trung vị bản story 1 là 253 ms, bản này 266 ms; từng lần dao động 216 đến 340 ms. Story 1 từng đo 198 ms khi máy ảo nhanh hơn, nên chỉ so được hai số đo cùng lúc. Mốc OKR vẫn phải đo trên máy thật |

## Khác danh sách kiểm Zalo

Hộp thoại Lưu do GNOME đặt chỗ và đặt tiêu đề (quyết định trong story). Phông chữ là phông hệ thống của Ubuntu, nên chữ rộng hẹp khác bản Windows.
