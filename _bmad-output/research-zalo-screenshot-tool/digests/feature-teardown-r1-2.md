# Digest: feature-teardown, round 1, batch 2 (lớp phủ chụp)

- Nguồn: quan sát trực tiếp lớp phủ chụp của Zalo PC 26.11.12, chế độ "KHÔNG kèm cửa sổ Zalo" (phím tắt Ctrl+Alt+A), màn hình 2560 px ngang, 100 đơn vị toạ độ trong ảnh chụp = 123 điểm CSS.
- Ngày quan sát: 2026-12-18. Mọi mục là đọc thẳng từ ảnh chụp màn hình và tooltip, không suy từ trí nhớ.
- Quy tắc: nền chụp là hình nền desktop, không có hội thoại nào trong ảnh; không bấm Gửi, Chia sẻ, Gửi vào My Documents, Copy hay Enter; hộp thoại Lưu đã bị Cancel; thoát bằng ESC.

## Claims

| # | claim | confidence | class |
|---|---|---|---|
| 8 | Bấm phím tắt (chế độ không kèm cửa sổ Zalo) làm cửa sổ chính Zalo ẩn đi, màn hình bị đóng băng thành ảnh tĩnh phủ một lớp tối trong mờ, quanh mép màn hình có viền màu nâu cam dày khoảng 3 px | high | behavior |
| 9 | Ngay lúc bắt đầu, giữa mép trên màn hình có hộp gợi ý nền xám tối trong mờ, chữ trắng, gồm: "- Nhấn và kéo chuột để chọn vùng màn hình cần chụp", "- Giữ Shift và di chuột để di chuyển hình", "Mẹo: Bấm Alt+A để về mũi tên" (chữ nghiêng) và dòng lớn ở giữa "Nhấn ESC để thoát"; hộp này biến mất sau vài giây | high (nội dung), medium (thời gian ẩn, chưa đo) | behavior |
| 10 | Kéo chuột chọn vùng: vùng chọn sáng bình thường, phần còn lại vẫn tối; viền vùng chọn là nét đứt mảnh màu xanh dương, có các chấm tròn xanh nhỏ làm tay nắm ở 4 góc và ở giữa các cạnh | medium (đọc từ ảnh phóng to) | behavior |
| 11 | Sau khi chọn xong không thấy nhãn kích thước kiểu "rộng x cao" nào cạnh vùng chọn; chưa quan sát được lúc đang kéo | low (chỉ là chưa thấy) | behavior |
| 12 | Bảng công cụ dọc xuất hiện sát bên phải vùng chọn, căn đáy với đáy vùng chọn, nền xám than bo góc, cách vùng chọn khoảng 4 đơn vị toạ độ; từ trên xuống: OCR (có chấm đỏ "mới" và bong bóng xanh "Chọn và sao chép văn bản dễ dàng" kèm nút ×), Chú thích Alt+T (chữ T), Vẽ Alt+D (bút), Vẽ hình (có mũi tên nhỏ ở góc dưới phải), Làm mờ Alt+B (lưới chấm), Chọn màu và nét vẽ (chấm tròn đỏ trong vòng trắng, có mũi tên nhỏ), Undo Ctrl+Z (mũi tên cong) | high | behavior |
| 13 | Công cụ đang chọn hiển thị nền đen và biểu tượng chuyển sang màu xanh dương; ngay sau khi chọn vùng, công cụ Vẽ (bút) là công cụ đang chọn | high | behavior |
| 14 | "Vẽ hình" mở khay ngang nền trắng bên phải bảng công cụ với 4 hình theo thứ tự: hình chữ nhật, mũi tên, hình elip, đường thẳng; biểu tượng của nút đổi theo hình vừa chọn (sau khi chọn mũi tên, nút hiện mũi tên) | high | behavior |
| 15 | "Chọn màu, nét vẽ" mở khay trắng gồm 4 ô màu tròn theo thứ tự đỏ (đang chọn), xanh lá, xanh dương, đen, và dưới đó thanh trượt cỡ nét chạy từ chấm nhỏ tới vòng tròn xám lớn | high | behavior |
| 16 | Màu mặc định là đỏ thuần; nét vẽ mặc định mảnh, khoảng 2 đến 3 px; hình chữ nhật rỗng, góc vuông; mũi tên có đầu tam giác đặc; bút vẽ tự do theo đường chuột | high | behavior |
| 17 | Công cụ Làm mờ tạo hiệu ứng khảm ô vuông (pixelate) phủ đúng vùng kéo, khối khoảng 8 px CSS; biểu tượng của nó là lưới chấm, tooltip ghi "Làm mờ" | high (khảm ô), medium (cỡ khối, ước lượng bằng mắt) | behavior |
| 18 | Công cụ Chú thích (chữ): bấm vào vùng chọn tạo ô nhập có viền mảnh trắng và con trỏ xanh; chữ có màu đang chọn (đỏ), phông sans thường, cao khoảng 30 px CSS; sau khi chốt, chữ có nền hộp trắng trong mờ phía sau | high | behavior |
| 19 | Thanh hành động ngang nằm ngay dưới vùng chọn, căn phải theo cạnh phải vùng chọn, nền xám than bo góc; từ trái sang: ✕ "Thoát (ESC)", mũi tên cong "Chia sẻ", biểu tượng file có mũi tên "Gửi vào My Documents", đĩa mềm "Lưu (Ctrl+S)", hai tờ giấy "Copy (Ctrl+C)", dấu ✓ xanh lá "Gửi vào cửa sổ chat (Enter)" | high | behavior |
| 20 | Alt+A đưa về con trỏ mũi tên (chế độ chọn), theo dòng mẹo trong hộp gợi ý | medium (chỉ đọc từ gợi ý, chưa thử) | behavior |
| 21 | Ctrl+S mở hộp thoại Save as của Windows: thư mục mặc định Documents, tên file mặc định `screenshot_<số giây Unix>` (ví dụ `screenshot_1797603498`), kiểu file "PNG image (*.png)"; bấm Cancel thì quay lại lớp phủ, mọi chú thích còn nguyên | high | behavior |
| 22 | ESC thoát ngay, không hỏi xác nhận kể cả khi đã có chú thích; cửa sổ chính Zalo hiện lại | high | behavior |

## Chưa quan sát

- Chế độ "kèm với cửa sổ Zalo" (Ctrl+Alt+S): bỏ qua vì sẽ chụp cả danh sách hội thoại của bạn.
- Nhãn kích thước và kính lúp lúc đang kéo, tự bắt cửa sổ khi rê chuột, đổi cỡ và di chuyển vùng chọn, Shift giữ-và-di chuyển, Undo, vị trí bảng công cụ khi vùng chọn sát mép, nhiều màn hình, DPI khác 100 phần trăm.
- Số đo pixel chính xác của bảng công cụ, màu hex, phông chữ gốc: chưa có ảnh thô để đo; cần lấy từ ảnh lưu hoặc ảnh chụp gốc.
- Hành vi của ba nút Chia sẻ, Gửi vào My Documents, Gửi vào cửa sổ chat, Copy và OCR: không thử vì sẽ gửi hoặc thay đổi dữ liệu của bạn.

## Ghi chú vận hành

- Lần chạy đầu của phiên bị ngắt giữa chừng khiến ZaloCap không phản hồi các lần bấm sau; thoát Zalo (do mình mở) rồi mở lại thì chạy bình thường. Đây là hạn chế của cách thao tác, không phải kết luận về Zalo.
- Mình đã đổi chế độ mặc định của nút chụp sang "KHÔNG kèm cửa sổ Zalo" lúc thử menu; cần trả về "kèm với cửa sổ Zalo" như ban đầu.
