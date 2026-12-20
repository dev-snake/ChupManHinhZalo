//! Icon vẽ lại từ quan sát (INV-2, INV-4: không dùng tài sản của Zalo), trên lưới 36 đơn vị.

use crate::annot::{self, Ctx, Shape};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_numerics::Vector2;

#[derive(Clone, Copy)]
pub enum Icon {
    Text,
    Pen,
    Shape(Shape),
    Mosaic,
    Color(u32),
    Undo,
    Close,
    Save,
    Copy,
    Ok,
}

pub struct Frame {
    pub cx: f32,
    pub cy: f32,
    pub unit: f32,
}

impl Frame {
    fn p(&self, x: f32, y: f32) -> Vector2 {
        Vector2 {
            x: self.cx + (x - 18.0) * self.unit,
            y: self.cy + (y - 18.0) * self.unit,
        }
    }
}

unsafe fn poly(
    c: &Ctx,
    f: &Frame,
    pts: &[(f32, f32)],
    b: &ID2D1SolidColorBrush,
    w: f32,
    closed: bool,
) {
    for s in pts.windows(2) {
        c.rt.DrawLine(f.p(s[0].0, s[0].1), f.p(s[1].0, s[1].1), b, w, None);
    }
    if closed {
        let (a, z) = (pts[0], pts[pts.len() - 1]);
        c.rt.DrawLine(f.p(z.0, z.1), f.p(a.0, a.1), b, w, None);
    }
}

pub unsafe fn draw(c: &Ctx, icon: Icon, f: &Frame, rgb: u32) {
    let rt = c.rt;
    let Ok(b) = rt.CreateSolidColorBrush(&annot::color(rgb, 1.0), None) else {
        return;
    };
    let w = 2.0 * f.unit;
    match icon {
        Icon::Text => {
            poly(
                c,
                f,
                &[(8.0, 11.0), (8.0, 7.0), (28.0, 7.0), (28.0, 11.0)],
                &b,
                w,
                false,
            );
            poly(c, f, &[(18.0, 7.0), (18.0, 30.0)], &b, w, false);
            poly(c, f, &[(13.0, 30.0), (23.0, 30.0)], &b, w, false);
        }
        Icon::Pen => {
            poly(
                c,
                f,
                &[
                    (25.0, 6.0),
                    (30.0, 11.0),
                    (15.0, 26.0),
                    (9.0, 28.0),
                    (11.0, 22.0),
                ],
                &b,
                w,
                true,
            );
            poly(
                c,
                f,
                &[(6.0, 33.0), (10.0, 31.0), (14.0, 33.0), (18.0, 31.0)],
                &b,
                w * 0.8,
                false,
            );
        }
        Icon::Shape(Shape::Rect) => poly(
            c,
            f,
            &[(7.0, 7.0), (29.0, 7.0), (29.0, 29.0), (7.0, 29.0)],
            &b,
            w,
            true,
        ),
        Icon::Shape(Shape::Arrow) => {
            poly(c, f, &[(8.0, 28.0), (28.0, 8.0)], &b, w, false);
            poly(
                c,
                f,
                &[(15.0, 8.0), (28.0, 8.0), (28.0, 21.0)],
                &b,
                w,
                false,
            );
        }
        Icon::Shape(Shape::Ellipse) => {
            let e = D2D1_ELLIPSE {
                point: f.p(18.0, 18.0),
                radiusX: 12.0 * f.unit,
                radiusY: 8.5 * f.unit,
            };
            rt.DrawEllipse(&e, &b, w, None);
        }
        Icon::Shape(Shape::Line) => poly(c, f, &[(8.0, 28.0), (28.0, 8.0)], &b, w, false),
        Icon::Mosaic => {
            let sizes = [0.8, 1.3, 1.8, 1.3, 0.8];
            for (i, sy) in sizes.iter().enumerate() {
                for (j, sx) in sizes.iter().enumerate() {
                    let r = sx * sy * 0.75 * f.unit;
                    let e = D2D1_ELLIPSE {
                        point: f.p(8.0 + j as f32 * 5.0, 8.0 + i as f32 * 5.0),
                        radiusX: r,
                        radiusY: r,
                    };
                    rt.FillEllipse(&e, &b);
                }
            }
        }
        Icon::Color(dot) => {
            let outer = D2D1_ELLIPSE {
                point: f.p(18.0, 18.0),
                radiusX: 11.0 * f.unit,
                radiusY: 11.0 * f.unit,
            };
            rt.FillEllipse(&outer, &b);
            if let Ok(d) = rt.CreateSolidColorBrush(&annot::color(dot, 1.0), None) {
                let inner = D2D1_ELLIPSE {
                    point: f.p(18.0, 18.0),
                    radiusX: 6.5 * f.unit,
                    radiusY: 6.5 * f.unit,
                };
                rt.FillEllipse(&inner, &d);
            }
        }
        Icon::Undo => {
            let arc: Vec<(f32, f32)> = (0..=12)
                .map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 12.0;
                    (20.0 + 8.0 * a.cos(), 20.0 + 8.0 * a.sin())
                })
                .collect();
            poly(c, f, &[(9.0, 12.0), (20.0, 12.0)], &b, w, false);
            poly(c, f, &arc, &b, w, false);
            poly(c, f, &[(20.0, 28.0), (14.0, 28.0)], &b, w, false);
            poly(
                c,
                f,
                &[(14.0, 7.0), (9.0, 12.0), (14.0, 17.0)],
                &b,
                w,
                false,
            );
        }
        Icon::Close => {
            poly(c, f, &[(9.0, 9.0), (27.0, 27.0)], &b, w * 1.2, false);
            poly(c, f, &[(27.0, 9.0), (9.0, 27.0)], &b, w * 1.2, false);
        }
        Icon::Save => {
            poly(
                c,
                f,
                &[
                    (8.0, 6.0),
                    (24.0, 6.0),
                    (29.0, 11.0),
                    (29.0, 30.0),
                    (8.0, 30.0),
                ],
                &b,
                w,
                true,
            );
            poly(
                c,
                f,
                &[(12.0, 6.0), (12.0, 13.0), (22.0, 13.0), (22.0, 6.0)],
                &b,
                w,
                false,
            );
            let e = D2D1_ELLIPSE {
                point: f.p(18.5, 22.0),
                radiusX: 3.5 * f.unit,
                radiusY: 3.5 * f.unit,
            };
            rt.DrawEllipse(&e, &b, w, None);
        }
        Icon::Copy => {
            poly(
                c,
                f,
                &[(13.0, 11.0), (27.0, 11.0), (27.0, 30.0), (13.0, 30.0)],
                &b,
                w,
                true,
            );
            poly(c, f, &[(9.0, 25.0), (9.0, 6.0), (22.0, 6.0)], &b, w, false);
        }
        Icon::Ok => poly(
            c,
            f,
            &[(8.0, 19.0), (15.0, 26.0), (28.0, 12.0)],
            &b,
            w * 1.5,
            false,
        ),
    }
}

/// Tam giác nhỏ ở góc dưới phải của ô có bảng phụ.
pub unsafe fn corner_mark(c: &Ctx, r: &D2D_RECT_F, unit: f32, rgb: u32) {
    let Ok(b) = c.rt.CreateSolidColorBrush(&annot::color(rgb, 1.0), None) else {
        return;
    };
    let (x, y, s) = (r.right - 4.0 * unit, r.bottom - 4.0 * unit, 8.0 * unit);
    annot::fill_poly(c, &[(x, y), (x - s, y), (x, y - s)], &b);
}
