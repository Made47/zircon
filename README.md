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

## Download

Packages are built by GitHub Actions with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager)
(configs in `packaging/<os>/Packager.toml`) and attached to every [release](https://github.com/Made47/zircon/releases):

| File | System | `zirconctl` in PATH |
|---|---|---|
| `zircon-windows-<arch>-setup.exe` | Windows 10/11 – installer, current user, no admin rights | optional checkbox in the installer |
| `zircon-windows-<arch>.zip` | Windows – portable | no (run it from the folder) |
| `zircon-macos-<arch>.dmg` | macOS 12+ – drag *Zircon XIII.app* to Applications | no, see below |
| `zircon-linux-<arch>.deb` | Ubuntu 24.04 (uses system Qt) | yes (`/usr/bin`) |
| `zircon-linux-<arch>.AppImage` | most Linux distributions (Qt included) | no – GUI only |
| `zircon-archlinux-x86_64.tar.gz` | Arch Linux – unpack and run `makepkg -si` | yes (`/usr/bin`) |
| `zircon-linux-<arch>.tar.gz` | any Linux with Qt 6 – `./install.sh` | yes (`~/.local/bin`) |

The `.deb` and Arch packages install the udev rule, so the mouse works without `sudo`
after you re-plug the receiver. With the AppImage install the rule once yourself:
`sudo cp 70-zircon.rules /etc/udev/rules.d/ && sudo udevadm control --reload && sudo udevadm trigger`
(the file is in `dist/`).

macOS: `zirconctl` is inside the app bundle. To use it from a terminal:
`sudo ln -s "/Applications/Zircon XIII.app/Contents/MacOS/zirconctl" /usr/local/bin/zirconctl`

## Install (Linux, from source)

Fedora: `sudo dnf install cargo qt6-qtbase-devel qt6-qtdeclarative-devel`
Ubuntu/Debian: `sudo apt install cargo qt6-base-dev qt6-declarative-dev qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs`

```sh
./install.sh        # builds, installs to ~/.local/bin and adds the udev rule (sudo, once)
```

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
