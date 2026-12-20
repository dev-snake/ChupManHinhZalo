---
title: 'S3 — Sống cùng Windows (SnapVN)'
type: feature
ticket: '3'
created: '2026-12-21'
status: built
baseline_revision: '5b6fe671a52f0013f8fedb7da09f04936d23133c'
route: full
route_source: auto
risk: low
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/epic-chup-man-hinh/tickets/story-song-cung-windows.md
  - _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
  - _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-03, REQ-04, REQ-06, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-18, REQ-21, REQ-22, REQ-23; INV-4

**Problem:** Phím chụp đang cố định ở Ctrl+Alt+Z, chưa có Cài đặt, chưa tự chạy khi đăng nhập, và khi mở bằng tay không báo phím.

**Approach:** Thêm `settings.rs` (cửa sổ Win32 với các control chuẩn) và `autostart.rs` (HKCU Run); `main.rs` đổi phím lúc chạy, phân biệt `--autostart`, bật mục `Cài đặt…` trong menu Khay.

## Boundaries & Constraints

**Always:** INV-4. Không cần quyền quản trị. Giữ hành vi và mốc của story 1 và 2. Chuỗi theo EXPERIENCE.md.

**Never:** Đổi bố cục Lớp phủ. Thêm crate mới. Ghi registry ngoài HKCU.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-03 | Mở bằng tay | Không có `--autostart` | Thông báo "SnapVN đang chạy. Nhấn <phím> để chụp." | — |
| REQ-04 | Tự chạy | `--autostart` | Không có thông báo | Phím bị chiếm vẫn báo (REQ-19) |
| REQ-06, REQ-10 | Menu | Bấm phải Khay | `Chụp ngay`, `Cài đặt…`, `Thoát SnapVN`; Cài đặt mở một cửa sổ duy nhất | — |
| REQ-11, REQ-21 | Mở Cài đặt | Config hiện tại | Ô tick và ô phím theo phím hiện tại; công tắc theo HKCU Run | — |
| REQ-12, REQ-18 | Lưu phím hợp lệ | Ctrl+Alt+X | Phím mới dùng ngay, phím cũ thôi; ghi config; menu và tooltip Khay cập nhật | — |
| REQ-13, REQ-15, REQ-16 | Thiếu Ctrl và Alt | Shift+X hoặc chỉ X | Dòng đỏ "Phím chụp phải có Ctrl hoặc Alt. Phím cũ vẫn dùng." | Phím cũ vẫn đăng ký |
| REQ-14, REQ-15, REQ-16 | Phím bị chiếm | RegisterHotKey thất bại | Dòng đỏ "<tổ hợp> đang được ứng dụng khác dùng. Phím cũ vẫn dùng." | Đăng ký lại phím cũ |
| REQ-16 | Ô phím trống | — | Dòng đỏ "Chọn một phím." | — |
| REQ-22 | Bật công tắc | Lưu | HKCU Run `SnapVN` = `"<exe>" --autostart` | Lỗi ghi: dòng đỏ, cửa sổ còn mở |
| REQ-23 | Tắt công tắc | Lưu | Xoá giá trị `SnapVN` | — |

</frozen-after-approval>

## Code Map

Baseline: HEAD trước khi sửa. Crate `snapvn/`:
- `src/main.rs` -- `register_hotkey`, `App.hotkey`, `msg_proc` (WM_COMMAND ID_SETTINGS, WM_COPYDATA), `main` (đọc `--autostart`, thông báo lúc mở bằng tay).
- `src/tray.rs` -- bỏ MF_GRAYED ở `Cài đặt…`; thêm `set_tip`.
- `src/config.rs` -- đã có `Hotkey`, `parse`, `render`, `load`; thêm `save`.
- `src/theme.rs` -- thêm chuỗi Cài đặt và lỗi.
- Mới: `src/settings.rs` (cửa sổ, đọc và kiểm ô nhập, gọi callback áp dụng), `src/autostart.rs` (đọc, bật, tắt HKCU Run).
- `Cargo.toml` -- thêm `Win32_System_Registry`.

## Tasks & Acceptance

**Execution:**
- [x] `src/autostart.rs`, `src/config.rs` -- HKCU Run và lưu config -- REQ-18, 22, 23.
- [x] `src/settings.rs`, `src/theme.rs` -- cửa sổ Cài đặt, kiểm tổ hợp, dòng đỏ -- REQ-11, 13, 16, 21.
- [x] `src/main.rs`, `src/tray.rs` -- đổi phím lúc chạy (giữ phím cũ khi lỗi), menu, `--autostart`, thông báo -- REQ-03, 04, 06, 10, 12, 14, 15.
- [x] Unit test: kiểm tổ hợp (thiếu Ctrl/Alt, ô trống, phím hợp lệ), chuỗi lệnh Run.

**Acceptance Criteria:**
- REQ-22: WHEN Người chụp bật công tắc rồi đăng xuất và đăng nhập lại, the system shall tự chạy SnapVN mà không có thông báo.

## Implementation Notes

- Làm trực tiếp. Mới: `settings.rs`, `autostart.rs`. Sửa `main.rs` (`apply_settings`, `--autostart`, `IsDialogMessageW`, WM_COPYDATA báo phím hiện tại), `tray.rs` (bật `Cài đặt…`, `set_tip`, `app_icon`), `config.rs` (`save`), `theme.rs`, `Cargo.toml` (Registry, Controls).
- Kiểm thật (`snapvn-s3/`): cửa sổ "Cài đặt SnapVN" có ô tick Ctrl, Alt, Shift cùng ô phím Z và công tắc; bỏ Ctrl và Alt thì dòng đỏ báo đúng; đổi sang Ctrl+Alt+X thì phím mới chạy ngay, Ctrl+Alt+Z thôi, config ghi lại; một tiến trình khác giữ Ctrl+Alt+Q thì dòng đỏ "Ctrl+Alt+Q đang được ứng dụng khác dùng. Phím cũ vẫn dùng."; bật công tắc thì HKCU Run có `"…\snapvn.exe" --autostart`; tắt thì giá trị bị xoá; chạy lại với `--autostart` thì Ctrl+Alt+Z vẫn chụp (đã nhớ).
- Khi một tiến trình khác gửi WM_COMMAND, Windows không cho cửa sổ Cài đặt lên trước (khoá foreground). Mở từ menu Khay thì SnapVN có quyền foreground nên không gặp. Lúc test mình bấm nút của cửa sổ trên taskbar.
- Chưa kiểm được: thông báo hiện hay không (Focus Assist); đăng xuất rồi đăng nhập lại để thấy tự chạy (cần chủ dự án).

## Plan Change Log

## Review Triage Log

Pass 1 (quick): 9 phát hiện. medium 1, low 3 đã vá, bác 5.

| # | Phát hiện | Verdict | Route | Bằng chứng / xử lý |
|---|---|---|---|---|
| 1, 2 | Lưu lỗi ở registry hoặc config thì phím mới đã đăng ký, công tắc đã đổi (áp dụng nửa chừng) | medium | patch | Đúng. Khi lỗi thì trả lại phím cũ và công tắc cũ |
| 3 | `Err(String::new())` khi không có APP | low | reject | Không gặp được: APP luôn có trước khi vòng lặp chạy |
| 4 | Enter và Esc không chạy trong Cài đặt (IsDialogMessage gửi IDOK/IDCANCEL) | low | patch | Xử lý id 1 (Lưu) và 2 (Đóng); đã thử Esc đóng cửa sổ |
| 5 | Giá trị Run không phải REG_SZ thì không xoá được | low | reject | SnapVN chỉ ghi REG_SZ |
| 6 | Tạo HICON mới mỗi lần mở Cài đặt | low | patch | Tạo một lần rồi giữ lại |
| 7 | Mở lại Cài đặt không làm mới nội dung | low | reject | Cửa sổ chỉ đổi khi người dùng tự sửa |
| 8 | Bản thứ hai chạy với `--autostart` vẫn làm hiện thông báo | low | reject | Chỉ xảy ra khi người dùng mở tay trùng lúc đăng nhập |
| 9 | Cài đặt dùng DPI/96 khác AD-2 | false | reject | EXPERIENCE ghi "380 px logic", tức theo 96 DPI; AD-2 chỉ áp cho số đo của Lớp phủ đo ở 150% |

Sau bản vá: clippy sạch, 21 test pass; Esc đóng Cài đặt; Ctrl+Alt+Z vẫn chụp.

## Verification

**Commands:**
- `cargo clippy --manifest-path snapvn/Cargo.toml -- -D warnings` -- expected: sạch.
- `cargo test --manifest-path snapvn/Cargo.toml` -- expected: pass.
- `cargo build --release --manifest-path snapvn/Cargo.toml` -- expected: build sạch.

**Manual checks (if no CLI):**
- Đổi phím sang Ctrl+Alt+X qua `ui.ps1`; giữ Ctrl+Alt+Q bằng `holdkey.ps1`; `reg query HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v SnapVN`; chủ dự án đăng xuất rồi đăng nhập lại.
