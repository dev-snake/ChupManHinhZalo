---
id: 3
type: story
title: "Sống cùng Ubuntu"
parent: epic-snapvn-linux
covers: [REQ-03, REQ-06, REQ-10, REQ-112, REQ-113, REQ-114, REQ-115, REQ-116, REQ-117, REQ-118]
invariants: [INV-4]
context: [_bmad-output/research-snapvn-linux/research-snapvn-linux.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md]
after: [1]
refined: true
hitl: true
risk: medium
---

# Sống cùng Ubuntu

## Description

Người chụp đổi Phím chụp, bật tự khởi động, và SnapVN chạy im lặng sau khi đăng nhập mà GNOME không hỏi lại quyền. Người thật đăng xuất rồi đăng nhập để kiểm.

## Requirements

- **REQ-03 — Báo phím khi mở bằng tay:** WHEN Người chụp mở Ứng dụng bằng tay, Ứng dụng shall hiện thông báo nêu Phím chụp hiện tại.
- **REQ-06 — Menu Khay:** WHEN Người chụp mở menu của biểu tượng Khay, Ứng dụng shall hiện ba mục `Chụp ngay`, `Cài đặt` và `Thoát`.
- **REQ-10 — Mở Cài đặt:** WHEN Người chụp chọn `Cài đặt` trên Khay, Ứng dụng shall mở Cửa sổ Cài đặt.
- **REQ-112 — Đổi Phím chụp:** WHEN Người chụp chọn đổi phím trong Cửa sổ Cài đặt, Ứng dụng shall mở hộp phím tắt của GNOME cho SnapVN. (thay REQ-11, 12)
- **REQ-113 — Hiện Phím chụp:** Ứng dụng shall hiện trong Cửa sổ Cài đặt Phím chụp mà GNOME đang gán.
- **REQ-114 — Nhớ cài đặt:** Ứng dụng shall giữ Phím chụp, các quyền và công tắc tự khởi động qua các lần đăng nhập. (thay REQ-18)
- **REQ-115 — Công tắc tự khởi động:** Ứng dụng shall hiện trong Cửa sổ Cài đặt công tắc `Khởi động cùng máy`, mặc định tắt. (thay REQ-21)
- **REQ-116 — Bật tự khởi động:** WHEN Người chụp bật công tắc `Khởi động cùng máy`, Ứng dụng shall tự chạy mỗi lần đăng nhập mà không đòi quyền quản trị. (thay REQ-22)
- **REQ-117 — Tắt tự khởi động:** WHEN Người chụp tắt công tắc `Khởi động cùng máy`, Ứng dụng shall ngừng tự chạy lúc đăng nhập. (thay REQ-23)
- **REQ-118 — Khởi động im lặng:** WHEN phiên GNOME chạy Ứng dụng lúc đăng nhập, Ứng dụng shall chạy nền mà không hiện thông báo hay cửa sổ. (thay REQ-04)

## Invariants & Boundaries

- Binding invariants: `INV-4` (nhận diện riêng).
- Must not change: hành vi của story 1 và 2; độ trễ và bộ nhớ khi chờ; bản Windows.
- Tự khởi động chỉ ghi một tệp trong `~/.config/autostart`, không cần quyền quản trị (arch AD-20).
- Cửa sổ Thiết lập chưa xong thì lần chạy lúc đăng nhập chỉ hiện Khay và không gọi portal (arch AD-17).

## Verification

Mọi ca chạy trong máy ảo Ubuntu 26.04 trừ ca "Thật".

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-03 | Mở SnapVN bằng tay; mở lần nữa khi đang chạy | Thông báo `SnapVN đang chạy. Nhấn Ctrl+Alt+Z để chụp.`; vẫn một tiến trình | Ảnh chụp, `pgrep` |
| REQ-06, 10 | Mở menu Khay; chọn `Cài đặt…` hai lần | 3 mục `Chụp ngay`, `Cài đặt…`, `Thoát`; một cửa sổ `Cài đặt SnapVN` được đưa lên trước | Ảnh chụp |
| REQ-113 | Mở Cài đặt; đổi phím trong GNOME khi cửa sổ đang mở | Hiện `Ctrl+Alt+Z`; sau đó hiện phím mới | Ảnh chụp |
| REQ-112 | Bấm `Đổi phím…`, đổi sang `Ctrl+Alt+U` trong GNOME | Cài đặt của GNOME mở ở trang SnapVN; phím mới chụp được ngay, phím cũ không | Máy ảo |
| REQ-112, xoá phím | Bấm `Remove All Shortcuts`, rồi bấm nút đặt phím | Cửa sổ ghi chưa có phím; GNOME mở hộp hỏi phím; đặt xong chụp được | Máy ảo |
| REQ-115 | Mở Cài đặt lần đầu | Công tắc `Khởi động cùng máy` tắt | Ảnh chụp |
| REQ-116, 117 | Bật rồi tắt công tắc | Tệp autostart được ghi rồi bị xoá; không hỏi mật khẩu | `ls`, đọc tệp |
| REQ-116, GNOME | Bật công tắc Autostart trong Cài đặt của GNOME, mở Cài đặt SnapVN | Công tắc của SnapVN hiện bật; tắt ở SnapVN thì GNOME cũng tắt | Máy ảo |
| REQ-114, 118 | Bật công tắc, đăng xuất, đăng nhập | SnapVN tự chạy, không thông báo, không cửa sổ, không hộp hỏi; phím chụp được | Máy ảo |
| REQ-118, công tắc GNOME | Bật bằng công tắc của GNOME, đăng xuất, đăng nhập | Cũng im lặng | Máy ảo |
| REQ-117 | Tắt công tắc, đăng xuất, đăng nhập | SnapVN không tự chạy | `pgrep` |
| REQ-118, chưa thiết lập | Autostart khi chưa xong Thiết lập | Chỉ có biểu tượng Khay | Ảnh chụp |
| Hồi quy | Chụp, Copy, Lưu, ESC | Như story 1 và 2 | Bài thử cũ |
| Thật (REQ-114, 116, 118) | Trên máy thật: bật công tắc, đăng xuất, đăng nhập | Như hai dòng tự khởi động ở trên | Chủ dự án |

Verify: Đổi phím qua hộp của GNOME và chụp được ngay; bật công tắc, đăng xuất rồi đăng nhập, phím vẫn chụp được và không có hộp thoại nào; tắt công tắc thì lần sau không tự chạy.

## References

- parent — _bmad-output/epic-snapvn-linux/epic-snapvn-linux.md, section Requirements
- architecture — _bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md (AD-15, AD-17, AD-18, AD-20)
- research — _bmad-output/research-snapvn-linux/research-snapvn-linux.md
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#key-flows
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#component-patterns

## Notes

- Đã thử trong máy ảo ngày 2026-12-22: portal phím tắt của Ubuntu 26.04 là bản 1, không gọi được `ConfigureShortcuts`. Nghiên cứu ghi là có, nhưng chưa thử.
- Đã thử: đổi phím trong trang SnapVN của Cài đặt GNOME thì ứng dụng đang chạy nhận phím mới ngay. Không mở thẳng được hộp phím tắt, phải bấm thêm `Global Shortcuts`.
- Đã thử: công tắc Autostart của GNOME ghi cùng tên tệp trong `~/.config/autostart`, không có cờ `--autostart`.
- Decision: 2026-12-22 — Nút `Đổi phím…` mở trang SnapVN trong Cài đặt GNOME, cửa sổ Cài đặt ghi thêm cách đi tiếp. Đây là cách đạt REQ-112.
- Decision: 2026-12-22 — Công tắc có hiệu lực ngay khi bấm; cửa sổ chỉ có nút `Đóng`, không có `Lưu`.
- Decision: 2026-12-22 — Mục `Chụp ngay` trên Khay ghi kèm Phím chụp, như bản Windows.
