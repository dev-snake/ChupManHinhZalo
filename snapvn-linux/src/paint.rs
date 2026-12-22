//! Hàm vẽ của Lớp phủ bằng Cairo và Pango, toạ độ theo px vật lý (AD-10).

use gtk4::prelude::*;
use gtk4::{cairo, gdk, graphene, gsk, pango, Snapshot};
use snapvn_core::geom::{self, Rect};
use snapvn_core::theme::{self, px};
use std::f64::consts::PI;

pub fn bounds(l: f32, t: f32, r: f32, b: f32) -> graphene::Rect {
    graphene::Rect::new(l, t, r - l, b - t)
}

/// Dựng một nút vẽ dùng lại được qua nhiều khung hình.
pub fn node(b: &graphene::Rect, f: impl FnOnce(&cairo::Context)) -> Option<gsk::RenderNode> {
    let s = Snapshot::new();
    f(&s.append_cairo(b));
    s.to_node()
}

pub fn image_node(img: &cairo::ImageSurface) -> Option<gsk::RenderNode> {
    let b = bounds(0.0, 0.0, img.width() as f32, img.height() as f32);
    node(&b, |cr| {
        let _ = cr.set_source_surface(img, 0.0, 0.0);
        cr.source().set_filter(cairo::Filter::Nearest);
        let _ = cr.paint();
    })
}

fn source(cr: &cairo::Context, rgb: u32, a: f32) {
    let c = |s: u32| ((rgb >> s) & 255) as f64 / 255.0;
    cr.set_source_rgba(c(16), c(8), c(0), a as f64);
}

fn fill(cr: &cairo::Context, b: &graphene::Rect, rgb: u32, a: f32) {
    source(cr, rgb, a);
    cr.rectangle(
        b.x() as f64,
        b.y() as f64,
        b.width() as f64,
        b.height() as f64,
    );
    let _ = cr.fill();
}

/// Phủ lớp xám: mỗi kênh ra = 0,5 x vào + 26 (REQ-26). Tính trên byte để đúng từng điểm ảnh.
pub fn dim(bgrx: &[u8]) -> Vec<u8> {
    bgrx.iter().map(|&v| (v >> 1) + 26).collect()
}

/// Một dòng chữ trắng. `y` là đỉnh dòng theo Segoe UI của bản Windows: đặt theo đường chân chữ để
/// phông khác vẫn nằm đúng dòng. Chữ rộng quá `max_w` thì thu nhỏ cho vừa.
struct Line<'a> {
    text: &'a str,
    size: f32,
    italic: bool,
    center: bool,
    x: f32,
    y: f32,
    max_w: f32,
}

/// Khoảng từ đỉnh dòng tới chân chữ của Segoe UI, theo cỡ chữ.
const SEGOE_ASCENT: f32 = 1.079;

fn text(cr: &cairo::Context, ctx: &pango::Context, l: &Line) {
    let layout = pango::Layout::new(ctx);
    let mut font = ctx.font_description().unwrap_or_default();
    font.set_style(if l.italic {
        pango::Style::Italic
    } else {
        pango::Style::Normal
    });
    font.set_weight(pango::Weight::Normal);
    font.set_absolute_size((l.size * pango::SCALE as f32) as f64);
    layout.set_font_description(Some(&font));
    layout.set_text(l.text);
    let mut w = layout.pixel_size().0 as f32;
    if w > l.max_w {
        font.set_absolute_size((l.size * l.max_w / w * 0.995 * pango::SCALE as f32) as f64);
        layout.set_font_description(Some(&font));
        w = layout.pixel_size().0 as f32;
    }
    let x = if l.center {
        l.x + (l.max_w - w) / 2.0
    } else {
        l.x
    };
    let y = l.y + l.size * SEGOE_ASCENT - layout.baseline() as f32 / pango::SCALE as f32;
    // gtk4-rs không kèm pangocairo: dựng nút chữ của GSK rồi vẽ nút đó lên Cairo.
    let s = Snapshot::new();
    s.append_layout(&layout, &gdk::RGBA::WHITE);
    if let Some(n) = s.to_node() {
        let _ = cr.save();
        cr.translate(x.round() as f64, y.round() as f64);
        n.draw(cr);
        let _ = cr.restore();
    }
}

/// Hộp gợi ý ở giữa mép trên (REQ-28 đến REQ-30).
pub fn hint(ctx: &pango::Context, sw: f32, dpi: u32, tip: &str) -> Option<gsk::RenderNode> {
    let (w, h) = (
        px(theme::HINT_W, dpi).round(),
        px(theme::HINT_H, dpi).round(),
    );
    let (l, t) = (((sw - w) / 2.0).round(), px(theme::HINT_TOP, dpi).round());
    let b = bounds(l, t, l + w, t + h);
    node(&b, |cr| {
        fill(cr, &b, theme::HINT_RGB, theme::HINT_ALPHA);
        let pad = px(theme::HINT_PAD_X, dpi);
        let mut line = Line {
            text: "",
            size: px(theme::HINT_LINE_SIZE, dpi),
            italic: false,
            center: false,
            x: l + pad,
            y: t + px(23.0, dpi),
            max_w: w - 2.0 * pad,
        };
        for s in theme::HINT_LINES {
            line.text = s;
            text(cr, ctx, &line);
            line.y += px(40.0, dpi);
        }
        line.y += px(7.0, dpi);
        line.text = tip;
        line.size = px(theme::HINT_TIP_SIZE, dpi);
        line.italic = true;
        text(cr, ctx, &line);
        line.y += px(56.0, dpi);
        line.text = theme::HINT_ESC;
        line.size = px(theme::HINT_ESC_SIZE, dpi);
        line.italic = false;
        line.center = true;
        text(cr, ctx, &line);
    })
}

/// Viền nét đứt và tám Tay nắm (REQ-35, REQ-36). Mỗi cạnh là một nút riêng để vùng vẽ lại nhỏ.
pub fn frame(snap: &Snapshot, r: &Rect, dpi: u32) {
    let rad = px(theme::HANDLE_D, dpi) / 2.0;
    let m = rad.max(px(theme::BORDER_W, dpi)).ceil() + 1.0;
    let (l, t, rr, b) = (r.l as f32, r.t as f32, r.r as f32, r.b as f32);
    let sides = [
        bounds(l - m, t - m, rr + m, t + m),
        bounds(l - m, b - m, rr + m, b + m),
        bounds(l - m, t + m, l + m, b - m),
        bounds(rr - m, t + m, rr + m, b - m),
    ];
    for side in sides {
        if side.height() <= 0.0 || side.width() <= 0.0 {
            continue;
        }
        let cr = snap.append_cairo(&side);
        source(&cr, theme::BLUE, 1.0);
        cr.set_line_width(px(theme::BORDER_W, dpi) as f64);
        let dash = [theme::DASH_ON, theme::DASH_OFF].map(|v| px(v, dpi) as f64);
        cr.set_dash(&dash, px(theme::BORDER_W, dpi) as f64 / 2.0);
        cr.rectangle(l as f64, t as f64, (rr - l) as f64, (b - t) as f64);
        let _ = cr.stroke();
        for (x, y) in geom::handles(r) {
            cr.new_sub_path();
            cr.arc(x as f64, y as f64, rad as f64, 0.0, 2.0 * PI);
            let _ = cr.fill();
        }
    }
}

/// Kính lúp và nhãn toạ độ (REQ-37, REQ-38).
pub fn magnifier(
    snap: &Snapshot,
    ctx: &pango::Context,
    img: &cairo::ImageSurface,
    (mx, my): (i32, i32),
    dpi: u32,
) {
    let size = px(theme::MAG_SIZE, dpi).round();
    let (lw, lh) = (
        px(theme::MAG_LABEL_W, dpi).round(),
        px(theme::MAG_LABEL_H, dpi).round(),
    );
    let (ox, oy) = geom::magnifier_origin(
        mx as f32,
        my as f32,
        size,
        px(theme::MAG_OFFSET, dpi).round(),
        lh,
        img.width() as f32,
        img.height() as f32,
    );
    let cr = snap.append_cairo(&bounds(ox, oy - lh, ox + lw.max(size), oy + size));

    let zoom = theme::MAG_ZOOM as f64;
    let (x, y, s) = (ox as f64, oy as f64, size as f64);
    let _ = cr.save();
    cr.rectangle(x, y, s, s);
    cr.clip();
    cr.translate(x + s / 2.0, y + s / 2.0);
    cr.scale(zoom, zoom);
    let _ = cr.set_source_surface(img, -mx as f64, -my as f64);
    cr.source().set_filter(cairo::Filter::Nearest);
    let _ = cr.paint();
    let _ = cr.restore();

    source(&cr, theme::BLUE, 1.0);
    cr.set_line_width(1.0);
    cr.rectangle(x + 0.5, y + 0.5, s - 1.0, s - 1.0);
    let (cx, cy) = (x + s / 2.0, y + s / 2.0);
    cr.move_to(cx, y);
    cr.line_to(cx, y + s);
    cr.move_to(x, cy);
    cr.line_to(x + s, cy);
    let _ = cr.stroke();

    fill(
        &cr,
        &bounds(ox, oy - lh, ox + lw.max(size), oy),
        theme::MAG_LABEL_RGB,
        1.0,
    );
    let (ix, iy) = (
        (ox + px(14.0, dpi)) as f64,
        (oy - lh / 2.0 - px(1.0, dpi)) as f64,
    );
    let ir = px(7.0, dpi) as f64;
    source(&cr, 0xFFFFFF, 1.0);
    cr.set_line_width(px(2.0, dpi) as f64);
    cr.arc(ix, iy, ir, 0.0, 2.0 * PI);
    let _ = cr.stroke();
    cr.move_to(ix + ir * 0.7, iy + ir * 0.7);
    cr.line_to(ix + ir * 1.4, iy + ir * 1.4);
    let _ = cr.stroke();
    cr.set_line_width(px(1.5, dpi) as f64);
    cr.move_to(ix - ir / 2.0, iy);
    cr.line_to(ix + ir / 2.0, iy);
    cr.move_to(ix, iy - ir / 2.0);
    cr.line_to(ix, iy + ir / 2.0);
    let _ = cr.stroke();
    let fs = px(theme::MAG_LABEL_SIZE, dpi);
    text(
        &cr,
        ctx,
        &Line {
            text: &format!("({mx},{my})"),
            size: fs,
            italic: false,
            center: false,
            x: ox + px(30.0, dpi),
            y: oy - lh + (lh - fs * 1.33) / 2.0, // dòng Segoe UI cao 1,33 lần cỡ chữ
            max_w: lw.max(size) - px(32.0, dpi),
        },
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn dim_matches_the_measured_formula() {
        for v in 0..=255u8 {
            let out = super::dim(&[v])[0] as f32;
            assert!((out - (0.5 * v as f32 + 26.0)).abs() <= 1.0);
        }
    }
}
