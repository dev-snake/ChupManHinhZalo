//! Biểu tượng Khay: StatusNotifierItem và menu com.canonical.dbusmenu (AD-18, REQ-05 đến REQ-09).

use crate::app::Cmd;
use crate::portal::object_path;
use crate::{text, APP_ID};
use glib::{Variant, VariantDict};
use gtk4::prelude::*;
use gtk4::{gio, glib};
use snapvn_core::theme;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const ITEM: &str = "/StatusNotifierItem";
const MENU: &str = "/MenuBar";
const WATCHER: &str = "org.kde.StatusNotifierWatcher";
const XML: &str = r#"<node>
<interface name="org.kde.StatusNotifierItem">
<property name="Category" type="s" access="read"/><property name="Id" type="s" access="read"/>
<property name="Title" type="s" access="read"/><property name="Status" type="s" access="read"/>
<property name="IconName" type="s" access="read"/><property name="IconThemePath" type="s" access="read"/>
<property name="ItemIsMenu" type="b" access="read"/><property name="Menu" type="o" access="read"/>
<method name="Activate"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
<method name="SecondaryActivate"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
<method name="ContextMenu"><arg type="i" direction="in"/><arg type="i" direction="in"/></method>
<method name="Scroll"><arg type="i" direction="in"/><arg type="s" direction="in"/></method>
<method name="ProvideXdgActivationToken"><arg type="s" direction="in"/></method>
</interface>
<interface name="com.canonical.dbusmenu">
<property name="Version" type="u" access="read"/><property name="TextDirection" type="s" access="read"/>
<property name="Status" type="s" access="read"/><property name="IconThemePath" type="as" access="read"/>
<method name="GetLayout"><arg type="i" direction="in"/><arg type="i" direction="in"/><arg type="as" direction="in"/>
<arg type="u" direction="out"/><arg type="(ia{sv}av)" direction="out"/></method>
<method name="GetGroupProperties"><arg type="ai" direction="in"/><arg type="as" direction="in"/><arg type="a(ia{sv})" direction="out"/></method>
<method name="GetProperty"><arg type="i" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="out"/></method>
<method name="Event"><arg type="i" direction="in"/><arg type="s" direction="in"/><arg type="v" direction="in"/><arg type="u" direction="in"/></method>
<method name="EventGroup"><arg type="a(isvu)" direction="in"/><arg type="ai" direction="out"/></method>
<method name="AboutToShow"><arg type="i" direction="in"/><arg type="b" direction="out"/></method>
<method name="AboutToShowGroup"><arg type="ai" direction="in"/><arg type="ai" direction="out"/><arg type="ai" direction="out"/></method>
<signal name="LayoutUpdated"><arg type="u"/><arg type="i"/></signal>
</interface></node>"#;

const ID_SNAP: i32 = 1;
const ID_QUIT: i32 = 2;
const ID_SETTINGS: i32 = 3;
/// Mục menu theo thứ tự hiện (REQ-06).
const ITEMS: [(i32, &str); 3] = [
    (ID_SNAP, theme::MENU_SNAP),
    (ID_SETTINGS, theme::MENU_SETTINGS),
    (ID_QUIT, text::MENU_QUIT),
];

#[derive(Default)]
struct Menu {
    /// Phím chụp để ghi kèm mục `Chụp ngay`.
    key: RefCell<Option<String>>,
    revision: Cell<u32>,
}

pub struct Tray {
    menu: Rc<Menu>,
    bus: gio::DBusConnection,
    ids: Vec<gio::RegistrationId>,
    _watch: gio::SignalSubscription,
}

fn item_prop(name: &str) -> Variant {
    match name {
        "Category" => "ApplicationStatus".to_variant(),
        "Id" => "snapvn".to_variant(),
        "Title" => theme::APP_NAME.to_variant(),
        "Status" => "Active".to_variant(),
        "IconName" => format!("{APP_ID}-symbolic").to_variant(),
        "ItemIsMenu" => true.to_variant(),
        "Menu" => object_path(MENU),
        _ => "".to_variant(),
    }
}

fn menu_prop(name: &str) -> Variant {
    match name {
        "Version" => 3u32.to_variant(),
        "TextDirection" => "ltr".to_variant(),
        "Status" => "normal".to_variant(),
        _ => Vec::<String>::new().to_variant(),
    }
}

/// Thuộc tính `a{sv}` của một mục; mã 0 là gốc menu.
fn props(id: i32, key: Option<&str>) -> Variant {
    let d = VariantDict::new(None);
    match ITEMS.iter().find(|(i, _)| *i == id) {
        Some((_, label)) => {
            match key.filter(|_| id == ID_SNAP) {
                Some(k) => d.insert("label", format!("{label} ({k})")),
                None => d.insert("label", *label),
            }
            d.insert("enabled", true);
            d.insert("visible", true);
        }
        None => d.insert("children-display", "submenu"),
    }
    d.end()
}

fn node(id: i32, key: Option<&str>, children: Vec<Variant>) -> Variant {
    let kids = Variant::array_from_iter_with_type(
        glib::VariantTy::VARIANT,
        children.iter().map(Variant::from_variant),
    );
    Variant::tuple_from_iter([id.to_variant(), props(id, key), kids])
}

/// Trả lời một lời gọi của menu. Phần tử thứ hai là mã mục vừa được bấm.
fn menu_call(method: &str, args: &Variant, menu: &Menu) -> (Option<Variant>, Option<i32>) {
    let key = menu.key.borrow();
    let key = key.as_deref();
    let arg = |i| args.try_child_value(i);
    let clicked = |e: &Variant| {
        let id = e.try_child_value(0)?.get::<i32>()?;
        (e.try_child_value(1)?.str() == Some("clicked")).then_some(id)
    };
    let reply = match method {
        "GetLayout" => {
            let id = arg(0).and_then(|v| v.get::<i32>()).unwrap_or(0);
            let kids = match id {
                0 => ITEMS.iter().map(|(i, _)| node(*i, key, vec![])).collect(),
                _ => vec![],
            };
            let revision = menu.revision.get().max(1);
            Variant::tuple_from_iter([revision.to_variant(), node(id, key, kids)])
        }
        "GetGroupProperties" => {
            let mut ids = arg(0).and_then(|v| v.get::<Vec<i32>>()).unwrap_or_default();
            if ids.is_empty() {
                ids = ITEMS.iter().map(|(i, _)| *i).collect();
            }
            let ty = glib::VariantTy::new("(ia{sv})").expect("kiểu hợp lệ");
            let list = ids
                .into_iter()
                .map(|i| Variant::tuple_from_iter([i.to_variant(), props(i, key)]));
            Variant::tuple_from_iter([Variant::array_from_iter_with_type(ty, list)])
        }
        "GetProperty" => {
            let id = arg(0).and_then(|v| v.get::<i32>()).unwrap_or(0);
            let name = arg(1).and_then(|v| v.get::<String>()).unwrap_or_default();
            let v = VariantDict::new(Some(&props(id, key))).lookup_value(&name, None);
            Variant::tuple_from_iter([Variant::from_variant(&v.unwrap_or_else(|| "".to_variant()))])
        }
        "Event" => return (None, clicked(args)),
        "EventGroup" => {
            let hit = arg(0).and_then(|l| l.iter().find_map(|e| clicked(&e)));
            return (Some((Vec::<i32>::new(),).to_variant()), hit);
        }
        "AboutToShow" => (false,).to_variant(),
        "AboutToShowGroup" => (Vec::<i32>::new(), Vec::<i32>::new()).to_variant(),
        _ => return (None, None),
    };
    (Some(reply), None)
}

fn register(bus: &gio::DBusConnection) {
    bus.call(
        Some(WATCHER),
        "/StatusNotifierWatcher",
        WATCHER,
        "RegisterStatusNotifierItem",
        Some(&(ITEM,).to_variant()),
        None,
        gio::DBusCallFlags::NO_AUTO_START,
        3000,
        gio::Cancellable::NONE,
        // Chưa có Khay (tiện ích tắt) thì thôi: `_watch` đăng ký lại khi Khay xuất hiện.
        |_| {},
    );
}

impl Tray {
    /// `on` nhận lệnh cùng mã kích hoạt cửa sổ mà Khay vừa đưa.
    pub fn new(
        bus: &gio::DBusConnection,
        on: impl Fn(Cmd, Option<String>) + 'static,
    ) -> Result<Tray, glib::Error> {
        let info = gio::DBusNodeInfo::for_xml(XML)?;
        let iface = |n| info.lookup_interface(n).expect("có trong XML");
        let token = Rc::new(RefCell::new(None::<String>));
        let state = Rc::new(Menu::default());

        let t = token.clone();
        let item = bus
            .register_object(ITEM, &iface("org.kde.StatusNotifierItem"))
            .method_call(move |_, _, _, _, method, args, inv| {
                if method == "ProvideXdgActivationToken" {
                    t.replace(args.try_child_value(0).and_then(|v| v.get()));
                }
                inv.return_value(None);
            })
            .property(|_, _, _, _, name| item_prop(name))
            .build()?;
        let shown = state.clone();
        let menu = bus
            .register_object(MENU, &iface("com.canonical.dbusmenu"))
            .method_call(move |_, _, _, _, method, args, inv| {
                let (reply, hit) = menu_call(method, &args, &shown);
                inv.return_value(reply.as_ref());
                match hit {
                    Some(ID_SNAP) => on(Cmd::Snap, token.take()),
                    Some(ID_SETTINGS) => on(Cmd::OpenSettings, token.take()),
                    Some(ID_QUIT) => on(Cmd::Quit, None),
                    _ => {}
                }
            })
            .property(|_, _, _, _, name| menu_prop(name))
            .build()?;

        let b = bus.clone();
        let watch = bus.subscribe_to_signal(
            Some("org.freedesktop.DBus"),
            Some("org.freedesktop.DBus"),
            Some("NameOwnerChanged"),
            Some("/org/freedesktop/DBus"),
            Some(WATCHER),
            gio::DBusSignalFlags::NONE,
            move |sig| {
                let new = sig
                    .parameters
                    .try_child_value(2)
                    .and_then(|v| v.get::<String>());
                if new.is_some_and(|n| !n.is_empty()) {
                    register(&b);
                }
            },
        );
        register(bus);
        Ok(Tray {
            menu: state,
            bus: bus.clone(),
            ids: vec![item, menu],
            _watch: watch,
        })
    }
}

impl Tray {
    /// Ghi phím mới lên mục `Chụp ngay` và báo Khay đọc lại menu.
    pub fn set_key(&self, key: Option<String>) {
        if *self.menu.key.borrow() == key {
            return;
        }
        self.menu.key.replace(key);
        let revision = self.menu.revision.get().max(1) + 1;
        self.menu.revision.set(revision);
        let _ = self.bus.emit_signal(
            None,
            MENU,
            "com.canonical.dbusmenu",
            "LayoutUpdated",
            Some(&(revision, 0i32).to_variant()),
        );
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        for id in self.ids.drain(..) {
            let _ = self.bus.unregister_object(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_lists_the_items() {
        let args = (0i32, -1i32, Vec::<String>::new()).to_variant();
        let (r, hit) = menu_call("GetLayout", &args, &Menu::default());
        let r = r.unwrap();
        assert_eq!(r.type_().as_str(), "(u(ia{sv}av))");
        assert_eq!(r.child_value(1).child_value(2).n_children(), 3);
        assert!(hit.is_none());
    }

    #[test]
    fn the_snap_item_names_the_key() {
        let menu = Menu::default();
        menu.key.replace(Some("Ctrl+Alt+Z".into()));
        let args = (vec![ID_SNAP, ID_QUIT], Vec::<String>::new()).to_variant();
        let r = menu_call("GetGroupProperties", &args, &menu).0.unwrap();
        let out = r.print(false).to_string();
        assert!(
            out.contains("Chụp ngay (Ctrl+Alt+Z)") && out.contains("'Thoát'"),
            "{out}"
        );
    }

    #[test]
    fn replies_match_the_declared_types() {
        for (m, args, ty) in [
            (
                "GetGroupProperties",
                (vec![1i32], Vec::<String>::new()).to_variant(),
                "(a(ia{sv}))",
            ),
            ("GetProperty", (1i32, "label").to_variant(), "(v)"),
            ("AboutToShow", (0i32,).to_variant(), "(b)"),
            ("AboutToShowGroup", (vec![0i32],).to_variant(), "(aiai)"),
        ] {
            assert_eq!(
                menu_call(m, &args, &Menu::default())
                    .0
                    .unwrap()
                    .type_()
                    .as_str(),
                ty,
                "{m}"
            );
        }
    }

    #[test]
    fn only_a_click_counts() {
        let ev = |kind: &str| {
            let data = Variant::from_variant(&0i32.to_variant());
            Variant::tuple_from_iter([
                2i32.to_variant(),
                kind.to_variant(),
                data,
                0u32.to_variant(),
            ])
        };
        assert_eq!(
            menu_call("Event", &ev("clicked"), &Menu::default()).1,
            Some(2)
        );
        assert_eq!(menu_call("Event", &ev("hovered"), &Menu::default()).1, None);
    }
}
