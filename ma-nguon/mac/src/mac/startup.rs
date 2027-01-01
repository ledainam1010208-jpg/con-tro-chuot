//! Tự chạy khi đăng nhập: một tệp LaunchAgent cho riêng tài khoản này. Người dùng cũng tắt được trong System Settings, Login Items.

use super::app::{home, log};
use std::{fs, io, path::PathBuf};

fn file() -> PathBuf {
    home().join("Library/LaunchAgents/vn.nam.controchuot.plist")
}

pub fn enabled() -> bool {
    file().exists()
}

/// Trả về lời giải thích nếu không làm được, None nếu xong.
pub fn set(on: bool) -> Option<&'static str> {
    let change = || -> io::Result<()> {
        if !on {
            return fs::remove_file(file());
        }
        let exe = std::env::current_exe()?.to_string_lossy().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        fs::create_dir_all(home().join("Library/LaunchAgents"))?;
        // ProcessType Interactive: không có dòng này macOS coi là việc nền và ghìm tốc độ, con vật sẽ giật.
        fs::write(file(), format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>vn.nam.controchuot</string>
<key>ProgramArguments</key><array><string>{exe}</string><string>--an</string></array>
<key>RunAtLoad</key><true/>
<key>ProcessType</key><string>Interactive</string>
</dict></plist>
"#))
    };
    match change() {
        Ok(()) => None,
        Err(e) => {
            log(&format!("tự chạy khi mở máy: {e}"));
            Some("macOS không cho đổi mục tự chạy khi mở máy.")
        }
    }
}
