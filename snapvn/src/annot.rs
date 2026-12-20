//! Dấu vẽ: bút, hình, khảm, chữ (REQ-56..66) và cách vẽ chúng bằng Direct2D.

use crate::capture::Frozen;
use crate::geom::Rect;
use std::collections::HashSet;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows_numerics::Vector2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Rect,
    Arrow,
    Ellipse,
    Line,
}

pub const SHAPES: [Shape; 4] = [Shape::Rect, Shape::Arrow, Shape::Ellipse, Shape::Line];

#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    Pen {
        pts: Vec<(f32, f32)>,
        color: u32,
        w: f32,
    },
    Shape {
        kind: Shape,
        a: (f32, f32),
        b: (f32, f32),
        color: u32,
        w: f32,
    },
    Mosaic {
        cells: Vec<(i32, i32, u32)>,
    },
    Text {
        x: f32,
        y: f32,
        text: String,
        color: u32,
    },
}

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

/// Màu trung bình của ô khảm (gx, gy) cạnh `block` px trên ảnh đóng băng.
pub fn block_color(f: &Frozen, gx: i32, gy: i32, block: i32) -> u32 {
    let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
    for y in (gy * block).max(0)..((gy + 1) * block).min(f.h as i32) {
        for x in (gx * block).max(0)..((gx + 1) * block).min(f.w as i32) {
            let i = ((y as u32 * f.w + x as u32) * 4) as usize;
            b += f.bgra[i] as u32;
            g += f.bgra[i + 1] as u32;
            r += f.bgra[i + 2] as u32;
            n += 1;
        }
    }
    if n == 0 {
        return 0;
    }
    ((r / n) << 16) | ((g / n) << 8) | (b / n)
}

/// Thêm các ô khảm quanh (x, y), chỉ trong Vùng chọn, mỗi ô một lần (REQ-65).
#[allow(clippy::too_many_arguments)]
pub fn add_mosaic(
    f: &Frozen,
    cells: &mut Vec<(i32, i32, u32)>,
    seen: &mut HashSet<(i32, i32)>,
    x: f32,
    y: f32,
    block: i32,
    radius: i32,
    clip: &Rect,
) {
    let (cx, cy) = ((x as i32).div_euclid(block), (y as i32).div_euclid(block));
    for gy in cy - radius..=cy + radius {
        for gx in cx - radius..=cx + radius {
            let inside = gx * block + block > clip.l
                && gx * block <= clip.r
                && gy * block + block > clip.t
                && gy * block <= clip.b;
            if inside && seen.insert((gx, gy)) {
                cells.push((gx, gy, block_color(f, gx, gy, block)));
            }
        }
    }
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

/// Mũi tên: thân dừng trước đầu, đầu là tam giác đặc (REQ-60).
pub fn arrow_head(a: (f32, f32), b: (f32, f32), w: f32) -> [(f32, f32); 3] {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(1e-3);
    let (ux, uy) = (dx / len, dy / len);
    let head = (12.0 + w * 3.0).min(len);
    let half = head * 0.45;
    let base = (b.0 - ux * head, b.1 - uy * head);
    [
        b,
        (base.0 - uy * half, base.1 + ux * half),
        (base.0 + uy * half, base.1 - ux * half),
    ]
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

#[cfg(test)]
mod tests {
    use super::*;

    fn frozen() -> Frozen {
        let (w, h) = (32u32, 16u32);
        let bgra = (0..w * h)
            .flat_map(|i| {
                if (i % w) < 16 {
                    [0, 0, 200, 255]
                } else {
                    [100, 50, 0, 255]
                }
            })
            .collect();
        Frozen { bgra, w, h }
    }

    #[test]
    fn block_color_is_average_of_block() {
        let f = frozen();
        assert_eq!(block_color(&f, 0, 0, 8), 0xC80000);
        assert_eq!(block_color(&f, 3, 1, 8), 0x003264);
    }

    #[test]
    fn mosaic_adds_each_cell_once_and_stays_in_selection() {
        let f = frozen();
        let clip = Rect {
            l: 0,
            t: 0,
            r: 15,
            b: 15,
        };
        let (mut cells, mut seen) = (Vec::new(), HashSet::new());
        add_mosaic(&f, &mut cells, &mut seen, 4.0, 4.0, 8, 2, &clip);
        add_mosaic(&f, &mut cells, &mut seen, 5.0, 5.0, 8, 2, &clip);
        assert_eq!(
            cells.len(),
            4,
            "only the 2x2 cells inside the 16x16 selection"
        );
        assert!(cells
            .iter()
            .all(|&(gx, gy, _)| (0..2).contains(&gx) && (0..2).contains(&gy)));
    }

    #[test]
    fn arrow_head_points_at_end() {
        let t = arrow_head((0.0, 0.0), (100.0, 0.0), 4.0);
        assert_eq!(t[0], (100.0, 0.0));
        assert!((t[1].0 - 76.0).abs() < 1e-3 && (t[1].1 + t[2].1).abs() < 1e-3);
    }
}
