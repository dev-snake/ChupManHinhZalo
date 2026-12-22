#!/usr/bin/env python3
"""Bản thử kỹ thuật SnapVN trên GNOME Wayland (mã bỏ đi, không phải sản phẩm).

Phím tắt qua portal GlobalShortcuts -> chụp hai đường cùng lúc -> cửa sổ toàn màn hình
-> kéo chọn vùng -> Enter copy. Lớp phủ mở bằng ảnh tới trước (thường là ScreenCast, nhanh
nhưng dính biểu tượng chia sẻ), rồi thay bằng ảnh sạch của Screenshot khi portal nén PNG xong.
--setup: cửa sổ xin quyền. --dump: lưu hai ảnh để so. --slow: ảnh sạch trễ thêm 2 giây. Mốc thời gian (CLOCK_MONOTONIC, us) ghi vào spike.log.
"""
import json, os, sys, time
import gi

from gi.repository import Gio, GLib, GObject

APP_ID = "vn.snapvn.Spike"
HERE = os.path.dirname(os.path.abspath(__file__))
PORTAL, PATH = "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"


def log(event, **kw):
    with open(HERE + "/spike.log", "a") as f:
        f.write(json.dumps({"t": time.monotonic_ns() // 1000, "ev": event, **kw}) + "\n")


BUS = Gio.bus_get_sync(Gio.BusType.SESSION)  # giữ tham chiếu: mất kết nối là mất app id


def register():
    """Phải chạy trước khi nạp GTK: GTK gọi portal lúc khởi tạo, sau đó Register bị từ chối."""
    try:
        BUS.call_sync(
            PORTAL, PATH, "org.freedesktop.host.portal.Registry", "Register",
            GLib.Variant("(sa{sv})", (APP_ID, {})), None, 0, -1, None)
        log("register", ok=True)
    except GLib.Error as e:
        log("register", ok=False, err=e.message)


register()
for lib, ver in (("Gdk", "4.0"), ("Graphene", "1.0"), ("Gtk", "4.0"), ("Gst", "1.0"), ("GstApp", "1.0")):
    gi.require_version(lib, ver)
from gi.repository import Gdk, Graphene, Gst, GstApp, Gtk  # noqa: E402,F401

Gst.init(None)


class Portal:
    def __init__(self):
        self.bus = BUS
        self.n = 0

    def call(self, iface, method, args, reply=None):
        return self.bus.call_sync(PORTAL, PATH, iface, method, args, reply, 0, -1, None)

    def request(self, iface, method, make_args, done):
        """Gọi một phương thức kiểu Request và nhận kết quả qua tín hiệu Response."""
        self.n += 1
        token = f"snapvn{os.getpid()}_{self.n}"
        sender = self.bus.get_unique_name()[1:].replace(".", "_")
        path = f"{PATH}/request/{sender}/{token}"

        def on_response(_b, _s, _p, _i, _n, params):
            self.bus.signal_unsubscribe(sub)
            done(*params.unpack())

        sub = self.bus.signal_subscribe(PORTAL, "org.freedesktop.portal.Request", "Response",
                                        path, None, 0, on_response)
        self.call(iface, method, make_args({"handle_token": GLib.Variant("s", token)}))


class Cast:
    """Lấy một khung hình thô qua portal ScreenCast. done(texture hoặc None)."""
    SC = "org.freedesktop.portal.ScreenCast"
    TOKEN = HERE + "/token"
    n = 0

    def __init__(self, portal, done):
        self.p, self.done, self.pipe, self.ses = portal, done, None, None
        Cast.n += 1
        self.p.request(self.SC, "CreateSession", lambda o: GLib.Variant("(a{sv})", ({
            **o, "session_handle_token": GLib.Variant("s", f"cast{os.getpid()}_{Cast.n}")},)),
            self.created)

    def created(self, code, res):
        if code:
            return self.finish(None)
        self.ses = res["session_handle"]
        opts = {k: GLib.Variant("u", v) for k, v in
                (("types", 1), ("cursor_mode", 1), ("persist_mode", 2))}
        if os.path.exists(self.TOKEN):
            opts["restore_token"] = GLib.Variant("s", open(self.TOKEN).read())
        self.p.request(self.SC, "SelectSources", lambda o: GLib.Variant(
            "(oa{sv})", (self.ses, {**o, **opts})), self.selected)

    def selected(self, code, _res):
        if code:
            return self.finish(None)
        self.p.request(self.SC, "Start", lambda o: GLib.Variant("(osa{sv})", (self.ses, "", o)),
                       self.started)

    def started(self, code, res):
        if code:
            return self.finish(None)
        if res.get("restore_token"):
            with open(self.TOKEN, "w") as f:
                f.write(res["restore_token"])
        ret, fds = BUS.call_with_unix_fd_list_sync(
            PORTAL, PATH, self.SC, "OpenPipeWireRemote",
            GLib.Variant("(oa{sv})", (self.ses, {})), None, 0, -1, None, None)
        self.pipe = Gst.parse_launch(
            f"pipewiresrc fd={fds.get(ret.unpack()[0])} path={res['streams'][0][0]} ! videoconvert ! "
            "video/x-raw,format=BGRx ! appsink name=s sync=false max-buffers=1 emit-signals=true")
        self.pipe.get_by_name("s").connect("new-sample", self.on_sample)
        self.pipe.set_state(Gst.State.PLAYING)

    def on_sample(self, sink):
        sample = sink.emit("pull-sample")
        GLib.idle_add(self.on_frame, sample, priority=GLib.PRIORITY_HIGH)
        return Gst.FlowReturn.OK

    def on_frame(self, sample):
        if self.done:
            c = sample.get_caps().get_structure(0)
            w, h = c.get_value("width"), c.get_value("height")
            buf = sample.get_buffer()
            data = buf.extract_dup(0, buf.get_size())
            self.finish(Gdk.MemoryTexture.new(w, h, Gdk.MemoryFormat.B8G8R8X8,
                                              GLib.Bytes.new(data), w * 4))
        return False

    def finish(self, tex):
        done, self.done = self.done, None
        if done:
            done(tex)
        GLib.idle_add(self.close)  # dọn sau khi lớp phủ đã dựng

    def close(self):
        if self.pipe:
            self.pipe.set_state(Gst.State.NULL)
        if self.ses:
            BUS.call(PORTAL, self.ses, "org.freedesktop.portal.Session", "Close",
                     None, None, 0, -1, None, None)
        self.pipe = self.ses = None
        return False


class Overlay(Gtk.Window):
    def __init__(self, app, texture, times, clean):
        super().__init__(application=app, decorated=False, title="SnapVN spike")
        self.tex, self.times, self.sel, self.first = texture, times, None, True
        self.clean, self.want_copy, self.src = clean, False, "shot" if clean else "cast"
        self.canvas = Canvas(self)
        self.set_child(self.canvas)
        keys = Gtk.EventControllerKey()
        keys.connect("key-pressed", self.on_key)
        self.add_controller(keys)
        drag = Gtk.GestureDrag()
        drag.connect("drag-begin", lambda g, x, y: self.select(x, y, 0, 0))
        drag.connect("drag-update", self.on_drag)
        self.add_controller(drag)
        self.connect("realize", self.on_realize)
        self.connect("notify::is-active", lambda *_: log("active", v=self.is_active()))
        self.fullscreen()
        self.present()

    def on_realize(self, _w):
        self.clock = self.get_frame_clock()
        self.clock.connect("after-paint", self.after_paint)

    def after_paint(self, clock):
        if self.first and self.canvas.painted:
            self.first = False
            GLib.timeout_add(150, self.report, clock.get_frame_counter())

    def report(self, frame):
        timing = self.clock.get_timings(frame)
        shown = timing.get_presentation_time() if timing else 0
        s = self.get_native().get_surface()
        log("shown", activated=self.times[0], ready=self.times[1], presented=shown, src=self.src,
            tex=[self.tex.get_width(), self.tex.get_height()],
            win=[self.canvas.get_width(), self.canvas.get_height()], scale=s.get_scale())
        return False

    def set_clean(self, tex):
        """Thay ảnh ScreenCast bằng ảnh sạch, giữ nguyên vùng chọn."""
        self.tex, self.clean = tex, True
        self.canvas.queue_draw()
        if self.want_copy:
            self.copy()
            self.close()

    def select(self, x, y, w, h):
        self.sel = (min(x, x + w), min(y, y + h), abs(w), abs(h))
        self.canvas.queue_draw()

    def on_drag(self, g, dx, dy):
        _, x, y = g.get_start_point()
        self.select(x, y, dx, dy)

    def on_key(self, _c, key, _code, _state):
        if key == Gdk.KEY_Escape:
            self.close()
        elif key in (Gdk.KEY_Return, Gdk.KEY_KP_Enter) and self.sel:
            if self.clean:
                self.copy()
                self.close()
            else:
                self.want_copy = True  # ảnh sạch chưa tới: đợi rồi mới copy
                log("copy-wait")
        return True

    def copy(self):
        k = self.tex.get_width() / self.canvas.get_width()
        x, y, w, h = self.sel
        x0, y0, x1, y1 = (round(v * k) for v in (x, y, x + w, y + h))
        W, H = self.tex.get_width(), self.tex.get_height()
        x0, y0, x1, y1 = max(x0, 0), max(y0, 0), min(x1, W), min(y1, H)
        dl = Gdk.TextureDownloader.new(self.tex)
        dl.set_format(Gdk.MemoryFormat.R8G8B8A8)
        data, stride = dl.download_bytes()
        raw = data.get_data()
        rows = b"".join(raw[r * stride + x0 * 4:r * stride + x1 * 4] for r in range(y0, y1))
        crop = Gdk.MemoryTexture.new(x1 - x0, y1 - y0, Gdk.MemoryFormat.R8G8B8A8,
                                     GLib.Bytes.new(rows), (x1 - x0) * 4)
        crop.save_to_png(HERE + "/copied.png")
        value = GObject.Value(Gdk.Texture, crop)  # kiểu MemoryTexture thì GTK không xuất PNG
        ok = self.get_clipboard().set_content(Gdk.ContentProvider.new_for_value(value))
        log("copy", ok=ok, px=[x0, y0, x1 - x0, y1 - y0])


class Canvas(Gtk.Widget):
    def __init__(self, win):
        super().__init__(hexpand=True, vexpand=True)
        self.win, self.painted = win, False

    def do_snapshot(self, snap):
        w, h = self.get_width(), self.get_height()
        full = Graphene.Rect().init(0, 0, w, h)
        snap.append_texture(self.win.tex, full)
        dim = Gdk.RGBA(0.2, 0.2, 0.2, 0.5)
        if self.win.sel:
            x, y, sw, sh = self.win.sel
            for r in ((0, 0, w, y), (0, y + sh, w, h - y - sh),
                      (0, y, x, sh), (x + sw, y, w - x - sw, sh)):
                snap.append_color(dim, Graphene.Rect().init(*r))
        else:
            snap.append_color(dim, full)
        self.painted = True


class Spike(Gtk.Application):
    def __init__(self):
        super().__init__(application_id=APP_ID)
        self.busy = False

    def do_startup(self):
        Gtk.Application.do_startup(self)
        self.hold()
        self.portal = Portal()
        self.bind()

    def do_activate(self):
        """Cửa sổ thiết lập: GNOME chỉ cho ứng dụng đang được focus hiện hộp hỏi quyền."""
        if "--setup" not in sys.argv:
            return
        win = Gtk.ApplicationWindow(application=self, title="Thiết lập SnapVN",
                                    default_width=420, default_height=160)
        btn = Gtk.Button(label="Cấp quyền chụp màn hình", halign=Gtk.Align.CENTER,
                         valign=Gtk.Align.CENTER)

        def done(code, res):
            log("permission", code=code, uri=res.get("uri"))
            if not code:
                Gio.File.new_for_uri(res["uri"]).delete()
                Cast(self.portal, lambda tex: (log("permission-cast", ok=tex is not None),
                                               win.close()))

        btn.connect("clicked", lambda _b: self.take(done))
        win.set_child(btn)
        win.present()

    def take(self, done):
        self.portal.request("org.freedesktop.portal.Screenshot", "Screenshot",
                            lambda o: GLib.Variant("(sa{sv})", ("", {
                                **o, "interactive": GLib.Variant("b", False)})), done)

    def bind(self):
        gs = "org.freedesktop.portal.GlobalShortcuts"

        def created(code, res):
            log("session", code=code)
            if code:
                return
            self.session = res["session_handle"]
            self.portal.bus.signal_subscribe(PORTAL, gs, "Activated", PATH, None, 0,
                                             self.on_activated)
            sc = [("capture", {"description": GLib.Variant("s", "Chụp màn hình SnapVN"),
                               "preferred_trigger": GLib.Variant("s", "CTRL+ALT+z")})]
            self.portal.request(gs, "BindShortcuts",
                                lambda o: GLib.Variant("(oa(sa{sv})sa{sv})",
                                                       (self.session, sc, "", o)),
                                lambda c, r: log("bind", code=c, res=repr(r)))

        self.portal.request(gs, "CreateSession", lambda o: GLib.Variant(
            "(a{sv})", ({**o, "session_handle_token": GLib.Variant("s", "snapvn")},)), created)

    def on_activated(self, *_a):
        t = time.monotonic_ns() // 1000
        log("activated")
        if self.busy:
            return
        # shot_done: chưa nhận lần chụp mới khi Screenshot của lần này chưa xong
        self.busy, self.win, self.closed, self.shot_done = True, None, False, False

        def ms():
            return (time.monotonic_ns() // 1000 - t) / 1000

        def show(tex, clean):
            self.win = Overlay(self, tex, (t, time.monotonic_ns() // 1000), clean)
            self.win.connect("close-request", self.on_closed)

        def on_shot(code, res):
            log("screenshot", code=code, ms=ms())
            self.shot_done = True
            tex = None
            if not code:
                f = Gio.File.new_for_uri(res["uri"])
                if not self.closed:
                    tex = Gdk.Texture.new_from_file(f)
                f.delete()  # portal để lại tệp trên đĩa
            if self.closed or (code and not self.win):
                self.busy = False
            elif tex and self.win:
                old = self.win.tex
                self.win.set_clean(tex)
                log("swap", ms=ms())
                if "--dump" in sys.argv:
                    old.save_to_png(HERE + "/cast.png")
                    tex.save_to_png(HERE + "/clean.png")
            elif tex:
                show(tex, True)

        def cast(tex):
            log("cast", ok=tex is not None, ms=ms())
            if tex and not self.win and not self.shot_done:
                show(tex, False)

        shot = on_shot
        if "--slow" in sys.argv:  # giả lập ảnh sạch tới trễ 2 giây
            shot = lambda c, r: GLib.timeout_add(2000, lambda: bool(on_shot(c, r)))
        self.take(shot)  # gọi trước để GNOME chụp trước khi biểu tượng chia sẻ và lớp phủ hiện
        Cast(self.portal, cast)

    def on_closed(self, _w):
        self.closed = True
        self.busy = not self.shot_done
        log("closed")
        return False


Spike().run(sys.argv[:1])
