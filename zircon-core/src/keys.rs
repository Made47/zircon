//! Nazwy klawiszy (HID, strona 0x07) i modyfikatorów.

pub const MOD_CTRL: u8 = 0x01;
pub const MOD_SHIFT: u8 = 0x02;
pub const MOD_ALT: u8 = 0x04;
pub const MOD_WIN: u8 = 0x08;

const NAMED: &[(&str, u8)] = &[
    ("enter", 0x28),
    ("esc", 0x29),
    ("backspace", 0x2A),
    ("tab", 0x2B),
    ("space", 0x2C),
    ("minus", 0x2D),
    ("equal", 0x2E),
    ("leftbracket", 0x2F),
    ("rightbracket", 0x30),
    ("backslash", 0x31),
    ("semicolon", 0x33),
    ("apostrophe", 0x34),
    ("grave", 0x35),
    ("comma", 0x36),
    ("dot", 0x37),
    ("slash", 0x38),
    ("capslock", 0x39),
    ("printscreen", 0x46),
    ("scrolllock", 0x47),
    ("pause", 0x48),
    ("insert", 0x49),
    ("home", 0x4A),
    ("pageup", 0x4B),
    ("delete", 0x4C),
    ("end", 0x4D),
    ("pagedown", 0x4E),
    ("right", 0x4F),
    ("left", 0x50),
    ("down", 0x51),
    ("up", 0x52),
    ("numlock", 0x53),
    ("menu", 0x65),
];

/// Nazwa → kod HID (`a`, `5`, `f4`, `insert`, ...).
pub fn key_code(name: &str) -> Option<u8> {
    let n = name.to_ascii_lowercase();
    let b = n.as_bytes();
    if b.len() == 1 && b[0].is_ascii_lowercase() {
        return Some(0x04 + (b[0] - b'a'));
    }
    if b.len() == 1 && b[0].is_ascii_digit() {
        return Some(if b[0] == b'0' { 0x27 } else { 0x1E + (b[0] - b'1') });
    }
    if let Some(f) = n.strip_prefix('f').and_then(|x| x.parse::<u8>().ok()) {
        return match f {
            1..=12 => Some(0x39 + f),
            13..=24 => Some(0x68 + f - 13),
            _ => None,
        };
    }
    if let Some(h) = n.strip_prefix("0x").and_then(|x| u8::from_str_radix(x, 16).ok()) {
        return Some(h);
    }
    NAMED.iter().find(|(k, _)| *k == n).map(|(_, c)| *c)
}

/// Kod HID → nazwa.
pub fn key_name(code: u8) -> String {
    match code {
        0x04..=0x1D => ((b'A' + code - 0x04) as char).to_string(),
        0x1E..=0x26 => ((b'1' + code - 0x1E) as char).to_string(),
        0x27 => "0".into(),
        0x3A..=0x45 => format!("F{}", code - 0x39),
        0x68..=0x73 => format!("F{}", code - 0x68 + 13),
        _ => NAMED
            .iter()
            .find(|(_, c)| *c == code)
            .map(|(k, _)| {
                let mut s = k.to_string();
                s[..1].make_ascii_uppercase();
                s
            })
            .unwrap_or_else(|| format!("0x{code:02x}")),
    }
}

pub fn mod_bit(name: &str) -> Option<u8> {
    match name.to_ascii_lowercase().as_str() {
        "ctrl" | "control" => Some(MOD_CTRL),
        "shift" => Some(MOD_SHIFT),
        "alt" => Some(MOD_ALT),
        "win" | "super" | "meta" | "cmd" => Some(MOD_WIN),
        _ => None,
    }
}

pub fn mods_name(mask: u8) -> String {
    let mut v = vec![];
    for (b, n) in [(MOD_CTRL, "Ctrl"), (MOD_SHIFT, "Shift"), (MOD_ALT, "Alt"), (MOD_WIN, "Win")] {
        if mask & b != 0 {
            v.push(n);
        }
    }
    v.join("+")
}

/// `"ctrl+shift+a"` → (maska, kod)
pub fn parse_combo(s: &str) -> Option<(u8, u8)> {
    let mut mods = 0;
    let mut key = None;
    for part in s.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        if let Some(b) = mod_bit(part) {
            mods |= b;
        } else if key.is_none() {
            key = Some(key_code(part)?);
        } else {
            return None;
        }
    }
    Some((mods, key?))
}
