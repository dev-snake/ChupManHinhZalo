---
title: 'S3 — Sống cùng Ubuntu (SnapVN Linux)'
type: feature
ticket: '3'
created: '2026-12-22'
status: built
review: quick
review_source: pinned
lenses_ran: [quick]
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
- [x] `snapvn-linux/src/{autostart,app}.rs` -- tệp tự khởi động, chạy im lặng, báo phím khi mở bằng tay -- REQ-03, 114, 116 đến 118
- [x] `snapvn-linux/src/{settings,shortcut,text,app}.rs` -- Cửa sổ Cài đặt, hiện và đổi phím, công tắc -- REQ-10, 112, 113, 115
- [x] `snapvn-linux/src/tray.rs` -- mục `Cài đặt…`, phím trên `Chụp ngay` -- REQ-06
- [x] Kiểm thử đơn vị cho đọc và ghi tệp autostart, đổi chuỗi phím, menu; chạy các ca máy ảo; ghi `s3-results.md`

**Acceptance Criteria:**
- Mọi ca máy ảo trong bảng Verification của story đạt và có bằng chứng; ca "Thật" có hướng dẫn cho chủ dự án.
- WHEN chạy lại các ca chụp của story 1 và 2, kết quả shall như đã ghi.

## Implementation Notes

Hai chỗ máy ảo cho thấy kế hoạch hiểu sai GNOME 50 (2026-12-22):

- `Remove All Shortcuts` để tên ứng dụng lại trong danh sách của GNOME với danh sách phím rỗng, không thu lại phím của phiên đang mở và không báo gì qua portal. SnapVN theo dõi (chỉ đọc) mục cài đặt của GNOME và tự đóng phiên khi danh sách rỗng.
- Ứng dụng tự khởi động nằm trong `.scope` như khi mở từ dock, không phải `@autostart.service`. Lần đăng nhập được nhận ra qua `GIO_LAUNCHED_DESKTOP_FILE` trỏ vào thư mục `autostart` và `GIO_LAUNCHED_DESKTOP_FILE_PID` trùng mã tiến trình, hoặc cờ `--autostart`.

## Plan Change Log

- 2026-12-22 — Dòng REQ-118 của ma trận và Code Map ghi nhận lần đăng nhập qua đơn vị autostart của systemd (`/proc/self/cgroup`). Máy ảo cho thấy GNOME 50 không tạo đơn vị đó; mã dùng `GIO_LAUNCHED_DESKTOP_FILE`. Hành vi yêu cầu (im lặng lúc đăng nhập) không đổi; khối đóng băng giữ nguyên.

## Review Triage Log

Lượt 1, lens `quick`.

| Phát hiện | Kết luận | Bằng chứng | Hướng |
| --- | --- | --- | --- |
| Gán lại phím trong GNOME sau `Remove All` thì SnapVN không gắn lại | false | Sau `Remove All`, trang SnapVN của GNOME ẩn hẳn dòng Global Shortcuts, không có chỗ gán lại | bỏ |
| `close()` không xoá phím đang hiện | medium | `portal_changed` gọi `close()`; gắn lại hỏng thì Khay vẫn ghi phím cũ | patch |
| Nút `Đặt phím…` làm khác nhãn khi GNOME còn nhớ phím | medium | Nhãn theo `trigger()`, hành động theo cài đặt GNOME | patch |
| `change_key` gọi portal khi chưa thiết lập xong | medium | Không kiểm `setup_done` | patch |
| `change_key` không làm mới Cửa sổ Thiết lập | low | `refresh` khoá nút khi `asking` | patch |
| `quote` thoát `\` thiếu một dấu | low | Ba dấu thay vì bốn | patch |
| Ghi autostart dở để lại công tắc bật | low | `fs::write` cắt tệp trước khi ghi | patch |
| Thiếu `s3-results.md` | false | Tệp được viết sau khi lấy diff | bỏ |
| Ma trận đóng băng còn ghi đơn vị systemd | low | Đúng; ghi ở Plan Change Log, không sửa khối đóng băng | bỏ |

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
