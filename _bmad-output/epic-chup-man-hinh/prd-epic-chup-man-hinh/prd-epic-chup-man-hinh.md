---
title: "Công cụ chụp màn hình độc lập trên Windows"
template: prd-epic
label: "Epic PRD"
version: 1.2.0
status: final
created: "2026-12-18"
updated: "2026-12-20"
sources:
  - ../../research-zalo-screenshot-tool/research-zalo-screenshot-tool.md
  - ../../research-zalo-screenshot-tool/claims.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r1-1.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r1-2.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r1-3.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r1-web.md
  - ../../research-zalo-screenshot-tool/digests/build-vs-adopt-r1-1.md
  - ../../research-zalo-screenshot-tool/digests/user-voice-r1-1.md
  - ../../research-zalo-screenshot-tool/digests/version-history-r1-1.md
  - ../../research-zalo-screenshot-tool/digests/feature-teardown-r2-1.md
  - ../../research-zalo-screenshot-tool/okr1-checklist.md
---

# Công cụ chụp màn hình độc lập trên Windows

## Table of Contents

- [Context](#context) — vấn đề, mục tiêu, phương án thay thế, phạm vi, OKR-1 đến OKR-3, thuật ngữ
- [Invariants](#invariants) — INV-1 đến INV-6: độc lập với Zalo, sở hữu trí tuệ, ảnh không rời máy
- [Journeys and flows](#journeys-and-flows) — UJ-1 chụp và Copy, UJ-2 chú thích và Lưu, UJ-3 Cài đặt và khởi động cùng Windows, UJ-4 đối chiếu cạnh Zalo
- [Requirements](#requirements) — REQ-01 đến REQ-89 theo nhóm: Khay, Cài đặt, Lớp phủ, Chọn vùng, Bảng công cụ, Chú thích, Kết quả, Lỗi, Đo lường
- [Rules, edge cases and failure modes](#rules-edge-cases-and-failure-modes) — bảng tình huống lỗi, sơ đồ trạng thái một lần chụp
- [Instrumentation](#instrumentation) — cách đo OKR-1 đến OKR-3
- [Seams](#seams) — Windows, Zalo (chỉ làm chuẩn so sánh), vòng quan sát bổ sung, epic OCR, nhiều màn hình
- [Chunky story slice map](#chunky-story-slice-map) — S1 đến S4, tiêu chí nghiệm thu, ma trận phủ REQ
- [Open questions](#open-questions) — OQ-1 đến OQ-11 (OQ-1, 2, 3, 9, 11 đã đóng; OQ-4 còn icon), bước kế tiếp

## Context

**Vấn đề.** Chụp màn hình kiểu Zalo PC (lớp phủ đóng băng, chọn vùng, chú thích tại chỗ) hiện bắt buộc phải mở Zalo: việc chụp do tiến trình `ZaloCap.exe` đảm nhiệm và Zalo chính khởi chạy nó. Zalo vừa mở đã dùng ít nhất khoảng 1.0 GB ở 8 tiến trình đầu (đo một lần lúc khởi động, độ tin cậy thấp). **Người chụp** cũng là chủ dự án: Windows 11, một màn hình 2560 px ngang, khoảng 150% DPI. Không có tiếng nói công khai nào cùng nhu cầu; nhu cầu của chủ dự án là đủ lý do ([báo cáo nghiên cứu](../../research-zalo-screenshot-tool/research-zalo-screenshot-tool.md), mục 3).

**Mục tiêu.** Một ứng dụng Windows độc lập, nhẹ, chạy nền, bật bằng một phím tắt, có trải nghiệm chụp giống phần chụp của Zalo PC 26.12.10 về giao diện, icon và hành vi. Chỉ khác Phím chụp, tên và logo; icon vẽ lại từ quan sát. Giữ: Lớp phủ đóng băng, Vùng chọn 8 Tay nắm, Kính lúp, Bảng công cụ chú thích, Lưu, Copy, Thoát.

**Đã chốt (2026-12-18).** Chủ dự án quyết: bỏ mọi phần gắn với Zalo; OCR để sau; Enter là Copy rồi thoát; vỏ ứng dụng gồm chạy nền, biểu tượng Khay, cửa sổ đổi Phím chụp và công tắc khởi động cùng Windows; dùng một màn hình; độ giống nhắm Excellent, bộ nhớ và độ trễ nhắm Good; chỉ Phím chụp toàn cục khác Zalo (Ctrl+Alt+S và Ctrl+Alt+A), phím trong Lớp phủ giữ như Zalo (đóng OQ-3); ảnh không rời máy (INV-5).

**Đã chốt (2026-12-20).** Chủ dự án quyết: tự làm luôn, không thử công cụ có sẵn (đóng OQ-11); Phím chụp mặc định Ctrl+Alt+Z (đóng OQ-2); tên Ứng dụng là SnapVN (phần tên của OQ-4); chuẩn so sánh chuyển sang Zalo PC 26.12.10, bản Zalo đã tự cập nhật (đóng OQ-9); Enter khi đang gõ chữ là xuống dòng như Zalo; giữ dòng gợi ý về Shift và để Shift không làm gì, như Zalo.

**Phương án thay thế.** Snipaste, Flameshot và ShareX nêu đủ bộ chú thích cốt lõi (chữ, bút, hình, làm mờ), nhưng không trang chính thức nào mô tả bố cục sau khi chọn vùng, nên chưa ai đo được độ giống. Chỉ tự làm mới bảo đảm giao diện giống hệt. Cổng dừng: nếu chủ dự án thử Snipaste hoặc ShareX khoảng một giờ cạnh Zalo mà thấy đủ giống thì dừng epic này (OQ-11).

**Ngoài phạm vi.** Theo quyết định của chủ dự án: mọi phần gắn với Zalo (ba nút Chia sẻ, Gửi vào My Documents, Gửi vào cửa sổ chat; hai chế độ kèm hoặc không kèm cửa sổ Zalo; chuyển sang Zalo sau khi chụp), OCR (OQ-8) và nhiều màn hình (OQ-7). Giả định ngoài phạm vi vì chưa ai yêu cầu: chụp cuộn (Zalo cũng không có), quay video, ghim ảnh, tải ảnh lên, lịch sử ảnh, tự cập nhật, bộ cài và ký số, macOS và Linux, giao diện bằng ngôn ngữ khác tiếng Việt. [ASSUMPTION: chưa ai yêu cầu]

**Mức rủi ro.** Dùng riêng trên máy của chủ dự án. [ASSUMPTION: chủ dự án chưa nói sẽ chia sẻ] Đưa ra ngoài máy cần xem lại ràng buộc sở hữu trí tuệ (OQ-5).

**Chuẩn tham chiếu.** Zalo PC 26.12.10, chỉ để quan sát và so sánh; lúc chạy Ứng dụng không dùng gì của Zalo (INV-1 đến INV-3). Số đo pixel, mã màu, thời gian và hành vi lấy từ vòng quan sát có ảnh thô ngày 2026-12-20 ([digest r2](../../research-zalo-screenshot-tool/digests/feature-teardown-r2-1.md)); mốc từng mục nằm trong [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md). Đơn vị px là px vật lý ở 150% DPI.

**Kết quả then chốt.** Mốc px của OKR-1 nằm trong danh sách kiểm OKR-1. Zalo mở Lớp phủ trong 159 đến 193 ms và `ZaloCap.exe` dùng khoảng 21 MB lúc chờ, nên OKR-2 và OKR-3 có chuẩn để so; Winston vẫn xác nhận khả thi (OQ-6).

| Kết quả then chốt | Passable | Good | Excellent | Mục tiêu | Đo thế nào |
|---|---|---|---|---|---|
| **OKR-1 — Độ giống Zalo PC 26.12.10** | Đủ chức năng như bảng đặc tả; bố cục gần giống, nhìn kỹ thấy khác | Lệch tối đa 2 px, đúng màu, hành vi chính khớp | Lệch tối đa 1 px, đúng màu và phông chữ đo được, mọi hành vi đã quan sát khớp | **Excellent** (chủ dự án chọn) | Chủ dự án duyệt danh sách kiểm cạnh Zalo, cùng độ phân giải và DPI |
| **OKR-2 — Nhẹ khi chạy nền** | Tối đa 250 MB | Tối đa 100 MB | Tối đa 50 MB | **Good** (chủ dự án giữ) | `tasklist`, tổng bộ nhớ làm việc, 5 phút sau khi khởi động |
| **OKR-3 — Nhanh khi chụp** | Tối đa 500 ms | Tối đa 300 ms | Tối đa 150 ms | **Good** (chủ dự án giữ) | Từ lúc nhấn Phím chụp đến lúc Lớp phủ hiện đủ |

**Thuật ngữ** (mỗi từ một nghĩa, dùng nguyên văn trong yêu cầu). Zalo đặt tên công cụ chữ là `Chú thích` (Alt+T); tài liệu giữ nhãn đó cho công cụ chữ và gọi mọi thứ thêm lên ảnh là **Dấu vẽ**.

| Từ | Nghĩa |
|---|---|
| **Ứng dụng** | Công cụ chụp này, tên SnapVN |
| **Người chụp** | Người dùng Ứng dụng, cũng là chủ dự án |
| **Phím chụp** | Tổ hợp phím toàn cục bắt đầu một lần chụp |
| **Trạng thái chờ** | Ứng dụng chạy nền, Lớp phủ đóng, chờ Phím chụp |
| **Ảnh đóng băng** | Ảnh tĩnh của màn hình chính lúc nhấn Phím chụp |
| **Lớp phủ** | Cửa sổ kín màn hình, luôn nằm trên cùng, hiện Ảnh đóng băng |
| **Hộp gợi ý** | Hộp chữ ở giữa mép trên Lớp phủ |
| **Vùng chọn** | Hình chữ nhật Người chụp kéo trên Lớp phủ |
| **Tay nắm** | Một trong 8 chấm tròn trên viền Vùng chọn |
| **Kính lúp** | Ô phóng đại và toạ độ đi theo con trỏ lúc kéo |
| **Bảng công cụ** | Dải dọc các công cụ chú thích cạnh Vùng chọn |
| **Thanh hành động** | Dải ngang `Thoát`, `Lưu`, `Copy` dưới Vùng chọn |
| **Dải chọn hình, Dải chọn màu** | Hai dải ngang mở ra từ Bảng công cụ |
| **Dấu vẽ** | Một nét bút, hình, ô chữ hoặc ô làm mờ đặt lên Vùng chọn |
| **Ảnh kết quả** | Phần Ảnh đóng băng trong Vùng chọn cùng Dấu vẽ |
| **Khay** | Khu vực biểu tượng của Windows ở thanh taskbar |
| **Cửa sổ Cài đặt** | Cửa sổ đổi Phím chụp và công tắc `Khởi động cùng Windows` |

**Hệ thống chạm tới.** Windows 11: phím tắt toàn cục, Khay, clipboard, hộp thoại Lưu, khởi động cùng đăng nhập, thư mục Documents. Không có hệ thống nào khác lúc chạy. Windows 10 chưa cam kết (OQ-6). [ASSUMPTION: chưa cam kết Windows 10]

## Invariants

- **INV-1 — Độc lập với Zalo:** Ứng dụng shall chạy và chụp được khi không có tiến trình Zalo nào đang chạy.
- **INV-2 — Không dùng tài sản của Zalo:** Ứng dụng shall không chứa file, icon hay ảnh lấy từ bản cài của Zalo.
- **INV-3 — Không gọi dịch vụ Zalo:** Ứng dụng shall không đăng nhập hay gọi Dịch Vụ của Zalo.
- **INV-4 — Nhận diện riêng:** Ứng dụng shall dùng tên, logo và icon không chứa chữ "Zalo", chữ Z hay logo của Zalo.
- **INV-5 — Ảnh không rời máy:** Ứng dụng shall không gửi ảnh chụp hay dữ liệu nào ra khỏi máy qua mạng.
- **INV-6 — Không tự ghi:** Ứng dụng shall không ghi clipboard hay tệp ảnh nào trừ khi Người chụp chọn Copy, Lưu hoặc nhấn Enter. [ASSUMPTION: đề xuất]

## Journeys and flows

**UJ-1 — Người chụp chép một vùng màn hình vào clipboard mà không mở Zalo.** Người chụp bắt đầu khi Zalo tắt và Ứng dụng đang ở Trạng thái chờ, biểu tượng nằm ở Khay.

1. Nhấn Phím chụp. Màn hình đóng băng và tối đi; Hộp gợi ý hiện ở giữa mép trên, có một dòng Mẹo, rồi tự ẩn sau 5 giây. (REQ-24, REQ-25, REQ-26, REQ-28, REQ-29, REQ-30, REQ-31)
2. Nhấn và kéo chuột. Vùng chọn hiện theo con trỏ; Kính lúp đi theo, nêu toạ độ `(x,y)` và ô phóng đại. (REQ-33, REQ-37, REQ-38)
3. Thả chuột. Vùng chọn sáng lên, có viền xanh nét đứt và 8 Tay nắm; kéo Tay nắm để đổi cỡ. (REQ-34, REQ-35, REQ-36, REQ-39)
4. Nhấn Enter. Ảnh vào clipboard, Lớp phủ đóng, bộ nhớ của ảnh được giải phóng. (REQ-67, REQ-69, REQ-70, REQ-71, REQ-80)

Giá trị: Người chụp chọn một vùng 640 × 360 điểm ảnh vật lý, dán vào Word và ra đúng ảnh 640 × 360, trong khi Task Manager không có tiến trình Zalo nào (INV-1). Kết thúc: Ứng dụng về Trạng thái chờ (REQ-83).

Luồng khác:
- Nhấn ESC bất cứ lúc nào: Lớp phủ đóng ngay, không hỏi, kể cả khi đã có Dấu vẽ (REQ-32).
- Nhấn Phím chụp khi Lớp phủ đang mở thì bị bỏ qua; cửa sổ ngoài Ứng dụng giành focus thì Lớp phủ đóng (REQ-81, REQ-82).
- Không chụp được màn hình hoặc clipboard bị khoá: báo lỗi (REQ-85, REQ-86).
- Phím chụp bị ứng dụng khác chiếm: dùng `Chụp ngay` trên Khay (REQ-07, REQ-19, REQ-20).

**UJ-2 — Người chụp chú thích rồi lưu ảnh thành tệp PNG.** Bắt đầu sau bước 3 của UJ-1, khi đã có Vùng chọn.

1. Bảng công cụ hiện sát bên phải Vùng chọn, Thanh hành động hiện bên dưới; công cụ `Vẽ` đã chọn sẵn, màu đỏ. Người chụp rê chuột lên một mục để xem tooltip, rồi khoanh một lỗi bằng bút. (REQ-42, REQ-44, REQ-46, REQ-47, REQ-49, REQ-50, REQ-51, REQ-56, REQ-57, REQ-58)
2. Chọn `Vẽ hình`, chọn mũi tên, kéo từ chỗ trống tới lỗi; chữ nhật, elip và đường thẳng cũng chọn từ dải đó. (REQ-53, REQ-54, REQ-59, REQ-60, REQ-61)
3. Nhấn Alt+T, bấm vào Vùng chọn, gõ "Lỗi ở đây", chốt chữ. (REQ-52, REQ-62, REQ-63, REQ-64)
4. Nhấn Alt+B, kéo che một số điện thoại: vùng đó thành các ô vuông khảm. (REQ-52, REQ-65)
5. Nhấn Ctrl+Z để bỏ nét thừa, rồi Ctrl+S. Hộp thoại Lưu mở ở Documents với tên `screenshot_<số giây Unix>`, kiểu PNG; Người chụp bấm Lưu. (REQ-66, REQ-75, REQ-76, REQ-77, REQ-68, REQ-79)

Giá trị: tệp PNG 640 × 360 trong Documents, mở ra đúng như đã chú thích, số điện thoại không đọc được.

Luồng khác:
- Bấm Cancel trong hộp thoại Lưu: về Lớp phủ, mọi Dấu vẽ còn nguyên; không ghi được tệp: báo lỗi, Lớp phủ còn mở (REQ-78, REQ-84).
- Nhấn Ctrl+C hoặc chọn `Copy`: ảnh kèm Dấu vẽ vào clipboard (REQ-72, REQ-73, REQ-48).
- Đang gõ chữ mà nhấn Enter: xuống dòng, không chép ảnh; đổi công cụ thì chữ được chốt (REQ-74).
- Chọn `Chọn màu và nét vẽ` để đổi màu và cỡ nét; nhấn Alt+A để chọn mũi tên (REQ-55, REQ-41).
- Vùng chọn sát mép phải: Bảng công cụ lật sang trái; sát mép dưới: Thanh hành động đè lên taskbar (REQ-43, REQ-45).

**UJ-3 — Người chụp đặt Phím chụp riêng và để Ứng dụng tự chạy cùng Windows.** Bắt đầu khi Người chụp vừa mở Ứng dụng lần đầu.

1. Ứng dụng chạy nền, biểu tượng hiện ở Khay, thông báo nêu Phím chụp mặc định. (REQ-01, REQ-03, REQ-05, REQ-17)
2. Mở menu Khay, chọn `Cài đặt`: Cửa sổ Cài đặt mở. (REQ-06, REQ-10)
3. Tick Ctrl và Alt, nhập một phím mới, lưu: Phím chụp mới dùng ngay. (REQ-11, REQ-12, REQ-18)
4. Bật `Khởi động cùng Windows`. (REQ-21, REQ-22)
5. Đăng xuất rồi đăng nhập: Ứng dụng tự chạy nền, không thông báo; nhấn Phím chụp mới là Lớp phủ hiện. (REQ-04, REQ-18, REQ-24)
6. Khi cần dừng: Khay, chọn `Thoát`; tiến trình dừng, biểu tượng biến mất. (REQ-08, REQ-09)

Giá trị: sau khi đăng nhập lại, nhấn Phím chụp mới là chụp được ngay, không có cửa sổ nào khác mở.

Luồng khác:
- Tổ hợp mới bị ứng dụng khác dùng, hoặc thiếu Ctrl và Alt: từ chối, giữ phím cũ, nêu lý do (REQ-13, REQ-14, REQ-15, REQ-16).
- Phím chụp bị chiếm ngay lúc khởi động: có thông báo, `Chụp ngay` trên Khay vẫn dùng được (REQ-19, REQ-20).
- Mở Ứng dụng khi đã chạy: vẫn một bản (REQ-02). Tắt công tắc: ngừng tự chạy (REQ-23).

**UJ-4 — Chủ dự án đặt Ứng dụng cạnh Zalo và xác nhận độ giống.** Bắt đầu khi S1 đến S3 xong và Zalo PC 26.12.10 chạy trên cùng máy.

1. Chủ dự án mở [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md), đặt hai công cụ cùng màn hình, cùng độ phân giải, cùng DPI.
2. Chạy từng thao tác trong danh sách ở cả hai công cụ, so từng mục: bố cục, màu, phông chữ, chuỗi chữ, hành vi. (REQ-87)
3. Ghi độ lệch của từng mục; sửa mục lệch quá 1 px hoặc khác hành vi. (REQ-87)
4. Đo lại OKR-2 và OKR-3 trên bản dựng cuối. (REQ-88, REQ-89)

Giá trị: mọi mục đã quan sát khớp, lệch tối đa 1 px; Ứng dụng dùng không quá 100 MB và hiện Lớp phủ trong 300 ms. Luồng khác: Zalo ra bản mới thì chuẩn vẫn là 26.12.10 cho đến khi chủ dự án chọn đồng bộ lại.

## Requirements

*(Mọi mệnh đề dùng từ khoá EARS tiếng Anh WHEN, WHILE, IF, THEN và `shall`, phần còn lại tiếng Việt, để công cụ kiểm tra chạy được. Chuỗi giao diện đặt trong dấu huyền là nguyên văn quan sát ở Zalo PC 26.11.12 và 26.12.10. Số đo px là px vật lý ở 150% DPI.)*

### Chạy nền và Khay

*(Nguồn: bảng đặc tả rút gọn, dòng Vỏ ứng dụng; quan sát [2] và [3] trong báo cáo.)*

- **REQ-01 — Chạy nền chờ phím:** WHEN Người chụp mở Ứng dụng, Ứng dụng shall chạy nền và chờ Phím chụp mà không mở cửa sổ nào.
- **REQ-02 — Một bản chạy duy nhất:** IF Người chụp mở Ứng dụng khi nó đang chạy, THEN Ứng dụng shall giữ đúng một bản đang chạy.
- **REQ-03 — Báo phím khi mở bằng tay:** WHEN Người chụp mở Ứng dụng bằng tay, Ứng dụng shall hiện thông báo nêu Phím chụp hiện tại. [ASSUMPTION: đề xuất]
- **REQ-04 — Khởi động im lặng:** WHEN Windows chạy Ứng dụng lúc đăng nhập, Ứng dụng shall chạy nền mà không hiện thông báo hay cửa sổ.
- **REQ-05 — Biểu tượng Khay:** WHILE Ứng dụng đang chạy, Ứng dụng shall giữ một biểu tượng trên Khay.
- **REQ-06 — Menu Khay:** WHEN Người chụp mở menu của biểu tượng Khay, Ứng dụng shall hiện ba mục `Chụp ngay`, `Cài đặt` và `Thoát`.
- **REQ-07 — Chụp ngay:** WHEN Người chụp chọn `Chụp ngay` trên Khay, Ứng dụng shall bắt đầu một lần chụp như khi nhấn Phím chụp.
- **REQ-08 — Thoát dừng Ứng dụng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall dừng mọi tiến trình của nó.
- **REQ-09 — Thoát gỡ biểu tượng:** WHEN Người chụp chọn `Thoát` trên Khay, Ứng dụng shall gỡ biểu tượng của nó khỏi Khay.

### Cửa sổ Cài đặt và Phím chụp

*(Nguồn: Cài đặt, tab Tiện ích của Zalo: ô tick Ctrl, Alt, Shift cộng một phím [2].)*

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

### Mở Lớp phủ

*(Nguồn: lớp phủ chụp, báo cáo mục 1.2 và 1.6, quan sát [4] và [22].)*

- **REQ-24 — Chụp khi nhấn phím:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall chụp màn hình chính thành Ảnh đóng băng theo điểm ảnh vật lý.
- **REQ-25 — Hiện Lớp phủ:** WHEN Ảnh đóng băng sẵn sàng, Ứng dụng shall hiện Lớp phủ kín màn hình, kể cả taskbar, luôn nằm trên cùng.
- **REQ-26 — Lớp tối:** WHILE Lớp phủ đang mở, Ứng dụng shall phủ lên Ảnh đóng băng lớp xám #333333 độ mờ 50% (mỗi kênh: ra = 0,5 x vào + 26).
- **REQ-27 — (Đã bỏ 2026-12-20):** viền nâu cam là khung của công cụ quan sát ở vòng đầu, Zalo không có. Ứng dụng không vẽ viền quanh mép màn hình.
- **REQ-28 — Hộp gợi ý ở giữa mép trên:** WHEN Lớp phủ mở, Ứng dụng shall hiện Hộp gợi ý 619x225 px căn giữa, cách đỉnh 32 px, nền khoảng #323232 độ mờ khoảng 75%, chữ trắng.
- **REQ-29 — Nội dung Hộp gợi ý:** Ứng dụng shall hiện trong Hộp gợi ý các dòng `Nhấn và kéo chuột để chọn vùng màn hình cần chụp`, `Giữ Shift và di chuột để di chuyển hình` và `Nhấn ESC để thoát` cỡ lớn.
- **REQ-30 — Dòng Mẹo ngẫu nhiên:** WHEN Lớp phủ mở, Ứng dụng shall chọn ngẫu nhiên dòng Mẹo trong số `Mẹo: Bấm Alt+A để vẽ mũi tên`, `Mẹo: Bấm Alt+C để vẽ hình tròn`, `Mẹo: Bấm Alt+R để vẽ hình chữ nhật`, `Mẹo: Bấm Alt+T để ghi chú`, `Mẹo: Bấm Alt+D để vẽ`. [ASSUMPTION: 13 lần mở thấy 5 mẹo, có thể còn mẹo khác]
- **REQ-31 — Hộp gợi ý tự ẩn:** WHEN Lớp phủ đã hiện được 5,0 giây, Ứng dụng shall ẩn Hộp gợi ý ngay, không mờ dần.
- **REQ-32 — ESC đóng Lớp phủ:** WHEN Người chụp nhấn ESC khi Lớp phủ đang mở, Ứng dụng shall đóng Lớp phủ ngay, không hỏi xác nhận.

### Chọn vùng

*(Nguồn: báo cáo mục 1.2 và 1.6, quan sát [4] và [22].)*

- **REQ-33 — Kéo chọn:** WHEN Người chụp nhấn và kéo chuột trên Lớp phủ, Ứng dụng shall vẽ Vùng chọn từ điểm nhấn đến con trỏ.
- **REQ-34 — Vùng chọn sáng:** WHILE Vùng chọn tồn tại, Ứng dụng shall hiện Vùng chọn ở độ sáng gốc, phần còn lại của Lớp phủ vẫn tối.
- **REQ-35 — Viền Vùng chọn:** WHILE Vùng chọn tồn tại, Ứng dụng shall vẽ quanh Vùng chọn viền nét đứt dày 2 px, nét 4 px cách 2 px, màu #0068FF.
- **REQ-36 — Tám Tay nắm:** WHILE Vùng chọn tồn tại, Ứng dụng shall vẽ 8 Tay nắm tròn đường kính 8 px, màu #0068FF, tâm trên viền, ở 4 góc và 4 giữa cạnh của Vùng chọn.
- **REQ-37 — Kính lúp theo con trỏ:** WHILE Người chụp kéo chuột, Ứng dụng shall hiện Kính lúp 129x129 px phía trên bên phải con trỏ (lệch 16 px), phóng 4 lần, viền và chữ thập giữa màu #0068FF.
- **REQ-38 — Toạ độ trên Kính lúp:** Ứng dụng shall hiện ngay trên Kính lúp nhãn nền #2B2B2B cao 36 px, có icon kính lúp và toạ độ con trỏ dạng `(x,y)` theo điểm ảnh vật lý.
- **REQ-39 — Đổi cỡ bằng Tay nắm:** WHEN Người chụp kéo một Tay nắm, Ứng dụng shall đổi cỡ Vùng chọn theo con trỏ, giữ nguyên Dấu vẽ, và dời Bảng công cụ cùng Thanh hành động theo.
- **REQ-40 — Shift không dời:** WHILE Người chụp giữ Shift, Ứng dụng shall giữ nguyên Vùng chọn như Zalo, dù Hộp gợi ý có dòng về Shift.

### Bảng công cụ và Thanh hành động

*(Nguồn: báo cáo mục 1.3 và 1.6, quan sát [5], [8] và [22]. Mục OCR trên cùng của Zalo không có trong bản đầu: OQ-8. Ở Zalo: nền #222222, ô 68 px, cách Vùng chọn 5 px.)*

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

### Chú thích

*(Nguồn: báo cáo mục 1.3, 1.4 và 1.6, quan sát [5], [6] và [22]. Số đo lấy từ ảnh thô.)*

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

### Kết quả: Copy, Enter, Lưu

*(Nguồn: báo cáo mục 1.4, quan sát [7]. Enter thay cho "Gửi vào cửa sổ chat" theo quyết định của chủ dự án.)*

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

### Lỗi và ngoại lệ

*(Nguồn: các ghi chú vận hành trong digest feature-teardown-r1-1 và r1-2; ZaloCap từng ngừng phản hồi sau một phiên chụp bị ngắt.)*

- **REQ-81 — Bỏ qua phím khi đang mở:** IF Người chụp nhấn Phím chụp khi Lớp phủ đang mở, THEN Ứng dụng shall bỏ qua lần nhấn đó.
- **REQ-82 — Mất focus thì đóng:** IF cửa sổ ngoài Ứng dụng giành focus khi Lớp phủ đang mở, THEN Ứng dụng shall đóng Lớp phủ. [ASSUMPTION: suy luận]
- **REQ-83 — Về Trạng thái chờ:** WHEN một lần chụp kết thúc bất thường, Ứng dụng shall về Trạng thái chờ để lần nhấn Phím chụp sau chụp được.
- **REQ-84 — Lỗi ghi tệp:** IF Ứng dụng không ghi được tệp, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-85 — Lỗi clipboard:** IF clipboard đang bị ứng dụng khác khoá, THEN Ứng dụng shall hiện lỗi mà không đóng Lớp phủ.
- **REQ-86 — Lỗi chụp màn hình:** IF Ứng dụng không chụp được màn hình, THEN Ứng dụng shall hiện thông báo lỗi thay vì mở Lớp phủ.

### Đo lường kết quả then chốt

- **REQ-87 (OKR-1) — Độ giống Zalo:** WHEN Người chụp duyệt danh sách kiểm cạnh Zalo PC 26.12.10, Ứng dụng shall khớp mọi mục đã quan sát, lệch tối đa 1 px.
- **REQ-88 (OKR-2) — Nhẹ khi chờ:** WHILE Ứng dụng ở Trạng thái chờ, Ứng dụng shall dùng tổng bộ nhớ làm việc tối đa 100 MB.
- **REQ-89 (OKR-3) — Nhanh khi chụp:** WHEN Người chụp nhấn Phím chụp, Ứng dụng shall hiện Lớp phủ cùng Ảnh đóng băng trong tối đa 300 ms.

## Rules, edge cases and failure modes

| Tình huống | Ứng dụng làm gì | REQ |
|---|---|---|
| Nhấn Phím chụp khi Lớp phủ đang mở | Bỏ qua lần nhấn | REQ-81 |
| Cửa sổ ngoài Ứng dụng giành focus khi Lớp phủ mở | Đóng Lớp phủ | REQ-82 |
| Một lần chụp kết thúc bất thường (bị ngắt giữa chừng). Ở Zalo, ZaloCap từng ngừng phản hồi các lần bấm sau cho đến khi mở lại Zalo | Về Trạng thái chờ, lần nhấn sau chụp được | REQ-83 |
| Đổi sang tổ hợp bị ứng dụng khác dùng | Từ chối, giữ Phím chụp cũ, nêu lý do | REQ-14, REQ-15, REQ-16 |
| Tổ hợp thiếu Ctrl và Alt | Từ chối, giữ Phím chụp cũ, nêu lý do | REQ-13, REQ-15, REQ-16 |
| Phím chụp bị chiếm lúc khởi động | Thông báo; `Chụp ngay` trên Khay vẫn chạy | REQ-19, REQ-20 |
| Mở Ứng dụng khi đã chạy | Giữ đúng một bản | REQ-02 |
| Bấm Cancel trong hộp thoại Lưu | Về Lớp phủ, Vùng chọn và Dấu vẽ còn nguyên | REQ-78 |
| Không ghi được tệp (đĩa đầy, thư mục bị khoá) | Hiện lỗi, Lớp phủ còn mở | REQ-84 |
| Clipboard bị ứng dụng khác khoá | Hiện lỗi, Lớp phủ còn mở | REQ-85 |
| Không chụp được màn hình | Hiện thông báo lỗi, không mở Lớp phủ | REQ-86 |
| Vùng chọn sát mép phải | Bảng công cụ lật sang trái, vẫn căn đáy | REQ-43 |
| Vùng chọn sát mép dưới | Thanh hành động nằm dưới Vùng chọn, đè lên taskbar | REQ-45 |
| ESC khi đã có Dấu vẽ | Đóng ngay, không hỏi, Dấu vẽ mất | REQ-32 |
| Enter khi đang gõ chữ | Xuống dòng, không chép ảnh | REQ-74 |
| Màn hình khoá, cửa sổ UAC, trò chơi toàn màn hình độc quyền, nội dung Windows chặn chụp | Ngoài phạm vi bản đầu; Winston ghi nhận giới hạn khi chọn cách chụp [ASSUMPTION: giới hạn của Windows] | OQ-6 |
| Bấm không kéo | Không tạo Vùng chọn, Lớp phủ giữ nguyên [ASSUMPTION: chưa có REQ riêng; Sally đưa vào ux-epic] | OQ-10 |
| Vẽ ra ngoài Vùng chọn | Nét dừng ở điểm cuối còn trong Vùng chọn [ASSUMPTION: chưa có REQ riêng] | OQ-10 |
| Rê chuột trước khi kéo | Không tự bắt cửa sổ | OQ-10 |
| Nhiều màn hình, DPI khác 150% | Ngoài phạm vi bản đầu; chỉ chụp màn hình chính; Zalo chưa được quan sát ở các trường hợp này | OQ-7 |

```mermaid
stateDiagram-v2
    direction LR
    state "Chờ phím (chạy nền)" as Cho
    state "Đóng băng, chưa có Vùng chọn" as DongBang
    state "Đang kéo Vùng chọn" as Keo
    state "Có Vùng chọn, chú thích" as ChinhSua
    state "Hộp thoại Lưu" as Luu
    [*] --> Cho
    Cho --> DongBang: Phím chụp hoặc Chụp ngay
    DongBang --> Keo: nhấn và kéo chuột
    Keo --> ChinhSua: thả chuột
    ChinhSua --> ChinhSua: vẽ, đổi cỡ, dời, Undo
    ChinhSua --> Luu: Ctrl+S
    Luu --> ChinhSua: Cancel
    Luu --> Cho: lưu xong
    ChinhSua --> Cho: Enter hoặc Ctrl+C
    DongBang --> Cho: ESC hoặc mất focus
    Keo --> Cho: ESC hoặc mất focus
    ChinhSua --> Cho: ESC hoặc mất focus
```

## Instrumentation

Không có đo từ xa: INV-5 cấm gửi dữ liệu qua mạng. Mọi số đo đọc cục bộ.

| Kết quả then chốt | Mốc mục tiêu | Đo bằng | Đọc ở đâu | Ai đọc, khi nào |
|---|---|---|---|---|
| OKR-1 (REQ-87) | Excellent: lệch tối đa 1 px, mọi hành vi đã quan sát khớp | [Danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md): từng mục bố cục, màu, phông chữ, chuỗi chữ, hành vi; so cạnh Zalo PC 26.12.10 cùng độ phân giải và DPI | Bảng kết quả danh sách kiểm: khớp, lệch bao nhiêu px, hay khác hành vi | Chủ dự án, khi nghiệm thu S4 và sau mỗi lần chọn đồng bộ lại với Zalo |
| OKR-2 (REQ-88) | Good: tối đa 100 MB | `tasklist`, cột bộ nhớ làm việc, cộng mọi tiến trình của Ứng dụng, 5 phút sau khi khởi động, Lớp phủ đóng; cùng cách đo với Zalo ở nguồn [9] của báo cáo | Đầu ra `tasklist` | Dev khi xong S1 và S4; chủ dự án xem |
| OKR-3 (REQ-89) | Good: tối đa 300 ms | Bộ đếm thời gian trong bản dựng gỡ lỗi (Winston chọn cách gắn) hoặc quay màn hình 60 khung hình mỗi giây; 20 lần liên tiếp, mọi lần phải đạt [ASSUMPTION: đề xuất] | Nhật ký cục bộ của bản dựng gỡ lỗi, hoặc đếm khung hình | Dev khi xong S1 và S4 |

## Seams

| Bên kia | Epic này cần gì, đưa gì | Chủ | Khi không có thì sao |
|---|---|---|---|
| Windows 11 | Cần: phím tắt toàn cục, biểu tượng Khay, clipboard, hộp thoại Lưu, khởi động cùng đăng nhập, chụp màn hình | Microsoft | Phím bị chiếm: REQ-14, REQ-19, REQ-20. Clipboard khoá: REQ-85. Không ghi được tệp: REQ-84. Không chụp được: REQ-86 |
| Zalo PC 26.12.10 | Lúc chạy: không cần gì (INV-1). Đưa: chuẩn so sánh cho OKR-1 | VNG | Zalo ra bản mới hoặc gỡ khỏi máy: chuẩn trôi hoặc mất; ảnh thô ở `research-zalo-screenshot-tool/imports/obs-r2/` là chuẩn |
| Vòng quan sát bổ sung (`bmad-deep-recon`, chế độ Deepen) | Đưa: số đo pixel, mã màu, phông chữ, hành vi chưa thấy | Mary; đã chạy 2026-12-20 | Đã có: [digest r2](../../research-zalo-screenshot-tool/digests/feature-teardown-r2-1.md) và danh sách kiểm OKR-1; còn thiếu DPI khác, nhiều màn hình, phông chính xác |
| Epic OCR (làm sau) | Đưa: chỗ trên cùng của Bảng công cụ còn trống, thêm mục không dời các mục khác vì Bảng công cụ căn đáy. Cần: bộ nhận dạng chữ; INV-5 hiện cấm gửi ảnh ra ngoài | Chủ dự án quyết thời điểm; Winston chọn bộ nhận dạng | Chưa có: Bảng công cụ sáu mục (REQ-46) |
| Epic nhiều màn hình (làm sau) | Cần: quan sát Zalo trên máy hai màn hình | Chủ dự án | Chưa có: chỉ chụp màn hình chính (REQ-24) |

## Chunky story slice map

Bốn story cắt theo hành trình, mỗi story chạy được từ đầu đến cuối trên máy thật. Thứ tự: S1, rồi S2 và S3 (có thể song song), cuối cùng S4. Lỗi, thông báo và thiết lập nền đã gấp vào hành trình của từng story, không cắt story riêng. S4 tách riêng vì nghiệm thu OKR-1 cần cả ba story trước, và độ giống là mục tiêu chính của epic; Sofia có thể gấp nó vào S1 đến S3 nếu thấy gọn hơn.

| Story | Kết quả | Hành trình | Nghiệm thu |
|---|---|---|---|
| **S1 — Chụp vùng và Copy** | Người chụp nhấn Phím chụp, kéo chọn, nhấn Enter và dán ảnh ra ngoài khi Zalo tắt; Ứng dụng chạy nền với biểu tượng Khay có `Chụp ngay` và `Thoát` | UJ-1, bước 1 đến 4 | Chạy UJ-1 ba lần liên tiếp với Zalo tắt, ảnh dán ra đúng kích thước; ESC đóng ngay; `Thoát` dừng mọi tiến trình; Phím chụp bị chiếm thì `Chụp ngay` vẫn chạy; INV-1 đến INV-6 giữ; OKR-2 và OKR-3 đạt mốc Good theo Instrumentation |
| **S2 — Chú thích và Lưu** | Người chụp vẽ, viết chữ, làm mờ, hoàn tác rồi lưu PNG hoặc Copy ảnh kèm Dấu vẽ | UJ-2, bước 1 đến 5 | Chạy UJ-2 đủ năm bước; tệp PNG mở ra đúng như đã chú thích; Cancel giữ nguyên Dấu vẽ; lỗi ghi tệp không đóng Lớp phủ; Bảng công cụ lật trái khi sát mép phải |
| **S3 — Sống cùng Windows** | Người chụp đổi Phím chụp, bật khởi động cùng Windows và Ứng dụng tự chạy im lặng sau khi đăng nhập | UJ-3, bước 1 đến 6 | Chạy UJ-3 đủ sáu bước kể cả đăng xuất rồi đăng nhập; tổ hợp bị từ chối nêu đúng lý do và giữ phím cũ; tắt công tắc thì lần đăng nhập sau không tự chạy |
| **S4 — Đối chiếu cạnh Zalo** | Chủ dự án duyệt danh sách kiểm cạnh Zalo PC 26.12.10 và sửa đến khi đạt Excellent | UJ-4, bước 1 đến 4 | Mọi mục danh sách kiểm khớp, lệch tối đa 1 px; OKR-2 và OKR-3 đo lại trên bản dựng cuối vẫn đạt Good |

**Epic xong khi** S1 đến S4 nghiệm thu và OKR-1 đạt Excellent.

**100% REQ Coverage Matrix.** Mỗi REQ, REQ gắn `(OKR-N)` và INV thuộc đúng một story.

| Story | REQ | REQ gắn (OKR-N) | INV |
|---|---|---|---|
| S1 | REQ-01, 02, 05, 07, 08, 09, 17, 19, 20, 24 đến 40, 67, 69, 70, 71, 80, 81, 82, 83, 85, 86 | REQ-88 (OKR-2), REQ-89 (OKR-3) | INV-1, INV-2, INV-3, INV-4, INV-5, INV-6 |
| S2 | REQ-41 đến 66, 68, 72, 73, 74, 75, 76, 77, 78, 79, 84 | không | không |
| S3 | REQ-03, 04, 06, 10, 11, 12, 13, 14, 15, 16, 18, 21, 22, 23 | không | không |
| S4 | không | REQ-87 (OKR-1) | không |

Chưa được phủ: 0 REQ, 0 REQ gắn (OKR-N), 0 INV. REQ-27 đã bỏ ngày 2026-12-20, giữ số để không đánh lại mã; S1 nghiệm thu là không có viền. INV-4 giao cho S1 vì tên và biểu tượng Khay chốt ở đó; S2 và S3 thừa hưởng.

## Open questions

| # | Câu hỏi | Chủ | Cần khi nào | Chặn |
|---|---|---|---|---|
| **OQ-1 — Vòng quan sát bổ sung** | Đã đóng 2026-12-20: đo trên Zalo PC 26.12.10 có ảnh thô ([digest r2](../../research-zalo-screenshot-tool/digests/feature-teardown-r2-1.md), [danh sách kiểm OKR-1](../../research-zalo-screenshot-tool/okr1-checklist.md)). Còn lại cho vòng sau: phông chữ chính xác, độ rộng cọ Làm mờ, các nấc cỡ nét, Alt+T, Alt+D, Alt+R bằng phím, mất focus (REQ-82), DPI khác 150% | Mary | Trước S4 nếu các mục còn lại chặn nghiệm thu | REQ-41 (Alt+R), 63 (phông), 65 (cọ), 82 |
| **OQ-2 — Phím chụp mặc định** | Đã đóng 2026-12-20: Ctrl+Alt+Z | Chủ dự án | — | REQ-17 |
| **OQ-4 — Tên và icon** | Tên đã chốt 2026-12-20: SnapVN. Còn icon Khay và icon công cụ vẽ lại từ quan sát | Sally vẽ icon | Trước khi S1 xong (icon Khay); trước S2 (icon công cụ) | INV-4, REQ-05, REQ-46, REQ-47 |
| **OQ-5 — Phát hành ra ngoài máy** | Có đưa cho người khác dùng không? Nếu có: bộ cài, ký số, và hỏi người có chuyên môn pháp lý về giao diện giống hệt, quy định ở zalo.me/ott và help.zalo.me (Điều 1.2, chưa đọc), luật sở hữu trí tuệ Việt Nam (câu hỏi Q7 của báo cáo) | Chủ dự án, cùng người có chuyên môn pháp lý | Trước khi đưa ra ngoài máy chủ dự án | không REQ nào; chặn việc phát hành |
| **OQ-6 — Công nghệ và nền tảng** | Chọn công nghệ; Windows tối thiểu (11 chắc chắn, 10 chưa); mốc OKR-2 (100 MB) và OKR-3 (300 ms) có khả thi không; phím toàn cục, Khay, khởi động cùng Windows không cần quyền quản trị; xử lý ảnh trong bộ nhớ để giữ INV-5 và INV-6; cách đo OKR-3; giới hạn chụp (khoá màn hình, UAC, trò chơi toàn màn hình, nội dung bị chặn chụp); điểm gắn OCR sau này. Chưa chọn công nghệ, để Winston quyết | Winston (`arch-epic`) | Trước khi S1 bắt đầu | REQ-22, 80, 88, 89, INV-5, INV-6 |
| **OQ-7 — Nhiều màn hình** | Ngoài phạm vi vì chủ dự án dùng một màn hình. Khi cần: Zalo xử lý ra sao chưa quan sát, cần máy hai màn hình | Chủ dự án quyết khi cần | Không chặn bản đầu | REQ-24 (chỉ màn hình chính) |
| **OQ-8 — OCR** | Làm khi nào, chạy trên máy hay dùng dịch vụ trực tuyến (INV-5 hiện cấm gửi ảnh ra ngoài), và mục OCR thêm ở đầu Bảng công cụ | Chủ dự án (thời điểm); Winston (bộ nhận dạng) | Sau S2 | REQ-46 (số mục Bảng công cụ) |
| **OQ-9 — Ghim chuẩn tham chiếu** | Đã đóng 2026-12-20: chuẩn chuyển sang Zalo PC 26.12.10 (Zalo đã tự cập nhật). Zalo ra bản mới thì giữ chuẩn này cho đến khi chủ dự án chọn đồng bộ lại; báo cáo đề nghị đối chiếu lại muộn nhất 2027-03-20 | Chủ dự án | — | REQ-87 |
| **OQ-10 — Chi tiết UX còn mở** | Bấm trái biểu tượng Khay làm gì; nội dung thông báo; Cửa sổ Cài đặt chỉ có hai điều khiển nên cần cửa sổ riêng hay đưa công tắc vào menu Khay; cách chốt chữ; Thanh hành động còn ba nút thì căn lại ra sao để giống Zalo; lần mở thứ hai của Ứng dụng có thông báo không | Sally (`ux-epic`) | Trong ux-epic, trước S3 | REQ-03, 06, 10, 11, 12, 13, 21, 47, 62 |
| **OQ-11 — Thử công cụ có sẵn** | Đã đóng 2026-12-20: chủ dự án chọn tự làm luôn, không thử | Chủ dự án | — | — |

**Bước kế tiếp đề xuất**

1. Xong 2026-12-20: chủ dự án trả lời OQ-11, OQ-2 và tên ở OQ-4; Mary chạy vòng quan sát (OQ-1) và sinh danh sách kiểm OKR-1.
2. Sally (`bmad-agent-ux-designer`, mẫu `ux-epic`): dựa vào digest r2 và danh sách kiểm, chốt bố cục, icon, chuỗi giao diện và OQ-10.
3. Winston (`bmad-agent-architect`, mẫu `arch-epic`): chọn công nghệ (ghi chú: `ZaloCap.exe` là ứng dụng Qt5) và trả lời OQ-6; có thể chạy song song với Sally vì không cần số đo pixel.
4. Sofia (`bmad-agent-po`): tinh chỉnh epic từ PRD này rồi chia story theo bản đồ ở trên.
