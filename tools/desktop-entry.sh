#!/bin/sh
# Startmenü-Eintrag des Rechners (Linux) auf die Standardausgabe – für install-linux.sh, RPM und Flatpak.
# Name in allen Sprachen aus den Sprachdateien des Rechners (app.name), Grundsprache Englisch.
# Die Rechner-Taste der Tastatur öffnet ihn (KDE: X-KDE-Shortcuts).
#   tools/desktop-entry.sh <Exec> <Icon> [m3e-Ordner]
EXEC="$1"; ICON="$2"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
M3E="${3:-$ROOT/../m3e}"
LANGS="$M3E/apps/rechner/sprachen"
name_of() { sed -n 's/^app\.name[[:space:]]*=[[:space:]]*//p' "$1" | head -1; }

echo "[Desktop Entry]"
echo "Type=Application"
echo "Name=$(name_of "$LANGS/en.txt")"
for f in "$LANGS"/*.txt; do
    tag=$(basename "$f" .txt)
    [ "$tag" = "en" ] && continue
    case "$tag" in
        sr-Latn) locale="sr@latin" ;;
        *) locale=$(echo "$tag" | tr '-' '_') ;;
    esac
    n=$(name_of "$f")
    [ -n "$n" ] && echo "Name[$locale]=$n"
done
echo "Exec=$EXEC"
echo "Icon=$ICON"
echo "Categories=Utility;Calculator;"
echo "Keywords=calculator;math;"
echo "Terminal=false"
echo "StartupWMClass=de.materialos.qt.Calculator"
echo "X-KDE-Shortcuts=Calculator"
