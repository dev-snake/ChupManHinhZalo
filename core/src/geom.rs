//! Hình học của Vùng chọn, không phụ thuộc nền tảng nào.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sel {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

/// Hình chữ nhật đã chuẩn hoá, tính cả hai mép.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    pub fn width(&self) -> u32 {
        (self.r - self.l + 1) as u32
    }
    pub fn height(&self) -> u32 {
        (self.b - self.t + 1) as u32
    }
    pub fn clamp(&self, w: i32, h: i32) -> Rect {
        Rect {
            l: self.l.clamp(0, w - 1),
            t: self.t.clamp(0, h - 1),
            r: self.r.clamp(0, w - 1),
            b: self.b.clamp(0, h - 1),
        }
    }
}

impl Sel {
    pub fn rect(&self) -> Rect {
        Rect {
            l: self.x0.min(self.x1),
            t: self.y0.min(self.y1),
            r: self.x0.max(self.x1),
            b: self.y0.max(self.y1),
        }
    }
}

/// Tám Tay nắm theo thứ tự: NW, N, NE, W, E, SW, S, SE.
pub fn handles(r: &Rect) -> [(i32, i32); 8] {
    let (cx, cy) = ((r.l + r.r) / 2, (r.t + r.b) / 2);
    [
        (r.l, r.t),
        (cx, r.t),
        (r.r, r.t),
        (r.l, cy),
        (r.r, cy),
        (r.l, r.b),
        (cx, r.b),
        (r.r, r.b),
    ]
}

pub fn hit_handle(r: &Rect, x: i32, y: i32, tol: i32) -> Option<usize> {
    handles(r)
        .iter()
        .position(|&(hx, hy)| (x - hx).abs() <= tol && (y - hy).abs() <= tol)
}

/// Kéo Tay nắm `h` tới (x, y).
pub fn resize(r: &Rect, h: usize, x: i32, y: i32) -> Sel {
    let (mut l, mut t, mut rr, mut b) = (r.l, r.t, r.r, r.b);
    if matches!(h, 0 | 3 | 5) {
        l = x;
    }
    if matches!(h, 2 | 4 | 7) {
        rr = x;
    }
    if matches!(h, 0..=2) {
        t = y;
    }
    if matches!(h, 5..=7) {
        b = y;
    }
    Sel {
        x0: l,
        y0: t,
        x1: rr,
        y1: b,
    }
}

/// Toạ độ góc trên trái của Kính lúp, giữ trong màn hình.
pub fn magnifier_origin(
    x: f32,
    y: f32,
    size: f32,
    offset: f32,
    label_h: f32,
    sw: f32,
    sh: f32,
) -> (f32, f32) {
    let mut mx = x + offset;
    let mut my = y - offset - size + 1.0;
    if mx + size > sw {
        mx = x - offset - size;
    }
    if my - label_h < 0.0 {
        my = y + offset + label_h;
    }
    (mx, my.min(sh - size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_normalizes_and_counts_both_edges() {
        let r = Sel {
            x0: 1650,
            y0: 1000,
            x1: 1200,
            y1: 700,
        }
        .rect();
        assert_eq!(
            r,
            Rect {
                l: 1200,
                t: 700,
                r: 1650,
                b: 1000
            }
        );
        assert_eq!((r.width(), r.height()), (451, 301));
    }

    #[test]
    fn handle_hit_and_miss() {
        let r = Rect {
            l: 100,
            t: 100,
            r: 300,
            b: 200,
        };
        assert_eq!(hit_handle(&r, 302, 199, 8), Some(7));
        assert_eq!(hit_handle(&r, 200, 100, 8), Some(1));
        assert_eq!(hit_handle(&r, 200, 150, 8), None);
    }

    #[test]
    fn resize_corner_and_edge() {
        let r = Rect {
            l: 100,
            t: 100,
            r: 300,
            b: 200,
        };
        assert_eq!(
            resize(&r, 7, 400, 250).rect(),
            Rect {
                l: 100,
                t: 100,
                r: 400,
                b: 250
            }
        );
        assert_eq!(
            resize(&r, 1, 999, 50).rect(),
            Rect {
                l: 100,
                t: 50,
                r: 300,
                b: 200
            }
        );
        assert_eq!(
            resize(&r, 3, 350, 0).rect(),
            Rect {
                l: 300,
                t: 100,
                r: 350,
                b: 200
            }
        );
    }

    #[test]
    fn magnifier_sits_above_right_and_flips_at_edges() {
        assert_eq!(
            magnifier_origin(1300.0, 800.0, 129.0, 16.0, 36.0, 2560.0, 1600.0),
            (1316.0, 656.0)
        );
        let (mx, my) = magnifier_origin(2500.0, 50.0, 129.0, 16.0, 36.0, 2560.0, 1600.0);
        assert!(mx + 129.0 <= 2500.0 && my >= 50.0);
    }

    #[test]
    fn clamp_keeps_inside_screen() {
        let r = Rect {
            l: -5,
            t: -5,
            r: 3000,
            b: 2000,
        }
        .clamp(2560, 1600);
        assert_eq!(
            r,
            Rect {
                l: 0,
                t: 0,
                r: 2559,
                b: 1599
            }
        );
    }
}
