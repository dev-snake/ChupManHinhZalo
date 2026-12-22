---
title: 'S1 — Chụp vùng và Copy trên GNOME (SnapVN Linux)'
type: feature
ticket: '1'
created: '2026-12-22'
status: in-review
baseline_revision: '46f9960566b05c38b8c70c0fb022bf101f175b85'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/epic-snapvn-linux/tickets/story-chup-vung-va-copy-tren-gnome.md
  - _bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md
  - _bmad-output/research-snapvn-linux/research-snapvn-linux.md
  - _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
  - _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-05, REQ-07, REQ-08, REQ-09, REQ-20, REQ-24, REQ-26, REQ-28, REQ-29, REQ-30, REQ-31, REQ-32, REQ-33, REQ-34, REQ-35, REQ-36, REQ-37, REQ-38, REQ-39, REQ-40, REQ-67, REQ-69, REQ-70, REQ-71, REQ-80, REQ-81, REQ-82, REQ-83, REQ-86, REQ-101, REQ-102, REQ-103, REQ-104, REQ-105, REQ-106, REQ-107, REQ-108, REQ-109, REQ-110, REQ-111, REQ-123, REQ-124; OKR-2, OKR-3; INV-1, INV-2, INV-3, INV-4, INV-5, INV-6

**Problem:** SnapVN mới chạy trên Windows. Trên GNOME Wayland chưa có gì ngoài bản thử Python.

**Approach:** Tách `snapvn-core` từ bản Windows, rồi viết `snapvn-linux` (GTK4, PipeWire, portal qua GIO) theo thiết kế AD-10 đến AD-21: phím hoặc Khay, chụp ghép hai đường, Lớp phủ, Enter chép ảnh sạch.

## Boundaries & Constraints

**Always:** INV-1, INV-2, INV-3, INV-4, INV-5, INV-6. Commit đầu chỉ tách crate và kiểm bản Windows. Mỗi phần xong thì commit, không push. Chỉ phụ thuộc `gtk4` =0.11.5, `pipewire` =0.10.1, `snapvn-core`. Mọi phiên ScreenCast đã gọi `SelectSources` phải chạy tới khi lưu được `restore_token` mới, kể cả khi người dùng đã ESC. Chỉ ảnh `Clean` vào clipboard.

**Never:** Đổi hành vi bản Windows. Dấu vẽ, hai thanh, Lưu (S2). `Cài đặt`, đổi phím, tự khởi động (S3). Gói `.deb` (S4). Tự đánh dấu story đã xong khi các ca "Thật" chưa chạy.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-101, 104 | Lần đầu | Chưa có `state.toml` | Cửa sổ Thiết lập, ba quyền theo thứ tự, điền sẵn `Ctrl+Alt+Z` | Hỏng tệp: coi như lần đầu |
| REQ-01, 02, 05 | Mở lại, mở lần hai | `setup_done` | Không cửa sổ, một biểu tượng Khay, một tiến trình | — |
| REQ-102, 103 | Thiếu hoặc mất quyền | Không có token; PermissionStore `no` | Thiết lập mở, nêu quyền hoặc chỉ đường Settings | — |
| REQ-105, 20 | Không có phím | Cancel hộp phím | Thông báo dùng `Chụp ngay`; `Chụp ngay` vẫn chụp | — |
| REQ-24, 26, 106, 28 đến 31 | Mở Lớp phủ | 150% | Kín màn hình; ra = 0,5 x vào + 26 (±1); Hộp gợi ý 619x225 tại y=32, ẩn sau 5,0 s | — |
| REQ-33 đến 40 | Kéo, đổi cỡ, Shift | (500,400)→(900,700) | Viền, 8 Tay nắm, Kính lúp, nhãn `(900,700)`; Shift không dời | Bấm không kéo: không có gì |
| REQ-67, 69, 70, 71 | Enter | (500,400)→(950,700) | PNG 451x301 đúng từng điểm ảnh; đóng | REQ-111: lỗi thì báo, còn mở |
| REQ-107, 108 | Ảnh sạch trễ | `slow` | Giữ Vùng chọn; Enter đợi ảnh sạch | — |
| REQ-109 | Chụp nóng | cách 1 đến 5 s | Vá `R` khi ≥ 80% điểm giống `dirty` | Màn hình khác: không vá |
| REQ-110, 32 | ESC sớm | Screenshot chưa trả lời | Đóng ngay; tệp đến thì xoá | — |
| REQ-81, 82, 83 | Phím lặp, mất focus, panic | Lớp phủ mở | Bỏ qua; đóng; đóng và về chờ | — |
| REQ-86 | Screenshot lỗi | Mã lỗi, 5 s, khác cỡ | Thông báo, không còn Lớp phủ | ScreenCast lỗi: chụp bằng Screenshot |
| REQ-07, 08, 09, 80 | Khay; đóng | `Chụp ngay`, `Thoát` | Chụp; hết biểu tượng và tiến trình; bộ nhớ về mức chờ ±5 MB | — |

</frozen-after-approval>

## Code Map

- `snapvn/src/{geom,theme,toolbar}.rs` -- chuyển sang `snapvn-core/src/`; `crate::` bên trong vẫn đúng. Có 9 trên 21 kiểm thử.
- `snapvn/src/main.rs:5-14` -- ba dòng `mod` thành `use`; các module khác gọi `crate::geom` qua `use` này.
- `snapvn/src/overlay.rs:345-460,625-890` -- mẫu cho logic chuột và số đo Kính lúp, Hộp gợi ý, nét đứt (lệch pha 1 px).
- `_bmad-output/research-snapvn-linux/spike/spike.py` -- trình tự portal đã chạy được; chỉ tham khảo.
- `_bmad-output/research-snapvn-linux/vm/vm.py` -- phím, chuột, chụp, chạy lệnh trong máy ảo; `spike/paste.py`, `keylog.py` để đo.

## Tasks & Acceptance

**Execution:**
- [x] `snapvn-core/`, `snapvn/`, `AGENTS.md` -- tách crate, thêm lệnh kiểm tra -- AD-11, commit đầu
- [x] `snapvn-linux/{Cargo.toml,data/,install-dev.sh}`, `src/{main,app,state,portal}.rs` -- khung, app id, một bản chạy, tệp trạng thái, yêu cầu portal có hạn chờ
- [x] `snapvn-linux/src/{capture,cast,patch}.rs` -- hai đường chụp, khung PipeWire, vá -- `patch` là hàm thuần, có kiểm thử
- [x] `snapvn-linux/src/{overlay,paint,output}.rs` -- chọn vùng, vẽ, cắt ảnh, clipboard
- [x] `snapvn-linux/src/{tray,shortcut,setup}.rs` -- Khay, phím, Cửa sổ Thiết lập
- [x] `snapvn-linux/src/*` -- `--features fault` (`SNAPVN_FAULT=slow,shot,cast,clip`, phím F), `--features timing`
- [ ] `_bmad-output/epic-snapvn-linux/tickets/s1-results.md`, `s1-may-that.md` -- bằng chứng từng ca VM; hướng dẫn cho máy thật

**Acceptance Criteria:**
- REQ-123 (OKR-2): WHILE chờ, tổng PSS shall tối đa 100 MB (nghiệm thu trên máy thật).
- REQ-124 (OKR-3): WHEN nhấn Phím chụp, trung vị 20 lần chụp nguội shall tối đa 300 ms, không lần nào quá 500 ms (máy thật).
- INV-1, INV-3, INV-5: WHILE chạy, tiến trình shall không có socket TCP hay UDP.
- AD-15: WHEN cổng GNOME khởi động lại, Phím chụp shall chạy lại mà không mở lại Ứng dụng.

## Implementation Notes

- Làm trực tiếp trong phiên này, không giao subagent viết mã.
- `gdk-pixbuf` của Ubuntu 26.04 giao việc nén PNG cho tiến trình `glycin` và bỏ dpi. `output` dùng bộ ghi PNG của GTK và tự chèn khối `pHYs`. Khác chữ của AD-19, giữ đúng yêu cầu 24 bit và dpi.
- Không gửi `types` và `cursor_mode` cho ScreenCast, vì trùng mặc định. Nhờ vậy ScreenCast vẫn chạy sau khi cổng GNOME khởi động lại; bản thử Python thì hỏng tới lần đăng nhập sau.
- `ListShortcuts` trả rỗng trước khi gắn phím. `shortcut` đọc danh sách ứng dụng đã có phím trong GSettings `org.gnome.settings-daemon.global-shortcuts` để không mở hộp hỏi lúc khởi động.
- Mỗi cạnh viền và Kính lúp là một nút vẽ riêng; hai ảnh lớn được dựng một lần.
- REQ-103: Settings của GNOME 50 không có công tắc chụp màn hình cho ứng dụng ngoài sandbox. Chữ vẫn theo quyết định đã duyệt, chờ chủ dự án chọn lại.

## Plan Change Log

## Review Triage Log

## Design Notes

- Lời gọi portal viết bằng `async` trên GLib, một kiểu `Reply` có hạn chờ; bỏ `Reply` thì đóng yêu cầu.
- Lớp phủ giữ sẵn hai nút vẽ (ảnh đã phủ xám, ảnh gốc). Mỗi khung chỉ vẽ lại viền, Tay nắm và Kính lúp, để T-3 có cơ hội đạt.
- Chưa có crate `pangocairo`: chữ vẽ bằng nút chữ của GSK rồi `draw` lên Cairo.

## Verification

**Commands:**
- Ba lệnh của bản Windows trong `AGENTS.md`, cùng clippy và test của `snapvn-core` -- expected: sạch, tổng 21 kiểm thử đạt
- Trong WSL: `cargo clippy --manifest-path snapvn-linux/Cargo.toml --all-features -- -D warnings`, `cargo test`, `cargo build --release` -- expected: sạch
- `uv run _bmad/method/scripts/tickets.py --project-root . trace epic-snapvn-linux` -- expected: sạch

**Manual checks (if no CLI):**
- Mọi dòng "VM" và "Windows" trong bảng Verification của story, kết quả ghi vào `s1-results.md`
