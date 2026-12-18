# Zircon XIII – Genesis Zircon XIII without the vendor software

Open-source settings app for the **Genesis Zircon XIII** wireless mouse
(2.4 GHz receiver `25a7:fa7c`, USB-C cable `25a7:fa7b`) on Linux, Windows and macOS:
a Qt 6 / QML window (`zircon-gui`) and a command-line tool (`zirconctl`).

The protocol was reverse-engineered from USB captures and the vendor driver –
see [PROTOCOL.md](PROTOCOL.md) (Polish). [Polska wersja README](README.pl.md).

> This project was created with the help of AI (Claude).

## Features

| | GUI | CLI |
|---|---|---|
| Battery level, connection (receiver / cable) | ✅ | ✅ |
| DPI: 1–8 levels, 50–26000 DPI, level colours, active level | ✅ | ✅ |
| Polling rate, LOD, motion sync, angle snapping, jitter suppression, sleep timer | ✅ | ✅ |
| Lighting: 7 modes, colour, brightness, speed, off while moving | ✅ | ✅ |
| Buttons 1–7: mouse buttons, DPI cycle/+/−, key combos, burst fire, disable | ✅ | ✅ |
| Debounce | ✅ | ✅ |
| Export / import settings (JSON) | ✅ | `--json` |
| Tray icon with DPI switching, autostart, 15 languages | ✅ | – |
| Macros, profiles 2–4, multimedia keys | not yet | not yet |

Changes are written to the mouse right away; only the bytes that changed are written
and every write is verified by reading it back.

Over the 2.4 GHz receiver a sleeping mouse does not answer configuration commands –
move it or click when the app asks you to.

## Install (Linux, from source)

Fedora: `sudo dnf install cargo qt6-qtbase-devel qt6-qtdeclarative-devel`
Ubuntu/Debian: `sudo apt install cargo qt6-base-dev qt6-declarative-dev qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs`

```sh
./install.sh        # builds, installs to ~/.local/bin and adds the udev rule (sudo, once)
```

Windows and macOS packages are built by GitHub Actions (`.github/workflows/build.yml`).

## Command line

```sh
zirconctl                       # show settings
zirconctl --json
zirconctl dpi-level 3
zirconctl dpi 1 800 ff0000
zirconctl polling 1000
zirconctl led breathing --color 00ff88 --brightness 8 --speed 4
zirconctl button 4 keys:ctrl+c
zirconctl --help
```

## Adding a language

Copy `zircon-gui/qml/lang/Lang_en.qml` to `Lang_<code>.qml`, change `code` and `name`
and translate the values. The file is picked up automatically at build time.

## License

MIT. Genesis and Zircon are trademarks of Impakt S.A.; this project is not affiliated with them.
