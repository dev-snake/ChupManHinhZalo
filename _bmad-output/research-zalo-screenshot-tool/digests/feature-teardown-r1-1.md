# Digest: feature-teardown, round 1, batch 1 (quan sát trực tiếp)

- Nguồn: quan sát trực tiếp Zalo PC bản 26.11.12 đã cài trên máy người dùng (Windows 11, màn hình 2560 px ngang), thao tác bằng computer-use.
- Ngày quan sát: 2026-12-18. Mọi mục dưới đây là đọc thẳng từ giao diện, không suy từ bộ nhớ huấn luyện.
- Quy tắc: không mở nội dung hội thoại, không bấm Gửi, không ghi lại tên hay nội dung chat.

## Claims

| # | claim | source | publisher | pub_date | accessed | confidence | class |
|---|---|---|---|---|---|---|---|
| 1 | Thanh công cụ ô soạn tin của một hội thoại có nút chụp màn hình kèm mũi tên thả xuống; thứ tự các nút từ trái sang: sticker, ảnh, đính kèm, danh thiếp, chụp màn hình (+ mũi tên), định dạng chữ, tin nhắn nhanh, thẻ, "..." | quan sát trực tiếp, cửa sổ chính Zalo | Zalo (VNG), UI bản 26.11.12 | 2026-12-18 | 2026-12-18 | high | behavior |
| 2 | Mũi tên thả xuống của nút chụp có 2 chế độ: "Chụp kèm với cửa sổ Zalo (Alt + Ctrl + S)" và "Chụp KHÔNG kèm cửa sổ Zalo (Ctrl + Alt + A)"; chế độ đang chọn có dấu tick (mặc định lúc quan sát: "kèm với cửa sổ Zalo") | quan sát trực tiếp | Zalo (VNG), UI bản 26.11.12 | 2026-12-18 | 2026-12-18 | high | behavior |
| 3 | Biểu tượng nút chụp phụ thuộc chế độ: ô nét đứt có chữ "Z" bên trong khi chọn "kèm cửa sổ Zalo"; ô nét đứt trơn khi chọn "KHÔNG kèm" | quan sát trực tiếp (biểu tượng đổi sau khi chọn mục 2) | Zalo (VNG), UI bản 26.11.12 | 2026-12-18 | 2026-12-18 | high | behavior |
| 4 | ~~Chọn một mục trong menu thả xuống chỉ đổi chế độ mặc định của nút, không tự bật chụp ngay~~ BỊ BÁC (overturned): chọn mục vừa đặt chế độ vừa bật chụp ngay, xem digest r1-3 | quan sát trực tiếp | Zalo (VNG), UI bản 26.11.12 | 2026-12-18 | 2026-12-18 | medium (một lần thử) | behavior |
| 5 | Cài đặt, tab "Tiện ích", mục "Phím tắt chụp màn hình" cho tuỳ biến cả 2 phím tắt: mỗi phím tắt gồm 3 ô tick Ctrl / Alt / Shift cộng một ô nhập một phím; mặc định đọc được là Ctrl+Alt+S (kèm cửa sổ Zalo) và Ctrl+Alt+A (không kèm) | quan sát trực tiếp | Zalo (VNG), UI bản 26.11.12 | 2026-12-18 | 2026-12-18 | high | behavior |
| 6 | Việc chụp do một tiến trình riêng `ZaloCap.exe` đảm nhiệm, nằm ở `Zalo-26.11.12\plugins\capture\`, được tiến trình Zalo chính khởi chạy cùng lúc Zalo mở (tiến trình cha là Zalo chính), tham số dòng lệnh gồm một chuỗi định danh và đường dẫn thư mục dữ liệu của Zalo; nó giữ 2 cửa sổ cấp cao tên "ZaloCap" ở trạng thái thu nhỏ khi chưa chụp | quan sát trực tiếp (danh sách tiến trình và cửa sổ) | Zalo (VNG), bản cài 26.11.12 | 2026-12-18 | 2026-12-18 | high | architecture |
| 7 | Khi bấm phím tắt "KHÔNG kèm cửa sổ Zalo" lần đầu, cửa sổ chính của Zalo tự ẩn đi và ZaloCap hiện một cửa sổ (đã bị che khỏi ảnh chụp công cụ vì chưa cấp quyền); lớp phủ biến mất khi một hộp thoại cấp quyền giành focus | quan sát trực tiếp, suy luận từ danh sách cửa sổ bị ẩn | Zalo (VNG), UI bản 26.11.12 | 2026-12-18 | 2026-12-18 | low (suy luận, chưa thấy lớp phủ tận mắt) | behavior |

## Chưa tìm thấy / không xác định được trong vòng này

- Chưa nhìn được lớp phủ chụp: sau lần chạy đầu bị ngắt, các lần bấm phím tắt hoặc nút chụp tiếp theo không tạo cửa sổ lớp phủ nào (theo dõi cửa sổ của ZaloCap không thấy thay đổi). Nguyên nhân chưa rõ: có thể phiên chụp đầu bị kẹt do bị ngắt giữa chừng, hoặc do môi trường thao tác. Đây là hạn chế của phép quan sát, không phải kết luận về Zalo.
- Chưa xác định ZaloCap có chạy độc lập khi không có Zalo chính hay không.
- Chưa có số đo pixel, màu, kích thước thanh công cụ, danh sách công cụ chú thích, hành vi lúc kéo chọn.

## Leads

- Chạy lại sạch: thoát Zalo (do mình mở), mở lại, bấm phím tắt một lần rồi chụp ngay, không để hộp thoại giành focus.
- Đọc release notes để biết các thay đổi của công cụ chụp theo phiên bản.
