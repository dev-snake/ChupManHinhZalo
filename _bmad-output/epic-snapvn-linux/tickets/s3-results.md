---
title: 'Story 3 — kết quả kiểm Cài đặt, đổi phím và tự khởi động trên GNOME'
created: '2026-12-22'
status: các ca máy ảo đã chạy; ca trên máy thật chưa chạy; story chờ chủ dự án nghiệm thu
---

# Kết quả kiểm story 3

Máy ảo: Ubuntu 26.04.1 live, GNOME Shell 50.1, 1920x1200, 150% (sau mỗi lần đăng nhập lại máy ảo về 1280x768, 100%), dựng hình bằng CPU. Ảnh màn hình lấy từ QEMU, bên ngoài SnapVN. Đăng xuất và đăng nhập là thật, trong cùng một lần khởi động máy ảo.

## Máy ảo

| Ca | Kết quả | Bằng chứng |
| --- | --- | --- |
| REQ-03 | Đạt. Mở bằng tay khi đang chạy và khi đã thoát: `SnapVN đang chạy. Nhấn Ctrl+Alt+Z để chụp.`; một tiến trình | [ảnh](s3-evidence/08-mo-bang-tay.jpg) |
| REQ-06, 10 | Đạt. `Chụp ngay (Ctrl+Alt+Z)`, `Cài đặt…`, `Thoát`; chọn `Cài đặt…` lần hai thì vẫn một cửa sổ, được đưa lên trước | [ảnh](s3-evidence/01-khay-va-cua-so-cai-dat.jpg) |
| REQ-112, 113 | Đạt. `Đổi phím…` mở trang SnapVN trong Cài đặt GNOME; đổi sang `Ctrl+Alt+U` thì cửa sổ và menu Khay đổi theo, phím mới chụp được ngay | [ảnh](s3-evidence/02-doi-phim.jpg) |
| REQ-112, xoá phím | Đạt sau khi sửa. `Remove All Shortcuts`: phím hết chụp, cửa sổ ghi `Chưa có`, nút thành `Đặt phím…`; bấm thì GNOME hỏi phím, `Add` xong chụp được | [ảnh](s3-evidence/03-het-phim.jpg) |
| REQ-115 | Đạt. Công tắc mặc định tắt | [ảnh](s3-evidence/01-khay-va-cua-so-cai-dat.jpg) |
| REQ-116, 117 | Đạt. Bật thì ghi `~/.config/autostart/io.github.dev_snake.SnapVN.desktop`, tắt thì xoá; không hỏi mật khẩu. Thư mục không ghi được: công tắc tự trả lại, cửa sổ nêu lý do | [ảnh](s3-evidence/04-loi-ghi-tep.jpg) |
| REQ-116 với công tắc của GNOME | Đạt cả hai chiều | [GNOME bật, GNOME tắt, SnapVN đọc lại](s3-evidence/05-dong-bo-cong-tac-gnome.jpg) |
| REQ-114, 118 (tệp SnapVN ghi) | Đạt. Sau đăng nhập tiến trình chạy với `--autostart`, có biểu tượng Khay, không thông báo, không cửa sổ, không hộp hỏi | [phải](s3-evidence/07-dang-nhap-im-lang.jpg) |
| REQ-118 (công tắc của GNOME) | Đạt sau khi sửa. Trước khi sửa vẫn hiện thông báo lúc đăng nhập | [trước](s3-evidence/06-loi-hien-thong-bao-da-sua.jpg), [sau, trái](s3-evidence/07-dang-nhap-im-lang.jpg) |
| REQ-117, đăng nhập lại | Đạt. Công tắc tắt thì không có tiến trình, không có biểu tượng | [ảnh](s3-evidence/10-tat-tu-khoi-dong.jpg) |
| REQ-118, chưa thiết lập | Đạt. Chỉ có biểu tượng Khay; mở bằng tay mới hiện cửa sổ Thiết lập. Chạy bằng cờ `--autostart` với thư mục trạng thái trống, không qua đăng xuất | [ảnh](s3-evidence/09-chua-thiet-lap.jpg) |

## Lỗi tìm thấy khi kiểm, đã sửa

1. `Remove All Shortcuts` trong GNOME không thu lại phím của phiên đang mở: phím vẫn chụp được và SnapVN vẫn hiện phím cũ. SnapVN giờ theo dõi (chỉ đọc) cài đặt đó và đóng phiên.
2. Bật tự khởi động bằng công tắc của GNOME thì đăng nhập vẫn hiện thông báo, vì GNOME 50 không đặt ứng dụng vào đơn vị `@autostart.service` như kế hoạch giả định.

## Chủ dự án kiểm trên máy thật

Chưa chạy. Cần máy Ubuntu 26.04 GNOME (Wayland). Cài theo phần 1 của [hướng dẫn story 1](s1-may-that/huong-dan.md) (gói `snapvn-linux/target/snapvn-s1.tar.gz` đã đóng lại với bản mới nhất).

- [ ] Mở SnapVN, bấm biểu tượng Khay, `Cài đặt…`, bật `Khởi động cùng máy`. Đăng xuất, đăng nhập: không thông báo, không cửa sổ, không hộp hỏi; Ctrl+Alt+Z chụp được.
- [ ] `Đổi phím…`, bấm `Global Shortcuts`, bút chì, đặt phím khác: chụp được ngay bằng phím mới.
- [ ] Tắt công tắc, đăng xuất, đăng nhập: không có biểu tượng SnapVN.

## Hồi quy story 1 và 2

Chạy lại bằng bản dựng `timing,fault`, 1920x1200, 150%. Toạ độ mục `Thoát` trên Khay đổi vì menu có thêm một mục.

| Ca | Kết quả |
| --- | --- |
| Hộp gợi ý, `slow`, `shot`, `cast`, `clip`, `panic` | Như story 1 và 2 |
| REQ-107, 108 | Đạt. Lần chạy đầu đọc sai vì chụp khi SnapVN chưa khởi động xong; chạy lại với 6 giây chờ |
| REQ-110 | Đạt. `~/Pictures` không đổi sau 10 lần chụp |
| REQ-80, 123 | 13,9 MB lên 14,8 MB sau 10 lần (+0,9) |
| INV-5, INV-1 | Không có socket mạng, không có tiến trình Zalo |
| REQ-02 | Một tiến trình. Màn hình nay đổi vì bản mở thêm hiện thông báo theo REQ-03 |
| REQ-07, 08, 09 | Đạt từ Khay, ảnh dán lệch 0; `Thoát` hết tiến trình và biểu tượng |
| Vẽ theo chuột | 287 khung, trung vị 16,8 ms (một lần đo trong máy ảo) |
| Cổng portal chết, phần GNOME bị che rồi sống lại, cổng chính chết giữa lúc chụp | Đạt, phím chụp lại được |
| Phần GNOME của portal bị dừng rồi chạy tiếp | Phím nhấn lúc đang dừng tới muộn, Lớp phủ mở khi portal chạy tiếp và ESC đóng được. Bài cũ nhấn thêm lần nữa lúc Lớp phủ đã mở nên đọc sai. Chưa so với bản trước story 3 |

Sau review: sửa sáu phát hiện (bảng trong plan), 37 kiểm thử đạt, clippy sạch; kiểm lại trong máy ảo ca cổng chết, `Đặt phím…` khi chưa thiết lập xong (mở Cửa sổ Thiết lập) và `Đổi phím…`.
