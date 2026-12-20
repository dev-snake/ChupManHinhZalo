---
type: epic
title: "Công cụ chụp màn hình độc lập trên Windows (SnapVN)"
okrs: [OKR-1, OKR-2, OKR-3]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6]
sources: [_bmad-output/epic-chup-man-hinh/prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md]
companions: [_bmad-output/epic-chup-man-hinh/prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/ux-epic-snapvn.md, _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md, _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md, _bmad-output/research-zalo-screenshot-tool/okr1-checklist.md]
after: []
refined: true
risk: medium
---

# Công cụ chụp màn hình độc lập trên Windows (SnapVN)

## Description

SnapVN là ứng dụng Windows chạy nền, bật bằng Ctrl+Alt+Z, cho chụp vùng màn hình, chú thích rồi Copy hoặc Lưu. Giao diện và hành vi giống phần chụp của Zalo PC 26.12.10, nhưng không cần mở Zalo. Đặc tả đầy đủ nằm trong [PRD epic](prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md).

## Outcome

Chủ dự án chụp và chú thích màn hình trong chưa tới 300 ms mà không cần mở Zalo. Khi chờ, SnapVN dùng tối đa 100 MB, và độ giống với Zalo đạt mức Excellent (lệch tối đa 1 px).

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 | Độ giống Zalo PC 26.12.10 | Zalo 26.12.10 | Lệch ≤ 2 px | — | Lệch ≤ 1 px, mọi hành vi khớp (mục tiêu) | [Danh sách kiểm OKR-1](../research-zalo-screenshot-tool/okr1-checklist.md) | S4 |
| OKR-2 | Bộ nhớ khi chờ | ZaloCap khoảng 21 MB, Zalo khoảng 1,5 GB | ≤ 250 MB | ≤ 100 MB (mục tiêu) | ≤ 50 MB | `tasklist`, 5 phút sau khi khởi động | S1 |
| OKR-3 | Độ trễ mở Lớp phủ | Zalo 159 đến 193 ms | ≤ 500 ms | ≤ 300 ms (mục tiêu) | ≤ 150 ms | Nhật ký `timing` (AD-8), 20 lần | S1 |

## Invariants

- **INV-1 — Độc lập với Zalo:** Ứng dụng shall chạy và chụp được khi không có tiến trình Zalo nào đang chạy.
- **INV-2 — Không dùng tài sản của Zalo:** Ứng dụng shall không chứa file, icon hay ảnh lấy từ bản cài của Zalo.
- **INV-3 — Không gọi dịch vụ Zalo:** Ứng dụng shall không đăng nhập hay gọi Dịch Vụ của Zalo.
- **INV-4 — Nhận diện riêng:** Ứng dụng shall dùng tên, logo và icon không chứa chữ "Zalo", chữ Z hay logo của Zalo.
- **INV-5 — Ảnh không rời máy:** Ứng dụng shall không gửi ảnh chụp hay dữ liệu nào ra khỏi máy qua mạng.
- **INV-6 — Không tự ghi:** Ứng dụng shall không ghi clipboard hay tệp ảnh nào trừ khi Người chụp chọn Copy, Lưu hoặc nhấn Enter. [ASSUMPTION: đề xuất]

## Requirements

- **REQ-01 — Chạy nền chờ phím:** WHEN Người chụp mở Ứng dụng, Ứng dụng shall chạy nền và chờ Phím chụp mà không mở cửa sổ nào.
- **REQ-02 — Một bản chạy duy nhất:** IF Người chụp mở Ứng dụng khi nó đang chạy, THEN Ứng dụng shall giữ đúng một bản đang chạy.
- **REQ-03 — Báo phím khi mở bằng tay:** WHEN Người chụp mở Ứng dụng bằng tay, Ứng dụng shall hiện thông báo nêu Phím chụp hiện tại. [ASSUMPTION: đề xuất]
- **REQ-04 — Khởi động im lặng:** WHEN Windows chạy Ứng dụng lúc đăng nhập, Ứng dụng shall chạy nền mà không hiện thông báo hay cửa sổ.
- **REQ-05 — Biểu tượng Khay:** WHILE Ứng dụng đang chạy, Ứng dụng shall giữ một biểu tượng trên Khay.
- **REQ-06 — Menu Khay:** WHEN Người chụp mở menu của biểu tượng Khay, Ứng dụng shall hiện ba mục `Chụp ngay`, `Cài đặt` và `Thoát`.
- **REQ-07 — Chụp ngay:** WHEN Người chụp chọn `Chụp ngay` trên Khay, Ứng dụng shall bắt đầu một lần chụp như khi nhấn Phím chụp.
- **REQ-08 — Thoát dừng Ứng dụng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall dừng mọi tiến trình của nó.
- **REQ-09 — Thoát gỡ biểu tượng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall gỡ biểu tượng của nó khỏi Khay.
- **REQ-10 — Mở Cài đặt:** WHEN Người chụp chọn `Cài đặt` trên Khay, Ứng dụng shall mở Cửa sổ Cài đặt.
- **REQ-11 — Ô đặt Phím chụp:** Ứng dụng shall hiện trong Cửa sổ Cài đặt các ô tick Ctrl, Alt, Shift và một ô nhập một phím để đặt Phím chụp.
- **REQ-12 — Phím mới có hiệu lực ngay:** WHEN Người chụp lưu một Phím chụp hợp lệ, Ứng dụng shall dùng Phím chụp mới ngay, không cần khởi động lại. [ASSUMPTION: đề xuất]
- **REQ-13 — Phải có Ctrl hoặc Alt:** IF tổ hợp phím không có Ctrl hoặc Alt, THEN Ứng dụng shall từ chối tổ hợp đó. [ASSUMPTION: đề xuất]
- **REQ-14 — Từ chối phím bị chiếm:** IF Windows không đăng ký được tổ hợp mới vì ứng dụng khác đang dùng, THEN Ứng dụng shall từ chối tổ hợp đó.
- **REQ-15 — Giữ phím cũ:** WHEN Ứng dụng từ chối một tổ hợp phím, Ứng dụng shall giữ Phím chụp cũ.
- **REQ-16 — Nêu lý do từ chối:** WHEN Ứng dụng từ chối một tổ hợp phím, Ứng dụng shall nêu lý do trong Cửa sổ Cài đặt.
- **REQ-17 — Phím mặc định:** WHEN Ứng dụng chạy lần đầu, Ứng dụng shall đặt Phím chụp là `Ctrl+Alt+Z`.
- **REQ-18 — Nhớ cài đặt:** Ứng dụng shall giữ Phím chụp và công tắc `Khởi động cùng Windows` qua các lần chạy.
- **REQ-19 — Báo phím bị chiếm lúc khởi động:** IF Windows từ chối đăng ký Phím chụp lúc khởi động, THEN Ứng dụng shall hiện thông báo Phím chụp đang bị chiếm.
- **REQ-20 — Dự phòng Chụp ngay:** IF Phím chụp không đăng ký được, THEN Ứng dụng shall vẫn nhận lệnh `Chụp ngay` từ Khay.
- **REQ-21 — Công tắc khởi động cùng Windows:** Ứng dụng shall hiện trong Cửa sổ Cài đặt công tắc `Khởi động cùng Windows`, mặc định tắt. [ASSUMPTION: mặc định tắt là đề xuất]
- **REQ-22 — Bật khởi động:** WHEN Người chụp bật công tắc `Khởi động cùng Windows`, Ứng dụng shall tự chạy mỗi lần đăng nhập mà không đòi quyền quản trị.
- **REQ-23 — Tắt khởi động:** WHEN Người chụp tắt công tắc `Khởi động cùng Windows`, Ứng dụng shall ngừng tự chạy lúc đăng nhập.
- **REQ-24 — Chụp khi nhấn phím:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall chụp màn hình chính thành Ảnh đóng băng theo điểm ảnh vật lý.
- **REQ-25 — Hiện Lớp phủ:** WHEN Ảnh đóng băng sẵn sàng, Ứng dụng shall hiện Lớp phủ kín màn hình, kể cả taskbar, luôn nằm trên cùng.
- **REQ-26 — Lớp tối:** WHILE Lớp phủ đang mở, Ứng dụng shall phủ lên Ảnh đóng băng lớp xám #333333 độ mờ 50% (mỗi kênh: ra = 0,5 x vào + 26).
- **REQ-27 — (Đã bỏ 2026-12-20):** viền nâu cam là khung của công cụ quan sát ở vòng đầu, Zalo không có. Ứng dụng không vẽ viền quanh mép màn hình.
- **REQ-28 — Hộp gợi ý ở giữa mép trên:** WHEN Lớp phủ mở, Ứng dụng shall hiện Hộp gợi ý 619x225 px căn giữa, cách đỉnh 32 px, nền khoảng #323232 độ mờ khoảng 75%, chữ trắng.
- **REQ-29 — Nội dung Hộp gợi ý:** Ứng dụng shall hiện trong Hộp gợi ý các dòng `Nhấn và kéo chuột để chọn vùng màn hình cần chụp`, `Giữ Shift và di chuột để di chuyển hình` và `Nhấn ESC để thoát` cỡ lớn.
- **REQ-30 — Dòng Mẹo ngẫu nhiên:** WHEN Lớp phủ mở, Ứng dụng shall chọn ngẫu nhiên dòng Mẹo trong số `Mẹo: Bấm Alt+A để vẽ mũi tên`, `Mẹo: Bấm Alt+C để vẽ hình tròn`, `Mẹo: Bấm Alt+R để vẽ hình chữ nhật`, `Mẹo: Bấm Alt+T để ghi chú`, `Mẹo: Bấm Alt+D để vẽ`. [ASSUMPTION: 13 lần mở thấy 5 mẹo, có thể còn mẹo khác]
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
- **REQ-41 — Phím chọn hình:** WHEN Người chụp nhấn Alt+A, Alt+C hoặc Alt+R, Ứng dụng shall chọn `Vẽ hình` với mũi tên, elip hoặc chữ nhật tương ứng. [ASSUMPTION: Alt+R mới thấy trong Mẹo, chưa bấm thử]
- **REQ-42 — Bảng công cụ bên phải:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Bảng công cụ dọc sát bên phải Vùng chọn, căn đáy với Vùng chọn.
- **REQ-43 — Lật sang trái:** IF không đủ chỗ bên phải Vùng chọn, THEN Ứng dụng shall đặt Bảng công cụ bên trái Vùng chọn, vẫn căn đáy.
- **REQ-44 — Thanh hành động dưới Vùng chọn:** WHEN Người chụp thả chuột, Ứng dụng shall hiện Thanh hành động ngang dưới Vùng chọn, căn phải theo cạnh phải Vùng chọn.
- **REQ-45 — Đè lên taskbar:** IF Vùng chọn sát mép dưới, THEN Ứng dụng shall đặt Thanh hành động dưới Vùng chọn, dù đè lên taskbar.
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
- **REQ-61 — Elip và đường thẳng:** WHEN Người chụp kéo chuột với elip hoặc đường thẳng, Ứng dụng shall vẽ hình bằng màu và nét đang chọn. [ASSUMPTION: kiểu chưa rõ]
- **REQ-62 — Ô nhập chữ:** WHEN Người chụp bấm vào Vùng chọn với công cụ `Chú thích`, Ứng dụng shall tạo ô nhập chữ viền 1 px #ECECEC, mép trái tại điểm bấm, kéo tới mép phải Vùng chọn.
- **REQ-63 — Kiểu chữ:** Ứng dụng shall hiện chữ bằng màu đang chọn, phông giống Segoe UI, chữ hoa cao khoảng 35 px. [ASSUMPTION: phông nhận bằng mắt]
- **REQ-64 — Nền chữ:** WHEN Người chụp chốt chữ, Ứng dụng shall đặt sau chữ nền chữ nhật vàng nhạt khoảng #F2F2C2 độ mờ khoảng 67%, ôm sát chữ.
- **REQ-65 — Làm mờ khảm ô:** WHEN Người chụp kéo chuột với `Làm mờ`, Ứng dụng shall khảm ảnh chụp theo đường kéo bằng ô 8x8 px khớp lưới màn hình, không đụng Dấu vẽ có sẵn. [ASSUMPTION: độ rộng cọ chưa đo]
- **REQ-66 — Undo:** WHEN Người chụp nhấn Ctrl+Z hoặc chọn `Undo`, Ứng dụng shall xoá Dấu vẽ vừa thêm gần nhất.
- **REQ-67 — Tạo Ảnh kết quả:** Ứng dụng shall tạo Ảnh kết quả từ phần Ảnh đóng băng nằm trong Vùng chọn.
- **REQ-68 — Dấu vẽ vào Ảnh kết quả:** Ứng dụng shall đưa vào Ảnh kết quả mọi Dấu vẽ nằm trong Vùng chọn.
- **REQ-69 — Giữ kích thước vật lý:** WHEN Ứng dụng tạo Ảnh kết quả, Ứng dụng shall giữ kích thước theo điểm ảnh vật lý của Vùng chọn, không co giãn.
- **REQ-70 — Enter chép ảnh:** WHEN Người chụp nhấn Enter khi không nhập chữ, Ứng dụng shall đặt Ảnh kết quả vào clipboard.
- **REQ-71 — Enter xong thì đóng:** WHEN Ứng dụng đã đặt Ảnh kết quả vào clipboard theo Enter, Ứng dụng shall đóng Lớp phủ.
- **REQ-72 — Ctrl+C chép ảnh:** WHEN Người chụp nhấn Ctrl+C, Ứng dụng shall đặt Ảnh kết quả vào clipboard.
- **REQ-73 — Ctrl+C xong thì đóng:** WHEN Ứng dụng đã đặt Ảnh kết quả vào clipboard theo Ctrl+C, Ứng dụng shall đóng Lớp phủ.
- **REQ-74 — Enter xuống dòng khi gõ:** WHILE ô nhập chữ đang mở, Ứng dụng shall dùng Enter để xuống dòng trong ô, không chép ảnh và không đóng Lớp phủ.
- **REQ-75 — Mở hộp thoại Lưu:** WHEN Người chụp nhấn Ctrl+S, Ứng dụng shall mở hộp thoại Lưu của Windows.
- **REQ-76 — Mặc định hộp thoại Lưu:** Ứng dụng shall điền sẵn thư mục Documents và tên `screenshot_<số giây Unix>` trong hộp thoại Lưu.
- **REQ-77 — Lưu thành PNG:** Ứng dụng shall lưu Ảnh kết quả thành tệp PNG.
- **REQ-78 — Cancel quay lại:** WHEN Người chụp bấm Cancel trong hộp thoại Lưu, Ứng dụng shall quay lại Lớp phủ với Vùng chọn và Dấu vẽ còn nguyên.
- **REQ-79 — Lưu xong thì đóng:** WHEN Ứng dụng đã lưu tệp, Ứng dụng shall đóng Lớp phủ.
- **REQ-80 — Giải phóng bộ nhớ:** WHEN Lớp phủ đóng, Ứng dụng shall giải phóng Ảnh đóng băng và Dấu vẽ khỏi bộ nhớ. [ASSUMPTION: đề xuất]
- **REQ-81 — Bỏ qua phím khi đang mở:** IF Người chụp nhấn Phím chụp khi Lớp phủ đang mở, THEN Ứng dụng shall bỏ qua lần nhấn đó.
- **REQ-82 — Mất focus thì đóng:** IF cửa sổ ngoài Ứng dụng giành focus khi Lớp phủ đang mở, THEN Ứng dụng shall đóng Lớp phủ. [ASSUMPTION: suy luận]
- **REQ-83 — Về Trạng thái chờ:** WHEN một lần chụp kết thúc bất thường, Ứng dụng shall về Trạng thái chờ để lần nhấn Phím chụp sau chụp được.
- **REQ-84 — Lỗi ghi tệp:** IF Ứng dụng không ghi được tệp, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-85 — Lỗi clipboard:** IF clipboard đang bị ứng dụng khác khoá, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-86 — Lỗi chụp màn hình:** IF Ứng dụng không chụp được màn hình, THEN Ứng dụng shall hiện thông báo lỗi thay vì mở Lớp phủ.
- **REQ-87 (OKR-1) — Độ giống Zalo:** WHEN Người chụp duyệt danh sách kiểm cạnh Zalo PC 26.12.10, Ứng dụng shall khớp mọi mục đã quan sát, lệch tối đa 1 px.
- **REQ-88 (OKR-2) — Nhẹ khi chờ:** WHILE Ứng dụng ở Trạng thái chờ, Ứng dụng shall dùng tổng bộ nhớ làm việc tối đa 100 MB.
- **REQ-89 (OKR-3) — Nhanh khi chụp:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall hiện Lớp phủ cùng Ảnh đóng băng trong tối đa 300 ms.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **S1** | Chụp vùng và Copy, chạy nền có biểu tượng Khay | REQ-01, 02, 05, 07, 08, 09, 17, 19, 20, 24 đến 40, 67, 69, 70, 71, 80, 81, 82, 83, 85, 86, 88, 89 (REQ-27 đã bỏ) | INV-1 đến INV-6 | OKR-2, OKR-3 |
| **S2** | Chú thích và Lưu | REQ-41 đến 66, 68, 72 đến 79, 84 | INV-5, INV-6 | — |
| **S3** | Sống cùng Windows: Cài đặt, đổi phím, khởi động cùng Windows | REQ-03, 04, 06, 10 đến 16, 18, 21, 22, 23 | INV-4 | — |
| **S4** | Đối chiếu cạnh Zalo đến khi đạt Excellent | REQ-87 | INV-2 | OKR-1 |

## Done when

- S1 đến S4 đều được nghiệm thu trên Windows 11.
- Danh sách kiểm OKR-1 khớp mọi mục, lệch tối đa 1 px (OKR-1).
- Đo trên bản dựng cuối: tối đa 100 MB khi chờ (OKR-2) và tối đa 300 ms trong 20 lần liên tiếp (OKR-3).
- Khi Zalo tắt, SnapVN vẫn chụp được, và không có kết nối mạng nào (INV-1, INV-5).

## Boundaries

- Non-goal: mọi phần gắn với Zalo (Chia sẻ, Gửi vào My Documents, Gửi vào chat, hai chế độ kèm cửa sổ Zalo).
- Non-goal: OCR (OQ-8), nhiều màn hình (OQ-7).
- Non-goal: Windows 10 trong đợt này; làm sau.
- Non-goal: phát hành ra ngoài máy chủ dự án (OQ-5).

## References

- prd — _bmad-output/epic-chup-man-hinh/prd-epic-chup-man-hinh/prd-epic-chup-man-hinh.md, section Requirements
- design — _bmad-output/epic-chup-man-hinh/ux-epic-snapvn/EXPERIENCE.md
- architecture — _bmad-output/epic-chup-man-hinh/arch-epic-snapvn/arch-epic-snapvn.md

## Notes

- Decision: 2026-12-20 — Đợt đầu chỉ hỗ trợ Windows 11; Windows 10 làm sau (chủ dự án).
- Decision: 2026-12-20 — REQ-47 đổi thành bốn nút (`Thoát`, `Lưu`, `Copy`, `Copy và thoát`) theo UX epic đã duyệt; đã sửa trong PRD.
- Decision: 2026-12-20 — Lấy nguyên bốn story từ bản đồ story trong PRD.
- Parked: Windows 10 — đo OKR-2 và OKR-3 trên Windows 10 khi có máy (arch T-1).
- Decision: 2026-12-21 — Epic hoàn thành trên Windows 11: S1–S4 xong, chủ dự án duyệt OKR-1 và kiểm tự khởi động.
