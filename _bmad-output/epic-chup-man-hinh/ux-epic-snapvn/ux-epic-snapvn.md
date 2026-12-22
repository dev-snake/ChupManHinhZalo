---
title: "SnapVN — UX epic chụp màn hình"
template: ux-epic
label: "Epic UX Design"
version: 1.1.0
status: final
created: "2026-12-20"
updated: "2026-12-20"
sources:
  - ../prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r2-1.md
  - ../../research-zalo-screenshot-tool/okr1-checklist.md
---
# SnapVN — UX epic chụp màn hình

## Table of Contents

- [Context and inherited system](#context-and-inherited-system) — nguồn, không có DESIGN.md cha
- [Screens and IA](#screens-and-ia) — Khay, Cài đặt, Lớp phủ
- [Flows and journeys](#flows-and-journeys) — UJ-1 đến UJ-3
- [States and edge cases](#states-and-edge-cases) — lỗi phím, clipboard, ghi tệp
- [Component and visual deltas](#component-and-visual-deltas) — Thanh hành động 4 ô, icon Khay
- [Microcopy and accessibility](#microcopy-and-accessibility) — chuỗi thông báo
- [Mockups and visual references](#mockups-and-visual-references) — mockup HTML
- [System impact and deferred](#system-impact-and-deferred) — thay đổi REQ-47
- [Open questions](#open-questions)

## Context and inherited system

Epic [epic-chup-man-hinh](../epic-chup-man-hinh.md), [PRD epic](../prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md). Không có `ux-system` hay `DESIGN.md` cha. Giao diện Lớp phủ lấy theo [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md), và danh sách này đóng vai trò hợp đồng token. Vì vậy run này không có `DESIGN.md` riêng. Chi tiết nằm trong [EXPERIENCE.md](EXPERIENCE.md).

## Screens and IA

Có sáu bề mặt: biểu tượng Khay, menu Khay, cửa sổ Cài đặt, thông báo, Lớp phủ, hộp thoại Lưu. Xem [EXPERIENCE.md#surfaces](EXPERIENCE.md#surfaces). Bấm trái biểu tượng Khay là chụp ngay (chủ dự án chốt 2026-12-20).

## Flows and journeys

UJ-1 (chụp rồi Copy), UJ-2 (chú thích rồi Lưu), UJ-3 (Cài đặt) nằm ở [EXPERIENCE.md#key-flows](EXPERIENCE.md#key-flows). UJ-4 là nghiệm thu, không có giao diện riêng.

## States and edge cases

Xem [EXPERIENCE.md#state-patterns](EXPERIENCE.md#state-patterns). Mọi lỗi đều giữ Lớp phủ mở, trừ trường hợp không chụp được màn hình. Không có trạng thái rỗng, đang tải hay ngoại tuyến vì ứng dụng chạy cục bộ.

## Component and visual deltas

Thanh hành động có 4 ô: ✕ · Lưu · Copy · ✓. ✓ và Enter đều là Copy rồi thoát. Bảng công cụ có 6 ô, bỏ OCR. Icon Khay là khung chụp nét mỏng có dấu + ở góc trên phải, một màu. Cửa sổ Cài đặt là cửa sổ riêng. Xem [EXPERIENCE.md#component-patterns](EXPERIENCE.md#component-patterns).

## Microcopy and accessibility

Tooltip giữ nguyên chữ của Zalo. Riêng ✓ đổi thành `Copy và thoát (Enter)`. Thông báo ngắn, nói việc cần làm tiếp, ví dụ: "Ctrl+Alt+Z đang bị ứng dụng khác dùng. Bấm biểu tượng SnapVN ở Khay để chụp, hoặc đổi phím trong Cài đặt." Không viết kiểu "Lỗi đăng ký hotkey (0x581)". Tiêu chuẩn tiếp cận chính thức (WCAG) không áp dụng (chưa yêu cầu). Cửa sổ Cài đặt dùng điều khiển chuẩn của Windows nên đi được bằng Tab.

## Mockups and visual references

- [mockups/snapvn-prototype.html](mockups/snapvn-prototype.html): Khay, menu, Cài đặt, Lớp phủ đầy đủ công cụ, Copy và Lưu.
- Ảnh chuẩn Zalo: `../../research-zalo-screenshot-tool/imports/obs-r2/`.

## System impact and deferred

- **PRD REQ-47** cần đổi từ ba nút thành bốn nút (thêm ✓ = Copy rồi thoát). Gửi John hoặc Sofia.
- Hoãn: OCR (OQ-8), nhiều màn hình (OQ-7).

## Open questions

| # | Câu hỏi | Ai quyết | Cần trước |
|---|---|---|---|
| UX-1 | Icon Khay khung chụp nét mỏng có dấu +, một màu | Chủ dự án yêu cầu 2026-12-22, thay khung ngắm #0F7B6C | — |
| UX-2 | Thông báo khi mở bản thứ hai | Đã duyệt 2026-12-20: có thông báo | — |
