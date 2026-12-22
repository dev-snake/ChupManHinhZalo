#!/bin/bash
# Chạy trong WSL: dựng bản đo (feature timing) và gom mọi thứ cần mang sang máy thật vào một tệp.
set -euo pipefail
repo=$(cd "$(dirname "$0")/../../../.." && pwd)
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$HOME/snapvn-target}
cargo build --release --features timing --manifest-path "$repo/snapvn-linux/Cargo.toml"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
d=$tmp/snapvn-s1
spike=$repo/_bmad-output/research-snapvn-linux/spike
mkdir -p "$d"
cp -r "$repo/snapvn-linux/data" "$repo/snapvn-linux/install-dev.sh" "$d/"
cp "$CARGO_TARGET_DIR/release/snapvn" "$d/snapvn"
cp "$spike/keylog.py" "$spike/paste.py" "$repo/_bmad-output/epic-snapvn-linux/tickets/s1-may-that/do.py" "$d/"
mkdir -p "$repo/snapvn-linux/target"
tar -C "$tmp" -czf "$repo/snapvn-linux/target/snapvn-s1.tar.gz" snapvn-s1
echo "Đã tạo snapvn-linux/target/snapvn-s1.tar.gz"
