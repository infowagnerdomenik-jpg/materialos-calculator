#!/bin/sh
# Flatpak bauen (flatpak-builder aus Flathub: org.flatpak.Builder; Laufzeit org.kde.Platform/Sdk, Rust-Erweiterung).
#   tools/build-flatpak.sh   → target/materialos-rechner-v<version>.flatpak (Name: tools/release-name.sh)
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
VER=$(sed -n 's/^set(RECHNER_VERSION "\(.*\)")/\1/p' "$ROOT/apps/rechner/CMakeLists.txt")
W="$HOME/.cache/m3e-qt/flatpak"
mkdir -p "$W"
TAR=$("$ROOT/tools/source-tarball.sh")
cp "$TAR" "$W/source.tar.gz"
# nur die Platzhalter des Bauskripts (%%…%%) – @VERSION@ im Manifest füllt der Build selbst (metainfo)
# Prüfsumme des Quellpakets: ohne sie nimmt flatpak-builder sonst den alten Stand aus seinem Zwischenspeicher
SHA=$(sha256sum "$W/source.tar.gz" | cut -d' ' -f1)
sed -e "s|%%TARBALL%%|$W/source.tar.gz|" -e "s|%%VERSION%%|$VER|" -e "s|%%SHA256%%|$SHA|" \
    "$ROOT/packaging/flatpak/de.materialos.qt.Calculator.yml" > "$W/de.materialos.qt.Calculator.yml"
cd "$W"
flatpak run --no-documents-portal --filesystem="$W" org.flatpak.Builder --user --force-clean --disable-rofiles-fuse \
    --state-dir="$W/state" --repo="$W/repo" "$W/build" "$W/de.materialos.qt.Calculator.yml"
NAME=$("$ROOT/tools/release-name.sh" f flatpak)
flatpak build-bundle "$W/repo" "$ROOT/target/$NAME" de.materialos.qt.Calculator \
    --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo
ls -l "$ROOT/target/$NAME"
