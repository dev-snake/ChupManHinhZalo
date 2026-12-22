---
title: 'Story 1 — kết quả kiểm SnapVN Linux'
created: '2026-12-22'
status: phần máy ảo và Windows đã chạy; phần máy thật CHƯA chạy
---

# Kết quả kiểm story 1

**Chưa nghiệm thu được.** Mọi ca "Windows" và "VM" đã chạy và đạt, trừ AD-15 có lúc trễ hơn mốc 3 giây do Ubuntu. REQ-103 đạt theo quyết định mới của chủ dự án, không theo câu chữ cũ trong story. Các ca "Thật" (OKR-2, OKR-3, T-1, T-3 và phần máy thật của REQ-101, REQ-69, REQ-109) **chưa chạy**; làm theo [hướng dẫn](s1-may-that/huong-dan.md).

Máy ảo: Ubuntu 26.04.1 live, GNOME Shell 50.1, 1920x1200, 150% nếu không ghi khác, dựng hình bằng CPU. Ảnh màn hình lấy từ QEMU, bên ngoài SnapVN, rồi so từng điểm ảnh.

## Windows

| Ca | Kết quả |
| --- | --- |
| AD-11, commit `9ec6b05` | clippy sạch trên hai crate; 12 + 9 = 21 kiểm thử đạt; build release được. Chụp thử một lần: kéo (1200,700) đến (1650,1000), Enter; clipboard 451x301, khớp từng điểm ảnh với màn hình |

## Máy ảo

| Ca | Kết quả | Bằng chứng |
| --- | --- | --- |
| REQ-101, 104 | Đạt. Ba quyền theo thứ tự; hộp GNOME điền sẵn `Ctrl+Alt+Z`; `state.toml` quyền 0600 | [phím](s1-evidence/01-hop-phim.jpg), [chụp](s1-evidence/03-hop-chup.jpg), [chia sẻ](s1-evidence/04-hop-chia-se.jpg) |
| REQ-01, 05 | Đạt. Chạy lại không có cửa sổ, có biểu tượng Khay | |
| REQ-02 | Đạt sau khi sửa. Lần đầu có 2 tiến trình vì bản mở sau không thoát | `pgrep -c -x snapvn` = 1 |
| REQ-102 | Đạt. Xoá `restore_token`: Thiết lập mở, nêu "Chia sẻ màn hình" | [ảnh](s1-evidence/09-thieu-quyen.jpg) |
| REQ-103 | Đạt theo quyết định 2026-12-22 (xem bên dưới). Bị từ chối: Thiết lập nêu cách bật lại; bấm `Cấp quyền` thì GNOME hỏi lại; Deny lần nữa rồi xin lại vẫn được; Allow xong chụp được, ảnh khớp từng điểm ảnh. Bản ghi quyền của ứng dụng khác còn nguyên | [ảnh](s1-evidence/14-tu-choi-roi-hoi-lai.jpg) |
| REQ-105, 20 | Đạt. Cancel cho thông báo đúng câu; `Chụp ngay` vẫn mở Lớp phủ | [ảnh](s1-evidence/02-huy-phim.jpg) |
| REQ-24, 26, 106 | Đạt. Phủ kín cả thanh trên và dock; 0 điểm lệch quá 1 so với ra = 0,5 x vào + 26 trên toàn màn hình (trừ Hộp gợi ý) | |
| REQ-28 đến 31 | Đạt. Hộp x 651 đến 1269, y 32 đến 256, tức 619x225; 5 Mẹo khác nhau trong 8 lần mở; hiện 4,97 và 4,99 s | [ảnh](s1-evidence/10-keo-chon.png) |
| REQ-33 đến 38 | Đạt. Kéo (500,400) đến (900,700): viền dày 2 px, nét 4 cách 2; 8 Tay nắm rộng 8 px, tâm trên viền; trong vùng 0 điểm lệch; Kính lúp 129 px, góc tại (916,556), phóng 4 lần đúng mọi điểm; nhãn cao 36 px, ghi `(900,700)` | [ảnh](s1-evidence/10-keo-chon.png) |
| REQ-33, B2 | Đạt. Bấm rồi thả không đổi gì | |
| REQ-39, 40 | Đạt. Kéo góc và cạnh đổi cỡ đúng; giữ Shift không dời | |
| REQ-67, 69 đến 71 | Đạt ở 100% và 150%. Ảnh dán 451x301, khớp từng điểm ảnh; Lớp phủ đóng | |
| REQ-107 | Đạt (`slow`). Vùng chọn giữ nguyên khi thay ảnh | |
| REQ-108 | Đạt (`slow`). Enter sớm: Lớp phủ đợi, rồi clipboard có ảnh sạch, khớp từng điểm ảnh | |
| REQ-109, hai lần cách 2 s | Đạt. Vùng 1920x61 phủ thanh trên, cả hai ảnh khớp từng điểm ảnh với màn hình lúc sạch, trong khi biểu tượng cam đang hiện | [màn hình lúc chụp lại](s1-evidence/11-thanh-tren-luc-chup.png), [ảnh dán](s1-evidence/12-anh-dan-lan-2.png) |
| REQ-109, các khoảng cách khác | Đạt ở 2; 3; 4; 4,4; 4,7; 4,9; 5,05; 5,2; 5,35 s. Đồng hồ nhảy phút không bị vá nhầm | |
| REQ-109, video | Đạt. Chụp lại sau 1,9 s: 0 trên 1.101 dòng bị vá nhầm. "Video" là cửa sổ toàn màn hình tự vẽ, mỗi dòng một màu, không phải trình phát video thật | |
| REQ-110 | Đạt. 10 lần, 5 lần ESC sớm: Pictures giống hệt | |
| REQ-32, 82 | Đạt. ESC: màn hình gốc hiện lại sau 73 đến 113 ms; Alt+Tab đóng Lớp phủ | |
| REQ-81 | Đạt. Nhấn phím khi đang mở không đổi gì | |
| REQ-07 đến 09 | Đạt. `Chụp ngay` ba lần, ảnh không dính menu; `Thoát`: 0 tiến trình, hết biểu tượng | |
| REQ-83 | Đạt (phím F). Lớp phủ đóng, tiến trình sống, lần sau chụp được | |
| REQ-86, 111 | Đạt (`shot`, `clip`) | [hai thông báo](s1-evidence/13-thong-bao-loi.png) |
| AD-13 | Đạt (`cast`). Mở và chép bằng ảnh Screenshot, khớp từng điểm ảnh | |
| AD-15 | Đạt, có một điểm cần biết. SnapVN gắn lại phím khoảng 0,1 s sau khi cổng chết hẳn: nhấn phím sau đó 0,3 s mở được cả 3 lần. Nhưng Ubuntu ghi báo cáo lỗi trước khi cổng chết, mất 1,1 đến 3,2 s. Lần nào mất hơn 3 s thì nhấn phím đúng giây thứ 3 chưa có tác dụng (gặp 3 lần) | |
| Cổng portal hỏng theo cách khác | Đạt. Treo giữa lần chụp: báo lỗi sau 5 s, không còn Lớp phủ, lần sau chụp được. Cổng chính bị giết giữa lần chụp: lần sau chụp được. Phần GNOME chết hẳn 16 s: có thông báo, sống lại thì phím chạy lại | |
| Chụp lại khi chưa học được biểu tượng cam | Đạt (`shot`). Lần sau tự đợi hết 5,5 s rồi mới chụp | `waited=1 cold=1` trong `timing.log` |
| Thiết lập bị ngắt giữa chừng | Đạt sau khi sửa. Đóng cửa sổ lúc biểu tượng cam còn hiện, mở lại: vẫn phải đợi. Thoát rồi mở lại: phím đã cho vẫn dùng được | |
| REQ-80 | Đạt. PSS 31 MB sau lần chụp đầu, 15 MB sau thêm 10 lần | |
| INV-1, 3, 5 | Đạt. Không có Zalo; `ss -tunap` không có socket nào của snapvn | |

### Số tham khảo, không dùng để nghiệm thu

| Đo | Kết quả trong máy ảo |
| --- | --- |
| Chụp nguội, từ phím tới lúc lên màn hình, 6 lần | trung vị 198 ms, lớn nhất 231 ms |
| Chụp nguội, từ tín hiệu tới lúc lên màn hình, 9 lần | trung vị 200 ms, lớn nhất 232 ms |
| Vùng `R` | không rỗng ở mọi lần chụp nguội có khung ScreenCast tới trước |
| Kéo chọn 5 giây | trung vị 16,7 ms mỗi khung, lớn nhất 37,5 ms |

Các ca ở bảng trên bị phần sửa sau rà soát chạm tới đã được chạy lại trên bản cuối hoặc bản ngay trước nó; bản cuối chỉ khác ở bước gắn phím lúc khởi động.

### Giới hạn đã biết

- Bấm `Thoát` khi hộp phím tắt của GNOME đang mở: SnapVN thoát, nhưng hộp đó ở lại tới khi người dùng bấm Cancel, vì nó thuộc về Settings. Hộp chia sẻ màn hình thì đóng theo.
- Lần chụp nguội đầu tiên là lúc có cửa sổ toàn màn hình che thanh trên thì SnapVN chưa học được biểu tượng cam, nên lần chụp lại trong 5,5 s sau đó phải đợi. Từ khi chụp một lần có thanh trên thì hết.

## Quyết định mới: REQ-103

Câu duyệt lúc đầu chỉ tới Settings → Apps → SnapVN. Trên GNOME 50, trang đó chỉ hiện công tắc chụp màn hình cho ứng dụng trong sandbox, nên SnapVN không có công tắc nào ([ảnh](s1-evidence/08-settings-khong-co-muc-chup.jpg)) và ai lỡ bấm Deny sẽ bị kẹt.

Ngày 2026-12-22 chủ dự án chọn cho GNOME hỏi lại. Bấm `Cấp quyền` thì SnapVN xoá bản ghi từ chối của riêng nó trong PermissionStore rồi xin lại; quyền vẫn do người dùng cho trong hộp của GNOME. Câu mới: `Quyền chụp màn hình đang tắt. Bấm Cấp quyền ở dòng Chụp màn hình rồi chọn Allow.`

REQ-103 trong epic và story, cùng bảng lỗi trong bản thiết kế, vẫn ghi theo câu cũ và cần được cập nhật.

## Câu hỏi của thiết kế

- **T-2 (một lần mở mất 707 ms):** chưa có câu trả lời chắc chắn. Một lần chậm duy nhất trong máy ảo là lần chụp đầu ngay sau Thiết lập, từ Khay: 650 ms, trong đó `Start` đến tận 475 ms vì cổng trả lời chậm hai lời gọi trước nó, không phải do nạp PipeWire. Không lặp lại ở các lần sau. PipeWire đã được nạp sẵn lúc khởi động. `do.py xem` in từng mốc của các lần quá 300 ms, để trả lời trên máy thật.
- **T-1, T-3:** chờ máy thật.
