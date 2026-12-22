# AGENTS.md

## Quy ước làm việc (chủ dự án)

- Mỗi phần việc xong (story, bản vá, tài liệu) thì commit ngay, trước khi bắt đầu phần mới. Không push nếu chưa được yêu cầu.
- Trao đổi bằng tiếng Việt.

## SnapVN (`snapvn/`)

- Rust stable MSVC, chỉ phụ thuộc `windows` / `windows-numerics` =0.101.0 và `snapvn-core`. Nhắm Windows 11 x64 trước, Windows 10 làm sau.
- Kiểm tra: `cargo clippy --manifest-path snapvn/Cargo.toml -- -D warnings`, `cargo test --manifest-path snapvn/Cargo.toml`, `cargo build --release --manifest-path snapvn/Cargo.toml`.
- `snapvn-core/` (hình học, số đo, bố cục hai thanh) dùng chung cho Windows và Linux, không phụ thuộc crate nào. Kiểm tra: `cargo clippy --manifest-path snapvn-core/Cargo.toml --all-targets -- -D warnings`, `cargo test --manifest-path snapvn-core/Cargo.toml`. Sửa crate này thì chạy lại cả kiểm tra của `snapvn`.
- Đo độ trễ: build với `--features timing`, đọc `%LOCALAPPDATA%\SnapVN\timing.log`. Thử panic: `--features fault`, phím F trong Lớp phủ.
- Chạy thử và đo pixel: `_bmad-output/research-zalo-screenshot-tool/imports/snapvn-s1/rerun.sh` (build release rồi chạy lại), `imports/obs-r2/u "<lệnh>"` (phím, chuột, chụp màn hình), `obs-r2/an4.py` và `obs-r2/px.py` (đo pixel). Số đo chuẩn của Zalo: `_bmad-output/research-zalo-screenshot-tool/okr1-checklist.md`.
- Gõ đường dẫn qua script: dùng clipboard và Ctrl+V, vì bộ gõ Telex làm sai ký tự khi gõ phím.
- Không chụp màn hình sau khi nhấn ESC trong Lớp phủ Ctrl+Alt+A của Zalo: cửa sổ Zalo hiện lại và để lộ danh sách chat.
