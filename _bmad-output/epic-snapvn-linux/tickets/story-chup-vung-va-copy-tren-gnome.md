---
id: 1
type: story
title: "Chụp vùng và Copy trên GNOME"
parent: epic-snapvn-linux
covers: [REQ-01, REQ-02, REQ-05, REQ-07, REQ-08, REQ-09, REQ-20, REQ-24, REQ-26, REQ-28, REQ-29, REQ-30, REQ-31, REQ-32, REQ-33, REQ-34, REQ-35, REQ-36, REQ-37, REQ-38, REQ-39, REQ-40, REQ-67, REQ-69, REQ-70, REQ-71, REQ-80, REQ-81, REQ-82, REQ-83, REQ-86, REQ-101, REQ-102, REQ-103, REQ-104, REQ-105, REQ-106, REQ-107, REQ-108, REQ-109, REQ-110, REQ-111, REQ-123, REQ-124]
okrs: [OKR-2, OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6]
context: [_bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md, _bmad-output/research-snapvn-linux/research-snapvn-linux.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md, _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md]
after: []
refined: true
hitl: true
risk: high
---

# Chụp vùng và Copy trên GNOME

## Description

Người chụp cấp quyền một lần, nhấn Phím chụp, kéo chọn, nhấn Enter và dán được ảnh sạch, kể cả khi chụp liên tiếp. Người thật chạy bản đo trên một máy thật cài Ubuntu 26.04 GNOME.

## Requirements

- **REQ-01 — Chạy nền chờ phím:** WHEN Người chụp mở Ứng dụng, Ứng dụng shall chạy nền và chờ Phím chụp mà không mở cửa sổ nào.
- **REQ-02 — Một bản chạy duy nhất:** IF Người chụp mở Ứng dụng khi nó đang chạy, THEN Ứng dụng shall giữ đúng một bản đang chạy.
- **REQ-05 — Biểu tượng Khay:** WHILE Ứng dụng đang chạy, Ứng dụng shall giữ một biểu tượng trên Khay.
- **REQ-07 — Chụp ngay:** WHEN Người chụp chọn `Chụp ngay` trên Khay, Ứng dụng shall bắt đầu một lần chụp như khi nhấn Phím chụp.
- **REQ-08 — Thoát dừng Ứng dụng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall dừng mọi tiến trình của nó.
- **REQ-09 — Thoát gỡ biểu tượng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall gỡ biểu tượng của nó khỏi Khay.
- **REQ-20 — Dự phòng Chụp ngay:** IF Phím chụp không đăng ký được, THEN Ứng dụng shall vẫn nhận lệnh `Chụp ngay` từ Khay.
- **REQ-24 — Chụp khi nhấn phím:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall chụp màn hình chính thành Ảnh đóng băng theo điểm ảnh vật lý.
- **REQ-26 — Lớp tối:** WHILE Lớp phủ đang mở, Ứng dụng shall phủ lên Ảnh đóng băng lớp xám #333333 độ mờ 50% (mỗi kênh: ra = 0,5 x vào + 26).
- **REQ-28 — Hộp gợi ý ở giữa mép trên:** WHEN Lớp phủ mở, Ứng dụng shall hiện Hộp gợi ý 619x225 px căn giữa, cách đỉnh 32 px, nền khoảng #323232 độ mờ khoảng 75%, chữ trắng.
- **REQ-29 — Nội dung Hộp gợi ý:** Ứng dụng shall hiện trong Hộp gợi ý các dòng `Nhấn và kéo chuột để chọn vùng màn hình cần chụp`, `Giữ Shift và di chuột để di chuyển hình` và `Nhấn ESC để thoát` cỡ lớn.
- **REQ-30 — Dòng Mẹo ngẫu nhiên:** WHEN Lớp phủ mở, Ứng dụng shall chọn ngẫu nhiên dòng Mẹo trong số `Mẹo: Bấm Alt+A để vẽ mũi tên`, `Mẹo: Bấm Alt+C để vẽ hình tròn`, `Mẹo: Bấm Alt+R để vẽ hình chữ nhật`, `Mẹo: Bấm Alt+T để ghi chú`, `Mẹo: Bấm Alt+D để vẽ`.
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
- **REQ-80 — Giải phóng bộ nhớ:** WHEN Lớp phủ đóng, Ứng dụng shall giải phóng Ảnh đóng băng và Dấu vẽ khỏi bộ nhớ.
- **REQ-81 — Bỏ qua phím khi đang mở:** IF Người chụp nhấn Phím chụp khi Lớp phủ đang mở, THEN Ứng dụng shall bỏ qua lần nhấn đó.
- **REQ-82 — Mất focus thì đóng:** IF cửa sổ ngoài Ứng dụng giành focus khi Lớp phủ đang mở, THEN Ứng dụng shall đóng Lớp phủ.
- **REQ-83 — Về Trạng thái chờ:** WHEN một lần chụp kết thúc bất thường, Ứng dụng shall về Trạng thái chờ để lần nhấn Phím chụp sau chụp được.
- **REQ-86 — Lỗi chụp màn hình:** IF Ứng dụng không chụp được màn hình, THEN Ứng dụng shall hiện thông báo lỗi thay vì mở Lớp phủ.
- **REQ-101 — Thiết lập lần đầu:** WHEN Người chụp mở Ứng dụng lần đầu, Ứng dụng shall mở Cửa sổ Thiết lập để xin ba quyền: phím tắt, chụp màn hình, chia sẻ màn hình.
- **REQ-102 — Thiếu quyền:** IF một quyền còn thiếu khi Người chụp bắt đầu chụp, THEN Ứng dụng shall mở Cửa sổ Thiết lập và nêu quyền đó.
- **REQ-103 — Quyền đã bị từ chối:** IF Người chụp đã từ chối quyền chụp, THEN Ứng dụng shall nêu cách bật lại quyền trong Cửa sổ Thiết lập, và khi Người chụp bấm `Cấp quyền`, shall để GNOME hỏi lại.
- **REQ-104 — Phím mặc định:** WHEN Ứng dụng xin phím tắt lần đầu, Ứng dụng shall đề nghị GNOME gán Phím chụp là `Ctrl+Alt+Z`.
- **REQ-105 — Không có phím:** IF GNOME không gán Phím chụp, THEN Ứng dụng shall hiện thông báo chỉ cách dùng `Chụp ngay` trên Khay.
- **REQ-106 — Hiện Lớp phủ:** WHEN Ảnh đóng băng sẵn sàng, Ứng dụng shall hiện Lớp phủ kín màn hình, che cả thanh trên và dock.
- **REQ-107 — Đổi sang ảnh sạch:** WHEN ảnh sạch sẵn sàng sau khi Lớp phủ mở, Ứng dụng shall thay Ảnh đóng băng mà giữ nguyên Vùng chọn và Dấu vẽ.
- **REQ-108 — Đợi ảnh sạch:** IF Người chụp Copy hoặc Lưu trước khi có ảnh sạch, THEN Ứng dụng shall đợi ảnh sạch rồi mới tạo Ảnh kết quả.
- **REQ-109 — Không lọt biểu tượng chia sẻ:** Ứng dụng shall tạo Ảnh kết quả không chứa biểu tượng chia sẻ màn hình do chính Ứng dụng gây ra, kể cả khi chụp liên tiếp.
- **REQ-110 — Xoá tệp tạm của GNOME:** WHEN GNOME giao ảnh chụp dưới dạng tệp, Ứng dụng shall xoá đúng tệp đó ngay sau khi đọc.
- **REQ-111 — Lỗi clipboard:** IF Ứng dụng không đặt được ảnh vào clipboard, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-123 (OKR-2) — Nhẹ khi chờ:** WHILE Ứng dụng ở Trạng thái chờ, Ứng dụng shall dùng tổng bộ nhớ làm việc tối đa 100 MB.
- **REQ-124 (OKR-3) — Nhanh khi chụp:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall hiện Lớp phủ cùng Ảnh đóng băng trong tối đa 300 ms.

## Invariants & Boundaries

- Binding invariants: `INV-1` (độc lập với Zalo), `INV-2` (không dùng tài sản của Zalo), `INV-3` (không gọi dịch vụ Zalo), `INV-4` (nhận diện riêng), `INV-5` (ảnh không rời máy), `INV-6` (không tự ghi).
- Must not change: hành vi và số đo của bản Windows. Việc tách `snapvn-core` (AD-11) là commit đầu tiên, kiểm xong bản Windows rồi mới viết mã Linux.
- Must not change: story này chưa có Bảng công cụ, Thanh hành động hay Dấu vẽ; S2 làm các phần đó. Ở REQ-39 và REQ-107, phần giữ Dấu vẽ và dời hai thanh kiểm ở S2.
- Must not change: menu Khay của story này chỉ có `Chụp ngay` và `Thoát`; S3 thêm `Cài đặt`.
- Must not change: story này chưa đóng gói `.deb`. Tệp `.desktop` và biểu tượng được cài tạm vào thư mục người dùng, vì GNOME cần chúng để nhận app id (AD-12).

## Verification

Cột "Nơi kiểm": **VM** là máy ảo, **Thật** là máy thật. Số đo nghiệm thu chỉ lấy ở máy thật (AD-21).

| Case / ID | Input / Condition | Expected Observable Output | Nơi kiểm | Check Method |
| --- | --- | --- | --- | --- |
| Bản Windows (AD-11) | Sau commit tách `snapvn-core` | clippy sạch; đủ 21 kiểm thử đạt trên hai crate; chụp, chọn, Enter, dán vẫn chạy | Windows | Lệnh kiểm tra trong `AGENTS.md`; một lần chụp thử |
| REQ-101, 104 | Chạy lần đầu, chưa có tệp trạng thái | Cửa sổ Thiết lập xin đủ ba quyền theo thứ tự; hộp của GNOME điền sẵn `Ctrl+Alt+Z` | VM, Thật | Thủ công |
| REQ-01, 05 | Chạy lại sau khi đã thiết lập | Không có cửa sổ nào; có biểu tượng trên Khay | VM | Thủ công |
| REQ-02 | Chạy lần hai khi đang chạy | Chỉ một tiến trình `snapvn` | VM | `pgrep -c -x snapvn` |
| REQ-102 | Xoá `restore_token` rồi nhấn Phím chụp | Cửa sổ Thiết lập mở và nêu quyền chia sẻ màn hình | VM | Negative test |
| REQ-103 | Bấm Deny ở hộp quyền chụp, rồi nhấn Phím chụp; bấm `Cấp quyền` | Cửa sổ Thiết lập nêu cách bật lại; GNOME hỏi lại quyền chụp | VM | Negative test |
| REQ-105, 20 | Bấm Cancel ở hộp phím tắt của GNOME | Thông báo chỉ cách dùng `Chụp ngay`; `Chụp ngay` vẫn chụp được | VM | Negative test |
| REQ-24, 26, 106 | Nhấn Phím chụp ở 150% | Lớp phủ phủ cả thanh trên và dock; điểm ảnh khớp ra = 0,5 x vào + 26, sai số 1 | VM | `vm.py shot`, so điểm ảnh (A1, A2) |
| REQ-28 đến 31 | Mở Lớp phủ, chờ | Hộp gợi ý 619x225 tại y = 32; Mẹo đổi giữa các lần; ẩn sau 5,0 giây, sai số 0,1 | VM | `vm.py shot` theo mốc giờ (A3 đến A7) |
| REQ-33 đến 38 | Kéo từ (500,400) đến (900,700) | Viền nét đứt, 8 Tay nắm, Kính lúp 129 px, nhãn `(900,700)`; lệch tối đa 1 px | VM | `vm.py drag … giữ`, so với ảnh `obs-r2/34` (B3 đến B7) |
| REQ-33 | Bấm rồi thả, không kéo | Không có Vùng chọn | VM | B2 |
| REQ-39, 40 | Kéo Tay nắm; giữ Shift rồi rê chuột | Vùng chọn đổi cỡ; Shift không dời Vùng chọn | VM | Thủ công |
| REQ-67, 69 đến 71 | Kéo từ (500,400) đến (950,700) rồi Enter, ở 100% và 150% | Ảnh dán ra 451x301, khớp từng điểm ảnh với màn hình; Lớp phủ đóng | VM, Thật | `spike/paste.py` |
| REQ-107 | Kéo chọn trước khi ảnh sạch đến | Vùng chọn giữ nguyên khi ảnh được thay | VM | Bản dựng `--features fault`, ảnh sạch trễ 2 giây |
| REQ-108 | Nhấn Enter trước khi ảnh sạch đến | Lớp phủ đợi, rồi clipboard có ảnh sạch | VM | Như trên |
| REQ-109 | Chọn vùng phủ hết thanh trên; chụp hai lần cách 2 giây, có biểu tượng Khay | Không ảnh nào có biểu tượng chia sẻ; biểu tượng Khay đúng chỗ | VM, Thật | Mở hai ảnh; `spike/probe_diff.py` làm mẫu so |
| REQ-109 | Chụp, mở một video toàn màn hình, chụp lại trong 5 giây | Ảnh thứ hai là hình video, không có mảng thanh trên bị vá nhầm | VM | Mở ảnh |
| REQ-110 | 10 lần chụp, trong đó 5 lần nhấn ESC ngay | Thư mục Pictures giống hệt trước khi chụp | VM | `ls` trước và sau |
| REQ-32, 82 | ESC; Alt+Tab khi Lớp phủ mở | Lớp phủ đóng ngay | VM | Thủ công |
| REQ-81 | Nhấn Phím chụp khi Lớp phủ mở | Không có gì xảy ra | VM | Thủ công |
| REQ-07 đến 09 | Menu Khay: `Chụp ngay`, rồi `Thoát` | Chụp như khi nhấn phím; Thoát thì hết biểu tượng và hết tiến trình | VM | `pgrep -x snapvn` |
| REQ-83 | Panic giả lập trong Lớp phủ | Lớp phủ đóng; lần nhấn sau chụp được | VM | Bản dựng `--features fault` |
| REQ-86 | Screenshot trả lỗi giả lập | Thông báo lỗi; không còn Lớp phủ | VM | Bản dựng `--features fault` |
| REQ-111 | Clipboard trả lỗi giả lập, nhấn Enter | Thông báo lỗi; Lớp phủ còn mở | VM | Bản dựng `--features fault` |
| AD-13 | ScreenCast trả lỗi giả lập | Lớp phủ vẫn mở bằng ảnh Screenshot, chụp và dán được | VM | Bản dựng `--features fault` |
| AD-15 | `pkill -SEGV -f xdg-desktop-portal-gnome`, đợi 3 giây, nhấn Phím chụp | Phím vẫn chụp được, không phải mở lại Ứng dụng | VM | Negative test |
| REQ-80 | 10 lần chụp liên tiếp | Bộ nhớ trở về mức chờ, chênh tối đa 5 MB | VM | PSS trong `smaps_rollup` |
| REQ-123 (OKR-2) | 5 phút sau khi khởi động, đã chụp một lần | Tổng PSS tối đa 100 MB | Thật | AD-21 |
| REQ-124 (OKR-3) | 20 lần chụp nguội, cách nhau 6 giây | Trung vị tối đa 300 ms, không lần nào quá 500 ms | Thật | `timing.log` cộng `spike/keylog.py` (AD-21) |
| T-1 của thiết kế | 20 lần chụp nguội ở trên | Vùng `R` trong nhật ký không rỗng ở cả 20 lần | Thật | `timing.log` |
| T-3 của thiết kế | Kéo chọn liên tục 5 giây ở độ phân giải của máy | Khung hình trung vị tối đa 16,7 ms | Thật | `timing.log` |
| INV-1, 3, 5 | Không cài Zalo; chụp 5 lần | Chụp được; tiến trình không có socket TCP hay UDP | VM | `ss -tunap` |

Verify: Trên máy thật Ubuntu 26.04: chụp và dán ba lần liên tiếp đúng kích thước, vùng chọn phủ thanh trên, không ảnh nào có biểu tượng chia sẻ; ESC đóng ngay; `Thoát` dừng tiến trình; hai số đo OKR-2 và OKR-3 đạt.

## References

- parent — _bmad-output/epic-snapvn-linux/epic-snapvn-linux.md, section Requirements
- architecture — _bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md (AD-10 đến AD-19, AD-21)
- research — _bmad-output/research-snapvn-linux/research-snapvn-linux.md
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#surfaces
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#state-patterns
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/mockups/snapvn-prototype.html
- design — _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md (A1 đến A7, B1 đến B7, E5, E6)

## Notes

- Decision: 2026-12-22 — Bấm trái và bấm phải biểu tượng Khay đều mở menu, khác bản Windows (AD-18, thiết kế đã duyệt).
- Decision: 2026-12-22 — App id là `io.github.dev_snake.SnapVN` (AD-12).
- Decision: 2026-12-22 — Cửa sổ Thiết lập không cần thiết kế UX riêng (chủ dự án). Nội dung: tiêu đề `Thiết lập SnapVN`; ba dòng `Phím chụp`, `Chụp màn hình`, `Chia sẻ màn hình`, mỗi dòng một nút `Cấp quyền` đổi thành `Đã cấp`; nút cuối `Xong`.
- Decision: 2026-12-22 — Câu giải thích dưới dòng chia sẻ: `GNOME hiện biểu tượng cam trên thanh trên vài giây sau mỗi lần chụp. Biểu tượng này không có trong ảnh.`
- Decision: 2026-12-22 — Thông báo khi thiếu phím (REQ-105): `Chưa có phím chụp. Bấm biểu tượng SnapVN trên thanh trên rồi chọn Chụp ngay.`
- Decision: 2026-12-22 — Chỉ dẫn khi quyền bị từ chối (REQ-103): `Quyền chụp màn hình đang tắt. Bấm Cấp quyền ở dòng Chụp màn hình rồi chọn Allow.` Bấm `Cấp quyền` thì Ứng dụng xoá bản ghi từ chối của riêng nó để GNOME hỏi lại. Thay câu cũ chỉ tới Settings → Apps → SnapVN, vì GNOME 50 không có công tắc đó cho ứng dụng ngoài sandbox.
- Decision: 2026-12-22 — 20 lần đo OKR-3 đều là chụp nguội, vì đó là trường hợp chậm hơn và cũng trả lời T-1.
- Decision: 2026-12-22 — Story được code và kiểm trong máy ảo trước. Phần máy thật chạy cuối, và story chỉ được nghiệm thu khi phần đó đạt.
- Open question: Vì sao có lần mở Lớp phủ mất 707 ms (T-2)? Trả lời trong lúc làm, bằng nhật ký `timing`.
- Kiểm thêm vì rủi ro cao: sau 20 lần chụp nguội trên máy thật, chụp thêm 5 cặp cách nhau 1 đến 4 giây với vùng chọn phủ hết thanh trên, rồi mở từng ảnh xem có vệt cam hay biểu tượng Khay bị đôi.
