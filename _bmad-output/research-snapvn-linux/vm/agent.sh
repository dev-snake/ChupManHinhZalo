#!/bin/bash
# Chạy trong phiên GNOME của máy ảo thử: thực thi lệnh vm.py gửi qua thư mục chia sẻ.
cd "$(dirname "$0")" || exit 1
while :; do
  for c in *.cmd; do
    [ -e "$c" ] || continue
    k=${c%.cmd}; mv "$c" "$k.run"
    bash "$k.run" > "$k.out" 2>&1 < /dev/null
    rm "$k.run"; touch "$k.done"
  done
  sleep 0.05
done
