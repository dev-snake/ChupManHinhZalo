---
id: 3
type: story
title: "Sống cùng Windows"
parent: epic-chup-man-hinh
covers: [REQ-03, REQ-04, REQ-06, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-18, REQ-21, REQ-22, REQ-23]
invariants: [INV-4]
context: [_bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md]
after: [1]
refined: true
hitl: true
risk: low
---

# Sống cùng Windows

## Description

Người chụp đổi Phím chụp trong cửa sổ Cài đặt, bật khởi động cùng Windows, và SnapVN tự chạy im lặng sau khi đăng nhập.

## Requirements

- **REQ-03 — Báo phím khi mở bằng tay:** WHEN Người chụp mở Ứng dụng bằng tay, Ứng dụng shall hiện thông báo nêu Phím chụp hiện tại. [ASSUMPTION: đề xuất]
- **REQ-04 — Khởi động im lặng:** WHEN Windows chạy Ứng dụng lúc đăng nhập, Ứng dụng shall chạy nền mà không hiện thông báo hay cửa sổ.
- **REQ-06 — Menu Khay:** WHEN Người chụp mở menu của biểu tượng Khay, Ứng dụng shall hiện ba mục `Chụp ngay`, `Cài đặt` và `Thoát`.
- **REQ-10 — Mở Cài đặt:** WHEN Người chụp chọn `Cài đặt` trên Khay, Ứng dụng shall mở Cửa sổ Cài đặt.
- **REQ-11 — Ô đặt Phím chụp:** Ứng dụng shall hiện trong Cửa sổ Cài đặt các ô tick Ctrl, Alt, Shift và một ô nhập một phím để đặt Phím chụp.
- **REQ-12 — Phím mới có hiệu lực ngay:** WHEN Người chụp lưu một Phím chụp hợp lệ, Ứng dụng shall dùng Phím chụp mới ngay, không cần khởi động lại. [ASSUMPTION: đề xuất]
- **REQ-13 — Phải có Ctrl hoặc Alt:** IF tổ hợp phím không có Ctrl hoặc Alt, THEN Ứng dụng shall từ chối tổ hợp đó. [ASSUMPTION: đề xuất]
- **REQ-14 — Từ chối phím bị chiếm:** IF Windows không đăng ký được tổ hợp mới vì ứng dụng khác đang dùng, THEN Ứng dụng shall từ chối tổ hợp đó.
- **REQ-15 — Giữ phím cũ:** WHEN Ứng dụng từ chối một tổ hợp phím, Ứng dụng shall giữ Phím chụp cũ.
- **REQ-16 — Nêu lý do từ chối:** WHEN Ứng dụng từ chối một tổ hợp phím, Ứng dụng shall nêu lý do trong Cửa sổ Cài đặt.
- **REQ-18 — Nhớ cài đặt:** Ứng dụng shall giữ Phím chụp và công tắc `Khởi động cùng Windows` qua các lần chạy.
- **REQ-21 — Công tắc khởi động cùng Windows:** Ứng dụng shall hiện trong Cửa sổ Cài đặt công tắc `Khởi động cùng Windows`, mặc định tắt. [ASSUMPTION: mặc định tắt là đề xuất]
- **REQ-22 — Bật khởi động:** WHEN Người chụp bật công tắc `Khởi động cùng Windows`, Ứng dụng shall tự chạy mỗi lần đăng nhập mà không đòi quyền quản trị.
- **REQ-23 — Tắt khởi động:** WHEN Người chụp tắt công tắc `Khởi động cùng Windows`, Ứng dụng shall ngừng tự chạy lúc đăng nhập.

## Invariants & Boundaries

- Binding invariants: `INV-4` (tên SnapVN, icon riêng trên Khay và cửa sổ Cài đặt).
- Must not change: hành vi của story 1 và 2; độ trễ ≤ 300 ms; bộ nhớ khi chờ ≤ 100 MB.
- Khởi động cùng Windows chỉ ghi `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, không cần quyền quản trị (arch AD-9).
- Chuỗi giao diện theo [EXPERIENCE.md#state-patterns](../ux-epic-snapvn/EXPERIENCE.md#state-patterns) và [EXPERIENCE.md#component-patterns](../ux-epic-snapvn/EXPERIENCE.md#component-patterns).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-03 | Mở `snapvn.exe` bằng tay | Thông báo "SnapVN đang chạy. Nhấn <Phím chụp> để chụp." | Thủ công |
| REQ-04 | Chạy `snapvn.exe --autostart` | Không có thông báo hay cửa sổ | Thủ công |
| REQ-06, 10 | Bấm phải Khay → `Cài đặt…` | Menu có 3 mục; cửa sổ "Cài đặt SnapVN" mở; mở lần nữa thì chỉ đưa cửa sổ cũ lên trước | Thủ công |
| REQ-11, 21 | Mở Cài đặt lần đầu | Ô tick Ctrl, Alt, Shift cùng một ô một ký tự đang là Ctrl+Alt+Z; công tắc tắt | Ảnh thô |
| REQ-12, 18 | Đổi sang Ctrl+Alt+X, Lưu | Ctrl+Alt+X chụp được ngay; Ctrl+Alt+Z không còn chụp; `config.toml` ghi `Ctrl+Alt+X`; chạy lại vẫn là Ctrl+Alt+X | Script `ui.ps1` |
| REQ-13, 15, 16 | Bỏ tick Ctrl và Alt, Lưu | Dòng đỏ "Phím chụp phải có Ctrl hoặc Alt. Phím cũ vẫn dùng."; phím cũ vẫn chụp | Ảnh thô |
| REQ-14, 15, 16 | Một tiến trình khác giữ Ctrl+Alt+Q, đổi sang Ctrl+Alt+Q | Dòng đỏ "Ctrl+Alt+Q đang được ứng dụng khác dùng. Phím cũ vẫn dùng." | `holdkey.ps1` |
| REQ-22 | Bật công tắc, Lưu | Có giá trị `SnapVN` trong HKCU Run = `"<exe>" --autostart`; đăng xuất rồi đăng nhập thì SnapVN tự chạy im lặng | `reg query`; người thật đăng nhập lại |
| REQ-23 | Tắt công tắc, Lưu | Giá trị `SnapVN` bị xoá | `reg query` |

Verify: Đổi Phím chụp sang Ctrl+Alt+X và bật khởi động cùng Windows; đăng xuất rồi đăng nhập lại; SnapVN tự chạy không có thông báo, Ctrl+Alt+X chụp được; tắt công tắc thì lần đăng nhập sau không tự chạy.

## References

- parent — _bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md#key-flows
- architecture — _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md (AD-9)

## Notes

- Người thật đăng xuất rồi đăng nhập lại Windows để kiểm khởi động cùng Windows.

## Notes

- Decision: 2026-12-20 — Cài đặt là cửa sổ nhỏ riêng, mở từ menu Khay (UX đã duyệt).
- Assumption: Khi chạy với `--autostart` mà Phím chụp bị chiếm, vẫn hiện thông báo lỗi (REQ-19 thắng REQ-04 ở nhánh lỗi).
- Assumption: Ô phím chỉ nhận một chữ cái A–Z hoặc chữ số 0–9.
- Decision: 2026-12-21 — Chủ dự án tự kiểm: bật khởi động cùng Windows, đăng xuất rồi đăng nhập thì SnapVN tự chạy im lặng.
