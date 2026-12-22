#!/bin/bash
# Dựng gói .deb cho Ubuntu 26.04 amd64 (AD-20). Chạy trên Ubuntu 26.04 hoặc WSL Ubuntu 26.04.
# Không đăng gói này công khai khi câu hỏi sở hữu trí tuệ OQ-5 chưa được chốt (INV-7).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
id=io.github.dev_snake.SnapVN
target=${CARGO_TARGET_DIR:-$here/target}
ver=$(sed -n 's/^version = "\(.*\)"/\1/p' "$here/Cargo.toml" | head -1)
# Tệp chạy không chứa đường dẫn thư mục của người dựng.
export RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$(dirname "$here")=."
CARGO_TARGET_DIR=$target cargo build --release --manifest-path "$here/Cargo.toml"

root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
chmod 755 "$root"
install -Dm755 "$target/release/snapvn" "$root/usr/bin/snapvn"
install -Dm644 "$here/data/$id.svg" "$root/usr/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "$here/data/$id-symbolic.svg" "$root/usr/share/icons/hicolor/symbolic/apps/$id-symbolic.svg"
install -Dm644 "$here/../LICENSE" "$root/usr/share/doc/snapvn/copyright"
mkdir -p "$root/usr/share/applications" "$root/DEBIAN"
sed "s|@BIN@|/usr/bin/snapvn|" "$here/data/$id.desktop" > "$root/usr/share/applications/$id.desktop"
chmod 644 "$root/usr/share/applications/$id.desktop"
cat > "$root/DEBIAN/control" <<EOF
Package: snapvn
Version: $ver
Architecture: amd64
Maintainer: dev-snake <dev-snake@users.noreply.github.com>
Installed-Size: $(du -sk "$root/usr" | cut -f1)
Depends: libc6 (>= 2.43), libcairo2, libgcc-s1, libpango-1.0-0, libglib2.0-0t64, libgraphene-1.0-0, libgtk-4-1 (>= 4.14), libpipewire-0.3-0t64, xdg-desktop-portal-gnome (>= 50)
Recommends: gnome-shell-ubuntu-extensions
Section: graphics
Priority: optional
Description: Chụp vùng màn hình, chú thích, copy hoặc lưu PNG
 Công cụ chụp màn hình cho Ubuntu GNOME Wayland, gọi bằng phím tắt.
EOF
mkdir -p "$here/target"
out=$here/target/snapvn_${ver}_amd64.deb
dpkg-deb --root-owner-group --build "$root" "$out" >/dev/null
cp "$out" "$here/target/snapvn_amd64.deb"   # tên cố định cho link tải bản mới nhất
echo "Đã tạo $out"
