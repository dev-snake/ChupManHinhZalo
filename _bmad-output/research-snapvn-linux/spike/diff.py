#!/usr/bin/env python3
"""So cast.png với clean.png: số điểm lệch, khung bao, và màu ở chỗ biểu tượng chia sẻ (1520,24)."""
import os
from gi.repository import GdkPixbuf

D = os.path.dirname(os.path.abspath(__file__))


def load(n):
    b = GdkPixbuf.Pixbuf.new_from_file(f"{D}/{n}.png")
    c, s, d = b.get_n_channels(), b.get_rowstride(), b.get_pixels()
    return b.get_width(), b.get_height(), lambda x, y: d[y * s + x * c:y * s + x * c + 3]


w, h, a = load("cast")
W, H, b = load("clean")
print("kích thước", (w, h), (W, H))
bad = [(x, y) for y in range(h) for x in range(w) if a(x, y) != b(x, y)]
if bad:
    xs, ys = zip(*bad)
    print("lệch", len(bad), "khung", min(xs), min(ys), max(xs), max(ys), "ngoài thanh trên", sum(y >= 48 for y in ys))
print("cast", tuple(a(1520, 24)), "clean", tuple(b(1520, 24)))
