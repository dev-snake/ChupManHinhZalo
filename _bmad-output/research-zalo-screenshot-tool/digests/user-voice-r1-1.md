# Digest: user-voice, round 1

- Mục đích: người dùng khen/chê gì ở công cụ chụp của Zalo và ở việc phải chạy Zalo. Truy cập 2026-12-18.
- Kết quả chung: **dữ liệu công khai mỏng**. Không tìm thấy nguồn nào người dùng phàn nàn riêng về việc phải mở Zalo để chụp; bằng chứng duy nhất liên quan là bài nói Zalo chạy nền tốn RAM.

## Claims

| # | claim | source | publisher | pub_date | accessed | confidence | class |
|---|---|---|---|---|---|---|---|
| U1 | Bài hướng dẫn giải phóng dung lượng nói Zalo PC thường chạy nền để nhận thông báo tin nhắn nên tiêu tốn khá nhiều RAM, có thể gây giật trên máy cấu hình thấp hoặc đa nhiệm; không có số liệu; chủ đề chính của bài là ổ đĩa | https://dienmaycholon.com/kinh-nghiem-mua-sam/zalo-pc-bi-day-dung-luong | Điện Máy Chợ Lớn | 2026-05-13 | 2026-12-18 | low (bài thứ cấp, không số liệu) | performance |
| U2 | Bài mẹo Zalo năm 2021 khuyên bật "Khởi động cùng máy tính" để Zalo tự mở khi bật máy và không lỡ tin nhắn; không nhắc khay hệ thống | https://www.dienmayxanh.com/kinh-nghiem-hay/nhung-thu-thuat-cuc-hay-tren-zalo-co-the-ban-chua-1317647 | Điện Máy Xanh, cập nhật 2021-01-18 | 2021-01 | 2026-12-18 | medium (thứ cấp, đã cũ) | config |
| U3 | Quan sát trực tiếp: lúc mình bắt đầu không có tiến trình Zalo nào chạy; 5 giây sau khi mở, ít nhất 8 tiến trình Zalo.exe (đầu ra tasklist bị cắt ở 8 dòng) có tổng khoảng 1.0 GB bộ nhớ làm việc | quan sát trực tiếp (claim 28) | Zalo (VNG), máy người dùng | 2026-12-18 | 2026-12-18 | low to medium (đo một lần lúc khởi động) | performance |

## Không đọc được

- Chủ đề diễn đàn Tinh tế (2021) về Zalo PC nặng máy trả về HTTP 403, không đọc được; không có bằng chứng từ chủ đề này.

## Nhận định

- Điểm đau "phải bật Zalo mới chụp được" không có tiếng nói công khai nào xác nhận trong các nguồn đọc được; mình coi đây là nhu cầu của riêng bạn, đủ làm lý do làm công cụ, không cần chờ bằng chứng số đông.
- Lý do kỹ thuật cho nhu cầu đó có cơ sở: công cụ chụp là tiến trình ZaloCap do Zalo chính khởi chạy (claim 6), nên muốn dùng phím tắt của Zalo thì Zalo phải đang chạy.
