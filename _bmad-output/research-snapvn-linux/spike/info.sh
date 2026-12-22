python3 /mnt/spike/png.py /mnt/spike/screen.png 2>/dev/null
gdctl set --logical-monitor --primary --monitor Virtual-1 --mode 1920x1200@59.998 --scale 1.5; echo rc=$?
sleep 2; gdctl show -v 2>&1 | grep -E "Scale|1920x1200|scales" | head
dpkg-query -W gir1.2-gstreamer-1.0 gstreamer1.0-pipewire gir1.2-gst-plugins-base-1.0 2>&1
gst-inspect-1.0 pipewiresrc 2>&1 | head -3; ls /usr/lib/x86_64-linux-gnu/gstreamer-1.0 | grep -E "pipewire|app"
