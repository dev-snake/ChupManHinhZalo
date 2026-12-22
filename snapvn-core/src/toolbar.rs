//! Bố cục Bảng công cụ, Thanh hành động và bảng phụ (REQ-42..55), và icon vẽ tay.

use crate::geom::Rect;
use crate::theme::{self, px};

pub const TOOL_TEXT: usize = 0;
pub const TOOL_PEN: usize = 1;
pub const TOOL_SHAPE: usize = 2;
pub const TOOL_MOSAIC: usize = 3;
pub const TOOL_COLOR: usize = 4;
pub const TOOL_UNDO: usize = 5;
pub const TOOLS: usize = 6;

pub const ACT_CLOSE: usize = 0;
pub const ACT_SAVE: usize = 1;
pub const ACT_COPY: usize = 2;
pub const ACT_OK: usize = 3;
pub const ACTIONS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RectF {
    pub l: f32,
    pub t: f32,
    pub r: f32,
    pub b: f32,
}

impl RectF {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.l && x < self.r && y >= self.t && y < self.b
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Popup {
    None,
    Shapes,
    Colors,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Tool(usize),
    Action(usize),
    Shape(usize),
    Swatch(usize),
    Slider(f32),
    Popup,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub cell: f32,
    pub tools: RectF,
    pub actions: RectF,
    pub flipped: bool,
}

/// Bố cục khớp `obs-r2/12`: Bảng công cụ cách mép phải Vùng chọn 6 px, đáy bằng đáy Vùng chọn;
/// Thanh hành động cách đáy 6 px, mép phải bằng mép phải Vùng chọn.
pub fn layout(r: &Rect, dpi: u32, sw: f32, sh: f32) -> Layout {
    let cell = px(theme::CELL, dpi);
    let gap = px(theme::BAR_GAP, dpi);
    let (rr, rb, rl) = (r.r as f32, r.b as f32, r.l as f32);
    let flipped = rr + gap + cell > sw;
    let tx = if flipped {
        (rl - gap - cell).max(0.0)
    } else {
        rr + gap
    };
    let th = cell * TOOLS as f32;
    let ty = (rb - th).max(0.0);
    let tools = RectF {
        l: tx,
        t: ty,
        r: tx + cell,
        b: ty + th,
    };
    let aw = cell * ACTIONS as f32;
    let ax = (rr - aw).max(0.0);
    let ay = (rb + gap).min(sh - cell);
    let actions = RectF {
        l: ax,
        t: ay,
        r: ax + aw,
        b: ay + cell,
    };
    Layout {
        cell,
        tools,
        actions,
        flipped,
    }
}

impl Layout {
    pub fn tool_cell(&self, i: usize) -> RectF {
        let t = self.tools.t + self.cell * i as f32;
        RectF {
            l: self.tools.l,
            t,
            r: self.tools.r,
            b: t + self.cell,
        }
    }

    pub fn action_cell(&self, i: usize) -> RectF {
        let l = self.actions.l + self.cell * i as f32;
        RectF {
            l,
            t: self.actions.t,
            r: l + self.cell,
            b: self.actions.b,
        }
    }

    pub fn popup_rect(&self, popup: Popup, dpi: u32) -> Option<RectF> {
        let (anchor, rows) = match popup {
            Popup::None => return None,
            Popup::Shapes => (self.tool_cell(TOOL_SHAPE), 1.0),
            Popup::Colors => (self.tool_cell(TOOL_COLOR), 2.0),
        };
        let w = self.cell * 4.0;
        let gap = px(theme::POPUP_GAP, dpi);
        let l = if self.flipped {
            anchor.l - gap - w
        } else {
            anchor.r + gap
        };
        Some(RectF {
            l,
            t: anchor.t,
            r: l + w,
            b: anchor.t + self.cell * rows,
        })
    }

    pub fn popup_cell(&self, popup: Popup, dpi: u32, i: usize) -> Option<RectF> {
        let p = self.popup_rect(popup, dpi)?;
        let l = p.l + self.cell * i as f32;
        Some(RectF {
            l,
            t: p.t,
            r: l + self.cell,
            b: p.t + self.cell,
        })
    }

    /// Thanh trượt cỡ nét ở hàng dưới của bảng phụ màu: trả về (x đầu, x cuối, y).
    pub fn slider(&self, dpi: u32) -> Option<(f32, f32, f32)> {
        let p = self.popup_rect(Popup::Colors, dpi)?;
        let y = p.t + self.cell * 1.5;
        Some((p.l + self.cell * 0.5, p.r - self.cell * 0.5, y))
    }

    pub fn hit(&self, popup: Popup, dpi: u32, x: f32, y: f32) -> Option<Hit> {
        if let Some(p) = self.popup_rect(popup, dpi).filter(|p| p.contains(x, y)) {
            let i = (((x - p.l) / self.cell) as usize).min(3);
            return Some(match popup {
                Popup::Shapes => Hit::Shape(i),
                Popup::Colors if y < p.t + self.cell => Hit::Swatch(i),
                Popup::Colors => self
                    .slider(dpi)
                    .map(|(a, b, _)| Hit::Slider(slider_value(a, b, x)))
                    .unwrap_or(Hit::Popup),
                Popup::None => Hit::Popup,
            });
        }
        if self.tools.contains(x, y) {
            return Some(Hit::Tool(
                (((y - self.tools.t) / self.cell) as usize).min(TOOLS - 1),
            ));
        }
        if self.actions.contains(x, y) {
            return Some(Hit::Action(
                (((x - self.actions.l) / self.cell) as usize).min(ACTIONS - 1),
            ));
        }
        None
    }
}

/// Đổi toạ độ x trên thanh trượt thành độ dày nét ở 150%.
pub fn slider_value(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    (theme::WIDTH_MIN + t * (theme::WIDTH_MAX - theme::WIDTH_MIN)).round()
}

pub fn slider_pos(a: f32, b: f32, w: f32) -> f32 {
    a + (b - a) * (w - theme::WIDTH_MIN) / (theme::WIDTH_MAX - theme::WIDTH_MIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sel() -> Rect {
        Rect {
            l: 1200,
            t: 700,
            r: 1500,
            b: 900,
        }
    }

    #[test]
    fn layout_matches_zalo_offsets() {
        let l = layout(&sel(), 144, 2560.0, 1600.0);
        assert_eq!((l.tools.l, l.tools.r, l.tools.b), (1506.0, 1574.0, 900.0));
        assert_eq!(l.tools.t, 900.0 - 6.0 * 68.0);
        assert_eq!(
            (l.actions.l, l.actions.r, l.actions.t, l.actions.b),
            (1500.0 - 272.0, 1500.0, 906.0, 974.0)
        );
        assert!(!l.flipped);
        let p = l.popup_rect(Popup::Shapes, 144).unwrap();
        assert_eq!(
            (p.l, p.t, p.r - p.l, p.b - p.t),
            (1580.0, l.tool_cell(TOOL_SHAPE).t, 272.0, 68.0)
        );
        assert_eq!(
            l.popup_rect(Popup::Colors, 144).unwrap().b - l.tool_cell(TOOL_COLOR).t,
            136.0
        );
    }

    #[test]
    fn flips_left_at_right_edge_and_stays_on_screen() {
        let r = Rect {
            l: 2000,
            t: 1300,
            r: 2550,
            b: 1590,
        };
        let l = layout(&r, 144, 2560.0, 1600.0);
        assert!(l.flipped);
        assert_eq!(l.tools.r, 2000.0 - 6.0);
        assert!(l.actions.b <= 1600.0);
        assert!(l.popup_rect(Popup::Shapes, 144).unwrap().r <= l.tools.l);
    }

    #[test]
    fn hit_test_cells_and_popups() {
        let l = layout(&sel(), 144, 2560.0, 1600.0);
        assert_eq!(
            l.hit(Popup::None, 144, 1540.0, 900.0 - 10.0),
            Some(Hit::Tool(TOOL_UNDO))
        );
        assert_eq!(
            l.hit(Popup::None, 144, 1490.0, 940.0),
            Some(Hit::Action(ACT_OK))
        );
        assert_eq!(l.hit(Popup::None, 144, 1000.0, 940.0), None);
        let c = l.popup_cell(Popup::Shapes, 144, 1).unwrap();
        assert_eq!(
            l.hit(Popup::Shapes, 144, c.l + 5.0, c.t + 5.0),
            Some(Hit::Shape(1))
        );
        let (a, b, y) = l.slider(144).unwrap();
        assert_eq!(
            l.hit(Popup::Colors, 144, b + 30.0, y),
            Some(Hit::Slider(theme::WIDTH_MAX))
        );
        assert_eq!(
            l.hit(Popup::Colors, 144, a, y),
            Some(Hit::Slider(theme::WIDTH_MIN))
        );
    }

    #[test]
    fn slider_roundtrip() {
        let x = slider_pos(100.0, 300.0, 4.0);
        assert_eq!(slider_value(100.0, 300.0, x), 4.0);
    }
}
