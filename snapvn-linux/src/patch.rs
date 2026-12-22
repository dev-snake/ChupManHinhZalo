//! Vá biểu tượng chia sẻ màn hình bằng ảnh sạch gần nhất (AD-14). Chỉ có hàm thuần.

use crate::capture::Frozen;
use snapvn_core::geom::Rect;

/// Chiều cao dải so ở đỉnh màn hình, px logic.
const BAND: f64 = 32.0;
/// Phần bề rộng bên trái không so, để đồng hồ ở giữa nằm ngoài vùng vá.
const FROM_X: f64 = 0.6;
/// Tỷ lệ điểm giống `dirty` để coi là ảnh dính biểu tượng.
const MATCH: f64 = 0.8;

/// Vùng `r` ở lần chụp nguội gần nhất: `clean` không có biểu tượng chia sẻ, `dirty` thì có.
pub struct Baseline {
    r: Rect,
    clean: Vec<u8>,
    dirty: Vec<u8>,
    w: u32,
    h: u32,
    scale: f64,
}

fn rows(f: &Frozen) -> usize {
    ((BAND * f.scale).round() as usize).min(f.h as usize)
}

/// Dải đỉnh của một khung hình, đủ để so sau khi khung đã giao cho Lớp phủ.
pub fn band(f: &Frozen) -> Vec<u8> {
    f.bgrx[..rows(f) * f.w as usize * 4].to_vec()
}

/// Khung bao các điểm khác nhau giữa hai dải, bỏ byte thứ tư.
fn diff(a: &[u8], b: &[u8], w: usize) -> Option<Rect> {
    let from = (w as f64 * FROM_X) as usize;
    let mut r: Option<Rect> = None;
    for (y, (ra, rb)) in a.chunks_exact(w * 4).zip(b.chunks_exact(w * 4)).enumerate() {
        for x in from..w {
            if ra[x * 4..x * 4 + 3] != rb[x * 4..x * 4 + 3] {
                let (x, y) = (x as i32, y as i32);
                let q = r.get_or_insert(Rect {
                    l: x,
                    t: y,
                    r: x,
                    b: y,
                });
                q.l = q.l.min(x);
                q.r = q.r.max(x);
                q.b = y;
            }
        }
    }
    r
}

fn row(r: &Rect, y: i32, w: usize) -> std::ops::Range<usize> {
    let start = (y as usize * w + r.l as usize) * 4;
    start..start + r.width() as usize * 4
}

fn cut(px: &[u8], r: &Rect, w: usize) -> Vec<u8> {
    (r.t..=r.b)
        .flat_map(|y| px[row(r, y, w)].iter().copied())
        .collect()
}

impl Baseline {
    /// Học từ một lần chụp nguội; `None` khi hai ảnh giống nhau (giữ `Baseline` cũ).
    pub fn learn(clean: &Frozen, fast_band: &[u8]) -> Option<Baseline> {
        let w = clean.w as usize;
        let top = &clean.bgrx[..rows(clean) * w * 4];
        if fast_band.len() != top.len() {
            return None;
        }
        let r = diff(top, fast_band, w)?;
        Some(Baseline {
            clean: cut(top, &r, w),
            dirty: cut(fast_band, &r, w),
            r,
            w: clean.w,
            h: clean.h,
            scale: clean.scale,
        })
    }

    pub fn fits(&self, f: &Frozen) -> bool {
        (self.w, self.h, self.scale) == (f.w, f.h, f.scale)
    }

    /// Cỡ ảnh và tỷ lệ của màn hình lúc học.
    pub fn screen(&self) -> ((u32, u32), f64) {
        ((self.w, self.h), self.scale)
    }

    #[cfg_attr(not(feature = "timing"), allow(dead_code))]
    pub fn area(&self) -> Rect {
        self.r
    }

    /// Phần điểm trong `r` giống `dirty`; đủ mốc thì chép `clean` đè lên.
    pub fn apply(&self, f: &mut Frozen) -> (f64, bool) {
        let w = f.w as usize;
        let now = cut(&f.bgrx, &self.r, w);
        let same = now
            .chunks_exact(4)
            .zip(self.dirty.chunks_exact(4))
            .filter(|(a, b)| a[..3] == b[..3])
            .count();
        let ratio = same as f64 / (now.len() / 4) as f64;
        if ratio < MATCH {
            return (ratio, false);
        }
        let n = self.r.width() as usize * 4;
        for (y, src) in (self.r.t..=self.r.b).zip(self.clean.chunks_exact(n)) {
            f.bgrx[row(&self.r, y, w)].copy_from_slice(src);
        }
        (ratio, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(icon: bool) -> Frozen {
        let (w, h) = (100u32, 60u32);
        let mut bgrx: Vec<u8> = (0..w * h)
            .flat_map(|i| [(i % 251) as u8, 7, 9, 0])
            .collect();
        if icon {
            for y in 4..20 {
                for x in 70..90 {
                    let i = (y * 100 + x) * 4;
                    bgrx[i..i + 3].copy_from_slice(&[0, 120, 255]);
                }
            }
        }
        Frozen {
            bgrx,
            w,
            h,
            scale: 1.0,
        }
    }

    #[test]
    fn cold_shot_learns_the_icon_and_hot_shot_is_restored() {
        let (clean, dirty) = (shot(false), shot(true));
        let b = Baseline::learn(&clean, &band(&dirty)).unwrap();
        assert_eq!((b.r.l, b.r.t, b.r.r, b.r.b), (70, 4, 89, 19));
        let mut hot = shot(true);
        assert_eq!(b.apply(&mut hot), (1.0, true));
        assert_eq!(hot.bgrx, clean.bgrx);
    }

    #[test]
    fn clean_or_unrelated_picture_is_left_alone() {
        let b = Baseline::learn(&shot(false), &band(&shot(true))).unwrap();
        let mut again = shot(false);
        assert!(!b.apply(&mut again).1);
        let mut video = shot(false);
        video.bgrx.fill(0);
        assert!(!b.apply(&mut video).1);
        assert!(video.bgrx.iter().all(|&v| v == 0));
    }

    #[test]
    fn equal_bands_teach_nothing_and_the_clock_is_ignored() {
        assert!(Baseline::learn(&shot(false), &band(&shot(false))).is_none());
        let mut clock = shot(false);
        clock.bgrx[(5 * 100 + 50) * 4] ^= 255;
        assert!(Baseline::learn(&shot(false), &band(&clock)).is_none());
        let mut fourth = shot(false);
        fourth.bgrx[(5 * 100 + 80) * 4 + 3] = 255;
        assert!(Baseline::learn(&shot(false), &band(&fourth)).is_none());
    }

    #[test]
    fn other_screen_size_does_not_fit() {
        let b = Baseline::learn(&shot(false), &band(&shot(true))).unwrap();
        let mut f = shot(false);
        assert!(b.fits(&f));
        f.scale = 1.5;
        assert!(!b.fits(&f));
    }
}
