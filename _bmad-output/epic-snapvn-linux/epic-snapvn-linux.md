---
type: epic
title: "SnapVN trên Ubuntu GNOME"
okrs: [OKR-1, OKR-2, OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7]
sources: [_bmad-output/research-snapvn-linux/research-snapvn-linux.md, _bmad-output/epic-chup-man-hinh/epic-chup-man-hinh.md, _bmad-output/epic-chup-man-hinh/prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md]
companions: [_bmad-output/epic-snapvn-linux/arch-epic-snapvn-linux/arch-epic-snapvn-linux.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md, _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md]
after: []
refined: true
risk: high
---

# SnapVN trên Ubuntu GNOME

## Description

SnapVN chạy trên Ubuntu 26.04 với GNOME Wayland, đủ chức năng như bản Windows: chụp vùng, chú thích, làm mờ, Copy, Lưu, Khay, Cài đặt, tự khởi động. [Bản thử kỹ thuật](../research-snapvn-linux/research-snapvn-linux.md) đã chứng minh luồng chính chạy được khi ghép ScreenCast và Screenshot. Từ vựng (Lớp phủ, Vùng chọn, Khay…) theo [PRD bản Windows](../epic-chup-man-hinh/prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md).

## Outcome

Người dùng Ubuntu cài SnapVN bằng một gói `.deb`, nhấn Phím chụp và chú thích được màn hình trong tối đa 300 ms, với giao diện lệch bản Windows tối đa 1 px.

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Độ giống bản Windows, trừ nét chữ | SnapVN Windows đã nghiệm thu OKR-1 | Lệch ≤ 2 px | — | Lệch ≤ 1 px, mọi hành vi khớp (mục tiêu) | [Danh sách kiểm OKR-1](../research-zalo-screenshot-tool/okr1-checklist.md), màn hình 150% | S4 |
| OKR-2 | Bộ nhớ khi chờ | Chưa đo trên Linux | ≤ 250 MB | ≤ 100 MB (mục tiêu) | ≤ 50 MB | Tổng PSS mọi tiến trình SnapVN, 5 phút sau khi khởi động | S1 |
| OKR-3 | Độ trễ mở Lớp phủ | Bản thử trong máy ảo: trung vị 234 ms (liên tiếp), 285 ms (cách quãng, lớn nhất 707 ms) | ≤ 500 ms | ≤ 300 ms (mục tiêu) | ≤ 150 ms | 20 lần trên máy thật, từ lúc nhấn phím đến khung hình đầu của Lớp phủ | S1 |

## Invariants

- **INV-1 — Độc lập với Zalo:** Ứng dụng shall chạy và chụp được khi không có tiến trình Zalo nào đang chạy.
- **INV-2 — Không dùng tài sản của Zalo:** Ứng dụng shall không chứa file, icon hay ảnh lấy từ bản cài của Zalo.
- **INV-3 — Không gọi dịch vụ Zalo:** Ứng dụng shall không đăng nhập hay gọi Dịch Vụ của Zalo.
- **INV-4 — Nhận diện riêng:** Ứng dụng shall dùng tên, logo và icon không chứa chữ "Zalo", chữ Z hay logo của Zalo.
- **INV-5 — Ảnh không rời máy:** Ứng dụng shall không gửi ảnh chụp hay dữ liệu nào ra khỏi máy qua mạng.
- **INV-6 — Không tự ghi:** Ứng dụng shall không ghi clipboard hay tệp ảnh nào trừ khi Người chụp chọn Copy, Lưu hoặc nhấn Enter.
- **INV-7 — Cổng phát hành:** IF câu hỏi sở hữu trí tuệ OQ-5 chưa được Chủ dự án chốt, THEN dự án shall không đăng gói `.deb` công khai.

## Requirements

*(REQ-01 đến REQ-86 giữ nguyên mã và lời của bản Windows. Mã từ REQ-101 là phần riêng của GNOME; mã Windows bị thay hoặc bỏ được liệt kê trong Notes. "Ảnh sạch" là ảnh từ portal Screenshot, không dính biểu tượng chia sẻ.)*

### Giữ từ bản Windows

- **REQ-01 — Chạy nền chờ phím:** WHEN Người chụp mở Ứng dụng, Ứng dụng shall chạy nền và chờ Phím chụp mà không mở cửa sổ nào.
- **REQ-02 — Một bản chạy duy nhất:** IF Người chụp mở Ứng dụng khi nó đang chạy, THEN Ứng dụng shall giữ đúng một bản đang chạy.
- **REQ-03 — Báo phím khi mở bằng tay:** WHEN Người chụp mở Ứng dụng bằng tay, Ứng dụng shall hiện thông báo nêu Phím chụp hiện tại.
- **REQ-05 — Biểu tượng Khay:** WHILE Ứng dụng đang chạy, Ứng dụng shall giữ một biểu tượng trên Khay.
- **REQ-06 — Menu Khay:** WHEN Người chụp mở menu của biểu tượng Khay, Ứng dụng shall hiện ba mục `Chụp ngay`, `Cài đặt` và `Thoát`.
- **REQ-07 — Chụp ngay:** WHEN Người chụp chọn `Chụp ngay` trên Khay, Ứng dụng shall bắt đầu một lần chụp như khi nhấn Phím chụp.
- **REQ-08 — Thoát dừng Ứng dụng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall dừng mọi tiến trình của nó.
- **REQ-09 — Thoát gỡ biểu tượng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall gỡ biểu tượng của nó khỏi Khay.
- **REQ-10 — Mở Cài đặt:** WHEN Người chụp chọn `Cài đặt` trên Khay, Ứng dụng shall mở Cửa sổ Cài đặt.
- **REQ-20 — Dự phòng Chụp ngay:** IF Phím chụp không đăng ký được, THEN Ứng dụng shall vẫn nhận lệnh `Chụp ngay` từ Khay.
- **REQ-24 — Chụp khi nhấn phím:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall chụp màn hình chính thành Ảnh đóng băng theo điểm ảnh vật lý.
- **REQ-26 — Lớp tối:** WHILE Lớp phủ đang mở, Ứng dụng shall phủ lên Ảnh đóng băng lớp xám #333333 độ mờ 50% (mỗi kênh: ra = 0,5 x vào + 26).
- **REQ-28 — Hộp gợi ý ở giữa mép trên:** WHEN Lớp phủ mở, Ứng dụng shall hiện Hộp gợi ý 619x225 px căn giữa, cách đỉnh 32 px, nền khoảng #323232 độ mờ khoảng 75%, chữ trắng.
- **REQ-29 — Nội dung Hộp gợi ý:** Ứng dụng shall hiện trong Hộp gợi ý các dòng `Nhấn và kéo chuột để chọn vùng màn hình cần chụp`, `Giữ Shift và di chuột để di chuyển hình` và `Nhấn ESC để thoát` cỡ lớn.
- **REQ-30 — Dòng Mẹo ngẫu nhiên:** WHEN Lớp phủ mở, Ứng dụng shall chọn ngẫu nhiên dòng Mẹo trong số `Mẹo: Bấm Alt+A để vẽ mũi tên`, `Mẹo: Bấm Alt+C để vẽ hình tròn`, `Mẹo: Bấm Alt+R để vẽ hình chữ nhật`, `Mẹo: Bấm Alt+T để ghi chú`, `Mẹo: Bấm Alt+D để vẽ`.
- **REQ-31 — Hộp gợi ý tự ẩn:** WHEN Lớp phủ đã hiện được 5,0 giây, Ứng dụng shall ẩn Hộp gợi ý ngay, không mờ dần.
- **REQ-32 — ESC đóng Lớp phủ:** WHEN Người chụp nhấn ESC khi Lớp phủ đang mở, Ứng dụng shall đóng Lớp phủ ngay, không hỏi xác nhận.
- **REQ-33 — Kéo chọn:** WHEN Người chụp nhấn và kéo chuột trên Lớp phủ, Ứng dụng shall vẽ Vùng chọn từ điểm nhấn đến con trỏ.
- **REQ-34 — Vùng chọn sáng:** WHILE Vùng chọn tồn tại, Ứng dụng shall hiện Vùng chọn ở độ sáng gốc, phần còn lại của Lớp phủ vẫn tối.
- **REQ-35 — Viền Vùng chọn:** WHILE Vùng chọn tồn tại, Ứng dụng shall vẽ quanh Vùng chọn viền nét đứt dày 2 px, nét 4 px cách 2 px, màu #0068FF.
- **REQ-36 — Tám Tay nắm:** WHILE Vùng chọn tồn tại, Ứng dụng shall vẽ 8 Tay nắm tròn đường kính 8 px, màu #0068FF, tâm trên viền, ở 4 góc và 4 giữa cạnh của Vùng chọn.
- **REQ-37 — Kính lúp theo con trỏ:** WHILE Người chụp kéo chuột, Ứng dụng shall hiện Kính lúp 129x129 px phía trên bên phải con trỏ (lệch 16 px), phóng 4 lần, viền và chữ thập giữa màu #0068FF.
- **REQ-38 — Toạ độ trên Kính lúp:** Ứng dụng shall hiện ngay trên Kính lúp nhãn nền #2B2B2B cao 36 px, có icon kính lúp và toạ độ con trỏ dạng `(x,y)` theo điểm ảnh vật lý.
- **REQ-39 — Đổi cỡ bằng Tay nắm:** WHEN Người chụp kéo một Tay nắm, Ứng dụng shall đổi cỡ Vùng chọn theo con trỏ, giữ nguyên Dấu vẽ, và dời Bảng công cụ cùng Thanh hành động theo.
- **REQ-40 — Shift không dời:** WHILE Người chụp giữ Shift, Ứng dụng shall giữ nguyên Vùng chọn như Zalo, dù Hộp gợi ý có dòng về Shift.
- **REQ-41 — Phím chọn hình:** WHEN Người chụp nhấn Alt+A, Alt+C hoặc Alt+R, Ứng dụng shall chọn `Vẽ hình` với mũi tên, elip hoặc chữ nhật tương ứng.
- **REQ-42 — Bảng công cụ bên phải:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Bảng công cụ dọc sát bên phải Vùng chọn, căn đáy với Vùng chọn.
- **REQ-43 — Lật sang trái:** IF không đủ chỗ bên phải Vùng chọn, THEN Ứng dụng shall đặt Bảng công cụ bên trái Vùng chọn, vẫn căn đáy.
- **REQ-44 — Thanh hành động dưới Vùng chọn:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Thanh hành động ngang dưới Vùng chọn, căn phải theo cạnh phải Vùng chọn.
- **REQ-46 — Sáu mục Bảng công cụ:** Ứng dụng shall xếp Bảng công cụ sáu mục từ trên xuống: `Chú thích`, `Vẽ`, `Vẽ hình`, `Làm mờ`, `Chọn màu và nét vẽ`, `Undo`.
- **REQ-47 — Bốn nút Thanh hành động:** Ứng dụng shall xếp Thanh hành động bốn nút từ trái sang: `Thoát`, `Lưu`, `Copy`, `Copy và thoát`. *(Đổi 2026-12-20 theo UX epic đã duyệt.)*
- **REQ-48 — Nút chạy như phím tắt:** WHEN Người chụp chọn một nút trên Thanh hành động, Ứng dụng shall làm đúng việc của phím tắt nút đó.
- **REQ-49 — Tooltip:** WHEN con trỏ dừng trên một mục của Bảng công cụ hay Thanh hành động, Ứng dụng shall hiện tooltip tên và phím tắt.
- **REQ-50 — Công cụ đang chọn:** Ứng dụng shall hiện công cụ đang chọn với nền đen và biểu tượng xanh dương.
- **REQ-51 — Mặc định chọn Vẽ:** WHEN Người chụp thả chuột, Ứng dụng shall chọn công cụ `Vẽ`.
- **REQ-52 — Phím tắt công cụ:** WHEN Người chụp nhấn Alt+T, Alt+D hoặc Alt+B, Ứng dụng shall chọn công cụ `Chú thích`, `Vẽ` hoặc `Làm mờ` tương ứng.
- **REQ-53 — Dải chọn hình:** WHEN Người chụp chọn `Vẽ hình`, Ứng dụng shall mở Dải chọn hình ngang với bốn hình: chữ nhật, mũi tên, elip, đường thẳng.
- **REQ-54 — Biểu tượng theo hình:** WHEN Người chụp chọn một hình, Ứng dụng shall đổi biểu tượng của nút `Vẽ hình` thành hình đó.
- **REQ-55 — Dải chọn màu:** WHEN Người chụp chọn `Chọn màu và nét vẽ`, Ứng dụng shall mở Dải chọn màu gồm #FF0000, #7ED321, #0000FF, #000000 và thanh trượt cỡ nét.
- **REQ-56 — Màu mặc định:** WHEN Lớp phủ mở, Ứng dụng shall đặt màu vẽ mặc định là #FF0000.
- **REQ-57 — Nét mặc định:** WHEN Lớp phủ mở, Ứng dụng shall đặt nét vẽ mặc định dày khoảng 4 px, khử răng cưa.
- **REQ-58 — Bút tự do:** WHILE công cụ `Vẽ` đang chọn, Ứng dụng shall vẽ nét tự do theo đường chuột.
- **REQ-59 — Chữ nhật rỗng:** WHEN Người chụp kéo chuột với hình chữ nhật, Ứng dụng shall vẽ hình chữ nhật rỗng, góc bo nhẹ theo nét.
- **REQ-60 — Mũi tên đầu đặc:** WHEN Người chụp kéo chuột với mũi tên, Ứng dụng shall vẽ mũi tên có đầu tam giác đặc.
- **REQ-61 — Elip và đường thẳng:** WHEN Người chụp kéo chuột với elip hoặc đường thẳng, Ứng dụng shall vẽ hình bằng màu và nét đang chọn.
- **REQ-62 — Ô nhập chữ:** WHEN Người chụp bấm vào Vùng chọn với công cụ `Chú thích`, Ứng dụng shall tạo ô nhập chữ viền 1 px #ECECEC, mép trái tại điểm bấm, kéo tới mép phải Vùng chọn.
- **REQ-64 — Nền chữ:** WHEN Người chụp chốt chữ, Ứng dụng shall đặt sau chữ nền chữ nhật vàng nhạt khoảng #F2F2C2 độ mờ khoảng 67%, ôm sát chữ.
- **REQ-65 — Làm mờ khảm ô:** WHEN Người chụp kéo chuột với `Làm mờ`, Ứng dụng shall khảm ảnh chụp theo đường kéo bằng ô 8x8 px khớp lưới màn hình, không đụng Dấu vẽ có sẵn.
- **REQ-66 — Undo:** WHEN Người chụp nhấn Ctrl+Z hoặc chọn `Undo`, Ứng dụng shall xoá Dấu vẽ vừa thêm gần nhất.
- **REQ-67 — Tạo Ảnh kết quả:** Ứng dụng shall tạo Ảnh kết quả từ phần Ảnh đóng băng nằm trong Vùng chọn.
- **REQ-68 — Dấu vẽ vào Ảnh kết quả:** Ứng dụng shall đưa vào Ảnh kết quả mọi Dấu vẽ nằm trong Vùng chọn.
- **REQ-69 — Giữ kích thước vật lý:** WHEN Ứng dụng tạo Ảnh kết quả, Ứng dụng shall giữ kích thước theo điểm ảnh vật lý của Vùng chọn, không co giãn.
- **REQ-70 — Enter chép ảnh:** WHEN Người chụp nhấn Enter khi không nhập chữ, Ứng dụng shall đặt Ảnh kết quả vào clipboard.
- **REQ-71 — Enter xong thì đóng:** WHEN Ứng dụng đã đặt Ảnh kết quả vào clipboard theo Enter, Ứng dụng shall đóng Lớp phủ.
- **REQ-72 — Ctrl+C chép ảnh:** WHEN Người chụp nhấn Ctrl+C, Ứng dụng shall đặt Ảnh kết quả vào clipboard.
- **REQ-73 — Ctrl+C xong thì đóng:** WHEN Ứng dụng đã đặt Ảnh kết quả vào clipboard theo Ctrl+C, Ứng dụng shall đóng Lớp phủ.
- **REQ-74 — Enter xuống dòng khi gõ:** WHILE ô nhập chữ đang mở, Ứng dụng shall dùng Enter để xuống dòng trong ô, không chép ảnh và không đóng Lớp phủ.
- **REQ-76 — Mặc định hộp thoại Lưu:** Ứng dụng shall điền sẵn thư mục Documents và tên `screenshot_<số giây Unix>` trong hộp thoại Lưu.
- **REQ-77 — Lưu thành PNG:** Ứng dụng shall lưu Ảnh kết quả thành tệp PNG.
- **REQ-78 — Cancel quay lại:** WHEN Người chụp bấm Cancel trong hộp thoại Lưu, Ứng dụng shall quay lại Lớp phủ với Vùng chọn và Dấu vẽ còn nguyên.
- **REQ-79 — Lưu xong thì đóng:** WHEN Ứng dụng đã lưu tệp, Ứng dụng shall đóng Lớp phủ.
- **REQ-80 — Giải phóng bộ nhớ:** WHEN Lớp phủ đóng, Ứng dụng shall giải phóng Ảnh đóng băng và Dấu vẽ khỏi bộ nhớ.
- **REQ-81 — Bỏ qua phím khi đang mở:** IF Người chụp nhấn Phím chụp khi Lớp phủ đang mở, THEN Ứng dụng shall bỏ qua lần nhấn đó.
- **REQ-82 — Mất focus thì đóng:** IF cửa sổ ngoài Ứng dụng giành focus khi Lớp phủ đang mở, THEN Ứng dụng shall đóng Lớp phủ.
- **REQ-83 — Về Trạng thái chờ:** WHEN một lần chụp kết thúc bất thường, Ứng dụng shall về Trạng thái chờ để lần nhấn Phím chụp sau chụp được.
- **REQ-84 — Lỗi ghi tệp:** IF Ứng dụng không ghi được tệp, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-86 — Lỗi chụp màn hình:** IF Ứng dụng không chụp được màn hình, THEN Ứng dụng shall hiện thông báo lỗi thay vì mở Lớp phủ.

### Riêng cho Ubuntu GNOME

- **REQ-101 — Thiết lập lần đầu:** WHEN Người chụp mở Ứng dụng lần đầu, Ứng dụng shall mở Cửa sổ Thiết lập để xin ba quyền: phím tắt, chụp màn hình, chia sẻ màn hình.
- **REQ-102 — Thiếu quyền:** IF một quyền còn thiếu khi Người chụp bắt đầu chụp, THEN Ứng dụng shall mở Cửa sổ Thiết lập và nêu quyền đó.
- **REQ-103 — Quyền đã bị từ chối:** IF Người chụp đã từ chối quyền chụp, THEN Ứng dụng shall nêu cách bật lại quyền trong Cửa sổ Thiết lập, và khi Người chụp bấm `Cấp quyền`, shall để GNOME hỏi lại.
- **REQ-104 — Phím mặc định:** WHEN Ứng dụng xin phím tắt lần đầu, Ứng dụng shall đề nghị GNOME gán Phím chụp là `Ctrl+Alt+Z`. (thay REQ-17)
- **REQ-105 — Không có phím:** IF GNOME không gán Phím chụp, THEN Ứng dụng shall hiện thông báo chỉ cách dùng `Chụp ngay` trên Khay. (thay REQ-19)
- **REQ-106 — Hiện Lớp phủ:** WHEN Ảnh đóng băng sẵn sàng, Ứng dụng shall hiện Lớp phủ kín màn hình, che cả thanh trên và dock. (thay REQ-25)
- **REQ-107 — Đổi sang ảnh sạch:** WHEN ảnh sạch sẵn sàng sau khi Lớp phủ mở, Ứng dụng shall thay Ảnh đóng băng mà giữ nguyên Vùng chọn và Dấu vẽ.
- **REQ-108 — Đợi ảnh sạch:** IF Người chụp Copy hoặc Lưu trước khi có ảnh sạch, THEN Ứng dụng shall đợi ảnh sạch rồi mới tạo Ảnh kết quả.
- **REQ-109 — Không lọt biểu tượng chia sẻ:** Ứng dụng shall tạo Ảnh kết quả không chứa biểu tượng chia sẻ màn hình do chính Ứng dụng gây ra, kể cả khi chụp liên tiếp.
- **REQ-110 — Xoá tệp tạm của GNOME:** WHEN GNOME giao ảnh chụp dưới dạng tệp, Ứng dụng shall xoá đúng tệp đó ngay sau khi đọc.
- **REQ-111 — Lỗi clipboard:** IF Ứng dụng không đặt được ảnh vào clipboard, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ. (thay REQ-85)
- **REQ-112 — Đổi Phím chụp:** WHEN Người chụp chọn đổi phím trong Cửa sổ Cài đặt, Ứng dụng shall mở hộp phím tắt của GNOME cho SnapVN. (thay REQ-11, 12)
- **REQ-113 — Hiện Phím chụp:** Ứng dụng shall hiện trong Cửa sổ Cài đặt Phím chụp mà GNOME đang gán.
- **REQ-114 — Nhớ cài đặt:** Ứng dụng shall giữ Phím chụp, các quyền và công tắc tự khởi động qua các lần đăng nhập. (thay REQ-18)
- **REQ-115 — Công tắc tự khởi động:** Ứng dụng shall hiện trong Cửa sổ Cài đặt công tắc `Khởi động cùng máy`, mặc định tắt. (thay REQ-21)
- **REQ-116 — Bật tự khởi động:** WHEN Người chụp bật công tắc `Khởi động cùng máy`, Ứng dụng shall tự chạy mỗi lần đăng nhập mà không đòi quyền quản trị. (thay REQ-22)
- **REQ-117 — Tắt tự khởi động:** WHEN Người chụp tắt công tắc `Khởi động cùng máy`, Ứng dụng shall ngừng tự chạy lúc đăng nhập. (thay REQ-23)
- **REQ-118 — Khởi động im lặng:** WHEN phiên GNOME chạy Ứng dụng lúc đăng nhập, Ứng dụng shall chạy nền mà không hiện thông báo hay cửa sổ. (thay REQ-04)
- **REQ-119 — Kiểu chữ:** Ứng dụng shall hiện chữ bằng màu đang chọn, phông có sẵn trên Ubuntu, chữ hoa cao khoảng 35 px. (thay REQ-63)
- **REQ-120 — Đè lên dock:** IF Vùng chọn sát mép dưới, THEN Ứng dụng shall đặt Thanh hành động dưới Vùng chọn, dù đè lên dock. (thay REQ-45)
- **REQ-121 — Mở hộp thoại Lưu:** WHEN Người chụp nhấn Ctrl+S, Ứng dụng shall mở hộp thoại Lưu của GNOME. (thay REQ-75)
- **REQ-122 (OKR-1) — Độ giống bản Windows:** WHEN Chủ dự án duyệt danh sách kiểm cạnh ảnh chuẩn, Ứng dụng shall khớp mọi mục, lệch tối đa 1 px, trừ nét chữ. (thay REQ-87)
- **REQ-123 (OKR-2) — Nhẹ khi chờ:** WHILE Ứng dụng ở Trạng thái chờ, Ứng dụng shall dùng tổng bộ nhớ làm việc tối đa 100 MB. (thay REQ-88)
- **REQ-124 (OKR-3) — Nhanh khi chụp:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall hiện Lớp phủ cùng Ảnh đóng băng trong tối đa 300 ms. (thay REQ-89)
- **REQ-125 — Cài từ gói:** WHEN người dùng cài gói `.deb` trên Ubuntu 26.04, SnapVN shall xuất hiện trong danh sách ứng dụng và chạy được.
- **REQ-126 — Gỡ gói:** WHEN người dùng gỡ gói `.deb`, trình quản lý gói shall xoá mọi tệp chương trình của SnapVN.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Chụp vùng và Copy trên GNOME, gồm thiết lập quyền, Khay và ghép hai đường chụp | REQ-01 đến 02, REQ-05, REQ-07 đến 09, REQ-20, REQ-24, REQ-26, REQ-28 đến 40, REQ-67, REQ-69 đến 71, REQ-80 đến 83, REQ-86, REQ-101 đến 111, REQ-123 đến 124 | INV-1 đến INV-6 | OKR-2, OKR-3 |
| **S2** | Chú thích và Lưu | REQ-41 đến 44, REQ-46 đến 62, REQ-64 đến 66, REQ-68, REQ-72 đến 74, REQ-76 đến 79, REQ-84, REQ-119 đến 121 | INV-2, INV-5, INV-6 | — |
| **S3** | Sống cùng Ubuntu: Cài đặt, đổi phím, tự khởi động | REQ-03, REQ-06, REQ-10, REQ-112 đến 118 | INV-4 | — |
| **S4** | Cài từ gói `.deb` và đối chiếu với bản Windows | REQ-122, REQ-125 đến 126 | INV-2, INV-7 | OKR-1 |

## Done when

- S1 đến S4 được nghiệm thu trên một máy thật chạy Ubuntu 26.04 GNOME, không chỉ trong máy ảo.
- Danh sách kiểm OKR-1 khớp mọi mục, lệch tối đa 1 px, trừ nét chữ (OKR-1).
- Đo trên bản cài từ gói `.deb`: tối đa 100 MB khi chờ (OKR-2) và tối đa 300 ms khi mở Lớp phủ (OKR-3).
- Chụp hai lần cách nhau 2 giây, vùng chọn phủ thanh trên: cả hai ảnh không có biểu tượng chia sẻ (REQ-109).
- Sau khi đăng xuất rồi đăng nhập, Phím chụp dùng được ngay và GNOME không hỏi lại quyền (REQ-114).

## Boundaries

- Non-goal: Ubuntu 24.04 trở về trước, KDE và các desktop khác, phiên X11.
- Non-goal: Flatpak, Snap, kho APT riêng, tự cập nhật.
- Non-goal: OCR, nhiều màn hình, giao diện ngôn ngữ khác tiếng Việt.
- Touch point: bản Windows trong `snapvn/` — hành vi và số đo không đổi; owner: epic-chup-man-hinh.
- Touch point: chuẩn giao diện EXPERIENCE.md và danh sách kiểm OKR-1 — chỉ đọc; owner: epic-chup-man-hinh.

## References

- research — _bmad-output/research-snapvn-linux/research-snapvn-linux.md, kết quả bản thử và cách ghép
- prd — _bmad-output/epic-chup-man-hinh/prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md, section Requirements
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/mockups/snapvn-prototype.html
- research — _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md

## Notes

- Decision: 2026-12-22 — Môi trường đầu tiên là Ubuntu GNOME (chủ dự án).
- Decision: 2026-12-22 — Mở epic theo cách ghép ScreenCast và Screenshot đã thử (chủ dự án).
- Decision: 2026-12-22 — Bản đầu đủ chức năng như Windows (chủ dự án).
- Decision: 2026-12-22 — Phát hành bằng gói `.deb` trên GitHub (chủ dự án).
- Decision: 2026-12-22 — Độ giống lệch tối đa 1 px, trừ nét chữ vì Ubuntu không có sẵn Segoe UI (chủ dự án).
- Decision: 2026-12-22 — Biểu tượng chia sẻ không được lọt vào ảnh, kể cả khi chụp liên tiếp (chủ dự án).
- Decision: 2026-12-22 — REQ-13 đến REQ-16 của Windows bỏ vì GNOME tự kiểm và gán tổ hợp phím; REQ-27 đã bỏ từ bản Windows.
- Decision: 2026-12-22 — REQ-04, 11, 12, 17, 18, 19, 21, 22, 23, 25, 45, 63, 75, 85, 87, 88, 89 của Windows được thay bằng mã từ REQ-104; mỗi dòng mới ghi mã nó thay.
- Decision: 2026-12-22 — Duyệt cách chia bốn story và thứ tự S1, rồi S2 và S3, cuối cùng S4 (chủ dự án).
- Decision: 2026-12-22 — Duyệt thiết kế kỹ thuật (AD-10 đến AD-21): GTK4 vẽ bằng CPU, tách `snapvn-core`, ghép hai đường chụp và vá bằng ảnh sạch trước đó, app id `io.github.dev_snake.SnapVN` (chủ dự án).
- Assumption: Chỉ nhận Ubuntu 26.04 trở lên, vì portal phím tắt cần GNOME 48.
- Assumption: Tệp ảnh do GNOME tự ghi rồi bị SnapVN xoá ngay (REQ-110) không vi phạm INV-6.
- Assumption: OKR-3 đạt khi trung vị 20 lần ≤ 300 ms và không lần nào quá 500 ms.
- Assumption: Nhãn công tắc là `Khởi động cùng máy`; bấm biểu tượng Khay mở menu theo cách của Ubuntu.
- Decision: 2026-12-22 — REQ-112 đạt bằng cách mở trang SnapVN trong Cài đặt GNOME, vì portal phím tắt trên Ubuntu 26.04 không mở được hộp đổi phím (chủ dự án).
- Decision: 2026-12-23 — Chốt OQ-5: đăng công khai `snapvn.exe` và gói `.deb` trên GitHub Releases; chủ dự án đã được báo rủi ro khiếu nại sở hữu trí tuệ do giao diện giống Zalo (chủ dự án). INV-7 thoả.
