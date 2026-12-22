#!/bin/bash
# Chạy trong máy ảo: Khay đang hiện, chụp nguội rồi chụp lại sau 1, 1, 2 giây, cho từng đường lấy khung nhanh.
setsid python3 /mnt/spike/probe.py tray 45 > /tmp/tray.log 2>&1 &
sleep 1.5
for how in "${@:-portal}"; do
  rm -rf /tmp/probe; echo "== $how"
  timeout 25 python3 /mnt/spike/probe.py $how 6 1 1 2 2>/tmp/e; grep -v Warning /tmp/e | tail -3
  python3 /mnt/spike/probe_diff.py 4 2>&1
  cp /tmp/probe/s0.png /mnt/spike/$how-s0.png; cp /tmp/probe/s1.png /mnt/spike/$how-s1.png
done
