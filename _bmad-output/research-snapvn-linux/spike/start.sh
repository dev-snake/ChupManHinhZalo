#!/bin/bash
# Cài tệp .desktop và chạy bản thử trong phiên GNOME của máy ảo.
D=$(cd "$(dirname "$0")" && pwd)
mkdir -p ~/.local/share/applications
cat > ~/.local/share/applications/vn.snapvn.Spike.desktop <<X
[Desktop Entry]
Type=Application
Name=SnapVN Spike
Exec=python3 $D/spike.py
Icon=applets-screenshooter-symbolic
X
pkill -f spike.py; pgrep -f keylog.py >/dev/null || sudo setsid python3 "$D/keylog.py" >/dev/null 2>&1 &
sleep 0.5
setsid python3 "$D/spike.py" "$@" > "$D/spike.err" 2>&1 &
sleep 2.5
cat "$D/spike.log" "$D/spike.err"
