---
title: 'S2 — Chú thích và Lưu (SnapVN)'
type: feature
ticket: '2'
created: '2026-12-20'
status: built
baseline_revision: '920474844091f7ea7dfb4ebdc35b81eaa169f99a'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/epic-chup-man-hinh/tickets/story-chu-thich-va-luu.md
  - _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
  - _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md
  - _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-39 (phần Dấu vẽ), REQ-41, REQ-42, REQ-43, REQ-44, REQ-45, REQ-46, REQ-47, REQ-48, REQ-49, REQ-50, REQ-51, REQ-52, REQ-53, REQ-54, REQ-55, REQ-56, REQ-57, REQ-58, REQ-59, REQ-60, REQ-61, REQ-62, REQ-63, REQ-64, REQ-65, REQ-66, REQ-68, REQ-72, REQ-73, REQ-74, REQ-75, REQ-76, REQ-77, REQ-78, REQ-79, REQ-84; INV-5, INV-6

**Problem:** Sau story 1, SnapVN chỉ chọn vùng rồi Copy. Chưa có Bảng công cụ, Thanh hành động, chú thích và Lưu PNG.

**Approach:** Thêm module `annot` (Dấu vẽ và vẽ chúng), `toolbar` (bố cục, icon, bảng phụ, tooltip), `save` (IFileSaveDialog, ghép ảnh bằng WIC render target, PNG bằng WIC) vào crate `snapvn`, nối vào Lớp phủ hiện có. Số đo lấy từ danh sách kiểm OKR-1 mục C, D, E.

## Boundaries & Constraints

**Always:** INV-5, INV-6. Mọi số đo đặt trong `theme.rs`, theo px@150% và nhân DPI/144. Giữ hành vi và mốc hiệu năng của story 1. Hộp thoại Lưu và mọi lệnh gọi Win32 có thể dispatch thông điệp phải chạy khi không giữ borrow của `OVERLAY`.

**Never:** Cài đặt, đổi phím, khởi động cùng Windows (story 3). OCR, Chia sẻ, Gửi vào chat. Crate mới ngoài `windows`/`windows-numerics`.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-42, 44, 46, 47, 50, 51 | Thả chuột | Vùng chọn (1200,700)-(1500,900) | Bảng công cụ x∈[1506,1574), y∈[492,900), 6 ô; Thanh hành động x∈[1228,1500), y∈[906,974), 4 ô; bút đang chọn | — |
| REQ-43, 45 | Sát mép | Mép phải Vùng chọn > màn hình − 74 | Bảng công cụ ở bên trái; Thanh hành động ở dưới, giữ trong màn hình | — |
| REQ-49 | Rê chuột 0,7 s | Trên một ô | Tooltip trắng, chữ tối, (x+12, y+20) | — |
| REQ-53, 54, 41 | Vẽ hình | Bấm ô hoặc Alt+A/C/R | Bảng phụ 272x68 cách 6 px; icon ô đổi theo hình | — |
| REQ-55..57 | Màu và nét | Bấm ô màu | Bảng phụ 272x136, 4 màu, thanh trượt 2..12 px, mặc định #FF0000 và 4 px | — |
| REQ-58..61 | Vẽ | Kéo trong Vùng chọn | Bút, chữ nhật bo góc, mũi tên đầu đặc, elip, đường thẳng; cắt trong Vùng chọn | Bút ra ngoài: bỏ các điểm ở ngoài |
| REQ-62..64, 74 | Chữ | Bấm trong Vùng chọn với Chú thích | Khung #ECECEC; gõ được; Enter xuống dòng; Backspace xoá; chốt khi đổi công cụ, bấm chỗ khác, Copy hoặc Lưu; nền #F2F2C2 độ mờ 67% | Chữ rỗng thì không tạo Dấu vẽ |
| REQ-65 | Làm mờ | Kéo | Ô 8x8 khớp lưới, màu trung bình của ô, vẽ dưới mọi Dấu vẽ khác | — |
| REQ-66 | Undo | Ctrl+Z hoặc nút | Bỏ Dấu vẽ cuối | Không có Dấu vẽ: không làm gì |
| REQ-68, 72, 73, 48 | Copy | Ctrl+C, nút Copy, nút ✓, Enter | Ảnh có Dấu vẽ vào clipboard, Lớp phủ đóng | Clipboard khoá: thông báo, Lớp phủ còn mở |
| REQ-75..77, 79 | Lưu | Ctrl+S hoặc nút Lưu, Save | Hộp thoại ở Documents, `screenshot_<giây Unix>`, PNG 24 bit, dpi = DPI màn hình; Lớp phủ đóng | — |
| REQ-78 | Cancel | Trong hộp thoại | Về Lớp phủ, mọi thứ còn nguyên; hộp thoại không làm Lớp phủ đóng vì mất focus | — |
| REQ-84 | Lỗi ghi | Thư mục không ghi được | Thông báo "Không lưu được tệp: <lý do>.", Lớp phủ còn mở | — |
| REQ-39 | Đổi cỡ | Có Dấu vẽ | Dấu vẽ giữ chỗ; hai thanh đi theo | — |

</frozen-after-approval>

## Code Map

Baseline `9204748`. Crate `snapvn/` của story 1:
- `src/overlay.rs` -- Lớp phủ; thêm trạng thái công cụ, chuyển chuột theo vùng (thanh, bảng phụ, Tay nắm, bên trong), vẽ Dấu vẽ và thanh. Giữ nguyên phần vẽ hộp gợi ý, Kính lúp, viền và các số đã khớp.
- `src/main.rs` -- `overlay_proc` xử lý thêm `Action::Save`; khởi tạo COM; xử lý WM_SYSKEYDOWN, WM_CHAR.
- `src/output.rs` -- giữ `to_clipboard`; ghép ảnh chuyển sang `save::render`.
- `src/theme.rs` -- thêm số đo của thanh, bảng phụ, nét, chữ, tooltip, chuỗi.
- Mới: `src/annot.rs` (Mark, Tool, vẽ bằng D2D, khảm), `src/toolbar.rs` (bố cục, hit-test, icon), `src/save.rs` (hộp thoại, WIC render, PNG).
- `Cargo.toml` -- thêm feature `Win32_Graphics_Imaging`, `Win32_System_Com`, `Win32_UI_Shell_Common`, `Win32_System_Variant`.

## Tasks & Acceptance

**Execution:**
- [x] `src/toolbar.rs`, `src/theme.rs` -- bố cục 6 ô và 4 ô, lật, bảng phụ, hit-test, icon vector -- REQ-42..50, 53..55.
- [x] `src/annot.rs` -- Mark và vẽ các loại; khảm; chữ; Undo -- REQ-56..66.
- [x] `src/overlay.rs` -- trạng thái công cụ, chuột và phím, tooltip, sửa chữ -- REQ-41, 51, 52, 74, 39.
- [x] `src/save.rs`, `src/output.rs`, `src/main.rs` -- ghép ảnh WIC, Copy, Lưu, Cancel, lỗi ghi -- REQ-68, 72..79, 84.
- [x] Unit test: bố cục và lật, hit-test, lưới khảm, chuỗi tên tệp, xoá ký tự khi sửa chữ.

**Acceptance Criteria:**
- REQ-89 (OKR-3, giữ từ S1): WHEN chạy 20 lần Ctrl+Alt+Z, the system shall vẫn mở Lớp phủ ≤ 300 ms.
- REQ-88 (OKR-2, giữ từ S1): WHILE chờ sau khi đã chụp và chú thích, the system shall dùng ≤ 100 MB bộ nhớ làm việc.

## Implementation Notes

- Làm trực tiếp. Thêm `annot.rs`, `toolbar.rs`, `icons.rs`, `save.rs`; sửa `overlay.rs`, `main.rs`, `theme.rs`, `Cargo.toml` (feature Imaging, Com, Com_StructuredStorage, Variant, Shell_Common, Shell_PropertiesSystem). Không thêm crate mới.
- Đo so với Zalo (`snapvn-s2/`): Bảng công cụ x 1506–1573, y 492–899, ô bút đang chọn #000000 ở 560–627; Thanh hành động 1228–1499; bảng phụ hình và màu đặt đúng chỗ. Icon phóng ×1,45 cho bằng cỡ Zalo (khoảng 31 px).
- Kiểm thật: vẽ bút, chữ nhật, elip, đường thẳng, mũi tên, màu xanh lá; Undo; khảm nằm dưới mũi tên; chữ có khung, Enter xuống dòng, chốt khi đổi công cụ; Ctrl+C 301x201 có Dấu vẽ; Ctrl+S mở "Save As" ở góc trên trái, tên `screenshot_<giây Unix>`, PNG; Cancel giữ nguyên; lưu xong PNG 451x301, 24 bit, 144 dpi, có Dấu vẽ, Lớp phủ đóng; tệp bị khoá thì Lớp phủ còn mở (REQ-84); sát mép phải thì Bảng công cụ lật trái, Thanh hành động đè lên taskbar; đổi cỡ giữ Dấu vẽ và hai thanh đi theo.
- Độ trễ 60–66 ms (20 lần); bộ nhớ làm việc khi chờ 1,5 MB.
- Phát hiện trên máy này: Alt+D không tới được SnapVN. SnapVN chỉ nhận phím Alt, còn Alt+B và Alt+T tới bình thường. Alt+D không bị đăng ký hotkey toàn cục, nên nhiều khả năng một hook bàn phím của chương trình khác nuốt phím này. Bấm ô Vẽ vẫn chạy.
- Hộp thoại Windows tự chặn ghi vào thư mục hệ thống và tệp chỉ đọc trước khi SnapVN ghi, nên nhánh REQ-84 chỉ gặp khi tệp bị khoá hoặc đĩa lỗi.

## Plan Change Log

## Review Triage Log

Pass 1 (quick): 11 phát hiện. low 4 (đã vá), false 1, bác 6.

| # | Phát hiện | Verdict | Route | Bằng chứng / xử lý |
|---|---|---|---|---|
| 1 | Thiếu test xoá ký tự khi sửa chữ | low | patch | Tách `edit_char` thuần và thêm test |
| 2 | Bán kính khảm 2 thay vì 3 như plan | low | patch | `MOSAIC_RADIUS_BLOCKS = 3` |
| 3 | Hai thanh ẩn khi đang đổi cỡ (REQ-39) | low | patch | Vẽ thanh cả khi Resize; Kính lúp vẫn hiện |
| 4 | Khoảng cách 5 px hay 6 px | false | reject | Zalo: viền ở 1500, thanh ở 1506, tức trống 1501–1505 = 5 px; code `r.r + 6` cho đúng 1506 |
| 5 | Ô Vẽ hình không đóng bảng phụ khi bấm lại | low | patch | Bấm lại thì đóng, như ô màu |
| 6 | Undo không làm gì khi đang gõ chữ | low | reject | Hành vi của Zalo chưa quan sát; không gây mất dữ liệu |
| 7 | Lỗi ghép ảnh hoặc tạo hộp thoại không báo | maybe-false | reject | Chưa thấy đường lỗi nào gặp được khi dùng thật; sẽ là low |
| 8 | Ký tự ngoài BMP (emoji) bị bỏ | low | reject | Hiếm; sửa cần thêm trạng thái surrogate |
| 9 | Một số số đo viết thẳng trong overlay.rs | low | reject | Chỉ lệch khi DPI khác 150%; đợt này chỉ hỗ trợ một màn hình 150% |
| 10 | press_hit không chốt chữ ở Undo, màu | low | reject | Đổi màu áp vào chữ đang gõ là có chủ ý |
| 11 | Tooltip có thể ra ngoài mép trái hoặc trên | low | reject | Chỉ xảy ra khi màn hình hẹp hơn tooltip |

Sau bản vá: clippy sạch, 19 test pass, release build; chạy lại: đổi cỡ thì Kính lúp và thanh đều hiện, Copy ra 401x301.

## Design Notes

- Bố cục (r: Vùng chọn tính cả hai mép, khớp `obs-r2/12`): Bảng công cụ `x = r.r + 6`, `y = r.b − 6·68` đến `r.b`; Thanh hành động `x = r.r − 4·68` đến `r.r`, `y = r.b + 6` đến `r.b + 74`. Bảng phụ `x = mép phải Bảng công cụ + 6`, `y = đỉnh ô`.
- Ghép ảnh: WIC bitmap 32bppPBGRA → `CreateWicBitmapRenderTarget` → vẽ ảnh cắt cùng các Dấu vẽ (dịch −r.l, −r.t) → khoá bitmap để lấy BGRA cho clipboard; PNG dùng `IWICFormatConverter` sang 24bppBGR.
- Hộp thoại Lưu: `handle` trả `Action::Save`; `main` đặt `modal = true` (WA_INACTIVE bị bỏ qua), gọi `IFileSaveDialog::Show` khi không giữ borrow, rồi xử lý kết quả.
- Khảm: mỗi Dấu vẽ khảm lưu danh sách ô `(gx, gy, màu trung bình)`, cọ bán kính 3 ô; vẽ tất cả Dấu vẽ khảm trước, sau đó các Dấu vẽ khác theo thứ tự.

## Verification

**Commands:**
- `cargo clippy --manifest-path snapvn/Cargo.toml -- -D warnings` -- expected: sạch.
- `cargo test --manifest-path snapvn/Cargo.toml` -- expected: mọi test pass.
- `cargo build --release --manifest-path snapvn/Cargo.toml` -- expected: build sạch.

**Manual checks (if no CLI):**
- `ui.ps1` + `an4.py` so với `obs-r2/12`, `16`, `20`, `22`, `24`, `44`; UJ-2 năm bước; Ctrl+S Cancel; lưu vào thư mục chỉ đọc; `timing.log` 20 lần; `tasklist`.
