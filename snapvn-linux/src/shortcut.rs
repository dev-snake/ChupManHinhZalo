//! Phím chụp qua portal GlobalShortcuts (REQ-20, REQ-104, REQ-105, AD-15). GNOME giữ phím.

use crate::portal::{object_path, Fail, Portal, NAME, PATH};
use crate::{text, APP_ID};
use glib::{Variant, VariantDict};
use gtk4::gio;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const IFACE: &str = "org.freedesktop.portal.GlobalShortcuts";
const ID: &str = "capture";
/// Phím đề nghị lúc xin lần đầu; người dùng đổi được trong hộp của GNOME.
const PREFERRED: &str = "CTRL+ALT+z";
/// Hạn chờ khi gắn lại phím đã có, lúc GNOME không hỏi gì.
const BIND_LIMIT: Duration = Duration::from_secs(5);

pub struct Shortcut {
    portal: Rc<Portal>,
    session: Rc<RefCell<Option<String>>>,
    _activated: gio::SignalSubscription,
}

impl Shortcut {
    /// `on_press` nhận mã kích hoạt cửa sổ của GNOME nếu có.
    pub fn new(portal: Rc<Portal>, on_press: impl Fn(Option<String>) + 'static) -> Self {
        let session = Rc::new(RefCell::new(None::<String>));
        let mine = session.clone();
        let sub = portal.bus.subscribe_to_signal(
            Some(NAME),
            Some(IFACE),
            Some("Activated"),
            Some(PATH),
            None,
            gio::DBusSignalFlags::NONE,
            move |sig| {
                let at = |i| sig.parameters.try_child_value(i);
                let from = at(0).and_then(|v| v.str().map(str::to_string));
                if from.is_some() && from == *mine.borrow() {
                    let opts = VariantDict::new(at(3).as_ref());
                    on_press(opts.lookup::<String>("activation_token").ok().flatten());
                }
            },
        );
        Shortcut {
            portal,
            session,
            _activated: sub,
        }
    }

    /// GNOME đã nhớ phím cho SnapVN chưa. `None` khi không đọc được cài đặt của GNOME.
    ///
    /// `ListShortcuts` trả rỗng trước khi gắn, còn `BindShortcuts` mở hộp hỏi khi chưa có phím, nên
    /// đây là cách duy nhất để biết trước mà không làm phiền người dùng.
    fn known() -> Option<bool> {
        let schema = "org.gnome.settings-daemon.global-shortcuts";
        gio::SettingsSchemaSource::default()?
            .lookup(schema, true)
            .filter(|s| s.has_key("applications"))?;
        let apps = gio::Settings::new(schema).strv("applications");
        Some(apps.iter().any(|a| a == APP_ID))
    }

    /// Gắn lại phím mà không hỏi người dùng. `Ok(false)` khi GNOME chưa gán phím.
    ///
    /// `asked` là người dùng đã đi hết phần thiết lập; chưa thì chỉ gắn khi chắc chắn GNOME đã nhớ phím.
    pub async fn rebind(&self, asked: bool) -> Result<bool, Fail> {
        match Self::known() {
            Some(true) => self.bind(Some(BIND_LIMIT)).await,
            None if asked => self.bind(None).await,
            _ => Ok(false),
        }
    }

    /// Mở phiên và gắn phím. GNOME mở hộp hỏi khi chưa có phím; lúc đó không đặt `limit`.
    pub async fn bind(&self, limit: Option<Duration>) -> Result<bool, Fail> {
        self.close();
        let opts = VariantDict::new(None);
        opts.insert("session_handle_token", self.portal.token());
        let res = self
            .portal
            .request_quick(IFACE, "CreateSession", vec![], opts)
            .await?;
        let session = res
            .lookup::<String>("session_handle")
            .ok()
            .flatten()
            .ok_or_else(|| Fail::Call("không có session_handle".into()))?;
        self.session.replace(Some(session.clone()));

        let info = VariantDict::new(None);
        info.insert("description", text::SHORTCUT_DESC);
        info.insert("preferred_trigger", PREFERRED);
        let item = Variant::tuple_from_iter([ID.to_variant(), info.end()]);
        let list = Variant::array_from_iter_with_type(item.type_(), [item.clone()]);
        let ask = self.portal.request(
            IFACE,
            "BindShortcuts",
            vec![object_path(&session), list, "".to_variant()],
            VariantDict::new(None),
        );
        let res = match limit {
            Some(t) => glib::future_with_timeout(t, ask)
                .await
                .unwrap_or_else(|_| Err(Fail::Call("BindShortcuts không trả lời".into()))),
            None => ask.await,
        };
        // Phiên có thể đã bị thay trong lúc đợi, khi cổng portal vừa khởi động lại.
        let mine = self.session.borrow().as_ref() == Some(&session);
        let bound = mine
            && match &res {
                Ok(r) => r
                    .lookup_value("shortcuts", None)
                    .is_some_and(|l| l.iter().any(|s| has_trigger(&s))),
                Err(_) => false,
            };
        if mine && !bound {
            self.close();
        }
        res.map(|_| bound)
    }

    pub fn close(&self) {
        if let Some(s) = self.session.take() {
            self.portal.close_session(&s);
        }
    }

    pub fn bound(&self) -> bool {
        self.session.borrow().is_some()
    }
}

/// Mục `(id, {trigger_description: …})` có phím thật hay không.
fn has_trigger(item: &Variant) -> bool {
    VariantDict::new(item.try_child_value(1).as_ref())
        .lookup::<String>("trigger_description")
        .ok()
        .flatten()
        .is_some_and(|t| !t.is_empty())
}
