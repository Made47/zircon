//! Ramka protokołu (patrz PROTOCOL.md).
//!
//! Host → mysz: Feature, Report ID 0x08, 17 bajtów:
//! `08 CMD 00 ADR_HI ADR_LO DŁ dane[10] SUMA`, SUMA = 0x55 − suma bajtów 0..15.
//! Mysz → host: Input, Report ID 0x09, ten sam układ; bajt 2 = status (0 = OK).

pub const FRAME_LEN: usize = 17;
pub const REPORT_OUT: u8 = 0x08;
pub const REPORT_IN: u8 = 0x09;
pub const MAX_DATA: usize = 10;

pub const CMD_IDENTIFY: u8 = 0x01;
pub const CMD_DRIVER_STATUS: u8 = 0x02;
pub const CMD_CONNECT_STATUS: u8 = 0x03;
pub const CMD_BATTERY: u8 = 0x04;
pub const CMD_WRITE: u8 = 0x07;
pub const CMD_READ: u8 = 0x08;
pub const CMD_CUR_PROFILE: u8 = 0x0E;

/// `(0x55 − suma) & 0xFF`
pub fn checksum(b: &[u8]) -> u8 {
    b.iter().fold(0x55u8, |a, &x| a.wrapping_sub(x))
}

/// Buduje ramkę zapytania.
pub fn request(cmd: u8, addr: u16, len: u8, data: &[u8]) -> [u8; FRAME_LEN] {
    assert!(data.len() <= MAX_DATA);
    let mut f = [0u8; FRAME_LEN];
    f[0] = REPORT_OUT;
    f[1] = cmd;
    f[3] = (addr >> 8) as u8;
    f[4] = addr as u8;
    f[5] = len;
    f[6..6 + data.len()].copy_from_slice(data);
    f[16] = checksum(&f[..16]);
    f
}

/// Wynik sprawdzenia raportu wejściowego.
#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    /// To nie jest odpowiedź na to zapytanie (inny raport albo spóźnione echo).
    Other,
    /// Uszkodzona ramka albo błąd zgłoszony przez mysz.
    Bad(u8),
    Ok(Vec<u8>),
}

/// Sprawdza, czy `r` jest odpowiedzią na zapytanie `req`.
pub fn parse_reply(req: &[u8; FRAME_LEN], r: &[u8]) -> Reply {
    if r.len() < FRAME_LEN || r[0] != REPORT_IN || r[1] != req[1] {
        return Reply::Other;
    }
    let addressed = matches!(req[1], CMD_READ | CMD_WRITE);
    if addressed && (r[3], r[4]) != (req[3], req[4]) {
        return Reply::Other;
    }
    if checksum(&r[..16]) != r[16] {
        return Reply::Bad(0xFF);
    }
    if r[2] != 0 {
        return Reply::Bad(r[2]);
    }
    let n = (r[5] as usize).min(MAX_DATA);
    Reply::Ok(r[6..6 + n].to_vec())
}
