#!/usr/bin/env bash
# Wywoływany przez cargo-packager przed każdym formatem (CARGO_PACKAGER_FORMAT).
# Po zbudowaniu .app, a przed .dmg: dołącza Qt (macdeployqt) i podpisuje pakiet ad-hoc
# (bez konta Apple Developer – wystarcza, żeby aplikacja się uruchamiała).
set -euo pipefail
[ "${CARGO_PACKAGER_FORMAT:-}" = "dmg" ] || exit 0
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
APP="$ROOT/pkg-out/Zircon XIII.app"
[ -d "$APP" ] || { echo "Brak $APP – najpierw format app" >&2; exit 1; }
macdeployqt "$APP" -qmldir="$ROOT/zircon-gui/qml" -always-overwrite
codesign --force --deep --sign - "$APP"
