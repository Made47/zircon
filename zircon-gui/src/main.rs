//! zircon-gui – panel ustawień myszy Genesis Zircon XIII (Rust + Qt 6 / QML).
//!
//! Opcje: `--minimized` (lub `--hidden`) – start od razu w zasobniku (używa tego autostart).

// Windows: aplikacja okienkowa, bez okna konsoli.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod autostart;
mod bridge;
mod settings;

extern "C" {
    /// cpp/app.cpp: QApplication, silnik QML, ikona w zasobniku. Zwraca kod wyjścia.
    fn zircon_gui_run(start_hidden: i32) -> i32;
}

fn main() {
    let hidden = std::env::args().skip(1).any(|a| a == "--minimized" || a == "--hidden");
    // Bez ustawionego stylu Qt Quick Controls użyj Fusion (zgodny z paletą systemu, także ciemną).
    if std::env::var_os("QT_QUICK_CONTROLS_STYLE").is_none() {
        std::env::set_var("QT_QUICK_CONTROLS_STYLE", "Fusion");
    }
    let code = unsafe { zircon_gui_run(i32::from(hidden)) };
    std::process::exit(code);
}
