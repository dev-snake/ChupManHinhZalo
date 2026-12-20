# Digest: feature-teardown, round 2 (Deepen), batch 1 (quan sát trực tiếp có ảnh thô)

- Nguồn [22]: quan sát trực tiếp Zalo PC **26.12.10** (`ZaloCap.exe` build 2026-12-03, 5.505.648 byte, ứng dụng Qt5) trên máy người dùng: Windows 11, màn hình 2560x1600, 150% DPI.
- Ngày quan sát: 2026-12-20. Mình điều khiển máy bằng script PowerShell (`imports/obs-r2/ui.ps1`, có bật nhận biết DPI theo từng màn hình, chuột dùng `mouse_event` toạ độ tuyệt đối), chụp màn hình bằng `CopyFromScreen`, đo pixel bằng Pillow (`an4.py`, `px.py`). Độ trễ và thời gian hộp gợi ý đo bằng `GetPixel` (`timing.ps1`, `hint.ps1`).
- Đơn vị: **px vật lý**. Đổi sang px logic thì chia 1,5.
- Ảnh thô nằm ở `imports/obs-r2/`, đánh số theo thứ tự thao tác. Đã xoá các ảnh có danh sách chat hoặc mã QR đăng nhập.
- Quy tắc đã giữ: không mở hội thoại, không bấm Chia sẻ hay Gửi, không nhấn Enter khi chưa gõ chữ. Chỉ lưu tệp vào `imports/obs-r2/`. Có chép vào clipboard (người dùng đã cho phép).

## Claims

| # | claim | source | publisher | pub_date | accessed | confidence | class | ảnh |
|---|---|---|---|---|---|---|---|---|
| 1 | Phải đăng nhập thì phím chụp mới chạy: khi Zalo ở màn hình mã QR, `ZaloCap.exe` đã chạy nhưng Ctrl+Alt+A và Ctrl+Alt+S không mở Lớp phủ | quan sát trực tiếp | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | (đã xoá vì có QR) |
| 2 | Lớp phủ là một cửa sổ ZaloCap 2560x1600. Ảnh đóng băng bị phủ xám khoảng #333333, độ mờ 50%: hồi quy trên từng kênh cho ra = 0,5 x vào + 26. Không có viền màu quanh mép màn hình | đo pixel 03 so với 04 | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 03, 04 |
| 3 | Hộp gợi ý: x 971 đến 1589, y 32 đến 256 (619x225, căn giữa ngang, cách đỉnh 32 px). Nền khoảng #323232, độ mờ khoảng 75%. Chữ trắng, phông giống Segoe UI. Bốn dòng: "- Nhấn và kéo chuột để chọn vùng màn hình cần chụp", "- Giữ Shift và di chuột để di chuyển hình", "Mẹo: …" (nghiêng, nhỏ hơn), "Nhấn ESC để thoát" (lớn, căn giữa) | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 04, 04-hint-crop |
| 4 | Hộp gợi ý ẩn sau khoảng **5,0 giây** (ba lần đo: 4.991, 4.999, 4.991 ms tính từ lúc Lớp phủ tô xong). Hộp ẩn đột ngột, không mờ dần, và hiện lại mỗi lần mở | `hint.ps1` | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 05 |
| 5 | Dòng Mẹo đổi ngẫu nhiên mỗi lần mở. Sau 13 lần mở thấy 5 mẹo: Alt+A vẽ mũi tên, Alt+C vẽ hình tròn, Alt+R vẽ hình chữ nhật, Alt+T ghi chú, Alt+D vẽ | 13 lần mở | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high (nội dung), medium (danh sách có thể chưa đủ) | behavior | 30, 32 |
| 6 | Độ trễ từ lúc nhấn phím tới lúc Lớp phủ tô xong: Ctrl+Alt+S 159 đến 193 ms (trung vị khoảng 172); Ctrl+Alt+A 359 đến 386 ms (trung vị khoảng 370, thêm khoảng 200 ms để ẩn cửa sổ Zalo). Mỗi phím đo 12 lần | `timing.ps1` | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | performance | — |
| 7 | Nhấn phím chụp khi Lớp phủ đang mở thì bị bỏ qua | `timing.ps1` lượt 1 | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | medium | behavior | — |
| 8 | Ctrl+Alt+A ẩn cửa sổ chính của Zalo, ESC đóng Lớp phủ rồi hiện lại cửa sổ đó (thuộc phần đã bỏ khỏi phạm vi) | quan sát | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | (đã xoá vì có chat) |
| 9 | Rê chuột trước khi kéo không tự bắt hay tô sáng cửa sổ. Bấm rồi thả không kéo thì không tạo Vùng chọn | quan sát | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 30, 33 |
| 10 | Khi kéo: Vùng chọn hiện ngay, có viền và 8 Tay nắm. Kính lúp 129x129 px nằm trên bên phải con trỏ (lệch +16 px theo x, đáy cách con trỏ 16 px), phóng khoảng 4 lần, viền và chữ thập giữa màu #0068FF. Ngay trên Kính lúp là nhãn nền #2B2B2B cao 36 px, gồm icon kính lúp và toạ độ con trỏ dạng "(1300,800)" theo px vật lý, chữ trắng. Không có nhãn rộng x cao. Thả chuột thì Kính lúp ẩn | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 34, 34-mag, 38 |
| 11 | Giữ Shift trong lúc kéo, hoặc sau khi đã có Vùng chọn, không làm dời Vùng chọn. Chưa rõ dòng gợi ý "Giữ Shift…" nói tới thao tác nào | quan sát | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | medium | behavior | 26, 35, 36 |
| 12 | Vùng chọn không bị phủ xám. Viền nét đứt dày 2 px, nét 4 px cách 2 px, màu #0068FF. Tay nắm là chấm tròn đường kính 8 px màu #0068FF, tâm nằm trên viền | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 12, 12-handle |
| 13 | Bảng công cụ: nền #222222, rộng 68 px, 7 ô 68x68 (cao 476). Mép trái cách viền phải của Vùng chọn 5 px, đáy bằng đáy Vùng chọn. Ô đang chọn nền #000000, icon #0068FF. Icon thường màu #FFFFFF. Ngay sau khi chọn vùng, bút Vẽ được chọn sẵn. Ô màu là chấm #FF3B30 viền trắng. OCR có chấm đỏ báo mới. Ô Vẽ hình và ô màu có tam giác nhỏ ở góc dưới phải | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 12, 12-crop |
| 14 | Thanh hành động: nền #222222, cao 68 px, 6 ô 68 px (rộng khoảng 410), có đổ bóng. Đỉnh cách viền dưới Vùng chọn 5 px, mép phải bằng mép phải Vùng chọn. Tick xác nhận màu #00B64D, các icon khác trắng | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 12 |
| 15 | Tooltip hiện dưới 1,5 giây, nền trắng, chữ tối, đặt dưới bên phải con trỏ. Ô đang được rê đổi nền #000000, icon đổi sang #0068FF. Nhãn Bảng công cụ: "OCR", "Chú thích (Alt+T)", "Vẽ (Alt+D)", "Vẽ hình", "Làm mờ (Alt+B)", "Chọn màu, nét vẽ", "Undo (Ctrl+Z)". Nhãn Thanh hành động: "Thoát (ESC)", "Chia sẻ", "Gửi vào My Documents", "Lưu (Ctrl+S)", "Copy (Ctrl+C)", "Gửi vào cửa sổ chat (Enter)" | quan sát | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 13-*, 14-*, 15-tips-sheet |
| 16 | Bảng phụ Vẽ hình: nền trắng 272x68 (4 ô 68), cách Bảng công cụ 6 px, đỉnh thẳng ô Vẽ hình, có đổ bóng. Bốn icon đen: chữ nhật, mũi tên, elip, đường thẳng. Mặc định là chữ nhật | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 16, 16-crop |
| 17 | Bảng phụ Chọn màu, nét vẽ: nền trắng 272x136, đỉnh thẳng ô màu. Hàng trên có 4 chấm khoảng 24 px, có bóng, màu #FF0000, #7ED321, #0000FF, #000000. Vạch ngăn #F1F3F4. Hàng dưới là thanh trượt cỡ nét: chấm nhỏ bên trái, núm trắng khoảng 34 px mang chấm màu cho biết cỡ đang chọn, vòng tròn #D7D7D7 khoảng 24 px bên phải | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high (bố cục, màu), medium (kích thước thanh trượt) | behavior | 20, 20-crop |
| 18 | Màu vẽ mặc định là #FF0000 (khác chấm hiển thị #FF3B30). Nét chữ nhật và nét bút dày khoảng 4 px, có khử răng cưa, góc bo nhẹ. Mũi tên có đầu tam giác đặc | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 18, 21, 40 |
| 19 | Kéo bút ra ngoài Vùng chọn thì nét dừng ở điểm cuối còn nằm trong Vùng chọn, phần bên ngoài bị bỏ | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 21 |
| 20 | Ctrl+Z bỏ Dấu vẽ cuối cùng | đo pixel 18 so với 19 | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 19 |
| 21 | Chú thích: bấm vào Vùng chọn mở khung nhập viền 1 px #ECECEC, mép trái ở điểm bấm, kéo dài tới mép phải Vùng chọn. Chữ #FF0000, chữ hoa cao khoảng 35 px (ước chừng 24 pt). **Enter khi đang gõ là xuống dòng**: Lớp phủ không đóng, không gửi gì. Đổi công cụ thì chữ được chốt, có nền chữ nhật vàng nhạt khoảng #F2F2C2 (độ mờ khoảng 67%) ôm sát chữ | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 22, 23, 24 |
| 22 | Kéo Tay nắm góc dưới phải (đang chọn bút) thì đổi cỡ Vùng chọn. Dấu vẽ giữ nguyên chỗ, Bảng công cụ và Thanh hành động đi theo | quan sát | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 25 |
| 23 | Alt+A chọn mũi tên (icon ô Vẽ hình đổi thành mũi tên), Alt+C chọn elip, Alt+B chọn Làm mờ. Ô Vẽ hình nhớ hình chọn gần nhất | quan sát | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 39 đến 43 |
| 24 | Làm mờ là cọ khảm chạy theo đường kéo, ô 8x8 px khớp lưới toạ độ màn hình. Cọ chỉ tác động lên ảnh chụp; Dấu vẽ có sẵn vẫn nằm trên | đo pixel | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 44 |
| 25 | Ctrl+S mở hộp thoại Windows "Save as" (thuộc ZaloCap) ở góc trên trái màn hình. Thư mục mặc định Documents, tên mặc định `screenshot_<giây Unix>`, kiểu "PNG image (*.png)". Lớp phủ vẫn hiện phía sau. Cancel đưa về Lớp phủ, Vùng chọn và Dấu vẽ còn nguyên. Đường dẫn không tồn tại thì Windows báo "Path does not exist" và giữ hộp thoại | quan sát | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 27, 28 |
| 26 | Lưu xong thì Lớp phủ đóng. Tệp là PNG 24 bit RGB, cỡ bằng Vùng chọn tính cả hai mép (549x379), độ phân giải ghi 144 dpi | tệp 45 | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 45-saved-by-zalo |
| 27 | Ctrl+C chép ảnh và đóng Lớp phủ. Ảnh có Dấu vẽ, không viền, không phủ xám, cỡ tính cả hai mép (451x301). Định dạng clipboard: DeviceIndependentBitmap, Bitmap, Format17 | đọc clipboard | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | high | behavior | 29-clipboard |
| 28 | Bộ nhớ: lúc chờ `ZaloCap.exe` dùng khoảng 21 MB, sau một lần chụp có chú thích khoảng 80 MB. 8 tiến trình `Zalo.exe` cộng lại khoảng 1.575 MB, 12 giây sau khi mở | Get-Process, đo một lần | Zalo (VNG), 26.12.10 | 2026-12-20 | 2026-12-20 | medium | performance | — |

## Đính chính so với r1

- Bác bỏ "viền nâu cam khoảng 3 px quanh mép" [4]: ảnh thô không có viền đó. Nhiều khả năng đó là khung báo hiệu của công cụ computer-use dùng ở r1.
- Nền của chữ đã chốt là vàng nhạt trong mờ, không phải trắng mờ. Nét chữ nhật có góc bo nhẹ, không vuông hẳn.
- Dòng mẹo đọc đúng là "Bấm Alt+A để **vẽ** mũi tên".

## Chưa tìm thấy hoặc chưa thử trong vòng này

- Alt+T, Alt+D, Alt+R gõ bằng phím (mới thấy trong mẹo và tooltip). Độ rộng cọ Làm mờ. Các nấc của thanh trượt cỡ nét.
- DPI khác 150%, nhiều màn hình, Vùng chọn sát mép trên bản 26.12.10.
- Thao tác mà dòng "Giữ Shift và di chuột để di chuyển hình" muốn nói.
- Phông chữ chính xác: mới nhận ra bằng mắt là giống Segoe UI.
