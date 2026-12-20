---
id: 4
type: story
title: "Đối chiếu cạnh Zalo"
parent: epic-chup-man-hinh
covers: [REQ-87]
okrs: [OKR-1]
invariants: [INV-2]
context: [_bmad-output/research-zalo-screenshot-tool/okr1-checklist.md]
after: [2, 3]
refined: true
hitl: true
risk: medium
---

# Đối chiếu cạnh Zalo

## Description

Chủ dự án duyệt danh sách kiểm OKR-1 cạnh Zalo PC 26.12.10 và sửa đến khi đạt Excellent.

## Requirements

- **REQ-87 (OKR-1) — Độ giống Zalo:** WHEN Người chụp duyệt danh sách kiểm cạnh Zalo PC 26.12.10, Ứng dụng shall khớp mọi mục đã quan sát, lệch tối đa 1 px.

## Invariants & Boundaries

- Binding invariants: `INV-2` (không dùng tài sản của Zalo: icon vẽ lại, nên chỉ đo cỡ và vị trí của icon).
- Must not change: các mục đã chốt "Khác theo thiết kế" (bỏ OCR và ba nút gắn với Zalo, nút ✓, tên, Phím chụp).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| REQ-87 (OKR-1) | Danh sách kiểm A–E cạnh Zalo 26.12.10, cùng máy | Mọi mục khớp, lệch ≤ 1 px | [okr1-results.md](okr1-results.md) |
| REQ-88, REQ-89 | Bản dựng cuối | ≤ 100 MB, ≤ 300 ms | Mục F của okr1-results.md |

Verify: Chủ dự án đọc okr1-results.md, đặt SnapVN cạnh Zalo thử vài thao tác, rồi duyệt.

## References

- parent — _bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md
- research — _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md

## Notes

- Decision: 2026-12-21 — Đo bằng ảnh thô và script; kết quả ở [okr1-results.md](okr1-results.md). Chỉnh cỡ chữ Chú thích 48 px, lề 5 px, dịch xuống 2 px, nền #F3F3C3 để khớp Zalo.
- Decision: 2026-12-21 — Chủ dự án duyệt kết quả đối chiếu OKR-1 (okr1-results.md).
