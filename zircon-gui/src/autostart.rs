//! Uruchamianie razem z systemem (z opcją --minimized):
//! Linux – plik ~/.config/autostart/zircon-gui.desktop (XDG, działa w KDE, GNOME, XFCE…),
//! Windows – wartość „ZirconXIII” w HKCU\Software\Microsoft\Windows\CurrentVersion\Run,
//! macOS – ~/Library/LaunchAgents/pl.zircon.gui.plist.

#[cfg(not(windows))]
use std::fs;
use std::path::PathBuf;

fn exe() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| e.to_string())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn entry() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"));
    base.join("autostart").join("zircon-gui.desktop")
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn enabled() -> bool {
    fs::read_to_string(entry()).is_ok_and(|s| !s.contains("Hidden=true"))
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn set(on: bool) -> Result<(), String> {
    let p = entry();
    if !on {
        return match fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let exe = exe()?;
    // Exec wg specyfikacji desktop-entry: ścieżka w cudzysłowie, znaki specjalne ze znakiem \
    let quoted = exe.display().to_string().replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$");
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=Zircon XIII\nComment=Genesis Zircon XIII\n\
         Exec=\"{quoted}\" --minimized\nIcon=input-mouse\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    );
    fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&p, text).map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
fn entry() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("Library/LaunchAgents/pl.zircon.gui.plist")
}

#[cfg(target_os = "macos")]
pub fn enabled() -> bool {
    entry().exists()
}

#[cfg(target_os = "macos")]
pub fn set(on: bool) -> Result<(), String> {
    let p = entry();
    if !on {
        return match fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    }
    let exe = exe()?.display().to_string().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let text = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>pl.zircon.gui</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>
        <string>--minimized</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Interactive</string>
</dict>
</plist>
"#
    );
    fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&p, text).map_err(|e| e.to_string())
}

#[cfg(windows)]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(windows)]
fn reg(args: &[&str]) -> std::io::Result<std::process::Output> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("reg").args(args).creation_flags(CREATE_NO_WINDOW).output()
}

#[cfg(windows)]
pub fn enabled() -> bool {
    reg(&["query", RUN_KEY, "/v", "ZirconXIII"]).is_ok_and(|o| o.status.success())
}

#[cfg(windows)]
pub fn set(on: bool) -> Result<(), String> {
    let out = if on {
        let value = format!("\"{}\" --minimized", exe()?.display());
        reg(&["add", RUN_KEY, "/v", "ZirconXIII", "/t", "REG_SZ", "/d", &value, "/f"])
    } else {
        if !enabled() {
            return Ok(());
        }
        reg(&["delete", RUN_KEY, "/v", "ZirconXIII", "/f"])
    }
    .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

#[cfg(not(any(unix, windows)))]
pub fn enabled() -> bool {
    false
}

#[cfg(not(any(unix, windows)))]
pub fn set(_on: bool) -> Result<(), String> {
    Err("autostart: nieobsługiwany system".into())
}

#[cfg(all(test, unix, not(target_os = "macos")))]
mod tests {
    #[test]
    fn plik_autostartu() {
        let d = std::env::temp_dir().join(format!("thor-autostart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::env::set_var("XDG_CONFIG_HOME", &d);
        assert!(!super::enabled());
        super::set(true).unwrap();
        assert!(super::enabled());
        let text = std::fs::read_to_string(d.join("autostart/zircon-gui.desktop")).unwrap();
        assert!(text.contains("--minimized"));
        assert!(text.contains("Exec=\""));
        super::set(false).unwrap();
        assert!(!super::enabled());
        super::set(false).unwrap(); // drugi raz bez błędu
        let _ = std::fs::remove_dir_all(&d);
    }
}
