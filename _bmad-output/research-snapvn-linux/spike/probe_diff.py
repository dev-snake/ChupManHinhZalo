#!/usr/bin/env python3
"""So ảnh của probe.py (chạy trong máy ảo). In khung bao các điểm lệch trên thanh trên và ngoài nó, rồi thử vá.

Ảnh 0 là lần chụp nguội: s0 sạch, c0 dính biểu tượng. R = khung bao điểm lệch s0 với c0 trên thanh trên.
Lần chụp sau: nếu si[R] giống c0[R] thì chép s0[R] đè lên, rồi so lại với s0.
"""
import sys
import gi
gi.require_version("GdkPixbuf", "2.0")
from gi.repository import GdkPixbuf

BAR = 48  # thanh trên, px vật lý ở 150%


def png(p):
    b = GdkPixbuf.Pixbuf.new_from_file(p)
    n, s, d, w, h = b.get_n_channels(), b.get_rowstride(), b.get_pixels(), b.get_width(), b.get_height()
    return w, h, [b"".join(d[y * s + x * n:y * s + x * n + 3] for x in range(w)) if y < BAR else
                  bytes(d[y * s:y * s + w * n]) for y in range(h)]


def raw(p):
    d = open(p, "rb").read()
    head, _, d = d.partition(b"\n")
    w, h = map(int, head.split())
    s = len(d) // h
    return w, h, [d[y * s:y * s + w * 3] for y in range(h)]


def box(a, b, tol=0):
    w, _, A = a
    B, pts = b[2], []
    for y in range(BAR):
        if A[y] != B[y]:
            pts += [(x, y) for x in range(w) if max(abs(p - q) for p, q in zip(A[y][3*x:3*x+3], B[y][3*x:3*x+3])) > tol]
    if not pts:
        return None
    xs, ys = zip(*pts)
    return min(xs), min(ys), max(xs), max(ys), len(pts)


def cut(img, r):
    return [img[2][y][3 * r[0]:3 * r[2] + 3] for y in range(r[1], r[3] + 1)]


D, n = "/tmp/probe/", int(sys.argv[1])
S, C = [png(f"{D}s{i}.png") for i in range(n)], [raw(f"{D}c{i}.raw") for i in range(n)]
R = box(S[0], C[0])
print("R = s0 khác c0:", R)
for i in range(1, n):
    print(f"s{i} khác s0:", box(S[i], S[0]), "| c%d khác c0:" % i, box(C[i], C[0]))
    if R:
        same = cut(S[i], R) == cut(C[0], R)
        rows = list(S[i][2])
        for y, row in zip(range(R[1], R[3] + 1), cut(S[0], R)):
            rows[y] = rows[y][:3 * R[0]] + row + rows[y][3 * R[2] + 3:]
        print(f"   s{i}[R] == c0[R]: {same}; sau vá còn lệch s0:", box((S[i][0], 0, rows), S[0]))
