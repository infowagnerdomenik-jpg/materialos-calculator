#!/bin/sh
# Dateiname eines Release-Pakets: materialos-rechner-v<version>[-<buchstabe><plattform-version>].<endung>
# Normal haben alle Plattformen dieselbe Version; nur wenn eine abweicht (RECHNER_VERSION_W/A/L/F/R/D in
# apps/rechner/CMakeLists.txt), kommt ihre Nummer dazu. Flatpak, RPM und DEB nehmen die Linux-Nummer (l),
# außer sie haben eine eigene.
#   tools/release-name.sh w exe   → materialos-rechner-v2.1.10.exe (oder …-w2.1.11.exe)
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LETTER="$1"; EXT="$2"
CM="$ROOT/apps/rechner/CMakeLists.txt"
get() { sed -n "s/^set($1 \"\(.*\)\")/\1/p" "$CM"; }
VER=$(get RECHNER_VERSION)
UP=$(echo "$LETTER" | tr '[:lower:]' '[:upper:]')
OWN=$(get "RECHNER_VERSION_$UP")
SUFFIX=""
if [ -n "$OWN" ]; then
    SUFFIX="-$LETTER$OWN"
else
    case "$LETTER" in
        f|r|d) LIN=$(get RECHNER_VERSION_L); [ -n "$LIN" ] && SUFFIX="-l$LIN" ;;
    esac
fi
echo "materialos-rechner-v$VER$SUFFIX.$EXT"
