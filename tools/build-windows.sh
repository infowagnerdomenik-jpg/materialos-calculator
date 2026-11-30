#!/bin/sh
# Windows-Version von Linux aus bauen (Fedora: mingw64-qt6-*, mingw64-gcc-c++, mingw32-nsis; Rust-Ziel
# x86_64-pc-windows-gnu). Ergebnis: Programmordner und Setup (nur für den eigenen Benutzer, ohne Admin).
#   tools/build-windows.sh   → target/materialos-rechner-v<version>.exe (Name: tools/release-name.sh)
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"
VER=$(sed -n 's/^set(RECHNER_VERSION "\(.*\)")/\1/p' "$ROOT/apps/rechner/CMakeLists.txt")
SYS=/usr/x86_64-w64-mingw32/sys-root/mingw
B="$ROOT/build/windows"
mingw64-cmake -S "$ROOT" -B "$B" -G Ninja -DCMAKE_BUILD_TYPE=Release -DRECHNER_TEST_HOOKS=OFF > /dev/null
cmake --build "$B"

# ── Programmordner: exe, Qt-Plugins und -QML-Module, die der Rechner braucht, dazu alle DLLs, die sie laden ──
OUT="$ROOT/target/windows/Rechner"
rm -rf "$OUT"; mkdir -p "$OUT"
x86_64-w64-mingw32-strip -o "$OUT/rechner.exe" "$B/rechner.exe"
for p in platforms/qwindows.dll imageformats/qsvg.dll iconengines/qsvgicon.dll; do
    mkdir -p "$OUT/plugins/$(dirname "$p")"
    cp "$SYS/lib/qt6/plugins/$p" "$OUT/plugins/$p"
done
mkdir -p "$OUT/qml/QtQuick"
cp -r "$SYS/lib/qt6/qml/QtQml" "$OUT/qml/"
rm -rf "$OUT/qml/QtQml/XmlListModel"   # braucht der Rechner nicht
cp "$SYS/lib/qt6/qml/QtQuick/qmldir" "$SYS/lib/qt6/qml/QtQuick/qtquick2plugin.dll" "$SYS/lib/qt6/qml/QtQuick/plugins.qmltypes" "$OUT/qml/QtQuick/"
cp -r "$SYS/lib/qt6/qml/QtQuick/Window" "$SYS/lib/qt6/qml/QtQuick/Effects" "$OUT/qml/QtQuick/"
printf '[Paths]\nPlugins = plugins\nQmlImports = qml\n' > "$OUT/qt.conf"
# abhängige DLLs (rekursiv, aus dem MinGW-Systemordner)
needed() { x86_64-w64-mingw32-objdump -p "$1" | sed -n 's/^\s*DLL Name: //p'; }
LIST=$(mktemp)
find "$OUT" -name '*.exe' -o -name '*.dll' > "$LIST"
while [ -s "$LIST" ]; do
    NEXT=$(mktemp)
    while IFS= read -r f; do
        for d in $(needed "$f"); do
            if [ ! -e "$OUT/$d" ] && [ -e "$SYS/bin/$d" ]; then
                cp "$SYS/bin/$d" "$OUT/$d"
                echo "$OUT/$d" >> "$NEXT"
            fi
        done
    done < "$LIST"
    mv "$NEXT" "$LIST"
done
rm -f "$LIST"
find "$OUT" -name '*.dll' -exec x86_64-w64-mingw32-strip --strip-unneeded {} + 2>/dev/null || true
# ── Lizenzen: eigene (MIT) samt Drittanbietern, dazu die Lizenztexte aller mitgelieferten Bibliotheken ──
LIC="$OUT/licenses"
mkdir -p "$LIC"
cp "$ROOT/LICENSE" "$OUT/LICENSE.txt"
cp "$ROOT/THIRD_PARTY.md" "$LIC/THIRD_PARTY.md"
cp -r "$ROOT/LICENSES" "$LIC/MaterialOS"
for dll in $(cd "$OUT" && find . -name '*.dll' -printf '%P\n'); do
    src=$(find "$SYS" -name "$(basename "$dll")" -path "*$dll" 2>/dev/null | head -1)
    [ -n "$src" ] || src=$(find "$SYS" -name "$(basename "$dll")" 2>/dev/null | head -1)
    rpm -qf --qf '%{NAME}\n' "$src" 2>/dev/null
done | sort -u | while read -r pkg; do
    dest="$LIC/${pkg#mingw64-}"
    mkdir -p "$dest"
    # Lizenztexte des Pakets (Fedora legt sie unter licenses/ oder doc/ ab)
    for f in $(rpm -ql "$pkg" | grep -iE '^/usr/share/licenses/|^/usr/share/doc/.*/(copying|licen[cs]e|readme)[^/]*$'); do
        [ -f "$f" ] && cp "$f" "$dest/"
    done
    # zlib: der Lizenztext steht im Kopf von zlib.h
    if [ "$pkg" = mingw64-zlib ] && [ -z "$(ls -A "$dest")" ]; then
        sed -n '/Copyright (C)/,/\*\//p' "$SYS/include/zlib.h" > "$dest/LICENSE.txt"
    fi
done

# ── Setup ──
LANGFILE="$ROOT/build/windows/languages.nsh"
"$ROOT/tools/nsis-languages.sh" "$ROOT/../m3e" > "$LANGFILE"
makensis -V2 -DVERSION="$VER" -DLANGUAGES="$LANGFILE" -DSRC="$OUT" -DICON="$ROOT/apps/rechner/icon/rechner.ico" \
    -DOUTFILE="$ROOT/target/$("$ROOT/tools/release-name.sh" w exe)" "$ROOT/packaging/windows/rechner.nsi"
ls -l "$ROOT/target/$("$ROOT/tools/release-name.sh" w exe)"
