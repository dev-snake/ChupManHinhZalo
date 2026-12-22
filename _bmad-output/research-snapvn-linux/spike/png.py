#!/usr/bin/env python3
"""Đo riêng thời gian nén PNG của ảnh màn hình (cùng thư viện GdkPixbuf mà GNOME Shell dùng)."""
import statistics as st, sys, time
from gi.repository import GdkPixbuf

b = GdkPixbuf.Pixbuf.new_from_file(sys.argv[1])
t = []
for _ in range(5):
    a = time.monotonic()
    b.savev("/tmp/x.png", "png", [], [])
    t.append((time.monotonic() - a) * 1000)
print(b.get_width(), b.get_height(), "nén PNG trung vị", round(st.median(t)), "ms")
