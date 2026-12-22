//! Gọi portal của GNOME qua GIO (AD-15). Mọi lời gọi dùng chung một kết nối D-Bus.

use crate::task::Slot;
use crate::APP_ID;
use glib::variant::ObjectPath;
use glib::{Variant, VariantDict};
use gtk4::prelude::*;
use gtk4::{gio, glib};
use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll};

pub const NAME: &str = "org.freedesktop.portal.Desktop";
pub const PATH: &str = "/org/freedesktop/portal/desktop";
const IMPL: &str = "org.freedesktop.impl.portal.desktop.gnome";
const REGISTRY: &str = "org.freedesktop.host.portal.Registry";
const REQUEST: &str = "org.freedesktop.portal.Request";
const STORE: &str = "org.freedesktop.impl.portal.PermissionStore";

const QUICK: std::time::Duration = std::time::Duration::from_secs(3);

#[derive(Debug)]
pub enum Fail {
    /// Portal trả lời với mã khác 0 (1 là người dùng huỷ hoặc bị từ chối).
    Code(u32),
    /// Lời gọi D-Bus lỗi.
    Call(String),
}

impl std::fmt::Display for Fail {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fail::Code(c) => write!(f, "portal trả mã {c}"),
            Fail::Call(e) => f.write_str(e),
        }
    }
}

fn register_args() -> Variant {
    Variant::tuple_from_iter([APP_ID.to_variant(), VariantDict::new(None).end()])
}

pub struct Portal {
    pub bus: gio::DBusConnection,
    n: Cell<u32>,
}

/// Kết quả của một yêu cầu portal. Bỏ đi khi chưa có trả lời thì đóng yêu cầu đó.
pub struct Reply {
    slot: Slot<Result<VariantDict, Fail>>,
    bus: gio::DBusConnection,
    path: String,
    done: bool,
    _subs: [gio::SignalSubscription; 2],
}

impl Future for Reply {
    type Output = Result<VariantDict, Fail>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let r = Pin::new(&mut self.slot).poll(cx);
        self.done |= r.is_ready();
        r
    }
}

impl Drop for Reply {
    fn drop(&mut self) {
        if !self.done {
            send(&self.bus, &self.path, REQUEST, "Close");
        }
    }
}

/// Gọi một phương thức không tham số của portal mà không đợi trả lời.
fn send(bus: &gio::DBusConnection, path: &str, iface: &str, method: &str) {
    bus.call(
        Some(NAME),
        path,
        iface,
        method,
        None,
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        2000,
        gio::Cancellable::NONE,
        |_| {},
    );
}

pub fn object_path(p: &str) -> Variant {
    ObjectPath::try_from(p.to_string())
        .expect("đường dẫn D-Bus do portal trả")
        .to_variant()
}

impl Portal {
    pub fn connect() -> Result<Rc<Portal>, glib::Error> {
        let bus = gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE)?;
        let p = Rc::new(Portal {
            bus,
            n: Cell::new(0),
        });
        p.register();
        Ok(p)
    }

    /// Đăng ký app id. Phải chạy trước mọi lời gọi portal khác trên kết nối này, kể cả của GTK.
    fn register(&self) {
        if let Err(e) = self.bus.call_sync(
            Some(NAME),
            PATH,
            REGISTRY,
            "Register",
            Some(&register_args()),
            None,
            gio::DBusCallFlags::NONE,
            3000,
            gio::Cancellable::NONE,
        ) {
            eprintln!("snapvn: không đăng ký được app id: {}", e.message());
        }
    }

    /// Đăng ký lại với cổng vừa khởi động lại; lời gọi này cũng đánh thức cổng nếu nó đã chết.
    pub async fn register_again(&self) {
        let r = self
            .bus
            .call_future(
                Some(NAME),
                PATH,
                REGISTRY,
                "Register",
                Some(&register_args()),
                None,
                gio::DBusCallFlags::NONE,
                5000,
            )
            .await;
        if let Err(e) = r {
            // Hai biến động liền nhau thì lần sau báo đã đăng ký rồi.
            eprintln!("snapvn: đăng ký lại app id: {}", e.message());
        }
    }

    pub fn token(&self) -> String {
        self.n.set(self.n.get() + 1);
        format!("snapvn{}_{}", std::process::id(), self.n.get())
    }

    /// Gửi một yêu cầu portal; `opts` là tham số cuối. Lệnh được gửi ngay, không đợi `await`.
    pub fn request(
        &self,
        iface: &str,
        method: &str,
        args: Vec<Variant>,
        opts: VariantDict,
    ) -> Reply {
        let token = self.token();
        opts.insert("handle_token", &token);
        let sender = self.bus.unique_name().unwrap_or_default();
        let path = format!(
            "{PATH}/request/{}/{token}",
            sender.trim_start_matches(':').replace('.', "_")
        );
        let slot = Slot::new();
        let s = slot.clone();
        let sub = self.bus.subscribe_to_signal(
            Some(NAME),
            Some(REQUEST),
            Some("Response"),
            Some(&path),
            None,
            gio::DBusSignalFlags::NONE,
            move |sig| {
                let code = sig
                    .parameters
                    .try_child_value(0)
                    .and_then(|v| v.get::<u32>());
                let res = sig.parameters.try_child_value(1);
                s.set(match code {
                    Some(0) => Ok(VariantDict::new(res.as_ref())),
                    c => Err(Fail::Code(c.unwrap_or(2))),
                });
            },
        );
        // Cổng chết giữa chừng thì không bao giờ có trả lời.
        let s = slot.clone();
        let gone = self.bus.subscribe_to_signal(
            Some("org.freedesktop.DBus"),
            Some("org.freedesktop.DBus"),
            Some("NameOwnerChanged"),
            Some("/org/freedesktop/DBus"),
            Some(NAME),
            gio::DBusSignalFlags::NONE,
            move |sig| {
                let old = sig.parameters.try_child_value(1);
                if old.is_some_and(|o| o.str().is_some_and(|o| !o.is_empty())) {
                    s.set(Err(Fail::Call("cổng portal vừa dừng".into())));
                }
            },
        );
        let s = slot.clone();
        self.bus.call(
            Some(NAME),
            PATH,
            iface,
            method,
            Some(&Variant::tuple_from_iter(
                args.into_iter().chain([opts.end()]),
            )),
            None,
            gio::DBusCallFlags::NONE,
            -1,
            gio::Cancellable::NONE,
            move |r| {
                if let Err(e) = r {
                    s.set(Err(Fail::Call(e.message().to_string())));
                }
            },
        );
        Reply {
            slot,
            bus: self.bus.clone(),
            path,
            done: false,
            _subs: [sub, gone],
        }
    }

    /// Như `request`, cho những yêu cầu không hỏi người dùng: quá hạn thì đóng yêu cầu và báo lỗi.
    pub async fn request_quick(
        &self,
        iface: &str,
        method: &str,
        args: Vec<Variant>,
        opts: VariantDict,
    ) -> Result<VariantDict, Fail> {
        glib::future_with_timeout(QUICK, self.request(iface, method, args, opts))
            .await
            .unwrap_or_else(|_| Err(Fail::Call(format!("{method} không trả lời"))))
    }

    pub fn close_session(&self, session: &str) {
        send(
            &self.bus,
            session,
            "org.freedesktop.portal.Session",
            "Close",
        );
    }

    /// Quyền chụp màn hình trong PermissionStore: `yes`, `no`, `ask`, hoặc `None` khi chưa hỏi.
    pub async fn screenshot_permission(&self) -> Option<String> {
        let r = self
            .bus
            .call_future(
                Some(STORE),
                "/org/freedesktop/impl/portal/PermissionStore",
                STORE,
                "Lookup",
                Some(&("screenshot", "screenshot").to_variant()),
                None,
                gio::DBusCallFlags::NONE,
                1000,
            )
            .await
            .ok()?;
        let perms = r.try_child_value(0)?;
        let mine = perms.iter().find(|e| {
            e.try_child_value(0)
                .and_then(|k| k.get::<String>())
                .as_deref()
                == Some(APP_ID)
        })?;
        mine.try_child_value(1)?
            .get::<Vec<String>>()?
            .into_iter()
            .next()
    }

    /// Xoá bản ghi quyền chụp của riêng SnapVN, để lần xin sau GNOME hỏi lại người dùng.
    ///
    /// Người dùng đã bấm Deny thì GNOME từ chối luôn, mà Settings của GNOME 50 không có công tắc nào
    /// để bật lại cho ứng dụng ngoài sandbox. Chỉ gọi khi người dùng vừa bấm `Cấp quyền`.
    pub async fn forget_screenshot_denial(&self) {
        let r = self
            .bus
            .call_future(
                Some(STORE),
                "/org/freedesktop/impl/portal/PermissionStore",
                STORE,
                "DeletePermission",
                Some(&("screenshot", "screenshot", APP_ID).to_variant()),
                None,
                gio::DBusCallFlags::NONE,
                1000,
            )
            .await;
        if let Err(e) = r {
            eprintln!("snapvn: không xoá được lần từ chối cũ: {}", e.message());
        }
    }

    /// Báo khi cổng portal (`main`) hoặc phần GNOME của nó đổi chủ; `up` là có chủ mới hay vừa mất.
    pub fn watch(&self, f: impl Fn(bool, bool) + 'static) -> Vec<gio::SignalSubscription> {
        let f = Rc::new(f);
        [NAME, IMPL]
            .map(|name| {
                let f = f.clone();
                self.bus.subscribe_to_signal(
                    Some("org.freedesktop.DBus"),
                    Some("org.freedesktop.DBus"),
                    Some("NameOwnerChanged"),
                    Some("/org/freedesktop/DBus"),
                    Some(name),
                    gio::DBusSignalFlags::NONE,
                    move |sig| {
                        let new = sig
                            .parameters
                            .try_child_value(2)
                            .and_then(|v| v.get::<String>());
                        f(name == NAME, new.is_some_and(|n| !n.is_empty()));
                    },
                )
            })
            .into()
    }
}
