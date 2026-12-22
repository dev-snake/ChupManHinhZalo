---
id: 2
type: story
title: "Chú thích và Lưu trên GNOME"
parent: epic-snapvn-linux
covers: [REQ-41, REQ-42, REQ-43, REQ-44, REQ-46, REQ-47, REQ-48, REQ-49, REQ-50, REQ-51, REQ-52, REQ-53, REQ-54, REQ-55, REQ-56, REQ-57, REQ-58, REQ-59, REQ-60, REQ-61, REQ-62, REQ-64, REQ-65, REQ-66, REQ-68, REQ-72, REQ-73, REQ-74, REQ-76, REQ-77, REQ-78, REQ-79, REQ-84, REQ-119, REQ-120, REQ-121]
invariants: [INV-2, INV-5, INV-6]
context: [_bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md, _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md]
after: [1]
refined: true
hitl: false
risk: medium
---

# Chú thích và Lưu trên GNOME

## Description

Người chụp vẽ, viết chữ tiếng Việt, làm mờ, hoàn tác rồi Lưu PNG hoặc Copy ảnh kèm Dấu vẽ, với thao tác và số đo giống bản Windows.

## Requirements

- **REQ-41 — Phím chọn hình:** WHEN Người chụp nhấn Alt+A, Alt+C hoặc Alt+R, Ứng dụng shall chọn `Vẽ hình` với mũi tên, elip hoặc chữ nhật tương ứng.
- **REQ-42 — Bảng công cụ bên phải:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Bảng công cụ dọc sát bên phải Vùng chọn, căn đáy với Vùng chọn.
- **REQ-43 — Lật sang trái:** IF không đủ chỗ bên phải Vùng chọn, THEN Ứng dụng shall đặt Bảng công cụ bên trái Vùng chọn, vẫn căn đáy.
- **REQ-44 — Thanh hành động dưới Vùng chọn:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Thanh hành động ngang dưới Vùng chọn, căn phải theo cạnh phải Vùng chọn.
- **REQ-46 — Sáu mục Bảng công cụ:** Ứng dụng shall xếp Bảng công cụ sáu mục từ trên xuống: `Chú thích`, `Vẽ`, `Vẽ hình`, `Làm mờ`, `Chọn màu và nét vẽ`, `Undo`.
- **REQ-47 — Bốn nút Thanh hành động:** Ứng dụng shall xếp Thanh hành động bốn nút từ trái sang: `Thoát`, `Lưu`, `Copy`, `Copy và thoát`.
- **REQ-48 — Nút chạy như phím tắt:** WHEN Người chụp chọn một nút trên Thanh hành động, Ứng dụng shall làm đúng việc của phím tắt nút đó.
- **REQ-49 — Tooltip:** WHEN con trỏ dừng trên một mục của Bảng công cụ hay Thanh hành động, Ứng dụng shall hiện tooltip tên và phím tắt.
- **REQ-50 — Công cụ đang chọn:** Ứng dụng shall hiện công cụ đang chọn với nền đen và biểu tượng xanh dương.
- **REQ-51 — Mặc định chọn Vẽ:** WHEN Người chụp thả chuột, Ứng dụng shall chọn công cụ `Vẽ`.
- **REQ-52 — Phím tắt công cụ:** WHEN Người chụp nhấn Alt+T, Alt+D hoặc Alt+B, Ứng dụng shall chọn công cụ `Chú thích`, `Vẽ` hoặc `Làm mờ` tương ứng.
- **REQ-53 — Dải chọn hình:** WHEN Người chụp chọn `Vẽ hình`, Ứng dụng shall mở Dải chọn hình ngang với bốn hình: chữ nhật, mũi tên, elip, đường thẳng.
- **REQ-54 — Biểu tượng theo hình:** WHEN Người chụp chọn một hình, Ứng dụng shall đổi biểu tượng của nút `Vẽ hình` thành hình đó.
- **REQ-55 — Dải chọn màu:** WHEN Người chụp chọn `Chọn màu và nét vẽ`, Ứng dụng shall mở Dải chọn màu gồm #FF0000, #7ED321, #0000FF, #000000 và thanh trượt cỡ nét.
- **REQ-56 — Màu mặc định:** WHEN Lớp phủ mở, Ứng dụng shall đặt màu vẽ mặc định là #FF0000.
- **REQ-57 — Nét mặc định:** WHEN Lớp phủ mở, Ứng dụng shall đặt nét vẽ mặc định dày khoảng 4 px, khử răng cưa.
- **REQ-58 — Bút tự do:** WHILE công cụ `Vẽ` đang chọn, Ứng dụng shall vẽ nét tự do theo đường chuột.
- **REQ-59 — Chữ nhật rỗng:** WHEN Người chụp kéo chuột với hình chữ nhật, Ứng dụng shall vẽ hình chữ nhật rỗng, góc bo nhẹ theo nét.
- **REQ-60 — Mũi tên đầu đặc:** WHEN Người chụp kéo chuột với mũi tên, Ứng dụng shall vẽ mũi tên có đầu tam giác đặc.
- **REQ-61 — Elip và đường thẳng:** WHEN Người chụp kéo chuột với elip hoặc đường thẳng, Ứng dụng shall vẽ hình bằng màu và nét đang chọn.
- **REQ-62 — Ô nhập chữ:** WHEN Người chụp bấm vào Vùng chọn với công cụ `Chú thích`, Ứng dụng shall tạo ô nhập chữ viền 1 px #ECECEC, mép trái tại điểm bấm, kéo tới mép phải Vùng chọn.
- **REQ-64 — Nền chữ:** WHEN Người chụp chốt chữ, Ứng dụng shall đặt sau chữ nền chữ nhật vàng nhạt khoảng #F2F2C2 độ mờ khoảng 67%, ôm sát chữ.
- **REQ-65 — Làm mờ khảm ô:** WHEN Người chụp kéo chuột với `Làm mờ`, Ứng dụng shall khảm ảnh chụp theo đường kéo bằng ô 8x8 px khớp lưới màn hình, không đụng Dấu vẽ có sẵn.
- **REQ-66 — Undo:** WHEN Người chụp nhấn Ctrl+Z hoặc chọn `Undo`, Ứng dụng shall xoá Dấu vẽ vừa thêm gần nhất.
- **REQ-68 — Dấu vẽ vào Ảnh kết quả:** Ứng dụng shall đưa vào Ảnh kết quả mọi Dấu vẽ nằm trong Vùng chọn.
- **REQ-72 — Ctrl+C chép ảnh:** WHEN Người chụp nhấn Ctrl+C, Ứng dụng shall đặt Ảnh kết quả vào clipboard.
- **REQ-73 — Ctrl+C xong thì đóng:** WHEN Ứng dụng đã đặt Ảnh kết quả vào clipboard theo Ctrl+C, Ứng dụng shall đóng Lớp phủ.
- **REQ-74 — Enter xuống dòng khi gõ:** WHILE ô nhập chữ đang mở, Ứng dụng shall dùng Enter để xuống dòng trong ô, không chép ảnh và không đóng Lớp phủ.
- **REQ-76 — Mặc định hộp thoại Lưu:** Ứng dụng shall điền sẵn thư mục Documents và tên `screenshot_<số giây Unix>` trong hộp thoại Lưu.
- **REQ-77 — Lưu thành PNG:** Ứng dụng shall lưu Ảnh kết quả thành tệp PNG.
- **REQ-78 — Cancel quay lại:** WHEN Người chụp bấm Cancel trong hộp thoại Lưu, Ứng dụng shall quay lại Lớp phủ với Vùng chọn và Dấu vẽ còn nguyên.
- **REQ-79 — Lưu xong thì đóng:** WHEN Ứng dụng đã lưu tệp, Ứng dụng shall đóng Lớp phủ.
- **REQ-84 — Lỗi ghi tệp:** IF Ứng dụng không ghi được tệp, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-119 — Kiểu chữ:** Ứng dụng shall hiện chữ bằng màu đang chọn, phông có sẵn trên Ubuntu, chữ hoa cao khoảng 35 px.
- **REQ-120 — Đè lên dock:** IF Vùng chọn sát mép dưới, THEN Ứng dụng shall đặt Thanh hành động dưới Vùng chọn, dù đè lên dock.
- **REQ-121 — Mở hộp thoại Lưu:** WHEN Người chụp nhấn Ctrl+S, Ứng dụng shall mở hộp thoại Lưu của GNOME.

## Invariants & Boundaries

- Binding invariants: `INV-2` (không dùng tài sản của Zalo), `INV-5` (ảnh không rời máy), `INV-6` (không tự ghi).
- Must not change: hành vi story 1 đã kiểm: Lớp phủ, Hộp gợi ý, Kính lúp, Enter, ESC, thiết lập quyền, Khay, vá biểu tượng chia sẻ.
- Must not change: hành vi và số đo của bản Windows. Phần dùng chung chuyển sang `snapvn-core` theo AD-11, kiểm lại bản Windows ngay sau đó.
- Kiểm nốt phần story 1 để lại: đổi cỡ Vùng chọn (REQ-39) và thay ảnh sạch (REQ-107) giữ nguyên Dấu vẽ; hai thanh đi theo Vùng chọn.
- Số đo: [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md) mục C, D, E. Nét chữ được phép khác.

## Verification

Mọi ca chạy trong máy ảo Ubuntu 26.04, 150%, trừ ca "Bản Windows". So điểm ảnh bằng ảnh chụp từ QEMU.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| Bản Windows (AD-11) | Sau khi chuyển phần dùng chung | clippy sạch, đủ kiểm thử; vẽ đủ công cụ rồi Copy, ảnh trùng từng điểm ảnh với bản dựng trước khi chuyển | Lệnh trong `AGENTS.md`; hai bản dựng, cùng một chuỗi thao tác |
| REQ-42, 44, 46, 47, 50, 51 | Chọn (900,500) đến (1200,1000) | Bảng công cụ 6 ô 68 px, x=1206, đáy y=1000, bút đang chọn (nền #000000, biểu tượng #0068FF); Thanh hành động 4 ô, mép phải 1200, đỉnh y=1006; lệch tối đa 1 px | So điểm ảnh (C1 đến C5) |
| REQ-43, 120 | Vùng chọn sát mép phải và mép dưới | Bảng công cụ ở bên trái; Thanh hành động nằm trong màn hình, đè lên dock | So điểm ảnh |
| REQ-49 | Rê chuột lên từng ô, đợi 1,5 giây | Tooltip nền trắng, đúng tên và phím tắt | Ảnh chụp (C6) |
| REQ-41, 52 đến 54 | Bấm `Vẽ hình`; Alt+A, C, R, T, D, B | Dải chọn hình 272x68; biểu tượng ô đổi theo hình; đúng công cụ | Ảnh chụp (C7, D10) |
| REQ-55 đến 57 | Mở dải màu; chọn #7ED321; kéo thanh trượt | Dải 272x136; nét sau mang màu và độ dày mới; mặc định #FF0000, 4 px | So điểm ảnh (C8, D1, D2) |
| REQ-58 đến 61 | Vẽ bút, chữ nhật, mũi tên, elip, đường thẳng | Đúng hình; nét dừng ở mép Vùng chọn | So điểm ảnh (D2 đến D4) |
| REQ-62, 64, 74, 119 | Alt+T, bấm, gõ hai dòng, đổi công cụ | Khung #ECECEC tới mép phải; Enter xuống dòng; chữ hoa cao 35 px, sai số 2; nền #F2F2C2 khoảng 67% sau khi chốt | So điểm ảnh (D5 đến D8) |
| REQ-62, 68 | Gõ `Tiếng Việt có dấu` bằng Unikey kiểu Telex, nhấn Ctrl+C khi từ cuối còn gạch chân | Ảnh có đủ chữ, đúng dấu, kể cả từ cuối | Bộ gõ `ibus-unikey` có sẵn trong Ubuntu |
| REQ-65 | Alt+B, kéo qua chữ và qua một mũi tên có trước | Ô 8x8 khớp lưới màn hình; mũi tên nằm trên | So điểm ảnh (D9) |
| REQ-66 | Ctrl+Z; ô `Undo`; Undo khi hết Dấu vẽ | Mất Dấu vẽ cuối; hết Dấu vẽ thì không có gì xảy ra | Ảnh chụp (D11) |
| REQ-48, 68, 72, 73 | Ctrl+C; ô `Copy`; ô `Copy và thoát`; Enter; ô `Thoát` | Clipboard có Dấu vẽ, đúng cỡ, trùng Lớp phủ; Lớp phủ đóng. `Thoát` không ghi clipboard | `spike/paste.py`, so điểm ảnh (E1) |
| REQ-76, 121 | Ctrl+S; ô `Lưu` | Hộp thoại Lưu ở Documents, tên `screenshot_<giây Unix>.png`; Lớp phủ còn mở | Ảnh chụp (E2) |
| REQ-77, 79 | Bấm Save | PNG 24 bit, 144 dpi, có Dấu vẽ; Lớp phủ đóng | Đọc tệp (E4) |
| REQ-78 | Bấm Cancel, rồi Enter | Lớp phủ, Vùng chọn, Dấu vẽ còn nguyên; bàn phím vẫn dùng được | So điểm ảnh (E3) |
| REQ-84 | Lưu vào thư mục không có quyền ghi | Thông báo `Không lưu được tệp: <lý do>.`; Lớp phủ còn mở | Negative test |
| REQ-77 | Gõ tên không có `.png`; tên đó cộng `.png` đã tồn tại | Tệp có đuôi `.png`; tệp cũ không bị ghi đè khi chưa hỏi | Negative test |
| REQ-107, 108 | Vẽ, làm mờ và Lưu trước khi ảnh sạch đến | Dấu vẽ giữ nguyên; ô mờ và tệp lưu lấy màu từ ảnh sạch | Bản dựng `--features fault`, `slow` |
| REQ-39 | Có Dấu vẽ, kéo Tay nắm | Dấu vẽ giữ chỗ; hai thanh đi theo | So điểm ảnh |
| REQ-80, 123 | 10 lần chụp có vẽ, có chữ, có lưu | Bộ nhớ về mức chờ, chênh tối đa 5 MB | PSS |
| INV-5, 6 | ESC và `Thoát` sau khi vẽ | Clipboard và Documents không đổi; không có socket mạng | `ls`, `ss -tunap` |
| Hồi quy story 1 | Chụp nguội, chụp nóng, ESC, Alt+Tab, lỗi giả lập | Như trong `s1-results.md` | Bài thử của story 1 |

Verify: Trong máy ảo, chạy UJ-2: chọn vùng, vẽ mũi tên, ghi chữ tiếng Việt, làm mờ, Ctrl+Z, Ctrl+S lưu PNG; mở tệp ra thấy đúng như đã chú thích. Làm lại rồi bấm Cancel: Dấu vẽ còn nguyên.

## References

- parent — _bmad-output/epic-snapvn-linux/epic-snapvn-linux.md, section Requirements
- architecture — _bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md (AD-10, AD-11, AD-16, AD-19)
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#component-patterns
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#key-flows
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/mockups/snapvn-prototype.html
- design — _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md (C1 đến C8, D1 đến D11, E1 đến E4)

## Notes

- Decision: 2026-12-22 — Hành vi chưa ghi trong Requirements thì theo bản Windows đã nghiệm thu. Đang gõ chữ mà nhấn Ctrl+C hoặc Ctrl+S thì chữ được chốt rồi mới xuất ảnh; Ctrl+Z khi đang gõ không làm gì; kéo ngoài Vùng chọn không làm gì.
- Decision: 2026-12-22 — Vị trí và tiêu đề hộp thoại Lưu do GNOME quyết định, vì Wayland không cho Ứng dụng đặt chỗ cửa sổ. Khác E2 của danh sách kiểm.
- Decision: 2026-12-22 — Gõ tên thiếu `.png` thì Ứng dụng tự thêm. Nếu tệp đó đã có, Ứng dụng báo lỗi lưu thay vì ghi đè.
- Decision: 2026-12-22 — Story này kiểm hoàn toàn trong máy ảo; máy thật để S4 (`hitl: false`).
