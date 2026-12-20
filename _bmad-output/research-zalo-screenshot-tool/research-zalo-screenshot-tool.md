---
title: 'competitive research: Zalo PC screenshot tool'
type: 'competitive'
topic: 'Zalo PC screenshot tool'
decision: 'Chốt đặc tả bản chụp màn hình độc lập giống Zalo PC (chỉ khác phím tắt) và quyết định tự làm hay dùng công cụ có sẵn'
source: 'native run'
status: complete
preset: 'standard'
validation: 'normal'
created: '2026-12-18'
updated: '2026-12-20'
verified: 7
unverified: 15
---

# competitive research: Zalo PC screenshot tool

**Decision this research serves:** Chốt đặc tả bản chụp màn hình độc lập giống Zalo PC (chỉ khác phím tắt) và quyết định tự làm hay dùng công cụ có sẵn.

> **Đào sâu (Deepen) 2026-12-20:** vòng quan sát bổ sung trên Zalo PC 26.12.10 (bản Zalo tự cập nhật, bạn chọn làm chuẩn mới) đã khoá số đo pixel, mã màu, thời gian và các hành vi còn thiếu. Kết quả ở mục 1.6, nguồn [22], và trong [danh sách kiểm OKR-1](okr1-checklist.md). Kết luận không đổi: tự làm. Có ba đính chính so với vòng đầu (mục 1.6). Cũng trong ngày này bạn chốt: tự làm luôn, không thử Snipaste hay ShareX; Phím chụp Ctrl+Alt+Z; tên ứng dụng SnapVN.

> **Cập nhật phạm vi (2026-12-18, theo bạn):** bản độc lập chỉ tập trung vào phần chụp màn hình. Mọi phần gắn với Zalo đều bỏ: ba nút Chia sẻ, Gửi vào My Documents, Gửi vào cửa sổ chat, hai chế độ kèm/không kèm cửa sổ Zalo, và việc chuyển sang màn hình Zalo sau khi chụp. Nút OCR cũng bỏ hẳn. Phím tắt vào công cụ là Ctrl+Alt+Z.

## Tóm tắt điều hành

**Khuyến nghị: tự làm một công cụ chụp màn hình độc lập, giống phần chụp của Zalo và bỏ mọi thứ gắn với Zalo, đúng như bạn vừa chốt. Nếu chỉ cần "khỏi mở Zalo", Snipaste hoặc ShareX dùng được ngay hôm nay.**

Bốn phát hiện dẫn tới kết luận đó:

1. **Đặc tả phần chụp đã đủ để bắt tay thiết kế.** Lớp phủ, vùng chọn 8 tay nắm, bảng công cụ 7 mục (giữ 6), thanh hành động 6 nút (giữ 3), màu và nét mặc định, hộp thoại Lưu đều được quan sát trực tiếp trên Zalo 26.11.12 [1][4][5][6][7]. Phím tắt mặc định khớp với hai bài web [10][11].
2. **Công cụ có sẵn đáp ứng được chức năng, nhưng chưa ai đo được độ giống.** Snipaste, Flameshot và ShareX đều nêu đủ chữ, bút, hình, làm mờ [17][18][19]. Không trang chính thức nào mô tả bố cục sau khi chọn vùng, và Lightshot không liệt kê công cụ nào [20]. Thứ chắc chắn chỉ tự làm mới có được là giao diện giống hệt, đúng điều bạn yêu cầu.
3. **Phần gắn với Zalo đã được cắt, OCR bỏ hẳn và phím vào là Ctrl+Alt+Z (xem cập nhật phạm vi ở trên); còn hai việc nhỏ cần quyết.** Enter làm gì khi không còn "Gửi vào chat" [5]. Và vỏ ứng dụng (biểu tượng khay, đổi phím tắt, chạy nền) phải tự thêm: hiện nay Zalo làm phần này, vì công cụ chụp là tiến trình ZaloCap.exe do Zalo chính khởi chạy [2][3].
4. **Điều khoản Zalo không cấm công cụ chụp tự viết, nhưng cấm ứng dụng giả mạo và cách dùng tên, dấu hiệu gây nhầm lẫn [21].** Hướng đi an toàn là giống bố cục và hành vi, còn tên và icon thì làm lại (R3). Đây là cách đọc của mình, không phải tư vấn pháp lý.

**Lưu ý lớn nhất:** số đo pixel, mã màu, phông chữ mới là ước lượng bằng mắt, và còn nhiều hành vi chưa thấy (đổi cỡ vùng chọn, Shift giữ-và-di chuyển, tự bắt cửa sổ, nhiều màn hình, DPI khác, Copy xong có đóng lớp phủ không). Giả thuyết H1 ("không công cụ nào thay được") chưa bị bác, cũng chưa được chứng minh.

## 1. Tính năng và hành vi của công cụ chụp

Cách quan sát và quy ước:

- **Cách làm:** mình điều khiển Zalo PC đã cài trên máy bạn (bản 26.11.12) bằng computer-use, trên desktop trống, không mở hội thoại, không bấm Gửi, Chia sẻ, Copy hay OCR, không lưu file, và thoát lớp phủ bằng ESC.
- **Đơn vị:** điểm CSS (màn hình 2560 px ngang, khoảng 150% DPI); số đo là ước lượng bằng mắt, trừ khi ghi khác.
- **Tác dụng phụ:** lúc thử menu mình đổi chế độ chụp mặc định, rồi đã trả lại như ban đầu.
- **Phạm vi:** các mục giá và định vị đã lược theo kế hoạch được duyệt. Các mục gắn với Zalo ghi *bỏ khỏi phạm vi* sau quyết định của bạn; mình vẫn ghi lại vì đó là phần đã quan sát.

### 1.1 Cách vào và kiến trúc

| Phát hiện | Nguồn | Độ tin cậy |
|---|---|---|
| Nút chụp nằm trong thanh công cụ ô soạn tin, có mũi tên thả xuống với hai chế độ: "Chụp kèm với cửa sổ Zalo (Alt + Ctrl + S)" và "Chụp KHÔNG kèm cửa sổ Zalo (Ctrl + Alt + A)". Chế độ đang chọn có dấu tick. Biểu tượng nút là ô nét đứt, có chữ "Z" khi chọn chế độ kèm. Nút này và hai chế độ bị *bỏ khỏi phạm vi*: bản độc lập vào bằng một phím tắt | [1] | đã kiểm chứng (verified) |
| Chọn một mục trong menu vừa đặt chế độ mặc định vừa bật chụp ngay. Đây là đính chính một nhận định ban đầu của mình, vốn sai vì lúc đó ZaloCap bị kẹt | [1] | cao, quan sát một lần |
| Phím tắt đổi được ở Cài đặt, tab Tiện ích: mỗi phím gồm ô tick Ctrl, Alt, Shift cộng một phím. Mặc định Ctrl+Alt+S và Ctrl+Alt+A khớp bài web 2021 (cả hai phím) và bài web 2026 (phím kèm cửa sổ Zalo) | [2][10][11] | đã kiểm chứng (verified) |
| Việc chụp do tiến trình riêng ZaloCap.exe (thư mục plugins\capture) đảm nhiệm. Zalo chính khởi chạy nó khi Zalo mở; nó giữ hai cửa sổ thu nhỏ tên "ZaloCap" khi chưa chụp. Lớp phủ là cửa sổ popup luôn nằm trên cùng | [3] | đã kiểm chứng (verified): hai phép đo độc lập (danh sách tiến trình, danh sách cửa sổ) |

### 1.2 Lớp phủ và vùng chọn

| Phát hiện | Nguồn | Độ tin cậy |
|---|---|---|
| Màn hình bị đóng băng thành ảnh tĩnh, phủ lớp tối trong mờ, quanh mép có viền nâu cam dày khoảng 3 px | [4] | cao (hiện tượng), trung bình (số đo) |
| Hộp gợi ý ở giữa mép trên, nền xám tối trong mờ, chữ trắng: "Nhấn và kéo chuột để chọn vùng màn hình cần chụp", "Giữ Shift và di chuột để di chuyển hình", một dòng "Mẹo" và dòng lớn "Nhấn ESC để thoát". Dòng "Mẹo" đổi giữa các lần bật (đã thấy "Bấm Alt+A để về mũi tên" và "Bấm Alt+T để ghi chú"). Hộp biến mất sau vài giây (chưa đo thời gian) | [4] | cao (nội dung), trung bình (mẹo xoay vòng: hai lần quan sát) |
| Lúc kéo chọn có kính lúp đi theo con trỏ: hiện toạ độ theo điểm ảnh vật lý dạng "(x,y)" (đã thấy "(1143,867)") và ô phóng đại điểm ảnh có chữ thập xanh. Không thấy nhãn "rộng × cao" nào | [4] | trung bình (chưa mô tả được hình dạng chi tiết của kính lúp) |
| Vùng chọn sáng bình thường, viền xanh dương nét đứt mảnh, 8 tay nắm tròn xanh (4 góc, 4 giữa cạnh) | [4] | trung bình (đọc từ ảnh phóng to) |
| Chế độ "kèm": ảnh đóng băng gồm cả cửa sổ Zalo. Chế độ "không kèm": cửa sổ Zalo ẩn đi trong lúc chụp và hiện lại ngay khi thoát. Cả hai chế độ *bỏ khỏi phạm vi*; bản độc lập chỉ cần ảnh đóng băng của màn hình | [1][4] | cao |

### 1.3 Bảng công cụ và thanh hành động

| Phát hiện | Nguồn | Độ tin cậy |
|---|---|---|
| Bảng công cụ dọc nằm sát bên phải vùng chọn, căn đáy, nền xám than bo góc. Từ trên xuống: OCR (chấm đỏ "mới", bong bóng "Chọn và sao chép văn bản dễ dàng"; *bỏ khỏi phạm vi*), Chú thích (Alt+T), Vẽ (Alt+D), Vẽ hình, Làm mờ (Alt+B), Chọn màu và nét vẽ, Undo (Ctrl+Z) | [5] | cao |
| "Vẽ hình" mở khay ngang với 4 hình: chữ nhật, mũi tên, elip, đường thẳng; biểu tượng nút đổi theo hình vừa chọn. "Chọn màu, nét vẽ" mở khay 4 màu tròn theo thứ tự đỏ (đang chọn), xanh lá, xanh dương, đen, cùng thanh trượt cỡ nét. Công cụ đang chọn có nền đen, biểu tượng xanh dương; ngay sau khi chọn vùng, công cụ Vẽ (bút) đang được chọn | [5] | cao |
| Vùng chọn sát mép dưới phải: bảng công cụ chuyển sang bên trái vùng chọn (vẫn căn đáy), thanh hành động vẫn nằm dưới, căn phải, và đè lên thanh taskbar | [8] | cao, quan sát một lần |
| Thanh hành động ngang nằm dưới vùng chọn, căn phải: Thoát (ESC), Chia sẻ, Gửi vào My Documents, Lưu (Ctrl+S), Copy (Ctrl+C), dấu ✓ xanh lá "Gửi vào cửa sổ chat (Enter)". Ba nút gắn với Zalo (Chia sẻ, Gửi vào My Documents, Gửi vào chat) *bỏ khỏi phạm vi* | [5] | cao (nhãn), trung bình (hành vi suy từ nhãn) |

### 1.4 Chú thích, lưu và thoát

| Phát hiện | Nguồn | Độ tin cậy |
|---|---|---|
| Màu mặc định đỏ thuần; nét khoảng 2 đến 3 px; hình chữ nhật rỗng, góc vuông; mũi tên có đầu tam giác đặc; bút vẽ tự do theo đường chuột | [6] | cao (kiểu), trung bình (số đo) |
| Chữ: bấm vào vùng chọn tạo ô nhập viền trắng mảnh, con trỏ xanh; chữ có màu đang chọn, phông sans thường, cao khoảng 30 px; sau khi chốt có nền hộp trắng trong mờ phía sau | [6] | cao (kiểu), trung bình (số đo) |
| Làm mờ là khảm ô vuông (pixelate) phủ đúng vùng kéo, khối khoảng 8 px | [6] | cao (kiểu), thấp (cỡ khối) |
| Ctrl+S mở hộp thoại Save as của Windows: thư mục Documents, tên `screenshot_<số giây Unix>`, kiểu PNG. Bấm Cancel thì quay lại lớp phủ, chú thích còn nguyên | [7] | cao |
| ESC thoát ngay, không hỏi xác nhận kể cả khi đã có chú thích; cửa sổ Zalo hiện lại | [7] | cao |

### 1.5 Chưa quan sát được (vòng đầu)

Phần lớn mục dưới đây đã được trả lời ở mục 1.6. Còn lại: nhiều màn hình, DPI khác 150%, và Alt+T, Alt+D, Alt+R gõ bằng phím.

- Đổi cỡ và di chuyển vùng chọn bằng tay nắm, Shift giữ-và-di chuyển, Alt+A, Undo, tự bắt cửa sổ khi rê chuột, nhiều màn hình, DPI khác 150%.
- Số đo pixel chính xác, mã màu hex, phông chữ gốc, kích thước kính lúp, thời gian hộp gợi ý.
- Hành vi sau khi bấm Copy hoặc Lưu xong (có đóng lớp phủ không): cố ý không bấm vì sẽ thay đổi dữ liệu của bạn. Hành vi của OCR cũng chưa thử, và nay đã bỏ khỏi phạm vi.

### 1.6 Vòng quan sát bổ sung (Deepen, 2026-12-20, Zalo PC 26.12.10)

Số đo lấy thẳng từ ảnh thô lưu cục bộ, đơn vị px vật lý ở 150% DPI. Chi tiết từng claim nằm ở [digest r2](digests/feature-teardown-r2-1.md), ảnh nằm ở `imports/obs-r2/`.

| Phát hiện | Nguồn | Độ tin cậy |
|---|---|---|
| Lớp phủ phủ xám khoảng #333333, độ mờ 50% (ra = 0,5 x vào + 26). **Không có viền quanh mép**: "viền nâu cam" ở [4] là khung của công cụ computer-use, bác bỏ | [22] | cao, đo pixel |
| Hộp gợi ý 619x225 px, cách đỉnh 32 px, căn giữa, nền khoảng #323232 (độ mờ khoảng 75%). Hộp ẩn đột ngột sau **5,0 giây**. Mẹo chọn ngẫu nhiên trong ít nhất 5 câu (Alt+A, C, R, T, D) | [22] | cao |
| Không tự bắt cửa sổ khi rê chuột. Bấm mà không kéo thì không tạo Vùng chọn. Giữ Shift không dời Vùng chọn | [22] | cao; riêng Shift ở mức trung bình |
| Viền Vùng chọn nét đứt 2 px (nét 4, cách 2), #0068FF. 8 Tay nắm tròn 8 px. Kính lúp 129x129, phóng 4 lần, nằm trên bên phải con trỏ, có nhãn toạ độ "(x,y)" theo px vật lý trên nền #2B2B2B; không có nhãn rộng x cao | [22] | cao |
| Bảng công cụ và Thanh hành động nền #222222, ô 68 px, cách Vùng chọn 5 px. Ô đang chọn nền #000000, icon #0068FF. Tick xác nhận #00B64D. Bảng phụ trắng rộng 272 px. Màu có sẵn: #FF0000, #7ED321, #0000FF, #000000 | [22] | cao |
| Nét mặc định #FF0000 dày khoảng 4 px, góc bo nhẹ. Bút kéo ra ngoài Vùng chọn thì nét dừng ở mép. Làm mờ là cọ khảm 8x8 px khớp lưới màn hình, chỉ tác động lên ảnh | [22] | cao |
| Chữ: khung nhập viền #ECECEC. **Enter khi đang gõ là xuống dòng**, không gửi gì. Chốt chữ thì nền vàng nhạt khoảng #F2F2C2, độ mờ khoảng 67% | [22] | cao |
| Đổi cỡ bằng Tay nắm giữ nguyên Dấu vẽ. Ctrl+Z bỏ Dấu vẽ cuối. Alt+A, Alt+C, Alt+B đổi công cụ | [22] | cao |
| **Copy và Lưu xong đều đóng Lớp phủ.** Ảnh ra không có viền, cỡ tính cả hai mép. PNG 24 bit ghi 144 dpi | [22] | cao |
| Độ trễ mở Lớp phủ 159 đến 193 ms (Ctrl+Alt+S), 359 đến 386 ms khi phải ẩn cửa sổ Zalo. `ZaloCap.exe` dùng khoảng 21 MB lúc chờ, khoảng 80 MB sau một lần chụp | [22] | cao (độ trễ), trung bình (bộ nhớ, đo một lần) |
| Phím chụp chỉ chạy sau khi đăng nhập Zalo. `ZaloCap.exe` là ứng dụng Qt5 | [22] | cao |

## 2. Quỹ đạo phiên bản

Không tìm thấy release notes chính thức của công cụ chụp, nên chiều này mỏng.

- Chỉ ghim được bản đang cài, 26.11.12, làm chuẩn tham chiếu [3]. Ngày 2026-12-20 Zalo đã tự cập nhật lên 26.12.10 (`ZaloCap.exe` build 2026-12-03, lớn hơn 3.072 byte); bạn chọn 26.12.10 làm chuẩn mới [22].
- Phím tắt mặc định ổn định từ bài 2021 đến bài 2026 và bản đang cài [10][11][2].
- Bài 2021 chỉ nêu hai công cụ chỉnh sửa (chèn chữ, vẽ) rồi dấu "..." mà không liệt kê tiếp, nên không thể kết luận bảng công cụ hiện tại là phần mở rộng so với 2021 [11][5].
- Ba tin 2026 dưới đây không nhắc công cụ chụp [12][13][14]. Nút OCR trong lớp phủ mang chấm đỏ "mới" [5]; việc nó cùng nguồn gốc với tính năng AI chép chữ từ ảnh chỉ là suy luận của mình, chưa có nguồn nối.

| Phát hiện | Nguồn | Độ tin cậy |
|---|---|---|
| Bản cập nhật tháng 12/2026 của Zalo PC có dịch tin nhắn bằng AI và "AI Sao chép chữ từ ảnh" (mở ảnh trong chat, chọn chữ rồi copy); bài không nhắc công cụ chụp | [12] | trung bình, chưa kiểm (unverified) |
| Tính năng chép chữ từ ảnh có từ tháng 4/2026; bài mô tả bằng thao tác kiểu điện thoại, không rõ bản PC | [13] | trung bình, chưa kiểm (unverified) |
| Zalo PC có công cụ đồng bộ và sao lưu tin nhắn sang điện thoại; Zalo chặn chụp màn hình ảnh đại diện (bài mô tả theo ngữ cảnh điện thoại) | [14] | trung bình, chưa kiểm (unverified) |

## 3. Tiếng nói người dùng

Dữ liệu công khai mỏng. Không tìm thấy nguồn nào người dùng phàn nàn riêng về việc phải mở Zalo mới chụp được; chủ đề diễn đàn Tinh tế về Zalo PC nặng máy trả về lỗi 403 nên không đọc được. Nhu cầu này vì vậy là của riêng bạn, và đủ là lý do để làm công cụ, không cần bằng chứng số đông.

| Phát hiện | Nguồn | Độ tin cậy |
|---|---|---|
| Một bài hướng dẫn giải phóng dung lượng nói Zalo PC thường chạy nền để nhận thông báo nên tốn khá nhiều RAM, có thể gây giật trên máy cấu hình thấp. Không có số liệu | [15] | thấp, chưa kiểm (unverified) |
| Bài mẹo năm 2021 khuyên bật "Khởi động cùng máy tính" để Zalo tự mở khi bật máy và không lỡ tin nhắn; không nhắc khay hệ thống. Dòng này chỉ làm bối cảnh cho tuỳ chọn khởi động cùng Windows ở dòng "Vỏ ứng dụng" của bảng đặc tả | [16] | trung bình, chưa kiểm (unverified) |
| Quan sát trực tiếp: lúc mình bắt đầu không có tiến trình Zalo nào chạy. Năm giây sau khi mở, lệnh tasklist (cắt ở 8 dòng nên số tiến trình chỉ là cận dưới) cho thấy ít nhất 8 tiến trình Zalo.exe, 8 dòng đó cộng lại khoảng 1.0 GB bộ nhớ làm việc. Đây là số đo một lần lúc khởi động, chưa phải trạng thái chạy yên | [9] | thấp đến trung bình, chưa kiểm (unverified) |

## 4. Tự làm hay dùng công cụ có sẵn, và điều khoản

### 4.1 Công cụ có sẵn

Thông tin lấy từ trang chính thức của từng công cụ. "Không nêu" nghĩa là trang không nói, chưa chắc công cụ không có.

| Công cụ | Công cụ chú thích trang nêu | Chạy độc lập, phím tắt | Hệ điều hành, giá | Nguồn | Độ tin cậy |
|---|---|---|---|---|---|
| Snipaste | Chữ nhật, elip, đường gấp khúc, mũi tên; bút chì, bút dạ; chữ; khảm (mosaic) và làm mờ Gaussian; tẩy; undo và redo | Bấm F1 để chụp, F3 để ghim; phím tắt tuỳ chỉnh được; có bản portable | Windows, macOS, Linux; miễn phí cho cá nhân, dùng cho doanh nghiệp từ bản 2.0 cần giấy phép trả phí | [17] | cao (nguồn chính thức), chưa kiểm (unverified) |
| Flameshot | Mũi tên, tô sáng chữ, làm mờ hoặc pixelate, chữ, vẽ, viền chữ nhật hoặc tròn, số đếm, hộp tô màu; undo không nêu | Phím tắt cấu hình được; có dòng lệnh | Windows 64-bit, macOS, Linux; miễn phí, mã nguồn mở (GPL v3 theo logo trên trang) | [18] | cao, chưa kiểm (unverified) |
| ShareX | Chữ nhật, elip, đường, mũi tên, vẽ tay, chữ, bong bóng thoại, làm mờ, pixelate, phóng to, spotlight và nhiều hơn; undo không nêu | Có bản cài và portable; trang dẫn tới tài liệu phím tắt | Windows; miễn phí, mã nguồn mở, không quảng cáo | [19] | cao, chưa kiểm (unverified) |
| Lightshot | Trang không liệt kê công cụ nào; nói sửa được ngay lúc chụp hoặc sau đó trên trình sửa online | Không nêu | Windows, macOS; tải miễn phí; chân trang ghi bản quyền 2009 đến 2022 | [20] | trung bình, chưa kiểm (unverified) |

Đối chiếu với bảng công cụ của Zalo [17][18][19][20]:

- Chữ, bút, chữ nhật, mũi tên, elip, làm mờ có mặt ở cả ba công cụ đầu.
- "Đường thẳng", Undo và bảng chọn màu, nét chưa phải trang nào cũng nêu; OCR và bố cục sau khi chọn vùng không trang nào nêu.
- Độ tin cậy: cả bốn dòng chỉ có nguồn chính thức. Mình thử đọc một trang bên thứ ba về Flameshot nhưng bị từ chối truy cập, nên chưa có nguồn độc lập thứ hai và giữ mức "chưa kiểm".
- **Kết luận H1:** phần chức năng yếu đi (ba công cụ miễn phí đáp ứng đủ bộ chú thích cốt lõi); phần "đủ giống giao diện và hành vi" chưa có bằng chứng cả hai phía; vế "Zalo cho chạy công cụ chụp độc lập" không còn cần thử vì bạn chốt không dùng thành phần nào của Zalo.

### 4.2 Điều khoản sử dụng của Zalo

Đọc trang chính thức hai lần (một lần qua trợ lý đọc trang, một lần mình tự đọc lại điều khoản trích dẫn bằng trình duyệt): 18 điều, cập nhật lần cuối 28/08/2026, hiệu lực từ 05/09/2026 [21].

- Điều 4.1, 4.4, 4.5 cấm sao chép, tái tạo, tạo phiên bản phái sinh, thiết kế lại, biên dịch, tháo gỡ, sửa đổi và can thiệp cơ chế vận hành của "Dịch Vụ". Điều 2.7 định nghĩa Dịch Vụ là dịch vụ trên Internet (nhắn tin, gọi và các tính năng đi kèm); trang không nói gộp phần mềm cài trên máy [21].
- Điều 4.7 cấm đăng nhập và dùng Dịch Vụ bằng phần mềm bên thứ ba. Một công cụ chụp độc lập không đăng nhập hay gọi Dịch Vụ nên nằm ngoài điều này, theo cách đọc của mình [21].
- Điều 4.8 cấm ứng dụng giả mạo Dịch Vụ và việc dùng định danh, nhãn hiệu, nội dung liên quan theo cách gây nhầm lẫn về liên hệ với Zalo. Điều 9 nói nhãn hiệu và đối tượng sở hữu trí tuệ thuộc hoặc được cấp phép cho VNG. Điều 4.3 cấm gỡ thông báo sở hữu trí tuệ [21].
- Không có điều riêng về giao diện hay "look and feel", và không nhắc dịch ngược theo tên (Điều 4.4 là điều gần nhất). Điều 1.2 gộp thêm quy định ở zalo.me/ott và help.zalo.me, mình chưa đọc [21].
- Cách đọc của mình, không phải tư vấn pháp lý: nếu tự viết mã, vẽ lại icon và đổi tên (xem R3) thì rủi ro thấp cho dùng cá nhân. Giao diện giống hệt là vùng xám chưa được điều khoản nói tới; nếu phát hành rộng, nên hỏi người có chuyên môn pháp lý.

## Phát hiện liên chiều

- **Nút thắt là kiến trúc, không phải cài đặt, và bản độc lập gỡ được nó.** ZaloCap do Zalo chính khởi chạy [3], và Zalo vừa mở đã dùng ít nhất khoảng 1.0 GB bộ nhớ ở 8 tiến trình đầu tiên [9]; bài web cũng nói Zalo chạy nền tốn RAM [15]. Bản độc lập tách hẳn khỏi Zalo nên không mang theo cái giá đó.
- **Phần không thể sao chép đã được quyết; phần còn lại chỉ lộ ra khi ghép phân tích tính năng (teardown) với yêu cầu chạy độc lập.** Ba nút và hai chế độ gắn với Zalo [1][5], cùng OCR, đã bỏ. Còn lại là những việc Zalo làm hộ mà bản độc lập phải tự làm: vỏ ứng dụng (khay, đổi phím tắt, chạy nền) [2][3] và Enter làm gì [5].
- **Giao diện giống hệt vừa là lý do tự làm, vừa là nơi rủi ro điều khoản dồn về.** Công cụ có sẵn đã đáp ứng chức năng [17][18][19], nên khoảng cách còn lại chỉ là giao diện; chính giao diện lại gần nhất với Điều 4.8 và Điều 9 [21].

## Bằng chứng phản biện

Không có mục này: red-team tắt theo kế hoạch đã duyệt. Phản biện mạnh nhất mình tự thấy: Snipaste hoặc ShareX có thể đã đủ giống với bạn, và chưa ai thử; xem R1 và Q5.

## Khuyến nghị

| # | Khuyến nghị | Gắn với | Cơ sở độ tin cậy |
|---|---|---|---|
| R1 | Tự làm công cụ độc lập, chỉ phần chụp, giữ mục tiêu giống bố cục và hành vi của Zalo. Trong lúc chờ, dùng tạm Snipaste với phím tắt riêng. Nếu thử Snipaste hoặc ShareX khoảng một giờ cạnh Zalo mà bạn thấy đủ giống thì dừng tự làm | Quyết định tự làm hay dùng sẵn; mục phương án thay thế của brief hoặc PRD epic (John) | Chức năng: cao [17][18][19]. Vế "không công cụ nào đủ giống": thấp, vì không nguồn nào mô tả bố cục [17][18][19][20]; kết luận dựa vào yêu cầu "giống 100%" của bạn |
| R2 | Dùng bảng đặc tả ngay dưới làm yêu cầu gốc. Phạm vi đã chốt: chỉ phần chụp, không OCR, phím vào Ctrl+Alt+Z. Còn hai việc cần quyết: Enter làm gì, và vỏ ứng dụng (khay, đổi phím tắt, khởi động cùng Windows) | PRD epic (John): yêu cầu; UX (Sally): bố cục | Cao cho phần quan sát [1][4][5][6][7]; trung bình cho số đo vì là ước lượng bằng mắt |
| R3 | Hàng rào sở hữu trí tuệ: vẽ lại icon từ quan sát và không lấy file của Zalo; đặt tên không có "Zalo" và không dùng chữ Z hay logo của Zalo; không đăng nhập hay gọi Dịch Vụ Zalo; hỏi người có chuyên môn pháp lý trước khi phát hành rộng | Ràng buộc phi chức năng của PRD | Điều khoản đã đọc hai lần, đã kiểm chứng (verified) [21]; phần diễn giải là của mình, luật sở hữu trí tuệ Việt Nam chưa nghiên cứu |
| R4 | Kiến trúc nhẹ: tiến trình nền nhỏ, phím tắt toàn cục, cửa sổ phủ luôn nằm trên cùng, giống cách ZaloCap làm [3]; đặt mục tiêu nhẹ hơn nhiều so với ít nhất khoảng 1.0 GB lúc Zalo khởi động [9]. Chưa chọn công nghệ vì ngoài phạm vi nghiên cứu này | Ràng buộc kiến trúc (Winston) | Cấu trúc: cao [3]; con số bộ nhớ: thấp (một lần đo lúc khởi động) |
| R5 | Chạy thêm một vòng quan sát có ảnh chụp thô lưu cục bộ để khoá số đo pixel, mã màu, phông chữ, các hành vi chưa thấy (mục 1.5), trước khi giao Sally chốt UX | UX (Sally); độ chính xác của PRD | Hiện chỉ là ước lượng bằng mắt |

### Đặc tả rút gọn cho bản độc lập (R2)

| Hạng mục | Zalo PC 26.11.12 | Bản độc lập |
|---|---|---|
| Phím vào | Ctrl+Alt+S (kèm cửa sổ Zalo), Ctrl+Alt+A (không kèm); đổi được trong Cài đặt; chỉ chạy khi đã đăng nhập [1][2][22] | Ctrl+Alt+Z (bạn chốt 2026-12-18, nhắc lại 2026-12-20), đổi được trong cài đặt; không còn hai chế độ |
| Chế độ kèm hoặc không kèm cửa sổ Zalo | Có hai chế độ [1] | Bỏ (quyết định của bạn) |
| Lớp phủ | Ảnh đóng băng phủ xám #333333 độ mờ 50%, không viền; hộp gợi ý ẩn sau 5 giây, mẹo ngẫu nhiên; kính lúp 129 px phóng 4 lần, toạ độ px vật lý [4][22] | Giữ nguyên hành vi và bố cục |
| Vùng chọn | Viền nét đứt 2 px #0068FF, 8 tay nắm tròn 8 px; đổi cỡ bằng tay nắm; không tự bắt cửa sổ [4][22] | Giữ nguyên |
| Bảng công cụ | OCR, Chú thích, Vẽ, Vẽ hình, Làm mờ, Chọn màu và nét, Undo; phím Alt+T, Alt+D, Alt+B, Ctrl+Z [5] | Giữ sáu mục chú thích; bỏ OCR (quyết định của bạn) |
| Thanh hành động | Thoát, Chia sẻ, Gửi vào My Documents, Lưu, Copy, Gửi vào chat; Enter gắn với Gửi vào chat [5][22] | Giữ Thoát, Lưu, Copy; bỏ ba nút gắn với Zalo; Enter là Copy rồi thoát (PRD đã chốt) |
| Chú thích | #FF0000, khoảng 4 px vật lý, góc bo nhẹ; mũi tên tam giác đặc; chữ hoa cao khoảng 35 px, Enter xuống dòng, nền vàng nhạt khi chốt; khảm 8x8 px [6][22] | Giữ; số đo trong danh sách kiểm OKR-1 |
| Lưu và thoát | Save as vào Documents, `screenshot_<giây Unix>`, PNG; Lưu xong và Copy đều đóng Lớp phủ; ESC thoát ngay [7][22] | Giữ |
| Vỏ ứng dụng | Do Zalo cung cấp: tiến trình nền khởi chạy cùng Zalo, cửa sổ Cài đặt đổi phím [2][3] | Phải tự có: biểu tượng khay, cửa sổ đổi phím tắt (ô tick Ctrl, Alt, Shift cộng một phím như Zalo), chạy nền, tuỳ chọn khởi động cùng Windows [16], nút thoát ứng dụng |
| Nhận diện | Tên, logo, icon của Zalo | Tên SnapVN (bạn chốt 2026-12-20); vẽ lại icon từ quan sát (R3) |

## Câu hỏi mở

| # | Câu hỏi | Vì sao quan trọng | Cần gì để trả lời |
|---|---|---|---|
| Q1 | Phím tắt chụp có chạy khi Zalo chỉ nằm khay, cửa sổ đã đóng không? | Dùng để thử phương án "để Zalo nằm khay" | Đã đóng: bạn chốt bản độc lập không dùng Zalo, không cần thử |
| Q2 | ZaloCap.exe có chạy riêng khi không có Zalo chính không? | Là vế thứ hai của điều kiện bác H1 [3], nay không cần thử | Đã đóng: bạn chốt không dùng thành phần nào của Zalo, nên cũng tránh được Điều 4.1 và 4.4 [21] |
| Q3 | Số đo pixel, mã màu, phông chữ, khoảng cách, cỡ kính lúp | Khoá UX cho "giống 100%" (R5) | Đã đóng 2026-12-20: đo ở mục 1.6 [22]; còn phông chữ gốc (mới nhận bằng mắt là giống Segoe UI) |
| Q4 | Hành vi chưa thấy: đổi cỡ, di chuyển vùng chọn, Shift giữ-và-di chuyển, Alt+A, Undo, tự bắt cửa sổ, nhiều màn hình, DPI khác, và Copy hoặc Lưu xong có đóng lớp phủ không | Chưa có thì đặc tả còn lỗ hổng hành vi | Phần lớn đã đóng 2026-12-20 [22]. Còn mở: nhiều màn hình, DPI khác 150%, Alt+T, Alt+D, Alt+R gõ bằng phím, và thao tác mà dòng gợi ý "Giữ Shift…" muốn nói |
| Q5 | Công cụ có sẵn giống Zalo đến đâu về bố cục và hành vi? | Quyết định R1 [17][18][19][20] | Đã đóng 2026-12-20: bạn chọn tự làm luôn, không thử |
| Q6 | Lịch sử phiên bản của công cụ chụp | Biết khi nào đặc tả lỗi thời [11][12] | Không có release notes chính thức. Chuẩn đã chuyển sang 26.12.10 [22]; sau mỗi lần Zalo cập nhật thì chụp lại lớp phủ để so |
| Q7 | Quy định bổ sung ở zalo.me/ott và help.zalo.me, và luật sở hữu trí tuệ Việt Nam về giao diện giống nhau | Rủi ro khi phát hành rộng [21] | Đọc hai trang đó; hỏi người có chuyên môn pháp lý; ngoài phạm vi của mình |
| Q8 | Mức dùng RAM của Zalo khi chạy yên (mới đo lúc khởi động) | Độ lớn của lý do tách công cụ [9][15] | Đo lại sau vài phút Zalo chạy yên; ít quan trọng hơn sau quyết định tách hẳn |
| Q9 | Ctrl+Alt+Z có bị phần mềm khác trên máy bạn chiếm không? | Nếu phím bị chiếm thì công cụ không bắt được phím | Thử khi có bản chạy thử: bấm Ctrl+Alt+Z và xem công cụ có bắt được không; nếu không, đổi phím trong cài đặt |

## Phụ lục nguồn

Nguồn [1] đến [9] và [22] là quan sát trực tiếp (mỗi dòng một phát hiện riêng, bằng chứng nằm ở digest); [10] đến [21] là trang web, truy cập ngày 2026-12-18.

| # | Phát hiện nguồn này đỡ | Nhà xuất bản | Ngày | Truy cập | Độ tin cậy |
|---|---|---|---|---|---|
| [1] | Nút chụp, menu hai chế độ, chọn mục bật chụp ngay | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-1.md) | 2026-12-18 | 2026-12-18 | cao, đã kiểm chứng (verified) |
| [2] | Cài đặt phím tắt chụp | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-1.md) | 2026-12-18 | 2026-12-18 | cao, đã kiểm chứng (verified) |
| [3] | ZaloCap.exe là tiến trình riêng do Zalo chính khởi chạy | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-1.md) | 2026-12-18 | 2026-12-18 | cao, đã kiểm chứng (verified) |
| [4] | Lớp phủ, hộp gợi ý, kính lúp, vùng chọn và tay nắm | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-2.md) | 2026-12-18 | 2026-12-18 | cao nội dung, trung bình số đo; chưa kiểm (unverified) |
| [5] | Bảng công cụ dọc và thanh hành động | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-2.md) | 2026-12-18 | 2026-12-18 | cao; chưa kiểm (unverified) |
| [6] | Màu, nét, hình, chữ, pixelate mặc định | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-2.md) | 2026-12-18 | 2026-12-18 | trung bình; chưa kiểm (unverified) |
| [7] | Save as, tên file, ESC | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-2.md) | 2026-12-18 | 2026-12-18 | cao; chưa kiểm (unverified) |
| [8] | Bảng công cụ lật sang trái khi sát mép phải | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-3.md) | 2026-12-18 | 2026-12-18 | cao, một lần; chưa kiểm (unverified) |
| [9] | Số tiến trình và bộ nhớ lúc khởi động (tasklist, cắt ở 8 dòng) | [Zalo PC 26.11.12, quan sát trực tiếp](digests/feature-teardown-r1-3.md) | 2026-12-18 | 2026-12-18 | thấp đến trung bình; chưa kiểm (unverified) |
| [10] | Phím tắt Alt+Ctrl+S trên Windows; luồng chọn vùng rồi lưu; không có chụp cuộn | [CellphoneS (Sforum)](https://cellphones.com.vn/sforum/cach-chup-man-hinh-zalo-tren-may-tinh) | 2026-04-17 | 2026-12-18 | trung bình, đã kiểm chứng (verified) |
| [11] | Hai chế độ kèm và không kèm cửa sổ Zalo với hai phím tắt; công cụ sau chụp gồm chèn chữ và vẽ | [Điện Máy Xanh](https://www.dienmayxanh.com/kinh-nghiem-hay/cach-chup-va-gui-nhanh-man-hinh-bang-zalo-1317695) | 2021-01-18 | 2026-12-18 | trung bình, đã kiểm chứng (verified) |
| [12] | Zalo PC có dịch tin nhắn bằng AI và sao chép chữ từ ảnh (tháng 12/2026) | [CafeF](https://cafef.vn/zalo-gui-thong-bao-moi-den-tat-ca-nguoi-dung-18826121614435575.chn) | 2026-12-16 | 2026-12-18 | trung bình; chưa kiểm (unverified) |
| [13] | Chép chữ từ ảnh bằng AI có từ tháng 4/2026 | [Znews](https://znews.vn/tinh-nang-ai-moi-cap-nhat-tren-zalo-post1644066.html) | 2026-04-16 | 2026-12-18 | trung bình; chưa kiểm (unverified) |
| [14] | Sao lưu tin nhắn sang điện thoại; chặn chụp ảnh đại diện | [CellphoneS (Sforum)](https://cellphones.com.vn/sforum/tinh-nang-moi-cua-zalo-2026) | 2026-11-25 | 2026-12-18 | trung bình; chưa kiểm (unverified) |
| [15] | Zalo PC chạy nền tốn RAM, không số liệu | [Điện Máy Chợ Lớn](https://dienmaycholon.com/kinh-nghiem-mua-sam/zalo-pc-bi-day-dung-luong) | 2026-05-13 | 2026-12-18 | thấp; chưa kiểm (unverified) |
| [16] | Bật "Khởi động cùng máy tính" để Zalo tự mở | [Điện Máy Xanh](https://www.dienmayxanh.com/kinh-nghiem-hay/nhung-thu-thuat-cuc-hay-tren-zalo-co-the-ban-chua-1317647) | 2021-01-18 | 2026-12-18 | trung bình; chưa kiểm (unverified) |
| [17] | Bộ chú thích, phím tắt, hệ điều hành và giá của Snipaste | [Snipaste](https://www.snipaste.com/) | 2026-12-18 (trang trực tiếp, bản quyền 2016 đến 2026) | 2026-12-18 | cao; chưa kiểm (unverified) |
| [18] | Bộ chú thích, hệ điều hành và giấy phép của Flameshot | [Flameshot](https://flameshot.org/) | 2026-12-18 (trang trực tiếp, bản quyền 2017 đến 2026) | 2026-12-18 | cao; chưa kiểm (unverified) |
| [19] | Bộ chú thích, hệ điều hành và giá của ShareX | [ShareX](https://getsharex.com/) | 2026-12-18 (trang trực tiếp, bản quyền 2007 đến 2026) | 2026-12-18 | cao; chưa kiểm (unverified) |
| [20] | Lightshot: không liệt kê công cụ; Windows và macOS; bản quyền 2009 đến 2022 | [Lightshot (Skillbrains)](https://app.prntscr.com/en/) | 2022 (chân trang) | 2026-12-18 | trung bình; chưa kiểm (unverified) |
| [21] | Điều 4.1, 4.3, 4.4, 4.5, 4.7, 4.8 và Điều 9; không có điều riêng về giao diện | [Zalo (VNG), Thỏa thuận sử dụng dịch vụ](https://zalo.vn/dieukhoan/) | 2026-08-28 | 2026-12-18 | cao, đã kiểm chứng (verified) |
| [22] | Đào sâu: số đo pixel, mã màu, thời gian, độ trễ và các hành vi còn thiếu trên bản 26.12.10; đính chính [4] | [Zalo PC 26.12.10, quan sát trực tiếp có ảnh thô](digests/feature-teardown-r2-1.md) | 2026-12-20 | 2026-12-20 | cao, đã kiểm chứng (verified): đo trên ảnh thô |

## Bản đồ độ cũ

Cửa sổ làm mới lấy từ gói competitive: tính năng và hành vi ≤ 3 tháng, tín hiệu quỹ đạo ≤ 6 tháng, tiếng nói người dùng ≤ 12 tháng. Điều khoản không có mức trong gói nên mình đặt 6 tháng. Ngày kiểm lại được tính bằng `recon_kit.py staleness` (tính tới 2026-12-18), gộp theo ngày. Trang công cụ [17] đến [20] là trang trực tiếp, nên mình lấy ngày truy cập làm ngày gốc.

| Kiểm lại vào | Nguồn | Nhóm | Ghi chú |
|---|---|---|---|
| 2021-04-18 (đã quá hạn) | [11], [16] | hành vi, cấu hình | Bài 2021; chỉ để đối chiếu, không dựa vào |
| 2026-07-17 (đã quá hạn) | [10] | hành vi | Bài 2026-04; phím tắt vẫn khớp quan sát hôm nay [1][2] |
| 2026-10-16 (đã quá hạn) | [13] | quỹ đạo | Tin AI, không ảnh hưởng đặc tả |
| 2027-02-28 | [21] | điều khoản | Đọc lại điều khoản và hai trang quy định kèm theo (Q7) |
| 2027-03-18 | [1] đến [9], [17] đến [20] | hành vi, kiến trúc, hiệu năng, tính năng | Chụp lại lớp phủ sau mỗi lần Zalo cập nhật, muộn nhất ngày này; đây là mốc chính của Refresh |
| 2027-03-20 | [22] | hành vi, hiệu năng | Chụp lại sau mỗi lần Zalo cập nhật; danh sách kiểm OKR-1 dựa vào nguồn này |
| 2027-05-13 | [15] | tiếng nói người dùng | |
| 2027-05-25 | [14] | quỹ đạo | |
| 2027-06-16 | [12] | quỹ đạo | |

Bốn nguồn quá hạn đều là đối chiếu phụ, không gánh kết luận nào. Mốc chính cho Refresh (làm mới) hoặc Deepen (đào sâu): 2027-02-28 cho điều khoản, 2027-03-18 cho toàn bộ quan sát trực tiếp.
