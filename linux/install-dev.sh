#!/bin/bash
# Cài tạm SnapVN cho người dùng hiện tại, để GNOME nhận ra app id. Gói .deb thuộc story 4.
# Dùng: install-dev.sh [tệp chạy]   (mặc định: target/release/snapvn)
#       install-dev.sh --remove     gỡ tệp chạy, tệp .desktop và biểu tượng
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
id=io.github.dev_snake.SnapVN
data=${XDG_DATA_HOME:-$HOME/.local/share}
bin=$HOME/.local/bin/snapvn
desktop=$data/applications/$id.desktop
icon=$data/icons/hicolor/scalable/apps/$id.svg
tray=$data/icons/hicolor/symbolic/apps/$id-symbolic.svg
if [ "${1:-}" = --remove ]; then
  rm -f "$bin" "$desktop" "$icon" "$tray"
  exit
fi
install -Dm755 "${1:-$here/target/release/snapvn}" "$bin"
install -Dm644 "$here/data/$id.svg" "$icon"
install -Dm644 "$here/data/$id-symbolic.svg" "$tray"
touch "$data/icons/hicolor"   # GNOME thấy mốc mới thì nạp lại icon
mkdir -p "$(dirname "$desktop")"
sed "s|@BIN@|$bin|" "$here/data/$id.desktop" > "$desktop"
echo "Đã cài $bin"
