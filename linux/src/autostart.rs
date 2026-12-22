//! Tự khởi động bằng tệp XDG trong `~/.config/autostart` (AD-20, REQ-115 đến 118).
//!
//! GNOME cũng bật tắt được tệp này ở Cài đặt > Apps, nên trạng thái luôn đọc lại từ tệp.

use crate::APP_ID;
use gtk4::glib;
use snapvn_core::theme;
use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

fn path() -> PathBuf {
    glib::user_config_dir()
        .join("autostart")
        .join(format!("{APP_ID}.desktop"))
}

/// Tệp còn đó nghĩa là bật, trừ khi GNOME đánh dấu tắt trong tệp.
fn on(text: &str) -> bool {
    !text.lines().any(|l| {
        let Some((k, v)) = l.split_once('=') else {
            return false;
        };
        matches!(
            (k.trim(), v.trim()),
            ("Hidden", "true") | ("X-GNOME-Autostart-enabled", "false")
        )
    })
}

pub fn enabled() -> bool {
    std::fs::read_to_string(path()).is_ok_and(|t| on(&t))
}

/// Đặt một đối số của `Exec` trong ngoặc kép theo Desktop Entry Specification.
fn quote(s: &str) -> String {
    let mut q = String::from("\"");
    for c in s.chars() {
        if matches!(c, '"' | '`' | '$' | '\\') {
            q.push_str("\\\\"); // thoát hai lớp: trong chuỗi của tệp rồi trong ngoặc kép
        }
        if c == '\\' {
            q.push('\\'); // dấu gạch chéo ngược thành bốn
        }
        if c == '%' {
            q.push('%');
        }
        q.push(c);
    }
    q.push('"');
    q
}

fn entry(exe: &str) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={} {}\nTryExec={exe}\nIcon={APP_ID}\n\
         X-GNOME-Autostart-enabled=true\n",
        theme::APP_NAME,
        quote(exe),
        theme::AUTOSTART_ARG,
    )
}

pub fn set(enabled: bool) -> Result<(), String> {
    write(&path(), enabled).map_err(|e| match e.kind() {
        ErrorKind::PermissionDenied => "không có quyền ghi vào thư mục autostart".into(),
        ErrorKind::StorageFull => "ổ đĩa đã đầy".into(),
        _ => e.to_string(),
    })
}

fn write(path: &Path, enabled: bool) -> std::io::Result<()> {
    if !enabled {
        return match std::fs::remove_file(path) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    let exe = std::env::current_exe()?;
    let exe = exe.to_string_lossy();
    // Tệp chạy vừa bị thay khi đang chạy thì Linux thêm ` (deleted)` vào đường dẫn.
    let exe = exe.strip_suffix(" (deleted)").unwrap_or(&exe);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Ghi dở (ổ đầy) thì bỏ tệp, kẻo công tắc vẫn đọc ra bật.
    std::fs::write(path, entry(exe)).inspect_err(|_| {
        let _ = std::fs::remove_file(path);
    })
}

/// Phiên GNOME vừa chạy ứng dụng lúc đăng nhập (REQ-118). Công tắc của GNOME chép tệp `.desktop`
/// không có cờ `--autostart`, nên còn nhận ra qua biến mà GIO đặt khi chạy một tệp `.desktop`.
/// GNOME 50 đặt cả ứng dụng tự khởi động vào `.scope` như khi mở từ dock, nên cgroup không giúp được.
pub fn at_login() -> bool {
    std::env::args_os().any(|a| a == theme::AUTOSTART_ARG)
        || from_autostart(
            std::env::var_os("GIO_LAUNCHED_DESKTOP_FILE").as_deref(),
            std::env::var_os("GIO_LAUNCHED_DESKTOP_FILE_PID").as_deref(),
            std::process::id(),
        )
}

fn from_autostart(file: Option<&OsStr>, pid: Option<&OsStr>, me: u32) -> bool {
    // Tiến trình con thừa hưởng hai biến này, nên mã tiến trình phải đúng là của mình.
    let mine = pid.and_then(OsStr::to_str).and_then(|p| p.parse().ok()) == Some(me);
    mine && file.is_some_and(|f| {
        let dir = Path::new(f).parent();
        dir.is_some_and(|d| d.ends_with("autostart"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_off_only_when_marked() {
        assert!(on(&entry("/usr/bin/snapvn")));
        assert!(on("[Desktop Entry]\nExec=snapvn\n"));
        assert!(!on("Hidden=true"));
        assert!(!on("X-GNOME-Autostart-enabled = false"));
    }

    #[test]
    fn exec_is_quoted() {
        let e = entry("/home/a b/50%/snapvn");
        assert!(e.contains("\nExec=\"/home/a b/50%%/snapvn\" --autostart\n"));
        assert!(e.contains("\nTryExec=/home/a b/50%/snapvn\n"));
        assert_eq!(quote("a$b"), "\"a\\\\$b\"");
        assert_eq!(quote("a\\b"), "\"a\\\\\\\\b\"");
    }

    #[test]
    fn switching_writes_then_removes_the_file() {
        let dir = std::env::temp_dir().join(format!("snapvn-as-{}", std::process::id()));
        let p = dir.join("autostart/a.desktop");
        write(&p, false).unwrap(); // chưa có tệp: không lỗi
        write(&p, true).unwrap();
        assert!(on(&std::fs::read_to_string(&p).unwrap()));
        write(&p, false).unwrap();
        assert!(!p.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn login_is_recognised_by_the_launched_file() {
        let auto = OsStr::new("/home/a/.config/autostart/a.desktop");
        let menu = OsStr::new("/usr/share/applications/a.desktop");
        let me = OsStr::new("42");
        assert!(from_autostart(Some(auto), Some(me), 42));
        assert!(!from_autostart(Some(auto), Some(me), 43));
        assert!(!from_autostart(Some(menu), Some(me), 42));
        assert!(!from_autostart(None, None, 42));
    }
}
