//! Ô nhập chữ trên Lớp phủ, dùng `gtk::TextView` để nhận bộ gõ tiếng Việt (REQ-62, REQ-74, AD-19).

use crate::{annot, task};
use gtk4::gdk;
use gtk4::prelude::*;
use snapvn_core::theme::{self, px};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const CLASS: &str = "snapvn-entry";

/// Phím không phải để gõ: bôi đen, cắt, dán, menu và Tab.
pub fn blocked(key: gdk::Key, state: gdk::ModifierType) -> bool {
    use gdk::Key as K;
    let shift = state.contains(gdk::ModifierType::SHIFT_MASK);
    match key {
        K::Tab | K::KP_Tab | K::ISO_Left_Tab | K::Insert | K::KP_Insert | K::Menu | K::F10 => true,
        K::Delete
        | K::KP_Delete
        | K::Left
        | K::Right
        | K::Up
        | K::Down
        | K::Home
        | K::End
        | K::Page_Up
        | K::Page_Down
        | K::KP_Left
        | K::KP_Right
        | K::KP_Up
        | K::KP_Down
        | K::KP_Home
        | K::KP_End
        | K::KP_Page_Up
        | K::KP_Page_Down => shift,
        _ => false,
    }
}

pub struct Entry {
    pub id: u32,
    pub view: gtk4::TextView,
    /// Chữ bộ gõ đang ghép (còn gạch chân), chưa nằm trong ô.
    preedit: Rc<RefCell<String>>,
    css: gtk4::CssProvider,
    style: String,
    color: Cell<u32>,
}

impl Entry {
    /// Tạo ô chữ, con của `parent`. Kích thước và phông theo px vật lý; `parent` lo phần thu nhỏ.
    pub fn new(parent: &impl IsA<gtk4::Widget>, id: u32, color: u32, dpi: u32) -> Entry {
        let (dx, dy) = annot::text_offset(dpi);
        let view = gtk4::TextView::builder()
            .left_margin(dx)
            .top_margin(dy)
            .can_target(false) // bấm vào ô là bấm lên Lớp phủ: chốt chữ và mở ô mới, như bản Windows
            .css_classes([CLASS])
            .build();
        view.buffer().set_enable_undo(false);
        let preedit = Rc::new(RefCell::new(String::new()));
        let p = preedit.clone();
        view.connect_preedit_changed(move |_, s| {
            task::guard(|| {}, || *p.borrow_mut() = s.into());
        });

        let family = parent
            .as_ref()
            .pango_context()
            .font_description()
            .and_then(|f| f.family())
            .map(|f| {
                let quoted: Vec<_> = f.split(',').map(|n| format!("\"{}\"", n.trim())).collect();
                quoted.join(",")
            })
            .unwrap_or_else(|| "sans-serif".into());
        let css = gtk4::CssProvider::new();
        gtk4::style_context_add_provider_for_display(
            &gdk::Display::default().expect("đã có màn hình khi Lớp phủ mở"),
            &css,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let size = px(theme::TEXT_SIZE, dpi);
        let e = Entry {
            id,
            view,
            preedit,
            css,
            style: format!(
                "font: normal normal {size}px {family}; background: none; min-height: 0;"
            ),
            color: Cell::new(!color),
        };
        e.set_color(color);
        e.view.set_parent(parent);
        e
    }

    /// Chữ đang gõ theo màu đang chọn (REQ-119).
    pub fn set_color(&self, color: u32) {
        if self.color.replace(color) != color {
            self.css.load_from_string(&format!(
                ".{CLASS}, .{CLASS} text {{ {} color: #{color:06x}; caret-color: #{color:06x}; }}",
                self.style
            ));
        }
    }

    /// Chữ trong ô, kể cả phần bộ gõ đang ghép.
    pub fn text(&self) -> String {
        let b = self.view.buffer();
        let at = b.iter_at_mark(&b.get_insert());
        let before = b.text(&b.start_iter(), &at, false);
        let after = b.text(&at, &b.end_iter(), false);
        format!("{before}{}{after}", self.preedit.borrow())
    }

    /// Đưa phần đang ghép vào hẳn trong ô, trước khi ô mất bàn phím.
    pub fn flush(&self) {
        let s = self.preedit.take();
        if !s.is_empty() {
            self.view.reset_im_context();
            self.view.buffer().insert_at_cursor(&s);
        }
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        if let Some(d) = gdk::Display::default() {
            gtk4::style_context_remove_provider_for_display(&d, &self.css);
        }
        self.view.unparent();
    }
}
