#!/usr/bin/env python3
"""Tiến trình khác đọc ảnh từ clipboard, in kích thước và lưu pasted.png."""
import os
import gi

gi.require_version("Gtk", "4.0")
from gi.repository import GLib, Gtk

app = Gtk.Application(application_id="vn.snapvn.Paste")


def activate(a):
    w = Gtk.ApplicationWindow(application=a, title="Dán", default_width=300, default_height=200)

    def got(cb, res):
        try:
            t = cb.read_texture_finish(res)
            t.save_to_png(os.path.dirname(os.path.abspath(__file__)) + "/pasted.png")
            print("pasted", t.get_width(), t.get_height())
        except Exception as e:
            print("lỗi", e)
        a.quit()

    def read():
        cb = w.get_clipboard()
        print("formats", cb.get_formats().to_string()[:200])
        cb.read_texture_async(None, got)

    def active(*_):
        if w.is_active():
            GLib.timeout_add(500, read)  # đợi compositor báo nội dung clipboard sau khi có focus

    w.connect("notify::is-active", active)
    w.present()


app.connect("activate", activate)
app.run([])
