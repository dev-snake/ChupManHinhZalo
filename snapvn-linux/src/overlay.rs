//! Lớp phủ: chọn vùng trên Ảnh đóng băng (REQ-26 đến REQ-40, REQ-82, REQ-106 đến REQ-108).

use crate::capture::Frozen;
use crate::{output, paint, task, timing};
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use gtk4::{cairo, gdk, gio, glib, gsk, Snapshot};
use snapvn_core::geom::{self, Rect, Sel};
use snapvn_core::theme::{self, px};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Kết cục của một Lớp phủ, báo cho `app`.
pub enum Outcome {
    Copied,
    Cancelled,
    /// Lỗi khi xuất ảnh; Lớp phủ vẫn mở.
    Failed(String),
    /// Panic trong một callback.
    Crashed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    None,
    New(i32, i32),
    Resize(usize, Rect),
}

/// Trạng thái chọn vùng, không dính tới GTK.
#[derive(Debug)]
struct Select {
    sel: Option<Sel>,
    drag: Drag,
    mouse: (i32, i32),
    size: (i32, i32),
    dpi: u32,
}

impl Select {
    fn new(w: u32, h: u32, dpi: u32) -> Self {
        Select {
            sel: None,
            drag: Drag::None,
            mouse: (0, 0),
            size: (w as i32, h as i32),
            dpi,
        }
    }

    fn rect(&self) -> Option<Rect> {
        self.sel.map(|s| s.rect().clamp(self.size.0, self.size.1))
    }

    fn put(&mut self, x: i32, y: i32) {
        self.mouse = (x.clamp(0, self.size.0 - 1), y.clamp(0, self.size.1 - 1));
    }

    fn press(&mut self, x: i32, y: i32) {
        self.put(x, y);
        let (x, y) = self.mouse;
        self.drag = match self.rect() {
            None => Drag::New(x, y),
            Some(r) => match geom::hit_handle(&r, x, y, px(theme::HANDLE_HIT, self.dpi) as i32) {
                Some(h) => Drag::Resize(h, r),
                None => Drag::None,
            },
        };
    }

    /// Trả về `true` khi cần vẽ lại.
    fn motion(&mut self, x: i32, y: i32) -> bool {
        self.put(x, y);
        let (x, y) = self.mouse;
        match self.drag {
            Drag::None => return false,
            Drag::New(x0, y0) => {
                let th = px(theme::DRAG_THRESHOLD, self.dpi) as i32;
                if self.sel.is_none() && (x - x0).abs() <= th && (y - y0).abs() <= th {
                    return false;
                }
                self.sel = Some(Sel {
                    x0,
                    y0,
                    x1: x,
                    y1: y,
                });
            }
            Drag::Resize(h, r) => self.sel = Some(geom::resize(&r, h, x, y)),
        }
        true
    }

    fn release(&mut self) {
        self.drag = Drag::None;
    }
}

/// Mọi thứ cần để vẽ; nằm trong widget.
pub struct View {
    img: cairo::ImageSurface,
    bright: Option<gsk::RenderNode>,
    dark: Option<gsk::RenderNode>,
    hint: Option<gsk::RenderNode>,
    select: Select,
}

fn surface(bgrx: Vec<u8>, w: u32, h: u32) -> Result<cairo::ImageSurface, String> {
    cairo::ImageSurface::create_for_data(
        bgrx,
        cairo::Format::Rgb24,
        w as i32,
        h as i32,
        w as i32 * 4,
    )
    .map_err(|e| e.to_string())
}

impl View {
    fn set_image(&mut self, f: Frozen) -> Result<(), String> {
        let dark = surface(paint::dim(&f.bgrx), f.w, f.h)?;
        self.img = surface(f.bgrx, f.w, f.h)?;
        self.bright = paint::image_node(&self.img);
        self.dark = paint::image_node(&dark);
        Ok(())
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Canvas {
        pub view: RefCell<Option<View>>,
        pub painted: Cell<bool>,
        pub crashed: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Canvas {
        const NAME: &'static str = "SnapvnCanvas";
        type Type = super::Canvas;
        type ParentType = gtk4::Widget;
    }

    impl ObjectImpl for Canvas {}

    impl WidgetImpl for Canvas {
        fn snapshot(&self, snap: &Snapshot) {
            task::guard(
                || self.crashed.set(true),
                || {
                    if let Some(v) = self.view.borrow().as_ref() {
                        self.draw(v, snap);
                        self.painted.set(true);
                    }
                },
            );
        }
    }

    impl Canvas {
        fn draw(&self, v: &View, snap: &Snapshot) {
            let obj = self.obj();
            let (w, dpi) = (v.img.width() as f32, v.select.dpi);
            // Từ đây mọi toạ độ là px vật lý (AD-10).
            let k = obj.width() as f32 / w;
            snap.scale(k, k);
            if let Some(n) = &v.dark {
                snap.append_node(n);
            }
            if let Some(r) = v.select.rect() {
                let inner =
                    paint::bounds(r.l as f32, r.t as f32, r.r as f32 + 1.0, r.b as f32 + 1.0);
                if let Some(n) = &v.bright {
                    snap.push_clip(&inner);
                    snap.append_node(n);
                    snap.pop();
                }
                paint::frame(snap, &r, dpi);
                if v.select.drag != Drag::None {
                    paint::magnifier(snap, &obj.pango_context(), &v.img, v.select.mouse, dpi);
                }
            }
            if let Some(n) = &v.hint {
                snap.append_node(n);
            }
        }
    }
}

glib::wrapper! {
    pub struct Canvas(ObjectSubclass<imp::Canvas>)
        @extends gtk4::Widget,
        @implements gtk4::Accessible, gtk4::Buildable, gtk4::ConstraintTarget;
}

struct Inner {
    win: gtk4::Window,
    canvas: Canvas,
    on: Box<dyn Fn(Outcome)>,
    dpi: u32,
    size: (u32, u32),
    /// Ảnh đang hiện là ảnh sạch.
    clean: Cell<bool>,
    /// Đã nhấn Enter, đang đợi ảnh sạch hoặc đang nén PNG.
    copying: Cell<bool>,
    active: Cell<bool>,
    closed: Cell<bool>,
    /// Số khung đã vẽ, đếm tới 2.
    paints: Cell<u8>,
    hint_timer: RefCell<Option<glib::SourceId>>,
    /// Số khung gần nhất đã ghi và các mốc lên màn hình khi kéo chọn (T-3).
    #[cfg(feature = "timing")]
    frames: RefCell<(i64, Vec<i64>)>,
}

pub struct Overlay(Rc<Inner>);

impl Overlay {
    /// Mở Lớp phủ toàn màn hình. `token` là mã kích hoạt của GNOME, để cửa sổ được nhận bàn phím.
    pub fn open(
        app: &gtk4::Application,
        frozen: Frozen,
        clean: bool,
        token: Option<String>,
        on: impl Fn(Outcome) + 'static,
    ) -> Result<Overlay, String> {
        let (w, h) = (frozen.w, frozen.h);
        let dpi = (96.0 * frozen.scale).round() as u32;
        let canvas: Canvas = glib::Object::new();
        let tip = theme::TIPS[glib::random_int_range(0, theme::TIPS.len() as i32) as usize];
        let mut view = View {
            img: cairo::ImageSurface::create(cairo::Format::Rgb24, 1, 1)
                .map_err(|e| e.to_string())?,
            bright: None,
            dark: None,
            hint: paint::hint(&canvas.pango_context(), w as f32, dpi, tip),
            select: Select::new(w, h, dpi),
        };
        view.set_image(frozen)?;
        canvas.imp().view.replace(Some(view));
        canvas.set_cursor_from_name(Some("crosshair"));

        let win = gtk4::Window::builder()
            .application(app)
            .title(theme::APP_NAME)
            .decorated(false)
            .child(&canvas)
            .build();
        if let Some(t) = token {
            win.set_startup_id(&t);
        }
        let me = Rc::new(Inner {
            win,
            canvas,
            on: Box::new(on),
            dpi,
            size: (w, h),
            clean: Cell::new(clean),
            copying: Cell::new(false),
            active: Cell::new(false),
            closed: Cell::new(false),
            paints: Cell::new(0),
            hint_timer: RefCell::new(None),
            #[cfg(feature = "timing")]
            frames: RefCell::default(),
        });
        me.connect();
        me.win.fullscreen();
        me.win.present();
        timing::mark("open_ms");
        Ok(Overlay(me))
    }

    /// Thay Ảnh đóng băng bằng ảnh sạch, giữ nguyên Vùng chọn (REQ-107).
    pub fn set_clean(&self, f: Frozen) -> Result<(), String> {
        let me = &self.0;
        if (f.w, f.h) != me.size {
            return Err("ảnh sạch khác cỡ".into());
        }
        if let Some(v) = me.canvas.imp().view.borrow_mut().as_mut() {
            v.set_image(f)?;
        }
        me.clean.set(true);
        me.canvas.queue_draw();
        if me.copying.get() {
            me.export();
        }
        Ok(())
    }

    /// Đóng cửa sổ và giải phóng ảnh (REQ-80).
    pub fn close(self) {
        let me = self.0;
        me.closed.set(true);
        if let Some(t) = me.hint_timer.take() {
            t.remove();
        }
        if let Ok(mut v) = me.canvas.imp().view.try_borrow_mut() {
            v.take();
        }
        me.win.destroy();
        // Trả bộ nhớ về hệ điều hành sau khi GTK dọn xong cửa sổ.
        glib::timeout_add_local_once(Duration::from_millis(200), || {
            extern "C" {
                fn malloc_trim(pad: usize) -> i32;
            }
            // SAFETY: hàm của glibc, an toàn khi gọi ở bất kỳ luồng nào.
            unsafe { malloc_trim(0) };
        });
    }
}

impl Inner {
    /// Chạy một callback của GTK; panic thì báo `Crashed` thay vì làm chết tiến trình (REQ-83).
    fn run<T>(self: &Rc<Self>, f: impl FnOnce(&Rc<Self>) -> T) -> Option<T> {
        if self.closed.get() {
            return None;
        }
        let r = task::guard(|| (self.on)(Outcome::Crashed), || f(self));
        if self.canvas.imp().crashed.take() {
            (self.on)(Outcome::Crashed);
        }
        r
    }

    fn point(&self, x: f64, y: f64) -> (i32, i32) {
        // Con trỏ ở điểm ảnh p có toạ độ logic trong [p, p+1) / tỷ lệ.
        let k = self.size.0 as f64 / self.canvas.width().max(1) as f64;
        ((x * k + 1e-3).floor() as i32, (y * k + 1e-3).floor() as i32)
    }

    fn select<T>(&self, f: impl FnOnce(&mut Select) -> T) -> Option<T> {
        self.canvas
            .imp()
            .view
            .borrow_mut()
            .as_mut()
            .map(|v| f(&mut v.select))
    }

    fn connect(self: &Rc<Self>) {
        let keys = gtk4::EventControllerKey::new();
        let me = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, _| {
            if let Some(me) = me.upgrade() {
                me.run(|me| me.key(key));
            }
            glib::Propagation::Stop
        });
        self.win.add_controller(keys);

        let drag = gtk4::GestureDrag::new();
        drag.set_button(gdk::BUTTON_PRIMARY);
        let me = Rc::downgrade(self);
        drag.connect_drag_begin(move |_, x, y| {
            if let Some(me) = me.upgrade() {
                me.run(|me| {
                    if !me.copying.get() {
                        let (x, y) = me.point(x, y);
                        me.select(|s| s.press(x, y));
                        me.canvas.queue_draw();
                    }
                });
            }
        });
        let me = Rc::downgrade(self);
        drag.connect_drag_update(move |g, dx, dy| {
            if let (Some(me), Some((x, y))) = (me.upgrade(), g.start_point()) {
                me.run(|me| {
                    let (x, y) = me.point(x + dx, y + dy);
                    if me.select(|s| s.motion(x, y)) == Some(true) {
                        me.canvas.queue_draw();
                    }
                });
            }
        });
        let me = Rc::downgrade(self);
        drag.connect_drag_end(move |_, _, _| {
            if let Some(me) = me.upgrade() {
                me.run(|me| {
                    me.select(Select::release);
                    me.canvas.queue_draw();
                    #[cfg(feature = "timing")]
                    me.log_frames();
                });
            }
        });
        self.canvas.add_controller(drag);

        let me = Rc::downgrade(self);
        self.win.connect_is_active_notify(move |w| {
            if let Some(me) = me.upgrade() {
                me.run(|me| {
                    if w.is_active() {
                        me.active.set(true);
                    } else if me.active.get() {
                        (me.on)(Outcome::Cancelled); // mất focus (REQ-82)
                    }
                });
            }
        });
        let me = Rc::downgrade(self);
        self.win.connect_close_request(move |_| {
            if let Some(me) = me.upgrade() {
                me.run(|me| (me.on)(Outcome::Cancelled));
            }
            glib::Propagation::Stop
        });

        let me = Rc::downgrade(self);
        self.win.connect_realize(move |w| {
            let Some(clock) = w.surface().map(|s| s.frame_clock()) else {
                return;
            };
            let me = me.clone();
            clock.connect_after_paint(move |c| {
                if let Some(me) = me.upgrade() {
                    me.run(|me| me.after_paint(c));
                }
            });
        });
    }

    /// Theo dõi khung hình đầu, rồi bắt đầu đếm 5 giây của Hộp gợi ý (REQ-31).
    fn after_paint(self: &Rc<Self>, clock: &gdk::FrameClock) {
        #[cfg(feature = "timing")]
        if self.select(|s| s.drag != Drag::None) == Some(true) {
            self.note_frame(clock);
        }
        if !self.canvas.imp().painted.get() || self.paints.get() > 1 {
            return;
        }
        self.paints.set(self.paints.get() + 1);
        if self.paints.get() == 1 {
            timing::mark("painted_ms");
            #[cfg(feature = "timing")]
            {
                let (c, n) = (clock.clone(), clock.frame_counter());
                glib::timeout_add_local_once(Duration::from_millis(150), move || {
                    let t = c.timings(n).map(|t| t.presentation_time());
                    if let Some(t) = t.filter(|t| *t > 0) {
                        timing::mark_at("shown_ms", t);
                    }
                });
            }
            // Đồng hồ khung chỉ chạy tiếp khi khung này đã lên màn hình; đếm giờ từ lúc đó.
            clock.request_phase(gdk::FrameClockPhase::PAINT);
            return;
        }
        let me = Rc::downgrade(self);
        let id =
            glib::timeout_add_local_once(Duration::from_millis(theme::HINT_MS as u64), move || {
                if let Some(me) = me.upgrade() {
                    me.hint_timer.take(); // nguồn này đã chạy xong, `close` không được gỡ nữa
                    me.run(|me| {
                        if let Some(v) = me.canvas.imp().view.borrow_mut().as_mut() {
                            v.hint = None;
                        }
                        me.canvas.queue_draw();
                    });
                }
            });
        self.hint_timer.replace(Some(id));
    }

    /// Gom mốc lên màn hình của các khung đã xong. Đồng hồ khung chỉ nhớ một số khung gần nhất.
    #[cfg(feature = "timing")]
    fn note_frame(&self, clock: &gdk::FrameClock) {
        let mut f = self.frames.borrow_mut();
        let now = clock.frame_counter();
        for n in f.0.max(now - 30) + 1..now {
            let Some(t) = clock.timings(n).filter(|t| t.is_complete()) else {
                break;
            };
            f.0 = n;
            if t.presentation_time() > 0 {
                f.1.push(t.presentation_time());
            }
        }
    }

    /// Ghi thời gian giữa hai khung hình khi kéo chọn (T-3).
    #[cfg(feature = "timing")]
    fn log_frames(&self) {
        let t = std::mem::take(&mut self.frames.borrow_mut().1);
        let mut d: Vec<f64> = t
            .windows(2)
            .map(|w| (w[1] - w[0]) as f64 / 1000.0)
            .collect();
        d.sort_by(f64::total_cmp);
        if let (Some(mid), Some(max)) = (d.get(d.len() / 2), d.last()) {
            timing::line(&format!(
                "drag frames={} median_ms={mid:.1} max_ms={max:.1}",
                t.len()
            ));
        }
    }

    fn key(self: &Rc<Self>, key: gdk::Key) {
        match key {
            gdk::Key::Escape => (self.on)(Outcome::Cancelled),
            gdk::Key::Return | gdk::Key::KP_Enter => {
                let ready = self.select(|s| s.sel.is_some() && s.drag == Drag::None);
                if ready == Some(true) && !self.copying.replace(true) && self.clean.get() {
                    self.export();
                }
                // Ảnh sạch chưa tới: `set_clean` sẽ chép (REQ-108).
            }
            #[cfg(feature = "fault")]
            gdk::Key::f => panic!("lỗi giả lập"),
            _ => {}
        }
    }

    /// Cắt ảnh sạch, nén PNG ở luồng phụ, đặt vào clipboard.
    fn export(self: &Rc<Self>) {
        let mut img = None;
        if let Some(v) = self.canvas.imp().view.borrow().as_ref() {
            if let Some(r) = v.select.rect() {
                let _ = v
                    .img
                    .with_data(|d| img = Some(output::crop(d, self.size.0, &r)));
            }
        }
        let (me, dpi) = (self.clone(), self.dpi);
        let on_panic = {
            let me = self.clone();
            move || (me.on)(Outcome::Crashed)
        };
        task::spawn(on_panic, async move {
            let res = match img {
                Some(img) => gio::spawn_blocking(move || output::png(img, dpi))
                    .await
                    .map_err(|_| "luồng nén PNG bị panic".to_string()),
                None => Err("không đọc được ảnh".into()),
            };
            if me.closed.get() {
                return; // người dùng đã ESC trong lúc nén (INV-6)
            }
            let res = res.and_then(|png| output::to_clipboard(&me.win.clipboard(), png));
            me.copying.set(false);
            (me.on)(match res {
                Ok(()) => Outcome::Copied,
                Err(e) => Outcome::Failed(e),
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sel() -> Select {
        Select::new(1920, 1200, 144)
    }

    #[test]
    fn drag_selects_from_press_to_pointer() {
        let mut s = sel();
        s.press(900, 700);
        assert!(s.motion(500, 400));
        s.release();
        let r = s.rect().unwrap();
        assert_eq!((r.l, r.t, r.width(), r.height()), (500, 400, 401, 301));
    }

    #[test]
    fn click_without_drag_selects_nothing() {
        let mut s = sel();
        s.press(500, 400);
        assert!(!s.motion(502, 401));
        s.release();
        assert!(s.rect().is_none());
    }

    #[test]
    fn second_press_only_resizes_by_a_handle() {
        let mut s = sel();
        s.press(500, 400);
        s.motion(900, 700);
        s.release();
        s.press(700, 550);
        assert!(!s.motion(720, 560));
        s.release();
        s.press(903, 698);
        s.motion(1000, 800);
        s.release();
        let r = s.rect().unwrap();
        assert_eq!((r.l, r.t, r.r, r.b), (500, 400, 1000, 800));
    }

    #[test]
    fn pointer_outside_stays_on_screen() {
        let mut s = sel();
        s.press(100, 100);
        s.motion(5000, -20);
        assert_eq!(s.mouse, (1919, 0));
        let r = s.rect().unwrap();
        assert_eq!((r.t, r.r), (0, 1919));
    }
}
