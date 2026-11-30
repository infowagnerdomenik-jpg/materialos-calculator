#!/bin/sh
# Quellpaket für RPM und Flatpak: m3e-qt plus genau die Teile aus m3e, die der Rechner braucht (Rust-Kerne,
# Schrift, Symbole, Sprachen). m3e selbst bleibt unverändert; nur die Arbeitsbereichs-Datei von cargo wird im
# Paket auf die beiden Kerne gekürzt (sonst wollte cargo auch die übrigen m3e-Kerne samt Abhängigkeiten).
#   tools/source-tarball.sh   → target/materialos-rechner-<version>.tar.gz
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
M3E="$ROOT/../m3e"
VER=$(sed -n 's/^set(RECHNER_VERSION "\(.*\)")/\1/p' "$ROOT/apps/rechner/CMakeLists.txt")
NAME="materialos-rechner-$VER"
TMP=$(mktemp -d)
D="$TMP/$NAME"
mkdir -p "$D/m3e-qt/native" "$D/m3e-qt/tools" "$D/m3e/apps/rechner" "$D/m3e/packages/m3e/fonts" \
         "$D/m3e/packages/m3e/assets" "$D/m3e/crates" "$D/m3e/third_party"
cp -r "$ROOT/CMakeLists.txt" "$ROOT/README.md" "$ROOT/LICENSE" "$ROOT/LICENSES" "$ROOT/THIRD_PARTY.md" "$ROOT/lib" "$ROOT/apps" "$ROOT/packaging" "$D/m3e-qt/"
cp -r "$ROOT/native/Cargo.toml" "$ROOT/native/Cargo.lock" "$ROOT/native/src" "$D/m3e-qt/native/"
cp "$ROOT/tools/desktop-entry.sh" "$D/m3e-qt/tools/"
cp "$M3E/LICENSE" "$D/m3e/"
cp -r "$M3E/crates/m3e-core" "$D/m3e/crates/"
cp -r "$M3E/apps/rechner/native" "$M3E/apps/rechner/sprachen" "$D/m3e/apps/rechner/"
cp "$M3E/packages/m3e/fonts/GoogleSansFlex.ttf" "$D/m3e/packages/m3e/fonts/"
cp "$M3E/packages/m3e/assets/symbols.tsv" "$D/m3e/packages/m3e/assets/"
cp -r "$M3E/packages/m3e/sprachen" "$D/m3e/packages/m3e/"
cp -r "$M3E/third_party/material-colors" "$D/m3e/third_party/"
sed 's|^members = .*|members = ["crates/m3e-core", "apps/rechner/native"]|' "$M3E/Cargo.toml" > "$D/m3e/Cargo.toml"
# material-colors (Kopie im Paket): die optionalen Abhängigkeiten (ahash, indexmap, serde – nur für
# Zusatzfunktionen, die der Rechner nicht nutzt) streichen, damit cargo ohne Netz auskommt (Flatpak baut offline)
MC="$D/m3e/third_party/material-colors/Cargo.toml"
awk '
  /^\[dependencies\.(ahash|indexmap|serde)\]/ { skip = 1; next }
  /^\[/ { skip = 0 }
  skip { next }
  /^quantize = \[/ { inq = 1; next }
  inq { if ($0 ~ /^\]/) inq = 0; next }
  /^serde = \["dep:serde"\]/ { next }
  /"(indexmap|serde|ahash)\?\// { next }
  { print }
' "$MC" > "$MC.neu" && mv "$MC.neu" "$MC"
rm -f "$D/m3e/third_party/material-colors/Cargo.lock"
(cd "$D/m3e-qt/native" && "${CARGO:-$HOME/.cargo/bin/cargo}" generate-lockfile --offline -q)
find "$D" -type d \( -name target -o -name build -o -name .gradle \) -prune -exec rm -rf {} +
mkdir -p "$ROOT/target"
tar -C "$TMP" -czf "$ROOT/target/$NAME.tar.gz" "$NAME"
rm -rf "$TMP"
echo "$ROOT/target/$NAME.tar.gz"
