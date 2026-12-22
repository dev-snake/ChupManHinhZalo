//! Tệp trạng thái `~/.local/state/snapvn/state.toml`, quyền 0600.

use gtk4::glib;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub setup_done: bool,
    /// Mã dùng một lần của portal ScreenCast; mỗi lần `Start` thành công cho một mã mới.
    pub restore_token: Option<String>,
}

pub fn dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| glib::home_dir().join(".local/state"))
        .join("snapvn")
}

fn unquote(v: &str) -> Option<String> {
    let v = v.strip_prefix('"')?.strip_suffix('"')?;
    // Mã của portal là UUID; gặp ký tự cần thoát thì coi như tệp hỏng.
    (!v.is_empty() && !v.contains(['"', '\\'])).then(|| v.to_string())
}

/// Tệp thiếu, hỏng hoặc khác phiên bản nghĩa là chưa thiết lập.
fn parse(text: &str) -> State {
    let mut st = State::default();
    let mut version = false;
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        match (k.trim(), v.trim()) {
            ("version", v) => version = v == "1",
            ("setup_done", v) => st.setup_done = v == "true",
            ("restore_token", v) => st.restore_token = unquote(v),
            _ => {}
        }
    }
    if version {
        st
    } else {
        State::default()
    }
}

fn render(st: &State) -> String {
    let mut s = format!("version = 1\nsetup_done = {}\n", st.setup_done);
    if let Some(t) = &st.restore_token {
        s.push_str(&format!("restore_token = \"{t}\"\n"));
    }
    s
}

pub fn load() -> State {
    std::fs::read_to_string(dir().join("state.toml"))
        .map(|s| parse(&s))
        .unwrap_or_default()
}

/// Ghi vào tệp tạm cùng thư mục rồi đổi tên, để mất điện không làm hỏng tệp cũ.
pub fn save(st: &State) -> std::io::Result<()> {
    let dir = dir();
    std::fs::create_dir_all(&dir)?;
    let tmp = dir.join("state.toml.tmp");
    let _ = std::fs::remove_file(&tmp);
    std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?
        .write_all(render(st).as_bytes())?;
    std::fs::rename(tmp, dir.join("state.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let st = State {
            setup_done: true,
            restore_token: Some("1c9f-ab".into()),
        };
        assert_eq!(parse(&render(&st)), st);
        assert_eq!(parse(&render(&State::default())), State::default());
    }

    #[test]
    fn broken_or_other_version_means_not_set_up() {
        assert_eq!(parse("rác\0"), State::default());
        assert_eq!(parse("version = 2\nsetup_done = true"), State::default());
        assert_eq!(parse("setup_done = true"), State::default());
        let st = parse("version = 1\nsetup_done = true\nrestore_token = \"a\\\"b\"");
        assert!(st.setup_done && st.restore_token.is_none());
    }
}
