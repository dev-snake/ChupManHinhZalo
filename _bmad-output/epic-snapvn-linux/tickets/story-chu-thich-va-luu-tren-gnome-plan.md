---
title: 'S2 — Chú thích và Lưu trên GNOME (SnapVN Linux)'
type: feature
ticket: '2'
created: '2026-12-22'
status: built
baseline_revision: '8daaeba06d60d8c7b37755f8ed827c88a72359fd'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/epic-snapvn-linux/tickets/story-chu-thich-va-luu-tren-gnome.md
  - _bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md
  - _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
  - _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-41, REQ-42, REQ-43, REQ-44, REQ-46, REQ-47, REQ-48, REQ-49, REQ-50, REQ-51, REQ-52, REQ-53, REQ-54, REQ-55, REQ-56, REQ-57, REQ-58, REQ-59, REQ-60, REQ-61, REQ-62, REQ-64, REQ-65, REQ-66, REQ-68, REQ-72, REQ-73, REQ-74, REQ-76, REQ-77, REQ-78, REQ-79, REQ-84, REQ-119, REQ-120, REQ-121; INV-2, INV-5, INV-6

**Problem:** Bản Linux mới chọn vùng rồi Copy được. Chưa có Bảng công cụ, Thanh hành động, Dấu vẽ và Lưu.

**Approach:** Chuyển phần thuần của Dấu vẽ và biểu tượng từ `snapvn` sang `snapvn-core` (AD-11), kiểm lại bản Windows. Sau đó vẽ hai thanh, bảng phụ, tooltip và Dấu vẽ bằng Cairo trong `snapvn-linux`, nhập chữ bằng widget chữ của GTK, lưu bằng `gtk::FileDialog` (AD-19). Hành vi theo bản Windows đã nghiệm thu.

## Boundaries & Constraints

**Always:** INV-2, INV-5, INV-6. Commit đầu chỉ chuyển phần dùng chung và kiểm bản Windows. Mỗi phần xong thì commit. Không thêm crate. Chỉ ảnh `Clean` vào clipboard hoặc tệp. Lớp phủ và ảnh kết quả dùng chung hàm vẽ Dấu vẽ.

**Never:** Đổi hành vi hay số đo bản Windows. `Cài đặt`, đổi phím, tự khởi động (S3). Gói `.deb`, đối chiếu OKR-1 cạnh bản Windows (S4).

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-42, 44, 46, 47, 50, 51 | Thả chuột | Vùng chọn (900,500)-(1200,1000) | Bảng công cụ 6 ô tại x=1206, đáy 1000; Thanh hành động 4 ô tại y=1006, mép phải 1200; bút đang chọn | — |
| REQ-43, 120 | Sát mép | Không đủ chỗ bên phải, bên dưới | Bảng công cụ sang trái; Thanh hành động giữ trong màn hình, đè dock | — |
| REQ-49 | Rê chuột | Trên một ô | Tooltip trắng | — |
| REQ-41, 52, 53, 54 | Chọn công cụ | Bấm ô hoặc Alt+A/C/R/T/D/B | Đổi công cụ; dải hình 272x68; biểu tượng theo hình | — |
| REQ-55, 56, 57 | Màu và nét | Bấm ô màu | Dải 272x136, 2 đến 12 px; mặc định #FF0000, 4 px | — |
| REQ-58, 59, 60, 61 | Vẽ | Kéo trong Vùng chọn | Bút, chữ nhật, mũi tên, elip, đường thẳng, cắt trong Vùng chọn | Bút ra ngoài: bỏ điểm ở ngoài |
| REQ-62, 64, 74, 119 | Chữ | Bấm với `Chú thích` | Khung #ECECEC; gõ tiếng Việt được; Enter xuống dòng; chốt khi đổi công cụ, bấm chỗ khác, Copy, Lưu; nền vàng | Chữ rỗng: không tạo Dấu vẽ. Chữ đang ghép trong bộ gõ: giữ đủ khi chốt |
| REQ-65 | Làm mờ | Kéo | Ô 8x8 khớp lưới, dưới mọi Dấu vẽ khác | Ảnh sạch đến sau: tính lại màu |
| REQ-66 | Undo | Ctrl+Z hoặc ô `Undo` | Bỏ Dấu vẽ cuối | Hết Dấu vẽ hoặc đang gõ: không làm gì |
| REQ-48, 68, 72, 73 | Copy, Thoát | Phím hoặc ô | Clipboard có Dấu vẽ, đúng cỡ; đóng. `Thoát` chỉ đóng | Lỗi clipboard: báo, còn mở |
| REQ-76, 77, 79, 121 | Lưu | Ctrl+S hoặc ô `Lưu` | Documents, `screenshot_<giây Unix>.png`, PNG 24 bit có dpi; đóng | Thiếu `.png`: tự thêm; tệp thêm đuôi đã có: báo lỗi, không ghi đè |
| REQ-78 | Cancel | Trong hộp thoại | Lớp phủ và Dấu vẽ còn nguyên, không đóng vì mất focus | — |
| REQ-84 | Lỗi ghi | Không có quyền ghi | `Không lưu được tệp: <lý do>.`, còn mở | — |

</frozen-after-approval>

## Code Map

- `snapvn/src/annot.rs`, `snapvn/src/icons.rs` -- `Shape`, `SHAPES`, `Mark`, `block_color`, `add_mosaic`, `arrow_head` và toạ độ biểu tượng là phần thuần, chuyển sang `snapvn-core`. Lệnh Direct2D ở lại.
- `snapvn/src/overlay.rs` -- mẫu hành vi: `press_hit`, `mouse_down`, `mouse_move`, `mouse_up`, `key`, `alt_key`, `paint_bars`, `paint_popup`, `paint_tooltip`. Không sửa ngoài đường dẫn `use`.
- `snapvn-core/src/{toolbar,theme}.rs` -- bố cục, `hit`, số đo, chuỗi; dùng lại nguyên.
- `snapvn-linux/src/overlay.rs` -- `Select`, `View`, `Canvas`, `Inner::{key, export}`; thêm công cụ, chuyển chuột cho thanh và bảng phụ.
- `snapvn-linux/src/paint.rs` -- `node`, `text`, `fill`, `source`; thêm thanh, bảng phụ, tooltip.
- `snapvn-linux/src/output.rs` -- `crop`, `png`, `to_clipboard` dùng lại; thêm ghi tệp.
- `snapvn-linux/src/app.rs` -- `outcome`: thêm `Saved`, thông báo lỗi lưu.

## Tasks & Acceptance

**Execution:**
- [x] `snapvn-core/src/{annot,icons}.rs`, `snapvn/src/{annot,icons,overlay,save}.rs` -- chuyển phần thuần, kiểm bản Windows, commit riêng -- AD-11
- [x] `snapvn-linux/src/{annot,paint}.rs` -- vẽ Dấu vẽ, biểu tượng, hai thanh, bảng phụ, tooltip -- REQ-42 đến 65, 119
- [x] `snapvn-linux/src/{overlay,edit}.rs` -- công cụ, chuột, phím, ô nhập chữ có bộ gõ, Undo -- REQ-39, 41, 48 đến 66, 74, 107
- [x] `snapvn-linux/src/{output,overlay,app}.rs` -- ảnh kết quả có Dấu vẽ, Copy, hộp thoại Lưu, ghi PNG, lỗi -- REQ-68, 72 đến 79, 84, 108, 121
- [x] Kiểm thử đơn vị cho công cụ, tính lại màu ô mờ, tên tệp, ghép ảnh; chạy các ca VM; ghi `s2-results.md`

**Acceptance Criteria:**
- Mọi ca trong bảng Verification của story đạt và có bằng chứng.
- WHEN chạy lại các ca hồi quy story 1, kết quả shall như `s1-results.md`.

## Implementation Notes

- Viết trực tiếp trong phiên này, không qua subagent, vì chủ dự án không yêu cầu dùng subagent.
- Tên tệp khác kế hoạch: trạng thái và điều khiển (công cụ, chuột, Undo) nằm ở `board.rs`, không dính GTK; ô nhập chữ ở `entry.rs`. `overlay.rs` chỉ nối GTK, vẽ và xuất ảnh.
- Phép thử bộ nhớ lộ ra lỗi: sau 10 lần chụp còn 131 MB. Heap đang dùng chỉ 5 MB; glibc nâng ngưỡng mmap nên ảnh nằm trong heap của luồng phụ và `malloc_trim` không trả. `mem.rs` cố định ngưỡng ở 1 MB; còn 18 MB.
- `gtk4-rs` không có pangocairo, nên chữ được vẽ qua nút chữ của GSK (`paint::put_layout`), dùng chung cho Lớp phủ và ảnh kết quả.
- Ghi PNG qua tệp tạm cùng thư mục rồi đổi tên, để lỗi giữa chừng không làm hỏng tệp cũ.

## Plan Change Log

## Review Triage Log

Quick, một reviewer không có ngữ cảnh, diff từ `8daaeba`.

| # | Phát hiện | Kết luận | Bằng chứng và cách xử lý |
| --- | --- | --- | --- |
| 1 | Chưa có `s2-results.md` và bằng chứng | low, patch | Đúng lúc review; các ca khi đó đang chạy. Đã ghi `s2-results.md` và `s2-evidence/` |
| 2 | Ctrl+X, Ctrl+Insert, Shift+Delete trong ô chữ đổi clipboard (INV-6) | medium, patch | `Inner::key` cho các phím này đi vào `TextView`. Đã chặn (`entry::blocked` và nhánh Ctrl); thử lại: clipboard giữ nguyên |
| 3 | Ctrl+S khi bộ gõ đang ghép có thể lặp từ cuối | false | Thử với Unikey: `việt` còn gạch chân, Ctrl+S, Cancel, gõ tiếp, Save; tệp có đúng `việt nam đất` |
| 4 | Lưu đã xác nhận bị mất khi mất focus hoặc ESC lúc đợi ảnh sạch | medium, patch | Đúng với mất focus: `modal` tắt quá sớm. Nay giữ tới khi có kết quả; thử với ảnh sạch trễ 6 giây: Alt+Tab, tệp vẫn được lưu. ESC giữ nguyên nghĩa huỷ, vì là lệnh của người dùng |
| 5 | Ghi đè qua `rename` làm mất quyền và liên kết của tệp cũ | low, patch | Dùng `replace_contents` của GLib; có kiểm thử đơn vị cho liên kết |
| 6 | Tab chèn ký tự tab, khác bản Windows | low, patch | Chặn cùng chỗ với #2 |
| 7 | Callback `preedit-changed` không nằm trong `guard` (AD-16) | low, patch | Đã bọc |
| 8 | `Outcome` lệch hợp đồng trong kiến trúc | low, patch | Trả lại `Copied`, `Saved`, `Failed(String)`. `Saved` không kèm đường dẫn vì `app` không dùng tới |
| 9 | Ba task nằm chung commit `3e325a4` | low, reject | Đúng, nhưng tách ra phải viết lại lịch sử; ba phần dùng chung `overlay.rs` và chỉ chạy được khi đi cùng nhau |

Tự phát hiện khi kiểm: chữ dài quá Vùng chọn bị ô nhập cuộn lệch 5 px so với sau khi chốt; đã sửa, đo lại trùng nhau.

## Design Notes

- Chỉ chuyển hàm thuần và kiểu dữ liệu sang `snapvn-core`. Phần điều khiển chuột và phím của Windows nằm lẫn với Win32; tách nó ra sẽ phải sửa nhiều mã đã nghiệm thu, nên bản Linux có phần điều khiển riêng, kiểm bằng cùng danh sách ca.
- Ô nhập chữ là `gtk::TextView` con của Lớp phủ, đặt theo px vật lý bằng phép biến đổi. Khi chốt, chữ đang ghép của bộ gõ được cộng vào.
- Nhận ESC, Ctrl và Alt ở pha capture, trước ô nhập chữ. Phím còn lại đi vào ô khi đang gõ.
- Danh sách Dấu vẽ đã xong là một nút vẽ dựng lại khi có thay đổi. Khi kéo chỉ vẽ lại Dấu vẽ đang làm.
- Lưu trước khi có ảnh sạch: hộp thoại mở ngay, việc ghi đợi ảnh sạch như Copy.

## Verification

**Commands:**
- Lệnh kiểm tra của `snapvn`, `snapvn-core`, `snapvn-linux` trong `AGENTS.md` -- expected: sạch
- `uv run _bmad/method/scripts/tickets.py --project-root . trace epic-snapvn-linux` -- expected: sạch

**Manual checks (if no CLI):**
- Mọi dòng trong bảng Verification của story, kết quả ghi vào `s2-results.md`
