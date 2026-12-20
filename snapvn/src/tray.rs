//! Biểu tượng Khay, menu và thông báo (REQ-05..09, REQ-19, REQ-20).

use crate::theme;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 1;
pub const ID_SNAP: usize = 1;
pub const ID_SETTINGS: usize = 2;
pub const ID_QUIT: usize = 3;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn copy_into(dst: &mut [u16], s: &str) {
    let w: Vec<u16> = s.encode_utf16().take(dst.len() - 1).collect();
    dst[..w.len()].copy_from_slice(&w);
    dst[w.len()] = 0;
}

/// Vẽ icon khung ngắm trên nền vuông bo góc #0F7B6C (INV-4), 32x32 BGRA.
pub fn icon_pixels(n: i32) -> Vec<u8> {
    let (r, g, b) = (
        (theme::TRAY_RGB >> 16) as u8,
        (theme::TRAY_RGB >> 8) as u8,
        theme::TRAY_RGB as u8,
    );
    let s = n as f32 / 20.0;
    let mut px = vec![0u8; (n * n * 4) as usize];
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            let rad = 4.0;
            let (cx, cy) = (
                fx.clamp(1.5 + rad, 18.5 - rad),
                fy.clamp(1.5 + rad, 18.5 - rad),
            );
            let inside = (fx - cx).powi(2) + (fy - cy).powi(2) <= rad * rad
                && (1.5..=18.5).contains(&fx)
                && (1.5..=18.5).contains(&fy);
            if !inside {
                continue;
            }
            let near = |a: f32, b: f32| (a - b).abs() <= 0.9;
            let corner = |a: f32, b: f32, lo: f32, hi: f32| {
                (near(a, lo) || near(a, hi))
                    && ((b >= lo - 0.9 && b <= lo + 3.0) || (b >= hi - 3.0 && b <= hi + 0.9))
            };
            let white = corner(fx, fy, 5.0, 15.0)
                || corner(fy, fx, 5.0, 15.0)
                || (fx - 10.0).powi(2) + (fy - 10.0).powi(2) <= 4.0;
            let i = ((y * n + x) * 4) as usize;
            px[i..i + 4].copy_from_slice(&if white {
                [255, 255, 255, 255]
            } else {
                [b, g, r, 255]
            });
        }
    }
    px
}

pub fn app_icon() -> HICON {
    make_icon()
}

fn make_icon() -> HICON {
    unsafe {
        let n = GetSystemMetrics(SM_CXSMICON).max(16) * 2;
        let px = icon_pixels(n);
        let color = CreateBitmap(n, n, 1, 32, Some(px.as_ptr() as _));
        let mask = CreateBitmap(n, n, 1, 1, None);
        let info = ICONINFO {
            fIcon: true.into(),
            hbmMask: mask,
            hbmColor: color,
            ..Default::default()
        };
        let icon = CreateIconIndirect(&info).unwrap_or_default();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }
}

fn data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}

pub fn add(hwnd: HWND, tip: &str) {
    let mut d = data(hwnd);
    d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    d.uCallbackMessage = WM_TRAY;
    d.hIcon = make_icon();
    copy_into(&mut d.szTip, tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
    }
}

pub fn set_tip(hwnd: HWND, tip: &str) {
    let mut d = data(hwnd);
    d.uFlags = NIF_TIP;
    copy_into(&mut d.szTip, tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
    }
}

pub fn remove(hwnd: HWND) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data(hwnd));
    }
}

/// Thông báo Windows, không giành focus.
pub fn notify(hwnd: HWND, text: &str) {
    let mut d = data(hwnd);
    d.uFlags = NIF_INFO;
    d.dwInfoFlags = NIIF_NONE;
    copy_into(&mut d.szInfoTitle, theme::APP_NAME);
    copy_into(&mut d.szInfo, text);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
    }
}

pub fn show_menu(hwnd: HWND, hotkey_name: &str) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let snap = wide(&format!("{}\t{}", theme::MENU_SNAP, hotkey_name));
        let settings = wide(theme::MENU_SETTINGS);
        let quit = wide(theme::MENU_QUIT);
        let _ = AppendMenuW(menu, MF_STRING, ID_SNAP, PCWSTR(snap.as_ptr()));
        let _ = AppendMenuW(menu, MF_STRING, ID_SETTINGS, PCWSTR(settings.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, PCWSTR(quit.as_ptr()));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, None, hwnd, None);
        let _ = PostMessageW(Some(hwnd), WM_NULL, Default::default(), Default::default());
        let _ = DestroyMenu(menu);
    }
}
