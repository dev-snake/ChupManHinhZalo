#!/usr/bin/env python3
"""So ảnh dán (pasted.png) với ảnh màn hình máy ảo: cmp.py <màn hình.png>. Chạy trong máy ảo."""
import os, sys
from gi.repository import GdkPixbuf

D = os.path.dirname(os.path.abspath(__file__))


def load(p):
    b = GdkPixbuf.Pixbuf.new_from_file(p)
    n, s, d = b.get_n_channels(), b.get_rowstride(), b.get_pixels()
    return b.get_width(), b.get_height(), [
        [d[y * s + x * n:y * s + x * n + 3] for x in range(b.get_width())] for y in range(b.get_height())]


w, h, a = load(D + "/pasted.png")
W, H, b = load(sys.argv[1])
x0, y0 = map(int, sys.argv[2:4])
bad = sum(a[y][x] != b[y0 + y][x0 + x] for y in range(h) for x in range(w))
print(f"dán {w}x{h}, màn hình {W}x{H}, lệch {bad}/{w * h} điểm")
