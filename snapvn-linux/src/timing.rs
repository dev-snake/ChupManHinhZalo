//! Nhật ký đo OKR-3, chỉ ghi với `--features timing` (AD-21).
//!
//! Mỗi lần chụp là một dòng `khoá=giá trị` trong `~/.local/state/snapvn/timing.log`. `act` là mốc
//! CLOCK_MONOTONIC (µs) lúc nhận `Activated`; các mốc `*_ms` tính từ `act`.

#[cfg(feature = "timing")]
mod on {
    use gtk4::glib;
    use std::cell::RefCell;
    use std::io::Write;

    thread_local! {
        static LINE: RefCell<Option<(i64, String)>> = const { RefCell::new(None) };
    }

    pub fn begin(t0: i64) {
        flush();
        LINE.with(|l| *l.borrow_mut() = Some((t0, format!("snap act={t0}"))));
    }

    pub fn put(key: &str, value: impl std::fmt::Display) {
        LINE.with(|l| {
            if let Some((_, s)) = l.borrow_mut().as_mut() {
                s.push_str(&format!(" {key}={value}"));
            }
        });
    }

    pub fn mark_at(key: &str, us: i64) {
        let t0 = LINE.with(|l| l.borrow().as_ref().map(|(t, _)| *t));
        if let Some(t0) = t0 {
            put(key, format_args!("{:.1}", (us - t0) as f64 / 1000.0));
        }
    }

    pub fn mark(key: &str) {
        mark_at(key, glib::monotonic_time());
    }

    pub fn flush() {
        if let Some((_, s)) = LINE.with(|l| l.borrow_mut().take()) {
            line(&s);
        }
    }

    pub fn line(s: &str) {
        let dir = crate::state::dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("timing.log"))
        {
            let _ = writeln!(f, "{s}");
        }
    }
}

#[cfg(not(feature = "timing"))]
mod on {
    pub fn begin(_: i64) {}
    pub fn put(_: &str, _: impl std::fmt::Display) {}
    pub fn mark(_: &str) {}
    pub fn flush() {}
}

pub use on::*;
