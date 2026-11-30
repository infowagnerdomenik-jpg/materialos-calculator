#!/bin/sh
# Alles prüfen: Logiktests (Rust), Linux-Build, Startbild der App ohne Bildschirm.
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$HOME/.local/share/m3e-qt-tools/venv/bin:$PATH"
QT="${QT_ROOT:-$HOME/Qt/6.12.1}"

cmake -S "$ROOT" -B "$ROOT/build/linux" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$QT/gcc_64" > /dev/null
(cd "$ROOT/native" && cargo test --offline --quiet)
cmake --build "$ROOT/build/linux"

# Start ohne QML-Fehler: jede Warnung beim Laden bricht ab
OUT="$(mktemp -d)"
LOG=$("$ROOT/tools/shot.sh" "$OUT/start.png" "" 2>&1 | grep -v "OpenType support missing" || true)
if [ -n "$LOG" ]; then
    echo "$LOG"
    exit 1
fi
[ -s "$OUT/start.png" ] && echo "Start ohne Fehler: $OUT/start.png"
