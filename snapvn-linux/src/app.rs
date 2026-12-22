//! Khởi động, vòng đời một lần chụp, thông báo và thoát (AD-12, AD-16).

use crate::capture::{Capture, CaptureError, Perm, Shot};
use crate::overlay::{Outcome, Overlay};
use crate::portal::Portal;
use crate::setup::Setup;
use crate::shortcut::Shortcut;
use crate::state::{self, State};
use crate::tray::Tray;
use crate::{cast, task, text, timing, APP_ID};
use gtk4::prelude::*;
use gtk4::{gio, glib};
use snapvn_core::theme;
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Mã của thông báo; thông báo mới thay thông báo cũ.
pub const NOTICE: &str = "snapvn";

/// Lệnh từ Khay, Phím chụp và chính ứng dụng.
#[derive(Debug)]
pub enum Cmd {
    Snap,
    OpenSetup(Option<Perm>),
    Quit,
}

pub struct App {
    pub gtk: gtk4::Application,
    pub portal: Rc<Portal>,
    pub capture: Capture,
    pub shortcut: Shortcut,
    pub state: RefCell<State>,
    pub setup: RefCell<Option<Rc<Setup>>>,
    overlay: RefCell<Option<Overlay>>,
    tray: RefCell<Option<Tray>>,
    watch: OnceCell<Vec<gio::SignalSubscription>>,
    /// Một lần chụp đang chạy, kể cả khi Lớp phủ của nó đã đóng.
    busy: Cell<bool>,
    /// Lần chụp đang chạy đã kết thúc với người dùng (ESC, Copy hoặc lỗi).
    ended: Cell<bool>,
    /// Lệnh chụp giữ lại tới khi lần chụp trước dọn xong: thời điểm nhấn và mã kích hoạt.
    pending: RefCell<Option<(i64, Option<String>)>>,
    rebind: RefCell<Option<glib::SourceId>>,
}

pub fn run() -> glib::ExitCode {
    // Đăng ký app id trước khi GTK gọi portal, trên chính kết nối mà GTK sẽ dùng chung (AD-12).
    let portal = match Portal::connect() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("snapvn: không nối được D-Bus phiên: {e}");
            return glib::ExitCode::FAILURE;
        }
    };
    let gtk = gtk4::Application::builder().application_id(APP_ID).build();
    let app: Rc<OnceCell<Rc<App>>> = Rc::default();
    let slot = app.clone();
    // `startup` chỉ chạy ở bản đầu tiên; bản mở sau chỉ gửi `activate` rồi thoát (REQ-02).
    gtk.connect_startup(move |gtk| {
        let _ = slot.set(App::start(gtk, portal.clone()));
    });
    gtk.connect_activate(move |_| {
        if let Some(app) = app.get() {
            if !app.state.borrow().setup_done {
                app.send(Cmd::OpenSetup(None), None);
            }
        }
    });
    let hold = gtk.hold(); // không có cửa sổ vẫn chạy tiếp
    let code = gtk.run();
    drop(hold);
    code
}

impl App {
    fn start(gtk: &gtk4::Application, portal: Rc<Portal>) -> Rc<App> {
        let app = Rc::new_cyclic(|weak: &std::rc::Weak<App>| {
            let w = weak.clone();
            App {
                gtk: gtk.clone(),
                shortcut: Shortcut::new(portal.clone(), move |token| {
                    if let Some(a) = w.upgrade() {
                        a.send(Cmd::Snap, token);
                    }
                }),
                portal,
                capture: Capture::default(),
                state: RefCell::new(state::load()),
                setup: RefCell::default(),
                overlay: RefCell::default(),
                tray: RefCell::default(),
                watch: OnceCell::new(),
                busy: Cell::new(false),
                ended: Cell::new(false),
                pending: RefCell::default(),
                rebind: RefCell::default(),
            }
        });
        let w = Rc::downgrade(&app);
        let tray = Tray::new(&app.portal.bus, move |cmd, token| {
            if let Some(a) = w.upgrade() {
                a.send(cmd, token);
            }
        });
        match tray {
            Ok(t) => drop(app.tray.replace(Some(t))),
            Err(e) => eprintln!("snapvn: không tạo được Khay: {e}"),
        }
        let w = Rc::downgrade(&app);
        let _ = app.watch.set(app.portal.watch(move |new_portal| {
            if let Some(a) = w.upgrade() {
                a.portal_changed(new_portal);
            }
        }));
        cast::preload();
        // Chưa thiết lập thì chưa gọi portal nào (AD-17).
        if app.state.borrow().setup_done {
            app.bind_shortcut(true);
        }
        app
    }

    pub fn send(self: &Rc<Self>, cmd: Cmd, token: Option<String>) {
        let me = self.clone();
        task::guard(
            || self.reset(),
            move || match cmd {
                Cmd::Snap => me.snap(glib::monotonic_time(), token),
                Cmd::OpenSetup(perm) => me.open_setup(perm, false),
                Cmd::Quit => me.quit(),
            },
        );
    }

    pub fn notify(&self, body: &str) {
        let n = gio::Notification::new(theme::APP_NAME);
        n.set_body(Some(body));
        if self.overlay.borrow().is_some() {
            // GNOME giấu thông báo thường khi có cửa sổ toàn màn hình, tức là Lớp phủ.
            n.set_priority(gio::NotificationPriority::Urgent);
        }
        self.gtk.send_notification(Some(NOTICE), &n);
    }

    // ---- Phím chụp ----

    /// Gắn phím mà không mở hộp hỏi. `tell` để báo khi GNOME chưa gán phím (REQ-105).
    fn bind_shortcut(self: &Rc<Self>, tell: bool) {
        let me = self.clone();
        task::spawn(|| {}, async move {
            match me.shortcut.rebind().await {
                Ok(true) => return,
                Ok(false) => {}
                Err(e) => eprintln!("snapvn: không gắn được phím: {e}"),
            }
            if tell {
                me.notify(text::NO_SHORTCUT);
            }
        });
    }

    /// Cổng portal vừa khởi động lại hoặc vừa sập (AD-15).
    fn portal_changed(self: &Rc<Self>, new_portal: bool) {
        if new_portal {
            self.portal.register();
        }
        if !self.state.borrow().setup_done {
            return;
        }
        if let Some(id) = self.rebind.take() {
            id.remove();
        }
        // Đợi cổng ổn định. Lời gọi portal cũng đánh thức phần GNOME nếu nó vừa sập.
        let me = self.clone();
        let id = glib::timeout_add_local_once(Duration::from_millis(500), move || {
            me.rebind.take();
            me.bind_shortcut(false);
        });
        self.rebind.replace(Some(id));
    }

    // ---- Quyền ----

    pub fn set_token(&self, token: Option<String>) {
        self.state.borrow_mut().restore_token = token;
        self.save_state();
    }

    pub fn finish_setup(&self) {
        self.state.borrow_mut().setup_done = true;
        self.save_state();
    }

    fn save_state(&self) {
        if let Err(e) = state::save(&self.state.borrow()) {
            eprintln!("snapvn: không ghi được tệp trạng thái: {e}");
        }
    }

    fn open_setup(self: &Rc<Self>, perm: Option<Perm>, denied: bool) {
        let open = self.setup.borrow().clone();
        let setup = match open {
            Some(s) => {
                s.refresh(self);
                s.win.present();
                s
            }
            None => {
                let s = Setup::open(self);
                self.setup.replace(Some(s.clone()));
                s
            }
        };
        if let Some(p) = perm {
            setup.explain(p, denied);
        }
    }

    // ---- Một lần chụp ----

    fn snap(self: &Rc<Self>, at: i64, token: Option<String>) {
        if self.overlay.borrow().is_some() {
            return; // REQ-81
        }
        if !self.state.borrow().setup_done || self.setup.borrow().is_some() {
            return self.open_setup(None, false);
        }
        if self.busy.get() {
            if self.ended.get() {
                self.pending.replace(Some((at, token)));
            }
            return;
        }
        self.busy.set(true);
        self.ended.set(false);
        timing::begin(at);
        let me = self.clone();
        let emit: Rc<dyn Fn(Result<Shot, CaptureError>)> =
            Rc::new(move |r| me.receive(r, token.clone()));
        let (me, crash) = (self.clone(), self.clone());
        task::spawn(
            move || {
                crash.reset();
                crash.finish();
            },
            async move {
                Capture::shoot(me.clone(), emit).await;
                me.finish();
            },
        );
    }

    /// Hai đường chụp đã xong; chạy lệnh chụp đang giữ nếu có.
    fn finish(self: &Rc<Self>) {
        self.busy.set(false);
        glib::timeout_add_local_once(Duration::from_millis(300), timing::flush);
        if let Some((at, token)) = self.pending.take() {
            self.snap(at, token);
        }
    }

    fn receive(self: &Rc<Self>, r: Result<Shot, CaptureError>, token: Option<String>) {
        if self.ended.get() {
            return;
        }
        let res = match r {
            Ok(Shot::Fast(f)) => self.open_overlay(f, false, token),
            Ok(Shot::Clean(f)) => {
                let open = self.overlay.borrow();
                match open.as_ref() {
                    Some(o) => o.set_clean(f),
                    None => {
                        drop(open);
                        self.open_overlay(f, true, token)
                    }
                }
            }
            Err(CaptureError::Failed(e)) => Err(e),
            Err(CaptureError::Missing(p)) => {
                self.ended.set(true);
                return self.open_setup(Some(p), false);
            }
            Err(CaptureError::Denied(p)) => {
                self.ended.set(true);
                return self.open_setup(Some(p), true);
            }
        };
        if let Err(e) = res {
            eprintln!("snapvn: chụp lỗi: {e}");
            self.reset();
            self.notify(theme::MSG_CAPTURE_FAIL); // REQ-86
        }
    }

    fn open_overlay(
        self: &Rc<Self>,
        f: crate::capture::Frozen,
        clean: bool,
        token: Option<String>,
    ) -> Result<(), String> {
        let me = Rc::downgrade(self);
        let o = Overlay::open(&self.gtk, f, clean, token, move |out| {
            if let Some(me) = me.upgrade() {
                me.outcome(out);
            }
        })?;
        self.overlay.replace(Some(o));
        Ok(())
    }

    fn outcome(self: &Rc<Self>, out: Outcome) {
        match out {
            Outcome::Copied | Outcome::Cancelled => self.reset(),
            Outcome::Crashed => {
                eprintln!("snapvn: Lớp phủ bị panic, đã đóng");
                self.reset();
            }
            Outcome::Failed(e) => {
                eprintln!("snapvn: không chép được ảnh: {e}");
                self.notify(theme::MSG_CLIPBOARD_FAIL); // REQ-111
            }
        }
    }

    /// Đóng Lớp phủ nếu có và về Trạng thái chờ (REQ-80, REQ-83).
    pub fn reset(&self) {
        self.ended.set(true);
        let o = self.overlay.take();
        if let Some(o) = o {
            o.close();
        }
    }

    // ---- Thoát ----

    fn quit(self: &Rc<Self>) {
        self.reset();
        self.pending.take();
        if let Some(s) = self.setup.take() {
            s.win.destroy();
        }
        self.tray.take(); // REQ-09
        let me = self.clone();
        task::spawn(|| {}, async move {
            // Đợi lần chụp dở lưu mã khôi phục và xoá tệp tạm, rồi đóng phiên portal (AD-15).
            for _ in 0..60 {
                if !me.busy.get() {
                    break;
                }
                glib::timeout_future(Duration::from_millis(50)).await;
            }
            me.shortcut.close();
            let _ = me.portal.bus.flush_future().await;
            me.gtk.quit();
        });
    }
}
