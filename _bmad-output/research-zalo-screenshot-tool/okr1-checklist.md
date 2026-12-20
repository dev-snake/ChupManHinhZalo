---
title: 'Danh sách kiểm độ giống cho OKR-1 (SnapVN so với Zalo PC 26.12.10)'
baseline: 'Zalo PC 26.12.10 (ZaloCap.exe build 2026-12-03)'
setup: 'Windows 11, 2560x1600, 150% DPI, một màn hình'
source: 'digests/feature-teardown-r2-1.md [22]; ảnh thô imports/obs-r2/'
created: '2026-12-20'
---

# Danh sách kiểm độ giống cho OKR-1

Mốc Excellent: lệch tối đa 1 px, và mọi hành vi đã quan sát đều khớp. Mọi số đo tính theo **px vật lý** ở 150% DPI. Cột "Ảnh chuẩn" trỏ tới tệp trong `imports/obs-r2/`. Các mục ngoài phạm vi (OCR, Chia sẻ, Gửi vào My Documents, Gửi vào chat, hai chế độ kèm cửa sổ Zalo) không có trong danh sách. SnapVN bỏ các ô đó, nên bố cục Bảng công cụ và Thanh hành động phải theo bản thiết kế của Sally (OQ-10), không đo trực tiếp với Zalo.

Cách chạy: mở Zalo và SnapVN trên cùng máy, cùng một nền. Với mỗi dòng, chụp ảnh thô của SnapVN bằng `imports/obs-r2/ui.ps1`, rồi đo bằng `an4.py` hoặc `px.py`. Ghi khớp, lệch bao nhiêu px, hoặc khác hành vi.

## A. Lớp phủ và hộp gợi ý

| # | Mục | Chuẩn Zalo 26.12.10 | Ảnh chuẩn | Kết quả |
|---|---|---|---|---|
| A1 | Lớp phủ xám | Mỗi kênh: ra = 0,5 x vào + 26 (khoảng #333333, độ mờ 50%), sai số ±1 | 03 so với 04 | |
| A2 | Không có viền quanh mép màn hình | Mép màn hình chỉ là ảnh đóng băng đã phủ xám | 04 | |
| A3 | Khung hộp gợi ý | x 971 đến 1589, y 32 đến 256, căn giữa ngang | 04 | |
| A4 | Nền hộp gợi ý | ra = 0,123 x vào gốc + 44 (khoảng #323232, độ mờ khoảng 75%) | 04 | |
| A5 | Chuỗi chữ | Bốn dòng đúng từng ký tự như digest r2 mục 3; dòng Mẹo in nghiêng; dòng ESC to và căn giữa | 04-hint-crop | |
| A6 | Thời gian hộp gợi ý | Ẩn sau 5,0 s ± 0,1 s, ẩn đột ngột | — (`hint.ps1`) | |
| A7 | Mẹo đổi ngẫu nhiên | Chọn ngẫu nhiên trong 5 mẹo, theo bản thiết kế chốt của Sally | 32 | |

## B. Chọn vùng

| # | Mục | Chuẩn Zalo 26.12.10 | Ảnh chuẩn | Kết quả |
|---|---|---|---|---|
| B1 | Rê chuột trước khi kéo | Không tự bắt cửa sổ, không tô sáng | 30 | |
| B2 | Bấm rồi thả không kéo | Không tạo Vùng chọn | 33 | |
| B3 | Viền Vùng chọn | Nét đứt dày 2 px, nét 4 px cách 2 px, #0068FF | 12 | |
| B4 | Tay nắm | 8 chấm tròn đường kính 8 px, #0068FF, tâm nằm trên viền | 12-handle | |
| B5 | Bên trong Vùng chọn | Không phủ xám, ảnh gốc | 12 | |
| B6 | Kính lúp | 129x129, đặt +16 px theo x, đáy cách con trỏ 16 px, phóng 4 lần, viền và chữ thập #0068FF | 34-mag | |
| B7 | Nhãn toạ độ | Nền #2B2B2B, cao 36, icon kính lúp, dạng "(x,y)" theo px vật lý, chữ trắng | 34-mag | |
| B8 | Thả chuột | Kính lúp ẩn, Bảng công cụ và Thanh hành động hiện | 37 | |
| B9 | Đổi cỡ bằng Tay nắm | Dấu vẽ giữ nguyên, hai thanh đi theo | 25 | |

## C. Bảng công cụ và Thanh hành động (phần giữ lại)

| # | Mục | Chuẩn Zalo 26.12.10 | Ảnh chuẩn | Kết quả |
|---|---|---|---|---|
| C1 | Bảng công cụ | Nền #222222, rộng 68, ô 68x68, cách viền phải Vùng chọn 5 px, đáy bằng đáy Vùng chọn | 12 | |
| C2 | Ô đang chọn, ô đang rê | Nền #000000, icon #0068FF | 12, 13-* | |
| C3 | Công cụ mặc định | Bút Vẽ | 12 | |
| C4 | Thanh hành động | Nền #222222, cao 68, ô 68, có đổ bóng, đỉnh cách viền dưới 5 px, mép phải bằng mép phải Vùng chọn | 12 | |
| C5 | Icon tick xác nhận (nếu Sally giữ) | #00B64D | 12 | |
| C6 | Tooltip | Nền trắng, chữ tối, dưới bên phải con trỏ, hiện trong 1,5 s; chuỗi đúng từng ký tự cho các ô giữ lại | 15-tips-sheet | |
| C7 | Bảng phụ Vẽ hình | Trắng 272x68, cách 6 px, đỉnh thẳng ô, có bóng; thứ tự chữ nhật, mũi tên, elip, đường thẳng | 16-crop | |
| C8 | Bảng phụ màu | Trắng 272x136; #FF0000, #7ED321, #0000FF, #000000; vạch ngăn #F1F3F4; thanh trượt cỡ nét | 20-crop | |

## D. Chú thích

| # | Mục | Chuẩn Zalo 26.12.10 | Ảnh chuẩn | Kết quả |
|---|---|---|---|---|
| D1 | Màu vẽ mặc định | #FF0000 | 18 | |
| D2 | Độ dày nét mặc định | Khoảng 4 px, khử răng cưa, góc bo nhẹ | 18, 21 | |
| D3 | Mũi tên | Đường thẳng có đầu tam giác đặc | 40 | |
| D4 | Vẽ ra ngoài Vùng chọn | Nét dừng ở điểm cuối còn trong Vùng chọn | 21 | |
| D5 | Khung nhập chữ | Viền 1 px #ECECEC, mép trái ở điểm bấm, kéo tới mép phải Vùng chọn | 22 | |
| D6 | Chữ | #FF0000, chữ hoa cao khoảng 35 px | 22 | |
| D7 | Enter khi đang gõ | Xuống dòng, không đóng Lớp phủ | 23 | |
| D8 | Chốt chữ | Nền vàng nhạt khoảng #F2F2C2, độ mờ khoảng 67%, ôm sát chữ | 24 | |
| D9 | Làm mờ | Cọ khảm theo đường kéo, ô 8x8 khớp lưới màn hình, nằm dưới Dấu vẽ có sẵn | 44 | |
| D10 | Phím công cụ | Alt+A mũi tên, Alt+C elip, Alt+B Làm mờ; ô Vẽ hình nhớ hình gần nhất (Alt+T, Alt+D, Alt+R chưa thử) | 39 đến 43 | |
| D11 | Undo | Ctrl+Z bỏ Dấu vẽ cuối | 19 | |

## E. Kết quả và thoát

| # | Mục | Chuẩn Zalo 26.12.10 | Ảnh chuẩn | Kết quả |
|---|---|---|---|---|
| E1 | Copy | Ctrl+C chép ảnh có Dấu vẽ, không viền, cỡ tính cả hai mép, rồi đóng Lớp phủ | 29-clipboard | |
| E2 | Hộp thoại Lưu | "Save as" ở góc trên trái màn hình, Documents, `screenshot_<giây Unix>`, "PNG image (*.png)" | 27 | |
| E3 | Cancel | Về Lớp phủ, mọi thứ còn nguyên | 28 | |
| E4 | Lưu xong | Đóng Lớp phủ; PNG 24 bit, ghi 144 dpi | 45-saved-by-zalo | |
| E5 | ESC | Đóng ngay | — | |
| E6 | Phím chụp khi Lớp phủ đang mở | Bỏ qua | — | |

## F. Hiệu năng (đối chiếu OKR-2 và OKR-3)

| # | Mục | Zalo 26.12.10 | Mốc của SnapVN |
|---|---|---|---|
| F1 | Độ trễ mở Lớp phủ | 159 đến 193 ms (Ctrl+Alt+S, không cần ẩn cửa sổ) | Good ≤ 300 ms; bằng Zalo thì cỡ 190 ms |
| F2 | Bộ nhớ khi chờ | `ZaloCap.exe` khoảng 21 MB (chưa tính khoảng 1,5 GB của Zalo chính) | Good ≤ 100 MB |
| F3 | Bộ nhớ sau một lần chụp | `ZaloCap.exe` khoảng 80 MB | chưa đặt mốc |
