#!/usr/bin/env python3
"""Đo PSS (MB) khi chờ của một ứng dụng GTK4 tối thiểu, theo GSK_RENDERER. Chạy trong máy ảo.

Mỗi tiến trình: nạp GTK (a), mở cửa sổ toàn màn hình với ảnh 1920x1200 rồi đóng (b), chờ 2 giây (c).
"""
import os, subprocess, sys


def pss():
    d = dict(l.split(":") for l in open("/proc/self/smaps_rollup").read().splitlines()[1:])
    return " ".join(f"{k}={int(d[k].split()[0]) / 1024:.0f}" for k in ("Pss", "Pss_Anon", "Pss_File"))


if len(sys.argv) == 1:
    for r in ("cairo", "ngl", "vulkan"):
        p = subprocess.run([sys.executable, __file__, r], env={**os.environ, "GSK_RENDERER": r},
                           capture_output=True, text=True, timeout=20)
        print(p.stdout, end="")
    sys.exit()
base = pss()
import gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gdk, GLib, Gtk
Gtk.init()
a, loop = pss(), GLib.MainLoop()
win = Gtk.Window(decorated=False)
win.set_child(Gtk.Picture.new_for_paintable(
    Gdk.MemoryTexture.new(1920, 1200, Gdk.MemoryFormat.B8G8R8X8, GLib.Bytes.new(os.urandom(1920 * 1200 * 4)), 7680)))
win.fullscreen()
win.present()


def close():
    global name, b
    name, b = win.get_native().get_renderer().__class__.__name__, pss()
    win.destroy()
    GLib.timeout_add(2000, loop.quit)


GLib.timeout_add(1500, close)
loop.run()
del win
print(f"{sys.argv[1]:7}{name}\n  python trống {base}\n  nạp GTK      {a}\n  đang mở      {b}\n  đã đóng      {pss()}")
