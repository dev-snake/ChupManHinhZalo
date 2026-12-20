//! Khởi động cùng Windows qua HKCU Run, không cần quyền quản trị (REQ-21..23, AD-9).

use crate::theme;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::*;

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE: PCWSTR = w!("SnapVN");

/// Lệnh ghi vào Run: đường dẫn exe trong ngoặc kép cùng cờ `--autostart`.
pub fn command(exe: &str) -> String {
    format!("\"{exe}\" {}", theme::AUTOSTART_ARG)
}

pub fn is_enabled() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            VALUE,
            RRF_RT_REG_SZ,
            None,
            None,
            None,
        ) == ERROR_SUCCESS
    }
}

pub fn set(enabled: bool) -> Result<(), String> {
    unsafe {
        let err = if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let cmd: Vec<u16> = command(&exe.to_string_lossy())
                .encode_utf16()
                .chain(Some(0))
                .collect();
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN_KEY,
                VALUE,
                REG_SZ.0,
                Some(cmd.as_ptr() as _),
                (cmd.len() * 2) as u32,
            )
        } else {
            if !is_enabled() {
                return Ok(());
            }
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE)
        };
        if err == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(windows::core::Error::from(err.to_hresult()).message())
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn command_quotes_path_and_adds_flag() {
        assert_eq!(
            super::command(r"C:\Apps\Snap VN\snapvn.exe"),
            r#""C:\Apps\Snap VN\snapvn.exe" --autostart"#
        );
    }
}
