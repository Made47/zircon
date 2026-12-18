use crate::config::*;
use crate::proto::*;
use crate::transport::{Link, Mock};
use crate::*;

/// Pamięć odczytana z prawdziwej myszy (przechwycenie programu Genesis).
fn captured() -> Vec<u8> {
    let hex = include_str!("fixture_capture.hex").trim();
    (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap()).collect()
}

fn device(mem: Vec<u8>) -> Device {
    let mut d = Device::with_transport(Box::new(Mock::with_memory(mem)), Link::Receiver, "mock".into()).unwrap();
    d.begin().unwrap();
    d
}

#[test]
fn checksum_matches_captured_frames() {
    // zapytania programu Genesis z przechwycenia
    assert_eq!(request(0x03, 0, 0, &[])[16], 0x4A);
    assert_eq!(request(0x08, 0x0004, 2, &[])[16], 0x3F);
    assert_eq!(request(0x02, 0, 1, &[1])[16], 0x49);
    let r = request(0x01, 0, 8, &[0x16, 0x4d, 0x0b, 0x39]);
    assert_eq!(r[16], 0x9D);
}

#[test]
fn decodes_real_mouse() {
    let mut d = device(captured());
    assert_eq!((d.cid, d.mid), (0x0E, 0x02));
    let (_, s) = d.read_settings().unwrap();
    assert_eq!(s.polling_hz, Some(1000));
    assert_eq!(s.dpi_count, 6);
    assert_eq!(s.dpi_active, 1);
    let dpis: Vec<u32> = s.dpi.iter().take(7).map(|l| l.dpi).collect();
    assert_eq!(dpis, [400, 800, 1600, 2400, 3200, 6400, 12000]);
    assert_eq!(s.dpi[7].dpi, 19000);
    assert_eq!(s.dpi[1].color, [0x02, 0xa5, 0xfd]);
    let led = s.led.clone().unwrap();
    assert_eq!((led.mode, led.color, led.brightness), (LedMode::Static, [0, 0x54, 0xff], 6));
    assert_eq!((s.debounce_ms, s.sleep_s, s.lod_mm), (8, 300, 1));
    let b = |gui: usize| &s.buttons[GUI_TO_SLOT[gui - 1]];
    assert_eq!(*b(1), Action::Mouse(1));
    assert_eq!(*b(4), Action::combo(0, 0x0B)); // H
    assert_eq!(*b(5), Action::combo(0, 0x49)); // Insert
    assert_eq!(*b(6), Action::DpiCycle);
    assert_eq!(*b(7), Action::combo(keys::MOD_ALT, 0x3D)); // Alt+F4
}

#[test]
fn unchanged_settings_write_nothing() {
    let mut d = device(captured());
    let (img, s) = d.read_settings().unwrap();
    let mut new = img.clone();
    s.encode(&mut new).unwrap();
    assert_eq!(img, new, "kodowanie bez zmian musi dać ten sam obraz bajt w bajt");
}

#[test]
fn update_writes_only_changed_bytes() {
    let mut d = device(captured());
    let s = d
        .update(|s| {
            s.dpi_active = 3;
            s.dpi[0].dpi = 26000;
            s.led.as_mut().unwrap().mode = LedMode::Breathing;
            s.led.as_mut().unwrap().speed = 3;
            s.buttons[GUI_TO_SLOT[4]] = Action::combo(keys::MOD_CTRL | keys::MOD_SHIFT, 0x06);
            Ok(())
        })
        .unwrap();
    assert_eq!(s.dpi_active, 3);
    assert_eq!(s.dpi[0].dpi, 26000);
    assert_eq!(s.led.as_ref().unwrap().mode, LedMode::Breathing);
    assert_eq!(s.led.as_ref().unwrap().speed, 3);
    // świeży odczyt z „myszy”
    let (_, again) = d.read_settings().unwrap();
    assert_eq!(again, s);
    assert_eq!(again.buttons[GUI_TO_SLOT[4]], Action::combo(3, 0x06));
}

#[test]
fn dpi_encoding_round_trip() {
    for dpi in (50..=26000).step_by(50) {
        let [x, y, mul] = encode_dpi(dpi);
        assert_eq!(x, y);
        assert_eq!(decode_dpi(x, mul), dpi);
    }
    assert_eq!(encode_dpi(400), [7, 7, 0]);
    assert_eq!(encode_dpi(6400), [0x7f, 0x7f, 0]);
}

#[test]
fn combo_blocks_match_mouse() {
    assert_eq!(encode_combo(&[KeyEvent::KeyDown(0x0B), KeyEvent::KeyUp(0x0B)]), [2, 0x81, 0x0b, 0, 0x41, 0x0b, 0, 0x7b]);
    let alt_f4 = Action::combo(keys::MOD_ALT, 0x3D);
    let Action::Keys(ev) = alt_f4 else { panic!() };
    assert_eq!(encode_combo(&ev), [4, 0x80, 4, 0, 0x81, 0x3d, 0, 0x40, 4, 0, 0x41, 0x3d, 0, 0x4d]);
}

#[test]
fn waits_for_sleeping_mouse() {
    let mock = Mock::with_memory(captured());
    mock.inner.lock().unwrap().asleep = 6;
    let mut d = Device::with_transport(Box::new(mock), Link::Receiver, "mock".into()).unwrap();
    let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let f2 = flag.clone();
    d.on_wait = Some(Box::new(move || f2.store(true, std::sync::atomic::Ordering::SeqCst)));
    d.begin().unwrap();
    assert_eq!(d.read(2, 2).unwrap(), [6, 0x4f]);
    assert!(flag.load(std::sync::atomic::Ordering::SeqCst), "powinien poprosić o ruch myszą");
}

#[test]
fn rejects_bad_values() {
    let mut d = device(captured());
    assert!(d.update(|s| {
        s.polling_hz = Some(300);
        Ok(())
    })
    .is_err());
    assert!(d.update(|s| {
        s.dpi_active = 7;
        Ok(())
    })
    .is_err());
}

#[test]
fn key_names() {
    assert_eq!(keys::parse_combo("alt+f4"), Some((keys::MOD_ALT, 0x3D)));
    assert_eq!(keys::parse_combo("Ctrl+Shift+Esc"), Some((3, 0x29)));
    assert_eq!(keys::key_name(0x49), "Insert");
    assert_eq!(keys::key_code("h"), Some(0x0B));
}
