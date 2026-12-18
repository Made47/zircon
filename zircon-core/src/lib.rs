//! Genesis Zircon XIII – konfiguracja myszy bez programu producenta.
//!
//! Protokół opisany w PROTOCOL.md. Najważniejsze:
//! - każde połączenie zaczyna się jak w programie Genesis: 0x03 → 0x01 → 0x02(1),
//!   a kończy 0x02(0);
//! - odczyt/zapis EEPROM (0x08/0x07) przez odbiornik idzie radiem do samej myszy.
//!   Uśpiona mysz nie odpowiada, dopóki się jej nie ruszy – [`Device::on_wait`]
//!   pozwala wtedy poprosić użytkownika o ruch.

pub mod config;
pub mod keys;
pub mod proto;
pub mod transport;

#[cfg(test)]
mod tests;

use std::fmt;
use std::time::{Duration, Instant};

pub use config::{Action, DpiLevel, Image, KeyEvent, Led, LedMode, Settings};
use proto::*;
pub use transport::{Link, Transport};

#[derive(Debug)]
pub enum Error {
    NotFound,
    Permission(String),
    Io(std::io::Error),
    Hid(String),
    /// mysz nie odpowiedziała (pewnie śpi albo jest poza zasięgiem)
    Timeout(u8),
    /// mysz zgłosiła błąd albo przysłała uszkodzoną ramkę
    Device(u8, u8),
    NotConnected,
    Invalid(String),
    /// zapis się nie zgadza z odczytem
    Verify(u16),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotFound => write!(f, "nie znaleziono myszy Genesis Zircon XIII (25a7:fa7b / 25a7:fa7c)"),
            Error::Permission(p) => write!(f, "brak dostępu do {p} – zainstaluj regułę udev 70-zircon.rules albo uruchom przez sudo"),
            Error::Io(e) => write!(f, "błąd wejścia/wyjścia: {e}"),
            Error::Hid(e) => write!(f, "błąd HID: {e}"),
            Error::Timeout(c) => write!(f, "mysz nie odpowiada na komendę 0x{c:02x} – rusz nią albo kliknij"),
            Error::Device(c, s) => write!(f, "mysz zgłosiła błąd {s} dla komendy 0x{c:02x}"),
            Error::NotConnected => write!(f, "odbiornik nie widzi myszy – włącz ją albo rusz nią"),
            Error::Invalid(s) => write!(f, "{s}"),
            Error::Verify(a) => write!(f, "weryfikacja zapisu nie powiodła się pod adresem 0x{a:04x}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Odpowiedź zwykła (z odbiornika) i czas oczekiwania na uśpioną mysz.
const REPLY_MS: i32 = 250;
const WAKE_TIMEOUT: Duration = Duration::from_secs(10);

pub struct Device {
    io: Box<dyn Transport>,
    pub link: Link,
    pub path: String,
    pub cid: u8,
    pub mid: u8,
    /// Wywoływane raz, gdy mysz przestaje odpowiadać na odczyt/zapis (np. „rusz myszą”).
    pub on_wait: Option<Box<dyn FnMut() + Send>>,
    session: bool,
}

impl Device {
    /// Znajduje i otwiera mysz, rozpoczyna sesję.
    pub fn open() -> Result<Device> {
        #[cfg(target_os = "linux")]
        let (io, link, path): (Box<dyn Transport>, Link, String) = {
            let (p, link) = transport::linux::find().ok_or(Error::NotFound)?;
            (Box::new(transport::linux::Hidraw::open(&p)?), link, p.display().to_string())
        };
        #[cfg(not(target_os = "linux"))]
        let (io, link, path): (Box<dyn Transport>, Link, String) = {
            let (h, link) = transport::hid::open()?;
            (Box::new(h), link, "hid".to_string())
        };
        Device::with_transport(io, link, path)
    }

    pub fn with_transport(io: Box<dyn Transport>, link: Link, path: String) -> Result<Device> {
        let d = Device { io, link, path, cid: 0, mid: 0, on_wait: None, session: false };
        d.drain();
        Ok(d)
    }

    fn drain(&self) {
        let mut buf = [0u8; 64];
        while let Ok(Some(_)) = self.io.recv(&mut buf, 0) {}
    }

    /// Wysyła komendę i czeka na odpowiedź. Komendy EEPROM czekają na uśpioną mysz.
    pub fn cmd(&mut self, cmd: u8, addr: u16, len: u8, data: &[u8]) -> Result<Vec<u8>> {
        let req = request(cmd, addr, len, data);
        let eeprom = matches!(cmd, CMD_READ | CMD_WRITE);
        let start = Instant::now();
        let mut warned = false;
        let mut attempts = 0;
        let mut buf = [0u8; 64];
        loop {
            attempts += 1;
            self.io.send(&req)?;
            let deadline = Instant::now() + Duration::from_millis(REPLY_MS as u64);
            loop {
                let left = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                let Some(n) = self.io.recv(&mut buf, left.as_millis() as i32)? else { break };
                match parse_reply(&req, &buf[..n]) {
                    Reply::Other => continue,
                    Reply::Bad(s) => {
                        if attempts >= 4 {
                            return Err(Error::Device(cmd, s));
                        }
                        break;
                    }
                    Reply::Ok(d) => return Ok(d),
                }
            }
            let give_up = if eeprom { start.elapsed() >= WAKE_TIMEOUT } else { attempts >= 4 };
            if give_up {
                return Err(Error::Timeout(cmd));
            }
            if eeprom && attempts == 4 && !warned {
                warned = true;
                if let Some(cb) = self.on_wait.as_mut() {
                    cb();
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Ta sama sekwencja co program Genesis na starcie.
    pub fn begin(&mut self) -> Result<()> {
        let start = Instant::now();
        loop {
            if self.cmd(CMD_CONNECT_STATUS, 0, 0, &[])?.first() == Some(&1) {
                break;
            }
            if start.elapsed() > Duration::from_secs(3) {
                return Err(Error::NotConnected);
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        let mut nonce = [0u8; 8];
        let seed = Instant::now().elapsed().as_nanos() as u32 ^ std::process::id();
        for (i, b) in nonce.iter_mut().take(4).enumerate() {
            *b = ((seed >> (i * 7)) % 100) as u8 + 1;
        }
        let id = self.cmd(CMD_IDENTIFY, 0, 8, &nonce)?;
        if id.len() >= 6 {
            self.cid = id[4];
            self.mid = id[5];
        }
        self.cmd(CMD_DRIVER_STATUS, 0, 1, &[1])?;
        self.session = true;
        Ok(())
    }

    /// Kończy sesję (0x02 = 0). Wywoływane też automatycznie przy zwolnieniu.
    pub fn end(&mut self) {
        if self.session {
            self.session = false;
            let _ = self.cmd(CMD_DRIVER_STATUS, 0, 1, &[0]);
        }
    }

    /// Poziom baterii w % (na kablu zwykle 0 albo 100).
    pub fn battery(&mut self) -> Result<u8> {
        Ok(*self.cmd(CMD_BATTERY, 0, 0, &[])?.first().unwrap_or(&0))
    }

    /// Numer aktywnego profilu (od 0) – na razie tylko odczyt.
    pub fn current_profile(&mut self) -> Result<u8> {
        Ok(*self.cmd(CMD_CUR_PROFILE, 0, 0, &[])?.first().unwrap_or(&0))
    }

    pub fn read(&mut self, addr: u16, len: usize) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(len);
        while out.len() < len {
            let n = (len - out.len()).min(MAX_DATA);
            let d = self.cmd(CMD_READ, addr + out.len() as u16, n as u8, &[])?;
            if d.len() < n {
                return Err(Error::Device(CMD_READ, 0xFE));
            }
            out.extend_from_slice(&d[..n]);
        }
        Ok(out)
    }

    pub fn write(&mut self, addr: u16, data: &[u8]) -> Result<()> {
        for (i, ch) in data.chunks(MAX_DATA).enumerate() {
            self.cmd(CMD_WRITE, addr + (i * MAX_DATA) as u16, ch.len() as u8, ch)?;
        }
        Ok(())
    }

    /// Czyta profil: główny blok i kombinacje klawiszy przycisków, które ich używają.
    pub fn read_image(&mut self) -> Result<Image> {
        let main = self.read(0, config::IMAGE_LEN)?;
        let mut combos = vec![vec![0xFF; config::COMBO_STRIDE as usize]; config::SLOTS];
        for (s, c) in combos.iter_mut().enumerate() {
            if main[0x60 + 4 * s] == 0x05 {
                *c = self.read(config::COMBO_BASE + config::COMBO_STRIDE * s as u16, config::COMBO_STRIDE as usize)?;
            }
        }
        Ok(Image { main, combos })
    }

    pub fn read_settings(&mut self) -> Result<(Image, Settings)> {
        let img = self.read_image()?;
        let s = Settings::decode(&img);
        Ok((img, s))
    }

    /// Zapisuje tylko zmienione bajty (ciągłe zakresy) i sprawdza je odczytem.
    pub fn write_image(&mut self, old: &Image, new: &Image) -> Result<usize> {
        let mut written = 0;
        written += self.write_diff(0, &old.main, &new.main)?;
        for s in 0..config::SLOTS {
            let base = config::COMBO_BASE + config::COMBO_STRIDE * s as u16;
            written += self.write_diff(base, &old.combos[s], &new.combos[s])?;
        }
        Ok(written)
    }

    fn write_diff(&mut self, base: u16, old: &[u8], new: &[u8]) -> Result<usize> {
        let mut i = 0;
        let mut total = 0;
        while i < new.len() {
            if old[i] == new[i] {
                i += 1;
                continue;
            }
            let start = i;
            // łącz zmiany oddalone o mniej niż 3 bajty w jeden zapis
            let mut end = i + 1;
            while end < new.len() && (end - start) < 64 {
                if old[end] != new[end] || (end..(end + 3).min(new.len())).any(|j| old[j] != new[j]) {
                    end += 1;
                } else {
                    break;
                }
            }
            let addr = base + start as u16;
            self.write(addr, &new[start..end])?;
            if self.read(addr, end - start)? != new[start..end] {
                return Err(Error::Verify(addr));
            }
            total += end - start;
            i = end;
        }
        Ok(total)
    }

    /// Odczyt → zmiana → zapis różnic. Zwraca nowe ustawienia.
    pub fn update(&mut self, f: impl FnOnce(&mut Settings) -> std::result::Result<(), String>) -> Result<Settings> {
        let (old, mut s) = self.read_settings()?;
        f(&mut s).map_err(Error::Invalid)?;
        let mut new = old.clone();
        s.encode(&mut new).map_err(Error::Invalid)?;
        self.write_image(&old, &new)?;
        Ok(Settings::decode(&new))
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.end();
    }
}
