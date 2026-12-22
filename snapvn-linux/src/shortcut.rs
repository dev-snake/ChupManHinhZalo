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
const GNOME: &str = "org.gnome.settings-daemon.global-shortcuts";
const ID: &str = "capture";
/// Phím đề nghị lúc xin lần đầu; người dùng đổi được trong hộp của GNOME.
const PREFERRED: &str = "CTRL+ALT+z";
/// Hạn chờ khi gắn lại phím đã có, lúc GNOME không hỏi gì.
const BIND_LIMIT: Duration = Duration::from_secs(5);

type Key = Rc<RefCell<Option<String>>>;

pub struct Shortcut {
    portal: Rc<Portal>,
    session: Rc<RefCell<Option<String>>>,
    /// `trigger_description` của phím GNOME đang gán.
    trigger: Key,
    on_change: Rc<dyn Fn()>,
    _activated: gio::SignalSubscription,
    _changed: gio::SignalSubscription,
    _stored: Option<gio::Settings>,
}

fn has_schema(id: &str, key: &str) -> bool {
    gio::SettingsSchemaSource::default()
        .and_then(|s| s.lookup(id, true))
        .is_some_and(|s| s.has_key(key))
}

/// Mục phím GNOME đang nhớ cho SnapVN.
fn gnome_entry() -> Option<gio::Settings> {
    let schema = format!("{GNOME}.application");
    has_schema(&schema, "shortcuts").then(|| {
        let path = format!("/org/gnome/settings-daemon/global-shortcuts/{APP_ID}/");
        gio::Settings::with_path(&schema, &path)
    })
}

/// `Remove All Shortcuts` để lại danh sách rỗng mà tên ứng dụng vẫn còn trong danh sách của GNOME.
fn holds_a_key(shortcuts: &Variant) -> bool {
    shortcuts.iter().any(|item| {
        VariantDict::new(item.try_child_value(1).as_ref())
            .lookup::<Vec<String>>("shortcuts")
            .ok()
            .flatten()
            .is_some_and(|keys| !keys.is_empty())
    })
}

impl Shortcut {
    /// `on_press` nhận mã kích hoạt cửa sổ của GNOME nếu có; `on_change` chạy khi phím đang gán đổi.
    pub fn new(
        portal: Rc<Portal>,
        on_press: impl Fn(Option<String>) + 'static,
        on_change: impl Fn() + 'static,
    ) -> Self {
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
        let trigger: Key = Rc::default();
        let on_change: Rc<dyn Fn()> = Rc::new(on_change);
        let (mine, key, tell) = (session.clone(), trigger.clone(), on_change.clone());
        let changed = portal.bus.subscribe_to_signal(
            Some(NAME),
            Some(IFACE),
            Some("ShortcutsChanged"),
            Some(PATH),
            None,
            gio::DBusSignalFlags::NONE,
            move |sig| {
                let from = sig.parameters.try_child_value(0);
                let from = from.and_then(|v| v.str().map(str::to_string));
                if from.is_some() && from == *mine.borrow() {
                    let now = sig
                        .parameters
                        .try_child_value(1)
                        .and_then(|l| trigger_of(&l));
                    key.replace(now);
                    tell();
                }
            },
        );
        // Xoá phím trong Cài đặt của GNOME không thu lại phím của phiên đang mở và không báo gì qua
        // portal, nên theo dõi cài đặt của GNOME rồi tự đóng phiên.
        let stored = gnome_entry();
        if let Some(entry) = &stored {
            let (mine, key, tell) = (session.clone(), trigger.clone(), on_change.clone());
            let bus = portal.clone();
            entry.connect_changed(Some("shortcuts"), move |entry, _| {
                if !holds_a_key(&entry.value("shortcuts")) {
                    if let Some(s) = mine.take() {
                        bus.close_session(&s);
                        key.take();
                        tell();
                    }
                }
            });
            entry.value("shortcuts"); // GSettings chỉ báo thay đổi sau lần đọc đầu
        }
        Shortcut {
            portal,
            session,
            trigger,
            on_change,
            _activated: sub,
            _changed: changed,
            _stored: stored,
        }
    }

    /// GNOME đã nhớ phím cho SnapVN chưa. `None` khi không đọc được cài đặt của GNOME.
    ///
    /// `ListShortcuts` trả rỗng trước khi gắn, còn `BindShortcuts` mở hộp hỏi khi chưa có phím, nên
    /// đây là cách duy nhất để biết trước mà không làm phiền người dùng.
    fn known() -> Option<bool> {
        if !has_schema(GNOME, "applications") {
            return None;
        }
        let apps = gio::Settings::new(GNOME).strv("applications");
        let listed = apps.iter().any(|a| a == APP_ID);
        Some(listed && gnome_entry().is_none_or(|e| holds_a_key(&e.value("shortcuts"))))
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
        let key = match &res {
            Ok(r) if mine => r
                .lookup_value("shortcuts", None)
                .and_then(|l| trigger_of(&l)),
            _ => None,
        };
        let bound = key.is_some();
        if mine {
            if !bound {
                self.close();
            }
            self.trigger.replace(key);
            (self.on_change)();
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

    pub fn trigger(&self) -> Option<String> {
        self.trigger.borrow().clone()
    }

    /// Hỏi lại portal phím đang gán; dùng khi người dùng có thể vừa đổi trong Cài đặt của GNOME.
    pub async fn list(&self) {
        let Some(session) = self.session.borrow().clone() else {
            return;
        };
        let res = self
            .portal
            .request_quick(
                IFACE,
                "ListShortcuts",
                vec![object_path(&session)],
                VariantDict::new(None),
            )
            .await;
        let Ok(res) = res else { return };
        let key = res
            .lookup_value("shortcuts", None)
            .and_then(|l| trigger_of(&l));
        if self.session.borrow().as_ref() == Some(&session) && *self.trigger.borrow() != key {
            self.trigger.replace(key);
            (self.on_change)();
        }
    }

    /// GNOME còn nhớ phím của SnapVN thì đổi phải làm trong Cài đặt của GNOME, vì portal bản 1
    /// không mở được hộp đổi phím. Không còn thì gắn lại sẽ hiện hộp hỏi.
    pub fn needs_prompt() -> bool {
        Self::known() == Some(false)
    }
}

/// Phím đầu tiên trong danh sách `a(sa{sv})` của portal.
fn trigger_of(list: &Variant) -> Option<String> {
    list.iter().find_map(|item| {
        VariantDict::new(item.try_child_value(1).as_ref())
            .lookup::<String>("trigger_description")
            .ok()
            .flatten()
            .filter(|t| !t.is_empty())
    })
}

/// Phần phím viết theo kiểu `<Control><Alt>z`, bỏ chữ đi kèm (`Press …`) tuỳ ngôn ngữ.
fn accel(description: &str) -> Option<&str> {
    let from = &description[description.find('<')?..];
    from.split_whitespace().next()
}

/// `Ctrl+Alt+Z` để hiện cho người dùng; không đọc được thì giữ nguyên chữ của GNOME.
pub fn pretty(description: &str) -> String {
    accel(description)
        .and_then(gtk4::accelerator_parse)
        .map(|(key, mods)| gtk4::accelerator_get_label(key, mods).to_string())
        .unwrap_or_else(|| description.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(props: &[(&str, &str)]) -> Variant {
        let d = VariantDict::new(None);
        for (k, v) in props {
            d.insert(k, *v);
        }
        Variant::tuple_from_iter([ID.to_variant(), d.end()])
    }

    fn list(items: &[Variant]) -> Variant {
        let ty = glib::VariantTy::new("(sa{sv})").expect("kiểu hợp lệ");
        Variant::array_from_iter_with_type(ty, items.iter().cloned())
    }

    #[test]
    fn only_a_real_key_counts() {
        let k = |v| list(&[item(&[("trigger_description", v)])]);
        assert_eq!(
            trigger_of(&k("Press <Control><Alt>z")).as_deref(),
            Some("Press <Control><Alt>z")
        );
        assert_eq!(trigger_of(&k("")), None);
        assert_eq!(trigger_of(&list(&[item(&[])])), None);
        assert_eq!(trigger_of(&list(&[])), None);
    }

    #[test]
    fn an_emptied_list_holds_no_key() {
        let stored = |keys: &[&str]| {
            let d = VariantDict::new(None);
            d.insert(
                "shortcuts",
                keys.iter().map(|k| k.to_string()).collect::<Vec<_>>(),
            );
            list(&[Variant::tuple_from_iter([ID.to_variant(), d.end()])])
        };
        assert!(holds_a_key(&stored(&["<Control><Alt>z"])));
        assert!(!holds_a_key(&stored(&[])));
        assert!(!holds_a_key(&list(&[])));
    }

    #[test]
    fn the_accelerator_is_found_in_any_language() {
        assert_eq!(accel("Press <Control><Alt>z"), Some("<Control><Alt>z"));
        assert_eq!(accel("Nhấn <Super>Print hoặc <Alt>x"), Some("<Super>Print"));
        assert_eq!(accel("Ctrl+Alt+Z"), None);
    }
}
