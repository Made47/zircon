#!/usr/bin/env bash
# Kompilacja i instalacja w ~/.local (bez sudo) + reguła udev (z sudo, raz).
set -euo pipefail
cd "$(dirname "$0")"

if ! command -v qmake6 >/dev/null && [ -z "${QMAKE:-}" ]; then
    [ -x /usr/lib64/qt6/bin/qmake ] && export QMAKE=/usr/lib64/qt6/bin/qmake
fi

cargo build --release
install -Dm755 target/release/zirconctl  "$HOME/.local/bin/zirconctl"
install -Dm755 target/release/zircon-gui "$HOME/.local/bin/zircon-gui"
install -Dm644 dist/zircon-gui.desktop   "$HOME/.local/share/applications/zircon-gui.desktop"

# także przy aktualizacji reguły
if ! cmp -s dist/70-zircon.rules /etc/udev/rules.d/70-zircon.rules; then
    echo "Instaluję regułę udev (wymaga sudo)..."
    sudo install -m644 dist/70-zircon.rules /etc/udev/rules.d/70-zircon.rules
    sudo udevadm control --reload-rules && sudo udevadm trigger
fi
echo "Gotowe: zirconctl i zircon-gui w ~/.local/bin, skrót w menu: „Zircon XIII”."
