//! Cửa sổ Thiết lập: xin lần lượt phím tắt, chụp màn hình, chia sẻ màn hình (AD-17, REQ-101 đến 105).

use crate::app::App;
use crate::capture::{self, Perm, COLD};
use crate::{cast, task, text};
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

const PERMS: [(Perm, &str); 3] = [
    (Perm::Shortcut, text::ROW_SHORTCUT),
    (Perm::Screenshot, text::ROW_SCREENSHOT),
    (Perm::Share, text::ROW_SHARE),
];

fn name(p: Perm) -> &'static str {
    PERMS.iter().find(|(q, _)| *q == p).map_or("", |(_, n)| n)
}

pub struct Setup {
    pub win: gtk4::Window,
    buttons: [gtk4::Button; 3],
    done: gtk4::Button,
    note: gtk4::Label,
    /// Đã hỏi phím tắt ít nhất một lần, kể cả khi người dùng không cho.
    asked: Cell<bool>,
}

fn label(s: &str) -> gtk4::Label {
    gtk4::Label::builder()
        .label(s)
        .wrap(true)
        .max_width_chars(48)
        .xalign(0.0)
        .hexpand(true)
        .build()
}

impl Setup {
    pub fn open(app: &Rc<App>, token: Option<&str>) -> Rc<Setup> {
        let col = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(14)
            .margin_top(20)
            .margin_bottom(20)
            .margin_start(20)
            .margin_end(20)
            .build();
        let note = label("");
        note.set_visible(false);
        note.add_css_class("heading");
        col.append(&note);
        let buttons = PERMS.map(|(_, name)| {
            let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
            row.append(&label(name));
            let b = gtk4::Button::with_label(text::GRANT);
            row.append(&b);
            col.append(&row);
            b
        });
        let hint = label(text::SHARE_NOTE);
        hint.add_css_class("dim-label");
        col.append(&hint);
        let done = gtk4::Button::builder()
            .label(text::DONE)
            .halign(gtk4::Align::End)
            .sensitive(false)
            .build();
        done.add_css_class("suggested-action");
        col.append(&done);
        let win = gtk4::Window::builder()
            .application(&app.gtk)
            .title(text::SETUP_TITLE)
            .default_width(460)
            .resizable(false)
            .child(&col)
            .build();

        let me = Rc::new(Setup {
            win,
            buttons,
            done,
            note,
            asked: Cell::new(app.state.borrow().setup_done),
        });
        for (b, (perm, _)) in me.buttons.iter().zip(PERMS) {
            let (app, me) = (app.clone(), Rc::downgrade(&me));
            b.connect_clicked(move |_| {
                if let Some(me) = me.upgrade() {
                    me.grant(&app, perm);
                }
            });
        }
        let w = me.win.downgrade();
        me.done.connect_clicked(move |_| {
            if let Some(w) = w.upgrade() {
                w.close();
            }
        });
        let a = Rc::downgrade(app);
        me.win.connect_close_request(move |_| {
            if let Some(a) = a.upgrade() {
                a.setup.take();
            }
            glib::Propagation::Proceed
        });
        me.refresh(app);
        me.show(token);
        me
    }

    /// Đưa cửa sổ lên trước, bằng mã kích hoạt của phím hoặc của Khay nếu có.
    pub fn show(&self, token: Option<&str>) {
        if let Some(t) = token {
            self.win.set_startup_id(t);
        }
        self.win.present();
    }

    pub fn say(&self, s: &str) {
        self.note.set_label(s);
        self.note.set_visible(!s.is_empty());
    }

    /// Nêu quyền đang thiếu (REQ-102) hoặc cách bật lại quyền đã từ chối (REQ-103).
    pub fn explain(&self, perm: Perm, denied: bool) {
        if denied {
            self.say(text::DENIED);
        } else {
            self.say(&text::missing(name(perm)));
        }
    }

    /// Đọc lại ba quyền rồi cập nhật nút.
    pub fn refresh(self: &Rc<Self>, app: &Rc<App>) {
        let (me, app) = (self.clone(), app.clone());
        task::spawn(|| {}, async move {
            let shot = app.portal.screenshot_permission().await.as_deref() == Some("yes");
            let share = app.state.borrow().restore_token.is_some();
            let has = [app.shortcut.bound(), shot, share];
            // Ứng dụng từng bị tắt giữa lúc chờ biểu tượng chia sẻ biến mất: đủ quyền là xong.
            if shot && share && !app.asking.get() && !app.state.borrow().setup_done {
                app.finish_setup();
            }
            // Mỗi bước mở khoá bước sau; không có phím vẫn đi tiếp được (REQ-105).
            let open = [true, has[0] || me.asked.get(), shot];
            for ((b, has), open) in me.buttons.iter().zip(has).zip(open) {
                b.set_label(if has { text::GRANTED } else { text::GRANT });
                b.set_sensitive(!has && open && !app.asking.get());
            }
            me.done
                .set_sensitive(shot && share && app.state.borrow().setup_done);
        });
    }

    fn grant(self: &Rc<Self>, app: &Rc<App>, perm: Perm) {
        // GNOME chỉ hiện hộp hỏi quyền cho ứng dụng có cửa sổ đang được chọn (AD-17).
        if app.asking.replace(true) {
            return;
        }
        self.say("");
        self.buttons.iter().for_each(|b| b.set_sensitive(false));
        let (me, app) = (self.clone(), app.clone());
        let on_panic = {
            let app = app.clone();
            move || app.asking.set(false)
        };
        let slot = app.clone();
        let task = task::spawn(on_panic, async move {
            match perm {
                Perm::Shortcut => me.ask_shortcut(&app).await,
                Perm::Screenshot => me.ask_screenshot(&app).await,
                Perm::Share => me.ask_share(&app).await,
            }
            app.asking.set(false);
            // Người dùng có thể đã đóng cửa sổ này và mở lại cửa sổ khác.
            app.refresh_setup();
        });
        slot.grant.replace(Some(task));
    }

    async fn ask_shortcut(&self, app: &Rc<App>) {
        self.asked.set(true);
        if matches!(app.shortcut.bind(None).await, Ok(true)) {
            app.gtk.withdraw_notification(crate::app::NOTICE);
        } else {
            self.say(text::NO_SHORTCUT);
            app.notify(text::NO_SHORTCUT);
        }
    }

    async fn ask_screenshot(&self, app: &Rc<App>) {
        if app.portal.screenshot_permission().await.as_deref() == Some("no") {
            app.portal.forget_screenshot_denial().await;
        }
        match capture::request_screenshot(&app.portal).await {
            Ok(res) => {
                let _ = capture::take_file(&res);
            }
            Err(e) => {
                eprintln!("snapvn: chưa được cấp quyền chụp: {e}");
                self.say(text::DENIED);
            }
        }
    }

    async fn ask_share(&self, app: &Rc<App>) {
        let a = app.clone();
        let res = cast::grab(&app.portal, None, None, move |t| a.set_token(t)).await;
        app.capture.cast_closed();
        if let Err(cast::CastError::Failed(e)) = &res {
            eprintln!("snapvn: chia sẻ màn hình lỗi: {e}");
        }
        if app.state.borrow().restore_token.is_none() {
            return self.say(match res {
                Ok(_) => text::SHARE_NO_TOKEN,
                Err(_) => text::SHARE_FAILED,
            });
        }
        // Đợi biểu tượng chia sẻ tắt hẳn để lần chụp đầu là chụp nguội (AD-14).
        glib::timeout_future(COLD).await;
        app.finish_setup();
    }
}
