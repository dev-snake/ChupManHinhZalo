---
title: "SnapVN trên Ubuntu GNOME — thiết kế kỹ thuật epic"
template: arch-epic
label: "Epic Technical Design"
version: 1.1.0
status: final
created: "2026-12-22"
updated: "2026-12-22"
sources:
  - ../epic-snapvn-linux.md
  - ../../research-snapvn-linux/research-snapvn-linux.md
  - ../../epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md
  - ../../epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
---

# SnapVN trên Ubuntu GNOME — thiết kế kỹ thuật epic

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine) — mô hình, mốc phải đạt, bốn điều chủ dự án đã chọn
- [Codebase grounding](#codebase-grounding) — mã Windows dùng lại được, số đo trong máy ảo
- [Story seam contracts](#story-seam-contracts) — ba crate, module, kiểu dữ liệu chung
- [Data schema and migrations](#data-schema-and-migrations) — tệp trạng thái, nơi giữ từng cài đặt
- [Component and state flows](#component-and-state-flows) — một lần chụp, vá ảnh, xử lý lỗi
- [Invariants and decisions](#invariants-and-decisions) — AD-10 đến AD-21
- [Stack](#stack) — phiên bản đã kiểm
- [Spine impact and deferred](#spine-impact-and-deferred) — việc kéo theo cho bản Windows và AGENTS.md
- [Open questions](#open-questions)

## Context and inherited spine

Thiết kế này phục vụ [epic SnapVN trên Ubuntu GNOME](../epic-snapvn-linux.md). Giao diện theo [EXPERIENCE.md](../../epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md) và [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md). Không có `arch-spine` cha. [Thiết kế bản Windows](../../epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md) giữ AD-1 đến AD-9 cho riêng Windows, nên tài liệu này đánh số từ AD-10.

- **Mô hình:** một tiến trình Rust chạy nền, giao diện GTK4 vẽ bằng CPU. Mọi thứ cần quyền của GNOME đi qua portal trên D-Bus. Lớp phủ là một cửa sổ toàn màn hình, chỉ tồn tại trong lúc chụp.
- **Ranh giới:** chỉ cục bộ. Không mở socket mạng (INV-5), không cần quyền quản trị khi chạy (REQ-116).
- **Mốc phải đạt:** tối đa 100 MB khi chờ (OKR-2), trung vị tối đa 300 ms và không lần nào quá 500 ms khi mở Lớp phủ (OKR-3), lệch tối đa 1 px (OKR-1).
- **Đo đạc:** bản dựng có feature `timing` ghi độ trễ ra tệp cục bộ (AD-21).

Chủ dự án đã chọn ngày 2026-12-22:

| Câu hỏi | Lựa chọn | Quyết định |
| --- | --- | --- |
| Công nghệ giao diện | GTK4, vẽ bằng CPU | AD-10 |
| Mã dùng chung | Tách crate `snapvn-core` | AD-11 |
| Hai đường chụp và biểu tượng chia sẻ | Ghép và vá | AD-13, AD-14 |
| App id | `io.github.dev_snake.SnapVN` | AD-12 |

## Codebase grounding

- **Dùng lại được ngay:** `geom.rs`, `theme.rs`, `toolbar.rs` của bản Windows (nay ở [`core/src/`](../../../core/src/)) không gọi crate `windows` và chỉ gọi lẫn nhau. Bản thử tách trên một bản sao: `main.rs` đổi ba dòng, `Cargo.toml` thêm một phụ thuộc, đủ 21 kiểm thử vẫn đạt.
- **Không dùng lại:** `config.rs` đọc `%APPDATA%` và giữ Phím chụp, còn trên Linux GNOME giữ phím. Các module còn lại gọi Direct2D, DirectWrite hoặc Win32.
- **Toạ độ:** số đo trong `theme` là px vật lý ở 150%. `px(v, dpi)` đổi sang màn hình khác. Trên Linux, `dpi` bằng 96 nhân tỷ lệ màn hình.
- **Bản thử:** mã Python ở [`spike/`](../../research-snapvn-linux/spike/) và máy ảo ở [`vm/`](../../research-snapvn-linux/vm/). Dùng để đối chiếu hành vi và đo; không đưa vào sản phẩm.

Số đo trong máy ảo 1920x1200, 150% ([khảo sát](../../research-snapvn-linux/research-snapvn-linux.md)). Chưa có số nào từ máy thật.

| Phép đo | Kết quả | Mốc |
| --- | --- | --- |
| Mở Lớp phủ, vẽ bằng CPU, 10 lần liên tiếp | trung vị 267 ms, lớn nhất 707 ms ở lần chậm nhất | ≤ 300 và ≤ 500 ms |
| Bộ nhớ khi chờ, vẽ bằng CPU, gồm cả Python | 29 đến 43 MB | ≤ 100 MB |
| Bộ nhớ khi chờ, vẽ bằng OpenGL | 114 MB | ≤ 100 MB |
| Chỉ dùng portal Screenshot | trung vị 704 ms | ≤ 300 ms |

## Story seam contracts

Ba crate, không dùng Cargo workspace, nên lệnh build và `Cargo.lock` của bản Windows giữ nguyên chỗ.

```mermaid
flowchart LR
    core["snapvn-core<br/>geom, theme, toolbar<br/>không phụ thuộc gì"]
    win["snapvn<br/>Windows: crate windows"]
    lin["snapvn-linux<br/>Ubuntu: gtk4, pipewire"]
    win --> core
    lin --> core
```

Module của `snapvn-linux` (S1 dựng khung, S2 và S3 mở rộng):

| Module | Trách nhiệm | Story | REQ |
| --- | --- | --- | --- |
| `app` | Khởi động, một bản chạy, vòng lặp GLib, nhận `Cmd`, thông báo | S1, S3 | REQ-01 đến 03, 07, 08, 10, 81, 83, 118 |
| `portal` | Đăng ký app id, gọi portal có hạn chờ, theo dõi cổng bị khởi động lại | S1 | REQ-101 đến 103, 110 |
| `shortcut` | Phiên GlobalShortcuts: gắn phím, đọc phím đang gán, mở hộp đổi phím | S1, S3 | REQ-20, 104, 105, 112, 113 |
| `capture` | Screenshot, ScreenCast, đọc khung PipeWire, vá ảnh | S1 | REQ-24, 86, 106 đến 110 |
| `overlay` | Cửa sổ Lớp phủ, chọn vùng, Kính lúp, Hộp gợi ý, hai thanh | S1, S2 | REQ-26 đến 40, 42 đến 55, 74, 82, 106, 107, 120 |
| `paint` | Mọi hàm vẽ bằng Cairo và Pango, gồm biểu tượng | S1, S2 | REQ-28, 34 đến 38, 50, 54, 119 |
| `annot` | Dấu vẽ, Undo, kết xuất Dấu vẽ | S2 | REQ-41, 56 đến 66, 68, 119 |
| `output` | Cắt ảnh kết quả, clipboard, PNG, hộp thoại Lưu | S1, S2 | REQ-67 đến 73, 76 đến 79, 84, 108, 111, 121 |
| `tray` | StatusNotifierItem và menu qua D-Bus | S1, S3 | REQ-05 đến 09 |
| `setup`, `settings` | Cửa sổ Thiết lập, Cửa sổ Cài đặt | S1, S3 | REQ-10, 101 đến 103, 112 đến 115 |
| `state`, `autostart` | Tệp trạng thái, tệp tự khởi động | S1, S3 | REQ-114 đến 117 |

REQ-80 (giải phóng bộ nhớ) và REQ-123, 124 (hiệu năng) ràng buộc mọi module của S1. REQ-122, 125, 126 thuộc S4.

Hợp đồng chung:

```rust
enum Cmd { Snap, OpenSettings, OpenSetup(Option<Perm>), Quit }     // tray, shortcut, app -> app
enum Perm { Shortcut, Screenshot, Share }
struct Frozen { bgrx: Vec<u8>, w: u32, h: u32, scale: f64 }        // px vật lý, w*4 byte mỗi dòng
enum Shot { Fast(Frozen), Clean(Frozen) }                          // capture -> overlay
enum CaptureError { Missing(Perm), Denied(Perm), Failed(String) }  // capture -> app
enum Outcome { Copied, Saved(PathBuf), Cancelled, Failed(String) } // overlay -> app
struct Baseline { r: Rect, clean: Vec<u8>, dirty: Vec<u8>, w: u32, h: u32, scale: f64 } // chỉ capture giữ
```

`Fast` là khung ScreenCast, có thể dính biểu tượng chia sẻ. `Clean` là ảnh đã qua bước vá; chỉ `Clean` được đưa vào `output`. Không có API nào cho bên ngoài, nên không có `contract.yaml`.

## Data schema and migrations

`~/.local/state/snapvn/state.toml`, quyền 0600:

```toml
version = 1
setup_done = true
restore_token = "…"   # mã dùng một lần của portal ScreenCast
```

`capture` ghi `restore_token` mới sau mỗi lần `Start` thành công. Ghi vào tệp tạm cùng thư mục rồi đổi tên. Tệp thiếu hoặc hỏng nghĩa là chưa thiết lập. Đây là `version = 1`, chưa cần di chuyển dữ liệu.

| Cài đặt | Nơi giữ duy nhất | REQ |
| --- | --- | --- |
| Phím chụp | GNOME, đọc bằng `ListShortcuts` | REQ-113, 114 |
| Quyền chụp màn hình | PermissionStore của portal, bảng `screenshot` | REQ-102, 103 |
| Quyền chia sẻ màn hình | `restore_token` | REQ-102, 114 |
| Tự khởi động | Tệp `~/.config/autostart/io.github.dev_snake.SnapVN.desktop` | REQ-115 đến 117 |

## Component and state flows

### Một lần chụp

```mermaid
sequenceDiagram
    participant K as Phím hoặc Khay
    participant A as app
    participant C as capture
    participant G as Portal GNOME
    participant O as overlay
    K->>A: Cmd::Snap
    A->>C: chụp
    C->>G: Screenshot (gọi trước)
    C->>G: ScreenCast CreateSession, SelectSources
    Note over C,G: Start không sớm hơn 60 ms sau lệnh Screenshot
    C->>G: ScreenCast Start
    G-->>C: khung hình thô qua PipeWire
    C->>G: đóng phiên ScreenCast
    C-->>O: Shot::Fast, mở Lớp phủ
    G-->>C: tệp PNG của Screenshot
    C->>C: đọc, xoá tệp, vá nếu dính biểu tượng
    C-->>O: Shot::Clean, thay Ảnh đóng băng
    O->>A: Outcome (Copy và Lưu đợi Clean)
```

Ảnh nào đến trước thì mở Lớp phủ bằng ảnh đó. Nếu `Clean` đến trước, `capture` bỏ khung ScreenCast.

### Vá biểu tượng chia sẻ

GNOME giữ biểu tượng chia sẻ ít nhất 5 giây kể từ lúc hiện. Biểu tượng đó còn đẩy các biểu tượng Khay sang trái, gồm cả biểu tượng của SnapVN.

**Chụp nguội** là lần chụp cách lúc đóng phiên ScreenCast gần nhất ít nhất 5,5 giây. Các lần khác là **chụp nóng**.

1. Khi chụp nguội, `capture` so `Clean` với `Fast` trong dải cao 32 px logic ở đỉnh màn hình, từ 60% bề rộng sang phải. Khung bao các điểm khác nhau là vùng `R`.
2. `capture` lưu `R` cùng điểm ảnh của cả hai ảnh trong `R` thành `Baseline`. `R` rỗng thì giữ `Baseline` cũ.
3. Ở mọi lần chụp, `capture` so ảnh Screenshot trong `R` với `Baseline.dirty`. Khi ít nhất 80% điểm giống nhau, `capture` chép `Baseline.clean` đè lên `R`.
4. Khi cỡ ảnh hoặc tỷ lệ màn hình đổi, `capture` bỏ `Baseline`.

Trong máy ảo, ảnh dính biểu tượng giống `dirty` 100%, còn ảnh sạch giống 37%, nên mốc 80% tách rõ hai trường hợp. Giới hạn 60% giữ đồng hồ ở giữa ngoài vùng vá.

### Khi có lỗi

| Tình huống | Xử lý | REQ |
| --- | --- | --- |
| Chưa thiết lập hoặc thiếu `restore_token` | Mở Cửa sổ Thiết lập, nêu quyền thiếu; không gọi ScreenCast | REQ-102 |
| PermissionStore ghi `no` | Cửa sổ Thiết lập nêu cách bật lại; bấm `Cấp quyền` thì xoá bản ghi từ chối của SnapVN rồi xin lại, GNOME hỏi lại | REQ-103 |
| `Start` không trả lời sau 1,5 giây (GNOME đang hỏi lại) | Đóng yêu cầu, coi là thiếu quyền chia sẻ, chụp tiếp bằng Screenshot | REQ-102 |
| ScreenCast báo lỗi khác | Mở Lớp phủ bằng ảnh Screenshot | REQ-24 |
| Screenshot lỗi, hoặc không trả lời sau 5 giây | Đóng Lớp phủ nếu đang mở, thông báo lỗi chụp | REQ-86 |
| `Fast` và `Clean` khác cỡ | Như Screenshot lỗi | REQ-86 |
| ESC trước khi Screenshot trả lời | Đóng ngay; khi tệp đến thì xoá. Một lệnh `Snap` trong lúc đó được giữ lại và chạy sau | REQ-32, 110 |
| Cổng portal khởi động lại | Đăng ký lại app id nếu cần, gắn lại phím; ScreenCast có thể hỏng tới lần đăng nhập sau, khi đó chụp bằng Screenshot | REQ-114 |
| Panic trong một lần chụp | Đóng Lớp phủ, về Trạng thái chờ | REQ-83 |

## Invariants and decisions

### AD-10 — GTK4 qua gtk4-rs, ép vẽ bằng CPU
- **Binds:** mọi module giao diện; OKR-1, OKR-2, OKR-3.
- **Prevents:** trình điều khiển GPU chiếm bộ nhớ quá 100 MB; tự viết phần gõ tiếng Việt và clipboard cho Wayland.
- **Rule:** `app` đặt `GSK_RENDERER=cairo` trước khi nạp GTK. Lớp phủ là một widget tự vẽ. `paint` vẽ bằng Cairo và Pango theo px vật lý, sau khi chia hệ trục cho tỷ lệ màn hình. Lớp phủ và ảnh kết quả dùng chung hàm vẽ Dấu vẽ. Ứng dụng không dùng libadwaita hay GStreamer.
- **Why:** Trong máy ảo, vẽ bằng CPU giữ 43 MB sau khi đóng Lớp phủ, vẽ bằng OpenGL giữ 114 MB.

### AD-11 — Tách `snapvn-core`
- **Binds:** `snapvn`, `snapvn-linux`; OKR-1.
- **Prevents:** hai bản chép số đo và bố cục rồi lệch nhau.
- **Rule:** `snapvn-core` chứa `geom`, `theme`, `toolbar` và không phụ thuộc crate nào. `snapvn` nạp ba module bằng `use snapvn_core::{geom, theme, toolbar};` trong `main.rs`. Hàm thuần nào cả hai bản cần thì chuyển từ `snapvn` sang `snapvn-core`, không chép lại. Chuỗi chữ riêng của Linux nằm trong `snapvn-linux`.
- **Why:** Chủ dự án chọn; quy tắc phụ thuộc trong `AGENTS.md` vẫn áp cho phụ thuộc bên ngoài của bản Windows.

### AD-12 — Một app id, đăng ký trước GTK
- **Binds:** `app`, `portal`, gói `.deb`; REQ-02, 101, 104, 114.
- **Prevents:** portal từ chối phím tắt; người dùng mất quyền khi mã đổi.
- **Rule:** App id là `io.github.dev_snake.SnapVN`. Tệp `.desktop`, biểu tượng và tên D-Bus dùng đúng mã này. `portal` gọi `Registry.Register` trên kết nối D-Bus phiên trước khi khởi tạo GTK và giữ kết nối đó tới khi thoát. Mọi lời gọi portal dùng chung kết nối đó. App id không đổi sau lần phát hành đầu.

### AD-13 — Ghép hai đường chụp, Screenshot đi trước
- **Binds:** `capture`, `overlay`; REQ-24, 106 đến 108, 124.
- **Prevents:** chờ nén PNG khoảng 700 ms; ảnh sạch dính biểu tượng vì ScreenCast bắt đầu trước.
- **Rule:** `capture` gọi Screenshot trước. `capture` gửi `Start` không sớm hơn 60 ms sau lệnh Screenshot; riêng lần chụp đầu sau khi khởi động là 100 ms. Lớp phủ mở bằng ảnh đến trước. ScreenCast chỉ để tăng tốc: khi ScreenCast lỗi, Ứng dụng vẫn chụp được bằng Screenshot. `capture` đóng phiên ScreenCast ngay sau khung hình đầu.
- **Why:** Trong máy ảo, gọi Screenshot muộn hơn 25 ms là ảnh đã dính. Trong máy ảo `Start` vốn đến sau 44 đến 65 ms, nên mốc 60 ms gần như không làm chậm thêm.

### AD-14 — Vá bằng ảnh sạch gần nhất, giữ trong RAM
- **Binds:** `capture`, `output`; REQ-109, INV-6.
- **Prevents:** biểu tượng chia sẻ lọt vào ảnh; vá nhầm khi một ứng dụng toàn màn hình che thanh trên.
- **Rule:** `capture` vá theo bốn bước ở mục [Vá biểu tượng chia sẻ](#vá-biểu-tượng-chia-sẻ). `Baseline` chỉ nằm trong RAM. `output` chỉ nhận `Shot::Clean`. Cửa sổ Thiết lập báo xong sau khi ScreenCast đã đóng 5,5 giây, để lần chụp đầu là chụp nguội.
- **Why:** Đã thử đúng từng điểm ảnh trong máy ảo, với Khay đứng yên. API riêng của Mutter đã thử và bị loại vì vẫn dính và không hứa tương thích.

### AD-15 — Gọi portal trực tiếp qua GIO, luôn có hạn chờ
- **Binds:** `portal`, `shortcut`, `capture`, `tray`.
- **Prevents:** Ứng dụng treo hoặc mất phím khi cổng GNOME sập; hai thư viện D-Bus trong một tiến trình.
- **Rule:** Mọi lời gọi D-Bus dùng `gio::DBusConnection`. Mọi yêu cầu portal trong lúc chụp có hạn chờ. `portal` theo dõi `NameOwnerChanged` của `org.freedesktop.portal.Desktop` và `org.freedesktop.impl.portal.desktop.gnome`. Khi tên thứ nhất có chủ mới, `portal` đăng ký lại app id. Khi một trong hai tên có chủ mới, `shortcut` gắn lại phím. Trước khi thoát, Ứng dụng đóng mọi phiên portal đang mở.
- **Why:** Cổng đã sập một lần khi thử, và phím tắt chết theo mà không báo gì.

### AD-16 — Một luồng giao diện
- **Binds:** mọi module.
- **Prevents:** tranh chấp trạng thái giữa các luồng; panic làm chết tiến trình.
- **Rule:** Mọi trạng thái nằm trên luồng GLib chính. Luồng PipeWire chỉ chép khung hình đầu rồi gửi về luồng chính. Giải mã PNG, vá và nén PNG chạy ở luồng phụ. Mọi callback của một lần chụp chạy trong một hàm `guard` có `catch_unwind`.

### AD-17 — Thứ tự xin quyền trong Cửa sổ Thiết lập
- **Binds:** `setup`, `shortcut`, `capture`; REQ-101 đến 105, 118.
- **Prevents:** GNOME từ chối ngầm vì Ứng dụng không có cửa sổ đang được chọn; hộp thoại hiện lúc đăng nhập.
- **Rule:** Cửa sổ Thiết lập xin lần lượt phím tắt, chụp màn hình, chia sẻ màn hình, mỗi bước một nút. Ứng dụng chỉ xin quyền khi cửa sổ này đang được chọn. Bước chia sẻ chỉ đạt khi portal trả `restore_token`. Khi `setup_done` chưa bật, lần chạy lúc đăng nhập chỉ hiện Khay và không gọi portal nào.

### AD-18 — Khay bằng StatusNotifierItem tự viết
- **Binds:** `tray`; REQ-05 đến 09.
- **Prevents:** kéo GTK3 vào tiến trình GTK4 qua libayatana-appindicator.
- **Rule:** `tray` xuất `org.kde.StatusNotifierItem` và `com.canonical.dbusmenu` qua GIO. Bấm trái và bấm phải đều mở menu. Khi `org.kde.StatusNotifierWatcher` có chủ mới, `tray` đăng ký lại. Mất Khay không làm dừng Ứng dụng.

### AD-19 — Xuất ảnh và nhập chữ bằng thành phần có sẵn của GTK
- **Binds:** `output`, `overlay`, `annot`; REQ-62, 69 đến 79, 82, 84, 111, 121.
- **Prevents:** tự xử lý bộ gõ; Lớp phủ tự đóng khi hộp thoại Lưu lấy focus.
- **Rule:** Clipboard nhận byte `image/png`. `output` ghi PNG 24 bit bằng gdk-pixbuf, dpi bằng 96 nhân tỷ lệ màn hình. Hộp thoại Lưu là `gtk::FileDialog`, mở ở thư mục Documents. Ô nhập chữ dùng widget chữ của GTK để nhận bộ gõ IBus. Lớp phủ bỏ qua việc mất focus khi hộp thoại Lưu đang mở.

### AD-20 — Đóng gói bằng cargo-deb, tự khởi động bằng tệp XDG
- **Binds:** S3, S4; REQ-115 đến 118, 125, 126, INV-7.
- **Prevents:** gói thiếu phụ thuộc; tệp tự khởi động còn sót gọi chương trình đã gỡ.
- **Rule:** `cargo deb` dựng gói `snapvn` cho amd64 trên Ubuntu 26.04. Gói chỉ cài vào `/usr`: tệp chạy `/usr/bin/snapvn`, tệp `.desktop`, biểu tượng SVG và giấy phép. Gói phụ thuộc `$auto` và `xdg-desktop-portal-gnome (>= 50)`, khuyến nghị `gnome-shell-ubuntu-extensions`. Công tắc `Khởi động cùng máy` ghi hoặc xoá tệp autostart của người dùng. Tệp đó có `Exec=/usr/bin/snapvn --autostart` và `TryExec=/usr/bin/snapvn`. Không ai đăng gói công khai trước khi OQ-5 được chốt.

### AD-21 — Cách đo OKR-2 và OKR-3
- **Binds:** S1, S4; OKR-2, OKR-3.
- **Prevents:** nghiệm thu bằng số đo máy ảo; tranh cãi về cách đo.
- **Rule:** Với feature `timing`, Ứng dụng ghi vào `~/.local/state/snapvn/timing.log` từ tín hiệu `Activated` tới lúc GTK báo khung hình đầu đã lên màn hình. Nhật ký cũng ghi lúc gửi `Start`, vùng `R` và việc có vá hay không. Người đo ghi thời điểm nhấn phím bằng `spike/keylog.py` rồi cộng đoạn từ phím tới tín hiệu. Bộ nhớ là PSS trong `/proc/<pid>/smaps_rollup`, 5 phút sau khi khởi động và đã chụp ít nhất một lần. Số nghiệm thu lấy trên máy thật.

**Đối chiếu mốc:** AD-10 đưa bộ nhớ về dưới 100 MB trong máy ảo (OKR-2). AD-13 cho trung vị 267 ms khi chụp liên tiếp và 285 ms khi chụp nguội (số nguội đo với bộ vẽ mặc định), dưới 300 ms (OKR-3). Lần chậm nhất là 707 ms, vượt trần 500 ms, và chưa rõ nguyên nhân (T-2). AD-14 giữ REQ-109 và INV-6. AD-10 và AD-15 không mở kết nối mạng (INV-5).

## Stack

Kiểm trên crates.io và kho Ubuntu 26.04 ngày 2026-12-22.

| Name | Version |
| --- | --- |
| Rust (rustup stable, tối thiểu 1.92 theo gtk4) | 1.93.1 trong kho Ubuntu |
| `gtk4` | =0.11.5 (2026-09-20) |
| `pipewire` | =0.10.1 (2026-08-19) |
| `cargo-deb` (công cụ dựng, không vào sản phẩm) | 3.8.0 (2026-09-01) |
| GTK, PipeWire (thư viện hệ thống) | 4.22.4, 1.6.2 |
| GNOME Shell, portal GNOME | 50.1, 50.0 |

`gtk4` đã kèm `gio`, `glib`, `cairo-rs`, `pango`, `gdk-pixbuf`. `snapvn-linux` không thêm crate nào khác. Dựng cần `libgtk-4-dev`, `libpipewire-0.3-dev`, `clang`, `pkg-config`.

## Spine impact and deferred

**Kéo theo cho bản Windows và quy ước repo** (S1 làm ở commit đầu, trước mã Linux):

- Chuyển ba tệp sang `snapvn-core/src/`. Chạy lại clippy, test và build release của `snapvn`, rồi chụp thử một lần trên Windows.
- Sửa dòng phụ thuộc trong `AGENTS.md`: bản Windows chỉ phụ thuộc `windows`, `windows-numerics` và `snapvn-core`. Thêm lệnh kiểm tra của `snapvn-core` và `snapvn-linux`.

**Để lại cho `bmad-build`:** bố cục tệp trong module, thuật toán vẽ từng biểu tượng, cách chia vùng vẽ lại, nội dung kiểm thử, bố cục Cửa sổ Thiết lập.

**Ngoài epic:** nhiều màn hình. Khi có nhiều màn hình, ảnh Screenshot và khung ScreenCast khác cỡ, nên Ứng dụng báo lỗi chụp thay vì cho ảnh sai.

## Open questions

| # | Câu hỏi | Ai trả lời | Chặn |
| --- | --- | --- | --- |
| T-1 | Trên máy thật, `Start` sau 60 ms có luôn cho ảnh sạch không? Đo 20 lần chụp nguội, xem lại số nếu có lần nào dính | Người làm S1 | Nghiệm thu S1 |
| T-2 | Vì sao có lần mở mất 707 ms, và nạp sẵn PipeWire lúc khởi động có hết không? | Người làm S1 | Nghiệm thu S1 |
| T-3 | Vẽ bằng CPU có theo kịp chuột ở 2560x1600 và 4K không? Không theo kịp thì xem lại AD-10 | Người làm S1 | Nghiệm thu S1 |
| T-4 | Phím và quyền có còn sau khi đăng xuất rồi đăng nhập không? Máy ảo live chưa thử được | Chủ dự án, trên máy thật | Nghiệm thu S3 |
| T-5 | Tên và email người bảo trì ghi trong gói `.deb` | Chủ dự án | S4 |
