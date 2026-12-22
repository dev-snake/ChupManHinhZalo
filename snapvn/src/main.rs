#![cfg_attr(not(test), windows_subsystem = "windows")]

mod annot;
mod autostart;
mod capture;
mod config;
mod icons;
mod output;
mod overlay;
mod save;
mod settings;
mod tray;

use output::Image;
use overlay::{Action, Gfx, Overlay};
use snapvn_core::{geom, theme, toolbar};
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const MSG_CLASS: PCWSTR = w!("SnapVN.Msg");
const HOTKEY_ID: i32 = 1;

struct App {
    hwnd: HWND,
    gfx: Gfx,
    hotkey: config::Hotkey,
    dpi: u32,
    #[cfg(feature = "timing")]
    t0: Option<i64>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static OVERLAY: RefCell<Option<Overlay>> = const { RefCell::new(None) };
}

fn app_hwnd() -> HWND {
    APP.with(|a| a.borrow().as_ref().map(|a| a.hwnd).unwrap_or_default())
}

fn notify(text: &str) {
    tray::notify(app_hwnd(), text);
}

fn register_hotkey(hwnd: HWND, hk: &config::Hotkey) -> bool {
    let mut mods = MOD_NOREPEAT;
    if hk.ctrl {
        mods |= MOD_CONTROL;
    }
    if hk.alt {
        mods |= MOD_ALT;
    }
    if hk.shift {
        mods |= MOD_SHIFT;
    }
    unsafe { RegisterHotKey(Some(hwnd), HOTKEY_ID, mods, hk.key as u32).is_ok() }
}

fn tip_index() -> usize {
    let mut t = 0i64;
    unsafe {
        let _ = windows::Win32::System::Performance::QueryPerformanceCounter(&mut t);
    }
    (t as usize / 7) % theme::TIPS.len()
}

/// Bắt đầu một lần chụp (REQ-24, REQ-81, REQ-86).
fn snap() {
    if OVERLAY.with(|o| o.borrow().is_some()) {
        return;
    }
    let Some(frozen) = capture::grab() else {
        notify(theme::MSG_CAPTURE_FAIL);
        return;
    };
    let created = APP.with(|a| {
        let a = a.borrow();
        let a = a.as_ref()?;
        Overlay::create(&a.gfx, frozen, a.dpi, theme::TIPS[tip_index()]).ok()
    });
    match created {
        Some(ov) => {
            let hwnd = ov.hwnd;
            OVERLAY.with(|o| *o.borrow_mut() = Some(ov));
            overlay::show(hwnd);
            unsafe {
                let _ = windows::Win32::Graphics::Gdi::UpdateWindow(hwnd);
            }
        }
        None => notify(theme::MSG_CAPTURE_FAIL),
    }
}

/// Ghép Ảnh kết quả từ Lớp phủ đang mở; không giữ borrow khi trả về.
fn compose() -> Option<(Image, HWND, u32)> {
    APP.with(|a| {
        let a = a.try_borrow().ok()?;
        let gfx = &a.as_ref()?.gfx;
        OVERLAY.with(|o| {
            let mut o = o.try_borrow_mut().ok()?;
            let ov = o.as_mut()?;
            Some((ov.compose(gfx)?, ov.hwnd, ov.dpi()))
        })
    })
}

/// Copy, nút ✓, Enter (REQ-70..73, REQ-85).
fn copy_out() {
    let Some((img, _, _)) = compose() else { return };
    if output::to_clipboard(app_hwnd(), &img) {
        close_overlay();
    } else {
        notify(theme::MSG_CLIPBOARD_FAIL);
    }
}

fn set_modal(on: bool) {
    OVERLAY.with(|o| {
        if let Some(ov) = o.borrow_mut().as_mut() {
            ov.modal = on;
        }
    });
}

/// Lưu PNG (REQ-75..79, REQ-84). Hộp thoại chạy khi không giữ borrow.
fn save_out() {
    let Some(hwnd) = OVERLAY.with(|o| o.borrow().as_ref().map(|ov| ov.hwnd)) else {
        return;
    };
    set_modal(true);
    let path = save::ask_path(hwnd);
    set_modal(false);
    unsafe {
        let _ = SetForegroundWindow(hwnd);
    }
    let Some(path) = path else { return };
    let Some((img, _, dpi)) = compose() else {
        return;
    };
    match save::write_png(&path, &img, dpi) {
        Ok(()) => close_overlay(),
        Err(e) => notify(&theme::save_failed(
            e.message().trim_end_matches(['.', '\r', '\n']),
        )),
    }
}

/// Đóng Lớp phủ và giải phóng Ảnh đóng băng (REQ-80, REQ-83).
fn close_overlay() {
    if let Some(ov) = OVERLAY.with(|o| o.try_borrow_mut().ok().and_then(|mut o| o.take())) {
        let hwnd = ov.hwnd;
        drop(ov);
        unsafe {
            let _ = DestroyWindow(hwnd);
            // Trả bộ nhớ của ảnh và tài nguyên GPU về hệ điều hành (REQ-80, REQ-88).
            let _ = windows::Win32::System::Threading::SetProcessWorkingSetSize(
                windows::Win32::System::Threading::GetCurrentProcess(),
                usize::MAX,
                usize::MAX,
            );
        }
    }
}

#[cfg(feature = "timing")]
fn qpc() -> i64 {
    let mut t = 0i64;
    unsafe {
        let _ = windows::Win32::System::Performance::QueryPerformanceCounter(&mut t);
    }
    t
}

#[cfg(feature = "timing")]
fn log_timing() {
    use std::io::Write;
    let Some(t0) = APP.with(|a| a.borrow_mut().as_mut().and_then(|a| a.t0.take())) else {
        return;
    };
    let mut f = 0i64;
    unsafe {
        let _ = windows::Win32::System::Performance::QueryPerformanceFrequency(&mut f);
    }
    let ms = (qpc() - t0) as f64 * 1000.0 / f as f64;
    if let Some(dir) =
        std::env::var_os("LOCALAPPDATA").map(|d| std::path::PathBuf::from(d).join("SnapVN"))
    {
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("timing.log"))
        {
            let _ = writeln!(file, "{ms:.1}");
        }
    }
}

unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let action = APP.with(|a| {
            let a = a.try_borrow().ok()?;
            let gfx = &a.as_ref()?.gfx;
            OVERLAY.with(|o| {
                let mut o = o.try_borrow_mut().ok()?;
                let ov = o.as_mut().filter(|ov| ov.hwnd == hwnd)?;
                let painted = msg == WM_PAINT && ov.first_paint;
                let act = ov.handle(gfx, msg, wp, lp);
                if painted {
                    ov.first_paint = false;
                }
                Some((act, painted))
            })
        });
        match action {
            Some((Some(act), _painted)) => {
                #[cfg(feature = "timing")]
                if _painted {
                    log_timing();
                }
                match act {
                    Action::None => {}
                    Action::Close => close_overlay(),
                    Action::Copy => copy_out(),
                    Action::Save => save_out(),
                    #[cfg(feature = "fault")]
                    Action::Fault => panic!("fault injection"),
                }
                Some(LRESULT(0))
            }
            _ => None,
        }
    }));
    match result {
        Ok(Some(r)) => r,
        Ok(None) => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
        Err(_) => {
            close_overlay();
            LRESULT(0)
        }
    }
}

unsafe extern "system" fn msg_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY if wp.0 as i32 == HOTKEY_ID => {
            #[cfg(feature = "timing")]
            APP.with(|a| {
                if let Some(a) = a.borrow_mut().as_mut() {
                    a.t0 = Some(qpc());
                }
            });
            snap();
        }
        WM_SETTINGCHANGE => tray::refresh_icon(hwnd),
        tray::WM_TRAY => match (lp.0 & 0xFFFF) as u32 {
            WM_LBUTTONUP => snap(),
            WM_RBUTTONUP | WM_CONTEXTMENU => {
                let name = APP.with(|a| {
                    a.borrow()
                        .as_ref()
                        .map(|a| a.hotkey.name())
                        .unwrap_or_default()
                });
                tray::show_menu(hwnd, &name);
            }
            _ => {}
        },
        WM_COMMAND => match wp.0 & 0xFFFF {
            tray::ID_SNAP => snap(),
            tray::ID_SETTINGS => {
                let cur = APP.with(|a| a.borrow().as_ref().map(|a| (a.hotkey, a.dpi)));
                if let Some((hk, dpi)) = cur {
                    settings::open(hk, autostart::is_enabled(), dpi, apply_settings);
                }
            }
            tray::ID_QUIT => unsafe {
                let _ = DestroyWindow(hwnd);
            },
            _ => {}
        },
        WM_COPYDATA => {
            let name = APP.with(|a| {
                a.borrow()
                    .as_ref()
                    .map(|a| a.hotkey.name())
                    .unwrap_or_default()
            });
            notify(&theme::running(&name));
        }
        WM_DESTROY => unsafe {
            close_overlay();
            tray::remove(hwnd);
            let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
            PostQuitMessage(0);
        },
        _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
    LRESULT(0)
}

/// Áp dụng Phím chụp mới và công tắc khởi động (REQ-12, REQ-14, REQ-15, REQ-18, REQ-22, REQ-23).
fn apply_settings(hk: config::Hotkey, boot: bool) -> Result<(), String> {
    let Some((hwnd, old)) = APP.with(|a| a.borrow().as_ref().map(|a| (a.hwnd, a.hotkey))) else {
        return Err(String::new());
    };
    if hk != old {
        unsafe {
            let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
        }
        if !register_hotkey(hwnd, &hk) {
            register_hotkey(hwnd, &old);
            return Err(theme::err_taken(&hk.name()));
        }
    }
    let prev_boot = autostart::is_enabled();
    let saved = autostart::set(boot).and_then(|_| config::save(&config::Config { hotkey: hk }));
    if let Err(e) = saved {
        // Lỗi ghi: trả lại phím cũ và công tắc cũ để không áp dụng nửa chừng (REQ-15).
        if hk != old {
            unsafe {
                let _ = UnregisterHotKey(Some(hwnd), HOTKEY_ID);
            }
            register_hotkey(hwnd, &old);
        }
        let _ = autostart::set(prev_boot);
        return Err(e);
    }
    APP.with(|a| {
        if let Some(a) = a.borrow_mut().as_mut() {
            a.hotkey = hk;
        }
    });
    tray::set_tip(hwnd, &format!("SnapVN — {}", hk.name()));
    notify(&theme::hotkey_saved(&hk.name(), boot));
    Ok(())
}

/// Báo cho bản đang chạy rồi thoát (REQ-02, AD-9).
fn signal_running_instance() {
    unsafe {
        if let Ok(other) = FindWindowW(MSG_CLASS, None) {
            let cds = COPYDATASTRUCT {
                dwData: 1,
                cbData: 0,
                lpData: std::ptr::null_mut(),
            };
            SendMessageW(
                other,
                WM_COPYDATA,
                Some(WPARAM(0)),
                Some(LPARAM(&cds as *const _ as isize)),
            );
        }
    }
}

fn main() -> windows::core::Result<()> {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
        );
        let _mutex = CreateMutexW(None, true, w!("Local\\SnapVN.Singleton"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            signal_running_instance();
            return Ok(());
        }
        let inst = GetModuleHandleW(None)?;
        for (name, proc) in [
            (
                MSG_CLASS,
                msg_proc as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
            ),
            (overlay::CLASS, overlay_proc),
        ] {
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(proc),
                hInstance: inst.into(),
                lpszClassName: name,
                hCursor: LoadCursorW(None, IDC_CROSS)?,
                ..Default::default()
            };
            RegisterClassExW(&wc);
        }
        // Cửa sổ ẩn thường (không phải message-only) để FindWindowW và TrackPopupMenu dùng được.
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            MSG_CLASS,
            w!("SnapVN"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(inst.into()),
            None,
        )?;
        let dpi = GetDpiForSystem();
        let cfg = config::load();
        APP.with(|a| {
            *a.borrow_mut() = Some(App {
                hwnd,
                gfx: Gfx::new(dpi)?,
                hotkey: cfg.hotkey,
                dpi,
                #[cfg(feature = "timing")]
                t0: None,
            });
            Ok::<_, windows::core::Error>(())
        })?;
        tray::add(hwnd, &format!("SnapVN — {}", cfg.hotkey.name()));
        let auto = std::env::args().any(|a| a == theme::AUTOSTART_ARG);
        if !register_hotkey(hwnd, &cfg.hotkey) {
            notify(&theme::hotkey_taken(&cfg.hotkey.name()));
        } else if !auto {
            notify(&theme::running(&cfg.hotkey.name()));
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let dlg = settings::hwnd();
            if !dlg.0.is_null() && IsDialogMessageW(dlg, &msg).as_bool() {
                continue;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        Ok(())
    }
}
