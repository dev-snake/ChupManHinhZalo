//! Cách vẽ Dấu vẽ bằng Direct2D (REQ-56..66). Kiểu dữ liệu và phần tính nằm ở `snapvn_core::annot`.

use snapvn_core::annot::arrow_head;
pub use snapvn_core::annot::{add_mosaic, Mark, Pixels, Shape, SHAPES};
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows_numerics::Vector2;

pub fn color(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((rgb >> 16) & 255) as f32 / 255.0,
        g: ((rgb >> 8) & 255) as f32 / 255.0,
        b: (rgb & 255) as f32 / 255.0,
        a,
    }
}

fn v(p: (f32, f32)) -> Vector2 {
    Vector2 { x: p.0, y: p.1 }
}

pub struct Ctx<'a> {
    pub rt: &'a ID2D1RenderTarget,
    pub d2d: &'a ID2D1Factory,
    pub dw: &'a IDWriteFactory,
    pub text: &'a IDWriteTextFormat,
    pub block: f32,
    pub pad: f32,
}

/// Kích thước chữ đã đặt (rộng, cao) theo DirectWrite.
pub fn text_size(dw: &IDWriteFactory, fmt: &IDWriteTextFormat, text: &str) -> (f32, f32) {
    let w: Vec<u16> = text.encode_utf16().collect();
    unsafe {
        let Ok(layout) = dw.CreateTextLayout(&w, fmt, 100_000.0, 100_000.0) else {
            return (0.0, 0.0);
        };
        let mut m = DWRITE_TEXT_METRICS::default();
        let _ = layout.GetMetrics(&mut m);
        (m.widthIncludingTrailingWhitespace, m.height)
    }
}

/// Vẽ mọi Dấu vẽ: khảm trước để nằm dưới các Dấu vẽ khác.
pub unsafe fn draw_all(c: &Ctx, marks: &[&Mark]) {
    for m in marks.iter().filter(|m| matches!(m, Mark::Mosaic { .. })) {
        draw(c, m);
    }
    for m in marks.iter().filter(|m| !matches!(m, Mark::Mosaic { .. })) {
        draw(c, m);
    }
}

unsafe fn round_stroke(c: &Ctx) -> Option<ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        dashCap: D2D1_CAP_STYLE_ROUND,
        lineJoin: D2D1_LINE_JOIN_ROUND,
        miterLimit: 10.0,
        dashStyle: D2D1_DASH_STYLE_SOLID,
        dashOffset: 0.0,
    };
    c.d2d.CreateStrokeStyle(&props, None).ok()
}

pub unsafe fn draw(c: &Ctx, m: &Mark) {
    let rt = c.rt;
    match m {
        Mark::Pen { pts, color: col, w } => {
            let (Ok(brush), Some(st)) = (
                rt.CreateSolidColorBrush(&color(*col, 1.0), None),
                round_stroke(c),
            ) else {
                return;
            };
            if pts.len() == 1 {
                let e = D2D1_ELLIPSE {
                    point: v(pts[0]),
                    radiusX: w / 2.0,
                    radiusY: w / 2.0,
                };
                rt.FillEllipse(&e, &brush);
            }
            for s in pts.windows(2) {
                rt.DrawLine(v(s[0]), v(s[1]), &brush, *w, &st);
            }
        }
        Mark::Shape {
            kind,
            a,
            b,
            color: col,
            w,
        } => {
            let (Ok(brush), Some(st)) = (
                rt.CreateSolidColorBrush(&color(*col, 1.0), None),
                round_stroke(c),
            ) else {
                return;
            };
            match kind {
                Shape::Rect => {
                    let r = D2D_RECT_F {
                        left: a.0.min(b.0),
                        top: a.1.min(b.1),
                        right: a.0.max(b.0),
                        bottom: a.1.max(b.1),
                    };
                    rt.DrawRectangle(&r, &brush, *w, &st);
                }
                Shape::Ellipse => {
                    let e = D2D1_ELLIPSE {
                        point: v(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)),
                        radiusX: (b.0 - a.0).abs() / 2.0,
                        radiusY: (b.1 - a.1).abs() / 2.0,
                    };
                    rt.DrawEllipse(&e, &brush, *w, &st);
                }
                Shape::Line => rt.DrawLine(v(*a), v(*b), &brush, *w, &st),
                Shape::Arrow => draw_arrow(c, *a, *b, *w, &brush, &st),
            }
        }
        Mark::Mosaic { cells } => {
            for &(gx, gy, col) in cells {
                if let Ok(brush) = rt.CreateSolidColorBrush(&color(col, 1.0), None) {
                    let r = D2D_RECT_F {
                        left: gx as f32 * c.block,
                        top: gy as f32 * c.block,
                        right: (gx + 1) as f32 * c.block,
                        bottom: (gy + 1) as f32 * c.block,
                    };
                    rt.FillRectangle(&r, &brush);
                }
            }
        }
        Mark::Text {
            x,
            y,
            text,
            color: col,
        } => {
            let (w, h) = text_size(c.dw, c.text, text);
            let bg = D2D_RECT_F {
                left: *x,
                top: *y,
                right: x + w + c.pad * 2.0,
                bottom: y + h,
            };
            if let (Ok(bgb), Ok(fg)) = (
                rt.CreateSolidColorBrush(
                    &color(crate::theme::TEXT_BG_RGB, crate::theme::TEXT_BG_ALPHA),
                    None,
                ),
                rt.CreateSolidColorBrush(&color(*col, 1.0), None),
            ) {
                rt.FillRectangle(&bg, &bgb);
                draw_text(c, *x + c.pad, *y, text, &fg);
            }
        }
    }
}

pub unsafe fn draw_text(c: &Ctx, x: f32, y: f32, text: &str, brush: &ID2D1SolidColorBrush) {
    let w: Vec<u16> = text.encode_utf16().collect();
    let r = D2D_RECT_F {
        left: x,
        top: y + c.pad * crate::theme::TEXT_DY / crate::theme::TEXT_PAD,
        right: x + 100_000.0,
        bottom: y + 100_000.0,
    };
    c.rt.DrawText(
        &w,
        c.text,
        &r,
        brush,
        D2D1_DRAW_TEXT_OPTIONS_NONE,
        DWRITE_MEASURING_MODE_NATURAL,
    );
}

unsafe fn draw_arrow(
    c: &Ctx,
    a: (f32, f32),
    b: (f32, f32),
    w: f32,
    brush: &ID2D1SolidColorBrush,
    st: &ID2D1StrokeStyle,
) {
    let tri = arrow_head(a, b, w);
    let base = ((tri[1].0 + tri[2].0) / 2.0, (tri[1].1 + tri[2].1) / 2.0);
    c.rt.DrawLine(v(a), v(base), brush, w, st);
    fill_poly(c, &tri, brush);
}

pub unsafe fn fill_poly(c: &Ctx, pts: &[(f32, f32)], brush: &ID2D1SolidColorBrush) {
    let Ok(g) = c.d2d.CreatePathGeometry() else {
        return;
    };
    let Ok(sink) = g.Open() else { return };
    sink.BeginFigure(v(pts[0]), D2D1_FIGURE_BEGIN_FILLED);
    for p in &pts[1..] {
        sink.AddLine(v(*p));
    }
    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
    let _ = sink.Close();
    c.rt.FillGeometry(&g, brush, None);
}
