#!/bin/sh
# Linux (Entwicklung): Rechner aus dem Quellcode bauen und als „Rechner (Dev)“ für den eigenen Benutzer ins
# Startmenü eintragen (ohne root). Eigene Kennung (…Calculator.Devel), damit der Eintrag die installierten
# Pakete (RPM, Flatpak: de.materialos.qt.Calculator) nicht verdeckt; die Rechner-Taste bleibt bei den Paketen.
#   tools/install-linux.sh            bauen + eintragen
#   tools/install-linux.sh --remove   Eintrag wieder entfernen
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ID=de.materialos.qt.Calculator.Devel
APPS="$HOME/.local/share/applications"
ICONS="$HOME/.local/share/icons/hicolor/scalable/apps"

# frühere Entwickler-Einträge unter der Paket-Kennung entfernen (sie verdeckten RPM und Flatpak)
rm -f "$APPS/de.materialos.qt.Calculator.desktop" "$ICONS/de.materialos.qt.Calculator.svg"

if [ "$1" = "--remove" ]; then
    rm -f "$APPS/$ID.desktop" "$ICONS/$ID.svg"
    command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
    echo "Eintrag entfernt."
    exit 0
fi

export PATH="$HOME/.cargo/bin:$HOME/.local/share/m3e-qt-tools/venv/bin:$PATH"
QT="${QT_ROOT:-$HOME/Qt/6.12.1}"
cmake -S "$ROOT" -B "$ROOT/build/linux" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$QT/gcc_64" -DRECHNER_DESKTOP_ID="$ID" > /dev/null
cmake --build "$ROOT/build/linux"

mkdir -p "$APPS" "$ICONS"
# Icon: dieselbe runde SVG wie das Fenster-Icon der App (wie das Startsymbol auf Android)
cp "$ROOT/apps/rechner/icon/rechner-rund.svg" "$ICONS/$ID.svg"

LANGS="$ROOT/../m3e/apps/rechner/sprachen"
name_of() { sed -n 's/^app\.name[[:space:]]*=[[:space:]]*//p' "$1" | head -1; }
"$ROOT/tools/desktop-entry.sh" "\"$ROOT/build/linux/apps/rechner/rechner\"" "$ICONS/$ID.svg" \
    | sed -e 's/^\(Name\(\[[^]]*\]\)\?=.*\)$/\1 (Dev)/' -e '/^X-KDE-Shortcuts=/d' -e "s/^StartupWMClass=.*/StartupWMClass=$ID/" > "$APPS/$ID.desktop"
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
echo "Eingetragen: „$(name_of "$LANGS/de.txt") (Dev)“ im Startmenü."
