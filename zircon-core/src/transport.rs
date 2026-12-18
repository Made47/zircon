//! Dostęp do myszy.
//!
//! - Linux: hidraw interfejsu 1 (ioctl HIDIOCSFEATURE + read), bez dodatkowych bibliotek.
//! - Windows / macOS: hidapi. Na Windows każda kolekcja HID jest osobnym urządzeniem:
//!   zapytania idą do kolekcji 0xFF02 (Feature 0x08), odpowiedzi przychodzą z kolekcji
//!   0xFF01 (Input 0x09), więc otwieramy obie.

use std::collections::VecDeque;
use std::sync::Mutex;

use crate::proto::FRAME_LEN;
use crate::{Error, Result};

pub const VID: u16 = 0x25A7;
pub const PID_CABLE: u16 = 0xFA7B;
pub const PID_RECEIVER: u16 = 0xFA7C;

/// Sposób połączenia.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Link {
    Cable,
    Receiver,
}

impl Link {
    pub fn from_pid(pid: u16) -> Option<Link> {
        match pid {
            PID_CABLE => Some(Link::Cable),
            PID_RECEIVER => Some(Link::Receiver),
            _ => None,
        }
    }
}

pub trait Transport: Send {
    fn send(&self, frame: &[u8; FRAME_LEN]) -> Result<()>;
    /// Czeka na raport wejściowy do `ms` milisekund; `None` = nic nie przyszło.
    fn recv(&self, buf: &mut [u8], ms: i32) -> Result<Option<usize>>;
}

// ------------------------------------------------------------------ Linux

#[cfg(target_os = "linux")]
pub mod linux {
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Read};
    use std::os::unix::io::AsRawFd;
    use std::path::{Path, PathBuf};

    use super::*;

    const fn ioc(nr: u64, len: usize) -> u64 {
        (3 << 30) | ((len as u64) << 16) | ((b'H' as u64) << 8) | nr
    }
    const HIDIOCSFEATURE: u64 = ioc(0x06, FRAME_LEN);

    /// Szuka `/dev/hidrawN` interfejsu 1 myszy (kabel albo odbiornik).
    pub fn find() -> Option<(PathBuf, Link)> {
        let mut entries: Vec<_> = fs::read_dir("/sys/class/hidraw").ok()?.flatten().map(|e| e.path()).collect();
        entries.sort();
        for d in entries {
            let Ok(uevent) = fs::read_to_string(d.join("device/uevent")) else { continue };
            let mut ids = None;
            let mut phys = "";
            for line in uevent.lines() {
                if let Some(v) = line.strip_prefix("HID_ID=") {
                    let p: Vec<_> = v.split(':').collect();
                    if p.len() == 3 {
                        ids = u32::from_str_radix(p[1], 16).ok().zip(u32::from_str_radix(p[2], 16).ok());
                    }
                } else if let Some(v) = line.strip_prefix("HID_PHYS=") {
                    phys = v;
                }
            }
            if let Some((vid, pid)) = ids {
                if vid == VID as u32 && phys.ends_with("input1") {
                    if let Some(link) = Link::from_pid(pid as u16) {
                        return Some((Path::new("/dev").join(d.file_name()?), link));
                    }
                }
            }
        }
        None
    }

    pub struct Hidraw(File);

    impl Hidraw {
        pub fn open(path: &Path) -> Result<Self> {
            let f = OpenOptions::new().read(true).write(true).open(path).map_err(|e| {
                if e.kind() == io::ErrorKind::PermissionDenied {
                    Error::Permission(path.display().to_string())
                } else {
                    Error::Io(e)
                }
            })?;
            Ok(Hidraw(f))
        }
    }

    impl Transport for Hidraw {
        fn send(&self, frame: &[u8; FRAME_LEN]) -> Result<()> {
            let mut buf = *frame;
            let r = unsafe { libc::ioctl(self.0.as_raw_fd(), HIDIOCSFEATURE as _, buf.as_mut_ptr()) };
            if r < 0 {
                return Err(Error::Io(io::Error::last_os_error()));
            }
            Ok(())
        }

        fn recv(&self, buf: &mut [u8], ms: i32) -> Result<Option<usize>> {
            let mut pfd = libc::pollfd { fd: self.0.as_raw_fd(), events: libc::POLLIN, revents: 0 };
            let r = unsafe { libc::poll(&mut pfd, 1, ms) };
            if r < 0 {
                return Err(Error::Io(io::Error::last_os_error()));
            }
            if r == 0 {
                return Ok(None);
            }
            let mut f = &self.0;
            Ok(Some(f.read(buf)?))
        }
    }
}

// ------------------------------------------------------------------ Windows / macOS

#[cfg(not(target_os = "linux"))]
pub mod hid {
    use super::*;
    use hidapi::{HidApi, HidDevice};

    pub struct Hid {
        cmd: Mutex<HidDevice>,
        notify: Mutex<HidDevice>,
    }

    /// Otwiera kolekcję poleceń (0xFF02) i odpowiedzi (0xFF01) pierwszej znalezionej myszy.
    pub fn open() -> Result<(Hid, Link)> {
        let api = HidApi::new().map_err(|e| Error::Hid(e.to_string()))?;
        let mut cmd = None;
        let mut notify = None;
        let mut link = None;
        for d in api.device_list() {
            let Some(l) = Link::from_pid(d.product_id()) else { continue };
            if d.vendor_id() != VID || d.interface_number() != 1 {
                continue;
            }
            match d.usage_page() {
                0xFF02 if cmd.is_none() => {
                    cmd = Some(d.open_device(&api).map_err(|e| Error::Hid(e.to_string()))?);
                    link = Some(l);
                }
                0xFF01 if notify.is_none() => {
                    notify = Some(d.open_device(&api).map_err(|e| Error::Hid(e.to_string()))?);
                }
                _ => {}
            }
        }
        // macOS: jedno urządzenie na interfejs - wtedy obie role pełni ten sam uchwyt.
        if cmd.is_none() {
            for d in api.device_list() {
                if d.vendor_id() == VID && d.interface_number() == 1 {
                    if let Some(l) = Link::from_pid(d.product_id()) {
                        cmd = Some(d.open_device(&api).map_err(|e| Error::Hid(e.to_string()))?);
                        notify = Some(d.open_device(&api).map_err(|e| Error::Hid(e.to_string()))?);
                        link = Some(l);
                        break;
                    }
                }
            }
        }
        let cmd = cmd.ok_or(Error::NotFound)?;
        let notify = match notify {
            Some(n) => n,
            None => return Err(Error::Hid("brak kolekcji odpowiedzi 0xFF01".into())),
        };
        Ok((Hid { cmd: Mutex::new(cmd), notify: Mutex::new(notify) }, link.unwrap()))
    }

    impl Transport for Hid {
        fn send(&self, frame: &[u8; FRAME_LEN]) -> Result<()> {
            self.cmd.lock().unwrap().send_feature_report(frame).map_err(|e| Error::Hid(e.to_string()))
        }

        fn recv(&self, buf: &mut [u8], ms: i32) -> Result<Option<usize>> {
            match self.notify.lock().unwrap().read_timeout(buf, ms) {
                Ok(0) => Ok(None),
                Ok(n) => Ok(Some(n)),
                Err(e) => Err(Error::Hid(e.to_string())),
            }
        }
    }
}

// ------------------------------------------------------------------ atrapa do testów

/// Atrapa myszy: pamięć EEPROM w RAM, odpowiada jak prawdziwe urządzenie.
#[derive(Default)]
pub struct Mock {
    pub inner: Mutex<MockState>,
}

#[derive(Default)]
pub struct MockState {
    pub mem: Vec<u8>,
    pub sent: Vec<[u8; FRAME_LEN]>,
    pub queue: VecDeque<[u8; FRAME_LEN]>,
    /// ile kolejnych zapytań EEPROM ma zostać bez odpowiedzi (uśpiona mysz)
    pub asleep: usize,
    pub battery: u8,
}

impl Mock {
    pub fn with_memory(mem: Vec<u8>) -> Self {
        let mut m = mem;
        m.resize(0x2000, 0xFF);
        Mock { inner: Mutex::new(MockState { mem: m, battery: 100, ..Default::default() }) }
    }
}

impl Transport for Mock {
    fn send(&self, f: &[u8; FRAME_LEN]) -> Result<()> {
        use crate::proto::*;
        let mut s = self.inner.lock().unwrap();
        s.sent.push(*f);
        let mut r = *f;
        r[0] = REPORT_IN;
        let addr = ((f[3] as usize) << 8) | f[4] as usize;
        let n = f[5] as usize;
        match f[1] {
            CMD_READ | CMD_WRITE if s.asleep > 0 => {
                s.asleep -= 1;
                return Ok(());
            }
            CMD_READ => {
                let data = s.mem[addr..addr + n].to_vec();
                r[6..16].fill(0);
                r[6..6 + n].copy_from_slice(&data);
            }
            CMD_WRITE => {
                let data = f[6..6 + n].to_vec();
                s.mem[addr..addr + n].copy_from_slice(&data);
            }
            CMD_CONNECT_STATUS => {
                r[5] = 1;
                r[6] = 1;
            }
            CMD_IDENTIFY => {
                r[6..14].copy_from_slice(&[0x71, 0xa7, 0x5a, 0xfa, 0x0e, 0x02, 0, 0]);
            }
            CMD_BATTERY => {
                r[5] = 2;
                r[6] = s.battery;
                r[7] = 0;
            }
            _ => {}
        }
        r[16] = checksum(&r[..16]);
        s.queue.push_back(r);
        Ok(())
    }

    fn recv(&self, buf: &mut [u8], _ms: i32) -> Result<Option<usize>> {
        let mut s = self.inner.lock().unwrap();
        match s.queue.pop_front() {
            Some(r) => {
                buf[..FRAME_LEN].copy_from_slice(&r);
                Ok(Some(FRAME_LEN))
            }
            None => Ok(None),
        }
    }
}
