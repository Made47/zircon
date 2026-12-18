//! zirconctl – sterowanie myszą Genesis Zircon XIII z terminala.

use std::process::ExitCode;

use zircon_core::config::GUI_TO_SLOT;
use zircon_core::{keys, Action, Device, Error, KeyEvent, LedMode, Settings};

const HELP: &str = "\
zirconctl – Genesis Zircon XIII (Linux, Windows, macOS)

UŻYCIE:
  zirconctl [info] [--json]          ustawienia, bateria
  zirconctl dpi-level N              aktywny poziom DPI (1..liczba poziomów)
  zirconctl dpi-count N              liczba poziomów DPI (1..8)
  zirconctl dpi N WARTOŚĆ [RRGGBB]   DPI poziomu N (50..26000, co 50) i opcjonalnie kolor
  zirconctl polling HZ               125 | 250 | 500 | 1000
  zirconctl led TRYB [--color RRGGBB] [--brightness 1-10] [--speed 1-10]
                                     TRYB: static breathing prism neon streak color-breathing off
  zirconctl button N AKCJA           N = 1..7, AKCJA: left right middle back forward
                                     dpi-cycle dpi-up dpi-down disable
                                     keys:ctrl+shift+a   fire:ODSTĘP:LICZBA
  zirconctl debounce MS              0..30
  zirconctl lod 1|2
  zirconctl sleep SEKUNDY            10..2550, co 10
  zirconctl motion-sync on|off
  zirconctl angle-snap on|off        prostowanie linii („Predykcja”)
  zirconctl ripple on|off            („Jitter”)
  zirconctl led-off-moving on|off
  zirconctl dump                     surowa pamięć profilu (hex)

Każda zmiana zapisuje tylko zmienione bajty i sprawdza je odczytem.
Przez odbiornik uśpiona mysz nie odpowiada – wtedy rusz nią.";

fn hex_color(s: &str) -> Result<[u8; 3], String> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return Err(format!("zły kolor „{s}” (RRGGBB)"));
    }
    let v = u32::from_str_radix(s, 16).map_err(|_| format!("zły kolor „{s}”"))?;
    Ok([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

fn num<T: std::str::FromStr>(s: Option<&String>, what: &str) -> Result<T, String> {
    s.ok_or(format!("brak wartości: {what}"))?.parse().map_err(|_| format!("zła wartość: {what}"))
}

fn on_off(s: Option<&String>) -> Result<bool, String> {
    match s.map(|x| x.as_str()) {
        Some("on" | "1" | "true") => Ok(true),
        Some("off" | "0" | "false") => Ok(false),
        _ => Err("podaj on albo off".into()),
    }
}

fn parse_action(s: &str) -> Result<Action, String> {
    Ok(match s {
        "left" => Action::Mouse(0x01),
        "right" => Action::Mouse(0x02),
        "middle" => Action::Mouse(0x04),
        "back" => Action::Mouse(0x08),
        "forward" => Action::Mouse(0x10),
        "dpi-cycle" => Action::DpiCycle,
        "dpi-up" => Action::DpiUp,
        "dpi-down" => Action::DpiDown,
        "disable" => Action::Disabled,
        _ => {
            if let Some(k) = s.strip_prefix("keys:") {
                let (m, c) = keys::parse_combo(k).ok_or(format!("nieznany klawisz w „{k}”"))?;
                Action::combo(m, c)
            } else if let Some(f) = s.strip_prefix("fire:") {
                let p: Vec<_> = f.split(':').collect();
                let interval = p.first().and_then(|x| x.parse().ok()).ok_or("fire:ODSTĘP:LICZBA")?;
                let count = p.get(1).and_then(|x| x.parse().ok()).ok_or("fire:ODSTĘP:LICZBA")?;
                Action::Fire { interval, count }
            } else {
                return Err(format!("nieznana akcja „{s}”"));
            }
        }
    })
}

pub fn describe(a: &Action) -> String {
    match a {
        Action::Disabled => "wyłączony".into(),
        Action::Mouse(1) => "lewy".into(),
        Action::Mouse(2) => "prawy".into(),
        Action::Mouse(4) => "środkowy".into(),
        Action::Mouse(8) => "wstecz (przycisk 4)".into(),
        Action::Mouse(0x10) => "naprzód (przycisk 5)".into(),
        Action::Mouse(b) => format!("przycisk 0x{b:02x}"),
        Action::DpiCycle => "DPI pętla".into(),
        Action::DpiUp => "DPI+".into(),
        Action::DpiDown => "DPI−".into(),
        Action::Fire { interval, count } => format!("Fire (odstęp {interval}, {count}×)"),
        Action::Keys(ev) => {
            let parts: Vec<String> = ev
                .iter()
                .filter_map(|e| match e {
                    KeyEvent::ModDown(m) => Some(keys::mods_name(*m)),
                    KeyEvent::KeyDown(k) => Some(keys::key_name(*k)),
                    _ => None,
                })
                .collect();
            format!("klawisze: {}", parts.join(" + "))
        }
        Action::Macro { mode } => format!("makro (tryb 0x{mode:02x})"),
        Action::Multimedia(c) => format!("multimedia 0x{c:02x}"),
        Action::Raw(r) => format!("funkcja {:02x} {:02x} {:02x}", r[0], r[1], r[2]),
    }
}

fn print_settings(d: &mut Device, s: &Settings) -> Result<(), Error> {
    let bat = d.battery()?;
    println!(
        "Mysz: {} ({}), CID 0x{:02x}, MID 0x{:02x}, bateria {bat} %",
        match d.link {
            zircon_core::Link::Cable => "kabel USB-C",
            zircon_core::Link::Receiver => "odbiornik 2.4 GHz",
        },
        d.path,
        d.cid,
        d.mid
    );
    match s.polling_hz {
        Some(hz) => println!("Polling: {hz} Hz"),
        None => println!("Polling: nieznany"),
    }
    println!("DPI: {} poziomów, aktywny {}", s.dpi_count, s.dpi_active + 1);
    for (i, l) in s.dpi.iter().take(s.dpi_count as usize).enumerate() {
        let mark = if i as u8 == s.dpi_active { '*' } else { ' ' };
        println!("  {mark}{}: {:>5}  #{:02x}{:02x}{:02x}", i + 1, l.dpi, l.color[0], l.color[1], l.color[2]);
    }
    match &s.led {
        Some(l) => {
            print!("Podświetlenie: {}, #{:02x}{:02x}{:02x}, jasność {}", l.mode.name(), l.color[0], l.color[1], l.color[2], l.brightness);
            if l.mode.has_speed() {
                print!(", szybkość {}", l.speed);
            }
            println!();
        }
        None => println!("Podświetlenie: nieznany tryb"),
    }
    println!(
        "LOD {} mm, debounce {} ms, uśpienie {} s, motion sync {}, prostowanie linii {}, ripple {}, LED off przy ruchu {}",
        s.lod_mm,
        s.debounce_ms,
        s.sleep_s,
        yn(s.motion_sync),
        yn(s.angle_snap),
        yn(s.ripple),
        yn(s.led_off_moving)
    );
    println!("Przyciski:");
    for (i, slot) in GUI_TO_SLOT.iter().enumerate() {
        println!("  {}: {}", i + 1, describe(&s.buttons[*slot]));
    }
    Ok(())
}

fn yn(b: bool) -> &'static str {
    if b {
        "wł."
    } else {
        "wył."
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("info");
    if matches!(cmd, "-h" | "--help" | "help") {
        println!("{HELP}");
        return Ok(());
    }
    let json = args.iter().any(|a| a == "--json");
    let mut d = Device::open().map_err(|e| e.to_string())?;
    d.on_wait = Some(Box::new(|| eprintln!("Mysz nie odpowiada (pewnie śpi) – rusz nią albo kliknij…")));
    d.begin().map_err(|e| e.to_string())?;
    let a = &args;
    let set = |d: &mut Device, f: &dyn Fn(&mut Settings) -> Result<(), String>| -> Result<(), String> {
        d.update(|s| f(s)).map_err(|e| e.to_string())?;
        println!("OK");
        Ok(())
    };
    match cmd {
        "info" | "--json" => {
            let (_, s) = d.read_settings().map_err(|e| e.to_string())?;
            if json {
                let bat = d.battery().map_err(|e| e.to_string())?;
                let v = serde_json::json!({ "link": d.link, "battery": bat, "cid": d.cid, "mid": d.mid, "settings": s });
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
            } else {
                print_settings(&mut d, &s).map_err(|e| e.to_string())?;
            }
        }
        "dump" => {
            let img = d.read_image().map_err(|e| e.to_string())?;
            for (i, ch) in img.main.chunks(16).enumerate() {
                let hex: Vec<String> = ch.iter().map(|b| format!("{b:02x}")).collect();
                println!("{:04x}: {}", i * 16, hex.join(" "));
            }
        }
        "dpi-level" => {
            let n: u8 = num(a.get(1), "poziom")?;
            set(&mut d, &|s| {
                if n == 0 || n > s.dpi_count {
                    return Err(format!("poziom musi być 1..{}", s.dpi_count));
                }
                s.dpi_active = n - 1;
                Ok(())
            })?
        }
        "dpi-count" => {
            let n: u8 = num(a.get(1), "liczba poziomów")?;
            set(&mut d, &|s| {
                s.dpi_count = n;
                s.dpi_active = s.dpi_active.min(n.saturating_sub(1));
                Ok(())
            })?
        }
        "dpi" => {
            let n: usize = num(a.get(1), "poziom")?;
            let v: u32 = num(a.get(2), "DPI")?;
            if v % 50 != 0 {
                return Err("DPI musi być wielokrotnością 50".into());
            }
            let color = a.get(3).map(|c| hex_color(c)).transpose()?;
            set(&mut d, &|s| {
                let l = s.dpi.get_mut(n.wrapping_sub(1)).ok_or("poziom 1..8")?;
                l.dpi = v;
                if let Some(c) = color {
                    l.color = c;
                }
                Ok(())
            })?
        }
        "polling" => {
            let hz: u16 = num(a.get(1), "Hz")?;
            set(&mut d, &|s| {
                s.polling_hz = Some(hz);
                Ok(())
            })?
        }
        "led" => {
            let mode = LedMode::parse(a.get(1).ok_or("podaj tryb")?).ok_or("nieznany tryb")?;
            let mut color = None;
            let mut bri = None;
            let mut spd = None;
            let mut i = 2;
            while i < a.len() {
                match a[i].as_str() {
                    "--color" => color = Some(hex_color(a.get(i + 1).ok_or("brak koloru")?)?),
                    "--brightness" => bri = Some(num::<u8>(a.get(i + 1), "jasność")?),
                    "--speed" => spd = Some(num::<u8>(a.get(i + 1), "szybkość")?),
                    x => return Err(format!("nieznana opcja {x}")),
                }
                i += 2;
            }
            set(&mut d, &|s| {
                let l = s.led.get_or_insert(zircon_core::Led { mode, color: [255, 255, 255], brightness: 10, speed: 5 });
                l.mode = mode;
                if let Some(c) = color {
                    l.color = c;
                }
                if let Some(b) = bri {
                    l.brightness = b;
                }
                if let Some(v) = spd {
                    l.speed = v;
                }
                Ok(())
            })?
        }
        "button" => {
            let n: usize = num(a.get(1), "przycisk")?;
            let slot = *GUI_TO_SLOT.get(n.wrapping_sub(1)).ok_or("przycisk 1..7")?;
            let act = parse_action(a.get(2).ok_or("podaj akcję")?)?;
            set(&mut d, &|s| {
                s.buttons[slot] = act.clone();
                Ok(())
            })?
        }
        "debounce" => {
            let v: u8 = num(a.get(1), "ms")?;
            set(&mut d, &|s| {
                s.debounce_ms = v;
                Ok(())
            })?
        }
        "lod" => {
            let v: u8 = num(a.get(1), "mm")?;
            set(&mut d, &|s| {
                s.lod_mm = v;
                Ok(())
            })?
        }
        "sleep" => {
            let v: u32 = num(a.get(1), "sekundy")?;
            set(&mut d, &|s| {
                s.sleep_s = v;
                Ok(())
            })?
        }
        "motion-sync" | "angle-snap" | "ripple" | "led-off-moving" => {
            let v = on_off(a.get(1))?;
            let which = cmd.to_string();
            set(&mut d, &|s| {
                match which.as_str() {
                    "motion-sync" => s.motion_sync = v,
                    "angle-snap" => s.angle_snap = v,
                    "ripple" => s.ripple = v,
                    _ => s.led_off_moving = v,
                }
                Ok(())
            })?
        }
        other => return Err(format!("nieznane polecenie „{other}” (zirconctl --help)")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("błąd: {e}");
            ExitCode::FAILURE
        }
    }
}
