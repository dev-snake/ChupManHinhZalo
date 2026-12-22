---
title: "SnapVN — EXPERIENCE"
status: final
updated: "2026-12-20"
sources:
  - ../prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md
  - ../../research-zalo-screenshot-tool/okr1-checklist.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r2-1.md
---

# SnapVN — EXPERIENCE

Không có `DESIGN.md` cha. Lớp phủ dùng đúng số đo của Zalo PC 26.12.10 trong [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md): danh sách đó là hợp đồng giao diện, tệp này không chép lại. Đơn vị là px vật lý ở 150% DPI. Khi tệp này và danh sách kiểm khác nhau về số đo, danh sách kiểm thắng. Mockup: [snapvn-prototype.html](mockups/snapvn-prototype.html).

## Surfaces

| Bề mặt | Mở từ | Mục đích | REQ |
|---|---|---|---|
| Biểu tượng Khay | Ứng dụng chạy | Bấm trái thì chụp ngay; bấm phải thì mở menu | REQ-05, REQ-19, REQ-20 |
| Menu Khay | Bấm phải biểu tượng | `Chụp ngay` (hiện Phím chụp), `Cài đặt…`, `Thoát SnapVN` | REQ-06 đến REQ-10 |
| Cửa sổ Cài đặt | Menu Khay → `Cài đặt…` | Đổi Phím chụp, bật hoặc tắt khởi động cùng Windows | REQ-10 đến REQ-16, REQ-21 đến REQ-23 |
| Thông báo Windows | Lúc mở bằng tay, lỗi phím, đổi phím | Báo trạng thái và lỗi | REQ-03, REQ-19, REQ-84 đến REQ-86 |
| Lớp phủ | Phím chụp, bấm trái Khay, `Chụp ngay` | Đóng băng, chọn vùng, chú thích, xuất ảnh | REQ-24 đến REQ-82 |
| Hộp thoại Lưu (Windows) | Ctrl+S hoặc nút Lưu | Lưu PNG | REQ-75 đến REQ-79 |

Không có giao diện: REQ-80 (giải phóng bộ nhớ), REQ-88 và REQ-89 (hiệu năng), INV-1 đến INV-6. Story S1 và Winston (`arch-epic`) phụ trách.

## Key flows

**UJ-1 Chụp và Copy.** Ctrl+Alt+Z → Lớp phủ hiện, Hộp gợi ý hiện 5 giây → kéo chọn, Kính lúp đi theo → thả chuột, Bảng công cụ và Thanh hành động hiện → Enter hoặc ✓ → ảnh vào clipboard, Lớp phủ đóng. Nhánh khác: ESC ở bất kỳ bước nào thì đóng ngay.

**UJ-2 Chú thích và Lưu.** Sau khi chọn vùng, bút đang được chọn sẵn → vẽ, hoặc Alt+A rồi kéo để vẽ mũi tên → Alt+T, bấm, gõ chữ (Enter là xuống dòng) → đổi công cụ thì chữ được chốt → Ctrl+Z bỏ nét thừa → Ctrl+S → hộp thoại ở Documents, tên `screenshot_<giây Unix>.png` → Save thì Lớp phủ đóng; Cancel thì về Lớp phủ, mọi thứ còn nguyên.

**UJ-3 Cài đặt.** Bấm phải biểu tượng Khay → `Cài đặt…` → tick Ctrl, Alt, Shift và gõ một phím → `Lưu`. Phím hợp lệ: cửa sổ đóng, thông báo "Phím chụp mới: …", menu cập nhật. Phím không hợp lệ: dòng lỗi đỏ dưới ô phím, phím cũ vẫn dùng, cửa sổ còn mở.

## State patterns

| Bề mặt | Trạng thái | Hành vi |
|---|---|---|
| Lớp phủ | Vừa mở | Ảnh đóng băng phủ xám, Hộp gợi ý, chưa có Vùng chọn |
| Lớp phủ | Bấm mà không kéo | Không có gì thay đổi |
| Lớp phủ | Đang kéo | Vùng chọn, Tay nắm và Kính lúp có nhãn toạ độ |
| Lớp phủ | Đã chọn vùng | Bảng công cụ bên phải (sát mép phải thì lật sang trái), Thanh hành động bên dưới, căn phải |
| Lớp phủ | Mất focus | Đóng, không lưu gì |
| Lớp phủ | Nhấn Phím chụp lần nữa | Bỏ qua |
| Lớp phủ | Clipboard bị khoá | Thông báo "Không chép được ảnh vào clipboard. Thử lại."; Lớp phủ còn mở |
| Hộp thoại Lưu | Không ghi được tệp | Thông báo "Không lưu được tệp: <lý do>."; Lớp phủ còn mở |
| Khởi động | Phím chụp bị chiếm | Thông báo "Ctrl+Alt+Z đang bị ứng dụng khác dùng. Bấm biểu tượng SnapVN ở Khay để chụp, hoặc đổi phím trong Cài đặt." |
| Khởi động | Không chụp được màn hình | Thông báo "Không chụp được màn hình."; không mở Lớp phủ |
| Ứng dụng | Mở bản thứ hai | Không mở thêm bản nào; thông báo "SnapVN đang chạy. Nhấn Ctrl+Alt+Z để chụp." |
| Cài đặt | Phím thiếu Ctrl và Alt | "Phím chụp phải có Ctrl hoặc Alt. Phím cũ vẫn dùng." |
| Cài đặt | Phím bị chiếm | "<tổ hợp> đang được ứng dụng khác dùng. Phím cũ vẫn dùng." |

Không áp dụng: trạng thái rỗng, đang tải, ngoại tuyến, quyền truy cập. Ứng dụng chạy cục bộ và không có dữ liệu cần tải.

## Component patterns

- **Thanh hành động (4 ô):** ✕ `Thoát (ESC)` · Lưu `Lưu (Ctrl+S)` · Copy `Copy (Ctrl+C)` · ✓ xanh `Copy và thoát (Enter)`. Rộng 4 × 68 px. Trong Zalo, ✓ là "Gửi vào cửa sổ chat"; ở SnapVN, ✓ và Copy cùng chép ảnh rồi đóng Lớp phủ.
- **Bảng công cụ (6 ô, cao 6 × 68 px):** Chú thích, Vẽ, Vẽ hình, Làm mờ, Chọn màu và nét vẽ, Undo. Bỏ ô OCR. Đáy vẫn bằng đáy Vùng chọn.
- **Bảng phụ Vẽ hình:** nền trắng, ô 68 px, icon đen 28 px. Ô được rê chuột hoặc đang chọn: nền xám nhạt #EDEDED, icon #0068FF. Không đổi nền sang đen như Bảng công cụ. [ASSUMPTION: màu rê chuột chưa đo ở Zalo]
- **Biểu tượng Khay:** khung chụp nét mỏng, ba góc vuông và dấu + ở góc trên phải, một màu, không nền: trắng trên thanh tác vụ tối, đen trên thanh sáng. Icon ứng dụng (cửa sổ, dock, thông báo) là cùng hình, màu đen trên ô trắng bo góc. Chủ dự án yêu cầu 2026-12-22, thay khung ngắm nền #0F7B6C. Không dùng chữ Z và không dùng màu xanh của Zalo (INV-4).
- **Cửa sổ Cài đặt:** cửa sổ Windows chuẩn khoảng 380 px logic. Hàng Phím chụp gồm ô tick Ctrl, Alt, Shift cộng một ô một ký tự. Dòng lỗi đỏ nằm dưới hàng đó. Công tắc `Khởi động cùng Windows`, mặc định tắt. Hai nút `Đóng` và `Lưu`.
- **Icon công cụ:** vẽ lại theo nét mảnh 2 px, giữ cách bố trí của Zalo nhưng không sao chép hình (OQ-4).
