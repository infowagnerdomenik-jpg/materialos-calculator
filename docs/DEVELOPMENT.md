# Development

German version: [`ENTWICKLUNG.md`](ENTWICKLUNG.md)

MaterialOS Calculator is built from one codebase for Android, Linux and Windows: all logic in **Rust**,
the interface in **Qt Quick (QML)** with its own Material 3 Expressive components (the "M3E" library).
The Rust cores (colours, shapes, springs, sizes, SVG paths, Android system functions, calculation) come
from the MaterialOS core project `m3e`, which is expected next to this folder (`../m3e`); the font,
symbols and language files are taken from there at build time.

## Layout

```
native/                 Rust: all logic except the interface, one static library
  src/m3e/              languages, number formatting, settings, colour roles, gestures, text fitting,
                        window state (+ m3e-core)
  src/rechner/          calculator: state, input rules, history, memory, storage, page layout,
                        display plan, endless digits (+ rechner-core)
lib/                    the "M3E" library (static QML module)
  src/                  Qt bridge (C++): exposes Rust to QML, spring ticker, text measuring,
                        drawing (symbols, shapes), platform calls (haptics, system colours, back gesture)
  qml/                  components: window, keys, icon buttons, menu, dialog, snackbar, blur surface,
                        pages, settings components, design / language / about pages
  android/              platform glue: activity (theme), predictive back
  licenses/             license texts for the about page
apps/rechner/           the calculator (de.materialos.qt.Calculator)
  src/                  Qt bridge to the Rust logic, endless digits in the background
  qml/                  page, display, keypad, history
  android/              manifest, resources (icon, splash), Gradle without third-party libraries
packaging/              RPM spec, Flatpak manifest, AppStream metadata, Windows setup (NSIS)
tools/build-apk.sh      Android APK → target/ (own signing key; password in tools/signing.local.sh,
                        never committed; without it: debug key)
tools/build-rpm.sh      Fedora package (against the system Qt)
tools/build-flatpak.sh  Flatpak (KDE runtime, builds offline)
tools/build-windows.sh  Windows setup (cross-built on Fedora: mingw64 Qt + NSIS, 55 languages)
tools/release-name.sh   package file names (materialos-rechner-vX.X.X…, see apps/rechner/CMakeLists.txt)
tools/source-tarball.sh source archive (this project + the required parts of m3e)
tools/install-linux.sh  Linux: build and add "Calculator (Dev)" to the start menu (no root; --remove)
tools/test.sh           check everything: Rust tests, desktop build, start without QML errors
tools/shot.sh           test helper: start without a screen, run a script, save a screenshot
```

## Principles

- The interface uses only its own components on Qt Quick – **no `QtQuick.Controls`, no Qt Material style**
  (that would be old Material 3, not Expressive). No icon font, no telemetry.
- **Logic only in Rust**, the interface only in Qt/QML. C++ is only the unavoidable bridge to Qt (Qt
  objects, platform calls, measuring and drawing) and makes no decisions.
- No third-party libraries (no androidx, no Kotlin) and **no permissions**.
- Springs animate normalised values (0 … 1), not pixels, so nothing bounces when the window is resized.
- Texts come from the language files (`qsTr("key")` reads them through an own translator).
- Google's calculator is the reference for behaviour and sizes.

## Calculator behaviour

- **Display:** before "=" the input on top (single line, shrinks, then runs off to the left), the preview
  below; errors stay visible; after "=" the result at the bottom with the expression above. Finite numbers
  are exact (up to 25 characters), endless ones can be scrolled for any number of digits.
- **Exact continuation:** an operator after a scrolled preview or an endless result continues with the
  number including all computed digits (shown as `3.141592…`).
- **Selection:** long press / right click on the result or preview → MS · M+ · M− · Copy; on the input →
  Cut · Copy · Paste (+ MR · MC).
- **History:** pull the display down – first a peek, then fully open.
- **Storage:** `rechner-verlauf.json` and `m3e-einstellungen.txt` in `$XDG_DATA_HOME/m3e` or
  `~/.local/share/m3e` (Linux; Flatpak: the app's own data folder), `%APPDATA%\m3e` (Windows) or the app
  folder (Android) – chosen in `native/src/m3e/settings.rs`.

## Tools (one-time setup)

Qt 6.9 or newer (development: Qt 6.12 desktop gcc_64 + Android arm64 under `~/Qt`, via aqtinstall),
Android SDK / NDK under `~/Android/Sdk`, JDK 17 under `~/.local/share/m3e-qt-tools/jdk17`, Rust (stable)
with the target `aarch64-linux-android`. Packages: `rpm-build`, `flatpak-builder` (org.flatpak.Builder),
`mingw64-qt6-*`, `mingw32-nsis`.

## Building

```sh
tools/test.sh            # Rust tests, desktop build, start check
tools/install-linux.sh   # build and add to the Linux start menu
tools/build-apk.sh       # Android
tools/build-rpm.sh       # Fedora RPM
tools/build-flatpak.sh   # Flatpak
tools/build-windows.sh   # Windows setup
```

The Android build directory is `~/.cache/m3e-qt/android` because androiddeployqt does not accept spaces in
QML import paths.
