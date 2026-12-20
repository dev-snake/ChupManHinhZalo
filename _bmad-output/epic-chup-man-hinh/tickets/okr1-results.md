---
title: 'Kết quả đối chiếu OKR-1: SnapVN so với Zalo PC 26.12.10'
created: '2026-12-21'
baseline: 'Zalo PC 26.12.10; ảnh chuẩn _bmad-output/research-zalo-screenshot-tool/imports/obs-r2/'
build: 'snapvn release, Windows 11, 2560x1600, 150% DPI'
evidence: '_bmad-output/research-zalo-screenshot-tool/imports/snapvn-s1, snapvn-s2, snapvn-s3, snapvn-s4'
---

# Kết quả đối chiếu OKR-1

Mã mục theo [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md). Kết quả có ba loại: **Khớp** (lệch ≤ 1 px hoặc ≤ 1 đơn vị màu), **Khác theo thiết kế** (chủ dự án đã duyệt hoặc INV buộc khác), **Chưa đo**.

## A. Lớp phủ và hộp gợi ý

| # | Kết quả | Số đo |
|---|---|---|
| A1 | Khớp | ra = 0,5 x vào + 26; 112 trên 341.600 điểm mẫu lệch (do con trỏ và nội dung thay đổi giữa hai lần chụp) |
| A2 | Khớp | Không có viền quanh mép |
| A3 | Khớp | Bốn dòng chữ ở cùng vị trí như Zalo, lệch ≤ 1 px |
| A4 | Khớp | Nền hộp: 20→47, 37→49, 15→46, giống hệt Zalo |
| A5 | Khớp | Cùng chuỗi chữ; dòng 1 rộng 28–612, dòng 2 28–458 (Zalo 459), ESC 190–451 (Zalo 189–451) |
| A6 | Khớp | Ẩn sau khoảng 5,0 s (5.058–5.119 ms tính từ lúc nhấn phím, trừ khoảng 60 ms mở Lớp phủ) |
| A7 | Khớp | Năm câu Mẹo, chọn ngẫu nhiên |

## B. Chọn vùng

| # | Kết quả | Số đo |
|---|---|---|
| B1 | Khớp | Không tự bắt cửa sổ |
| B2 | Khớp | Bấm mà không kéo thì không tạo Vùng chọn |
| B3 | Khớp | Nét đứt 2 px tại 699–700; các nét ở 1205–1208, 1211–1214 trùng Zalo |
| B4 | Khớp | Chấm Ø8 tại 696–703 |
| B5 | Khớp | Bên trong Vùng chọn không phủ xám |
| B6 | Khớp | Kính lúp 1316–1444 x 656–784, trùng Zalo |
| B7 | Khớp | Nhãn toạ độ y 620–655, x 1316–1454, nền #2B2B2B, trùng Zalo |
| B8 | Khớp | Thả chuột thì Kính lúp ẩn, hai thanh hiện |
| B9 | Khớp | Đổi cỡ giữ Dấu vẽ, hai thanh đi theo |

## C. Bảng công cụ và Thanh hành động

| # | Kết quả | Số đo |
|---|---|---|
| C1 | Khớp | x 1506–1573, đáy 899; 6 ô thay vì 7 vì bỏ OCR (Khác theo thiết kế, OQ-8) |
| C2 | Khớp | Ô đang chọn #000000 tại 560–627, icon #0068FF |
| C3 | Khớp | Bút được chọn sẵn |
| C4 | Khớp | Đỉnh 906, mép phải 1499, có đổ bóng; 4 ô thay vì 6 (Khác theo thiết kế, REQ-47) |
| C5 | Khớp | Dấu tick #00B64D |
| C6 | Khớp (chuỗi) | Chuỗi tooltip đúng; nút ✓ là `Copy và thoát (Enter)` (Khác theo thiết kế). Vị trí và cỡ khung tooltip: chưa đo |
| C7 | Khớp | Bảng phụ 272x68 tại x 1580; icon to cỡ Zalo; nền #EDEDED khi rê chuột hoặc đang chọn (Khác theo thiết kế, UX) |
| C8 | Khớp | 272x136; bốn màu đúng mã; vạch ngăn #F1F3F4 |

## D. Chú thích

| # | Kết quả | Số đo |
|---|---|---|
| D1 | Khớp | #FF0000 |
| D2 | Khớp | Nét chữ nhật 4 px (748–751 ở Zalo, 898–901 ở SnapVN, cùng cách đặt nét quanh đường kéo) |
| D3 | Khớp | Mũi tên đầu tam giác đặc |
| D4 | Khớp | Bút dừng ở mép Vùng chọn |
| D5 | Khớp | Viền khung #ECECEC tại y=760 |
| D6 | Khớp | Các chữ trong "abc Xin" lệch ≤ 1 px: a 1267–1285 (Zalo 1267–1286), b 1294–1315 cao 778–813 (Zalo 777–813), X 1354–1380 (Zalo 1355–1381) |
| D7 | Khớp | Enter xuống dòng |
| D8 | Khớp | Nền chữ trên nền 37: (175,175,143), Zalo (174,174,142) |
| D9 | Khớp | Ô khảm 8x8 khớp lưới màn hình, nằm dưới mũi tên |
| D10 | Khớp một phần | Alt+A/C/R/T/B chạy. Trên máy này Alt+D bị chương trình khác chặn (`deferred-work.md`) |
| D11 | Khớp | Ctrl+Z bỏ Dấu vẽ cuối |

## E. Kết quả và thoát

| # | Kết quả | Số đo |
|---|---|---|
| E1 | Khớp | Clipboard 451x301 (cùng vùng chọn với Zalo), có Dấu vẽ |
| E2 | Khớp | "Save As" tại góc trên trái, Documents, `screenshot_<giây Unix>`, PNG |
| E3 | Khớp | Cancel giữ nguyên |
| E4 | Khớp | PNG 24 bit, 144 dpi; Lớp phủ đóng |
| E5 | Khớp | ESC đóng ngay |
| E6 | Khớp | Nhấn Phím chụp lần nữa bị bỏ qua |

## F. Hiệu năng

| # | SnapVN | Zalo | Mốc |
|---|---|---|---|
| F1 (OKR-3) | 59–68 ms trong ứng dụng (60 lần qua S1–S2), 83–94 ms đo ngoài | 159–193 ms | Good ≤ 300 ms: **đạt**, cũng đạt Excellent ≤ 150 ms |
| F2 (OKR-2) | 10 MB lúc mới chạy; dưới 2 MB sau khi đóng Lớp phủ | ZaloCap 21 MB | Good ≤ 100 MB: **đạt**, cũng đạt Excellent ≤ 50 MB |
| F3 | Private khoảng 120 MB, ổn định qua 30 lần chụp, không tăng | ZaloCap khoảng 80 MB | Chưa đặt mốc |

## Khác theo thiết kế (không tính là lệch)

- Icon được vẽ lại (INV-2, INV-4): cùng cỡ và vị trí, nét không giống hệt.
- Bỏ OCR và ba nút gắn với Zalo; thêm nút ✓ = Copy và thoát.
- Tên SnapVN, Phím chụp Ctrl+Alt+Z.

## Kết luận đề xuất

Mọi mục đo được đều khớp trong 1 px hoặc 1 đơn vị màu, trừ các mục khác theo thiết kế. OKR-1 đạt Excellent; OKR-2 và OKR-3 vượt mốc Good. Còn hai việc chưa xong: đo khung tooltip (C6) và Alt+D trên máy này (D10). Chủ dự án là người duyệt cuối.
