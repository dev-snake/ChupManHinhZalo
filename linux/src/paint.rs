//! Hàm vẽ của Lớp phủ bằng Cairo và Pango, toạ độ theo px vật lý (AD-10).

use gtk4::prelude::*;
use gtk4::{cairo, gdk, graphene, gsk, pango, Snapshot};
use snapvn_core::annot::{Shape, SHAPES};
use snapvn_core::geom::{self, Rect};
use snapvn_core::icons::{self, Icon, Prim};
use snapvn_core::theme::{self, px};
use snapvn_core::toolbar::{self, Hit, Layout, Popup, RectF};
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

/// Đặt màu vẽ.
pub fn rgb(cr: &cairo::Context, color: u32, a: f32) {
    let c = |s: u32| ((color >> s) & 255) as f64 / 255.0;
    cr.set_source_rgba(c(16), c(8), c(0), a as f64);
}

fn fill(cr: &cairo::Context, b: &graphene::Rect, color: u32, a: f32) {
    rgb(cr, color, a);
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

/// Một dòng chữ. `y` là đỉnh dòng theo Segoe UI của bản Windows: đặt theo đường chân chữ để
/// phông khác vẫn nằm đúng dòng. Chữ rộng quá `max_w` thì thu nhỏ cho vừa.
struct Line<'a> {
    text: &'a str,
    size: f32,
    italic: bool,
    center: bool,
    x: f32,
    y: f32,
    max_w: f32,
    color: u32,
}

/// Khoảng từ đỉnh dòng tới chân chữ của Segoe UI, theo cỡ chữ.
const SEGOE_ASCENT: f32 = 1.079;

/// Phông giao diện của hệ thống, cỡ theo px.
pub fn font(ctx: &pango::Context, size: f32) -> pango::FontDescription {
    let mut f = ctx.font_description().unwrap_or_default();
    f.set_style(pango::Style::Normal);
    f.set_weight(pango::Weight::Normal);
    f.set_absolute_size((size * pango::SCALE as f32) as f64);
    f
}

/// Đặt một bố cục chữ với góc trên trái tại `(x, y)`, làm tròn tới px.
pub fn put_layout(cr: &cairo::Context, l: &pango::Layout, x: f32, y: f32, color: u32) {
    // gtk4-rs không kèm pangocairo: dựng nút chữ của GSK rồi vẽ nút đó lên Cairo.
    let c = |s: u32| ((color >> s) & 255) as f32 / 255.0;
    let s = Snapshot::new();
    s.append_layout(l, &gdk::RGBA::new(c(16), c(8), c(0), 1.0));
    if let Some(n) = s.to_node() {
        let _ = cr.save();
        cr.translate(x.round() as f64, y.round() as f64);
        n.draw(cr);
        let _ = cr.restore();
    }
}

fn text(cr: &cairo::Context, ctx: &pango::Context, l: &Line) {
    let layout = pango::Layout::new(ctx);
    let mut font = font(ctx, l.size);
    if l.italic {
        font.set_style(pango::Style::Italic);
    }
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
    put_layout(cr, &layout, x, y, l.color);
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
            color: 0xFFFFFF,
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
        rgb(&cr, theme::BLUE, 1.0);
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

    rgb(&cr, theme::BLUE, 1.0);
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
    rgb(&cr, 0xFFFFFF, 1.0);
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
            color: 0xFFFFFF,
        },
    );
}

/// Mọi thứ quyết định hình của hai thanh và bảng phụ (REQ-42 đến REQ-55).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bars {
    pub layout: Layout,
    pub tool: usize,
    pub shape: Shape,
    pub color: u32,
    pub width: f32,
    pub popup: Popup,
    pub hover: Option<Hit>,
    pub dpi: u32,
}

fn rect(b: &RectF) -> graphene::Rect {
    bounds(b.l, b.t, b.r, b.b)
}

/// Bóng đổ: hình chữ nhật lệch 3 px, như bản Windows.
fn shadow(cr: &cairo::Context, b: &RectF, a: f32, dpi: u32) {
    let d = px(3.0, dpi);
    fill(cr, &bounds(b.l + d, b.t + d, b.r + d, b.b + d), 0x000000, a);
}

fn dot(cr: &cairo::Context, (x, y): (f32, f32), r: f32) {
    cr.new_sub_path();
    cr.arc(x as f64, y as f64, r as f64, 0.0, 2.0 * PI);
}

/// Icon ở giữa ô `cell`; `unit` là số px của một đơn vị lưới.
fn icon(cr: &cairo::Context, i: Icon, cell: &RectF, unit: f32, color: u32) {
    let (cx, cy) = ((cell.l + cell.r) / 2.0, (cell.t + cell.b) / 2.0);
    let at = |(x, y): (f32, f32)| {
        (
            cx + (x - icons::CENTER) * unit,
            cy + (y - icons::CENTER) * unit,
        )
    };
    for p in icons::prims(i) {
        rgb(cr, color, 1.0);
        match p {
            Prim::Line(a, b, w) => {
                let (a, b) = (at(a), at(b));
                cr.set_line_width((w * unit) as f64);
                cr.move_to(a.0 as f64, a.1 as f64);
                cr.line_to(b.0 as f64, b.1 as f64);
                let _ = cr.stroke();
            }
            Prim::Ring(c, (rx, ry), w) => {
                let c = at(c);
                let _ = cr.save();
                cr.translate(c.0 as f64, c.1 as f64);
                cr.scale((rx * unit) as f64, (ry * unit) as f64);
                cr.new_sub_path();
                cr.arc(0.0, 0.0, 1.0, 0.0, 2.0 * PI);
                let _ = cr.restore();
                cr.set_line_width((w * unit) as f64);
                let _ = cr.stroke();
            }
            Prim::Dot(c, r, own) => {
                rgb(cr, own.unwrap_or(color), 1.0);
                dot(cr, at(c), r * unit);
                let _ = cr.fill();
            }
        }
    }
}

/// Hai thanh cùng bảng phụ đang mở.
pub fn bars(b: &Bars) -> Option<gsk::RenderNode> {
    let (l, dpi) = (&b.layout, b.dpi);
    let popup = l.popup_rect(b.popup, dpi);
    let m = px(4.0, dpi);
    let area = [Some(l.tools), Some(l.actions), popup]
        .into_iter()
        .flatten()
        .map(|r| bounds(r.l, r.t, r.r + m, r.b + m))
        .reduce(|a, b| a.union(&b))?;
    node(&area, |cr| {
        let unit = px(theme::ICON_SCALE, dpi);
        shadow(cr, &l.actions, 0.35, dpi);
        fill(cr, &rect(&l.tools), theme::BAR_RGB, 1.0);
        fill(cr, &rect(&l.actions), theme::BAR_RGB, 1.0);
        for i in 0..toolbar::TOOLS {
            let cell = l.tool_cell(i);
            let on = b.tool == i || b.hover == Some(Hit::Tool(i));
            if on {
                fill(cr, &rect(&cell), theme::CELL_ON_RGB, 1.0);
            }
            let dot = if b.color == theme::DEFAULT_COLOR {
                theme::DOT_RGB
            } else {
                b.color
            };
            let kind = match i {
                toolbar::TOOL_TEXT => Icon::Text,
                toolbar::TOOL_PEN => Icon::Pen,
                toolbar::TOOL_SHAPE => Icon::Shape(b.shape),
                toolbar::TOOL_MOSAIC => Icon::Mosaic,
                toolbar::TOOL_COLOR => Icon::Color(dot),
                _ => Icon::Undo,
            };
            let blue = on && i != toolbar::TOOL_COLOR;
            icon(
                cr,
                kind,
                &cell,
                unit,
                if blue { theme::BLUE } else { 0xFFFFFF },
            );
            if i == toolbar::TOOL_SHAPE || i == toolbar::TOOL_COLOR {
                rgb(cr, 0xFFFFFF, 1.0);
                for (x, y) in icons::corner_mark(cell.r, cell.b, unit) {
                    cr.line_to(x as f64, y as f64);
                }
                let _ = cr.fill();
            }
        }
        for (i, kind) in [Icon::Close, Icon::Save, Icon::Copy, Icon::Ok]
            .into_iter()
            .enumerate()
        {
            let cell = l.action_cell(i);
            let on = b.hover == Some(Hit::Action(i));
            if on {
                fill(cr, &rect(&cell), theme::CELL_ON_RGB, 1.0);
            }
            let color = match (kind, on) {
                (Icon::Ok, _) => theme::OK_RGB,
                (_, true) => theme::BLUE,
                _ => 0xFFFFFF,
            };
            icon(cr, kind, &cell, unit, color);
        }
        if let Some(p) = popup {
            shadow(cr, &p, 0.3, dpi);
            fill(cr, &rect(&p), 0xFFFFFF, 1.0);
            match b.popup {
                Popup::Shapes => shapes(cr, b, unit * 0.95),
                _ => colors(cr, b, &p),
            }
        }
    })
}

/// Dải chọn hình (REQ-53).
fn shapes(cr: &cairo::Context, b: &Bars, unit: f32) {
    for (i, s) in SHAPES.into_iter().enumerate() {
        let Some(cell) = b.layout.popup_cell(Popup::Shapes, b.dpi, i) else {
            return;
        };
        let on = s == b.shape || b.hover == Some(Hit::Shape(i));
        if on {
            fill(cr, &rect(&cell), theme::POPUP_HOVER_RGB, 1.0);
        }
        let color = if on { theme::BLUE } else { 0x000000 };
        icon(cr, Icon::Shape(s), &cell, unit, color);
    }
}

/// Dải chọn màu và thanh trượt cỡ nét (REQ-55).
fn colors(cr: &cairo::Context, b: &Bars, p: &RectF) {
    let dpi = b.dpi;
    let rad = px(theme::SWATCH_D, dpi) / 2.0;
    let put = |at: (f32, f32), r: f32, color: u32, a: f32| {
        rgb(cr, color, a);
        dot(cr, at, r);
        let _ = cr.fill();
    };
    for (i, c) in theme::SWATCHES.into_iter().enumerate() {
        let Some(cell) = b.layout.popup_cell(Popup::Colors, dpi, i) else {
            return;
        };
        let (x, y) = ((cell.l + cell.r) / 2.0, (cell.t + cell.b) / 2.0);
        put((x, y + 1.5), rad + 1.0, 0x000000, 0.3);
        put((x, y), rad, c, 1.0);
    }
    let Some((x0, x1, y)) = b.layout.slider(dpi) else {
        return;
    };
    let line = |x0: f32, x1: f32, y: f32, w: f32, color: u32| {
        rgb(cr, color, 1.0);
        cr.set_line_width(w as f64);
        cr.move_to(x0 as f64, y as f64);
        cr.line_to(x1 as f64, y as f64);
        let _ = cr.stroke();
    };
    line(p.l, p.r, p.t + b.layout.cell, 1.0, theme::DIVIDER_RGB);
    line(x0, x1, y, px(2.0, dpi), theme::SLIDER_MAX_RGB);
    put((x0, y), px(2.0, dpi), theme::SLIDER_MAX_RGB, 1.0);
    put((x1, y), rad, theme::SLIDER_MAX_RGB, 1.0);
    let thumb = (toolbar::slider_pos(x0, x1, b.width), y);
    put(thumb, px(17.0, dpi), 0xFFFFFF, 1.0);
    rgb(cr, theme::DIVIDER_RGB, 1.0);
    cr.set_line_width(px(1.5, dpi) as f64);
    dot(cr, thumb, px(17.0, dpi));
    let _ = cr.stroke();
    let r = px(b.width.max(4.0), dpi) / 2.0 + px(2.0, dpi);
    put(thumb, r, b.color, 1.0);
}

/// Tooltip của ô đang rê chuột, dưới bên phải con trỏ (REQ-49).
pub fn tooltip(
    ctx: &pango::Context,
    hit: Hit,
    (mx, my): (i32, i32),
    (sw, sh): (i32, i32),
    dpi: u32,
) -> Option<gsk::RenderNode> {
    let s = match hit {
        Hit::Tool(i) => theme::TOOL_TIPS[i],
        Hit::Action(i) => theme::ACTION_TIPS[i],
        _ => return None,
    };
    let size = px(theme::TOOLTIP_SIZE, dpi);
    let l = pango::Layout::new(ctx);
    l.set_font_description(Some(&font(ctx, size)));
    l.set_text(s);
    let (tw, th) = l.pixel_size();
    let (w, h) = (
        (tw as f32 + px(16.0, dpi)).round(),
        px(30.0, dpi).round().max(th as f32),
    );
    let x = (mx as f32 + px(12.0, dpi)).round().min(sw as f32 - w);
    let y = (my as f32 + px(20.0, dpi)).round().min(sh as f32 - h);
    let b = bounds(x, y, x + w, y + h);
    node(&b, |cr| {
        fill(cr, &b, 0xFFFFFF, 1.0);
        rgb(cr, 0xC8C8C8, 1.0);
        cr.set_line_width(1.0);
        cr.rectangle(
            x as f64 + 0.5,
            y as f64 + 0.5,
            w as f64 - 1.0,
            h as f64 - 1.0,
        );
        let _ = cr.stroke();
        put_layout(
            cr,
            &l,
            x + px(8.0, dpi),
            y + (h - th as f32) / 2.0,
            0x222222,
        );
    })
}

/// Khung của ô nhập chữ (REQ-62).
pub fn text_frame(snap: &Snapshot, l: f32, t: f32, r: f32, b: f32) {
    let area = bounds(l, t, r, b);
    let cr = snap.append_cairo(&area);
    rgb(&cr, theme::TEXT_BORDER_RGB, 1.0);
    cr.set_line_width(1.0);
    cr.rectangle(
        l as f64 + 0.5,
        t as f64 + 0.5,
        (r - l) as f64 - 1.0,
        (b - t) as f64 - 1.0,
    );
    let _ = cr.stroke();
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
