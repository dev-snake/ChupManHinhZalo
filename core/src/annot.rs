//! Dấu vẽ: kiểu dữ liệu và phần tính toán dùng chung (REQ-56 đến REQ-66). Mỗi bản tự vẽ.

use crate::geom::Rect;
use std::collections::HashSet;

/// Ảnh để lấy màu khảm: xanh dương, xanh lá, đỏ, rồi một byte bỏ qua; `w * 4` byte mỗi dòng.
pub struct Pixels<'a> {
    pub px: &'a [u8],
    pub w: u32,
    pub h: u32,
}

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

/// Màu trung bình của ô khảm (gx, gy) cạnh `block` px trên ảnh đóng băng.
pub fn block_color(f: &Pixels, gx: i32, gy: i32, block: i32) -> u32 {
    let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
    for y in (gy * block).max(0)..((gy + 1) * block).min(f.h as i32) {
        for x in (gx * block).max(0)..((gx + 1) * block).min(f.w as i32) {
            let i = ((y as u32 * f.w + x as u32) * 4) as usize;
            b += f.px[i] as u32;
            g += f.px[i + 1] as u32;
            r += f.px[i + 2] as u32;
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
    f: &Pixels,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn frozen() -> Vec<u8> {
        let (w, h) = (32u32, 16u32);
        (0..w * h)
            .flat_map(|i| {
                if (i % w) < 16 {
                    [0, 0, 200, 255]
                } else {
                    [100, 50, 0, 255]
                }
            })
            .collect()
    }

    #[test]
    fn block_color_is_average_of_block() {
        let px = frozen();
        let f = Pixels {
            px: &px,
            w: 32,
            h: 16,
        };
        assert_eq!(block_color(&f, 0, 0, 8), 0xC80000);
        assert_eq!(block_color(&f, 3, 1, 8), 0x003264);
    }

    #[test]
    fn mosaic_adds_each_cell_once_and_stays_in_selection() {
        let px = frozen();
        let f = Pixels {
            px: &px,
            w: 32,
            h: 16,
        };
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
