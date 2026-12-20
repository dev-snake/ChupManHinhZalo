- source_plan: `_bmad-output/epic-chup-man-hinh/tickets/story-chup-vung-va-copy-plan.md`
  summary: Khi đã có Vùng chọn, kéo ở ngoài Vùng chọn chưa tạo được Vùng chọn mới.
  evidence: Review S1 #2 (maybe-false). Cần quan sát Zalo 26.12.10 xem kéo ngoài Vùng chọn có tạo vùng mới không; S2 quyết định cùng với hành vi của công cụ vẽ.
- source_plan: `_bmad-output/epic-chup-man-hinh/tickets/story-chup-vung-va-copy-plan.md`
  summary: Chưa xử lý đổi DPI khi ứng dụng đang chạy (WM_DPICHANGED); DPI chỉ đọc một lần lúc khởi động.
  evidence: Review S1 #8 (maybe-false, có thể medium). Kiểm bằng cách đổi Scale trong Settings khi SnapVN đang chạy rồi chụp.
- source_plan: `_bmad-output/epic-chup-man-hinh/tickets/story-chu-thich-va-luu-plan.md`
  summary: Alt+D (chọn bút) không tới SnapVN trên máy chủ dự án; có thể một chương trình khác đang hook bàn phím.
  evidence: Log WM_SYSKEYDOWN chỉ có 0x12 cho Alt+D, còn Alt+B và Alt+T có 0x42 và 0x54; RegisterHotKey(Alt+D) vẫn thành công. Kiểm bằng cách tắt bộ gõ tiếng Việt hoặc các tiện ích bàn phím rồi thử lại.
