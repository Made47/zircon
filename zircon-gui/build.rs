use cxx_qt_build::{CxxQtBuilder, QmlModule};
use std::fs;

const PAGES: &[&str] = &[
    "qml/Main.qml",
    "qml/ButtonsPage.qml",
    "qml/PerformancePage.qml",
    "qml/LightingPage.qml",
    "qml/SettingsPage.qml",
    "qml/MouseView.qml",
    "qml/ColorSwatch.qml",
    "qml/KeyCapture.qml",
];

fn main() {
    // Języki: każdy plik qml/lang/Lang_<kod>.qml jest wykrywany automatycznie.
    println!("cargo:rerun-if-changed=qml");
    let mut langs: Vec<String> = fs::read_dir("qml/lang")
        .expect("brak katalogu qml/lang")
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().into_string().ok()?;
            Some(n.strip_prefix("Lang_")?.strip_suffix(".qml")?.to_string())
        })
        .collect();
    langs.sort();
    println!("cargo:rustc-env=ZIRCON_LANGS={}", langs.join(","));

    let mut module = QmlModule::new("pl.zircon");
    for p in PAGES {
        module = module.qml_file(*p);
    }
    for code in &langs {
        module = module.qml_file(format!("qml/lang/Lang_{code}.qml"));
    }
    let builder = CxxQtBuilder::new_qml_module(module)
        .files(["src/bridge.rs"])
        .qt_module("Widgets")
        .qt_module("Network")
        .cpp_files(["cpp/trayhelper.h", "cpp/app.cpp"]);
    // MSVC: pliki źródłowe w UTF-8 (polskie znaki w napisach z qmlcachegen)
    let builder = unsafe {
        builder.cc_builder(|cc| {
            if cc.get_compiler().is_like_msvc() {
                cc.flag("/utf-8");
            }
        })
    };
    builder.build();

    // Windows: ikona programu wbudowana w .exe (instalator NSIS tworzy skróty z ikoną z pliku .exe)
    println!("cargo:rerun-if-changed=../packaging/windows/zircon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../packaging/windows/zircon.ico");
        res.set("ProductName", "Zircon XIII");
        res.set("FileDescription", "Zircon XIII – Genesis Zircon XIII mouse settings");
        if let Err(e) = res.compile() {
            println!("cargo:warning=nie udało się dodać ikony do pliku .exe: {e}");
        }
    }
}
