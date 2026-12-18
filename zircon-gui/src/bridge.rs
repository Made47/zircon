//! Most Rust <-> QML: singleton `Zircon`.
//!
//! Wszystkie operacje na myszy idą przez osobny wątek (kolejka zadań): przez odbiornik
//! uśpiona mysz potrafi nie odpowiadać kilka sekund, a okno nie może wtedy zamarzać.
//! Wyniki wracają do wątku Qt przez `qt_thread().queue(...)`.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, language)]
        /// Zwiększany po wczytaniu słownika - wymusza odświeżenie tekstów w QML.
        #[qproperty(i32, revision)]
        /// Bieżące ustawienia myszy (JSON zgodny z zircon_core::Settings), pusty = nie wczytano.
        #[qproperty(QString, settings)]
        /// Zwiększany po każdym wczytaniu ustawień z myszy (QML kopiuje wtedy `settings`).
        #[qproperty(i32, settings_revision)]
        #[qproperty(bool, connected)]
        #[qproperty(bool, busy)]
        /// Mysz nie odpowiada na odczyt/zapis (śpi) – trzeba nią ruszyć.
        #[qproperty(bool, waiting)]
        #[qproperty(i32, battery)]
        /// "cable" / "receiver" / ""
        #[qproperty(QString, link)]
        #[qproperty(QString, device_info)]
        /// Ostatni błąd (pusty = brak). QML pokazuje go i czyści.
        #[qproperty(QString, error)]
        #[qproperty(i32, error_revision)]
        type Zircon = super::ZirconRust;

        #[qinvokable]
        fn set_app_language(self: Pin<&mut Zircon>, code: &QString, strings: &QString);
        #[qinvokable]
        fn languages_json(self: &Zircon) -> QString;
        /// Tłumaczenie tekstu; `lang` przekazywany z QML, żeby wiązania odświeżały się po zmianie języka.
        #[qinvokable]
        fn tr(self: &Zircon, text: &QString, lang: &QString) -> QString;
        #[qinvokable]
        fn version(self: &Zircon) -> QString;

        /// Odczyt ustawień z myszy (w tle).
        #[qinvokable]
        fn refresh(self: Pin<&mut Zircon>);
        /// Zapis ustawień (JSON Settings) – w tle, kolejne wywołania są łączone.
        #[qinvokable]
        fn apply(self: Pin<&mut Zircon>, json: &QString);
        /// Sprawdzenie połączenia i baterii (w tle, bez czytania EEPROM).
        #[qinvokable]
        fn poll(self: Pin<&mut Zircon>);
        /// Zmiana aktywnego poziomu DPI (od 0) – np. z menu zasobnika.
        #[qinvokable]
        fn set_dpi_level(self: Pin<&mut Zircon>, level: i32);

        /// Opis akcji przycisku (JSON Action) w aktywnym języku.
        #[qinvokable]
        fn action_label(self: &Zircon, json: &QString, lang: &QString) -> QString;
        /// Akcja „kombinacja klawiszy” z zapisu typu „Ctrl+Shift+A”; pusty tekst = błąd.
        #[qinvokable]
        fn combo_action(self: &Zircon, text: &QString) -> QString;
        /// Kod klawisza Qt + modyfikatory → zapis typu „Ctrl+Shift+A” (pusty = nieobsługiwany klawisz).
        #[qinvokable]
        fn qt_key_combo(self: &Zircon, key: i32, modifiers: i32) -> QString;
        /// Zapis kombinacji z akcji JSON (np. do pola edycji).
        #[qinvokable]
        fn combo_text(self: &Zircon, json: &QString) -> QString;

        /// Zapisuje ustawienia do pliku JSON. Zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn export_file(self: &Zircon, url: &QUrl, json: &QString) -> QString;
        /// Wczytuje plik: {"error": "..."} albo {"settings": {...}}.
        #[qinvokable]
        fn import_file(self: &Zircon, url: &QUrl) -> QString;

        #[qinvokable]
        fn setting_bool(self: &Zircon, key: &QString, default_value: bool) -> bool;
        #[qinvokable]
        fn set_setting_bool(self: &Zircon, key: &QString, value: bool);
        #[qinvokable]
        fn autostart_enabled(self: &Zircon) -> bool;
        /// Zwraca komunikat błędu albo pusty tekst.
        #[qinvokable]
        fn set_autostart(self: &Zircon, on: bool) -> QString;
        /// Ścieżka z ZIRCON_SCREENSHOT (tylko do testów: zrzuty zakładek i wyjście).
        #[qinvokable]
        fn screenshot_path(self: &Zircon) -> QString;
    }

    impl cxx_qt::Threading for Zircon {}
}

use core::pin::Pin;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::{QString, QUrl};
use serde_json::json;
use zircon_core::config::Image;
use zircon_core::transport::Mock;
use zircon_core::{keys, Action, Device, Error, KeyEvent, Link, Settings};

enum Job {
    Refresh,
    Apply(Settings),
    DpiLevel(u8),
    Poll,
}

pub struct ZirconRust {
    language: QString,
    revision: i32,
    settings: QString,
    settings_revision: i32,
    connected: bool,
    busy: bool,
    waiting: bool,
    battery: i32,
    link: QString,
    device_info: QString,
    error: QString,
    error_revision: i32,
    strings: HashMap<String, String>,
    jobs: Option<Sender<Job>>,
}

impl Default for ZirconRust {
    fn default() -> Self {
        Self {
            language: QString::from(crate::settings::language().as_str()),
            revision: 0,
            settings: QString::default(),
            settings_revision: 0,
            connected: false,
            busy: false,
            waiting: false,
            battery: 0,
            link: QString::default(),
            device_info: QString::default(),
            error: QString::default(),
            error_revision: 0,
            strings: HashMap::new(),
            jobs: None,
        }
    }
}

fn t_with(strings: &HashMap<String, String>, key: &str) -> String {
    strings.get(key).cloned().unwrap_or_else(|| key.to_string())
}

impl ZirconRust {
    fn t(&self, key: &str) -> String {
        t_with(&self.strings, key)
    }
}

/// Komunikat błędu w aktywnym języku.
fn error_text(strings: &HashMap<String, String>, e: &Error) -> String {
    let t = |k: &str| t_with(strings, k);
    match e {
        Error::NotFound => t("Nie znaleziono myszy Zircon XIII. Podłącz odbiornik albo kabel USB-C."),
        Error::Permission(p) => format!(
            "{}\n\nsudo install -m 644 70-zircon.rules /etc/udev/rules.d/\nsudo udevadm control --reload && sudo udevadm trigger",
            t("Brak dostępu do {path}. Zainstaluj regułę udev (raz):").replace("{path}", p)
        ),
        Error::Timeout(_) => t("Mysz nie odpowiada. Rusz nią albo kliknij i spróbuj ponownie."),
        Error::NotConnected => t("Odbiornik nie widzi myszy. Włącz ją albo rusz nią."),
        Error::Verify(a) => t("Zapis nie powiódł się (adres {a}).").replace("{a}", &format!("0x{a:04x}")),
        Error::Invalid(s) => s.clone(),
        other => format!("{} {other}", t("Błąd komunikacji z myszą:")),
    }
}

/// Otwiera mysz. ZIRCON_MOCK=<plik hex z obrazem pamięci> – atrapa do testów bez sprzętu.
fn open_device() -> Result<Device, Error> {
    if let Ok(p) = std::env::var("ZIRCON_MOCK") {
        let hex = std::fs::read_to_string(p)?;
        let hex = hex.trim();
        let mem = (0..hex.len() / 2).filter_map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()).collect();
        return Device::with_transport(Box::new(Mock::with_memory(mem)), Link::Receiver, "mock".into());
    }
    Device::open()
}

/// Wątek roboczy: trzyma kopię obrazu pamięci, żeby zapisywać tylko różnice bez czytania całości.
fn worker(rx: Receiver<Job>, qt: CxxQtThread<qobject::Zircon>) {
    let mut cache: Option<Image> = None;
    while let Ok(first) = rx.recv() {
        // połącz kolejne zapisy w jeden (ostatni wygrywa)
        let mut job = first;
        let mut refresh_too = false;
        while let Ok(next) = rx.try_recv() {
            match (&job, next) {
                (_, Job::Refresh) => refresh_too = true,
                (_, n @ Job::Apply(_)) => job = n,
                (Job::Apply(_), Job::Poll) => {}
                (_, n) => job = n,
            }
        }
        let poll_only = matches!(job, Job::Poll);
        let _ = qt.queue(move |mut o| {
            if !poll_only {
                o.as_mut().set_busy(true);
            }
        });
        let qt_wait = qt.clone();
        let result = (|| -> Result<Option<(Settings, Image)>, Error> {
            let mut d = open_device()?;
            d.on_wait = Some(Box::new(move || {
                let _ = qt_wait.queue(|mut o| o.as_mut().set_waiting(true));
            }));
            d.begin()?;
            let battery = d.battery().unwrap_or(0) as i32;
            let link = match d.link {
                Link::Cable => "cable",
                Link::Receiver => "receiver",
            };
            let info = format!("CID 0x{:02x} · MID 0x{:02x} · {}", d.cid, d.mid, d.path);
            let _ = qt.queue(move |mut o| {
                o.as_mut().set_connected(true);
                o.as_mut().set_battery(battery);
                o.as_mut().set_link(QString::from(link));
                o.as_mut().set_device_info(QString::from(info.as_str()));
            });
            let need_read = cache.is_none() || refresh_too || matches!(job, Job::Refresh);
            match &job {
                Job::Poll if !need_read => return Ok(None),
                Job::Poll | Job::Refresh => {}
                _ => {}
            }
            if need_read {
                cache = Some(d.read_image()?);
            }
            let img = cache.clone().unwrap();
            let target = match &job {
                Job::Apply(s) => Some(s.clone()),
                Job::DpiLevel(l) => {
                    let mut s = Settings::decode(&img);
                    if *l < s.dpi_count {
                        s.dpi_active = *l;
                    }
                    Some(s)
                }
                _ => None,
            };
            let img = match target {
                Some(s) => {
                    let mut new = img.clone();
                    s.encode(&mut new).map_err(Error::Invalid)?;
                    if let Err(e) = d.write_image(&img, &new) {
                        cache = None; // stan nieznany - następnym razem przeczytaj od nowa
                        return Err(e);
                    }
                    cache = Some(new.clone());
                    new
                }
                None => img,
            };
            Ok(Some((Settings::decode(&img), img)))
        })();
        let _ = qt.queue(move |mut o| {
            o.as_mut().set_busy(false);
            o.as_mut().set_waiting(false);
            match result {
                Ok(Some((s, _))) => {
                    let txt = serde_json::to_string(&s).unwrap_or_default();
                    o.as_mut().set_settings(QString::from(txt.as_str()));
                    let r = *o.settings_revision() + 1;
                    o.as_mut().set_settings_revision(r);
                }
                Ok(None) => {}
                Err(e) => {
                    if matches!(e, Error::NotFound | Error::NotConnected) {
                        o.as_mut().set_connected(false);
                        o.as_mut().set_link(QString::default());
                    }
                    // cichy błąd przy okresowym sprawdzaniu, gdy myszy po prostu nie ma
                    if poll_only && matches!(e, Error::NotFound | Error::NotConnected | Error::Timeout(_)) {
                        return;
                    }
                    let msg = error_text(&o.rust().strings, &e);
                    o.as_mut().set_error(QString::from(msg.as_str()));
                    let r = *o.error_revision() + 1;
                    o.as_mut().set_error_revision(r);
                }
            }
        });
    }
}

impl qobject::Zircon {
    fn send(mut self: Pin<&mut Self>, job: Job) {
        if self.rust().jobs.is_none() {
            let (tx, rx) = channel();
            let qt = self.qt_thread();
            std::thread::spawn(move || worker(rx, qt));
            self.as_mut().rust_mut().jobs = Some(tx);
        }
        if let Some(tx) = &self.rust().jobs {
            let _ = tx.send(job);
        }
    }

    pub fn set_app_language(mut self: Pin<&mut Self>, code: &QString, strings: &QString) {
        let strings: HashMap<String, String> = serde_json::from_str(&strings.to_string()).unwrap_or_default();
        self.as_mut().rust_mut().strings = strings;
        crate::settings::set_str("language", &code.to_string());
        self.as_mut().set_language(code.clone());
        let rev = *self.revision() + 1;
        self.as_mut().set_revision(rev);
    }

    pub fn languages_json(&self) -> QString {
        QString::from(json!(crate::settings::available()).to_string().as_str())
    }

    pub fn tr(&self, text: &QString, _lang: &QString) -> QString {
        QString::from(self.rust().t(&text.to_string()).as_str())
    }

    pub fn version(&self) -> QString {
        QString::from(env!("CARGO_PKG_VERSION"))
    }

    pub fn refresh(self: Pin<&mut Self>) {
        self.send(Job::Refresh);
    }

    pub fn apply(mut self: Pin<&mut Self>, json: &QString) {
        match serde_json::from_str::<Settings>(&json.to_string()) {
            Ok(s) => self.send(Job::Apply(s)),
            Err(e) => {
                let msg = format!("JSON: {e}");
                self.as_mut().set_error(QString::from(msg.as_str()));
                let r = *self.error_revision() + 1;
                self.as_mut().set_error_revision(r);
            }
        }
    }

    pub fn poll(self: Pin<&mut Self>) {
        self.send(Job::Poll);
    }

    pub fn set_dpi_level(self: Pin<&mut Self>, level: i32) {
        if (0..8).contains(&level) {
            self.send(Job::DpiLevel(level as u8));
        }
    }

    pub fn action_label(&self, json: &QString, _lang: &QString) -> QString {
        let r = self.rust();
        let t = |k: &str| r.t(k);
        let Ok(a) = serde_json::from_str::<Action>(&json.to_string()) else { return QString::default() };
        let s = match a {
            Action::Disabled => t("Wyłączony"),
            Action::Mouse(1) => t("Lewy przycisk"),
            Action::Mouse(2) => t("Prawy przycisk"),
            Action::Mouse(4) => t("Środkowy przycisk"),
            Action::Mouse(8) => t("Wstecz"),
            Action::Mouse(0x10) => t("Naprzód"),
            Action::Mouse(b) => format!("{} 0x{b:02x}", t("Przycisk")),
            Action::DpiCycle => t("DPI pętla"),
            Action::DpiUp => "DPI +".into(),
            Action::DpiDown => "DPI −".into(),
            Action::Fire { interval, count } => format!("{} ({count}×, {interval} ms)", t("Seria (Fire)")),
            Action::Keys(ev) => combo_string(&ev),
            Action::Macro { .. } => t("Makro"),
            Action::Multimedia(c) => format!("{} 0x{c:02x}", t("Multimedia")),
            Action::Raw(x) => format!("{} {:02x} {:02x} {:02x}", t("Inna funkcja"), x[0], x[1], x[2]),
        };
        QString::from(s.as_str())
    }

    pub fn combo_action(&self, text: &QString) -> QString {
        match keys::parse_combo(&text.to_string()) {
            Some((m, k)) => QString::from(serde_json::to_string(&Action::combo(m, k)).unwrap_or_default().as_str()),
            None => QString::default(),
        }
    }

    pub fn combo_text(&self, json: &QString) -> QString {
        match serde_json::from_str::<Action>(&json.to_string()) {
            Ok(Action::Keys(ev)) => QString::from(combo_string(&ev).as_str()),
            _ => QString::default(),
        }
    }

    pub fn qt_key_combo(&self, key: i32, modifiers: i32) -> QString {
        let Some(code) = qt_key_to_hid(key) else { return QString::default() };
        let mut mods = 0;
        // Qt::ShiftModifier 0x02000000, Control 0x04000000, Alt 0x08000000, Meta 0x10000000
        if modifiers & 0x0400_0000 != 0 {
            mods |= keys::MOD_CTRL;
        }
        if modifiers & 0x0200_0000 != 0 {
            mods |= keys::MOD_SHIFT;
        }
        if modifiers & 0x0800_0000 != 0 {
            mods |= keys::MOD_ALT;
        }
        if modifiers & 0x1000_0000 != 0 {
            mods |= keys::MOD_WIN;
        }
        let m = keys::mods_name(mods);
        let k = keys::key_name(code);
        QString::from(if m.is_empty() { k } else { format!("{m}+{k}") }.as_str())
    }

    pub fn export_file(&self, url: &QUrl, json: &QString) -> QString {
        let path = url.to_local_file().map(|p| p.to_string()).unwrap_or_default();
        let r = serde_json::from_str::<Settings>(&json.to_string())
            .map_err(|e| e.to_string())
            .and_then(|s| {
                let v = json!({ "app": "zircon", "version": 1, "settings": s });
                std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap()).map_err(|e| e.to_string())
            });
        QString::from(r.err().unwrap_or_default().as_str())
    }

    pub fn import_file(&self, url: &QUrl) -> QString {
        let path = url.to_local_file().map(|p| p.to_string()).unwrap_or_default();
        let r = std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|txt| {
            let v: serde_json::Value = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
            let s = v.get("settings").cloned().unwrap_or(v);
            serde_json::from_value::<Settings>(s).map_err(|_| self.rust().t("To nie jest plik ustawień Zircon XIII."))
        });
        let out = match r {
            Ok(s) => json!({ "settings": s }),
            Err(e) => json!({ "error": e }),
        };
        QString::from(out.to_string().as_str())
    }

    pub fn setting_bool(&self, key: &QString, default_value: bool) -> bool {
        crate::settings::get_bool(&key.to_string(), default_value)
    }

    pub fn set_setting_bool(&self, key: &QString, value: bool) {
        crate::settings::set_bool(&key.to_string(), value);
    }

    pub fn autostart_enabled(&self) -> bool {
        crate::autostart::enabled()
    }

    pub fn set_autostart(&self, on: bool) -> QString {
        QString::from(crate::autostart::set(on).err().unwrap_or_default().as_str())
    }

    pub fn screenshot_path(&self) -> QString {
        QString::from(std::env::var("ZIRCON_SCREENSHOT").unwrap_or_default().as_str())
    }
}

fn combo_string(ev: &[KeyEvent]) -> String {
    let parts: Vec<String> = ev
        .iter()
        .filter_map(|e| match e {
            KeyEvent::ModDown(m) => Some(keys::mods_name(*m)),
            KeyEvent::KeyDown(k) => Some(keys::key_name(*k)),
            _ => None,
        })
        .collect();
    parts.join("+")
}

/// Qt::Key → kod HID (strona 0x07).
fn qt_key_to_hid(key: i32) -> Option<u8> {
    let k = key as u32;
    Some(match k {
        0x41..=0x5A => 0x04 + (k - 0x41) as u8,
        0x31..=0x39 => 0x1E + (k - 0x31) as u8,
        0x30 => 0x27,
        0x0100_0030..=0x0100_003B => 0x3A + (k - 0x0100_0030) as u8, // F1..F12
        0x0100_003C..=0x0100_0047 => 0x68 + (k - 0x0100_003C) as u8, // F13..F24
        0x0100_0000 => 0x29,                                         // Esc
        0x0100_0001 | 0x0100_0002 => 0x2B,                           // Tab
        0x0100_0003 => 0x2A,                                         // Backspace
        0x0100_0004 | 0x0100_0005 => 0x28,                           // Enter
        0x0100_0006 => 0x49,                                         // Insert
        0x0100_0007 => 0x4C,                                         // Delete
        0x0100_0008 => 0x48,                                         // Pause
        0x0100_0009 => 0x46,                                         // Print
        0x0100_0010 => 0x4A,                                         // Home
        0x0100_0011 => 0x4D,                                         // End
        0x0100_0012 => 0x50,                                         // Left
        0x0100_0013 => 0x52,                                         // Up
        0x0100_0014 => 0x4F,                                         // Right
        0x0100_0015 => 0x51,                                         // Down
        0x0100_0016 => 0x4B,                                         // PageUp
        0x0100_0017 => 0x4E,                                         // PageDown
        0x0100_0024 => 0x39,                                         // CapsLock
        0x0100_0025 => 0x53,                                         // NumLock
        0x0100_0026 => 0x47,                                         // ScrollLock
        0x0100_0055 => 0x65,                                         // Menu
        0x20 => 0x2C,
        0x2D => 0x2D,
        0x3D => 0x2E,
        0x5B => 0x2F,
        0x5D => 0x30,
        0x5C => 0x31,
        0x3B => 0x33,
        0x27 => 0x34,
        0x60 => 0x35,
        0x2C => 0x36,
        0x2E => 0x37,
        0x2F => 0x38,
        _ => return None,
    })
}
