//! Khởi động, vòng đời một lần chụp, thông báo và thoát (AD-12, AD-16).

use crate::capture::{Capture, CaptureError, Perm, Shot};
use crate::overlay::{Outcome, Overlay};
use crate::portal::Portal;
use crate::settings::Settings;
use crate::setup::Setup;
use crate::shortcut::Shortcut;
use crate::state::{self, State};
use crate::tray::Tray;
use crate::{autostart, cast, shortcut, task, text, timing, APP_ID};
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
    OpenSettings,
    Quit,
}

pub struct App {
    pub gtk: gtk4::Application,
    pub portal: Rc<Portal>,
    pub capture: Capture,
    pub shortcut: Shortcut,
    pub state: RefCell<State>,
    pub setup: RefCell<Option<Rc<Setup>>>,
    pub settings: RefCell<Option<Rc<Settings>>>,
    /// Người dùng vừa mở ứng dụng bằng tay; báo phím khi việc gắn lại xong (REQ-03).
    greet: Cell<bool>,
    overlay: RefCell<Option<Overlay>>,
    tray: RefCell<Option<Tray>>,
    watch: OnceCell<Vec<gio::SignalSubscription>>,
    /// Một lần chụp đang chạy, kể cả khi Lớp phủ của nó đã đóng.
    busy: Cell<bool>,
    /// Lần chụp đang chạy đã kết thúc với người dùng (ESC, Copy, Lưu hoặc lỗi).
    ended: Cell<bool>,
    /// Lệnh chụp giữ lại tới khi lần chụp trước dọn xong: thời điểm nhấn và mã kích hoạt.
    pending: RefCell<Option<(i64, Option<String>)>>,
    /// Đang gắn lại phím sau khi cổng portal sập; có thêm biến động trong lúc đó; cần đăng ký lại
    /// app id.
    restoring: Cell<bool>,
    restore_again: Cell<bool>,
    lost_id: Cell<bool>,
    /// Cửa sổ Thiết lập đang xin một quyền, hoặc đang chờ biểu tượng chia sẻ biến mất.
    pub asking: Cell<bool>,
    pub grant: RefCell<Option<glib::JoinHandle<()>>>,
    quitting: Cell<bool>,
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
    // Giữ ứng dụng chạy khi không có cửa sổ. Chỉ giữ ở bản đầu: giữ ở bản mở sau thì nó không thoát.
    let hold = Rc::new(OnceCell::new());
    let h = hold.clone();
    gtk.connect_startup(move |gtk| {
        let _ = h.set(gtk.hold());
        let _ = slot.set(App::start(gtk, portal.clone()));
    });
    // Lần `activate` đầu của phiên đăng nhập thì im lặng hoàn toàn (REQ-118, AD-17).
    let silent = Cell::new(autostart::at_login());
    gtk.connect_activate(move |_| {
        if silent.replace(false) {
            return;
        }
        if let Some(app) = app.get() {
            if !app.state.borrow().setup_done {
                app.send(Cmd::OpenSetup(None), None);
            } else {
                app.greet();
            }
        }
    });
    // Tham số dòng lệnh do `autostart` đọc; GApplication sẽ từ chối cờ lạ.
    gtk.run_with_args::<&str>(&[])
}

impl App {
    fn start(gtk: &gtk4::Application, portal: Rc<Portal>) -> Rc<App> {
        let app = Rc::new_cyclic(|weak: &std::rc::Weak<App>| {
            let (w, changed) = (weak.clone(), weak.clone());
            App {
                gtk: gtk.clone(),
                shortcut: Shortcut::new(
                    portal.clone(),
                    move |token| {
                        if let Some(a) = w.upgrade() {
                            a.send(Cmd::Snap, token);
                        }
                    },
                    move || {
                        if let Some(a) = changed.upgrade() {
                            a.key_changed();
                        }
                    },
                ),
                portal,
                capture: Capture::default(),
                state: RefCell::new(state::load()),
                setup: RefCell::default(),
                settings: RefCell::default(),
                greet: Cell::new(false),
                overlay: RefCell::default(),
                tray: RefCell::default(),
                watch: OnceCell::new(),
                busy: Cell::new(false),
                ended: Cell::new(false),
                pending: RefCell::default(),
                restoring: Cell::new(false),
                restore_again: Cell::new(false),
                lost_id: Cell::new(false),
                asking: Cell::new(false),
                grant: RefCell::default(),
                quitting: Cell::new(false),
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
        let _ = app.watch.set(app.portal.watch(move |main, up| {
            if let Some(a) = w.upgrade() {
                a.portal_changed(main, up);
            }
        }));
        cast::preload();
        // Chưa xin phím lần nào thì không gọi portal (AD-17). Thoát giữa lúc thiết lập thì GNOME đã nhớ
        // phím, nên vẫn gắn lại.
        let ready = app.state.borrow().setup_done;
        if ready || !autostart::at_login() {
            app.restore_shortcut(ready);
        }
        app
    }

    pub fn send(self: &Rc<Self>, cmd: Cmd, token: Option<String>) {
        if self.quitting.get() {
            return;
        }
        let me = self.clone();
        task::guard(
            || self.reset(),
            move || match cmd {
                Cmd::Snap => me.snap(glib::monotonic_time(), token),
                Cmd::OpenSetup(perm) => me.open_setup(perm, false, token.as_deref()),
                Cmd::OpenSettings => me.open_settings(token.as_deref()),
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

    /// Tên phím đang gán để hiện cho người dùng.
    fn key_name(&self) -> Option<String> {
        self.shortcut.trigger().map(|t| shortcut::pretty(&t))
    }

    /// Phím đang gán vừa đổi: cập nhật Khay và Cửa sổ Cài đặt.
    fn key_changed(self: &Rc<Self>) {
        if let Some(t) = self.tray.borrow().as_ref() {
            t.set_key(self.key_name());
        }
        let open = self.settings.borrow().clone();
        if let Some(s) = open {
            s.refresh(self);
        }
    }

    pub fn reread_key(self: &Rc<Self>) {
        let me = self.clone();
        task::spawn(|| {}, async move { me.shortcut.list().await });
    }

    /// REQ-112: đang có phím thì mở trang SnapVN trong Cài đặt của GNOME, vì portal bản 1 không mở
    /// được hộp đổi phím. Chưa có thì xin phím: GNOME hỏi, hoặc gắn lại phím nó còn nhớ.
    pub fn change_key(self: &Rc<Self>) {
        // AD-17: chưa thiết lập xong thì việc gắn phím thuộc Cửa sổ Thiết lập.
        if !self.state.borrow().setup_done {
            self.send(Cmd::OpenSetup(None), None);
            return;
        }
        if self.shortcut.trigger().is_some() {
            if let Err(e) = open_gnome_settings() {
                eprintln!("snapvn: không mở được Cài đặt của GNOME: {e}");
                if let Some(s) = self.settings.borrow().as_ref() {
                    s.say(text::GNOME_SETTINGS_FAILED);
                }
            }
            return;
        }
        if self.restoring.get() || self.asking.replace(true) {
            return;
        }
        let (me, crash) = (self.clone(), self.clone());
        let task = task::spawn(move || crash.asking.set(false), async move {
            if !matches!(me.shortcut.bind(None).await, Ok(true)) {
                me.notify(text::NO_SHORTCUT); // REQ-105
            }
            me.asking.set(false);
            me.key_changed();
            me.refresh_setup();
        });
        self.grant.replace(Some(task));
    }

    /// REQ-03: báo phím khi người dùng mở ứng dụng bằng tay.
    fn greet(self: &Rc<Self>) {
        self.greet.set(true);
        if !self.restoring.get() {
            self.say_running();
        }
    }

    fn say_running(&self) {
        if !self.greet.replace(false) {
            return;
        }
        match self.key_name() {
            Some(k) => self.notify(&theme::running(&k)),
            None => self.notify(text::NO_SHORTCUT),
        }
    }

    /// Cổng portal hoặc phần GNOME của nó vừa chết hay vừa có chủ mới (AD-15).
    ///
    /// Phiên phím tắt chết theo phần GNOME mà không báo gì, nên gắn lại ngay. Lời gọi portal cũng
    /// đánh thức cổng vừa chết. Phần GNOME có chủ mới thường là do chính lời gọi đó; chỉ phải làm gì
    /// khi các lần gắn lại trước đã thất bại hết.
    fn portal_changed(self: &Rc<Self>, main: bool, up: bool) {
        if !main && up {
            let idle = !self.restoring.get() && !self.asking.get() && !self.shortcut.bound();
            if idle && self.state.borrow().setup_done {
                self.restore_shortcut(false);
            }
            return;
        }
        self.shortcut.close();
        self.lost_id.set(self.lost_id.get() || main);
        self.restore_shortcut(false);
    }

    /// Gắn phím mà không mở hộp hỏi, thử lại vài lần khi portal lỗi. `tell` để báo khi GNOME chưa gán
    /// phím (REQ-105); portal lỗi mãi thì luôn báo.
    fn restore_shortcut(self: &Rc<Self>, tell: bool) {
        if self.restoring.replace(true) {
            self.restore_again.set(true);
            return;
        }
        let (me, crash) = (self.clone(), self.clone());
        task::spawn(move || crash.restoring.set(false), async move {
            let mut quiet = !tell;
            for wait in [0, 300, 1000, 3000, 10_000] {
                glib::timeout_future(Duration::from_millis(wait)).await;
                if me.quitting.get() {
                    return;
                }
                me.restore_again.set(false);
                if me.lost_id.replace(false) {
                    me.portal.register_again().await;
                }
                let ready = me.state.borrow().setup_done;
                match me.shortcut.rebind(ready).await {
                    Ok(bound) => {
                        quiet = bound || !tell;
                        if !me.restore_again.get() {
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("snapvn: chưa gắn lại được phím: {e}");
                        quiet = !ready;
                    }
                }
            }
            me.restoring.set(false);
            if !quiet {
                me.greet.set(false); // câu dưới đã nói đủ
                me.notify(text::NO_SHORTCUT);
            }
            me.say_running();
            me.refresh_setup();
        });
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

    pub fn refresh_setup(self: &Rc<Self>) {
        let open = self.setup.borrow().clone();
        if let Some(s) = open {
            s.refresh(self);
        }
    }

    fn open_setup(self: &Rc<Self>, perm: Option<Perm>, denied: bool, token: Option<&str>) {
        let open = self.setup.borrow().clone();
        let setup = match open {
            Some(s) => {
                s.refresh(self);
                s.show(token);
                s
            }
            None => {
                let s = Setup::open(self, token);
                self.setup.replace(Some(s.clone()));
                s
            }
        };
        if let Some(p) = perm {
            setup.explain(p, denied);
        }
    }

    fn open_settings(self: &Rc<Self>, token: Option<&str>) {
        let open = self.settings.borrow().clone();
        match open {
            Some(s) => {
                s.refresh(self);
                s.show(token);
            }
            None => {
                let s = Settings::open(self, token);
                self.settings.replace(Some(s));
            }
        }
    }

    // ---- Một lần chụp ----

    fn snap(self: &Rc<Self>, at: i64, token: Option<String>) {
        if self.overlay.borrow().is_some() {
            return; // REQ-81
        }
        if !self.state.borrow().setup_done || self.asking.get() {
            return self.open_setup(None, false, token.as_deref());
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

    /// Lần chụp đang chạy đã kết thúc với người dùng, nên không cần chụp tiếp.
    pub fn ended(&self) -> bool {
        self.ended.get()
    }

    /// Hai đường chụp đã xong; chạy lệnh chụp đang giữ nếu có.
    fn finish(self: &Rc<Self>) {
        self.busy.set(false);
        timing::flush_later();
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
                return self.open_setup(Some(p), false, token.as_deref());
            }
            Err(CaptureError::Denied(p)) => {
                self.ended.set(true);
                return self.open_setup(Some(p), true, token.as_deref());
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
            Outcome::Copied | Outcome::Saved | Outcome::Cancelled => self.reset(),
            Outcome::Crashed => {
                eprintln!("snapvn: Lớp phủ bị panic, đã đóng");
                self.reset();
            }
            Outcome::Failed(say) => {
                self.notify(&say); // REQ-84, REQ-111
            }
        }
    }

    /// Đóng Lớp phủ nếu có và về Trạng thái chờ (REQ-80, REQ-83).
    pub fn reset(&self) {
        self.ended.set(true);
        let o = self.overlay.take();
        if let Some(o) = o {
            self.gtk.withdraw_notification(NOTICE); // lỗi clipboard chỉ có nghĩa khi Lớp phủ còn mở
            o.close();
        }
    }

    // ---- Thoát ----

    fn quit(self: &Rc<Self>) {
        self.quitting.set(true);
        self.reset();
        self.pending.take();
        // Bỏ quyền đang xin dở: hộp hỏi của GNOME đóng theo.
        if let Some(t) = self.grant.take() {
            t.abort();
        }
        if let Some(s) = self.setup.take() {
            s.win.destroy();
        }
        if let Some(s) = self.settings.take() {
            s.win.destroy();
        }
        self.tray.take(); // REQ-09
        let me = self.clone();
        task::spawn(|| {}, async move {
            // Đợi lần chụp dở lưu mã khôi phục và xoá tệp tạm, rồi đóng phiên portal (AD-15).
            for _ in 0..120 {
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

/// Mở trang SnapVN trong Cài đặt của GNOME, kèm mã kích hoạt để cửa sổ hiện lên trước.
fn open_gnome_settings() -> Result<(), glib::Error> {
    let info = gio::AppInfo::create_from_commandline(
        format!("gnome-control-center applications {APP_ID}"),
        None,
        gio::AppInfoCreateFlags::SUPPORTS_STARTUP_NOTIFICATION,
    )?;
    let context = gtk4::gdk::Display::default().map(|d| d.app_launch_context());
    info.launch(&[], context.as_ref())
}
