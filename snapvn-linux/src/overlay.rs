//! Cửa sổ Lớp phủ: nối GTK với `Board`, vẽ và xuất ảnh (REQ-26 đến REQ-84, REQ-106 đến REQ-108).

use crate::board::{Act, Board, Drag};
use crate::capture::Frozen;
use crate::entry::{self, Entry};
use crate::output::{self, Image};
use crate::{annot, mem, paint, task, timing};
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use gtk4::{cairo, gdk, gio, glib, graphene, gsk, pango, Snapshot};
use snapvn_core::annot::{Mark, Pixels};
use snapvn_core::geom::Rect;
use snapvn_core::theme;
use snapvn_core::toolbar::Hit;
use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// Kết cục của một Lớp phủ, báo cho `app`.
pub enum Outcome {
    Copied,
    Saved,
    Cancelled,
    /// Lỗi khi xuất ảnh: câu báo cho người dùng. Lớp phủ vẫn mở.
    Failed(String),
    /// Panic trong một callback.
    Crashed,
}

/// Nơi nhận Ảnh kết quả.
enum Job {
    Copy,
    Save(PathBuf),
}

/// Mọi thứ cần để vẽ; nằm trong widget.
pub struct View {
    img: cairo::ImageSurface,
    bright: Option<gsk::RenderNode>,
    dark: Option<gsk::RenderNode>,
    hint: Option<gsk::RenderNode>,
    board: Board,
    /// Tooltip của ô đang rê chuột đã tới lúc hiện.
    tip: bool,
    /// Nút vẽ của các Dấu vẽ đã xong và của hai thanh, dựng lại khi có thay đổi.
    marks: RefCell<Option<(u32, Option<gsk::RenderNode>)>>,
    bars: RefCell<Option<(paint::Bars, Option<gsk::RenderNode>)>>,
}

/// Chạy `f` với điểm ảnh của `img`.
fn pixels<T>(img: &cairo::ImageSurface, f: impl FnOnce(&Pixels) -> T) -> Option<T> {
    let (w, h) = (img.width() as u32, img.height() as u32);
    let mut out = None;
    img.with_data(|px| out = Some(f(&Pixels { px, w, h })))
        .ok()?;
    out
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

/// Ảnh kết quả: phần Ảnh đóng băng trong Vùng chọn cùng mọi Dấu vẽ (REQ-67, REQ-68).
fn compose(
    img: &cairo::ImageSurface,
    r: &Rect,
    marks: &[Mark],
    ctx: &pango::Context,
    dpi: u32,
) -> Result<Image, String> {
    let cut = |img: &cairo::ImageSurface, r: &Rect| {
        pixels(img, |p| output::crop(p.px, p.w, r)).ok_or("không đọc được ảnh".to_string())
    };
    if marks.is_empty() {
        return cut(img, r);
    }
    let (w, h) = (r.width() as i32, r.height() as i32);
    let out = cairo::ImageSurface::create(cairo::Format::Rgb24, w, h).map_err(|e| e.to_string())?;
    {
        let draw = || {
            let cr = cairo::Context::new(&out)?;
            cr.translate(-r.l as f64, -r.t as f64);
            cr.set_source_surface(img, 0.0, 0.0)?;
            cr.source().set_filter(cairo::Filter::Nearest);
            cr.paint()?;
            annot::draw_all(&cr, ctx, marks.iter(), dpi);
            cr.status()
        };
        draw().map_err(|e: cairo::Error| e.to_string())?;
    }
    let all = Rect {
        l: 0,
        t: 0,
        r: w - 1,
        b: h - 1,
    };
    cut(&out, &all)
}

impl View {
    fn set_image(&mut self, f: Frozen) -> Result<(), String> {
        let dark = surface(paint::dim(&f.bgrx), f.w, f.h)?;
        self.img = surface(f.bgrx, f.w, f.h)?;
        self.bright = paint::image_node(&self.img);
        self.dark = paint::image_node(&dark);
        let View { img, board, .. } = self;
        pixels(img, |p| board.recolor(p));
        Ok(())
    }

    fn marks(&self, ctx: &pango::Context) -> Option<gsk::RenderNode> {
        let (w, h) = (self.img.width() as f32, self.img.height() as f32);
        let b = &self.board;
        let draw = |cur: Option<&Mark>| {
            if b.marks().is_empty() && cur.is_none() {
                return None;
            }
            paint::node(&paint::bounds(0.0, 0.0, w, h), |cr| {
                annot::draw_all(cr, ctx, b.marks().iter().chain(cur), b.dpi);
            })
        };
        // Phần đang làm mờ nằm dưới các Dấu vẽ khác, nên phải vẽ chung một lượt.
        if let Some(m @ Mark::Mosaic { .. }) = &b.current {
            return draw(Some(m));
        }
        let mut cache = self.marks.borrow_mut();
        if cache.as_ref().is_none_or(|(rev, _)| *rev != b.rev) {
            *cache = Some((b.rev, draw(None)));
        }
        cache.as_ref().and_then(|(_, n)| n.clone())
    }

    fn bars(&self) -> Option<gsk::RenderNode> {
        let b = &self.board;
        let key = paint::Bars {
            layout: b.layout()?,
            tool: b.tool,
            shape: b.shape,
            color: b.color,
            width: b.width,
            popup: b.popup,
            hover: b.hover,
            dpi: b.dpi,
        };
        let mut cache = self.bars.borrow_mut();
        if cache.as_ref().is_none_or(|(k, _)| *k != key) {
            *cache = Some((key, paint::bars(&key)));
        }
        cache.as_ref().and_then(|(_, n)| n.clone())
    }

    fn compose(&self, ctx: &pango::Context) -> Result<Image, String> {
        let b = &self.board;
        let r = b.rect().ok_or("chưa có Vùng chọn")?;
        compose(&self.img, &r, b.marks(), ctx, b.dpi)
    }
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Canvas {
        pub view: RefCell<Option<View>>,
        pub entry: RefCell<Option<Entry>>,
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
        fn size_allocate(&self, w: i32, h: i32, baseline: i32) {
            self.parent_size_allocate(w, h, baseline);
            task::guard(|| self.crashed.set(true), || self.place_entry(w));
        }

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
        /// Khung của ô nhập chữ theo px vật lý: góc bấm tới mép phải Vùng chọn, cao vừa các dòng.
        fn entry_box(&self, v: &View) -> Option<(f32, f32, f32, f32)> {
            let (e, r) = (v.board.edit.as_ref()?, v.board.rect()?);
            let ctx = self.obj().pango_context();
            let h = annot::text_height(&ctx, &e.text, v.board.dpi);
            let (x, y) = (e.x as f32, e.y as f32);
            Some((x, y, r.r as f32, y + h))
        }

        fn place_entry(&self, width: i32) {
            let (view, entry) = (self.view.borrow(), self.entry.borrow());
            let (Some(v), Some(e)) = (view.as_ref(), entry.as_ref()) else {
                return;
            };
            let Some((l, t, ..)) = self.entry_box(v) else {
                return;
            };
            let k = width as f32 / v.img.width() as f32;
            let (min_w, ..) = e.view.measure(gtk4::Orientation::Horizontal, -1);
            // Rộng và cao hơn chữ nhiều, để ô không bao giờ tự cuộn; phần thừa bị cắt ở mép Vùng chọn.
            let w = min_w + v.img.width();
            let (min_h, ..) = e.view.measure(gtk4::Orientation::Vertical, w);
            let at = gsk::Transform::new()
                .scale(k, k)
                .translate(&graphene::Point::new(l, t));
            e.view.allocate(w, min_h + v.img.height(), -1, Some(at));
        }

        fn draw(&self, v: &View, snap: &Snapshot) {
            let obj = self.obj();
            let ctx = obj.pango_context();
            let (w, b) = (v.img.width() as f32, &v.board);
            // Giữa `save` và `restore` mọi toạ độ là px vật lý (AD-10).
            let k = obj.width() as f32 / w;
            snap.save();
            snap.scale(k, k);
            if let Some(n) = &v.dark {
                snap.append_node(n);
            }
            if let Some(r) = b.rect() {
                let inner =
                    paint::bounds(r.l as f32, r.t as f32, r.r as f32 + 1.0, r.b as f32 + 1.0);
                snap.push_clip(&inner);
                if let Some(n) = &v.bright {
                    snap.append_node(n);
                }
                if let Some(n) = v.marks(&ctx) {
                    snap.append_node(n);
                }
                if let Some(m) = &b.current {
                    if let Some(area) = annot::extent(m) {
                        let cr = snap.append_cairo(&area);
                        annot::draw_all(&cr, &ctx, std::iter::once(m), b.dpi);
                    }
                }
                if let (Some((l, t, r, b)), Some(e)) =
                    (self.entry_box(v), self.entry.borrow().as_ref())
                {
                    snap.save();
                    snap.scale(1.0 / k, 1.0 / k);
                    obj.snapshot_child(&e.view, snap);
                    snap.restore();
                    paint::text_frame(snap, l, t, r, b);
                }
                snap.pop();
                paint::frame(snap, &r, b.dpi);
                if !matches!(b.drag, Drag::New(..)) {
                    if let Some(n) = v.bars() {
                        snap.append_node(n);
                    }
                }
                if b.sizing() {
                    paint::magnifier(snap, &ctx, &v.img, b.mouse, b.dpi);
                }
            }
            if let Some(n) = &v.hint {
                snap.append_node(n);
            }
            if let Some(hit) = b.hover.filter(|_| v.tip) {
                let size = (v.img.width(), v.img.height());
                if let Some(n) = paint::tooltip(&ctx, hit, b.mouse, size, b.dpi) {
                    snap.append_node(n);
                }
            }
            snap.restore();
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
    /// Đang xuất ảnh, kể cả lúc đợi ảnh sạch; trong lúc đó Lớp phủ không nhận thao tác khác.
    busy: Cell<bool>,
    /// Việc xuất đang đợi ảnh sạch (REQ-108).
    job: RefCell<Option<Job>>,
    /// Hộp thoại Lưu đang mở.
    dialog: RefCell<Option<glib::JoinHandle<()>>>,
    /// Từ lúc mở hộp thoại Lưu tới khi có kết quả: mất focus không đóng Lớp phủ.
    modal: Cell<bool>,
    active: Cell<bool>,
    closed: Cell<bool>,
    /// Số khung đã vẽ, đếm tới 2.
    paints: Cell<u8>,
    hint_timer: RefCell<Option<glib::SourceId>>,
    tip_timer: RefCell<Option<glib::SourceId>>,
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
            board: Board::new(w, h, dpi),
            tip: false,
            marks: RefCell::default(),
            bars: RefCell::default(),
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
            busy: Cell::new(false),
            job: RefCell::default(),
            dialog: RefCell::default(),
            modal: Cell::new(false),
            active: Cell::new(false),
            closed: Cell::new(false),
            paints: Cell::new(0),
            hint_timer: RefCell::default(),
            tip_timer: RefCell::default(),
            #[cfg(feature = "timing")]
            frames: RefCell::default(),
        });
        me.connect();
        me.win.fullscreen();
        me.win.present();
        timing::mark("open_ms");
        Ok(Overlay(me))
    }

    /// Thay Ảnh đóng băng bằng ảnh sạch, giữ nguyên Vùng chọn và Dấu vẽ (REQ-107).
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
        me.export();
        Ok(())
    }

    /// Đóng cửa sổ và giải phóng ảnh (REQ-80).
    pub fn close(self) {
        let me = self.0;
        me.closed.set(true);
        let timers = [me.hint_timer.take(), me.tip_timer.take()];
        timers.into_iter().flatten().for_each(|t| t.remove());
        if let Some(d) = me.dialog.take() {
            d.abort();
        }
        if let Ok(mut e) = me.canvas.imp().entry.try_borrow_mut() {
            e.take();
        }
        if let Ok(mut v) = me.canvas.imp().view.try_borrow_mut() {
            v.take();
        }
        me.win.destroy();
        // Trả bộ nhớ về hệ điều hành sau khi GTK dọn xong cửa sổ.
        glib::timeout_add_local_once(Duration::from_millis(200), mem::trim);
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

    fn board<T>(&self, f: impl FnOnce(&mut Board) -> T) -> Option<T> {
        let mut v = self.canvas.imp().view.borrow_mut();
        v.as_mut().map(|v| f(&mut v.board))
    }

    fn editing(&self) -> bool {
        self.canvas.imp().entry.borrow().is_some()
    }

    /// Chép chữ trong ô nhập vào `Board`, trước mỗi thao tác có thể chốt chữ.
    fn sync(&self) {
        let text = self.canvas.imp().entry.borrow().as_ref().map(Entry::text);
        if let Some(text) = text {
            self.board(|b| {
                if let Some(e) = b.edit.as_mut() {
                    e.text = text;
                }
            });
        }
    }

    /// Mở, đóng hoặc đổi màu ô nhập chữ cho khớp với `Board`, rồi vẽ lại.
    fn refresh(self: &Rc<Self>) {
        let slot = &self.canvas.imp().entry;
        let Some((want, color)) = self.board(|b| (b.edit.as_ref().map(|e| e.id), b.color)) else {
            return;
        };
        let have = slot.borrow().as_ref().map(|e| e.id);
        if want != have {
            let old = slot.take();
            drop(old);
            if let Some(id) = want {
                let e = Entry::new(&self.canvas, id, color, self.dpi);
                let changed = {
                    let me = Rc::downgrade(self);
                    move || {
                        if let Some(me) = me.upgrade() {
                            me.run(|me| {
                                me.sync();
                                me.canvas.queue_allocate();
                                me.canvas.queue_draw();
                            });
                        }
                    }
                };
                let c = changed.clone();
                e.view.buffer().connect_changed(move |_| c());
                e.view.connect_preedit_changed(move |_, _| changed());
                let view = e.view.clone();
                slot.replace(Some(e));
                view.grab_focus();
            } else {
                GtkWindowExt::set_focus(&self.win, None::<&gtk4::Widget>);
            }
        } else if let Some(e) = slot.borrow().as_ref() {
            e.set_color(color);
        }
        self.canvas.queue_draw();
    }

    // ---- Chuột ----

    fn press(self: &Rc<Self>, x: i32, y: i32) {
        if self.busy.get() || self.modal.get() {
            return;
        }
        self.sync();
        let act = {
            let mut v = self.canvas.imp().view.borrow_mut();
            let Some(v) = v.as_mut() else { return };
            v.tip = false;
            let View { img, board, .. } = v;
            pixels(img, |p| board.press(x, y, p)).unwrap_or(Act::None)
        };
        self.refresh();
        self.act(act);
    }

    fn moved(self: &Rc<Self>, x: i32, y: i32) {
        let (changed, hover, idle) = {
            let mut v = self.canvas.imp().view.borrow_mut();
            let Some(v) = v.as_mut() else { return };
            let View { img, board, .. } = v;
            let changed = pixels(img, |p| board.motion(x, y, p)) == Some(true);
            let idle = board.drag == Drag::None;
            if changed && idle {
                v.tip = false;
            }
            (changed, v.board.hover, idle)
        };
        if !changed {
            return;
        }
        self.canvas.queue_draw();
        if !idle {
            return;
        }
        self.canvas.set_cursor_from_name(Some(if hover.is_some() {
            "default"
        } else {
            "crosshair"
        }));
        if let Some(t) = self.tip_timer.take() {
            t.remove();
        }
        if matches!(hover, Some(Hit::Tool(_) | Hit::Action(_))) {
            let me = Rc::downgrade(self);
            let wait = Duration::from_millis(theme::TOOLTIP_MS as u64);
            let id = glib::timeout_add_local_once(wait, move || {
                if let Some(me) = me.upgrade() {
                    me.tip_timer.take(); // nguồn này đã chạy xong
                    me.run(|me| {
                        if let Some(v) = me.canvas.imp().view.borrow_mut().as_mut() {
                            v.tip = true;
                        }
                        me.canvas.queue_draw();
                    });
                }
            });
            self.tip_timer.replace(Some(id));
        }
    }

    fn act(self: &Rc<Self>, act: Act) {
        match act {
            Act::None => {}
            Act::Close => (self.on)(Outcome::Cancelled),
            Act::Copy => self.start(Job::Copy),
            Act::Save => self.ask_path(),
        }
    }

    fn connect(self: &Rc<Self>) {
        let keys = gtk4::EventControllerKey::new();
        // Nhận phím trước ô nhập chữ và trước bộ gõ.
        keys.set_propagation_phase(gtk4::PropagationPhase::Capture);
        let me = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, state| {
            let used = me.upgrade().and_then(|me| me.run(|me| me.key(key, state)));
            if used == Some(false) {
                glib::Propagation::Proceed
            } else {
                glib::Propagation::Stop
            }
        });
        self.win.add_controller(keys);

        let drag = gtk4::GestureDrag::new();
        drag.set_button(gdk::BUTTON_PRIMARY);
        let me = Rc::downgrade(self);
        drag.connect_drag_begin(move |_, x, y| {
            if let Some(me) = me.upgrade() {
                me.run(|me| {
                    let (x, y) = me.point(x, y);
                    me.press(x, y);
                });
            }
        });
        let me = Rc::downgrade(self);
        drag.connect_drag_update(move |g, dx, dy| {
            if let (Some(me), Some((x, y))) = (me.upgrade(), g.start_point()) {
                me.run(|me| {
                    let (x, y) = me.point(x + dx, y + dy);
                    me.moved(x, y);
                });
            }
        });
        let me = Rc::downgrade(self);
        drag.connect_drag_end(move |_, _, _| {
            if let Some(me) = me.upgrade() {
                me.run(|me| {
                    me.board(Board::release);
                    me.canvas.queue_draw();
                    #[cfg(feature = "timing")]
                    me.log_frames();
                });
            }
        });
        self.canvas.add_controller(drag);

        let hover = gtk4::EventControllerMotion::new();
        let me = Rc::downgrade(self);
        hover.connect_motion(move |_, x, y| {
            if let Some(me) = me.upgrade() {
                me.run(|me| {
                    if me.board(|b| b.drag == Drag::None) == Some(true) {
                        let (x, y) = me.point(x, y);
                        me.moved(x, y);
                    }
                });
            }
        });
        self.canvas.add_controller(hover);

        let me = Rc::downgrade(self);
        self.win.connect_is_active_notify(move |w| {
            if let Some(me) = me.upgrade() {
                me.run(|me| {
                    if w.is_active() {
                        me.active.set(true);
                    } else if me.active.get() && !me.modal.get() {
                        (me.on)(Outcome::Cancelled); // mất focus (REQ-82), trừ khi hộp thoại Lưu mở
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
        if self.board(|b| b.drag != Drag::None) == Some(true) {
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

    /// Trả về `false` khi để ô nhập chữ nhận phím.
    fn key(self: &Rc<Self>, key: gdk::Key, state: gdk::ModifierType) -> bool {
        if key == gdk::Key::Escape {
            (self.on)(Outcome::Cancelled);
            return true;
        }
        if self.busy.get() || self.modal.get() {
            return true;
        }
        let editing = self.editing();
        let ready = self.board(|b| b.ready()) == Some(true);
        let letter = key.to_lower().to_unicode().unwrap_or('\0');
        let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
        let alt = state.contains(gdk::ModifierType::ALT_MASK);
        match key {
            // Đang gõ chữ thì Enter là xuống dòng (REQ-74).
            gdk::Key::Return | gdk::Key::KP_Enter if !editing => {
                if ready {
                    self.start(Job::Copy);
                }
                return true;
            }
            _ => {}
        }
        // Ô nhập chữ của GTK còn có phím cắt, chép, bôi đen, menu và Tab. Bản Windows không có, và chép ở
        // đây sẽ đổi clipboard khi người dùng chưa chọn Copy (INV-6).
        if editing && (ctrl && !matches!(letter, 'c' | 's' | 'z') || entry::blocked(key, state)) {
            return true;
        }
        if ctrl && !alt && ready {
            match letter {
                'c' => self.start(Job::Copy),
                's' => self.ask_path(),
                'z' => {
                    self.board(Board::undo);
                    self.canvas.queue_draw();
                }
                _ => return !editing,
            }
            return true;
        }
        if alt && !ctrl {
            self.sync();
            if self.board(|b| b.alt(letter)) == Some(true) {
                self.refresh();
                return true;
            }
        }
        #[cfg(feature = "fault")]
        if letter == 'f' && !editing {
            panic!("lỗi giả lập");
        }
        !editing
    }

    // ---- Xuất ảnh ----

    /// Mở hộp thoại Lưu của GNOME (REQ-76, REQ-121). Cancel thì mọi thứ còn nguyên (REQ-78).
    fn ask_path(self: &Rc<Self>) {
        if self.busy.get() || self.modal.replace(true) {
            return;
        }
        if let Some(e) = self.canvas.imp().entry.borrow().as_ref() {
            e.flush();
        }
        let png = gtk4::FileFilter::new();
        png.set_name(Some(theme::SAVE_FILTER));
        png.add_suffix("png");
        let filters = gio::ListStore::new::<gtk4::FileFilter>();
        filters.append(&png);
        let dir =
            glib::user_special_dir(glib::UserDirectory::Documents).unwrap_or_else(glib::home_dir);
        let secs = glib::real_time() / 1_000_000;
        let dialog = gtk4::FileDialog::builder()
            .filters(&filters)
            .initial_folder(&gio::File::for_path(dir))
            .initial_name(format!("{}.png", theme::default_file_name(secs as u64)))
            .build();
        let (me, crash) = (self.clone(), self.clone());
        let task = task::spawn(move || (crash.on)(Outcome::Crashed), async move {
            let r = dialog.save_future(Some(&me.win)).await;
            if me.closed.get() {
                return;
            }
            me.win.present();
            let path = match r {
                Ok(f) => f
                    .path()
                    .ok_or("nơi này không nằm trên máy".to_string())
                    .and_then(output::png_path),
                Err(e)
                    if e.matches(gtk4::DialogError::Dismissed)
                        || e.matches(gtk4::DialogError::Cancelled) =>
                {
                    return me.modal.set(false);
                }
                Err(e) => Err(e.message().to_string()),
            };
            match path {
                Ok(p) => me.start(Job::Save(p)),
                Err(e) => {
                    me.modal.set(false);
                    me.failed(theme::save_failed(&e), &e);
                }
            }
        });
        self.dialog.replace(Some(task));
    }

    fn failed(&self, say: String, why: &str) {
        eprintln!("snapvn: không xuất được ảnh: {why}");
        (self.on)(Outcome::Failed(say));
    }

    /// Chốt chữ đang gõ rồi xuất ảnh, đợi ảnh sạch nếu chưa có (REQ-108).
    fn start(self: &Rc<Self>, job: Job) {
        if self.busy.replace(true) {
            return;
        }
        self.sync();
        self.board(Board::commit_text);
        self.refresh();
        self.job.replace(Some(job));
        if self.clean.get() {
            self.export();
        }
    }

    /// Ghép ảnh sạch với Dấu vẽ, nén PNG ở luồng phụ, rồi chép hoặc ghi tệp.
    fn export(self: &Rc<Self>) {
        let Some(job) = self.job.take() else { return };
        let ctx = self.canvas.pango_context();
        let img = match self.canvas.imp().view.borrow().as_ref() {
            Some(v) => v.compose(&ctx),
            None => return,
        };
        let (me, crash, dpi) = (self.clone(), self.clone(), self.dpi);
        let on_panic = move || (crash.on)(Outcome::Crashed);
        task::spawn(on_panic, async move {
            let png = match img {
                Ok(img) => gio::spawn_blocking(move || output::png(img, dpi))
                    .await
                    .map_err(|_| "luồng nén PNG bị panic".to_string()),
                Err(e) => Err(e),
            };
            if me.closed.get() {
                return; // người dùng đã ESC trong lúc nén (INV-6)
            }
            let saving = matches!(job, Job::Save(_));
            let res = match (job, png) {
                (_, Err(e)) => Err(e),
                (Job::Copy, Ok(p)) => output::to_clipboard(&me.win.clipboard(), p),
                (Job::Save(path), Ok(p)) => gio::spawn_blocking(move || output::save(&path, &p))
                    .await
                    .unwrap_or_else(|_| Err("luồng ghi tệp bị panic".into())),
            };
            me.busy.set(false);
            me.modal.set(false);
            if me.closed.get() {
                return;
            }
            match res {
                Ok(()) if saving => (me.on)(Outcome::Saved),
                Ok(()) => (me.on)(Outcome::Copied),
                Err(e) if saving => me.failed(theme::save_failed(&e), &e),
                Err(e) => me.failed(theme::MSG_CLIPBOARD_FAIL.into(), &e),
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ảnh 60x60, mỗi điểm ảnh có màu theo toạ độ.
    fn picture() -> cairo::ImageSurface {
        let mut s = cairo::ImageSurface::create(cairo::Format::Rgb24, 60, 60).unwrap();
        for (i, p) in s.data().unwrap().chunks_exact_mut(4).enumerate() {
            p.copy_from_slice(&[(i % 60) as u8, (i / 60) as u8, 7, 0]);
        }
        s
    }

    #[test]
    fn marks_land_at_their_screen_position_with_mosaic_below() {
        let (img, ctx) = (picture(), pango::Context::new());
        let r = Rect {
            l: 10,
            t: 20,
            r: 49,
            b: 49,
        };
        let line = Mark::Pen {
            pts: vec![(16.0, 28.0), (40.0, 28.0)],
            color: 0xFF0000,
            w: 4.0,
        };
        let blur = Mark::Mosaic {
            cells: vec![(2, 3, 0x010203)], // ô (16,24)-(24,32)
        };
        let out = compose(&img, &r, &[line, blur], &ctx, 144).unwrap();
        assert_eq!((out.w, out.h), (40, 30));
        let at = |x: usize, y: usize| {
            let i = ((y - 20) * 40 + x - 10) * 3;
            [out.rgb[i], out.rgb[i + 1], out.rgb[i + 2]]
        };
        assert_eq!(at(10, 20), [7, 20, 10]); // ảnh gốc
        assert_eq!(at(49, 49), [7, 49, 49]);
        assert_eq!(at(20, 25), [1, 2, 3]); // ô mờ
        assert_eq!(at(20, 28), [255, 0, 0]); // nét vẽ nằm trên ô mờ
        assert_eq!(at(30, 26), [255, 0, 0]); // nét dày 4 px: y từ 26 tới 29
        assert_eq!(at(30, 25), [7, 25, 30]);
    }
}
