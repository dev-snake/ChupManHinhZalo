---
title: "SnapVN — thiết kế kỹ thuật epic"
template: arch-epic
label: "Epic Technical Design"
version: 1.1.0
status: final
created: "2026-12-20"
updated: "2026-12-20"
sources:
  - ../prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md
  - ../ux-epic-snapvn/EXPERIENCE.md
  - ../../research-zalo-screenshot-tool/okr1-checklist.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r2-1.md
---

# SnapVN — thiết kế kỹ thuật epic

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine) — không có spine cha, mô hình gọn
- [Codebase grounding](#codebase-grounding) — repo trống, công cụ có sẵn trên máy
- [Story seam contracts](#story-seam-contracts) — module, trạng thái chung, lệnh Lớp phủ
- [Data schema and migrations](#data-schema-and-migrations) — tệp cấu hình, khoá Run
- [Component and state flows](#component-and-state-flows) — luồng một lần chụp
- [Invariants and decisions](#invariants-and-decisions) — AD-1 đến AD-9
- [Stack](#stack) — Rust, windows 0.101.0
- [Spine impact and deferred](#spine-impact-and-deferred)
- [Open questions](#open-questions)

## Context and inherited spine

Epic [epic-chup-man-hinh](../epic-chup-man-hinh.md), [PRD epic](../prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md), [UX](../ux-epic-snapvn/ux-epic-snapvn.md) và [EXPERIENCE.md](../ux-epic-snapvn/EXPERIENCE.md). Không có `arch-spine` cha, nên tài liệu này tự đặt mô hình, ranh giới và stack.

- **Mô hình:** một tiến trình Win32 gốc, viết bằng Rust, không có runtime hay WebView. Ứng dụng chạy nền với một cửa sổ ẩn nhận thông điệp. Lớp phủ là một cửa sổ popup luôn nằm trên cùng, chỉ tồn tại trong lúc chụp.
- **Ranh giới:** chỉ cục bộ. Không có mạng (INV-5) và không có quyền quản trị (REQ-22).
- **Mốc phải đạt:** OKR-2 (Good ≤ 100 MB khi chờ, REQ-88), OKR-3 (Good ≤ 300 ms, REQ-89), OKR-1 (Excellent theo [danh sách kiểm](../../research-zalo-screenshot-tool/okr1-checklist.md)). Zalo đạt 159 đến 193 ms và khoảng 21 MB khi chờ.
- **Nền tảng:** đợt đầu chỉ Windows 11 x64. Windows 10 (1809 trở lên) để làm sau; code không dùng API chỉ có trên Windows 11, nên khi làm chỉ cần kiểm thử thêm. Chủ dự án chốt 2026-12-20, đóng phần nền tảng của OQ-6.
- **Đo đạc:** không gửi gì ra mạng. Bản dựng gỡ lỗi ghi độ trễ ra nhật ký cục bộ (AD-8).

## Codebase grounding

Repo chưa có mã nguồn: chỉ có `_bmad/`, `.agents/` và `_bmad-output/`. Trên máy đã có Rust 1.100.0 và cargo 1.100.0 (kiểm 2026-12-20). Có .NET runtime 10 nhưng không có SDK, và không cần dùng đến. Mã mới đặt ở `snapvn/` tại gốc repo, là một crate nhị phân. Các script đo trong `research-zalo-screenshot-tool/imports/obs-r2/` (`ui.ps1`, `timing.ps1`, `an4.py`) dùng lại được để nghiệm thu OKR-1 và OKR-3.

## Story seam contracts

Các module trong crate `snapvn` (S1 dựng khung, S2 và S3 mở rộng):

| Module | Trách nhiệm | Story | REQ |
|---|---|---|---|
| `app` | `WinMain`, khoá một bản (mutex `Local\SnapVN.Singleton`), cửa sổ ẩn nhận thông điệp, vòng lặp thông điệp | S1 | REQ-01, REQ-02 |
| `tray` | Biểu tượng Khay (`Shell_NotifyIconW`); bấm trái thì gửi `Cmd::Snap`; bấm phải mở menu; thông báo balloon | S1, S3 | REQ-03 đến REQ-10, REQ-19, REQ-20 |
| `hotkey` | `RegisterHotKey` với `MOD_NOREPEAT`; đăng ký lại khi đổi phím; trả lỗi khi phím bị chiếm | S1, S3 | REQ-12 đến REQ-17 |
| `config` | Đọc và ghi `%APPDATA%\SnapVN\config.toml`; khoá Run trong HKCU | S3 | REQ-18, REQ-21 đến REQ-23 |
| `settings` | Hộp thoại Cài đặt (Win32 dialog, Common Controls v6) | S3 | REQ-10, REQ-11 |
| `capture` | Chụp màn hình chính bằng GDI `BitBlt` vào DIB 32 bit theo px vật lý | S1 | REQ-24, REQ-86 |
| `overlay` | Cửa sổ Lớp phủ, vẽ bằng Direct2D, chọn vùng, Kính lúp, Hộp gợi ý, Bảng công cụ, Thanh hành động | S1, S2 | REQ-25 đến REQ-49, REQ-81, REQ-82 |
| `annot` | Dấu vẽ (`enum Mark { Pen, Rect, Arrow, Ellipse, Line, Mosaic, Text }`), Undo, kết xuất | S2 | REQ-50 đến REQ-66, REQ-68 |
| `output` | Ghép ảnh kết quả; clipboard (`CF_DIB` cộng `CF_DIBV5`); lưu PNG bằng WIC (ghi 144 dpi khi ở 150%) | S1, S2 | REQ-67 đến REQ-79, REQ-84, REQ-85 |
| `theme` | Hằng số đo từ danh sách kiểm OKR-1 (màu, kích thước, thời gian) | S1 | REQ-87 |

Hợp đồng chung giữa các module:

```rust
enum Cmd { Snap, OpenSettings, Quit, HotkeyChanged(Hotkey) }        // tray/hotkey -> app
struct Hotkey { ctrl: bool, alt: bool, shift: bool, vk: u16 }      // mặc định Ctrl+Alt+Z
struct Frozen { bgra: Vec<u8>, w: u32, h: u32, dpi: u32 }           // capture -> overlay; overlay sở hữu, drop khi đóng
enum Outcome { Copied, Saved(PathBuf), Cancelled, Failed(String) }  // overlay -> app (thông báo)
```

Không có API hay sự kiện nào cho bên ngoài, nên không cần `contract.yaml`.

## Data schema and migrations

`%APPDATA%\SnapVN\config.toml`, ví dụ:

```toml
version = 1
hotkey = "Ctrl+Alt+Z"
```

Công tắc khởi động cùng Windows không lưu trong tệp cấu hình. Nguồn sự thật là giá trị `SnapVN` trong `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, có giá trị `"<đường dẫn exe>" --autostart`. Tệp hỏng hoặc thiếu thì dùng mặc định rồi ghi lại tệp mới. Hiện chưa cần di chuyển dữ liệu vì đây là `version = 1`.

## Component and state flows

```mermaid
sequenceDiagram
    participant H as hotkey / tray
    participant A as app
    participant C as capture
    participant O as overlay
    participant X as output
    H->>A: Cmd::Snap
    alt Lớp phủ đang mở
        A-->>H: bỏ qua (REQ-81)
    else
        A->>C: chụp màn hình chính
        C-->>A: Frozen hoặc lỗi (REQ-86: thông báo, không mở)
        A->>O: mở Lớp phủ (topmost, phủ cả taskbar)
        O->>O: chọn vùng, chú thích
        alt Enter, ✓, Ctrl+C
            O->>X: ghép ảnh, ghi clipboard
            X-->>O: lỗi thì báo, Lớp phủ còn mở (REQ-85)
        else Ctrl+S
            O->>X: hộp thoại Lưu, PNG qua WIC
        else ESC, mất focus
            O-->>A: Cancelled
        end
        O-->>A: Outcome; drop Frozen và Dấu vẽ (REQ-80)
    end
```

Trạng thái của một lần chụp theo đúng sơ đồ trạng thái trong PRD. Panic trong `overlay` bị bắt bằng `catch_unwind` quanh mỗi lần chụp, và ứng dụng về Trạng thái chờ (REQ-83).

## Invariants and decisions

### AD-1 — Rust gốc, Win32 qua crate `windows`
- **Binds:** mọi module; OKR-2, OKR-3, INV-1.
- **Prevents:** runtime nặng (WebView, .NET, Qt) làm trượt mốc 100 MB hoặc 300 ms.
- **Rule:** Ứng dụng dùng Rust và crate `windows` 0.101.0. Ứng dụng không dùng framework GUI hay WebView.
- **Why:** Chủ dự án chọn ngày 2026-12-20. Một exe nhỏ, máy đã có Rust.

### AD-2 — Nhận biết DPI theo từng màn hình (Per-Monitor V2)
- **Binds:** REQ-24, REQ-38, REQ-69, OKR-1.
- **Prevents:** ảnh bị co giãn và toạ độ lệch ở 150%.
- **Rule:** Manifest khai `PerMonitorV2`. Mọi toạ độ và kích thước tính theo px vật lý. Hằng số trong `theme` đo ở 150% và nhân theo DPI thực / 144.

### AD-3 — Chụp bằng GDI BitBlt
- **Binds:** REQ-24, REQ-89.
- **Prevents:** độ trễ khởi tạo và hộp xin quyền của Windows.Graphics.Capture.
- **Rule:** `capture` sao màn hình chính bằng `BitBlt(SRCCOPY | CAPTUREBLT)` vào DIB section 32 bit. Nội dung bị Windows chặn chụp thì hiện màu đen, đúng như OQ-6 đã ghi nhận.

### AD-4 — Lớp phủ vẽ bằng Direct2D, chuẩn bị sẵn từ trước
- **Binds:** REQ-25, REQ-89, OKR-1.
- **Prevents:** mất 100 ms trở lên vì tạo factory và cửa sổ ở mỗi lần chụp.
- **Rule:** `app` tạo sẵn D2D factory, DirectWrite factory và lớp cửa sổ lúc khởi động. Mỗi lần chụp chỉ tạo bitmap từ `Frozen` rồi hiện cửa sổ. Phông dùng `Segoe UI` qua DirectWrite.

### AD-5 — Ảnh chỉ nằm trong bộ nhớ
- **Binds:** INV-5, INV-6, REQ-80.
- **Prevents:** rò ảnh qua tệp tạm hoặc mạng.
- **Rule:** `Frozen` và Dấu vẽ chỉ nằm trong RAM và bị drop khi Lớp phủ đóng. Ứng dụng không mở socket và không ghi tệp, trừ khi Người chụp chọn Lưu. Crate `windows` không bật feature mạng nào.

### AD-6 — Giao tiếp giữa module qua thông điệp của cửa sổ ẩn
- **Binds:** `tray`, `hotkey`, `settings`, `overlay`.
- **Prevents:** chạy đa luồng với trạng thái giao diện dùng chung.
- **Rule:** Mọi phần giao diện chạy trên một luồng. `Cmd` được chuyển bằng `PostMessageW(WM_APP + n)` tới cửa sổ ẩn.

### AD-7 — Xuất ảnh: clipboard DIB, PNG qua WIC
- **Binds:** REQ-69 đến REQ-79, OKR-1 (E1, E4 của danh sách kiểm).
- **Prevents:** thêm crate PNG; lệch định dạng so với Zalo.
- **Rule:** Clipboard nhận `CF_DIB` và `CF_DIBV5`. PNG ghi bằng `IWICBitmapEncoder`, 24 bit RGB, dpi bằng DPI màn hình. Cỡ ảnh tính cả hai mép của Vùng chọn. Hộp thoại Lưu dùng `IFileSaveDialog`, mở ở Documents với tên `screenshot_<giây Unix>`.

### AD-8 — Đo độ trễ trong bản dựng gỡ lỗi
- **Binds:** OKR-3, REQ-89.
- **Prevents:** tranh cãi về cách đo.
- **Rule:** Với feature `timing`, ứng dụng ghi `QueryPerformanceCounter` từ lúc nhận `WM_HOTKEY` tới khi `Present` đầu tiên của Lớp phủ trả về, vào `%LOCALAPPDATA%\SnapVN\timing.log`. Nghiệm thu dùng 20 lần liên tiếp, mọi lần phải ≤ 300 ms, kèm đối chiếu ngoài bằng `timing.ps1`.

### AD-9 — Chỉ một bản chạy và khởi động không cần quyền quản trị
- **Binds:** REQ-02, REQ-22, REQ-23.
- **Prevents:** hai biểu tượng Khay cùng tranh một phím; hộp UAC.
- **Rule:** Bản thứ hai thấy mutex thì gửi `WM_COPYDATA` cho bản đầu, rồi thoát. Bản đầu hiện thông báo "SnapVN đang chạy…". Khởi động cùng Windows chỉ dùng HKCU Run.

Kiểm theo mốc: AD-1, AD-3, AD-4 hướng tới chờ khoảng 10 đến 25 MB và mở Lớp phủ khoảng 60 đến 150 ms, đều dưới mốc Good. [ASSUMPTION: ước lượng; đo thật ở S1 theo AD-8] AD-5 giữ INV-5 và INV-6.

## Stack

| Name | Version |
|---|---|
| Rust (stable) | 1.100.0 |
| `windows` (features: Win32_Foundation, Win32_UI_WindowsAndMessaging, Win32_UI_Shell, Win32_UI_Input_KeyboardAndMouse, Win32_Graphics_Gdi, Win32_Graphics_Direct2D, Win32_Graphics_DirectWrite, Win32_Graphics_Imaging, Win32_System_DataExchange, Win32_System_Registry, Win32_System_Threading, Win32_UI_Controls, Win32_UI_HiDpi) | 0.101.0 (phát hành 2026-11-30) |
| `embed-resource` (build: manifest, icon) | ghim ở S1 sau khi kiểm ngày phát hành ≥ 7 ngày |

## Spine impact and deferred

Không có spine cha, nên không có gì cần cập nhật lên trên. Để lại cho `bmad-build`:
- Bố cục tệp trong từng module.
- Cách vẽ từng icon bằng path Direct2D.
- Thuật toán cọ khảm.
- Nội dung kiểm thử đơn vị.

## Open questions

| # | Câu hỏi | Ai trả lời | Chặn |
|---|---|---|---|
| T-1 | Đo thật OKR-2 và OKR-3 trên Windows 10 (chưa có máy Windows 10) | Chủ dự án hoặc dev | Nghiệm thu S4 trên Windows 10 |
| T-2 | Ký số exe khi phát hành ra ngoài máy (OQ-5) | Chủ dự án | Phát hành, không chặn S1 |
