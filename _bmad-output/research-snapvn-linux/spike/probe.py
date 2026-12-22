#!/usr/bin/env python3
"""Thử cho arch-epic SnapVN Linux (mã bỏ đi). Chạy trong phiên GNOME của máy ảo.

probe.py tray <giây>       hiện biểu tượng Khay qua StatusNotifierItem
probe.py portal <nghỉ...>  mỗi số là một lần chụp ghép Screenshot + ScreenCast của portal, sau <nghỉ> giây
                           <nghỉ>:<trễ>  gọi Screenshot muộn hơn ScreenCast <trễ> ms, để tìm khoảng an toàn
probe.py mutter <nghỉ...>  như trên, nhưng khung nhanh lấy từ org.gnome.Mutter.ScreenCast với is-recording
Ảnh ghi vào thư mục /tmp/probe: c<i>.raw (khung nhanh) và s<i>.png (ảnh sạch).
"""
import os, shutil, sys, time
import gi
from gi.repository import Gio, GLib

PORTAL, PATH = "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"
BUS = Gio.bus_get_sync(Gio.BusType.SESSION)
OUT, TOKEN = "/tmp/probe/", "/mnt/spike/token"
V = GLib.Variant
GUARD = int(os.environ.get("GUARD", 0))
os.makedirs(OUT, exist_ok=True)

SNI = """<node><interface name="org.kde.StatusNotifierItem">
<property name="Category" type="s" access="read"/><property name="Id" type="s" access="read"/>
<property name="Title" type="s" access="read"/><property name="Status" type="s" access="read"/>
<property name="IconName" type="s" access="read"/><property name="ItemIsMenu" type="b" access="read"/>
<property name="Menu" type="o" access="read"/>
<method name="Activate"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
</interface></node>"""


def tray(sec):
    props = {"Category": V("s", "ApplicationStatus"), "Id": V("s", "snapvn"), "Title": V("s", "SnapVN"),
             "Status": V("s", "Active"), "IconName": V("s", "applets-screenshooter-symbolic"),
             "ItemIsMenu": V("b", False), "Menu": V("o", "/NO_DBUSMENU")}
    info = Gio.DBusNodeInfo.new_for_xml(SNI).interfaces[0]
    BUS.register_object("/StatusNotifierItem", info,
                        lambda *a: a[-1].return_value(None), lambda *a: props.get(a[4]), None)
    BUS.call_sync("org.kde.StatusNotifierWatcher", "/StatusNotifierWatcher", "org.kde.StatusNotifierWatcher",
                  "RegisterStatusNotifierItem", V("(s)", ("/StatusNotifierItem",)), None, 0, -1, None)
    loop = GLib.MainLoop()
    GLib.timeout_add_seconds(sec, loop.quit)
    loop.run()


def capture(i, how, delay=0):
    """Một lần chụp: Screenshot trước, khung nhanh ngay sau, như bản thử."""
    from gi.repository import Gst
    t0, loop, st = time.monotonic(), GLib.MainLoop(), {"left": 2}
    ms = lambda: round((time.monotonic() - t0) * 1000)

    def part():
        st["left"] -= 1
        if not st["left"]:
            loop.quit()

    def request(iface, method, sig, args, opts, done):
        st["n"] = st.get("n", 0) + 1
        tok = f"p{os.getpid()}_{i}_{st['n']}"
        path = f"{PATH}/request/{BUS.get_unique_name()[1:].replace('.', '_')}/{tok}"

        def resp(_b, _s, _p, _i, _n, params):
            BUS.signal_unsubscribe(sub)
            done(*params.unpack())
        sub = BUS.signal_subscribe(PORTAL, "org.freedesktop.portal.Request", "Response", path, None, 0, resp)
        BUS.call(PORTAL, PATH, iface, method, V(sig, (*args, {**opts, "handle_token": V("s", tok)})),
                 None, 0, -1, None, None)

    def on_shot(code, res):
        st["shot"] = ms()
        if code:
            sys.exit(f"Screenshot: mã {code}")
        shutil.move(Gio.File.new_for_uri(res["uri"]).get_path(), f"{OUT}s{i}.png")
        part()

    def stream(src, close):
        pipe = Gst.parse_launch(f"pipewiresrc {src} ! videoconvert ! video/x-raw,format=RGB ! "
                                "appsink name=s sync=false max-buffers=1 emit-signals=true")

        def frame(sample):
            if "cast" not in st:
                st["cast"] = ms()
                c = sample.get_caps().get_structure(0)
                buf = sample.get_buffer()
                with open(f"{OUT}c{i}.raw", "wb") as f:
                    f.write(b"%d %d\n" % (c.get_value("width"), c.get_value("height")))
                    f.write(buf.extract_dup(0, buf.get_size()))
                pipe.set_state(Gst.State.NULL)
                close()
                st["stop"] = ms()
                part()
            return False

        def sample(sink):
            GLib.idle_add(frame, sink.emit("pull-sample"))
            return Gst.FlowReturn.OK
        pipe.get_by_name("s").connect("new-sample", sample)
        pipe.set_state(Gst.State.PLAYING)
        st["pipe"] = pipe

    def portal():
        sc = "org.freedesktop.portal.ScreenCast"
        ses = {}

        def created(_c, r):
            ses["p"] = r["session_handle"]
            request(sc, "SelectSources", "(oa{sv})", (ses["p"],),
                    {"types": V("u", 1), "cursor_mode": V("u", 1), "persist_mode": V("u", 2),
                     "restore_token": V("s", open(TOKEN).read())}, selected)

        def selected(*_a):
            wait = GUARD - ms()  # GUARD: Start không sớm hơn chừng này ms kể từ lúc gọi Screenshot
            GLib.timeout_add(wait, start) if wait > 0 else start()

        def start():
            st["start"] = ms()
            request(sc, "Start", "(osa{sv})", (ses["p"], ""), {}, started)

        def started(_c, r):
            open(TOKEN, "w").write(r["restore_token"])
            ret, fds = BUS.call_with_unix_fd_list_sync(PORTAL, PATH, sc, "OpenPipeWireRemote",
                                                       V("(oa{sv})", (ses["p"], {})), None, 0, -1, None, None)
            stream(f"fd={fds.get(ret.unpack()[0])} path={r['streams'][0][0]}", lambda: BUS.call_sync(
                PORTAL, ses["p"], "org.freedesktop.portal.Session", "Close", None, None, 0, -1, None))
        request(sc, "CreateSession", "(a{sv})", (), {"session_handle_token": V("s", f"probe{os.getpid()}_{i}")}, created)

    def mutter():
        name, sc = "org.gnome.Mutter.ScreenCast", "org.gnome.Mutter.ScreenCast"
        ses = BUS.call_sync(name, "/org/gnome/Mutter/ScreenCast", sc, "CreateSession",
                            V("(a{sv})", ({},)), None, 0, -1, None).unpack()[0]
        strm = BUS.call_sync(name, ses, sc + ".Session", "RecordMonitor", V("(sa{sv})", (
            "Virtual-1", {"cursor-mode": V("u", 0), "is-recording": V("b", True)})), None, 0, -1, None).unpack()[0]
        BUS.signal_subscribe(name, sc + ".Stream", "PipeWireStreamAdded", strm, None, 0, lambda *a: stream(
            f"path={a[5].unpack()[0]}", lambda: BUS.call_sync(name, ses, sc + ".Session", "Stop", None, None, 0, -1, None)))
        BUS.call_sync(name, ses, sc + ".Session", "Start", None, None, 0, -1, None)

    shoot = lambda: request("org.freedesktop.portal.Screenshot", "Screenshot", "(sa{sv})", ("",),
                            {"interactive": V("b", False)}, on_shot)
    GLib.timeout_add(delay, shoot) if delay else shoot()
    {"portal": portal, "mutter": mutter}[how]()
    guard = GLib.timeout_add_seconds(12, lambda: os._exit(print(f"quá giờ {st}", flush=True) or 1))
    loop.run()
    GLib.source_remove(guard)
    print(how, i, {k: st.get(k) for k in ("start", "cast", "stop", "shot")}, flush=True)


if sys.argv[1] == "tray":
    tray(int(sys.argv[2]))
else:
    BUS.call_sync(PORTAL, PATH, "org.freedesktop.host.portal.Registry", "Register",
                  V("(sa{sv})", ("vn.snapvn.Spike", {})), None, 0, -1, None)
    gi.require_version("Gst", "1.0")
    from gi.repository import Gst
    Gst.init(None)
    for i, rest in enumerate(sys.argv[2:]):
        rest, _, delay = rest.partition(":")
        time.sleep(float(rest))
        capture(i, sys.argv[1], int(delay or 0))
