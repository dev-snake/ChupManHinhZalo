//! Cửa sổ Cài đặt: Phím chụp và công tắc tự khởi động (REQ-10, REQ-112 đến 117).

use crate::app::App;
use crate::{autostart, shortcut, text};
use gtk4::glib;
use gtk4::prelude::*;
use snapvn_core::theme;
use std::rc::Rc;

pub struct Settings {
    pub win: gtk4::Window,
    key: gtk4::Label,
    change: gtk4::Button,
    hint: gtk4::Label,
    boot: gtk4::Switch,
    error: gtk4::Label,
}

fn label(s: &str) -> gtk4::Label {
    gtk4::Label::builder()
        .label(s)
        .wrap(true)
        .max_width_chars(44)
        .xalign(0.0)
        .build()
}

impl Settings {
    pub fn open(app: &Rc<App>, token: Option<&str>) -> Rc<Settings> {
        let col = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(14)
            .margin_top(20)
            .margin_bottom(20)
            .margin_start(20)
            .margin_end(20)
            .build();
        let row = |name: &str| {
            let r = gtk4::Box::new(gtk4::Orientation::Horizontal, 12);
            let l = label(name);
            l.set_hexpand(true);
            r.append(&l);
            col.append(&r);
            r
        };
        let keys = row(theme::LBL_HOTKEY);
        let key = gtk4::Label::new(None);
        key.add_css_class("heading");
        keys.append(&key);
        let change = gtk4::Button::new();
        keys.append(&change);
        let hint = label(text::SETTINGS_HINT);
        hint.add_css_class("dim-label");
        col.append(&hint);
        let boot = gtk4::Switch::builder().valign(gtk4::Align::Center).build();
        row(text::BOOT).append(&boot);
        let error = label("");
        error.add_css_class("error");
        error.set_visible(false);
        col.append(&error);
        let close = gtk4::Button::builder()
            .label(theme::BTN_CLOSE)
            .halign(gtk4::Align::End)
            .build();
        col.append(&close);
        let win = gtk4::Window::builder()
            .application(&app.gtk)
            .title(theme::SETTINGS_TITLE)
            .default_width(420)
            .resizable(false)
            .child(&col)
            .build();

        let me = Rc::new(Settings {
            win,
            key,
            change,
            hint,
            boot,
            error,
        });
        let w = me.win.downgrade();
        close.connect_clicked(move |_| {
            if let Some(w) = w.upgrade() {
                w.close();
            }
        });
        let a = Rc::downgrade(app);
        me.win.connect_close_request(move |_| {
            if let Some(a) = a.upgrade() {
                a.settings.take();
            }
            glib::Propagation::Proceed
        });
        let (a, weak) = (Rc::downgrade(app), Rc::downgrade(&me));
        me.change.connect_clicked(move |_| {
            if let (Some(app), Some(me)) = (a.upgrade(), weak.upgrade()) {
                me.say("");
                app.change_key();
            }
        });
        let weak = Rc::downgrade(&me);
        me.boot.connect_active_notify(move |s| {
            let Some(me) = weak.upgrade() else { return };
            let want = s.is_active();
            if want == autostart::enabled() {
                return;
            }
            me.say("");
            if let Err(e) = autostart::set(want) {
                eprintln!("snapvn: không đổi được tự khởi động: {e}");
                me.say(&text::boot_failed(&e));
                s.set_active(autostart::enabled());
            }
        });
        // GNOME cũng đổi được phím và công tắc, nên đọc lại mỗi khi cửa sổ được chọn.
        let (a, weak) = (Rc::downgrade(app), Rc::downgrade(&me));
        me.win.connect_is_active_notify(move |w| {
            if let (true, Some(app), Some(me)) = (w.is_active(), a.upgrade(), weak.upgrade()) {
                me.refresh(&app);
                app.reread_key();
            }
        });
        me.refresh(app);
        me.show(token);
        me
    }

    pub fn show(&self, token: Option<&str>) {
        if let Some(t) = token {
            self.win.set_startup_id(t);
        }
        self.win.present();
    }

    pub fn say(&self, s: &str) {
        self.error.set_label(s);
        self.error.set_visible(!s.is_empty());
    }

    pub fn refresh(&self, app: &Rc<App>) {
        let key = app.shortcut.trigger().map(|t| shortcut::pretty(&t));
        self.key.set_label(key.as_deref().unwrap_or(text::NO_KEY));
        self.change.set_label(if key.is_some() {
            text::CHANGE_KEY
        } else {
            text::SET_KEY
        });
        // Có phím thì việc đổi diễn ra trong Cài đặt của GNOME.
        self.hint.set_visible(key.is_some());
        self.boot.set_active(autostart::enabled());
    }
}
