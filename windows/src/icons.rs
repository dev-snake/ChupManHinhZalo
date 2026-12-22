//! Vẽ icon của `snapvn_core::icons` bằng Direct2D.

use crate::annot::{self, Ctx};
pub use snapvn_core::icons::Icon;
use snapvn_core::icons::{self, Prim, CENTER};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_numerics::Vector2;

pub struct Frame {
    pub cx: f32,
    pub cy: f32,
    pub unit: f32,
}

impl Frame {
    fn p(&self, (x, y): (f32, f32)) -> Vector2 {
        Vector2 {
            x: self.cx + (x - CENTER) * self.unit,
            y: self.cy + (y - CENTER) * self.unit,
        }
    }
}

pub unsafe fn draw(c: &Ctx, icon: Icon, f: &Frame, rgb: u32) {
    let rt = c.rt;
    let Ok(b) = rt.CreateSolidColorBrush(&annot::color(rgb, 1.0), None) else {
        return;
    };
    let ellipse = |p, (rx, ry): (f32, f32)| D2D1_ELLIPSE {
        point: f.p(p),
        radiusX: rx * f.unit,
        radiusY: ry * f.unit,
    };
    for prim in icons::prims(icon) {
        match prim {
            Prim::Line(a, z, w) => rt.DrawLine(f.p(a), f.p(z), &b, w * f.unit, None),
            Prim::Ring(p, r, w) => rt.DrawEllipse(&ellipse(p, r), &b, w * f.unit, None),
            Prim::Dot(p, r, None) => rt.FillEllipse(&ellipse(p, (r, r)), &b),
            Prim::Dot(p, r, Some(dot)) => {
                if let Ok(d) = rt.CreateSolidColorBrush(&annot::color(dot, 1.0), None) {
                    rt.FillEllipse(&ellipse(p, (r, r)), &d);
                }
            }
        }
    }
}

/// Tam giác nhỏ ở góc dưới phải của ô có bảng phụ.
pub unsafe fn corner_mark(c: &Ctx, r: &D2D_RECT_F, unit: f32, rgb: u32) {
    let Ok(b) = c.rt.CreateSolidColorBrush(&annot::color(rgb, 1.0), None) else {
        return;
    };
    annot::fill_poly(c, &icons::corner_mark(r.right, r.bottom, unit), &b);
}
