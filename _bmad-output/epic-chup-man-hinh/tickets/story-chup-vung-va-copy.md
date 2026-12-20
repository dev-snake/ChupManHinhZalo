---
id: 1
type: story
title: "Chụp vùng và Copy"
parent: epic-chup-man-hinh
covers: [REQ-01, REQ-02, REQ-05, REQ-07, REQ-08, REQ-09, REQ-17, REQ-19, REQ-20, REQ-24, REQ-25, REQ-26, REQ-27, REQ-28, REQ-29, REQ-30, REQ-31, REQ-32, REQ-33, REQ-34, REQ-35, REQ-36, REQ-37, REQ-38, REQ-39, REQ-40, REQ-67, REQ-69, REQ-70, REQ-71, REQ-80, REQ-81, REQ-82, REQ-83, REQ-85, REQ-86, REQ-88, REQ-89]
okrs: [OKR-2, OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6]
context: [_bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md, _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md]
after: []
refined: true
hitl: false
risk: high
---

# Chụp vùng và Copy

## Description

Người chụp nhấn Ctrl+Alt+Z, kéo chọn, nhấn Enter và dán được ảnh khi Zalo tắt. SnapVN chạy nền với biểu tượng Khay có Chụp ngay và Thoát.

## Requirements

- **REQ-01 — Chạy nền chờ phím:** WHEN Người chụp mở Ứng dụng, Ứng dụng shall chạy nền và chờ Phím chụp mà không mở cửa sổ nào.
- **REQ-02 — Một bản chạy duy nhất:** IF Người chụp mở Ứng dụng khi nó đang chạy, THEN Ứng dụng shall giữ đúng một bản đang chạy.
- **REQ-05 — Biểu tượng Khay:** WHILE Ứng dụng đang chạy, Ứng dụng shall giữ một biểu tượng trên Khay.
- **REQ-07 — Chụp ngay:** WHEN Người chụp chọn `Chụp ngay` trên Khay, Ứng dụng shall bắt đầu một lần chụp như khi nhấn Phím chụp.
- **REQ-08 — Thoát dừng Ứng dụng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall dừng mọi tiến trình của nó.
- **REQ-09 — Thoát gỡ biểu tượng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall gỡ biểu tượng của nó khỏi Khay.
- **REQ-17 — Phím mặc định:** WHEN Ứng dụng chạy lần đầu, Ứng dụng shall đặt Phím chụp là `Ctrl+Alt+Z`.
- **REQ-19 — Báo phím bị chiếm lúc khởi động:** IF Windows từ chối đăng ký Phím chụp lúc khởi động, THEN Ứng dụng shall hiện thông báo Phím chụp đang bị chiếm.
- **REQ-20 — Dự phòng Chụp ngay:** IF Phím chụp không đăng ký được, THEN Ứng dụng shall vẫn nhận lệnh `Chụp ngay` từ Khay.
- **REQ-24 — Chụp khi nhấn phím:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall chụp màn hình chính thành Ảnh đóng băng theo điểm ảnh vật lý.
- **REQ-25 — Hiện Lớp phủ:** WHEN Ảnh đóng băng sẵn sàng, Ứng dụng shall hiện Lớp phủ kín màn hình, kể cả taskbar, luôn nằm trên cùng.
- **REQ-26 — Lớp tối:** WHILE Lớp phủ đang mở, Ứng dụng shall phủ lên Ảnh đóng băng lớp xám #333333 độ mờ 50% (mỗi kênh: ra = 0,5 x vào + 26).
- **REQ-27 — (Đã bỏ 2026-12-20):** viền nâu cam là khung của công cụ quan sát ở vòng đầu, Zalo không có. Ứng dụng không vẽ viền quanh mép màn hình.
- **REQ-28 — Hộp gợi ý ở giữa mép trên:** WHEN Lớp phủ mở, Ứng dụng shall hiện Hộp gợi ý 619x225 px căn giữa, cách đỉnh 32 px, nền khoảng #323232 độ mờ khoảng 75%, chữ trắng.
- **REQ-29 — Nội dung Hộp gợi ý:** Ứng dụng shall hiện trong Hộp gợi ý các dòng `Nhấn và kéo chuột để chọn vùng màn hình cần chụp`, `Giữ Shift và di chuột để di chuyển hình` và `Nhấn ESC để thoát` cỡ lớn.
- **REQ-30 — Dòng Mẹo ngẫu nhiên:** WHEN Lớp phủ mở, Ứng dụng shall chọn ngẫu nhiên dòng Mẹo trong số `Mẹo: Bấm Alt+A để vẽ mũi tên`, `Mẹo: Bấm Alt+C để vẽ hình tròn`, `Mẹo: Bấm Alt+R để vẽ hình chữ nhật`, `Mẹo: Bấm Alt+T để ghi chú`, `Mẹo: Bấm Alt+D để vẽ`. [ASSUMPTION: 13 lần mở thấy 5 mẹo, có thể còn mẹo khác]
- **REQ-31 — Hộp gợi ý tự ẩn:** WHEN Lớp phủ đã hiện được 5,0 giây, Ứng dụng shall ẩn Hộp gợi ý ngay, không mờ dần.
- **REQ-32 — ESC đóng Lớp phủ:** WHEN Người chụp nhấn ESC khi Lớp phủ đang mở, Ứng dụng shall đóng Lớp phủ ngay, không hỏi xác nhận.
- **REQ-33 — Kéo chọn:** WHEN Người chụp nhấn và kéo chuột trên Lớp phủ, Ứng dụng shall vẽ Vùng chọn từ điểm nhấn đến con trỏ.
- **REQ-34 — Vùng chọn sáng:** WHILE Vùng chọn tồn tại, Ứng dụng shall hiện Vùng chọn ở độ sáng gốc, phần còn lại của Lớp phủ vẫn tối.
- **REQ-35 — Viền Vùng chọn:** WHILE Vùng chọn tồn tại, Ứng dụng shall vẽ quanh Vùng chọn viền nét đứt dày 2 px, nét 4 px cách 2 px, màu #0068FF.
- **REQ-36 — Tám Tay nắm:** WHILE Vùng chọn tồn tại, Ứng dụng shall vẽ 8 Tay nắm tròn đường kính 8 px, màu #0068FF, tâm trên viền, ở 4 góc và 4 giữa cạnh của Vùng chọn.
- **REQ-37 — Kính lúp theo con trỏ:** WHILE Người chụp kéo chuột, Ứng dụng shall hiện Kính lúp 129x129 px phía trên bên phải con trỏ (lệch 16 px), phóng 4 lần, viền và chữ thập giữa màu #0068FF.
- **REQ-38 — Toạ độ trên Kính lúp:** Ứng dụng shall hiện ngay trên Kính lúp nhãn nền #2B2B2B cao 36 px, có icon kính lúp và toạ độ con trỏ dạng `(x,y)` theo điểm ảnh vật lý.
- **REQ-39 — Đổi cỡ bằng Tay nắm:** WHEN Người chụp kéo một Tay nắm, Ứng dụng shall đổi cỡ Vùng chọn theo con trỏ, giữ nguyên Dấu vẽ, và dời Bảng công cụ cùng Thanh hành động theo.
- **REQ-40 — Shift không dời:** WHILE Người chụp giữ Shift, Ứng dụng shall giữ nguyên Vùng chọn như Zalo, dù Hộp gợi ý có dòng về Shift.
- **REQ-67 — Tạo Ảnh kết quả:** Ứng dụng shall tạo Ảnh kết quả từ phần Ảnh đóng băng nằm trong Vùng chọn.
- **REQ-69 — Giữ kích thước vật lý:** WHEN Ứng dụng tạo Ảnh kết quả, Ứng dụng shall giữ kích thước theo điểm ảnh vật lý của Vùng chọn, không co giãn.
- **REQ-70 — Enter chép ảnh:** WHEN Người chụp nhấn Enter khi không nhập chữ, Ứng dụng shall đặt Ảnh kết quả vào clipboard.
- **REQ-71 — Enter xong thì đóng:** WHEN Ứng dụng đã đặt Ảnh kết quả vào clipboard theo Enter, Ứng dụng shall đóng Lớp phủ.
- **REQ-80 — Giải phóng bộ nhớ:** WHEN Lớp phủ đóng, Ứng dụng shall giải phóng Ảnh đóng băng và Dấu vẽ khỏi bộ nhớ. [ASSUMPTION: đề xuất]
- **REQ-81 — Bỏ qua phím khi đang mở:** IF Người chụp nhấn Phím chụp khi Lớp phủ đang mở, THEN Ứng dụng shall bỏ qua lần nhấn đó.
- **REQ-82 — Mất focus thì đóng:** IF cửa sổ ngoài Ứng dụng giành focus khi Lớp phủ đang mở, THEN Ứng dụng shall đóng Lớp phủ. [ASSUMPTION: suy luận]
- **REQ-83 — Về Trạng thái chờ:** WHEN một lần chụp kết thúc bất thường, Ứng dụng shall về Trạng thái chờ để lần nhấn Phím chụp sau chụp được.
- **REQ-85 — Lỗi clipboard:** IF clipboard đang bị ứng dụng khác khoá, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-86 — Lỗi chụp màn hình:** IF Ứng dụng không chụp được màn hình, THEN Ứng dụng shall hiện thông báo lỗi thay vì mở Lớp phủ.
- **REQ-88 (OKR-2) — Nhẹ khi chờ:** WHILE Ứng dụng ở Trạng thái chờ, Ứng dụng shall dùng tổng bộ nhớ làm việc tối đa 100 MB.
- **REQ-89 (OKR-3) — Nhanh khi chụp:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall hiện Lớp phủ cùng Ảnh đóng băng trong tối đa 300 ms.

## Invariants & Boundaries

- Binding invariants: `INV-1` (độc lập với Zalo), `INV-2` (không dùng tài sản của Zalo), `INV-3` (không gọi dịch vụ Zalo), `INV-4` (nhận diện riêng: tên SnapVN, icon khung ngắm #0F7B6C), `INV-5` (ảnh không rời máy), `INV-6` (không tự ghi).
- Must not change: story này chưa có Bảng công cụ, Thanh hành động hay Dấu vẽ; S2 làm các phần đó. Ở REQ-39, phần "giữ Dấu vẽ, dời Bảng công cụ và Thanh hành động" kiểm ở S2.
- Must not change: chỉ hỗ trợ Windows 11 x64 trong đợt này.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-01, 05, 17 | Chạy `snapvn.exe` lần đầu | Không mở cửa sổ nào; có biểu tượng Khay; config ghi `Ctrl+Alt+Z` | Thủ công, đọc `%APPDATA%\SnapVN\config.toml` |
| REQ-02 | Chạy exe lần hai | Vẫn chỉ một tiến trình `snapvn.exe` | `tasklist` |
| REQ-24, 25, 26 | Nhấn Ctrl+Alt+Z | Lớp phủ 2560x1600 phủ cả taskbar; pixel khớp ra = 0,5 x vào + 26 ±1 | `ui.ps1` + `an4.py` (danh sách kiểm A1, A2) |
| REQ-28 đến 31 | Mở Lớp phủ, chờ | Hộp gợi ý 619x225 tại y=32; đổi Mẹo; ẩn sau 5,0 ± 0,1 s | `hint.ps1` (A3 đến A7) |
| REQ-33 đến 38 | Kéo từ (900,500) đến (1300,800) | Viền nét đứt, 8 Tay nắm, Kính lúp 129 px, nhãn `(1300,800)` | Ảnh thô so với `obs-r2/34` (B3 đến B7) |
| REQ-39, 40 | Kéo Tay nắm; giữ Shift rồi rê chuột | Vùng chọn đổi cỡ; Shift không dời | Thủ công |
| REQ-67, 69, 70, 71 | Chọn (1200,700) đến (1650,1000), nhấn Enter | Clipboard có ảnh 451x301, Lớp phủ đóng | `Clipboard.GetImage()` |
| REQ-32, 82 | ESC; Alt+Tab khi Lớp phủ mở | Lớp phủ đóng ngay | Thủ công |
| REQ-81 | Nhấn Ctrl+Alt+Z khi Lớp phủ mở | Không có gì xảy ra | Thủ công |
| REQ-07, 08, 09 | Bấm trái Khay; menu → `Thoát SnapVN` | Bấm trái thì chụp; Thoát thì gỡ biểu tượng, hết tiến trình | `tasklist` |
| REQ-19, 20 | Một ứng dụng khác giữ sẵn Ctrl+Alt+Z, rồi chạy SnapVN | Thông báo phím bị chiếm; bấm trái Khay vẫn chụp được | Script giữ phím bằng `RegisterHotKey` |
| REQ-85 | Script khoá clipboard (`OpenClipboard`), nhấn Enter | Thông báo lỗi, Lớp phủ còn mở | Negative test |
| REQ-83, 86 | Panic giả lập (feature `fault`) trong overlay | Về chờ; lần nhấn sau chụp được | Bản dựng `--features fault` |
| REQ-80 | 10 lần chụp liên tiếp | Bộ nhớ trở về mức chờ ±5 MB | `tasklist` |
| REQ-88 (OKR-2) | 5 phút sau khởi động, Lớp phủ đóng | ≤ 100 MB | `tasklist` |
| REQ-89 (OKR-3) | 20 lần Ctrl+Alt+Z | Mọi lần ≤ 300 ms trong `timing.log` và trong `timing.ps1` | AD-8 |
| INV-1, 3, 5 | Zalo tắt; theo dõi mạng | Chụp được; không có kết nối TCP hay UDP | `Get-NetTCPConnection -OwningProcess` |

Verify: Trên Windows 11 với Zalo tắt: nhấn Ctrl+Alt+Z, kéo chọn, nhấn Enter, dán vào Paint; làm ba lần liên tiếp, ảnh đúng kích thước; ESC đóng ngay; `Thoát SnapVN` dừng tiến trình.

## References

- parent — _bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md
- architecture — _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md (AD-1 đến AD-9)
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#surfaces
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#state-patterns
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/mockups/snapvn-prototype.html

## Notes

- Decision: 2026-12-20 — Bấm trái biểu tượng Khay là chụp ngay (UX đã duyệt); menu có `Chụp ngay`, `Cài đặt…` (S3 nối), `Thoát SnapVN`.
- Decision: 2026-12-20 — Mã nguồn đặt ở `snapvn/` tại gốc repo, crate Rust nhị phân (arch-epic).
