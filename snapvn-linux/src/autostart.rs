//! Tự khởi động bằng tệp XDG trong `~/.config/autostart` (AD-20, REQ-115 đến 118).
//!
//! GNOME cũng bật tắt được tệp này ở Cài đặt > Apps, nên trạng thái luôn đọc lại từ tệp.

use crate::APP_ID;
use gtk4::glib;
use snapvn_core::theme;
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
    std::fs::write(path, entry(exe))
}

/// Phiên GNOME vừa chạy ứng dụng lúc đăng nhập (REQ-118). Công tắc của GNOME chép tệp `.desktop`
/// không có cờ `--autostart`, nên còn nhận ra qua đơn vị systemd mà GNOME đặt tiến trình vào.
pub fn at_login() -> bool {
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    from_login(std::env::args_os(), &cgroup)
}

fn from_login(mut args: impl Iterator<Item = std::ffi::OsString>, cgroup: &str) -> bool {
    args.any(|a| a == theme::AUTOSTART_ARG)
        || cgroup.lines().any(|l| l.ends_with("@autostart.service"))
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
    fn login_is_recognised_by_flag_or_unit() {
        let args = |a: &str| vec!["snapvn".into(), a.into()].into_iter();
        let unit =
            "0::/user.slice/app.slice/app-gnome-io.github.dev_snake.SnapVN@autostart.service";
        assert!(from_login(args("--autostart"), ""));
        assert!(from_login(args(""), unit));
        assert!(!from_login(
            args(""),
            "0::/user.slice/app.slice/snapvn.scope"
        ));
    }
}
