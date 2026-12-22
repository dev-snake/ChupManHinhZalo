//! Biểu tượng Khay, menu và thông báo (REQ-05..09, REQ-19, REQ-20).

use crate::theme;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{ERROR_SUCCESS, HWND, POINT};
use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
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

/// Ô vuông viền nét đứt cạnh `s` px: mỗi cạnh có hai góc và một vạch giữa.
fn on_dash(x: i32, y: i32, s: i32, stroke: i32) -> bool {
    let part = |k: f32| (s as f32 * k / 14.0).round() as i32;
    let (leg, gap) = (part(3.0), part(2.0));
    let edge = |a: i32| a < stroke || a >= s - stroke;
    let dash = |a: i32| {
        let a = a.min(s - 1 - a); // đối xứng
        a < leg || a >= leg + gap
    };
    let inside = (0..s).contains(&x) && (0..s).contains(&y);
    inside && ((edge(x) && dash(y)) || (edge(y) && dash(x)))
}

/// Icon một màu, không nền, `n`x`n` BGRA: chỉ có viền nét đứt.
pub fn tray_pixels(n: i32, light: bool) -> Vec<u8> {
    let m = (n as f32 / 16.0).round() as i32;
    let stroke = (n as f32 / 11.0).round() as i32;
    let v = if light { 0 } else { 255 };
    let at = |i| (i % n - m, i / n - m);
    (0..n * n)
        .flat_map(|i| {
            let (x, y) = at(i);
            [v, v, v, 255 * on_dash(x, y, n - 2 * m, stroke) as u8]
        })
        .collect()
}

/// Icon cửa sổ: cùng viền nét đứt, màu đen trên ô trắng bo góc, để nhìn rõ trên mọi nền.
pub fn app_pixels(n: i32) -> Vec<u8> {
    let m = (n as f32 / 5.0).round() as i32;
    let stroke = (n as f32 / 16.0).round().max(1.0) as i32;
    let rad = n as f32 / 5.0;
    let far = |a: i32| {
        let a = a as f32 + 0.5;
        a - a.clamp(rad, n as f32 - rad)
    };
    (0..n * n)
        .flat_map(|i| {
            let (x, y) = (i % n, i / n);
            let a = (rad + 0.5 - far(x).hypot(far(y))).clamp(0.0, 1.0);
            let v = if on_dash(x - m, y - m, n - 2 * m, stroke) {
                0x1F
            } else {
                0xFF
            };
            [v, v, v, (a * 255.0) as u8]
        })
        .collect()
}

/// Thanh tác vụ đang ở giao diện sáng. Không đọc được thì coi là tối, như mặc định của Windows.
fn light_taskbar() -> bool {
    let (mut v, mut len) = (0u32, 4u32);
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut u32 as _),
            Some(&mut len),
        )
    };
    r == ERROR_SUCCESS && v != 0
}

fn small_size() -> i32 {
    unsafe { GetSystemMetrics(SM_CXSMICON) }.max(16)
}

pub fn app_icon() -> HICON {
    let n = small_size() * 2;
    make_icon(n, &app_pixels(n))
}

fn tray_icon() -> HICON {
    let n = small_size();
    make_icon(n, &tray_pixels(n, light_taskbar()))
}

fn make_icon(n: i32, px: &[u8]) -> HICON {
    unsafe {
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
    d.hIcon = tray_icon();
    copy_into(&mut d.szTip, tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
        let _ = DestroyIcon(d.hIcon); // Shell giữ bản sao
    }
}

/// Đổi màu icon theo giao diện sáng hay tối của thanh tác vụ.
pub fn refresh_icon(hwnd: HWND) {
    let mut d = data(hwnd);
    d.uFlags = NIF_ICON;
    d.hIcon = tray_icon();
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
        let _ = DestroyIcon(d.hIcon);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dashed_square_is_symmetric_with_open_gaps() {
        for n in [16, 20, 24, 32, 48] {
            let px = tray_pixels(n, false);
            let on = |x: i32, y: i32| px[((y * n + x) * 4 + 3) as usize] == 255;
            for y in 0..n {
                for x in 0..n {
                    assert_eq!(on(x, y), on(n - 1 - x, y));
                    assert_eq!(on(x, y), on(y, x));
                }
            }
            // Cạnh trên: góc, hở, vạch giữa, hở, góc.
            let m = (n as f32 / 16.0).round() as i32;
            let row: Vec<bool> = (0..n).map(|x| on(x, m)).collect();
            let runs = row.windows(2).filter(|w| !w[0] && w[1]).count();
            assert_eq!(runs, 3, "cỡ {n}");
            assert!(!on(n / 2, n / 2));
        }
    }
}
