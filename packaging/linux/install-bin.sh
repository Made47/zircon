#!/usr/bin/env bash
# Instalacja gotowych plików (bez kompilacji) w ~/.local + reguła udev (sudo, raz).
# Wymaga Qt 6 z systemu, np. Fedora: sudo dnf install qt6-qtbase qt6-qtdeclarative
#                          Ubuntu/Debian: sudo apt install qml6-module-qtquick-controls qml6-module-qtquick-layouts \
#                                         qml6-module-qtquick-dialogs qml6-module-qtquick-window libqt6widgets6 libqt6network6
set -euo pipefail
cd "$(dirname "$0")"
install -Dm755 zirconctl  "$HOME/.local/bin/zirconctl"
install -Dm755 zircon-gui "$HOME/.local/bin/zircon-gui"
install -Dm644 zircon-gui.desktop "$HOME/.local/share/applications/zircon-gui.desktop"
# także przy aktualizacji reguły
if ! cmp -s 70-zircon.rules /etc/udev/rules.d/70-zircon.rules; then
    echo "Instaluję regułę udev (wymaga sudo)..."
    sudo install -m644 70-zircon.rules /etc/udev/rules.d/70-zircon.rules
    sudo udevadm control --reload-rules && sudo udevadm trigger
fi
echo "Gotowe: zirconctl i zircon-gui w ~/.local/bin, skrót w menu: „Zircon XIII”."
