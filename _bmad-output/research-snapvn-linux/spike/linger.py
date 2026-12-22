#!/usr/bin/env python3
"""Chạy trong WSL: sau một lần chụp, biểu tượng chia sẻ còn trên màn hình bao lâu (giây)."""
import os, subprocess, sys, tempfile, time, zlib, struct

VM = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "vm", "vm.py")


def pixel(path, x, y):
    d = open(path, "rb").read()
    w, _h, _depth, ctype = struct.unpack(">IIBB", d[16:26])
    n, i, idat = {2: 3, 6: 4}[ctype], 8, b""
    while i < len(d):
        size, kind = struct.unpack(">I4s", d[i:i + 8])
        idat += d[i + 8:i + 8 + size] if kind == b"IDAT" else b""
        i += size + 12
    raw, prev = zlib.decompressobj().decompress(idat, (w * n + 1) * (y + 1)), bytes(w * n)
    for r in range(y + 1):
        f, line = raw[r * (w * n + 1)], bytearray(raw[r * (w * n + 1) + 1:(r + 1) * (w * n + 1)])
        for k in range(w * n):
            a, b = line[k - n] if k >= n else 0, prev[k]
            c = prev[k - n] if k >= n else 0
            pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
            line[k] = (line[k] + (0, a, b, (a + b) // 2,
                                  a if pa <= pb and pa <= pc else b if pb <= pc else c)[f]) & 255
        prev = line
    return tuple(prev[x * n:x * n + 3])


run = lambda *a: subprocess.run([sys.executable, VM, *a], check=True)
run("key", "ctrl-alt-z", ",", "sleep", "0.9", ",", "key", "esc")
t0 = time.time() - 0.9
tmp = tempfile.mkdtemp()
last = 0
while time.time() - t0 < 9:
    t = time.time() - t0
    run("shot", tmp + "/s.png")
    if pixel(tmp + "/s.png", 1520, 24)[0] > 150:
        last = t
    time.sleep(0.25)
print(f"biểu tượng thấy lần cuối {last:.1f} giây sau khi nhấn phím")
