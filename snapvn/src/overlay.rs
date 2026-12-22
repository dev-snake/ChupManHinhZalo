//! Lớp phủ: đóng băng, Hộp gợi ý, chọn vùng, Kính lúp (REQ-25..40), vẽ bằng Direct2D (AD-4).

use crate::annot::{self, Ctx, Mark, Shape, SHAPES};
use crate::capture::Frozen;
use crate::geom::{self, Rect, Sel};
use crate::icons::{self, Frame, Icon};
use crate::output::Image;
use crate::theme::{self, px};
use crate::toolbar::{self, Hit, Layout, Popup};
use std::collections::HashSet;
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
const TIP_TIMER: usize = 2;

/// Tài nguyên tạo một lần lúc khởi động (AD-4).
pub struct Gfx {
    pub d2d: ID2D1Factory,
    pub dash: ID2D1StrokeStyle,
    pub line: IDWriteTextFormat,
    pub tip: IDWriteTextFormat,
    pub esc: IDWriteTextFormat,
    pub label: IDWriteTextFormat,
    pub dw: IDWriteFactory,
    pub text: IDWriteTextFormat,
    pub tooltip: IDWriteTextFormat,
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
            let text = fmt(theme::TEXT_SIZE, DWRITE_FONT_STYLE_NORMAL)?;
            let tooltip = fmt(theme::TOOLTIP_SIZE, DWRITE_FONT_STYLE_NORMAL)?;
            tooltip.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            Ok(Gfx {
                text,
                tooltip,
                dw: dw.clone(),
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
    Draw,
    Slider,
}

pub enum Action {
    None,
    Close,
    Copy,
    Save,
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
    pub modal: bool,
    tool: usize,
    shape: Shape,
    color: u32,
    width: f32,
    marks: Vec<Mark>,
    current: Option<Mark>,
    seen: HashSet<(i32, i32)>,
    edit: Option<(f32, f32, String)>,
    popup: Popup,
    hover: Option<Hit>,
    tooltip: bool,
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
                modal: false,
                tool: toolbar::TOOL_PEN,
                shape: Shape::Rect,
                color: theme::DEFAULT_COLOR,
                width: theme::DEFAULT_WIDTH,
                marks: Vec::new(),
                current: None,
                seen: HashSet::new(),
                edit: None,
                popup: Popup::None,
                hover: None,
                tooltip: false,
            })
        }
    }

    fn redraw(&self) {
        unsafe {
            let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    fn layout(&self) -> Option<Layout> {
        let r = self.sel?.rect();
        Some(toolbar::layout(
            &r,
            self.dpi,
            self.frozen.w as f32,
            self.frozen.h as f32,
        ))
    }

    fn bars_visible(&self) -> bool {
        self.sel.is_some() && !matches!(self.drag, Drag::New { .. } | Drag::Resize(..))
    }

    /// Chốt chữ đang gõ thành Dấu vẽ (REQ-64); chữ rỗng thì bỏ.
    fn commit_text(&mut self) {
        if let Some((x, y, text)) = self.edit.take() {
            if !text.trim().is_empty() {
                self.marks.push(Mark::Text {
                    x,
                    y,
                    text,
                    color: self.color,
                });
            }
        }
    }

    fn set_tool(&mut self, tool: usize) {
        self.commit_text();
        self.tool = tool;
        self.popup = Popup::None;
    }

    fn set_shape(&mut self, shape: Shape) {
        self.set_tool(toolbar::TOOL_SHAPE);
        self.shape = shape;
    }

    fn undo(&mut self) {
        if self.edit.is_some() {
            return;
        }
        if let Some(Mark::Mosaic { cells }) = self.marks.pop() {
            for (gx, gy, _) in cells {
                self.seen.remove(&(gx, gy));
            }
        }
    }

    fn line_w(&self) -> f32 {
        px(self.width, self.dpi)
    }

    fn add_mosaic_at(&mut self, x: f32, y: f32) {
        let Some(r) = self.sel.map(|s| s.rect()) else {
            return;
        };
        let block = px(theme::MOSAIC_BLOCK, self.dpi).round() as i32;
        if let Some(Mark::Mosaic { cells }) = self.current.as_mut() {
            annot::add_mosaic(
                &annot::Pixels {
                    px: &self.frozen.bgra,
                    w: self.frozen.w,
                    h: self.frozen.h,
                },
                cells,
                &mut self.seen,
                x,
                y,
                block,
                theme::MOSAIC_RADIUS_BLOCKS,
                &r,
            );
        }
    }

    /// Một lần bấm trên thanh hoặc bảng phụ; trả về hành động khi là nút của Thanh hành động.
    fn press_hit(&mut self, hit: Hit) -> Option<Action> {
        match hit {
            Hit::Tool(toolbar::TOOL_SHAPE) => {
                let open = self.popup == Popup::Shapes;
                self.set_tool(toolbar::TOOL_SHAPE);
                self.popup = if open { Popup::None } else { Popup::Shapes };
            }
            Hit::Tool(toolbar::TOOL_COLOR) => {
                self.popup = if self.popup == Popup::Colors {
                    Popup::None
                } else {
                    Popup::Colors
                };
            }
            Hit::Tool(toolbar::TOOL_UNDO) => {
                self.popup = Popup::None;
                self.undo();
            }
            Hit::Tool(t) => self.set_tool(t),
            Hit::Shape(i) => {
                self.set_shape(SHAPES[i]);
            }
            Hit::Swatch(i) => {
                self.color = theme::SWATCHES[i];
                self.popup = Popup::None;
            }
            Hit::Slider(w) => {
                self.width = w;
                self.drag = Drag::Slider;
            }
            Hit::Popup => {}
            Hit::Action(a) => {
                self.popup = Popup::None;
                return Some(match a {
                    toolbar::ACT_CLOSE => Action::Close,
                    toolbar::ACT_SAVE => Action::Save,
                    toolbar::ACT_COPY | toolbar::ACT_OK => Action::Copy,
                    _ => Action::None,
                });
            }
        }
        None
    }

    fn mouse_down(&mut self, x: i32, y: i32) -> Option<Action> {
        let (fx, fy) = (x as f32, y as f32);
        let Some(r) = self.sel.map(|s| s.rect()) else {
            self.drag = Drag::New { x, y };
            return None;
        };
        if let Some(hit) = self
            .layout()
            .and_then(|l| l.hit(self.popup, self.dpi, fx, fy))
        {
            return self.press_hit(hit);
        }
        self.popup = Popup::None;
        let tol = px(theme::HANDLE_HIT, self.dpi) as i32;
        if let Some(h) = geom::hit_handle(&r, x, y, tol) {
            self.commit_text();
            self.drag = Drag::Resize(h, r);
            return None;
        }
        let inside = x >= r.l && x <= r.r && y >= r.t && y <= r.b;
        if !inside {
            self.commit_text();
            return None;
        }
        let w = self.line_w();
        match self.tool {
            toolbar::TOOL_TEXT => {
                self.commit_text();
                self.edit = Some((fx, fy, String::new()));
            }
            toolbar::TOOL_PEN => {
                self.commit_text();
                self.current = Some(Mark::Pen {
                    pts: vec![(fx, fy)],
                    color: self.color,
                    w,
                });
                self.drag = Drag::Draw;
            }
            toolbar::TOOL_SHAPE => {
                self.commit_text();
                self.current = Some(Mark::Shape {
                    kind: self.shape,
                    a: (fx, fy),
                    b: (fx, fy),
                    color: self.color,
                    w,
                });
                self.drag = Drag::Draw;
            }
            toolbar::TOOL_MOSAIC => {
                self.commit_text();
                self.current = Some(Mark::Mosaic { cells: Vec::new() });
                self.add_mosaic_at(fx, fy);
                self.drag = Drag::Draw;
            }
            _ => {}
        }
        None
    }

    fn mouse_move(&mut self, x: i32, y: i32) {
        let (fx, fy) = (x as f32, y as f32);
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
            Drag::Draw => {
                let inside = self
                    .sel
                    .map(|s| s.rect())
                    .is_some_and(|r| x >= r.l && x <= r.r && y >= r.t && y <= r.b);
                match self.current.as_mut() {
                    Some(Mark::Pen { pts, .. }) if inside => pts.push((fx, fy)),
                    Some(Mark::Shape { b, .. }) => *b = (fx, fy),
                    Some(Mark::Mosaic { .. }) if inside => self.add_mosaic_at(fx, fy),
                    _ => {}
                }
                self.redraw();
            }
            Drag::Slider => {
                if let Some((a, b, _)) = self.layout().and_then(|l| l.slider(self.dpi)) {
                    self.width = toolbar::slider_value(a, b, fx);
                    self.redraw();
                }
            }
            Drag::None => {
                let hover = self
                    .layout()
                    .filter(|_| self.bars_visible())
                    .and_then(|l| l.hit(self.popup, self.dpi, fx, fy));
                if hover != self.hover {
                    self.hover = hover;
                    self.tooltip = false;
                    unsafe {
                        let _ = KillTimer(Some(self.hwnd), TIP_TIMER);
                        if matches!(hover, Some(Hit::Tool(_) | Hit::Action(_))) {
                            SetTimer(Some(self.hwnd), TIP_TIMER, theme::TOOLTIP_MS, None);
                        }
                    }
                    self.redraw();
                }
            }
        }
    }

    fn mouse_up(&mut self) {
        if matches!(self.drag, Drag::New { .. }) && self.sel.is_some() {
            self.tool = toolbar::TOOL_PEN;
        }
        if let Some(m) = self.current.take() {
            let keep = match &m {
                Mark::Pen { pts, .. } => !pts.is_empty(),
                Mark::Shape { a, b, .. } => a != b,
                Mark::Mosaic { cells } => !cells.is_empty(),
                Mark::Text { .. } => true,
            };
            if keep {
                self.marks.push(m);
            }
        }
        self.drag = Drag::None;
    }

    fn key(&mut self, vk: VIRTUAL_KEY) -> Option<Action> {
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        match vk {
            VK_ESCAPE => return Some(Action::Close),
            VK_RETURN
                if self.edit.is_none() && self.sel.is_some() && matches!(self.drag, Drag::None) =>
            {
                return Some(Action::Copy)
            }
            _ if !ctrl || self.sel.is_none() => {}
            VIRTUAL_KEY(0x43) => return Some(Action::Copy),
            VIRTUAL_KEY(0x53) => return Some(Action::Save),
            VIRTUAL_KEY(0x5A) => self.undo(),
            _ => {}
        }
        None
    }

    /// Alt+T/D/B/A/C/R (REQ-41, REQ-52).
    fn alt_key(&mut self, vk: u16) -> bool {
        if self.sel.is_none() {
            return false;
        }
        match vk as u8 {
            b'T' => self.set_tool(toolbar::TOOL_TEXT),
            b'D' => self.set_tool(toolbar::TOOL_PEN),
            b'B' => self.set_tool(toolbar::TOOL_MOSAIC),
            b'A' => self.set_shape(Shape::Arrow),
            b'C' => self.set_shape(Shape::Ellipse),
            b'R' => self.set_shape(Shape::Rect),
            _ => return false,
        }
        true
    }

    /// Gõ chữ: Enter xuống dòng (REQ-74), Backspace xoá.
    fn char_in(&mut self, ch: u16) {
        if let Some((_, _, text)) = self.edit.as_mut() {
            edit_char(text, ch);
        }
    }

    pub fn handle(&mut self, gfx: &Gfx, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<Action> {
        let (x, y) = (
            (lp.0 & 0xFFFF) as i16 as i32,
            ((lp.0 >> 16) & 0xFFFF) as i16 as i32,
        );
        let mut act = Action::None;
        match msg {
            WM_PAINT => {
                self.paint(gfx);
                unsafe {
                    let _ = ValidateRect(Some(self.hwnd), None);
                }
                return Some(Action::None);
            }
            WM_ERASEBKGND => return Some(Action::None),
            WM_SETCURSOR => unsafe {
                let hand = self.hover.is_some() && matches!(self.drag, Drag::None);
                let _ = SetCursor(LoadCursorW(None, if hand { IDC_ARROW } else { IDC_CROSS }).ok());
                return Some(Action::None);
            },
            WM_TIMER if wp.0 == HINT_TIMER => {
                unsafe {
                    let _ = KillTimer(Some(self.hwnd), HINT_TIMER);
                }
                self.hint = false;
            }
            WM_TIMER if wp.0 == TIP_TIMER => {
                unsafe {
                    let _ = KillTimer(Some(self.hwnd), TIP_TIMER);
                }
                self.tooltip = self.hover.is_some();
            }
            WM_LBUTTONDOWN => {
                unsafe { SetCapture(self.hwnd) };
                self.tooltip = false;
                act = self.mouse_down(x, y).unwrap_or(Action::None);
            }
            WM_MOUSEMOVE => {
                self.mouse = (x, y);
                self.mouse_move(x, y);
                return Some(Action::None);
            }
            WM_LBUTTONUP => {
                unsafe {
                    let _ = ReleaseCapture();
                }
                self.mouse_up();
            }
            WM_KEYDOWN => {
                #[cfg(feature = "fault")]
                if wp.0 == 0x46 && self.edit.is_none() {
                    return Some(Action::Fault);
                }
                act = self.key(VIRTUAL_KEY(wp.0 as u16)).unwrap_or(Action::None);
            }
            WM_SYSKEYDOWN => {
                if !self.alt_key(wp.0 as u16) {
                    return None;
                }
            }
            WM_SYSCHAR => return Some(Action::None),
            WM_CHAR => self.char_in(wp.0 as u16),
            WM_ACTIVATE => {
                let state = (wp.0 & 0xFFFF) as u32;
                if state == WA_INACTIVE {
                    if self.activated && !self.modal {
                        return Some(Action::Close);
                    }
                } else {
                    self.activated = true;
                }
                return Some(Action::None);
            }
            _ => return None,
        }
        self.redraw();
        Some(act)
    }

    /// Ảnh kết quả có Dấu vẽ (REQ-68); chốt chữ đang gõ trước.
    pub fn compose(&mut self, gfx: &Gfx) -> Option<Image> {
        self.commit_text();
        let rect = self.sel?.rect();
        let scene = crate::save::Scene {
            frozen: &self.frozen,
            rect,
            marks: self.marks.iter().collect(),
            d2d: &gfx.d2d,
            dw: &gfx.dw,
            text: &gfx.text,
            block: px(theme::MOSAIC_BLOCK, self.dpi).round(),
            pad: px(theme::TEXT_PAD, self.dpi),
        };
        crate::save::render(&scene).ok()
    }

    pub fn dpi(&self) -> u32 {
        self.dpi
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
                rt.PushAxisAlignedClip(&inner, D2D1_ANTIALIAS_MODE_ALIASED);
                self.paint_marks(gfx);
                rt.PopAxisAlignedClip();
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
                    if !matches!(self.drag, Drag::New { .. }) {
                        self.paint_bars(gfx, &r);
                    }
                    if matches!(self.drag, Drag::New { .. } | Drag::Resize(..)) {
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

    fn ctx<'a>(&'a self, gfx: &'a Gfx) -> Ctx<'a> {
        Ctx {
            rt: &self.rt,
            d2d: &gfx.d2d,
            dw: &gfx.dw,
            text: &gfx.text,
            block: px(theme::MOSAIC_BLOCK, self.dpi).round(),
            pad: px(theme::TEXT_PAD, self.dpi),
        }
    }

    unsafe fn paint_marks(&self, gfx: &Gfx) {
        let c = self.ctx(gfx);
        let mut all: Vec<&Mark> = self.marks.iter().collect();
        if let Some(m) = &self.current {
            all.push(m);
        }
        annot::draw_all(&c, &all);
        if let (Some((x, y, text)), Some(r)) = (&self.edit, self.sel.map(|s| s.rect())) {
            let (_, h) =
                annot::text_size(&gfx.dw, &gfx.text, if text.is_empty() { " " } else { text });
            let lh = annot::text_size(&gfx.dw, &gfx.text, " ").1;
            let h = if text.ends_with('\n') { h + lh } else { h };
            let bx = rectf(*x, *y, r.r as f32, y + h.max(lh));
            if let (Ok(border), Ok(fg)) = (
                self.rt
                    .CreateSolidColorBrush(&color(theme::TEXT_BORDER_RGB, 1.0), None),
                self.rt.CreateSolidColorBrush(&color(self.color, 1.0), None),
            ) {
                self.rt.DrawRectangle(
                    &rectf(bx.left + 0.5, bx.top + 0.5, bx.right - 0.5, bx.bottom - 0.5),
                    &border,
                    1.0,
                    None,
                );
                annot::draw_text(&c, x + c.pad, *y, text, &fg);
                let last = text.rsplit('\n').next().unwrap_or("");
                let (lw, _) = annot::text_size(&gfx.dw, &gfx.text, last);
                let cx = x + c.pad + lw + 1.0;
                let cy = y + h.max(lh) - lh;
                self.rt.DrawLine(
                    windows_numerics::Vector2 {
                        x: cx,
                        y: cy + lh * 0.15,
                    },
                    windows_numerics::Vector2 {
                        x: cx,
                        y: cy + lh * 0.9,
                    },
                    &fg,
                    1.5,
                    None,
                );
            }
        }
    }

    unsafe fn paint_bars(&self, gfx: &Gfx, r: &Rect) {
        let rt = &self.rt;
        let d = self.dpi;
        let l = toolbar::layout(r, d, self.frozen.w as f32, self.frozen.h as f32);
        let c = self.ctx(gfx);
        let unit = px(theme::ICON_SCALE, d);
        let (Ok(bar), Ok(on), Ok(shadow)) = (
            rt.CreateSolidColorBrush(&color(theme::BAR_RGB, 1.0), None),
            rt.CreateSolidColorBrush(&color(theme::CELL_ON_RGB, 1.0), None),
            rt.CreateSolidColorBrush(&color(0x000000, 0.35), None),
        ) else {
            return;
        };
        let rf = |x: &toolbar::RectF| rectf(x.l, x.t, x.r, x.b);
        let sh = px(3.0, d);
        rt.FillRectangle(
            &rectf(
                l.actions.l + sh,
                l.actions.t + sh,
                l.actions.r + sh,
                l.actions.b + sh,
            ),
            &shadow,
        );
        rt.FillRectangle(&rf(&l.tools), &bar);
        rt.FillRectangle(&rf(&l.actions), &bar);
        for i in 0..toolbar::TOOLS {
            let cell = l.tool_cell(i);
            let active = i == self.tool && i != toolbar::TOOL_COLOR && i != toolbar::TOOL_UNDO;
            let hovered = self.hover == Some(Hit::Tool(i));
            if active || hovered {
                rt.FillRectangle(&rf(&cell), &on);
            }
            let icon = match i {
                toolbar::TOOL_TEXT => Icon::Text,
                toolbar::TOOL_PEN => Icon::Pen,
                toolbar::TOOL_SHAPE => Icon::Shape(self.shape),
                toolbar::TOOL_MOSAIC => Icon::Mosaic,
                toolbar::TOOL_COLOR => Icon::Color(if self.color == theme::DEFAULT_COLOR {
                    theme::DOT_RGB
                } else {
                    self.color
                }),
                _ => Icon::Undo,
            };
            let rgb = if (active || hovered) && i != toolbar::TOOL_COLOR {
                theme::BLUE
            } else {
                0xFFFFFF
            };
            icons::draw(
                &c,
                icon,
                &Frame {
                    cx: (cell.l + cell.r) / 2.0,
                    cy: (cell.t + cell.b) / 2.0,
                    unit,
                },
                rgb,
            );
            if i == toolbar::TOOL_SHAPE || i == toolbar::TOOL_COLOR {
                icons::corner_mark(&c, &rf(&cell), unit, 0xFFFFFF);
            }
        }
        for i in 0..toolbar::ACTIONS {
            let cell = l.action_cell(i);
            let hovered = self.hover == Some(Hit::Action(i));
            if hovered {
                rt.FillRectangle(&rf(&cell), &on);
            }
            let icon = [Icon::Close, Icon::Save, Icon::Copy, Icon::Ok][i];
            let rgb = if i == toolbar::ACT_OK {
                theme::OK_RGB
            } else if hovered {
                theme::BLUE
            } else {
                0xFFFFFF
            };
            icons::draw(
                &c,
                icon,
                &Frame {
                    cx: (cell.l + cell.r) / 2.0,
                    cy: (cell.t + cell.b) / 2.0,
                    unit,
                },
                rgb,
            );
        }
        self.paint_popup(&c, &l, unit);
        if self.tooltip {
            self.paint_tooltip(gfx);
        }
    }

    unsafe fn paint_popup(&self, c: &Ctx, l: &Layout, unit: f32) {
        let d = self.dpi;
        let rt = &self.rt;
        let Some(p) = l.popup_rect(self.popup, d) else {
            return;
        };
        let (Ok(white), Ok(shadow), Ok(hov)) = (
            rt.CreateSolidColorBrush(&color(0xFFFFFF, 1.0), None),
            rt.CreateSolidColorBrush(&color(0x000000, 0.3), None),
            rt.CreateSolidColorBrush(&color(theme::POPUP_HOVER_RGB, 1.0), None),
        ) else {
            return;
        };
        let sh = px(3.0, d);
        rt.FillRectangle(&rectf(p.l + sh, p.t + sh, p.r + sh, p.b + sh), &shadow);
        rt.FillRectangle(&rectf(p.l, p.t, p.r, p.b), &white);
        match self.popup {
            Popup::Shapes => {
                for (i, s) in SHAPES.iter().enumerate() {
                    let cell = l.popup_cell(Popup::Shapes, d, i).unwrap();
                    let on = *s == self.shape || self.hover == Some(Hit::Shape(i));
                    if on {
                        rt.FillRectangle(&rectf(cell.l, cell.t, cell.r, cell.b), &hov);
                    }
                    let f = Frame {
                        cx: (cell.l + cell.r) / 2.0,
                        cy: (cell.t + cell.b) / 2.0,
                        unit: unit * 0.95,
                    };
                    icons::draw(
                        c,
                        Icon::Shape(*s),
                        &f,
                        if on { theme::BLUE } else { 0x000000 },
                    );
                }
            }
            Popup::Colors => {
                let rad = px(theme::SWATCH_D, d) / 2.0;
                for (i, col) in theme::SWATCHES.iter().enumerate() {
                    let cell = l.popup_cell(Popup::Colors, d, i).unwrap();
                    let center = windows_numerics::Vector2 {
                        x: (cell.l + cell.r) / 2.0,
                        y: (cell.t + cell.b) / 2.0,
                    };
                    let sh_e = D2D1_ELLIPSE {
                        point: windows_numerics::Vector2 {
                            x: center.x,
                            y: center.y + 1.5,
                        },
                        radiusX: rad + 1.0,
                        radiusY: rad + 1.0,
                    };
                    rt.FillEllipse(&sh_e, &shadow);
                    if let Ok(b) = rt.CreateSolidColorBrush(&color(*col, 1.0), None) {
                        rt.FillEllipse(
                            &D2D1_ELLIPSE {
                                point: center,
                                radiusX: rad,
                                radiusY: rad,
                            },
                            &b,
                        );
                    }
                }
                let (Some((a, b, y)), Ok(div), Ok(maxb), Ok(cur)) = (
                    l.slider(d),
                    rt.CreateSolidColorBrush(&color(theme::DIVIDER_RGB, 1.0), None),
                    rt.CreateSolidColorBrush(&color(theme::SLIDER_MAX_RGB, 1.0), None),
                    rt.CreateSolidColorBrush(&color(self.color, 1.0), None),
                ) else {
                    return;
                };
                let mid = p.t + l.cell;
                rt.DrawLine(
                    windows_numerics::Vector2 { x: p.l, y: mid },
                    windows_numerics::Vector2 { x: p.r, y: mid },
                    &div,
                    1.0,
                    None,
                );
                rt.DrawLine(
                    windows_numerics::Vector2 { x: a, y },
                    windows_numerics::Vector2 { x: b, y },
                    &maxb,
                    px(2.0, d),
                    None,
                );
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: windows_numerics::Vector2 { x: a, y },
                        radiusX: px(2.0, d),
                        radiusY: px(2.0, d),
                    },
                    &maxb,
                );
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: windows_numerics::Vector2 { x: b, y },
                        radiusX: rad,
                        radiusY: rad,
                    },
                    &maxb,
                );
                let tx = toolbar::slider_pos(a, b, self.width);
                let thumb = D2D1_ELLIPSE {
                    point: windows_numerics::Vector2 { x: tx, y },
                    radiusX: px(17.0, d),
                    radiusY: px(17.0, d),
                };
                rt.FillEllipse(&thumb, &white);
                rt.DrawEllipse(&thumb, &div, px(1.5, d), None);
                let dot = px(self.width, d).max(px(4.0, d)) / 2.0 + px(2.0, d);
                rt.FillEllipse(
                    &D2D1_ELLIPSE {
                        point: windows_numerics::Vector2 { x: tx, y },
                        radiusX: dot,
                        radiusY: dot,
                    },
                    &cur,
                );
            }
            Popup::None => {}
        }
    }

    unsafe fn paint_tooltip(&self, gfx: &Gfx) {
        let text = match self.hover {
            Some(Hit::Tool(i)) => theme::TOOL_TIPS[i],
            Some(Hit::Action(i)) => theme::ACTION_TIPS[i],
            _ => return,
        };
        let d = self.dpi;
        let rt = &self.rt;
        let (tw, _) = annot::text_size(&gfx.dw, &gfx.tooltip, text);
        let (w, h) = (tw + px(16.0, d), px(30.0, d));
        let mut x = self.mouse.0 as f32 + px(12.0, d);
        let mut y = self.mouse.1 as f32 + px(20.0, d);
        x = x.min(self.frozen.w as f32 - w);
        y = y.min(self.frozen.h as f32 - h);
        let (Ok(bg), Ok(border), Ok(fg)) = (
            rt.CreateSolidColorBrush(&color(0xFFFFFF, 1.0), None),
            rt.CreateSolidColorBrush(&color(0xC8C8C8, 1.0), None),
            rt.CreateSolidColorBrush(&color(0x222222, 1.0), None),
        ) else {
            return;
        };
        let r = rectf(x, y, x + w, y + h);
        rt.FillRectangle(&r, &bg);
        rt.DrawRectangle(
            &rectf(x + 0.5, y + 0.5, x + w - 0.5, y + h - 0.5),
            &border,
            1.0,
            None,
        );
        let s = wide(text);
        rt.DrawText(
            &s,
            &gfx.tooltip,
            &rectf(x + px(8.0, d), y, x + w, y + h),
            &fg,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
    }
}

/// Sửa chuỗi đang gõ theo một ký tự WM_CHAR.
pub fn edit_char(text: &mut String, ch: u16) {
    match ch {
        0x0D => text.push('\n'),
        0x08 => {
            text.pop();
        }
        c if c < 0x20 => {}
        c => {
            if let Some(c) = char::from_u32(c as u32) {
                text.push(c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::edit_char;

    #[test]
    fn enter_newline_backspace_and_controls() {
        let mut t = String::new();
        for c in "abc".encode_utf16() {
            edit_char(&mut t, c);
        }
        edit_char(&mut t, 0x0D);
        edit_char(&mut t, 'X' as u16);
        edit_char(&mut t, 0x08);
        edit_char(&mut t, 0x03);
        edit_char(&mut t, 'ệ' as u16);
        assert_eq!(t, "abc\nệ");
    }
}
