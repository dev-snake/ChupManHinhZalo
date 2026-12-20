//! Lớp phủ: đóng băng, Hộp gợi ý, chọn vùng, Kính lúp (REQ-25..40), vẽ bằng Direct2D (AD-4).

use crate::capture::Frozen;
use crate::geom::{self, Rect, Sel};
use crate::output::{self, Image};
use crate::theme::{self, px};
use windows::core::{w, Result};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::ValidateRect;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const CLASS: windows::core::PCWSTR = w!("SnapVN.Overlay");
const HINT_TIMER: usize = 1;

/// Tài nguyên tạo một lần lúc khởi động (AD-4).
pub struct Gfx {
    pub d2d: ID2D1Factory,
    pub dash: ID2D1StrokeStyle,
    pub line: IDWriteTextFormat,
    pub tip: IDWriteTextFormat,
    pub esc: IDWriteTextFormat,
    pub label: IDWriteTextFormat,
}

impl Gfx {
    pub fn new(dpi: u32) -> Result<Gfx> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_FLAT,
                endCap: D2D1_CAP_STYLE_FLAT,
                dashCap: D2D1_CAP_STYLE_FLAT,
                lineJoin: D2D1_LINE_JOIN_MITER,
                miterLimit: 10.0,
                dashStyle: D2D1_DASH_STYLE_CUSTOM,
                dashOffset: 0.5,
            };
            let dashes = [
                theme::DASH_ON / theme::BORDER_W,
                theme::DASH_OFF / theme::BORDER_W,
            ];
            let dash = d2d.CreateStrokeStyle(&props, Some(&dashes))?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let fmt = |size: f32, style| -> Result<IDWriteTextFormat> {
                let f = dw.CreateTextFormat(
                    w!("Segoe UI"),
                    None,
                    DWRITE_FONT_WEIGHT_NORMAL,
                    style,
                    DWRITE_FONT_STRETCH_NORMAL,
                    px(size, dpi),
                    w!("vi-VN"),
                )?;
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                Ok(f)
            };
            let esc = fmt(theme::HINT_ESC_SIZE, DWRITE_FONT_STYLE_NORMAL)?;
            esc.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            let label = fmt(theme::MAG_LABEL_SIZE, DWRITE_FONT_STYLE_NORMAL)?;
            label.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            Ok(Gfx {
                line: fmt(theme::HINT_LINE_SIZE, DWRITE_FONT_STYLE_NORMAL)?,
                tip: fmt(theme::HINT_TIP_SIZE, DWRITE_FONT_STYLE_ITALIC)?,
                esc,
                label,
                d2d,
                dash,
            })
        }
    }
}

enum Drag {
    None,
    New { x: i32, y: i32 },
    Resize(usize, Rect),
}

pub enum Action {
    None,
    Close,
    Copy(Image),
    #[cfg(feature = "fault")]
    Fault,
}

pub struct Overlay {
    pub hwnd: HWND,
    rt: ID2D1HwndRenderTarget,
    bmp: ID2D1Bitmap,
    pub frozen: Frozen,
    dpi: u32,
    tip: &'static str,
    sel: Option<Sel>,
    drag: Drag,
    mouse: (i32, i32),
    hint: bool,
    activated: bool,
    pub first_paint: bool,
}

fn color(rgb: u32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: ((rgb >> 16) & 255) as f32 / 255.0,
        g: ((rgb >> 8) & 255) as f32 / 255.0,
        b: (rgb & 255) as f32 / 255.0,
        a,
    }
}

fn rectf(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// Hiện Lớp phủ; gọi khi không giữ borrow nào vì Windows gửi thông điệp đồng bộ.
pub fn show(hwnd: HWND) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
        SetTimer(Some(hwnd), HINT_TIMER, theme::HINT_MS, None);
        let _ = SetCursor(LoadCursorW(None, IDC_CROSS).ok());
    }
}

impl Overlay {
    /// Tạo cửa sổ ẩn và tài nguyên vẽ; gọi `show` sau khi lưu.
    pub fn create(gfx: &Gfx, frozen: Frozen, dpi: u32, tip: &'static str) -> Result<Overlay> {
        unsafe {
            let inst = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)?;
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                CLASS,
                w!("SnapVN"),
                WS_POPUP,
                0,
                0,
                frozen.w as i32,
                frozen.h as i32,
                None,
                None,
                Some(inst.into()),
                None,
            )?;
            let rprops = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                ..Default::default()
            };
            let hprops = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U {
                    width: frozen.w,
                    height: frozen.h,
                },
                presentOptions: D2D1_PRESENT_OPTIONS_IMMEDIATELY,
            };
            let rt = match gfx.d2d.CreateHwndRenderTarget(&rprops, &hprops) {
                Ok(rt) => rt,
                Err(e) => {
                    let _ = DestroyWindow(hwnd);
                    return Err(e);
                }
            };
            let bprops = D2D1_BITMAP_PROPERTIES {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: 96.0,
                dpiY: 96.0,
            };
            let bmp = rt.CreateBitmap(
                D2D_SIZE_U {
                    width: frozen.w,
                    height: frozen.h,
                },
                Some(frozen.bgra.as_ptr() as _),
                frozen.w * 4,
                &bprops,
            );
            let bmp = match bmp {
                Ok(b) => b,
                Err(e) => {
                    let _ = DestroyWindow(hwnd);
                    return Err(e);
                }
            };
            Ok(Overlay {
                hwnd,
                rt,
                bmp,
                frozen,
                dpi,
                tip,
                sel: None,
                drag: Drag::None,
                mouse: (0, 0),
                hint: true,
                activated: false,
                first_paint: true,
            })
        }
    }

    fn redraw(&self) {
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    pub fn handle(&mut self, gfx: &Gfx, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<Action> {
        let (x, y) = (
            (lp.0 & 0xFFFF) as i16 as i32,
            ((lp.0 >> 16) & 0xFFFF) as i16 as i32,
        );
        match msg {
            WM_PAINT => {
                self.paint(gfx);
                unsafe {
                    let _ = ValidateRect(Some(self.hwnd), None);
                }
            }
            WM_ERASEBKGND => return Some(Action::None),
            WM_SETCURSOR => unsafe {
                let _ = SetCursor(LoadCursorW(None, IDC_CROSS).ok());
                return Some(Action::None);
            },
            WM_TIMER if wp.0 == HINT_TIMER => {
                unsafe {
                    let _ = KillTimer(Some(self.hwnd), HINT_TIMER);
                }
                self.hint = false;
                self.redraw();
            }
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(self.hwnd) };
                let tol = px(theme::HANDLE_HIT, self.dpi) as i32;
                self.drag = match self.sel.map(|s| s.rect()) {
                    Some(r) => match geom::hit_handle(&r, x, y, tol) {
                        Some(h) => Drag::Resize(h, r),
                        None => Drag::None,
                    },
                    None => Drag::New { x, y },
                };
            }
            WM_MOUSEMOVE => {
                self.mouse = (x, y);
                match self.drag {
                    Drag::New { x: x0, y: y0 } => {
                        let th = px(theme::DRAG_THRESHOLD, self.dpi) as i32;
                        let moved = (x - x0).abs() > th || (y - y0).abs() > th;
                        if self.sel.is_some() || moved {
                            self.sel = Some(Sel {
                                x0,
                                y0,
                                x1: x,
                                y1: y,
                            });
                            self.redraw();
                        }
                    }
                    Drag::Resize(h, r) => {
                        self.sel = Some(geom::resize(&r, h, x, y));
                        self.redraw();
                    }
                    Drag::None => {}
                }
            }
            WM_LBUTTONUP => {
                unsafe {
                    let _ = ReleaseCapture();
                }
                self.drag = Drag::None;
                self.redraw();
            }
            WM_KEYDOWN => match VIRTUAL_KEY(wp.0 as u16) {
                VK_ESCAPE => return Some(Action::Close),
                VK_RETURN => {
                    if let Some(s) = self.sel.filter(|_| matches!(self.drag, Drag::None)) {
                        return Some(Action::Copy(output::crop(&self.frozen, &s.rect())));
                    }
                }
                #[cfg(feature = "fault")]
                VIRTUAL_KEY(0x46) => return Some(Action::Fault),
                _ => {}
            },
            WM_ACTIVATE => {
                let state = (wp.0 & 0xFFFF) as u32;
                if state == WA_INACTIVE {
                    if self.activated {
                        return Some(Action::Close);
                    }
                } else {
                    self.activated = true;
                }
            }
            _ => return None,
        }
        Some(Action::None)
    }

    fn paint(&mut self, gfx: &Gfx) {
        let rt = &self.rt;
        let (sw, sh) = (self.frozen.w as f32, self.frozen.h as f32);
        let d = self.dpi;
        unsafe {
            rt.BeginDraw();
            let full = rectf(0.0, 0.0, sw, sh);
            rt.DrawBitmap(
                &self.bmp,
                Some(&full),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                Some(&full),
            );
            if let Ok(dim) =
                rt.CreateSolidColorBrush(&color(theme::DIM_RGB, theme::DIM_ALPHA), None)
            {
                rt.FillRectangle(&full, &dim);
            }
            if let Some(sel) = self.sel {
                let r = sel.rect();
                let inner = rectf(r.l as f32, r.t as f32, r.r as f32 + 1.0, r.b as f32 + 1.0);
                rt.DrawBitmap(
                    &self.bmp,
                    Some(&inner),
                    1.0,
                    D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                    Some(&inner),
                );
                if let Ok(blue) = rt.CreateSolidColorBrush(&color(theme::BLUE, 1.0), None) {
                    let edge = rectf(r.l as f32, r.t as f32, r.r as f32, r.b as f32);
                    rt.DrawRectangle(&edge, &blue, px(theme::BORDER_W, d), &gfx.dash);
                    let rad = px(theme::HANDLE_D, d) / 2.0;
                    for (hx, hy) in geom::handles(&r) {
                        let e = D2D1_ELLIPSE {
                            point: windows_numerics::Vector2 {
                                x: hx as f32,
                                y: hy as f32,
                            },
                            radiusX: rad,
                            radiusY: rad,
                        };
                        rt.FillEllipse(&e, &blue);
                    }
                    if !matches!(self.drag, Drag::None) {
                        self.paint_magnifier(gfx, &blue, sw, sh);
                    }
                }
            }
            if self.hint {
                self.paint_hint(gfx, sw);
            }
            let _ = rt.EndDraw(None, None);
        }
    }

    unsafe fn paint_magnifier(&self, gfx: &Gfx, blue: &ID2D1SolidColorBrush, sw: f32, sh: f32) {
        let rt = &self.rt;
        let d = self.dpi;
        let (mx, my) = (self.mouse.0 as f32, self.mouse.1 as f32);
        let size = px(theme::MAG_SIZE, d);
        let (ox, oy) = geom::magnifier_origin(
            mx,
            my,
            size,
            px(theme::MAG_OFFSET, d),
            px(theme::MAG_LABEL_H, d),
            sw,
            sh,
        );
        let half = size / theme::MAG_ZOOM / 2.0;
        let src = rectf(mx - half, my - half, mx + half, my + half);
        let dst = rectf(ox, oy, ox + size, oy + size);
        rt.DrawBitmap(
            &self.bmp,
            Some(&dst),
            1.0,
            D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
            Some(&src),
        );
        rt.DrawRectangle(
            &rectf(ox + 0.5, oy + 0.5, ox + size - 0.5, oy + size - 0.5),
            blue,
            1.0,
            None,
        );
        let (cx, cy) = (ox + size / 2.0, oy + size / 2.0);
        rt.DrawLine(
            windows_numerics::Vector2 { x: cx, y: oy },
            windows_numerics::Vector2 {
                x: cx,
                y: oy + size,
            },
            blue,
            1.0,
            None,
        );
        rt.DrawLine(
            windows_numerics::Vector2 { x: ox, y: cy },
            windows_numerics::Vector2 {
                x: ox + size,
                y: cy,
            },
            blue,
            1.0,
            None,
        );
        let lh = px(theme::MAG_LABEL_H, d);
        let lw = px(theme::MAG_LABEL_W, d);
        let lab = rectf(ox, oy - lh, ox + lw.max(size), oy);
        if let (Ok(bg), Ok(white)) = (
            rt.CreateSolidColorBrush(&color(theme::MAG_LABEL_RGB, 1.0), None),
            rt.CreateSolidColorBrush(&color(0xFFFFFF, 1.0), None),
        ) {
            rt.FillRectangle(&lab, &bg);
            let (ix, iy, ir) = (
                lab.left + px(14.0, d),
                lab.top + lh / 2.0 - px(1.0, d),
                px(7.0, d),
            );
            let ring = D2D1_ELLIPSE {
                point: windows_numerics::Vector2 { x: ix, y: iy },
                radiusX: ir,
                radiusY: ir,
            };
            rt.DrawEllipse(&ring, &white, px(2.0, d), None);
            rt.DrawLine(
                windows_numerics::Vector2 {
                    x: ix - ir / 2.0,
                    y: iy,
                },
                windows_numerics::Vector2 {
                    x: ix + ir / 2.0,
                    y: iy,
                },
                &white,
                px(1.5, d),
                None,
            );
            rt.DrawLine(
                windows_numerics::Vector2 {
                    x: ix,
                    y: iy - ir / 2.0,
                },
                windows_numerics::Vector2 {
                    x: ix,
                    y: iy + ir / 2.0,
                },
                &white,
                px(1.5, d),
                None,
            );
            rt.DrawLine(
                windows_numerics::Vector2 {
                    x: ix + ir * 0.7,
                    y: iy + ir * 0.7,
                },
                windows_numerics::Vector2 {
                    x: ix + ir * 1.4,
                    y: iy + ir * 1.4,
                },
                &white,
                px(2.0, d),
                None,
            );
            let text = wide(&format!("({},{})", self.mouse.0, self.mouse.1));
            let tr = rectf(lab.left + px(30.0, d), lab.top, lab.right, lab.bottom);
            rt.DrawText(
                &text,
                &gfx.label,
                &tr,
                &white,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    unsafe fn paint_hint(&self, gfx: &Gfx, sw: f32) {
        let rt = &self.rt;
        let d = self.dpi;
        let (w, h) = (px(theme::HINT_W, d), px(theme::HINT_H, d));
        let l = ((sw - w) / 2.0).round();
        let t = px(theme::HINT_TOP, d);
        let (Ok(bg), Ok(white)) = (
            rt.CreateSolidColorBrush(&color(theme::HINT_RGB, theme::HINT_ALPHA), None),
            rt.CreateSolidColorBrush(&color(0xFFFFFF, 1.0), None),
        ) else {
            return;
        };
        rt.FillRectangle(&rectf(l, t, l + w, t + h), &bg);
        let pad = px(theme::HINT_PAD_X, d);
        let mut y = t + px(23.0, d);
        for line in theme::HINT_LINES {
            let s = wide(line);
            rt.DrawText(
                &s,
                &gfx.line,
                &rectf(l + pad, y, l + w - pad, y + px(40.0, d)),
                &white,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
            y += px(40.0, d);
        }
        y += px(7.0, d);
        let s = wide(self.tip);
        rt.DrawText(
            &s,
            &gfx.tip,
            &rectf(l + pad, y, l + w - pad, y + px(34.0, d)),
            &white,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        y += px(56.0, d);
        let s = wide(theme::HINT_ESC);
        rt.DrawText(
            &s,
            &gfx.esc,
            &rectf(l, y, l + w, t + h),
            &white,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}
