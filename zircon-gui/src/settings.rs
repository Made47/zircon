//! Ustawienia GUI w <katalog konfiguracji>/zircon/gui.json.
//!
//! Klucze: language, tray, close_to_tray, tray_hint_shown.

use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value};

/// Linux: $XDG_CONFIG_HOME/zircon, Windows: %APPDATA%\zircon, macOS: ~/Library/Application Support/zircon.
pub fn config_dir() -> PathBuf {
    let home = || PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(home)
    } else if cfg!(target_os = "macos") {
        home().join("Library/Application Support")
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home().join(".config"))
    };
    base.join("zircon")
}

fn path() -> PathBuf {
    config_dir().join("gui.json")
}

fn load() -> Map<String, Value> {
    fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

fn store(key: &str, v: Value) {
    let mut m = load();
    m.insert(key.into(), v);
    let _ = fs::create_dir_all(config_dir());
    let _ = fs::write(path(), serde_json::to_string_pretty(&Value::Object(m)).unwrap_or_default());
}

pub fn get_bool(key: &str, default: bool) -> bool {
    load().get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub fn set_bool(key: &str, v: bool) {
    store(key, Value::Bool(v));
}

#[allow(dead_code)]
pub fn get_str(key: &str) -> String {
    load().get(key).and_then(Value::as_str).unwrap_or_default().to_string()
}

pub fn set_str(key: &str, v: &str) {
    store(key, Value::String(v.into()));
}

/// Kody języków wykryte przy kompilacji (pliki qml/lang/Lang_<kod>.qml).
pub fn available() -> Vec<&'static str> {
    env!("ZIRCON_LANGS").split(',').filter(|s| !s.is_empty()).collect()
}

fn default_language() -> String {
    let sys = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    let code: String = sys.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    if available().contains(&code.as_str()) {
        code
    } else {
        "en".into()
    }
}

pub fn language() -> String {
    match load().get("language").and_then(Value::as_str) {
        Some(l) if available().contains(&l) => l.to_string(),
        _ => default_language(),
    }
}
