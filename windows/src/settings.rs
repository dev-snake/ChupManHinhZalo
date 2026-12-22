//! Cửa sổ Cài đặt: đổi Phím chụp và công tắc khởi động cùng Windows (REQ-10..16, REQ-21).

use crate::config::Hotkey;
use crate::theme;
use std::cell::Cell;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::{
    CheckDlgButton, IsDlgButtonChecked, BST_CHECKED, BST_UNCHECKED, EM_LIMITTEXT,
};
use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows::Win32::UI::WindowsAndMessaging::*;

const CLASS: PCWSTR = w!("SnapVN.Settings");
const ID_CTRL: i32 = 101;
const ID_ALT: i32 = 102;
const ID_SHIFT: i32 = 103;
const ID_KEY: i32 = 104;
const ID_ERR: i32 = 105;
const ID_BOOT: i32 = 106;
const ID_CLOSE: i32 = 107;
const ID_SAVE: i32 = 108;

/// Áp dụng cài đặt; trả về lỗi để hiện ở dòng đỏ.
pub type Apply = fn(Hotkey, bool) -> Result<(), String>;

thread_local! {
    static WND: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static FONT: Cell<HFONT> = const { Cell::new(HFONT(std::ptr::null_mut())) };
    static APPLY: Cell<Option<Apply>> = const { Cell::new(None) };
    static ICON: Cell<HICON> = const { Cell::new(HICON(std::ptr::null_mut())) };
}

pub fn hwnd() -> HWND {
    WND.with(|w| w.get())
}

/// Kiểm ô nhập (REQ-13, REQ-16).
pub fn validate(ctrl: bool, alt: bool, shift: bool, text: &str) -> Result<Hotkey, &'static str> {
    let key = text
        .trim()
        .chars()
        .next()
        .map(|c| c.to_ascii_uppercase())
        .filter(|c| c.is_ascii_alphanumeric());
    let Some(key) = key else {
        return Err(theme::ERR_NO_KEY);
    };
    if !ctrl && !alt {
        return Err(theme::ERR_NEED_MOD);
    }
    Ok(Hotkey {
        ctrl,
        alt,
        shift,
        key,
    })
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[allow(clippy::too_many_arguments)]
unsafe fn child(
    parent: HWND,
    class: PCWSTR,
    text: &str,
    style: WINDOW_STYLE,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    id: i32,
    s: f32,
) -> HWND {
    let t = wide(text);
    let inst = GetModuleHandleW(None).ok();
    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        class,
        PCWSTR(t.as_ptr()),
        WS_CHILD | WS_VISIBLE | style,
        (x as f32 * s) as i32,
        (y as f32 * s) as i32,
        (w as f32 * s) as i32,
        (h as f32 * s) as i32,
        Some(parent),
        Some(HMENU(id as usize as _)),
        inst.map(|i| i.into()),
        None,
    )
    .unwrap_or_default();
    SendMessageW(
        hwnd,
        WM_SETFONT,
        Some(WPARAM(FONT.with(|f| f.get()).0 as usize)),
        Some(LPARAM(1)),
    );
    hwnd
}

unsafe fn checked(parent: HWND, id: i32) -> bool {
    IsDlgButtonChecked(parent, id) == BST_CHECKED.0
}

unsafe fn set_check(parent: HWND, id: i32, on: bool) {
    let _ = CheckDlgButton(parent, id, if on { BST_CHECKED } else { BST_UNCHECKED });
}

unsafe fn set_error(parent: HWND, text: &str) {
    let t = wide(text);
    let _ = SetDlgItemTextW(parent, ID_ERR, PCWSTR(t.as_ptr()));
}

unsafe fn save(hwnd: HWND) {
    let mut buf = [0u16; 8];
    let n = GetDlgItemTextW(hwnd, ID_KEY, &mut buf) as usize;
    let text = String::from_utf16_lossy(&buf[..n]);
    let result = validate(
        checked(hwnd, ID_CTRL),
        checked(hwnd, ID_ALT),
        checked(hwnd, ID_SHIFT),
        &text,
    )
    .map_err(str::to_string)
    .and_then(|hk| {
        let apply = APPLY.with(|a| a.get()).ok_or_else(String::new)?;
        apply(hk, checked(hwnd, ID_BOOT))
    });
    match result {
        Ok(()) => {
            let _ = DestroyWindow(hwnd);
        }
        Err(e) => set_error(hwnd, &e),
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_COMMAND => match (wp.0 & 0xFFFF) as i32 {
            ID_SAVE | 1 => save(hwnd),
            ID_CLOSE | 2 => {
                let _ = DestroyWindow(hwnd);
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        },
        WM_CTLCOLORSTATIC => {
            let hdc = HDC(wp.0 as _);
            let ctl = HWND(lp.0 as _);
            if GetDlgCtrlID(ctl) == ID_ERR {
                let c = theme::ERR_RGB;
                SetTextColor(
                    hdc,
                    COLORREF(((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF)),
                );
            }
            SetBkMode(hdc, TRANSPARENT);
            return LRESULT(GetSysColorBrush(COLOR_WINDOW).0 as isize);
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
        }
        WM_DESTROY => {
            WND.with(|w| w.set(HWND(std::ptr::null_mut())));
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    LRESULT(0)
}

/// Mở Cửa sổ Cài đặt, hoặc đưa cửa sổ đang mở lên trước (REQ-10).
pub fn open(current: Hotkey, boot: bool, dpi: u32, apply: Apply) {
    unsafe {
        let existing = hwnd();
        if !existing.0.is_null() {
            let _ = SetForegroundWindow(existing);
            return;
        }
        APPLY.with(|a| a.set(Some(apply)));
        let Ok(inst) = GetModuleHandleW(None) else {
            return;
        };
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: inst.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hbrBackground: GetSysColorBrush(COLOR_WINDOW),
            hIcon: ICON.with(|i| {
                if i.get().is_invalid() {
                    i.set(crate::tray::app_icon());
                }
                i.get()
            }),
            ..Default::default()
        };
        RegisterClassExW(&wc);
        if FONT.with(|f| f.get()).0.is_null() {
            let h = -(9 * dpi as i32 / 72);
            let f = CreateFontW(
                h,
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Segoe UI"),
            );
            FONT.with(|c| c.set(f));
        }
        let s = dpi as f32 / 96.0;
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: (380.0 * s) as i32,
            bottom: (190.0 * s) as i32,
        };
        let _ = AdjustWindowRectEx(&mut rc, style, false, WS_EX_DLGMODALFRAME);
        let (w, h) = (rc.right - rc.left, rc.bottom - rc.top);
        let (sw, sh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let title = wide(theme::SETTINGS_TITLE);
        let Ok(hwnd) = CreateWindowExW(
            WS_EX_DLGMODALFRAME,
            CLASS,
            PCWSTR(title.as_ptr()),
            style,
            (sw - w) / 2,
            (sh - h) / 2,
            w,
            h,
            None,
            None,
            Some(inst.into()),
            None,
        ) else {
            return;
        };
        WND.with(|c| c.set(hwnd));
        let btn = w!("BUTTON");
        let chk = WINDOW_STYLE(BS_AUTOCHECKBOX as u32) | WS_TABSTOP;
        child(
            hwnd,
            w!("STATIC"),
            theme::LBL_HOTKEY,
            WINDOW_STYLE(0),
            16,
            14,
            340,
            20,
            0,
            s,
        );
        child(
            hwnd,
            btn,
            "Ctrl",
            chk | WS_GROUP,
            16,
            40,
            60,
            22,
            ID_CTRL,
            s,
        );
        child(hwnd, btn, "Alt", chk, 82, 40, 52, 22, ID_ALT, s);
        child(hwnd, btn, "Shift", chk, 140, 40, 62, 22, ID_SHIFT, s);
        child(
            hwnd,
            w!("STATIC"),
            "+",
            WINDOW_STYLE(0),
            208,
            42,
            14,
            20,
            0,
            s,
        );
        let key = child(
            hwnd,
            w!("EDIT"),
            &current.key.to_string(),
            WS_BORDER | WS_TABSTOP | WINDOW_STYLE((ES_UPPERCASE | ES_CENTER) as u32),
            226,
            39,
            40,
            24,
            ID_KEY,
            s,
        );
        SendMessageW(key, EM_LIMITTEXT, Some(WPARAM(1)), None);
        child(
            hwnd,
            w!("STATIC"),
            "",
            WINDOW_STYLE(0),
            16,
            70,
            350,
            36,
            ID_ERR,
            s,
        );
        child(
            hwnd,
            btn,
            theme::LBL_BOOT,
            chk,
            16,
            110,
            340,
            22,
            ID_BOOT,
            s,
        );
        child(
            hwnd,
            btn,
            theme::BTN_CLOSE,
            WS_TABSTOP | WINDOW_STYLE(BS_PUSHBUTTON as u32),
            186,
            148,
            86,
            28,
            ID_CLOSE,
            s,
        );
        child(
            hwnd,
            btn,
            theme::BTN_SAVE,
            WS_TABSTOP | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
            280,
            148,
            86,
            28,
            ID_SAVE,
            s,
        );
        set_check(hwnd, ID_CTRL, current.ctrl);
        set_check(hwnd, ID_ALT, current.alt);
        set_check(hwnd, ID_SHIFT, current.shift);
        set_check(hwnd, ID_BOOT, boot);
        let _ = EnableWindow(hwnd, true);
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_rules() {
        assert_eq!(
            validate(true, true, false, "x"),
            Ok(Hotkey {
                ctrl: true,
                alt: true,
                shift: false,
                key: 'X'
            })
        );
        assert_eq!(validate(false, false, true, "X"), Err(theme::ERR_NEED_MOD));
        assert_eq!(validate(true, false, false, ""), Err(theme::ERR_NO_KEY));
        assert_eq!(validate(true, false, false, "-"), Err(theme::ERR_NO_KEY));
        assert_eq!(
            validate(false, true, false, "7").map(|h| h.name()),
            Ok("Alt+7".to_string())
        );
    }
}
