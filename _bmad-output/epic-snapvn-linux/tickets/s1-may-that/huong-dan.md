---
title: 'Story 1 — các ca kiểm trên máy thật Ubuntu 26.04'
ticket: '1'
created: '2026-12-22'
status: chưa chạy
---

# Các ca kiểm trên máy thật Ubuntu 26.04

Story 1 chỉ được nghiệm thu khi mọi ca dưới đây đạt. Cần một máy cài Ubuntu 26.04 GNOME (Wayland), **một màn hình**. Mất khoảng 25 phút. Đi theo đúng thứ tự.

## 1. Chuẩn bị

Trên máy Windows này, trong WSL, tạo gói mang đi (đã tạo sẵn một bản ngày 2026-12-22):

```bash
bash _bmad-output/epic-snapvn-linux/tickets/s1-may-that/dong-goi.sh
```

Chép `snapvn-linux/target/snapvn-s1.tar.gz` sang máy Ubuntu, rồi mở Terminal ở thư mục chứa tệp đó:

```bash
tar xzf snapvn-s1.tar.gz && cd snapvn-s1
bash install-dev.sh ./snapvn
```

Chạy bộ ghi mốc nhấn phím ở một cửa sổ Terminal khác. Nó cần quyền root để đọc bàn phím, và chỉ ghi thời điểm nhấn phím Z vào `keys.log`. Dừng bằng Ctrl+C sau bước 4.

```bash
sudo python3 keylog.py
```

## 2. Thiết lập lần đầu (REQ-101, REQ-104)

Mở SnapVN từ danh sách ứng dụng.

- [ ] Cửa sổ `Thiết lập SnapVN` hiện ba dòng: Phím chụp, Chụp màn hình, Chia sẻ màn hình.
- [ ] Hộp phím tắt của GNOME điền sẵn `Ctrl+Alt+Z`. Bấm Add.
- [ ] Bấm Allow ở hộp chụp màn hình. **Đừng bấm Deny:** GNOME không có chỗ bật lại (xem [kết quả](../s1-results.md), mục REQ-103).
- [ ] Ở hộp Share Screen, giữ dấu `Remember this selection`, chọn màn hình, bấm Share.
- [ ] Khoảng 6 giây sau, nút `Xong` sáng lên. Bấm `Xong`.

## 3. Tốc độ (REQ-124, OKR-3; T-1)

```bash
python3 do.py nhac
```

Mỗi lần được nhắc: nhấn Ctrl+Alt+Z, thấy Lớp phủ thì nhấn ESC. Có 20 lần, cách nhau 7 giây.

## 4. Vẽ theo chuột (T-3)

Nhấn Ctrl+Alt+Z, nhấn giữ chuột trái và rê liên tục khắp màn hình trong 5 giây, thả ra, rồi ESC.

## 5. Bộ nhớ (REQ-123, OKR-2)

Đợi tới khi SnapVN chạy được ít nhất 5 phút, rồi:

```bash
python3 do.py xem
```

- [ ] `OKR-3 … ĐẠT` (trung vị tối đa 300 ms, không lần nào quá 500 ms)
- [ ] `T-1 … ĐẠT` (vùng R không rỗng ở cả 20 lần)
- [ ] `T-3 … ĐẠT` (trung vị tối đa 16,7 ms mỗi khung)
- [ ] `OKR-2 … ĐẠT` (tối đa 100 MB)

Chép nguyên phần in ra màn hình, kèm tệp `~/.local/state/snapvn/timing.log`. Có dòng `chậm:` thì giữ lại cả dòng đó.

## 6. Ảnh dán đúng (REQ-67, REQ-69, REQ-70, REQ-71)

Ở 100% rồi 150% (Settings → Displays → Scale): chụp, kéo chọn một vùng, nhấn Enter, rồi:

```bash
python3 paste.py
```

- [ ] Lớp phủ đóng khi nhấn Enter; `pasted.png` là đúng vùng đã chọn, nét như màn hình.
- [ ] Kích thước in ra bằng hiệu toạ độ trên nhãn Kính lúp cộng 1. Ví dụ kéo từ (500,400) đến (950,700) cho `pasted 451 301`.
- [ ] Làm ba lần liên tiếp, lần nào cũng đúng.

## 7. Không lọt biểu tượng chia sẻ (REQ-109)

Mở một ứng dụng có biểu tượng trên Khay nếu có. Làm 5 cặp: chụp, chọn vùng phủ hết thanh trên, Enter, dán vào LibreOffice Writer hoặc GIMP; rồi chụp lại như vậy sau 1, 2, 3, 4 và 2 giây.

- [ ] Không ảnh nào trong 10 ảnh có biểu tượng cam, vệt cam, hay biểu tượng Khay bị đôi hoặc lệch chỗ.

## 8. Đóng và thoát

- [ ] ESC đóng Lớp phủ ngay (REQ-32).
- [ ] Khay → `Thoát`: biểu tượng biến mất và `pgrep -x snapvn` không in gì (REQ-08, REQ-09).

## Dọn sau khi kiểm

```bash
bash install-dev.sh --remove
rm -r ~/.local/state/snapvn
```
