//! Trạng thái của Lớp phủ: Vùng chọn, công cụ và Dấu vẽ (REQ-33 đến REQ-66). Không dính tới GTK.
//!
//! Hành vi theo `windows/src/overlay.rs` của bản Windows.

use snapvn_core::annot::{self, Mark, Pixels, Shape, SHAPES};
use snapvn_core::geom::{self, Rect, Sel};
use snapvn_core::theme::{self, px};
use snapvn_core::toolbar::{self, Hit, Layout, Popup};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drag {
    None,
    New(i32, i32),
    Resize(usize, Rect),
    Draw,
    Slider,
}

/// Việc phải làm sau một lần bấm hoặc một phím.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    None,
    Close,
    Copy,
    Save,
}

/// Chữ đang gõ; `id` đổi mỗi lần mở ô mới.
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub text: String,
}

pub struct Board {
    sel: Option<Sel>,
    pub drag: Drag,
    pub mouse: (i32, i32),
    size: (i32, i32),
    pub dpi: u32,
    pub tool: usize,
    pub shape: Shape,
    pub color: u32,
    pub width: f32,
    pub popup: Popup,
    pub hover: Option<Hit>,
    marks: Vec<Mark>,
    /// Tăng mỗi khi `marks` đổi, để biết khi nào phải dựng lại nút vẽ.
    pub rev: u32,
    pub current: Option<Mark>,
    /// Các ô đã làm mờ; mỗi ô chỉ làm mờ một lần.
    seen: HashSet<(i32, i32)>,
    pub edit: Option<Edit>,
    edits: u32,
}

impl Board {
    pub fn new(w: u32, h: u32, dpi: u32) -> Self {
        Board {
            sel: None,
            drag: Drag::None,
            mouse: (0, 0),
            size: (w as i32, h as i32),
            dpi,
            tool: toolbar::TOOL_PEN,
            shape: Shape::Rect,
            color: theme::DEFAULT_COLOR,
            width: theme::DEFAULT_WIDTH,
            popup: Popup::None,
            hover: None,
            marks: Vec::new(),
            rev: 0,
            current: None,
            seen: HashSet::new(),
            edit: None,
            edits: 0,
        }
    }

    pub fn rect(&self) -> Option<Rect> {
        self.sel.map(|s| s.rect().clamp(self.size.0, self.size.1))
    }

    pub fn marks(&self) -> &[Mark] {
        &self.marks
    }

    pub fn layout(&self) -> Option<Layout> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        Some(toolbar::layout(&self.rect()?, self.dpi, w, h))
    }

    /// Đang chọn vùng hoặc đổi cỡ, tức là lúc hiện Kính lúp.
    pub fn sizing(&self) -> bool {
        matches!(self.drag, Drag::New(..) | Drag::Resize(..))
    }

    /// Sẵn sàng nhận Enter, Copy và Lưu.
    pub fn ready(&self) -> bool {
        self.sel.is_some() && self.drag == Drag::None
    }

    pub fn block(&self) -> i32 {
        px(theme::MOSAIC_BLOCK, self.dpi).round() as i32
    }

    fn inside(&self, x: i32, y: i32) -> bool {
        self.rect()
            .is_some_and(|r| x >= r.l && x <= r.r && y >= r.t && y <= r.b)
    }

    fn put(&mut self, x: i32, y: i32) {
        self.mouse = (x.clamp(0, self.size.0 - 1), y.clamp(0, self.size.1 - 1));
    }

    fn push(&mut self, m: Mark) {
        self.marks.push(m);
        self.rev += 1;
    }

    // ---- Công cụ ----

    /// Chốt chữ đang gõ thành Dấu vẽ (REQ-64); chữ rỗng thì bỏ.
    pub fn commit_text(&mut self) {
        if let Some(e) = self.edit.take() {
            if !e.text.trim().is_empty() {
                self.push(Mark::Text {
                    x: e.x as f32,
                    y: e.y as f32,
                    text: e.text,
                    color: self.color,
                });
            }
        }
    }

    fn set_tool(&mut self, tool: usize) {
        self.commit_text();
        self.tool = tool;
        self.popup = Popup::None;
    }

    fn set_shape(&mut self, shape: Shape) {
        self.set_tool(toolbar::TOOL_SHAPE);
        self.shape = shape;
    }

    /// Bỏ Dấu vẽ cuối (REQ-66). Đang gõ chữ thì không làm gì.
    pub fn undo(&mut self) {
        if self.edit.is_some() {
            return;
        }
        let Some(m) = self.marks.pop() else { return };
        self.rev += 1;
        if let Mark::Mosaic { cells } = m {
            for (gx, gy, _) in cells {
                self.seen.remove(&(gx, gy));
            }
        }
    }

    /// Alt+T, D, B, A, C, R (REQ-41, REQ-52). `false` khi không phải phím công cụ.
    pub fn alt(&mut self, key: char) -> bool {
        if !self.ready() {
            return false;
        }
        match key {
            't' => self.set_tool(toolbar::TOOL_TEXT),
            'd' => self.set_tool(toolbar::TOOL_PEN),
            'b' => self.set_tool(toolbar::TOOL_MOSAIC),
            'a' => self.set_shape(Shape::Arrow),
            'c' => self.set_shape(Shape::Ellipse),
            'r' => self.set_shape(Shape::Rect),
            _ => return false,
        }
        true
    }

    /// Bấm trên hai thanh hoặc bảng phụ.
    fn press_hit(&mut self, hit: Hit) -> Act {
        let toggle = |now, p| if now == p { Popup::None } else { p };
        match hit {
            Hit::Tool(toolbar::TOOL_SHAPE) => {
                let next = toggle(self.popup, Popup::Shapes);
                self.set_tool(toolbar::TOOL_SHAPE);
                self.popup = next;
            }
            Hit::Tool(toolbar::TOOL_COLOR) => self.popup = toggle(self.popup, Popup::Colors),
            Hit::Tool(toolbar::TOOL_UNDO) => {
                self.popup = Popup::None;
                self.undo();
            }
            Hit::Tool(t) => self.set_tool(t),
            Hit::Shape(i) => self.set_shape(SHAPES[i]),
            Hit::Swatch(i) => {
                self.color = theme::SWATCHES[i];
                self.popup = Popup::None;
            }
            Hit::Slider(w) => {
                self.width = w;
                self.drag = Drag::Slider;
            }
            Hit::Popup => {}
            Hit::Action(a) => {
                self.popup = Popup::None;
                return match a {
                    toolbar::ACT_CLOSE => Act::Close,
                    toolbar::ACT_SAVE => Act::Save,
                    _ => Act::Copy, // `Copy` và `Copy và thoát`
                };
            }
        }
        Act::None
    }

    // ---- Chuột ----

    pub fn press(&mut self, x: i32, y: i32, img: &Pixels) -> Act {
        self.put(x, y);
        let (x, y) = self.mouse;
        let Some(r) = self.rect() else {
            self.drag = Drag::New(x, y);
            return Act::None;
        };
        let p = (x as f32, y as f32);
        let hit = self
            .layout()
            .and_then(|l| l.hit(self.popup, self.dpi, p.0, p.1));
        if let Some(hit) = hit {
            return self.press_hit(hit);
        }
        self.popup = Popup::None;
        self.commit_text();
        let tol = px(theme::HANDLE_HIT, self.dpi) as i32;
        if let Some(h) = geom::hit_handle(&r, x, y, tol) {
            self.drag = Drag::Resize(h, r);
            return Act::None;
        }
        if !self.inside(x, y) {
            return Act::None;
        }
        let (color, w) = (self.color, px(self.width, self.dpi));
        self.current = match self.tool {
            toolbar::TOOL_TEXT => {
                self.edits += 1;
                self.edit = Some(Edit {
                    id: self.edits,
                    x,
                    y,
                    text: String::new(),
                });
                return Act::None;
            }
            toolbar::TOOL_SHAPE => Some(Mark::Shape {
                kind: self.shape,
                a: p,
                b: p,
                color,
                w,
            }),
            toolbar::TOOL_MOSAIC => Some(Mark::Mosaic { cells: Vec::new() }),
            _ => Some(Mark::Pen {
                pts: vec![p],
                color,
                w,
            }),
        };
        self.mosaic_at(x, y, img);
        self.drag = Drag::Draw;
        Act::None
    }

    fn mosaic_at(&mut self, x: i32, y: i32, img: &Pixels) {
        let (Some(r), block) = (self.rect(), self.block()) else {
            return;
        };
        if let Some(Mark::Mosaic { cells }) = self.current.as_mut() {
            annot::add_mosaic(
                img,
                cells,
                &mut self.seen,
                x as f32,
                y as f32,
                block,
                theme::MOSAIC_RADIUS_BLOCKS,
                &r,
            );
        }
    }

    /// Trả về `true` khi cần vẽ lại.
    pub fn motion(&mut self, x: i32, y: i32, img: &Pixels) -> bool {
        self.put(x, y);
        let (x, y) = self.mouse;
        let p = (x as f32, y as f32);
        match self.drag {
            Drag::None => {
                let hover = self
                    .layout()
                    .and_then(|l| l.hit(self.popup, self.dpi, p.0, p.1));
                return std::mem::replace(&mut self.hover, hover) != hover;
            }
            Drag::New(x0, y0) => {
                let th = px(theme::DRAG_THRESHOLD, self.dpi) as i32;
                if self.sel.is_none() && (x - x0).abs() <= th && (y - y0).abs() <= th {
                    return false;
                }
                self.sel = Some(Sel {
                    x0,
                    y0,
                    x1: x,
                    y1: y,
                });
            }
            Drag::Resize(h, r) => self.sel = Some(geom::resize(&r, h, x, y)),
            Drag::Slider => {
                if let Some((a, b, _)) = self.layout().and_then(|l| l.slider(self.dpi)) {
                    self.width = toolbar::slider_value(a, b, p.0);
                }
            }
            Drag::Draw => {
                // Bút và cọ mờ dừng ở mép Vùng chọn; hình thì vẽ tiếp và bị cắt.
                let inside = self.inside(x, y);
                match self.current.as_mut() {
                    Some(Mark::Pen { pts, .. }) if inside => pts.push(p),
                    Some(Mark::Shape { b, .. }) => *b = p,
                    Some(Mark::Mosaic { .. }) if inside => self.mosaic_at(x, y, img),
                    _ => return false,
                }
            }
        }
        true
    }

    pub fn release(&mut self) {
        if matches!(self.drag, Drag::New(..)) && self.sel.is_some() {
            self.tool = toolbar::TOOL_PEN; // REQ-51
        }
        self.drag = Drag::None;
        match self.current.take() {
            Some(Mark::Shape { a, b, .. }) if a == b => {}
            Some(Mark::Mosaic { cells }) if cells.is_empty() => {}
            Some(m) => self.push(m),
            None => {}
        }
    }

    /// Ảnh đóng băng vừa được thay: tính lại màu các ô mờ (REQ-107).
    pub fn recolor(&mut self, img: &Pixels) {
        let block = self.block();
        for m in self.marks.iter_mut().chain(self.current.as_mut()) {
            if let Mark::Mosaic { cells } = m {
                for (gx, gy, c) in cells {
                    *c = annot::block_color(img, *gx, *gy, block);
                }
            }
        }
        self.rev += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 1920;
    const H: u32 = 1200;

    /// Ảnh một màu, đủ cho các ca không xét màu.
    fn img(px: &[u8]) -> Pixels<'_> {
        Pixels { px, w: 8, h: 8 }
    }

    struct T(Board, Vec<u8>);

    impl T {
        fn new() -> T {
            T(Board::new(W, H, 144), vec![9; 8 * 8 * 4])
        }
        fn press(&mut self, x: i32, y: i32) -> Act {
            self.0.press(x, y, &img(&self.1))
        }
        fn motion(&mut self, x: i32, y: i32) -> bool {
            self.0.motion(x, y, &img(&self.1))
        }
        fn drag(&mut self, a: (i32, i32), b: (i32, i32)) {
            self.press(a.0, a.1);
            self.motion(b.0, b.1);
            self.0.release();
        }
        /// Vùng chọn (500,400)-(900,1000).
        fn selected() -> T {
            let mut t = T::new();
            t.drag((500, 400), (900, 1000));
            t
        }
        fn click_tool(&mut self, i: usize) -> Act {
            let c = self.0.layout().unwrap().tool_cell(i);
            let a = self.press(c.l as i32 + 5, c.t as i32 + 5);
            self.0.release();
            a
        }
        fn type_at(&mut self, x: i32, y: i32, s: &str) {
            self.0.alt('t');
            self.press(x, y);
            self.0.release();
            self.0.edit.as_mut().unwrap().text = s.into();
        }
    }

    #[test]
    fn drag_selects_from_press_to_pointer() {
        let mut t = T::new();
        t.press(900, 700);
        assert!(t.motion(500, 400));
        t.0.release();
        let r = t.0.rect().unwrap();
        assert_eq!((r.l, r.t, r.width(), r.height()), (500, 400, 401, 301));
        assert!(t.0.marks().is_empty());
    }

    #[test]
    fn click_without_drag_selects_nothing() {
        let mut t = T::new();
        t.press(500, 400);
        assert!(!t.motion(502, 401));
        t.0.release();
        assert!(t.0.rect().is_none() && !t.0.ready());
    }

    #[test]
    fn a_handle_resizes_and_keeps_the_marks() {
        let mut t = T::selected();
        t.drag((600, 500), (700, 600));
        t.drag((903, 998), (1000, 1100));
        let r = t.0.rect().unwrap();
        assert_eq!((r.l, r.t, r.r, r.b), (500, 400, 1000, 1100));
        let pen = Mark::Pen {
            pts: vec![(600.0, 500.0), (700.0, 600.0)],
            color: 0xFF0000,
            w: 4.0,
        };
        assert_eq!(t.0.marks(), [pen]);
    }

    #[test]
    fn pointer_outside_stays_on_screen() {
        let mut t = T::new();
        t.press(100, 100);
        t.motion(5000, -20);
        assert_eq!(t.0.mouse, (1919, 0));
        let r = t.0.rect().unwrap();
        assert_eq!((r.t, r.r), (0, 1919));
    }

    #[test]
    fn pen_stops_at_the_edge_and_shapes_follow() {
        let mut t = T::selected();
        t.press(600, 500);
        t.motion(650, 500);
        assert!(!t.motion(300, 500));
        t.0.release();
        assert!(matches!(&t.0.marks()[0], Mark::Pen { pts, .. } if pts.len() == 2));
        t.0.alt('a');
        t.drag((600, 500), (300, 500));
        assert!(matches!(
            t.0.marks()[1],
            Mark::Shape {
                kind: Shape::Arrow,
                b: (300.0, 500.0),
                ..
            }
        ));
        t.drag((600, 500), (600, 500)); // không kéo thì không có hình
        assert_eq!(t.0.marks().len(), 2);
    }

    #[test]
    fn keys_and_cells_choose_the_tool() {
        let mut t = T::new();
        assert!(!t.0.alt('t'), "chưa có Vùng chọn");
        let mut t2 = T::selected();
        assert_eq!(t2.0.tool, toolbar::TOOL_PEN);
        for (k, tool) in [('t', 0), ('d', 1), ('a', 2), ('b', 3)] {
            assert!(t2.0.alt(k));
            assert_eq!(t2.0.tool, tool);
        }
        assert!(!t2.0.alt('x'));
        t2.click_tool(toolbar::TOOL_SHAPE);
        assert_eq!((t2.0.popup, t2.0.shape), (Popup::Shapes, Shape::Arrow));
        t2.click_tool(toolbar::TOOL_SHAPE);
        assert_eq!(t2.0.popup, Popup::None);
        let l = t2.0.layout().unwrap();
        let act = |i: usize| ((l.action_cell(i).l + 5.0) as i32, l.actions.t as i32 + 5);
        for (i, want) in [Act::Close, Act::Save, Act::Copy, Act::Copy]
            .into_iter()
            .enumerate()
        {
            let (x, y) = act(i);
            assert_eq!(t2.press(x, y), want);
        }
        t.0.release();
    }

    #[test]
    fn color_and_width_apply_to_the_next_mark() {
        let mut t = T::selected();
        t.click_tool(toolbar::TOOL_COLOR);
        let l = t.0.layout().unwrap();
        let (_, b, y) = l.slider(144).unwrap();
        t.press(b as i32, y as i32);
        assert_eq!(t.0.drag, Drag::Slider);
        t.0.release();
        let c = l.popup_cell(Popup::Colors, 144, 1).unwrap();
        t.press(c.l as i32 + 5, c.t as i32 + 5);
        t.0.release();
        assert_eq!(t.0.popup, Popup::None);
        t.drag((600, 500), (700, 500));
        assert!(matches!(
            t.0.marks()[0],
            Mark::Pen {
                color: 0x7ED321,
                w: 12.0,
                ..
            }
        ));
    }

    #[test]
    fn text_is_committed_once_and_blank_text_is_dropped() {
        let mut t = T::selected();
        t.type_at(600, 500, "Việt\nNam");
        t.0.undo(); // đang gõ: không làm gì
        assert!(t.0.edit.is_some());
        t.press(600, 700); // bấm chỗ khác: chốt và mở ô mới
        assert_eq!(t.0.edit.as_ref().unwrap().id, 2);
        t.0.release();
        t.0.alt('d'); // ô mới còn rỗng
        assert!(t.0.edit.is_none());
        assert!(matches!(t.0.marks(), [Mark::Text { text, .. }] if text == "Việt\nNam"));
        t.type_at(600, 700, "x");
        t.press(100, 100); // ngoài Vùng chọn
        assert_eq!(t.0.marks().len(), 2);
    }

    #[test]
    fn undo_removes_the_last_mark_and_frees_its_cells() {
        let mut t = T::selected();
        t.0.alt('b');
        t.drag((600, 500), (640, 500));
        let n = t.0.seen.len();
        assert!(n > 0);
        t.drag((600, 500), (600, 500)); // mọi ô đã mờ: không thêm Dấu vẽ
        assert_eq!(t.0.marks().len(), 1);
        let rev = t.0.rev;
        t.0.undo();
        assert!(t.0.marks().is_empty() && t.0.seen.is_empty() && t.0.rev > rev);
        t.0.undo();
    }

    #[test]
    fn a_new_image_recolors_the_blurred_cells() {
        let mut b = Board::new(16, 16, 144);
        let (old, new) = (vec![0u8; 16 * 16 * 4], vec![200u8; 16 * 16 * 4]);
        let pic = |px| Pixels { px, w: 16, h: 16 };
        b.press(0, 0, &pic(&old));
        b.motion(15, 15, &pic(&old));
        b.release();
        b.current = Some(Mark::Mosaic { cells: Vec::new() });
        b.mosaic_at(8, 8, &pic(&old));
        b.release();
        b.recolor(&pic(&new));
        let Mark::Mosaic { cells } = &b.marks()[0] else {
            panic!()
        };
        assert!(cells.len() == 4 && cells.iter().all(|c| c.2 == 0xC8C8C8));
    }
}
