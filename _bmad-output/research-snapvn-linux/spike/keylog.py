#!/usr/bin/env python3
"""Ghi thời điểm nhấn phím Z từ evdev (us, CLOCK_MONOTONIC). Chỉ dùng trong máy ảo thử, cần root."""
import fcntl, glob, os, select, struct

fds = []
for p in glob.glob("/dev/input/event*"):
    fd = os.open(p, os.O_RDONLY)
    fcntl.ioctl(fd, 0x400445A0, struct.pack("i", 1))  # EVIOCSCLOCKID = MONOTONIC
    fds.append(fd)
out = open(os.path.dirname(os.path.abspath(__file__)) + "/keys.log", "a", buffering=1)
while True:
    for fd in select.select(fds, [], [])[0]:
        for s, us, typ, code, val in struct.iter_unpack("llHHi", os.read(fd, 24 * 64)):
            if typ == 1 and code == 44 and val == 1:
                out.write(f"{s * 1000000 + us}\n")
