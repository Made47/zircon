//! Ustawienia zapisane w EEPROM myszy (aktywny profil) i ich kodowanie.

use serde::{Deserialize, Serialize};

/// Bajty profilu czytane naraz (0x00..0xB8 włącznie).
pub const IMAGE_LEN: usize = 0xB9;
/// Kombinacje klawiszy: blok 0x20 B na slot przycisku.
pub const COMBO_BASE: u16 = 0x100;
pub const COMBO_STRIDE: u16 = 0x20;
pub const COMBO_MAX_EVENTS: usize = 10;
pub const SLOTS: usize = 16;
pub const DPI_SLOTS: usize = 8;
pub const DPI_MIN: u32 = 50;
pub const DPI_MAX: u32 = 26000;

/// Przycisk w GUI (1..7) → slot w pamięci (przyciski 4 i 5 są zamienione).
pub const GUI_TO_SLOT: [usize; 7] = [0, 1, 2, 4, 3, 5, 7];

const A_POLLING: usize = 0x00;
const A_DPI_COUNT: usize = 0x02;
const A_DPI_ACTIVE: usize = 0x04;
const A_LOD: usize = 0x0A;
const A_DPI: usize = 0x0C;
const A_DPI_COLOR: usize = 0x2C;
const A_DPI_FX: usize = 0x4C;
const A_KEYS: usize = 0x60;
const A_LED: usize = 0xA0;
const A_DEBOUNCE: usize = 0xA9;
const A_MOTION_SYNC: usize = 0xAB;
const A_SLEEP: usize = 0xAD;
const A_FIXLINE: usize = 0xAF;
const A_RIPPLE: usize = 0xB1;
const A_LED_OFF_MOVING: usize = 0xB3;

pub const LED_BRIGHTNESS: [u8; 10] = [0x2d, 0x32, 0x4b, 0x64, 0x7d, 0x96, 0xaf, 0xc8, 0xe1, 0xff];
pub const LED_SPEED: [u8; 10] = [0xff, 0xe6, 0xd2, 0xbe, 0xaa, 0x96, 0x82, 0x6e, 0x46, 0x28];
pub const PRISM_BRIGHTNESS: [u8; 10] = [0x48, 0x5c, 0x70, 0x84, 0x98, 0xac, 0xc0, 0xd4, 0xe8, 0xfc];
pub const PRISM_SPEED: [u8; 10] = [0x0a, 0x09, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01];
pub const DPI_LED_BRIGHTNESS: [u8; 10] = [0x10, 0x1e, 0x3c, 0x5a, 0x80, 0x96, 0xb4, 0xd2, 0xe6, 0xff];

// ------------------------------------------------------------------ kodowanie

fn get_pair(m: &[u8], a: usize) -> Option<u8> {
    let (v, c) = (m[a], m[a + 1]);
    (v.wrapping_add(c) == 0x55).then_some(v)
}

fn set_pair(m: &mut [u8], a: usize, v: u8) {
    m[a] = v;
    m[a + 1] = 0x55u8.wrapping_sub(v);
}

fn set_rec(m: &mut [u8], a: usize, b: [u8; 3]) {
    m[a..a + 3].copy_from_slice(&b);
    m[a + 3] = crate::proto::checksum(&b);
}

fn rec_ok(m: &[u8], a: usize) -> bool {
    crate::proto::checksum(&m[a..a + 3]) == m[a + 3]
}

fn level_of(table: &[u8; 10], v: u8) -> Option<u8> {
    table.iter().position(|&x| x == v).map(|i| i as u8 + 1)
}

/// DPI → (x, y, mul)
pub fn encode_dpi(dpi: u32) -> [u8; 3] {
    let hw = (dpi.clamp(DPI_MIN, DPI_MAX) / 50 - 1) as u16;
    let lo = hw as u8;
    let hi = ((hw >> 8) & 0x03) as u8;
    [lo, lo, (hi << 2) | (hi << 6)]
}

/// (x, mul) → DPI dla osi X
pub fn decode_dpi(x: u8, mul: u8) -> u32 {
    let hw = x as u32 | (((mul & 0x0C) as u32) << 6);
    (hw + 1) * 50 * if mul & 1 != 0 { 2 } else { 1 }
}

// ------------------------------------------------------------------ typy

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LedMode {
    Static,
    Breathing,
    Prism,
    Neon,
    Streak,
    ColorBreathing,
    Off,
}

impl LedMode {
    pub const ALL: [LedMode; 7] = [
        LedMode::Static,
        LedMode::Breathing,
        LedMode::Prism,
        LedMode::Neon,
        LedMode::Streak,
        LedMode::ColorBreathing,
        LedMode::Off,
    ];

    pub fn hw(self) -> u8 {
        match self {
            LedMode::Static => 2,
            LedMode::Breathing => 1,
            LedMode::Prism => 0,
            LedMode::Neon => 3,
            LedMode::Streak => 5,
            LedMode::ColorBreathing => 7,
            LedMode::Off => 4,
        }
    }

    pub fn from_hw(v: u8) -> Option<LedMode> {
        LedMode::ALL.into_iter().find(|m| m.hw() == v)
    }

    pub fn name(self) -> &'static str {
        match self {
            LedMode::Static => "static",
            LedMode::Breathing => "breathing",
            LedMode::Prism => "prism",
            LedMode::Neon => "neon",
            LedMode::Streak => "streak",
            LedMode::ColorBreathing => "color-breathing",
            LedMode::Off => "off",
        }
    }

    pub fn parse(s: &str) -> Option<LedMode> {
        let s = s.to_ascii_lowercase().replace('_', "-");
        LedMode::ALL.into_iter().find(|m| m.name() == s)
    }

    fn tables(self) -> (&'static [u8; 10], &'static [u8; 10]) {
        if self == LedMode::Prism {
            (&PRISM_BRIGHTNESS, &PRISM_SPEED)
        } else {
            (&LED_BRIGHTNESS, &LED_SPEED)
        }
    }

    /// Czy tryb ma regulację szybkości.
    pub fn has_speed(self) -> bool {
        !matches!(self, LedMode::Static | LedMode::Off)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Led {
    pub mode: LedMode,
    pub color: [u8; 3],
    /// 1..10
    pub brightness: u8,
    /// 1..10
    pub speed: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiLevel {
    pub dpi: u32,
    pub color: [u8; 3],
}

/// Zdarzenie w kombinacji klawiszy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyEvent {
    /// maska modyfikatorów: 1 Ctrl, 2 Shift, 4 Alt, 8 Win
    ModDown(u8),
    ModUp(u8),
    /// kod HID (strona 0x07)
    KeyDown(u8),
    KeyUp(u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Disabled,
    /// 0x01 L, 0x02 P, 0x04 Ś, 0x08 przycisk 4 (wstecz), 0x10 przycisk 5 (naprzód)
    Mouse(u8),
    DpiCycle,
    DpiUp,
    DpiDown,
    Fire { interval: u8, count: u8 },
    Keys(Vec<KeyEvent>),
    /// tryb: 0xFF do zwolnienia, 0xFE do naciśnięcia innego przycisku, inaczej liczba powtórzeń
    Macro { mode: u8 },
    Multimedia(u8),
    /// niezdekodowany rekord (typ, kod, parametr)
    Raw([u8; 3]),
}

impl Action {
    /// Prosty skrót: kombinacja `mods` + `key` (naciśnij, puść w odwrotnej kolejności).
    pub fn combo(mods: u8, key: u8) -> Action {
        let mut ev = vec![];
        if mods != 0 {
            ev.push(KeyEvent::ModDown(mods));
        }
        ev.push(KeyEvent::KeyDown(key));
        if mods != 0 {
            ev.push(KeyEvent::ModUp(mods));
        }
        ev.push(KeyEvent::KeyUp(key));
        Action::Keys(ev)
    }
}

/// Zdekodowane ustawienia. Pola z `Option` = wartość w pamięci jest uszkodzona/nieznana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub polling_hz: Option<u16>,
    /// liczba aktywnych poziomów DPI (1..8)
    pub dpi_count: u8,
    /// aktywny poziom, od 0
    pub dpi_active: u8,
    pub dpi: Vec<DpiLevel>,
    pub led: Option<Led>,
    /// surowe pola efektu diody DPI: tryb, jasność (1..10), szybkość
    pub dpi_led: [u8; 3],
    pub lod_mm: u8,
    pub debounce_ms: u8,
    pub sleep_s: u32,
    pub motion_sync: bool,
    pub angle_snap: bool,
    pub ripple: bool,
    pub led_off_moving: bool,
    /// akcje slotów 0..15 (patrz GUI_TO_SLOT)
    pub buttons: Vec<Action>,
}

/// Obraz pamięci profilu: bajty 0x00..IMAGE_LEN oraz bloki kombinacji klawiszy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub main: Vec<u8>,
    pub combos: Vec<Vec<u8>>,
}

impl Image {
    pub fn slot_type(&self, slot: usize) -> u8 {
        self.main[A_KEYS + 4 * slot]
    }
}

fn decode_combo(b: &[u8]) -> Option<Vec<KeyEvent>> {
    let n = b[0] as usize;
    if n == 0 || n > COMBO_MAX_EVENTS || crate::proto::checksum(&b[..1 + 3 * n]) != b[1 + 3 * n] {
        return None;
    }
    let mut out = vec![];
    for i in 0..n {
        let (f, code) = (b[1 + 3 * i], b[2 + 3 * i]);
        out.push(match (f & 0x80 != 0, f & 1 != 0) {
            (true, false) => KeyEvent::ModDown(code),
            (true, true) => KeyEvent::KeyDown(code),
            (false, false) => KeyEvent::ModUp(code),
            (false, true) => KeyEvent::KeyUp(code),
        });
    }
    Some(out)
}

pub fn encode_combo(ev: &[KeyEvent]) -> Vec<u8> {
    let ev = &ev[..ev.len().min(COMBO_MAX_EVENTS)];
    let mut b = vec![ev.len() as u8];
    for e in ev {
        let (f, c) = match *e {
            KeyEvent::ModDown(m) => (0x80, m),
            KeyEvent::KeyDown(k) => (0x81, k),
            KeyEvent::ModUp(m) => (0x40, m),
            KeyEvent::KeyUp(k) => (0x41, k),
        };
        b.extend_from_slice(&[f, c, 0]);
    }
    let cs = crate::proto::checksum(&b);
    b.push(cs);
    b
}

fn decode_action(rec: [u8; 3], combo: Option<&[u8]>) -> Action {
    let [t, k, p] = rec;
    match t {
        0x00 => Action::Disabled,
        0x01 => Action::Mouse(k),
        0x02 => match k {
            1 => Action::DpiCycle,
            2 => Action::DpiUp,
            3 => Action::DpiDown,
            _ => Action::Raw(rec),
        },
        0x04 => Action::Fire { interval: k, count: p },
        0x05 => combo.and_then(decode_combo).map(Action::Keys).unwrap_or(Action::Raw(rec)),
        0x06 => Action::Macro { mode: p },
        0x0A => Action::Multimedia(k),
        _ => Action::Raw(rec),
    }
}

fn encode_action(a: &Action) -> [u8; 3] {
    match a {
        Action::Disabled => [0, 0, 0],
        Action::Mouse(b) => [1, *b, 0],
        Action::DpiCycle => [2, 1, 0],
        Action::DpiUp => [2, 2, 0],
        Action::DpiDown => [2, 3, 0],
        Action::Fire { interval, count } => [4, *interval, *count],
        Action::Keys(_) => [5, 0, 0],
        Action::Macro { mode } => [6, 0, *mode],
        Action::Multimedia(c) => [0x0A, *c, 0],
        Action::Raw(r) => *r,
    }
}

impl Settings {
    pub fn decode(img: &Image) -> Settings {
        let m = &img.main;
        let dpi_count = get_pair(m, A_DPI_COUNT).unwrap_or(1).clamp(1, DPI_SLOTS as u8);
        let dpi = (0..DPI_SLOTS)
            .map(|i| {
                let a = A_DPI + 4 * i;
                let c = A_DPI_COLOR + 4 * i;
                DpiLevel { dpi: decode_dpi(m[a], m[a + 2]), color: [m[c], m[c + 1], m[c + 2]] }
            })
            .collect();
        let led = LedMode::from_hw(m[A_LED]).map(|mode| {
            let (bt, st) = mode.tables();
            Led {
                mode,
                color: [m[A_LED + 1], m[A_LED + 2], m[A_LED + 3]],
                speed: level_of(st, m[A_LED + 4]).unwrap_or(5),
                brightness: level_of(bt, m[A_LED + 5]).unwrap_or(10),
            }
        });
        let buttons = (0..SLOTS)
            .map(|s| {
                let a = A_KEYS + 4 * s;
                decode_action([m[a], m[a + 1], m[a + 2]], img.combos.get(s).map(|v| v.as_slice()))
            })
            .collect();
        Settings {
            polling_hz: match get_pair(m, A_POLLING) {
                Some(1) => Some(1000),
                Some(2) => Some(500),
                Some(4) => Some(250),
                Some(8) => Some(125),
                _ => None,
            },
            dpi_count,
            dpi_active: get_pair(m, A_DPI_ACTIVE).unwrap_or(0).min(dpi_count - 1),
            dpi,
            led,
            dpi_led: [
                get_pair(m, A_DPI_FX).unwrap_or(0),
                get_pair(m, A_DPI_FX + 2).and_then(|v| level_of(&DPI_LED_BRIGHTNESS, v)).unwrap_or(5),
                get_pair(m, A_DPI_FX + 4).unwrap_or(3),
            ],
            lod_mm: get_pair(m, A_LOD).unwrap_or(1),
            debounce_ms: get_pair(m, A_DEBOUNCE).unwrap_or(8),
            sleep_s: get_pair(m, A_SLEEP).unwrap_or(30) as u32 * 10,
            motion_sync: get_pair(m, A_MOTION_SYNC).unwrap_or(0) != 0,
            angle_snap: get_pair(m, A_FIXLINE).unwrap_or(0) != 0,
            ripple: get_pair(m, A_RIPPLE).unwrap_or(0) != 0,
            led_off_moving: get_pair(m, A_LED_OFF_MOVING).unwrap_or(0) != 0,
            buttons,
        }
    }

    /// Nanosi ustawienia na obraz pamięci. Pola, których nie zmieniono, zostają bajt w bajt.
    pub fn encode(&self, img: &mut Image) -> Result<(), String> {
        let m = &mut img.main;
        let poll = match self.polling_hz {
            Some(1000) => Some(1),
            Some(500) => Some(2),
            Some(250) => Some(4),
            Some(125) => Some(8),
            None => None,
            Some(x) => return Err(format!("niedozwolony polling {x} Hz (125/250/500/1000)")),
        };
        if let Some(p) = poll {
            set_pair(m, A_POLLING, p);
        }
        if !(1..=DPI_SLOTS as u8).contains(&self.dpi_count) {
            return Err(format!("liczba poziomów DPI musi być 1..{DPI_SLOTS}"));
        }
        if self.dpi_active >= self.dpi_count {
            return Err("aktywny poziom DPI poza zakresem".into());
        }
        set_pair(m, A_DPI_COUNT, self.dpi_count);
        set_pair(m, A_DPI_ACTIVE, self.dpi_active);
        for (i, l) in self.dpi.iter().enumerate().take(DPI_SLOTS) {
            if !(DPI_MIN..=DPI_MAX).contains(&l.dpi) {
                return Err(format!("DPI {} poza zakresem {DPI_MIN}..{DPI_MAX}", l.dpi));
            }
            let a = A_DPI + 4 * i;
            // nie ruszaj slotu, jeśli wartość się nie zmieniła (zachowuje oryginalne bity)
            if !(rec_ok(m, a) && decode_dpi(m[a], m[a + 2]) == l.dpi) {
                set_rec(m, a, encode_dpi(l.dpi));
            }
            set_rec(m, A_DPI_COLOR + 4 * i, l.color);
        }
        if let Some(led) = &self.led {
            if !(1..=10).contains(&led.brightness) || !(1..=10).contains(&led.speed) {
                return Err("jasność i szybkość podświetlenia: 1..10".into());
            }
            let (bt, st) = led.mode.tables();
            let mut blk = [
                led.mode.hw(),
                led.color[0],
                led.color[1],
                led.color[2],
                if led.mode.has_speed() { st[led.speed as usize - 1] } else { 0xFF },
                bt[led.brightness as usize - 1],
                0,
            ];
            blk[6] = crate::proto::checksum(&blk[..6]);
            m[A_LED..A_LED + 7].copy_from_slice(&blk);
        }
        if !matches!(self.lod_mm, 1 | 2) {
            return Err("LOD: 1 albo 2 mm".into());
        }
        set_pair(m, A_LOD, self.lod_mm);
        if self.debounce_ms > 30 {
            return Err("debounce: 0..30 ms".into());
        }
        set_pair(m, A_DEBOUNCE, self.debounce_ms);
        if self.sleep_s % 10 != 0 || self.sleep_s / 10 > 0xFF || self.sleep_s == 0 {
            return Err("czas uśpienia: wielokrotność 10 s, 10..2550".into());
        }
        set_pair(m, A_SLEEP, (self.sleep_s / 10) as u8);
        set_pair(m, A_MOTION_SYNC, self.motion_sync as u8);
        set_pair(m, A_FIXLINE, self.angle_snap as u8);
        set_pair(m, A_RIPPLE, self.ripple as u8);
        set_pair(m, A_LED_OFF_MOVING, self.led_off_moving as u8);
        for (s, act) in self.buttons.iter().enumerate().take(SLOTS) {
            set_rec(m, A_KEYS + 4 * s, encode_action(act));
            if let Action::Keys(ev) = act {
                if ev.is_empty() {
                    return Err("pusta kombinacja klawiszy".into());
                }
                let blk = encode_combo(ev);
                let c = &mut img.combos[s];
                c[..blk.len()].copy_from_slice(&blk);
            }
        }
        Ok(())
    }
}
