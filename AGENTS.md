# AGENTS.md

## Quy ước làm việc (chủ dự án)

- Mỗi phần việc xong (story, bản vá, tài liệu) thì commit ngay, trước khi bắt đầu phần mới. Không push nếu chưa được yêu cầu.
- Trao đổi bằng tiếng Việt.

## SnapVN (`snapvn/`)

- Rust stable MSVC, chỉ phụ thuộc `windows` / `windows-numerics` =0.101.0 và `snapvn-core`. Nhắm Windows 11 x64 trước, Windows 10 làm sau.
- Kiểm tra: `cargo clippy --manifest-path snapvn/Cargo.toml -- -D warnings`, `cargo test --manifest-path snapvn/Cargo.toml`, `cargo build --release --manifest-path snapvn/Cargo.toml`.
- `snapvn-core/` (hình học, số đo, bố cục hai thanh, Dấu vẽ, icon) dùng chung cho Windows và Linux, không phụ thuộc crate nào. Kiểm tra: `cargo clippy --manifest-path snapvn-core/Cargo.toml --all-targets -- -D warnings`, `cargo test --manifest-path snapvn-core/Cargo.toml`. Sửa crate này thì chạy lại cả kiểm tra của `snapvn`.
- Đo độ trễ: build với `--features timing`, đọc `%LOCALAPPDATA%\SnapVN\timing.log`. Thử panic: `--features fault`, phím F trong Lớp phủ.
- Chạy thử và đo pixel: `_bmad-output/research-zalo-screenshot-tool/imports/snapvn-s1/rerun.sh` (build release rồi chạy lại), `imports/obs-r2/u "<lệnh>"` (phím, chuột, chụp màn hình), `obs-r2/an4.py` và `obs-r2/px.py` (đo pixel). Số đo chuẩn của Zalo: `_bmad-output/research-zalo-screenshot-tool/okr1-checklist.md`.
- Gõ đường dẫn qua script: dùng clipboard và Ctrl+V, vì bộ gõ Telex làm sai ký tự khi gõ phím.
- Không chụp màn hình sau khi nhấn ESC trong Lớp phủ Ctrl+Alt+A của Zalo: cửa sổ Zalo hiện lại và để lộ danh sách chat.

## SnapVN Linux (`snapvn-linux/`)

- Rust trong kho Ubuntu 26.04, chỉ phụ thuộc `gtk4` =0.11.5, `pipewire` =0.10.1 và `snapvn-core`. Build trong WSL Ubuntu 26.04, cần `cargo rust-clippy rustfmt libgtk-4-dev libpipewire-0.3-dev clang pkg-config`. Đặt `CARGO_TARGET_DIR=~/snapvn-target` để build ngoài ổ `/mnt/f`.
- Kiểm tra: `cargo clippy --manifest-path snapvn-linux/Cargo.toml --all-targets --all-features -- -D warnings`, `cargo test --manifest-path snapvn-linux/Cargo.toml`, `cargo build --release --manifest-path snapvn-linux/Cargo.toml`.
- `install-dev.sh` cài tạm tệp chạy, `.desktop` và biểu tượng cho người dùng hiện tại; thiếu tệp `.desktop` thì GNOME không nhận app id.
- Đo độ trễ: `--features timing`, đọc `~/.local/state/snapvn/timing.log`. Lỗi giả lập: `--features fault` với `SNAPVN_FAULT=slow,shot,cast,clip`, hoặc phím F trong Lớp phủ để panic.
- Thử hành vi trong máy ảo: `_bmad-output/research-snapvn-linux/vm/`. Từ Git Bash, đặt `MSYS_NO_PATHCONV=1` khi gọi `wsl.exe`.
