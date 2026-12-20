---
id: 2
type: story
title: "Chú thích và Lưu"
parent: epic-chup-man-hinh
covers: [REQ-41, REQ-42, REQ-43, REQ-44, REQ-45, REQ-46, REQ-47, REQ-48, REQ-49, REQ-50, REQ-51, REQ-52, REQ-53, REQ-54, REQ-55, REQ-56, REQ-57, REQ-58, REQ-59, REQ-60, REQ-61, REQ-62, REQ-63, REQ-64, REQ-65, REQ-66, REQ-68, REQ-72, REQ-73, REQ-74, REQ-75, REQ-76, REQ-77, REQ-78, REQ-79, REQ-84]
invariants: [INV-5, INV-6]
context: [_bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md, _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md]
after: [1]
refined: true
hitl: false
risk: medium
---

# Chú thích và Lưu

## Description

Người chụp vẽ, viết chữ, làm mờ, hoàn tác rồi Lưu PNG hoặc Copy ảnh kèm Dấu vẽ, với Thanh hành động bốn nút.

## Requirements

- **REQ-41 — Phím chọn hình:** WHEN Người chụp nhấn Alt+A, Alt+C hoặc Alt+R, Ứng dụng shall chọn `Vẽ hình` với mũi tên, elip hoặc chữ nhật tương ứng. [ASSUMPTION: Alt+R mới thấy trong Mẹo, chưa bấm thử]
- **REQ-42 — Bảng công cụ bên phải:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Bảng công cụ dọc sát bên phải Vùng chọn, căn đáy với Vùng chọn.
- **REQ-43 — Lật sang trái:** IF không đủ chỗ bên phải Vùng chọn, THEN Ứng dụng shall đặt Bảng công cụ bên trái Vùng chọn, vẫn căn đáy.
- **REQ-44 — Thanh hành động dưới Vùng chọn:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Thanh hành động ngang dưới Vùng chọn, căn phải theo cạnh phải Vùng chọn.
- **REQ-45 — Đè lên taskbar:** IF Vùng chọn sát mép dưới, THEN Ứng dụng shall đặt Thanh hành động dưới Vùng chọn, dù đè lên taskbar.
- **REQ-46 — Sáu mục Bảng công cụ:** Ứng dụng shall xếp Bảng công cụ sáu mục từ trên xuống: `Chú thích`, `Vẽ`, `Vẽ hình`, `Làm mờ`, `Chọn màu và nét vẽ`, `Undo`.
- **REQ-47 — Bốn nút Thanh hành động:** Ứng dụng shall xếp Thanh hành động bốn nút từ trái sang: `Thoát`, `Lưu`, `Copy`, `Copy và thoát`. *(Đổi 2026-12-20 theo UX epic đã duyệt.)*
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
- **REQ-61 — Elip và đường thẳng:** WHEN Người chụp kéo chuột với elip hoặc đường thẳng, Ứng dụng shall vẽ hình bằng màu và nét đang chọn. [ASSUMPTION: kiểu chưa rõ]
- **REQ-62 — Ô nhập chữ:** WHEN Người chụp bấm vào Vùng chọn với công cụ `Chú thích`, Ứng dụng shall tạo ô nhập chữ viền 1 px #ECECEC, mép trái tại điểm bấm, kéo tới mép phải Vùng chọn.
- **REQ-63 — Kiểu chữ:** Ứng dụng shall hiện chữ bằng màu đang chọn, phông giống Segoe UI, chữ hoa cao khoảng 35 px. [ASSUMPTION: phông nhận bằng mắt]
- **REQ-64 — Nền chữ:** WHEN Người chụp chốt chữ, Ứng dụng shall đặt sau chữ nền chữ nhật vàng nhạt khoảng #F2F2C2 độ mờ khoảng 67%, ôm sát chữ.
- **REQ-65 — Làm mờ khảm ô:** WHEN Người chụp kéo chuột với `Làm mờ`, Ứng dụng shall khảm ảnh chụp theo đường kéo bằng ô 8x8 px khớp lưới màn hình, không đụng Dấu vẽ có sẵn. [ASSUMPTION: độ rộng cọ chưa đo]
- **REQ-66 — Undo:** WHEN Người chụp nhấn Ctrl+Z hoặc chọn `Undo`, Ứng dụng shall xoá Dấu vẽ vừa thêm gần nhất.
- **REQ-68 — Dấu vẽ vào Ảnh kết quả:** Ứng dụng shall đưa vào Ảnh kết quả mọi Dấu vẽ nằm trong Vùng chọn.
- **REQ-72 — Ctrl+C chép ảnh:** WHEN Người chụp nhấn Ctrl+C, Ứng dụng shall đặt Ảnh kết quả vào clipboard.
- **REQ-73 — Ctrl+C xong thì đóng:** WHEN Ứng dụng đã đặt Ảnh kết quả vào clipboard theo Ctrl+C, Ứng dụng shall đóng Lớp phủ.
- **REQ-74 — Enter xuống dòng khi gõ:** WHILE ô nhập chữ đang mở, Ứng dụng shall dùng Enter để xuống dòng trong ô, không chép ảnh và không đóng Lớp phủ.
- **REQ-75 — Mở hộp thoại Lưu:** WHEN Người chụp nhấn Ctrl+S, Ứng dụng shall mở hộp thoại Lưu của Windows.
- **REQ-76 — Mặc định hộp thoại Lưu:** Ứng dụng shall điền sẵn thư mục Documents và tên `screenshot_<số giây Unix>` trong hộp thoại Lưu.
- **REQ-77 — Lưu thành PNG:** Ứng dụng shall lưu Ảnh kết quả thành tệp PNG.
- **REQ-78 — Cancel quay lại:** WHEN Người chụp bấm Cancel trong hộp thoại Lưu, Ứng dụng shall quay lại Lớp phủ với Vùng chọn và Dấu vẽ còn nguyên.
- **REQ-79 — Lưu xong thì đóng:** WHEN Ứng dụng đã lưu tệp, Ứng dụng shall đóng Lớp phủ.
- **REQ-84 — Lỗi ghi tệp:** IF Ứng dụng không ghi được tệp, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.

## Invariants & Boundaries

- Binding invariants: `INV-5` (ảnh không rời máy; tệp chỉ ghi khi người chụp chọn Lưu), `INV-6` (chỉ ghi clipboard hoặc tệp khi Copy, Lưu hoặc Enter).
- Must not change: hành vi của story 1 (Lớp phủ, Hộp gợi ý, Kính lúp, Enter = Copy rồi thoát, độ trễ ≤ 300 ms, bộ nhớ khi chờ ≤ 100 MB).
- Must not change: REQ-39 phần còn lại do story này kiểm: đổi cỡ Vùng chọn giữ nguyên Dấu vẽ, Bảng công cụ và Thanh hành động đi theo.
- Số đo giao diện: [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md) mục C và D; thứ tự và nhãn bốn nút theo [EXPERIENCE.md#component-patterns](../ux-epic-snapvn/EXPERIENCE.md#component-patterns).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-42, 44, 46, 47, 50, 51 | Chọn (1200,700)-(1500,900) | Bảng công cụ 6 ô 68 px, x=1506, đáy y=899, bút đang chọn (nền #000, icon #0068FF); Thanh hành động 4 ô, mép phải 1499, đỉnh y=906 | `an4.py` so với `obs-r2/12` (C1–C4) |
| REQ-43, 45 | Chọn vùng sát mép phải và mép dưới | Bảng công cụ lật sang trái; Thanh hành động vẫn ở dưới, đè lên taskbar | Ảnh thô |
| REQ-49 | Rê chuột lên từng ô 1,5 s | Tooltip nền trắng, đúng chuỗi (✓ = `Copy và thoát (Enter)`) | Ảnh thô (C6) |
| REQ-53, 54, 41 | Bấm Vẽ hình; Alt+A/C/R | Bảng phụ trắng 272x68; icon ô đổi theo hình | Ảnh thô (C7, D10) |
| REQ-55, 56, 57 | Bấm ô màu; chọn #7ED321; kéo thanh trượt | Bảng phụ 272x136; nét sau mang màu và độ dày mới; mặc định #FF0000, khoảng 4 px | Đo pixel (C8, D1, D2) |
| REQ-58..61 | Vẽ bút, chữ nhật, mũi tên, elip, đường thẳng | Đúng hình; bút kéo ra ngoài thì dừng ở mép | Đo pixel (D3, D4) |
| REQ-62..64, 74 | Alt+T, bấm, gõ "abc", Enter, gõ "Xin", đổi công cụ | Khung #ECECEC; Enter xuống dòng; nền #F2F2C2 khoảng 67% sau khi chốt | Đo pixel (D5–D8) |
| REQ-65 | Alt+B, kéo qua chữ | Ô khảm 8x8 khớp lưới; mũi tên có trước vẫn nằm trên | Đo pixel (D9) |
| REQ-66 | Ctrl+Z, nút Undo | Mất Dấu vẽ cuối | Ảnh thô |
| REQ-68, 72, 73, 48 | Ctrl+C, nút Copy, nút ✓ | Clipboard có Dấu vẽ, đúng cỡ; Lớp phủ đóng | `Clipboard.GetImage()` |
| REQ-75, 76 | Ctrl+S, nút Lưu | Hộp thoại "Save as", Documents, `screenshot_<giây Unix>`, PNG | Ảnh thô (E2) |
| REQ-77, 79 | Lưu vào thư mục tạm | Tệp PNG 24 bit, 144 dpi, có Dấu vẽ; Lớp phủ đóng | Đọc tệp (E4) |
| REQ-78 | Cancel | Về Lớp phủ, mọi thứ còn nguyên | Ảnh thô (E3) |
| REQ-84 | Lưu vào thư mục chỉ đọc | Thông báo "Không lưu được tệp: <lý do>.", Lớp phủ còn mở | Negative test |
| REQ-39 | Có Dấu vẽ, kéo Tay nắm | Dấu vẽ giữ chỗ, hai thanh đi theo | Ảnh thô |

Verify: Trên Windows 11, chạy UJ-2 đủ năm bước: chọn vùng, vẽ mũi tên, ghi chữ, làm mờ, Ctrl+Z, Ctrl+S lưu PNG; mở tệp ra thấy đúng như đã chú thích; lặp lại và bấm Cancel thì Dấu vẽ còn nguyên.

## References

- parent — _bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#component-patterns
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/mockups/snapvn-prototype.html
- architecture — _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md (AD-4, AD-7)

## Notes

- Decision: 2026-12-20 — Thanh hành động có bốn nút; nút ✓ màu #00B64D làm như Enter (UX đã duyệt).
- Decision: 2026-12-20 — Bảng phụ Vẽ hình: ô được rê chuột hoặc đang chọn có nền #EDEDED, icon #0068FF (UX đã duyệt).
- Assumption: Khi đã có Vùng chọn, kéo chuột ngoài Vùng chọn không làm gì (`deferred-work.md`, chưa quan sát Zalo).
