---
title: 'S3 — Sống cùng Ubuntu (SnapVN Linux)'
type: feature
ticket: '3'
created: '2026-12-22'
status: in-progress
baseline_revision: 'e60ecbaaf515195374ea1ea4575e389339ea4ffa'
route: full
route_source: auto
risk: medium
review: ''
review_source: ''
lenses_ran: []
review_loop_iteration: 0
context:
  - _bmad-output/epic-snapvn-linux/tickets/story-song-cung-ubuntu.md
  - _bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md
  - _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
  - _bmad-output/research-snapvn-linux/research-snapvn-linux.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-03, REQ-06, REQ-10, REQ-112, REQ-113, REQ-114, REQ-115, REQ-116, REQ-117, REQ-118; INV-4

**Problem:** Bản Linux chưa có Cửa sổ Cài đặt, không đổi được phím, không tự khởi động và không báo phím khi mở bằng tay.

**Approach:** Thêm Cửa sổ Cài đặt và tệp tự khởi động XDG. Việc đổi phím giao cho Cài đặt của GNOME vì portal bản 1 không có hộp đổi phím.

## Boundaries & Constraints

**Always:** INV-4. Tự khởi động chỉ ghi tệp của người dùng. Không ghi vào cài đặt phím của GNOME. Không gọi portal khi chưa thiết lập xong. Chỉ phụ thuộc `gtk4` =0.11.5, `pipewire` =0.10.1, `snapvn-core`. Mỗi phần xong thì commit, không push. Không đổi hành vi bản Windows.

**Never:** Ô tự bắt phím trong SnapVN; gói `.deb` (story 4); đăng ký tự khởi động cần quyền quản trị.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-03 | Mở bằng tay | Đã thiết lập, có phím | Thông báo nêu phím | Chưa có phím thì dùng câu nhắc Khay |
| REQ-118 | Chạy lúc đăng nhập | Cờ `--autostart` hoặc đơn vị autostart của systemd | Chỉ có Khay | Gắn phím thất bại thì vẫn báo (REQ-105) |
| REQ-113 | Hiện phím | GNOME trả `Press <Control><Alt>z` | `Ctrl+Alt+Z` | Không có phím: ghi `Chưa có` |
| REQ-115 | Đọc công tắc | Không có tệp; tệp có `Hidden=true` hoặc `X-GNOME-Autostart-enabled=false` | Tắt | No error expected |
| REQ-116 | Bật công tắc | Thư mục chưa có | Tạo thư mục, ghi tệp | Lỗi ghi: công tắc trở lại tắt, hiện lý do trong cửa sổ |

</frozen-after-approval>

## Code Map

- `snapvn-linux/src/app.rs` -- `Cmd`, `run()`, `connect_activate`, `restore_shortcut`, `quit` (đóng cửa sổ Cài đặt). `gtk.run()` đọc tham số dòng lệnh và sẽ từ chối `--autostart`: phải gọi `run_with_args` rỗng hoặc khai báo tuỳ chọn.
- `snapvn-linux/src/settings.rs` (mới) -- cửa sổ: hàng `Phím chụp` với phím đang gán và nút đổi, dòng chỉ cách đi tiếp, công tắc, `Đóng`. Theo khuôn `setup.rs` (một cửa sổ, `present` với mã kích hoạt).
- `snapvn-linux/src/autostart.rs` (mới) -- đường dẫn `XDG_CONFIG_HOME` hoặc `~/.config`, đọc, ghi (`Exec=<current_exe> --autostart`, `TryExec`), xoá; nhận ra lần chạy lúc đăng nhập qua cờ hoặc `/proc/self/cgroup` có `@autostart.service`.
- `snapvn-linux/src/shortcut.rs` -- giữ `trigger_description` từ `bind`, nghe `ShortcutsChanged`, thêm `list`. Đổi phím: GNOME còn mục của SnapVN (`known()`) thì chạy `gnome-control-center applications <APP_ID>`, không thì `bind(None)`.
- `snapvn-linux/src/tray.rs` -- thêm mục `Cài đặt…`; `Chụp ngay` kèm thuộc tính `shortcut`; phát `LayoutUpdated` khi phím đổi; sửa kiểm thử số mục.
- `snapvn-linux/src/text.rs` -- chuỗi mới. Dùng lại `theme::{SETTINGS_TITLE, LBL_HOTKEY, BTN_CLOSE, MENU_SETTINGS, running}`; `theme::LBL_BOOT` là chữ của Windows, không dùng.

## Tasks & Acceptance

**Execution:**
- [ ] `snapvn-linux/src/{autostart,app}.rs` -- tệp tự khởi động, chạy im lặng, báo phím khi mở bằng tay -- REQ-03, 114, 116 đến 118
- [ ] `snapvn-linux/src/{settings,shortcut,text,app}.rs` -- Cửa sổ Cài đặt, hiện và đổi phím, công tắc -- REQ-10, 112, 113, 115
- [ ] `snapvn-linux/src/tray.rs` -- mục `Cài đặt…`, phím trên `Chụp ngay` -- REQ-06
- [ ] Kiểm thử đơn vị cho đọc và ghi tệp autostart, đổi chuỗi phím, menu; chạy các ca máy ảo; ghi `s3-results.md`

**Acceptance Criteria:**
- Mọi ca máy ảo trong bảng Verification của story đạt và có bằng chứng; ca "Thật" có hướng dẫn cho chủ dự án.
- WHEN chạy lại các ca chụp của story 1 và 2, kết quả shall như đã ghi.

## Implementation Notes

## Plan Change Log

## Review Triage Log

## Design Notes

- Chuỗi phím lấy từ phần `<…>` trong `trigger_description` rồi đổi bằng `gtk::accelerator_parse` và `accelerator_get_label`, để không phụ thuộc chữ `Press` theo ngôn ngữ.
- Công tắc đọc lại tệp mỗi khi cửa sổ được chọn, vì GNOME cũng bật tắt được tệp đó.
- Đăng xuất trong máy ảo live có thể không tự đăng nhập lại. Nếu vậy, đăng nhập bằng bàn phím qua QMP rồi chạy lại `agent.sh`.

## Verification

**Commands:**
- Lệnh kiểm tra của `snapvn-linux` trong `AGENTS.md` -- expected: sạch
- `uv run _bmad/method/scripts/tickets.py --project-root . trace epic-snapvn-linux` -- expected: sạch

**Manual checks (if no CLI):**
- Mọi dòng trong bảng Verification của story, kết quả ghi vào `s3-results.md`
