//! `%APPDATA%\SnapVN\config.toml` (arch-epic, Data schema).

use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: char,
}

impl Default for Hotkey {
    fn default() -> Self {
        Hotkey {
            ctrl: true,
            alt: true,
            shift: false,
            key: 'Z',
        }
    }
}

impl Hotkey {
    pub fn parse(s: &str) -> Option<Hotkey> {
        let mut hk = Hotkey {
            ctrl: false,
            alt: false,
            shift: false,
            key: '\0',
        };
        for part in s.split('+').map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" => hk.ctrl = true,
                "alt" => hk.alt = true,
                "shift" => hk.shift = true,
                p if p.len() == 1 && p.chars().all(|c| c.is_ascii_alphanumeric()) => {
                    hk.key = p.chars().next()?.to_ascii_uppercase()
                }
                _ => return None,
            }
        }
        (hk.key != '\0' && (hk.ctrl || hk.alt)).then_some(hk)
    }

    pub fn name(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        parts.push(self.key.to_string());
        parts.join("+")
    }
}

pub struct Config {
    pub hotkey: Hotkey,
}

pub fn parse(text: &str) -> Option<Config> {
    let mut version = None;
    let mut hotkey = None;
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let (k, v) = line.split_once('=')?;
        let v = v.trim().trim_matches('"');
        match k.trim() {
            "version" => version = v.parse::<u32>().ok(),
            "hotkey" => hotkey = Hotkey::parse(v),
            _ => {}
        }
    }
    (version == Some(1)).then_some(Config { hotkey: hotkey? })
}

pub fn render(cfg: &Config) -> String {
    format!("version = 1\nhotkey = \"{}\"\n", cfg.hotkey.name())
}

fn path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("SnapVN").join("config.toml"))
}

/// Ghi cấu hình (REQ-18).
pub fn save(cfg: &Config) -> Result<(), String> {
    let p = path().ok_or("APPDATA")?;
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&p, render(cfg)).map_err(|e| e.to_string())
}

/// Đọc cấu hình; thiếu hoặc hỏng thì dùng mặc định và ghi lại tệp.
pub fn load() -> Config {
    let p = path();
    if let Some(cfg) = p
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| parse(&t))
    {
        return cfg;
    }
    let cfg = Config {
        hotkey: Hotkey::default(),
    };
    if let Some(p) = p {
        let _ = p.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&p, render(&cfg));
    }
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_ctrl_alt_z() {
        assert_eq!(Hotkey::default().name(), "Ctrl+Alt+Z");
    }

    #[test]
    fn parse_roundtrip() {
        let cfg = parse("version = 1\nhotkey = \"Ctrl+Alt+Z\"\n").unwrap();
        assert_eq!(cfg.hotkey, Hotkey::default());
        assert_eq!(render(&cfg), "version = 1\nhotkey = \"Ctrl+Alt+Z\"\n");
    }

    #[test]
    fn rejects_broken_or_unsafe_input() {
        assert!(parse("garbage").is_none());
        assert!(parse("version = 2\nhotkey = \"Ctrl+Alt+Z\"").is_none());
        assert!(Hotkey::parse("Shift+Z").is_none());
        assert!(Hotkey::parse("Ctrl+Alt").is_none());
        assert_eq!(Hotkey::parse("alt+shift+x").unwrap().name(), "Alt+Shift+X");
    }
}
