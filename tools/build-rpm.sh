#!/bin/sh
# Fedora-Paket (RPM) bauen – gegen das System-Qt (dnf: qt6-qt*-devel), Rust aus ~/.cargo.
#   tools/build-rpm.sh   → target/materialos-rechner-v<version>.rpm (Name: tools/release-name.sh)
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"
VER=$(sed -n 's/^set(RECHNER_VERSION "\(.*\)")/\1/p' "$ROOT/apps/rechner/CMakeLists.txt")
TOP="$HOME/.cache/m3e-qt/rpmbuild"
rm -rf "$TOP"; mkdir -p "$TOP/SOURCES" "$TOP/SPECS"
TAR=$("$ROOT/tools/source-tarball.sh")
cp "$TAR" "$TOP/SOURCES/"
# nur die Platzhalter des Bauskripts (%%…%%) – @VERSION@ in der metainfo füllt die Spec selbst
sed -e "s/%%VERSION%%/$VER/g" -e "s/%%CHANGELOG_DATE%%/$(LC_ALL=C date '+%a %b %d %Y')/" \
    "$ROOT/packaging/rpm/materialos-rechner.spec" > "$TOP/SPECS/materialos-rechner.spec"
# --nodeps: cargo/rust kommen hier aus rustup statt aus dnf
rpmbuild --define "_topdir $TOP" --nodeps -bb "$TOP/SPECS/materialos-rechner.spec"
NAME=$("$ROOT/tools/release-name.sh" r rpm)
cp "$TOP"/RPMS/*/materialos-rechner-"$VER"-*.rpm "$ROOT/target/$NAME"
ls -l "$ROOT/target/$NAME"
