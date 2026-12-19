# Zircon XIII – Genesis Zircon XIII bez programu producenta

Otwarty program do ustawień bezprzewodowej myszy **Genesis Zircon XIII**
(odbiornik 2.4 GHz `25a7:fa7c`, kabel USB-C `25a7:fa7b`) na Linuksa, Windows i macOS:
okno Qt 6 / QML (`zircon-gui`) i narzędzie terminalowe (`zirconctl`).

Protokół został rozpracowany z nagrań USB i sterownika producenta – opis w [PROTOCOL.md](PROTOCOL.md).

> Program powstał z pomocą sztucznej inteligencji (Claude).

## Funkcje

| | GUI | CLI |
|---|---|---|
| Poziom baterii, połączenie (odbiornik / kabel) | ✅ | ✅ |
| DPI: 1–8 poziomów, 50–26000 DPI, kolory poziomów, aktywny poziom | ✅ | ✅ |
| Polling, LOD, motion sync, prostowanie linii, tłumienie drgań, czas uśpienia | ✅ | ✅ |
| Podświetlenie: 7 trybów, kolor, jasność, szybkość, wyłączanie przy ruchu | ✅ | ✅ |
| Przyciski 1–7: przyciski myszy, DPI pętla/+/−, kombinacje klawiszy, seria (Fire), wyłączenie | ✅ | ✅ |
| Debounce | ✅ | ✅ |
| Eksport / import ustawień (JSON) | ✅ | `--json` |
| Ikona w zasobniku z przełączaniem DPI, autostart, 15 języków | ✅ | – |
| Makra, profile 2–4, klawisze multimedialne | jeszcze nie | jeszcze nie |

Zmiany trafiają do myszy od razu; zapisywane są tylko zmienione bajty, a każdy zapis
jest sprawdzany odczytem.

Przez odbiornik 2.4 GHz uśpiona mysz nie odpowiada na komendy konfiguracji –
rusz nią albo kliknij, gdy program o to poprosi.

## Pobieranie

Paczki buduje GitHub Actions przy pomocy [cargo-packager](https://github.com/crabnebula-dev/cargo-packager)
(konfiguracja w `packaging/<system>/Packager.toml`); trafiają do każdego [wydania](https://github.com/Made47/zircon/releases):

| Plik | System | `zirconctl` w PATH |
|---|---|---|
| `zircon-windows-<arch>-setup.exe` | Windows 10/11 – instalator, bieżący użytkownik, bez uprawnień administratora | opcja do zaznaczenia w instalatorze |
| `zircon-windows-<arch>.zip` | Windows – wersja przenośna | nie (uruchamiaj z folderu) |
| `zircon-macos-<arch>.dmg` | macOS 12+ – przeciągnij *Zircon XIII.app* do Aplikacji | nie, patrz niżej |
| `zircon-linux-<arch>.deb` | Ubuntu 24.04 (Qt z systemu) | tak (`/usr/bin`) |
| `zircon-linux-<arch>.AppImage` | większość dystrybucji Linuksa (Qt w środku) | nie – tylko okno |
| `zircon-archlinux-x86_64.tar.gz` | Arch Linux – rozpakuj i uruchom `makepkg -si` | tak (`/usr/bin`) |
| `zircon-linux-<arch>.tar.gz` | dowolny Linux z Qt 6 – `./install.sh` | tak (`~/.local/bin`) |

Paczki `.deb` i Arch instalują regułę udev, więc mysz działa bez `sudo` po ponownym
podłączeniu odbiornika. Przy AppImage zainstaluj regułę raz samodzielnie:
`sudo cp 70-zircon.rules /etc/udev/rules.d/ && sudo udevadm control --reload && sudo udevadm trigger`
(plik jest w `dist/`).

macOS: `zirconctl` jest wewnątrz pakietu aplikacji. Żeby używać go w terminalu:
`sudo ln -s "/Applications/Zircon XIII.app/Contents/MacOS/zirconctl" /usr/local/bin/zirconctl`

## Instalacja (Linux, ze źródeł)

Fedora: `sudo dnf install cargo qt6-qtbase-devel qt6-qtdeclarative-devel`
Ubuntu/Debian: `sudo apt install cargo qt6-base-dev qt6-declarative-dev qml6-module-qtquick-controls qml6-module-qtquick-layouts qml6-module-qtquick-dialogs`

```sh
./install.sh        # kompiluje, instaluje w ~/.local/bin i dodaje regułę udev (sudo, raz)
```

## Terminal

```sh
zirconctl                       # pokaż ustawienia
zirconctl --json
zirconctl dpi-level 3
zirconctl dpi 1 800 ff0000
zirconctl polling 1000
zirconctl led breathing --color 00ff88 --brightness 8 --speed 4
zirconctl button 4 keys:ctrl+c
zirconctl --help
```

## Nowy język

Skopiuj `zircon-gui/qml/lang/Lang_en.qml` jako `Lang_<kod>.qml`, zmień `code` i `name`
i przetłumacz wartości. Plik zostanie wykryty przy kompilacji.

## Licencja

MIT. Genesis i Zircon są znakami towarowymi Impakt S.A.; projekt nie jest z nimi powiązany.
