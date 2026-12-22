//! Vẽ Dấu vẽ bằng Cairo (REQ-56 đến REQ-65, REQ-119). Lớp phủ và ảnh kết quả dùng chung (AD-10).

use crate::paint::{self, rgb};
use gtk4::{cairo, graphene, pango};
use snapvn_core::annot::{arrow_head, Mark, Shape};
use snapvn_core::theme::{self, px};
use std::f64::consts::PI;

/// Bố cục chữ của Dấu vẽ, cùng phông với ô nhập chữ.
fn layout(ctx: &pango::Context, text: &str, dpi: u32) -> pango::Layout {
    let l = pango::Layout::new(ctx);
    l.set_font_description(Some(&paint::font(ctx, px(theme::TEXT_SIZE, dpi))));
    l.set_text(text);
    l
}

/// Chiều cao của chữ, ít nhất một dòng.
pub fn text_height(ctx: &pango::Context, text: &str, dpi: u32) -> f32 {
    layout(ctx, text, dpi).pixel_size().1 as f32
}

/// Khung bao của Dấu vẽ đang kéo, để chỉ vẽ lại phần đó. `None` khi vẽ chung với các Dấu vẽ khác.
pub fn extent(m: &Mark) -> Option<graphene::Rect> {
    let (pts, w): (&[(f32, f32)], f32) = match m {
        Mark::Pen { pts, w, .. } => (pts, *w),
        Mark::Shape { a, b, w, .. } => (&[*a, *b], *w),
        _ => return None,
    };
    let pad = 12.0 + 3.0 * w; // đầu mũi tên rộng hơn nét
    let fold = |f: fn(f32, f32) -> f32, k: fn(&(f32, f32)) -> f32| pts.iter().map(k).reduce(f);
    Some(paint::bounds(
        fold(f32::min, |p| p.0)? - pad,
        fold(f32::min, |p| p.1)? - pad,
        fold(f32::max, |p| p.0)? + pad,
        fold(f32::max, |p| p.1)? + pad,
    ))
}

/// Khoảng cách từ góc ô chữ tới chữ: ngang và dọc, theo px nguyên để khớp với ô nhập chữ.
pub fn text_offset(dpi: u32) -> (i32, i32) {
    let r = |v| px(v, dpi).round() as i32;
    (r(theme::TEXT_PAD), r(theme::TEXT_DY))
}

/// Vẽ mọi Dấu vẽ: phần làm mờ trước để nằm dưới các Dấu vẽ khác (REQ-65).
pub fn draw_all<'a>(
    cr: &cairo::Context,
    ctx: &pango::Context,
    marks: impl Iterator<Item = &'a Mark> + Clone,
    dpi: u32,
) {
    let blurred = |m: &&Mark| matches!(m, Mark::Mosaic { .. });
    marks
        .clone()
        .filter(blurred)
        .for_each(|m| draw(cr, ctx, m, dpi));
    marks
        .filter(|m| !blurred(m))
        .for_each(|m| draw(cr, ctx, m, dpi));
}

fn draw(cr: &cairo::Context, ctx: &pango::Context, m: &Mark, dpi: u32) {
    match m {
        Mark::Pen { pts, color, w } => {
            pen(cr, *color, *w);
            for &(x, y) in pts {
                cr.line_to(x as f64, y as f64);
            }
            if pts.len() == 1 {
                cr.close_path(); // chấm tròn, nhờ đầu nét tròn
            }
            let _ = cr.stroke();
        }
        Mark::Shape {
            kind,
            a,
            b,
            color,
            w,
        } => {
            pen(cr, *color, *w);
            shape(cr, *kind, *a, *b, *w);
        }
        Mark::Mosaic { cells } => {
            let n = px(theme::MOSAIC_BLOCK, dpi).round() as f64;
            for &(gx, gy, c) in cells {
                rgb(cr, c, 1.0);
                cr.rectangle(gx as f64 * n, gy as f64 * n, n, n);
                let _ = cr.fill();
            }
        }
        Mark::Text { x, y, text, color } => {
            let l = layout(ctx, text, dpi);
            let (w, h) = l.pixel_size();
            let (dx, dy) = text_offset(dpi);
            rgb(cr, theme::TEXT_BG_RGB, theme::TEXT_BG_ALPHA);
            cr.rectangle(*x as f64, *y as f64, (w + 2 * dx) as f64, h as f64);
            let _ = cr.fill();
            paint::put_layout(cr, &l, x + dx as f32, y + dy as f32, *color);
        }
    }
}

fn pen(cr: &cairo::Context, color: u32, w: f32) {
    rgb(cr, color, 1.0);
    cr.set_line_width(w as f64);
    cr.set_line_cap(cairo::LineCap::Round);
    cr.set_line_join(cairo::LineJoin::Round);
    cr.new_path();
}

fn shape(cr: &cairo::Context, kind: Shape, a: (f32, f32), b: (f32, f32), w: f32) {
    let (ax, ay, bx, by) = (a.0 as f64, a.1 as f64, b.0 as f64, b.1 as f64);
    match kind {
        Shape::Rect => cr.rectangle(ax.min(bx), ay.min(by), (bx - ax).abs(), (by - ay).abs()),
        Shape::Ellipse => {
            let (rx, ry) = ((bx - ax).abs() / 2.0, (by - ay).abs() / 2.0);
            if rx > 0.0 && ry > 0.0 {
                let _ = cr.save();
                cr.translate((ax + bx) / 2.0, (ay + by) / 2.0);
                cr.scale(rx, ry);
                cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI);
                let _ = cr.restore(); // nét vẽ không bị co giãn theo elip
            } else {
                cr.move_to(ax, ay);
                cr.line_to(bx, by);
            }
        }
        Shape::Line => {
            cr.move_to(ax, ay);
            cr.line_to(bx, by);
        }
        Shape::Arrow => {
            // Thân dừng ở chân tam giác, đầu là tam giác đặc (REQ-60).
            let [tip, l, r] = arrow_head(a, b, w).map(|(x, y)| (x as f64, y as f64));
            cr.move_to(ax, ay);
            cr.line_to((l.0 + r.0) / 2.0, (l.1 + r.1) / 2.0);
            let _ = cr.stroke();
            cr.move_to(tip.0, tip.1);
            cr.line_to(l.0, l.1);
            cr.line_to(r.0, r.1);
            cr.close_path();
            let _ = cr.fill();
        }
    }
    let _ = cr.stroke();
}
