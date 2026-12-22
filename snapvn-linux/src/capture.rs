//! Một lần chụp: ghép portal Screenshot với ScreenCast rồi vá (AD-13, AD-14).

use crate::app::App;
use crate::cast::{self, CastError};
use crate::patch::{self, Baseline};
use crate::portal::Portal;
use crate::{fault, task, timing};
use glib::VariantDict;
use gtk4::prelude::*;
use gtk4::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// `Start` đi sau lệnh Screenshot ít nhất chừng này, để ảnh sạch không dính biểu tượng chia sẻ.
const GUARD: Duration = Duration::from_millis(60);
const GUARD_FIRST: Duration = Duration::from_millis(100);
/// GNOME giữ biểu tượng chia sẻ ít nhất 5 giây; sau mốc này lần chụp là chụp nguội.
pub const COLD: Duration = Duration::from_millis(5500);
const SHOT_LIMIT: Duration = Duration::from_secs(5);

/// Ảnh đóng băng theo px vật lý, `w * 4` byte mỗi dòng.
pub struct Frozen {
    pub bgrx: Vec<u8>,
    pub w: u32,
    pub h: u32,
    pub scale: f64,
}

pub enum Shot {
    /// Khung ScreenCast, có thể dính biểu tượng chia sẻ.
    Fast(Frozen),
    /// Ảnh Screenshot đã qua bước vá; chỉ ảnh này được đưa ra ngoài.
    Clean(Frozen),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Perm {
    Shortcut,
    Screenshot,
    Share,
}

#[derive(Debug)]
pub enum CaptureError {
    Missing(Perm),
    Denied(Perm),
    Failed(String),
}

#[derive(Default)]
pub struct Capture {
    baseline: RefCell<Option<Baseline>>,
    /// Lúc đóng phiên ScreenCast gần nhất.
    closed: Cell<Option<Instant>>,
    warm: Cell<bool>,
}

/// Tỷ lệ và cỡ px vật lý của màn hình.
fn monitor() -> Option<(f64, f64, f64)> {
    let m = gdk::Display::default()
        .and_then(|d| d.monitors().item(0))
        .and_downcast::<gdk::Monitor>()?;
    let (s, g) = (m.scale(), m.geometry());
    Some((s, g.width() as f64 * s, g.height() as f64 * s))
}

/// Ảnh có đúng cỡ màn hình không. Cỡ logic đã làm tròn nên cho lệch tới một px logic.
fn same_size((w, h): (u32, u32), (s, mw, mh): (f64, f64, f64)) -> bool {
    (w as f64 - mw).abs() <= s + 1.0 && (h as f64 - mh).abs() <= s + 1.0
}

/// Gọi portal Screenshot không tương tác. Lệnh được gửi ngay.
pub fn request_screenshot(portal: &Portal) -> crate::portal::Reply {
    let opts = VariantDict::new(None);
    opts.insert("interactive", false);
    portal.request(
        "org.freedesktop.portal.Screenshot",
        "Screenshot",
        vec!["".to_variant()],
        opts,
    )
}

/// Lấy tệp GNOME giao và xoá nó ngay sau khi đọc (REQ-110).
pub fn take_file(res: &VariantDict) -> Result<Vec<u8>, String> {
    let uri = res
        .lookup::<String>("uri")
        .ok()
        .flatten()
        .ok_or("portal không trả tệp ảnh")?;
    let path = gio::File::for_uri(&uri)
        .path()
        .ok_or("tệp ảnh không nằm trên đĩa")?;
    let data = std::fs::read(&path).map_err(|e| e.to_string());
    if let Err(e) = std::fs::remove_file(&path) {
        eprintln!("snapvn: không xoá được tệp tạm của GNOME: {e}");
    }
    data
}

fn decode(png: Vec<u8>, scale: f64) -> Result<Frozen, String> {
    let tex = gdk::Texture::from_bytes(&glib::Bytes::from_owned(png))
        .map_err(|e| e.message().to_string())?;
    let (w, h) = (tex.width() as usize, tex.height() as usize);
    let mut bgrx = vec![0u8; w * h * 4];
    tex.download(&mut bgrx, w * 4); // ARGB32 của Cairo, tức BGRA trên máy little-endian
    Ok(Frozen {
        bgrx,
        w: w as u32,
        h: h as u32,
        scale,
    })
}

struct Clean {
    frozen: Frozen,
    baseline: Option<Baseline>,
    note: String,
}

/// Đọc PNG, học vùng biểu tượng khi chụp nguội, vá khi dính. Chạy ở luồng phụ.
fn develop(
    png: Vec<u8>,
    mon: (f64, f64, f64),
    fast: Option<(u32, u32, Vec<u8>)>,
    cold: bool,
    baseline: Option<Baseline>,
) -> Result<Clean, String> {
    let mut frozen = decode(png, mon.0)?;
    if !same_size((frozen.w, frozen.h), mon) {
        return Err(format!(
            "ảnh {}x{} khác màn hình {:.0}x{:.0}",
            frozen.w, frozen.h, mon.1, mon.2
        ));
    }
    if let Some((w, h, _)) = fast {
        if (w, h) != (frozen.w, frozen.h) {
            return Err(format!("khung {w}x{h} khác ảnh {}x{}", frozen.w, frozen.h));
        }
    }
    let learned = fast
        .filter(|_| cold)
        .and_then(|(_, _, band)| Baseline::learn(&frozen, &band));
    let mut note = match &learned {
        Some(b) => {
            let r = b.area();
            format!("R={},{},{}x{}", r.l, r.t, r.width(), r.height())
        }
        None => "R=-".into(),
    };
    let baseline = learned.or(baseline).filter(|b| b.fits(&frozen));
    if let Some(b) = &baseline {
        let (same, patched) = b.apply(&mut frozen);
        note.push_str(&format!(" same={same:.2} patched={}", patched as u8));
    }
    Ok(Clean {
        frozen,
        baseline,
        note,
    })
}

impl Capture {
    /// Ghi nhận một phiên ScreenCast vừa đóng, để biết lần chụp sau là nguội hay nóng.
    pub fn cast_closed(&self) {
        self.closed.set(Some(Instant::now()));
    }

    fn is_cold(&self) -> bool {
        self.closed.get().is_none_or(|t| t.elapsed() >= COLD)
    }

    /// Kiểm hai quyền trước khi chụp (REQ-102, REQ-103).
    async fn check(app: &App) -> Result<String, CaptureError> {
        match app.portal.screenshot_permission().await.as_deref() {
            Some("yes") => {}
            Some("no") => return Err(CaptureError::Denied(Perm::Screenshot)),
            _ => return Err(CaptureError::Missing(Perm::Screenshot)),
        }
        app.state
            .borrow()
            .restore_token
            .clone()
            .ok_or(CaptureError::Missing(Perm::Share))
    }

    /// Chụp một lần. `emit` nhận từng ảnh hoặc lỗi; hàm chỉ trả về khi cả hai đường đã xong.
    pub async fn shoot(app: Rc<App>, emit: Rc<dyn Fn(Result<Shot, CaptureError>)>) {
        let token = match Self::check(&app).await {
            Ok(t) => t,
            Err(e) => return emit(Err(e)),
        };
        let me = &app.capture;
        let Some(mon) = monitor() else {
            return emit(Err(CaptureError::Failed("không thấy màn hình".into())));
        };
        let scale = mon.0;
        // Chụp nóng mà chưa học được biểu tượng ở cỡ màn hình này thì không vá được: đợi nó tắt hẳn.
        let known = me.baseline.borrow().as_ref().map(Baseline::screen);
        if !me.is_cold() && !known.is_some_and(|(px, s)| s == scale && same_size(px, mon)) {
            timing::put("waited", 1);
            while !me.is_cold() {
                if app.ended() {
                    return;
                }
                glib::timeout_future(Duration::from_millis(50)).await;
            }
        }
        let cold = me.is_cold();
        timing::put("cold", cold as u8);
        let mut shot = request_screenshot(&app.portal);
        timing::mark("shot_sent_ms");
        let guard = if me.warm.replace(true) {
            GUARD
        } else {
            GUARD_FIRST
        };
        let not_before = Instant::now() + guard;

        let band = Rc::new(RefCell::new(None));
        let shot_done = Rc::new(Cell::new(false));
        let casting = {
            let (app, band, done, emit) =
                (app.clone(), band.clone(), shot_done.clone(), emit.clone());
            let on_panic = {
                let app = app.clone();
                move || app.reset()
            };
            task::spawn(on_panic, async move {
                let (st, shared) = (app.clone(), Rc::new(Cell::new(false)));
                let seen = shared.clone();
                let res = cast::grab(&app.portal, Some(token), Some(not_before), move |t| {
                    seen.set(true);
                    st.set_token(t);
                })
                .await;
                if shared.get() {
                    app.capture.cast_closed();
                }
                match res {
                    // Ảnh sạch đã tới trước thì bỏ khung này: nó có thể đã chụp cả Lớp phủ.
                    Ok(_) if done.get() => {}
                    Ok(raw) => {
                        timing::mark("fast_ms");
                        let f = Frozen {
                            bgrx: raw.bgrx,
                            w: raw.w,
                            h: raw.h,
                            scale,
                        };
                        *band.borrow_mut() = Some((f.w, f.h, patch::band(&f)));
                        emit(Ok(Shot::Fast(f)));
                    }
                    Err(CastError::Asking) => {
                        eprintln!("snapvn: GNOME hỏi lại quyền chia sẻ màn hình");
                        app.set_token(None);
                    }
                    Err(CastError::Failed(e)) => {
                        timing::put("cast_failed", 1);
                        eprintln!("snapvn: ScreenCast lỗi: {e}");
                    }
                }
            })
        };

        let reply = glib::future_with_timeout(SHOT_LIMIT, &mut shot).await;
        timing::mark("shot_ms");
        shot_done.set(true);
        let png = match reply {
            Ok(Ok(res)) => take_file(&res),
            Ok(Err(e)) => Err(e.to_string()),
            Err(_) => {
                // Trả lời muộn vẫn để lại tệp trên đĩa, nên đợi thêm để xoá (REQ-110).
                task::spawn(|| {}, async move {
                    if let Ok(Ok(res)) =
                        glib::future_with_timeout(Duration::from_secs(60), shot).await
                    {
                        let _ = take_file(&res);
                    }
                });
                Err("portal Screenshot không trả lời".into())
            }
        };
        let png = if fault::on("shot") {
            Err("lỗi giả lập".into())
        } else {
            png
        };
        if fault::on("slow") {
            glib::timeout_future(Duration::from_secs(2)).await;
        }
        let clean = match png {
            Ok(png) => {
                let (fast, old) = (band.borrow_mut().take(), me.baseline.borrow_mut().take());
                gio::spawn_blocking(move || develop(png, mon, fast, cold, old))
                    .await
                    .unwrap_or_else(|_| Err("luồng đọc ảnh bị panic".into()))
            }
            Err(e) => Err(e),
        };
        match clean {
            Ok(c) => {
                timing::mark("clean_ms");
                timing::put("patch", c.note.replace(' ', ";"));
                *me.baseline.borrow_mut() = c.baseline;
                emit(Ok(Shot::Clean(c.frozen)));
            }
            Err(e) => emit(Err(CaptureError::Failed(e))),
        }
        // Phiên ScreenCast phải chạy hết để kịp lưu mã khôi phục mới.
        let _ = casting.await;
    }
}
