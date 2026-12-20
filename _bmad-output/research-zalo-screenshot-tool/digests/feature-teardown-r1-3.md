# Digest: feature-teardown, round 1, batch 3 (đính chính và bổ sung quan sát trực tiếp)

- Nguồn: quan sát trực tiếp Zalo PC 26.11.12 trên máy người dùng, 2026-12-18, sau khi khởi động lại Zalo và ZaloCap cho sạch.
- Quy tắc giữ nguyên: không mở nội dung hội thoại, không gửi, không lưu file (hộp thoại Lưu đã Cancel; đã kiểm thư mục Documents không có file nào mới), thoát lớp phủ bằng ESC.
- Bản này đã được đối chiếu lại với bản ghi gốc của phiên (2026-12-18) và các chi tiết không có chứng cứ gốc đã bị gỡ; xem mục "Đã gỡ".

## Đính chính

- Claim 4 (batch 1) **bị bác (overturned)**: khi ZaloCap chạy bình thường, chọn một mục trong menu thả xuống của nút chụp vừa đặt chế độ mặc định vừa bật chụp ngay (quan sát: chọn "Chụp kèm với cửa sổ Zalo" lập tức hiện lớp phủ có cả cửa sổ Zalo). Lần thử trước không thấy phản ứng vì ZaloCap đang bị kẹt sau phiên bị ngắt.

## Claims bổ sung

| # | claim | confidence | class |
|---|---|---|---|
| 23 | Lúc đang kéo chọn vùng có kính lúp đi theo con trỏ: hiện toạ độ con trỏ theo điểm ảnh vật lý của màn hình dạng "(x,y)" (đã thấy "(1143,867)") và ô phóng đại điểm ảnh có chữ thập xanh; không thấy nhãn "rộng x cao" nào | medium (hình dạng chi tiết của kính lúp chưa mô tả được) | behavior |
| 24 | Dòng "Mẹo" trong hộp gợi ý đổi giữa các lần bật: lần đầu "Bấm Alt+A để về mũi tên", lần sau "Bấm Alt+T để ghi chú" (mẹo xoay vòng) | medium (2 lần quan sát) | behavior |
| 25 | Khi vùng chọn sát mép dưới phải màn hình, bảng công cụ dọc chuyển sang bên TRÁI vùng chọn (vẫn căn đáy), thanh hành động vẫn nằm dưới vùng chọn, căn phải (nó đè lên thanh taskbar); cả 8 tay nắm hiện đủ | high | behavior |
| 26 | Chế độ "kèm với cửa sổ Zalo": ảnh đóng băng gồm cả cửa sổ Zalo; chế độ "KHÔNG kèm": cửa sổ Zalo ẩn đi trong lúc chụp và hiện lại ngay khi thoát | high | behavior |
| 27 | Lúc mình bắt đầu không có tiến trình Zalo nào đang chạy; Zalo do mình mở và sau đó do mình thoát | high | config |
| 28 | 5 giây sau khi mở Zalo, lệnh tasklist lọc theo "zalo" và cắt ở 8 dòng trả đúng 8 dòng Zalo.exe (nên có thể còn nhiều hơn); tổng cột bộ nhớ của 8 dòng đó là 1,056,820 K, khoảng 1.0 GB. Số đo một lần, lúc khởi động | high (số đo), low (làm đại diện cho trạng thái chạy yên; số tiến trình chỉ là cận dưới) | performance |
| 29 | Trong 6 nút của thanh hành động có 3 nút gắn với Zalo: "Chia sẻ", "Gửi vào My Documents", "Gửi vào cửa sổ chat (Enter)"; Enter mặc định là gửi vào cửa sổ chat | high (nhãn), medium (hành vi vì không bấm thử) | behavior |
| 30 | Ước lượng bằng mắt: mỗi ô công cụ trong bảng dọc cỡ 45 px CSS; khoảng hở giữa vùng chọn và bảng công cụ cỡ 4 đơn vị toạ độ (khoảng 5 px CSS). Cần ảnh thô để đo chính xác | low | measurement |

## Đã gỡ sau khi đối chiếu bản ghi gốc

- Bản nháp có một claim nói tuỳ chọn "Khởi động Zalo khi mở máy" trong Cài đặt chung đang bật. Bản ghi gốc không có quan sát nào như vậy (cụm từ chỉ xuất hiện lần đầu khi mình viết bản nháp), và có thể bị lẫn với bài web nói về "Khởi động cùng máy tính". Đã gỡ khỏi digest, báo cáo và sổ chứng cứ.
- Bản nháp claim 23 thêm chi tiết "thanh nhãn tối có biểu tượng kính lúp" và "chữ thập chia làm 4 phần": không có trong ghi chép gốc, đã gỡ.
- Bản nháp claim 28 nói "8 tiến trình" như số chính xác; thực ra đầu ra bị cắt ở 8 dòng bởi `head -8`, nên 8 là cận dưới.
- Bản nháp claim 30 nói thanh hành động có 6 ô cách đều cỡ 45 px: ghi chép gốc chỉ có cỡ ô công cụ, đã gỡ phần còn lại.

## Chưa quan sát được

- Đổi cỡ và di chuyển vùng chọn bằng tay nắm, Shift giữ-và-di chuyển, Alt+A, Undo, tự bắt cửa sổ khi rê chuột, nhiều màn hình, DPI khác 150 phần trăm.
- Hành vi sau khi bấm Copy (có đóng lớp phủ không) và Lưu xong: cố ý không bấm.
- Ba nút gắn với Zalo, Copy và OCR: không bấm.
