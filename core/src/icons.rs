//! Icon vẽ lại từ quan sát (INV-2, INV-4: không dùng tài sản của Zalo), trên lưới 36 đơn vị.

use crate::annot::Shape;

#[derive(Clone, Copy, Debug, PartialEq)]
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

type P = (f32, f32);

/// Một nét của icon; toạ độ, bán kính và bề dày tính theo đơn vị lưới.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prim {
    /// Đoạn thẳng hai đầu phẳng: hai đầu và bề dày.
    Line(P, P, f32),
    /// Elip rỗng: tâm, hai bán kính và bề dày.
    Ring(P, P, f32),
    /// Chấm tròn đặc; `None` là màu của icon.
    Dot(P, f32, Option<u32>),
}

/// Tâm của lưới.
pub const CENTER: f32 = 18.0;
const W: f32 = 2.0;

fn poly(out: &mut Vec<Prim>, pts: &[P], w: f32, closed: bool) {
    out.extend(pts.windows(2).map(|s| Prim::Line(s[0], s[1], w)));
    if closed {
        out.push(Prim::Line(pts[pts.len() - 1], pts[0], w));
    }
}

pub fn prims(icon: Icon) -> Vec<Prim> {
    let mut o = Vec::new();
    match icon {
        Icon::Text => {
            let top = [(8.0, 11.0), (8.0, 7.0), (28.0, 7.0), (28.0, 11.0)];
            poly(&mut o, &top, W, false);
            poly(&mut o, &[(18.0, 7.0), (18.0, 30.0)], W, false);
            poly(&mut o, &[(13.0, 30.0), (23.0, 30.0)], W, false);
        }
        Icon::Pen => {
            let body = [
                (25.0, 6.0),
                (30.0, 11.0),
                (15.0, 26.0),
                (9.0, 28.0),
                (11.0, 22.0),
            ];
            poly(&mut o, &body, W, true);
            let wave = [(6.0, 33.0), (10.0, 31.0), (14.0, 33.0), (18.0, 31.0)];
            poly(&mut o, &wave, W * 0.8, false);
        }
        Icon::Shape(Shape::Rect) => {
            let r = [(7.0, 7.0), (29.0, 7.0), (29.0, 29.0), (7.0, 29.0)];
            poly(&mut o, &r, W, true);
        }
        Icon::Shape(Shape::Arrow) => {
            poly(&mut o, &[(8.0, 28.0), (28.0, 8.0)], W, false);
            poly(&mut o, &[(15.0, 8.0), (28.0, 8.0), (28.0, 21.0)], W, false);
        }
        Icon::Shape(Shape::Ellipse) => o.push(Prim::Ring((CENTER, CENTER), (12.0, 8.5), W)),
        Icon::Shape(Shape::Line) => poly(&mut o, &[(8.0, 28.0), (28.0, 8.0)], W, false),
        Icon::Mosaic => {
            let sizes = [0.8, 1.3, 1.8, 1.3, 0.8];
            for (i, sy) in sizes.iter().enumerate() {
                for (j, sx) in sizes.iter().enumerate() {
                    let c = (8.0 + j as f32 * 5.0, 8.0 + i as f32 * 5.0);
                    o.push(Prim::Dot(c, sx * sy * 0.75, None));
                }
            }
        }
        Icon::Color(dot) => {
            o.push(Prim::Dot((CENTER, CENTER), 11.0, None));
            o.push(Prim::Dot((CENTER, CENTER), 6.5, Some(dot)));
        }
        Icon::Undo => {
            let arc: Vec<P> = (0..=12)
                .map(|i| {
                    let a = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 12.0;
                    (20.0 + 8.0 * a.cos(), 20.0 + 8.0 * a.sin())
                })
                .collect();
            poly(&mut o, &[(9.0, 12.0), (20.0, 12.0)], W, false);
            poly(&mut o, &arc, W, false);
            poly(&mut o, &[(20.0, 28.0), (14.0, 28.0)], W, false);
            poly(&mut o, &[(14.0, 7.0), (9.0, 12.0), (14.0, 17.0)], W, false);
        }
        Icon::Close => {
            poly(&mut o, &[(9.0, 9.0), (27.0, 27.0)], W * 1.2, false);
            poly(&mut o, &[(27.0, 9.0), (9.0, 27.0)], W * 1.2, false);
        }
        Icon::Save => {
            let body = [
                (8.0, 6.0),
                (24.0, 6.0),
                (29.0, 11.0),
                (29.0, 30.0),
                (8.0, 30.0),
            ];
            poly(&mut o, &body, W, true);
            let slot = [(12.0, 6.0), (12.0, 13.0), (22.0, 13.0), (22.0, 6.0)];
            poly(&mut o, &slot, W, false);
            o.push(Prim::Ring((18.5, 22.0), (3.5, 3.5), W));
        }
        Icon::Copy => {
            let front = [(13.0, 11.0), (27.0, 11.0), (27.0, 30.0), (13.0, 30.0)];
            poly(&mut o, &front, W, true);
            poly(&mut o, &[(9.0, 25.0), (9.0, 6.0), (22.0, 6.0)], W, false);
        }
        Icon::Ok => {
            let tick = [(8.0, 19.0), (15.0, 26.0), (28.0, 12.0)];
            poly(&mut o, &tick, W * 1.5, false);
        }
    }
    o
}

/// Tam giác nhỏ ở góc dưới phải của ô có bảng phụ; `(r, b)` là góc của ô, `unit` là cỡ một đơn vị.
pub fn corner_mark(r: f32, b: f32, unit: f32) -> [P; 3] {
    let (x, y, s) = (r - 4.0 * unit, b - 4.0 * unit, 8.0 * unit);
    [(x, y), (x - s, y), (x, y - s)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_stays_inside_the_grid() {
        let all = [
            Icon::Text,
            Icon::Pen,
            Icon::Shape(Shape::Rect),
            Icon::Shape(Shape::Arrow),
            Icon::Shape(Shape::Ellipse),
            Icon::Shape(Shape::Line),
            Icon::Mosaic,
            Icon::Color(0xFF0000),
            Icon::Undo,
            Icon::Close,
            Icon::Save,
            Icon::Copy,
            Icon::Ok,
        ];
        let inside =
            |(x, y): P, m: f32| x - m >= 0.0 && x + m <= 36.0 && y - m >= 0.0 && y + m <= 36.0;
        for icon in all {
            let p = prims(icon);
            assert!(!p.is_empty(), "{icon:?}");
            assert!(p.iter().all(|p| match *p {
                Prim::Line(a, b, w) => inside(a, w / 2.0) && inside(b, w / 2.0),
                Prim::Ring(c, (rx, ry), w) => inside(c, rx.max(ry) + w / 2.0),
                Prim::Dot(c, r, _) => inside(c, r),
            }));
        }
    }
}
