//! Lấy một khung hình thô qua portal ScreenCast và PipeWire (AD-13).

use crate::portal::{object_path, Fail, Portal, NAME, PATH};
use crate::{fault, timing};
use glib::{Variant, VariantDict};
use gtk4::prelude::*;
use gtk4::{gio, glib};
use pipewire as pw;
use pw::spa;
use pw::spa::param::video::VideoFormat;
use std::cell::RefCell;
use std::os::fd::OwnedFd;
use std::rc::Rc;
use std::time::{Duration, Instant};

const IFACE: &str = "org.freedesktop.portal.ScreenCast";
/// Hạn chờ `Start` trong lúc chụp; quá hạn nghĩa là GNOME đang hỏi lại quyền.
const START_LIMIT: Duration = Duration::from_millis(1500);
const FRAME_LIMIT: Duration = Duration::from_millis(2000);

pub enum CastError {
    /// GNOME hỏi lại quyền thay vì cho chụp ngay.
    Asking,
    Failed(String),
}

impl From<Fail> for CastError {
    fn from(f: Fail) -> Self {
        CastError::Failed(f.to_string())
    }
}

/// Điểm ảnh BGRx, `w * 4` byte mỗi dòng.
pub struct Raw {
    pub bgrx: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// Mở phiên, lấy một khung hình, đóng phiên. `on_token` chỉ chạy khi `Start` thành công, tức là khi
/// biểu tượng chia sẻ sẽ hiện; nó nhận mã khôi phục mới, `None` khi GNOME không cấp mã.
///
/// `not_before` là mốc sớm nhất được gửi `Start`. Có mốc này nghĩa là đang chụp nên `Start` có hạn
/// chờ; `None` là lúc thiết lập, người dùng được nghĩ bao lâu cũng được.
pub async fn grab(
    portal: &Rc<Portal>,
    token: Option<String>,
    not_before: Option<Instant>,
    on_token: impl FnOnce(Option<String>),
) -> Result<Raw, CastError> {
    if fault::on("cast") && not_before.is_some() {
        return Err(CastError::Failed("lỗi giả lập".into()));
    }
    let opts = VariantDict::new(None);
    opts.insert("session_handle_token", portal.token());
    let res = portal
        .request_quick(IFACE, "CreateSession", vec![], opts)
        .await?;
    let session = res
        .lookup::<String>("session_handle")
        .ok()
        .flatten()
        .ok_or_else(|| CastError::Failed("không có session_handle".into()))?;
    let _close = CloseOnDrop(portal.clone(), session.clone());
    timing::mark("session_ms");

    let opts = VariantDict::new(None);
    // Không gửi `types` và `cursor_mode`: mặc định đã là màn hình, không có con trỏ. Gửi thì portal so
    // với khả năng của phần GNOME, mà sau khi phần đó khởi động lại, portal đọc ra rỗng và từ chối.
    opts.insert("persist_mode", 2u32); // nhớ tới khi người dùng thu hồi
    if let Some(t) = token {
        opts.insert("restore_token", t);
    }
    portal
        .request_quick(IFACE, "SelectSources", vec![object_path(&session)], opts)
        .await?;

    timing::mark("sources_ms");

    if let Some(at) = not_before {
        let wait = at.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            glib::timeout_future_with_priority(glib::Priority::HIGH, wait).await;
        }
    }
    timing::mark("start_ms");
    let start = portal.request(
        IFACE,
        "Start",
        vec![object_path(&session), "".to_variant()],
        VariantDict::new(None),
    );
    let res = match not_before {
        // Mã 1: người dùng kịp đóng hộp hỏi trước hạn chờ.
        Some(_) => match glib::future_with_timeout(START_LIMIT, start).await {
            Err(_) | Ok(Err(Fail::Code(1))) => return Err(CastError::Asking),
            Ok(r) => r?,
        },
        None => start.await?,
    };
    timing::mark("started_ms");
    on_token(res.lookup::<String>("restore_token").ok().flatten());
    let node = res
        .lookup_value("streams", None)
        .and_then(|s| s.try_child_value(0))
        .and_then(|s| s.try_child_value(0))
        .and_then(|n| n.get::<u32>())
        .ok_or_else(|| CastError::Failed("không có luồng hình".into()))?;

    let args = Variant::tuple_from_iter([object_path(&session), VariantDict::new(None).end()]);
    let (ret, fds) = portal
        .bus
        .call_with_unix_fd_list_future(
            Some(NAME),
            PATH,
            IFACE,
            "OpenPipeWireRemote",
            Some(&args),
            None,
            gio::DBusCallFlags::NONE,
            2000,
            gio::UnixFDList::NONE,
        )
        .await
        .map_err(|e| CastError::Failed(e.message().to_string()))?;
    let idx = ret
        .try_child_value(0)
        .and_then(|v| v.get::<glib::variant::Handle>())
        .ok_or_else(|| CastError::Failed("không có kết nối PipeWire".into()))?;
    let fd = fds
        .ok_or_else(|| CastError::Failed("không có kết nối PipeWire".into()))?
        .get(idx.0)
        .map_err(|e| CastError::Failed(e.message().to_string()))?;
    timing::mark("remote_ms");
    gio::spawn_blocking(move || first_frame(fd, node))
        .await
        .unwrap_or_else(|_| Err("luồng PipeWire bị panic".into()))
        .map_err(CastError::Failed)
}

struct CloseOnDrop(Rc<Portal>, String);

impl Drop for CloseOnDrop {
    fn drop(&mut self) {
        self.0.close_session(&self.1);
    }
}

/// Nạp thư viện PipeWire trước, để lần chụp đầu không phải trả giá.
pub fn preload() {
    pw::init();
}

#[derive(Default)]
struct Rx {
    info: spa::param::video::VideoInfoRaw,
    out: Option<Result<Raw, String>>,
}

/// Chạy vòng lặp PipeWire tới khi có khung hình đầu. Gọi ở luồng phụ.
fn first_frame(fd: OwnedFd, node: u32) -> Result<Raw, String> {
    let e = |e: pw::Error| e.to_string();
    let main = pw::main_loop::MainLoopRc::new(None).map_err(e)?;
    let ctx = pw::context::ContextRc::new(&main, None).map_err(e)?;
    let core = ctx.connect_fd_rc(fd, None).map_err(e)?;
    let rx = Rc::new(RefCell::new(Rx::default()));
    let stream = pw::stream::StreamBox::new(
        &core,
        "snapvn",
        pw::properties::properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Capture",
            *pw::keys::MEDIA_ROLE => "Screen",
        },
    )
    .map_err(e)?;

    let (out, weak) = (rx.clone(), main.downgrade());
    let finish: Rc<dyn Fn(Result<Raw, String>)> = Rc::new(move |r| {
        out.borrow_mut().out.get_or_insert(r);
        if let Some(m) = weak.upgrade() {
            m.quit();
        }
    });
    let (rx1, rx2, fin1, fin2) = (rx.clone(), rx.clone(), finish.clone(), finish.clone());
    let _listener = stream
        .add_local_listener::<()>()
        .state_changed(move |_, _, _, new| {
            if let pw::stream::StreamState::Error(msg) = new {
                fin1(Err(msg));
            }
        })
        .param_changed(move |_, _, id, param| {
            if let Some(p) = param.filter(|_| id == spa::param::ParamType::Format.as_raw()) {
                let _ = rx1.borrow_mut().info.parse(p);
            }
        })
        .process(move |stream, _| {
            if rx2.borrow().out.is_some() {
                return;
            }
            let Some(mut buf) = stream.dequeue_buffer() else {
                return;
            };
            let Some(data) = buf.datas_mut().first_mut() else {
                return;
            };
            let (stride, size, offset) = {
                let c = data.chunk();
                (c.stride(), c.size() as usize, c.offset() as usize)
            };
            if size == 0 {
                return; // chỉ có siêu dữ liệu, chưa có hình
            }
            let (info, bytes) = (rx2.borrow().info, data.data());
            fin2(match bytes.and_then(|b| b.get(offset..)) {
                Some(b) => to_bgrx(
                    b,
                    stride,
                    info.size().width,
                    info.size().height,
                    info.format(),
                ),
                None => Err("khung hình không đọc được".into()),
            });
        })
        .register()
        .map_err(e)?;

    let fin = finish.clone();
    let timer = main
        .loop_()
        .add_timer(move |_| fin(Err("PipeWire không gửi khung hình".into())));
    let _ = timer.update_timer(Some(FRAME_LIMIT), None);

    let pod = format_pod()?;
    let mut params = [spa::pod::Pod::from_bytes(&pod).ok_or("POD hỏng")?];
    stream
        .connect(
            spa::utils::Direction::Input,
            Some(node),
            pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS,
            &mut params,
        )
        .map_err(e)?;
    main.run();
    let _ = stream.disconnect();
    let out = rx.borrow_mut().out.take();
    out.unwrap_or_else(|| Err("PipeWire dừng sớm".into()))
}

/// Đổi khung hình có `stride` bất kỳ sang BGRx liền dòng.
fn to_bgrx(src: &[u8], stride: i32, w: u32, h: u32, f: VideoFormat) -> Result<Raw, String> {
    let row = w as usize * 4;
    let stride = if stride > 0 { stride as usize } else { row };
    if w == 0 || h == 0 || stride < row || src.len() < stride * (h as usize - 1) + row {
        return Err(format!("khung hình {w}x{h} không hợp lệ"));
    }
    let mut bgrx = Vec::with_capacity(row * h as usize);
    for line in src.chunks(stride).take(h as usize) {
        bgrx.extend_from_slice(&line[..row]);
    }
    match f {
        VideoFormat::BGRx | VideoFormat::BGRA => {}
        VideoFormat::RGBx | VideoFormat::RGBA => {
            bgrx.chunks_exact_mut(4).for_each(|p| p.swap(0, 2))
        }
        f => return Err(format!("định dạng hình lạ: {f:?}")),
    }
    Ok(Raw { bgrx, w, h })
}

fn format_pod() -> Result<Vec<u8>, String> {
    use spa::param::format::{FormatProperties as P, MediaSubtype, MediaType};
    use spa::pod::{object, property};
    use spa::utils::{Fraction, Rectangle, SpaTypes};
    let obj = object!(
        SpaTypes::ObjectParamFormat,
        spa::param::ParamType::EnumFormat,
        property!(P::MediaType, Id, MediaType::Video),
        property!(P::MediaSubtype, Id, MediaSubtype::Raw),
        property!(
            P::VideoFormat,
            Choice,
            Enum,
            Id,
            VideoFormat::BGRx,
            VideoFormat::BGRx,
            VideoFormat::BGRA,
            VideoFormat::RGBx,
            VideoFormat::RGBA
        ),
        property!(
            P::VideoSize,
            Choice,
            Range,
            Rectangle,
            Rectangle {
                width: 1920,
                height: 1080
            },
            Rectangle {
                width: 1,
                height: 1
            },
            Rectangle {
                width: 16384,
                height: 16384
            }
        ),
        property!(
            P::VideoFramerate,
            Choice,
            Range,
            Fraction,
            Fraction { num: 60, denom: 1 },
            Fraction { num: 0, denom: 1 },
            Fraction {
                num: 1000,
                denom: 1
            }
        ),
    );
    spa::pod::serialize::PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &spa::pod::Value::Object(obj),
    )
    .map(|(c, _)| c.into_inner())
    .map_err(|e| format!("{e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stride_and_channel_order() {
        let src = [1, 2, 3, 0, 9, 9, 4, 5, 6, 0, 9, 9];
        let r = to_bgrx(&src, 6, 1, 2, VideoFormat::RGBx).unwrap();
        assert_eq!((r.w, r.h, r.bgrx), (1, 2, vec![3, 2, 1, 0, 6, 5, 4, 0]));
        let r = to_bgrx(&src, 6, 1, 2, VideoFormat::BGRx).unwrap();
        assert_eq!(r.bgrx, [1, 2, 3, 0, 4, 5, 6, 0]);
    }

    #[test]
    fn short_or_odd_frames_are_errors() {
        assert!(to_bgrx(&[0; 8], 4, 1, 3, VideoFormat::BGRx).is_err());
        assert!(to_bgrx(&[0; 8], 4, 0, 0, VideoFormat::BGRx).is_err());
        assert!(to_bgrx(&[0; 16], 8, 2, 2, VideoFormat::YUY2).is_err());
    }
}
