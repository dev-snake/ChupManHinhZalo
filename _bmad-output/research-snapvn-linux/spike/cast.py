#!/usr/bin/env python3
"""Đo đường chụp thứ hai: portal ScreenCast + PipeWire, lấy một khung hình thô mỗi lần.

cast.py <số lần>. Lần đầu GNOME hỏi chọn màn hình; các lần sau dùng restore_token.
"""
import os, statistics as st, sys, time
import gi
from gi.repository import GdkPixbuf, Gio, GLib

for lib in ("Gst", "GstApp"):
    gi.require_version(lib, "1.0")
from gi.repository import Gst, GstApp  # noqa: E402,F401

HERE = os.path.dirname(os.path.abspath(__file__))
PORTAL, PATH = "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"
SC = "org.freedesktop.portal.ScreenCast"
BUS = Gio.bus_get_sync(Gio.BusType.SESSION)
BUS.call_sync(PORTAL, PATH, "org.freedesktop.host.portal.Registry", "Register",
              GLib.Variant("(sa{sv})", ("vn.snapvn.Spike", {})), None, 0, -1, None)
Gst.init(None)
S = lambda v: GLib.Variant("s", v)
U = lambda v: GLib.Variant("u", v)
count = 0


def request(method, sig, args, opts):
    global count
    count += 1
    token = f"c{os.getpid()}_{count}"
    path = f"{PATH}/request/{BUS.get_unique_name()[1:].replace('.', '_')}/{token}"
    loop, out = GLib.MainLoop(), []
    sub = BUS.signal_subscribe(PORTAL, "org.freedesktop.portal.Request", "Response", path, None, 0,
                               lambda *a: (out.extend(a[5].unpack()), loop.quit()))
    BUS.call_sync(PORTAL, PATH, SC, method,
                  GLib.Variant(sig, (*args, {**opts, "handle_token": S(token)})), None, 0, -1, None)
    loop.run()
    BUS.signal_unsubscribe(sub)
    if out[0]:
        sys.exit(f"{method}: mã {out[0]}")
    return out[1]


def grab(token, save=False):
    t0 = time.monotonic()
    ses = request("CreateSession", "(a{sv})", (), {"session_handle_token": S(f"s{count}")})["session_handle"]
    opts = {"types": U(1), "cursor_mode": U(1), "persist_mode": U(2)}
    if token:
        opts["restore_token"] = S(token)
    request("SelectSources", "(oa{sv})", (ses,), opts)
    res = request("Start", "(osa{sv})", (ses, ""), {})
    t1 = time.monotonic()
    node = res["streams"][0][0]
    ret, fds = BUS.call_with_unix_fd_list_sync(PORTAL, PATH, SC, "OpenPipeWireRemote",
                                               GLib.Variant("(oa{sv})", (ses, {})), None, 0, -1, None, None)
    fd = fds.get(ret.unpack()[0])
    pipe = Gst.parse_launch(f"pipewiresrc fd={fd} path={node} ! videoconvert ! "
                            "video/x-raw,format=RGBA ! appsink name=s sync=false max-buffers=1")
    pipe.set_state(Gst.State.PLAYING)
    sample = pipe.get_by_name("s").try_pull_sample(5 * Gst.SECOND)
    t2 = time.monotonic()
    if not sample:
        sys.exit("không có khung hình")
    c = sample.get_caps().get_structure(0)
    size = c.get_value("width"), c.get_value("height")
    if save:
        ok, m = sample.get_buffer().map(Gst.MapFlags.READ)
        GdkPixbuf.Pixbuf.new_from_bytes(GLib.Bytes.new(m.data), GdkPixbuf.Colorspace.RGB, True, 8,
                                        *size, size[0] * 4).savev(HERE + "/frame.png", "png", [], [])
    pipe.set_state(Gst.State.NULL)
    BUS.call_sync(PORTAL, ses, "org.freedesktop.portal.Session", "Close", None, None, 0, -1, None)
    return res.get("restore_token"), size, (t1 - t0) * 1000, (t2 - t1) * 1000


token, *_ = grab(None)
print("có restore_token:", bool(token), flush=True)
rows = []
for _ in range(int(sys.argv[1])):
    time.sleep(0.4)
    token, size, a, b = grab(token)
    rows.append((a, b, a + b))
time.sleep(10)  # GNOME giữ biểu tượng chia sẻ thêm vài giây sau khi phiên đóng
grab(token, save=True)  # frame.png: xem biểu tượng chia sẻ có lọt vào ảnh không
print(len(rows), "lần", size)
for name, col in zip(("mở phiên", "khung đầu", "TỔNG"), zip(*rows)):
    print(f"{name:10} trung vị {st.median(col):5.0f}  nhỏ nhất {min(col):5.0f}  lớn nhất {max(col):5.0f}")
