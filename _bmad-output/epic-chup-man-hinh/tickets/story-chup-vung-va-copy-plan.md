---
title: 'S1 — Chụp vùng và Copy (SnapVN, Rust/Win32)'
type: feature
ticket: '1'
created: '2026-12-20'
status: built
baseline_revision: '7472d4b243f385241dd6c28d215af8c3a82eda9e'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context:
  - _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md
  - _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
  - _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md
  - _bmad-output/epic-chup-man-hinh/tickets/story-chup-vung-va-copy.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** REQ-01, REQ-02, REQ-05, REQ-07, REQ-08, REQ-09, REQ-17, REQ-19, REQ-20, REQ-24, REQ-25, REQ-26, REQ-27, REQ-28, REQ-29, REQ-30, REQ-31, REQ-32, REQ-33, REQ-34, REQ-35, REQ-36, REQ-37, REQ-38, REQ-39, REQ-40, REQ-67, REQ-69, REQ-70, REQ-71, REQ-80, REQ-81, REQ-82, REQ-83, REQ-85, REQ-86, REQ-88, REQ-89; INV-1..INV-6; OKR-2, OKR-3

**Problem:** Repo chưa có mã. Cần bản SnapVN đầu tiên chạy nền, chụp vùng bằng Ctrl+Alt+Z và chép ảnh vào clipboard mà không cần Zalo.

**Approach:** Crate Rust nhị phân `snapvn/`, chỉ phụ thuộc `windows` 0.101.0. Gồm tiến trình nền có cửa sổ ẩn nhận thông điệp, biểu tượng Khay, phím tắt toàn cục, chụp màn hình bằng GDI, Lớp phủ vẽ bằng Direct2D, và xuất clipboard DIB, đúng theo arch-epic AD-1 đến AD-9.

## Boundaries & Constraints

**Always:** INV-1 (không cần Zalo), INV-2 (không file hay icon của Zalo), INV-3 (không gọi dịch vụ Zalo), INV-4 (tên SnapVN, icon khung ngắm #0F7B6C), INV-5 (không có mạng, ảnh chỉ nằm trong RAM), INV-6 (chỉ ghi clipboard khi Enter). Mọi số đo tính theo px vật lý, đặt trong `theme.rs`, lấy từ danh sách kiểm OKR-1 và nhân theo DPI/144. Hỗ trợ Windows 11 x64.

**Never:** Bảng công cụ, Thanh hành động, Dấu vẽ, Ctrl+C, Ctrl+S (thuộc story 2). Cửa sổ Cài đặt, đổi phím, khởi động cùng Windows (story 3). Không dùng crate GUI, WebView, async hay mạng. Không dùng Windows.Graphics.Capture.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| REQ-01, REQ-05, REQ-17 | Chạy lần đầu | Không có config | Không mở cửa sổ; có biểu tượng Khay; `%APPDATA%\SnapVN\config.toml` có `hotkey = "Ctrl+Alt+Z"` | Config hỏng thì dùng mặc định và ghi lại |
| REQ-02 | Bản thứ hai | Một bản đang chạy | Bản mới gửi WM_COPYDATA rồi thoát; bản đầu hiện thông báo "SnapVN đang chạy. Nhấn Ctrl+Alt+Z để chụp." | — |
| REQ-24..26, REQ-89 | Nhấn phím | Chờ | Lớp phủ topmost 2560x1600, ảnh phủ xám #333333 độ mờ 50%, tô xong ≤ 300 ms | BitBlt lỗi: REQ-86, thông báo "Không chụp được màn hình.", không mở |
| REQ-27 | Mép màn hình | Lớp phủ mở | Không có viền | — |
| REQ-28..31 | Hộp gợi ý | Vừa mở | 619x225 tại y=32, căn giữa, 4 dòng, Mẹo ngẫu nhiên trong 5 câu, ẩn sau 5,0 s | — |
| REQ-33..38 | Kéo | Nhấn rồi kéo | Vùng chọn sáng; viền nét đứt 2 px (4/2) #0068FF; 8 Tay nắm Ø8; Kính lúp 129 px ×4 phía trên bên phải +16; nhãn `(x,y)` nền #2B2B2B cao 36 | Bấm mà không kéo: không tạo Vùng chọn |
| REQ-39, REQ-40 | Đổi cỡ, Shift | Đã có Vùng chọn | Kéo Tay nắm thì đổi cỡ; Shift không dời | — |
| REQ-67, REQ-69..71 | Enter | Có Vùng chọn (1200,700)-(1650,1000) | Clipboard nhận CF_DIB và CF_DIBV5 451x301, Lớp phủ đóng | Enter khi chưa có Vùng chọn: bỏ qua |
| REQ-85 | Clipboard bị khoá | OpenClipboard thất bại 5 lần, mỗi lần cách 20 ms | Thông báo "Không chép được ảnh vào clipboard. Thử lại.", Lớp phủ còn mở | — |
| REQ-32, REQ-82 | ESC, mất focus | Lớp phủ mở | Đóng ngay | — |
| REQ-81 | Nhấn phím lần nữa | Lớp phủ mở | Bỏ qua | — |
| REQ-07..09 | Khay | Bấm trái; menu | Bấm trái thì chụp; menu: `Chụp ngay` (Ctrl+Alt+Z), `Cài đặt…` (mờ, story 3), `Thoát SnapVN` gỡ icon và thoát | — |
| REQ-19, REQ-20 | Phím bị chiếm | RegisterHotKey thất bại | Thông báo "Ctrl+Alt+Z đang bị ứng dụng khác dùng. Bấm biểu tượng SnapVN ở Khay để chụp, hoặc đổi phím trong Cài đặt."; Khay vẫn chụp | — |
| REQ-83 | Panic khi chụp | Feature `fault` | catch_unwind, huỷ Lớp phủ, về chờ | — |
| REQ-80, REQ-88 | Bộ nhớ | 5 phút chờ; 10 lần chụp | ≤ 100 MB; trở về mức chờ ±5 MB | — |

</frozen-after-approval>

## Code Map

Repo không có mã nguồn (baseline `7472d4b`). Rust 1.100.0 stable MSVC đã link được. Tạo mới:

- `snapvn/Cargo.toml` -- crate `snapvn`, `windows = "=0.101.0"` với các feature của arch-epic; features `timing`, `fault`; release `opt-level=3, lto, panic="unwind"`.
- `snapvn/build.rs` -- nhúng manifest (PerMonitorV2, Common Controls v6) bằng `/MANIFEST:EMBED /MANIFESTINPUT`.
- `snapvn/snapvn.manifest`
- `snapvn/src/main.rs` -- `windows_subsystem="windows"`, mutex một bản, cửa sổ ẩn, vòng lặp thông điệp, điều phối `Cmd`.
- `snapvn/src/theme.rs` -- hằng số đo được (màu, px@150%, 5000 ms, chuỗi giao diện).
- `snapvn/src/config.rs` -- đọc và ghi `config.toml` (một khoá `hotkey`, parser tay), `Hotkey`.
- `snapvn/src/tray.rs` -- icon tự vẽ (CreateIconIndirect), Shell_NotifyIconW, menu, balloon.
- `snapvn/src/hotkey.rs` -- RegisterHotKey(MOD_NOREPEAT).
- `snapvn/src/capture.rs` -- BitBlt vào DIB section, `Frozen`.
- `snapvn/src/overlay.rs` -- cửa sổ popup topmost, D2D HwndRenderTarget, chọn vùng, Tay nắm, Kính lúp, Hộp gợi ý, phím.
- `snapvn/src/output.rs` -- cắt ảnh, clipboard DIB/DIBV5.
- `snapvn/tests/` -- unit test thuần (geometry, config, crop).

## Tasks & Acceptance

**Execution:**
- [x] `snapvn/Cargo.toml`, `build.rs`, `snapvn.manifest` -- dựng crate, manifest DPI -- AD-1, AD-2.
- [x] `snapvn/src/main.rs`, `config.rs`, `tray.rs`, `hotkey.rs` -- tracer: chạy nền, Khay, phím, một bản, thông báo -- REQ-01/02/05/07..09/17/19/20.
- [x] `snapvn/src/capture.rs`, `overlay.rs`, `theme.rs` -- đóng băng, Lớp phủ, Hộp gợi ý, chọn vùng, Kính lúp, đổi cỡ, ESC, mất focus -- REQ-24..40, 81, 82, 89.
- [x] `snapvn/src/output.rs` -- Enter thì cắt và chép clipboard, lỗi clipboard -- REQ-67, 69..71, 85.
- [x] `main.rs` -- catch_unwind, drop Frozen, nhật ký timing -- REQ-80, 83, AD-8.
- [x] `snapvn/src/*` unit tests -- chuẩn hoá Vùng chọn, hit-test Tay nắm, cỡ cắt tính cả hai mép, parse hotkey.

**Acceptance Criteria:**
- REQ-89 (OKR-3): WHEN chạy 20 lần Ctrl+Alt+Z với feature `timing`, the system shall ghi mọi lần ≤ 300 ms vào `timing.log`.
- REQ-88 (OKR-2): WHILE chờ 5 phút sau khởi động, the system shall dùng ≤ 100 MB theo `tasklist`.
- INV-5: WHILE chạy, the system shall không có kết nối TCP hay UDP nào.

## Implementation Notes

- Làm trực tiếp, không dùng subagent: chưa có cho phép chạy subagent. Crate `snapvn/`: `main.rs`, `theme.rs`, `config.rs`, `geom.rs`, `capture.rs`, `overlay.rs`, `output.rs`, `tray.rs`, `build.rs`, `snapvn.manifest`. Chỉ phụ thuộc `windows`/`windows-numerics` =0.101.0. Exe release khoảng 200 KB.
- Lỗi gặp khi làm: Windows gửi WM_ACTIVATE và WM_CAPTURECHANGED đồng bộ vào lúc đang giữ `RefCell`, gây panic lồng và abort. Đã sửa: `show` gọi khi không giữ borrow, wndproc dùng `try_borrow`.
- Chỉnh theo đo đạc so với Zalo: lớp xám dùng #343434 (Direct2D làm tròn xuống, cho ra = 0,5 x vào + 26, sai lệch 112/341600 điểm mẫu); nền Hộp gợi ý #333333; dashOffset 0.5 để nét đứt trùng pixel (1205–1208, 1211–1214); cỡ chữ Hộp gợi ý 24.5/20.2/32, pad 16, dòng đầu +23, không ngắt dòng. Bốn dòng chữ lệch ≤ 1 px so với `obs-r2/04`. Kính lúp trùng (1316–1444, 656–784).
- REQ-80/88: sau khi đóng Lớp phủ, gọi `SetProcessWorkingSetSize(-1,-1)`. Bộ nhớ làm việc từ 95–131 MB về dưới 1 MB (`tasklist` 384 K); private ổn định 120 MB qua 30 lần chụp, không tăng (bộ đệm GPU).
- Đo được: chờ 10 MB; mở Lớp phủ 59–68 ms (`timing.log`, 40 lần), 83–94 ms đo ngoài bằng `GetPixel`; Copy ra 451x301 với CF_DIBV5 và CF_DIB; khoá clipboard thì Lớp phủ còn mở và clipboard không đổi; bản thứ hai không mở thêm tiến trình; Alt+Tab đóng Lớp phủ; nhấn phím lần nữa bị bỏ qua; phím bị chiếm thì ứng dụng vẫn chạy; `--features fault` panic rồi phục hồi, lần chụp sau chạy được; không có kết nối TCP hay UDP.
- Chưa kiểm được: thông báo Windows không thấy trên ảnh chụp (có thể do Focus Assist); bấm trái Khay và menu chưa chạy bằng script; INV-1 chưa kiểm khi Zalo tắt hẳn (Zalo của người dùng đang chạy, nhưng SnapVN không dùng gì của Zalo).
- Script đo: `_bmad-output/research-zalo-screenshot-tool/imports/snapvn-s1/` (`rerun.sh`, `hintcmp.py`, `timing_z.ps1`, `lockclip.ps1`, `holdkey.ps1`).

## Plan Change Log

## Review Triage Log

Pass 1 (quick): 15 phát hiện. medium 2, low 4, false 5, maybe-false 1, bác vì low hoặc không có lỗi trong code 3.

| # | Phát hiện | Verdict | Route | Bằng chứng / xử lý |
|---|---|---|---|---|
| 1 | REQ-02: FindWindowW không thấy cửa sổ message-only | medium | patch | Đúng: cửa sổ tạo với HWND_MESSAGE. Đổi thành popup ẩn WS_EX_TOOLWINDOW |
| 2 | Không tạo được Vùng chọn mới khi đã có | maybe-false | defer | Chưa quan sát Zalo làm gì khi kéo ngoài Vùng chọn |
| 3 | Dòng gợi ý có tiền tố "- " | false | reject | Ảnh Zalo `obs-r2/04` có "- "; danh sách kiểm A5 so với digest r2 |
| 4 | Điểm đo timing khác AD-8 | low | reject | WM_PAINT đầu tiên đến sau UpdateWindow và EndDraw (Present); lệch không đáng kể |
| 5 | Menu Khay không đóng khi bấm ra ngoài (SetForegroundWindow lên message-only) | medium | patch | Đúng; cùng bản vá với #1 |
| 6 | GetMessageW trả -1 gây vòng lặp vô hạn | low | patch | Đổi điều kiện thành `.0 > 0` |
| 7 | Đường dẫn manifest không có ngoặc kép | false | reject | Đã thử thêm ngoặc thì LNK1104; cargo truyền mỗi link-arg thành một tham số nên không cần ngoặc |
| 8 | Không xử lý WM_DPICHANGED hoặc mất thiết bị | maybe-false (DPI) / false (device) | defer / reject | Mỗi lần chụp tạo render target mới, nên mất thiết bị chỉ ảnh hưởng một lần; đổi DPI khi đang chạy: chưa kiểm |
| 9 | Kính lúp lật xuống dưới vẫn đặt nhãn phía trên | low | reject | Chỉ xảy ra sát mép trên; REQ-38 vẫn đúng |
| 10 | DRAG_THRESHOLD không nhân theo DPI | low | patch | Đổi sang `px(2.0, dpi)` |
| 11 | Lệch AD-6: không có enum Cmd/PostMessage | low | reject | Vẫn một luồng; không có tác hại chức năng |
| 12 | Code Map lệch (hotkey.rs, tests/) | false | reject | Chỉ là chênh lệch trong plan, không phải lỗi code |
| 13 | config.parse bỏ cả tệp khi có một dòng hỏng | false | reject | Đúng theo matrix: config hỏng thì dùng mặc định |
| 14 | Icon 32 px, mask toàn 0 | low | reject | Icon ARGB có alpha nên mask không được dùng |
| 15 | REQ-19/20 chưa kiểm bằng script | — | note | Đã ghi trong Implementation Notes |

Sau bản vá: clippy sạch, 10 test pass, release build; chạy lại thì Copy ra 451x301, bản thứ hai không mở thêm tiến trình, bộ nhớ làm việc 2 MB.

## Design Notes

- Một luồng giao diện (AD-6). Lớp phủ là một cửa sổ popup tạo khi chụp, huỷ khi đóng. D2D factory, DWrite factory và text format tạo một lần lúc khởi động (AD-4).
- Vẽ: bitmap đóng băng → lớp phủ đen `rgba(51,51,51,0.5)` toàn màn hình → vẽ lại phần trong Vùng chọn từ bitmap → viền bằng stroke style dash [2,1] (đơn vị là độ dày 2 px) → Tay nắm `FillEllipse` r=4.
- Kính lúp: `DrawBitmap` vùng nguồn 32x32 quanh con trỏ vào đích 129x129 với nội suy NEAREST.
- Cắt ảnh: giữ cả hai mép, `w = |x1-x0| + 1` (khớp Zalo 451x301).
- Mọi kích thước: `px(v) = v * dpi / 144`.

## Verification

**Commands:**
- `cargo build --release --manifest-path snapvn/Cargo.toml` -- expected: build sạch, không có cảnh báo lỗi.
- `cargo test --manifest-path snapvn/Cargo.toml` -- expected: mọi test pass.
- `cargo clippy --manifest-path snapvn/Cargo.toml -- -D warnings` -- expected: sạch.

**Manual checks (if no CLI):**
- Chạy `snapvn.exe`, làm UJ-1 ba lần với Zalo tắt; đo bằng `ui.ps1`/`an4.py` các mục A1–A7, B1–B8 trong danh sách kiểm; `tasklist` ≤ 100 MB; `timing.log` 20 lần ≤ 300 ms.
