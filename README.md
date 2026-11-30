# MaterialOS Calculator

A calculator in **Material 3 Expressive** for **Android, Linux and Windows** – one codebase, a Rust core
and a Qt/QML interface. Modelled on Google's calculator, made to feel at home on the desktop as well.

**No internet. No permissions. No telemetry. No third-party app libraries.**

## Screenshots

| | | | |
|:---:|:---:|:---:|:---:|
| ![Result](docs/screenshots/01-result.png) | ![Input](docs/screenshots/02-input.png) | ![Scientific](docs/screenshots/10-scientific.png) | ![History](docs/screenshots/11-history.png) |
| Result | Input with preview | Scientific functions | History |
| ![Design](docs/screenshots/05-design.png) | ![Custom colour](docs/screenshots/06-custom-color.png) | ![Light](docs/screenshots/08-design-light.png) | ![Extra dark](docs/screenshots/16-extra-dark.png) |
| Design settings | Custom colour | Light theme | Extra dark (AMOLED) |

![Landscape](docs/screenshots/12-landscape.png)

| | | |
|:---:|:---:|:---:|
| ![Menu](docs/screenshots/03-menu.png) | ![Languages](docs/screenshots/04-language.png) | ![Small window](docs/screenshots/15-small-window-scientific.png) |
| Menu | 80 languages | Small window |

More in [`docs/screenshots/`](docs/screenshots/).

## Features

- **Expressive Material design** – Material You colours from the system (Android wallpaper colours, KDE /
  Windows accent colour), applied live without a restart; light, dark and extra-dark (AMOLED) themes;
  preset and custom colours.
- **Precise results** – finite numbers are shown exactly (up to 25 characters); endless results such as π or
  1/3 can be scrolled for as many digits as you like, and further calculations continue with all digits.
- **History** – pull the display down to open it (half, then full), tap an entry to reuse its result.
- **Memory** – MS, M+, M−, MR, MC, with full precision.
- **Scientific functions** – √, π, ^, !, sin/cos/tan and their inverses, e, ln, log, degrees/radians.
- **Copy & paste** – long press or right click: cut, copy, paste. Pasted text is translated to calculator
  notation (`1,234.5 * 2`, `3.14`, `sqrt(2)` …).
- **Made for every screen** – phone, tablet, split screen, landscape and resizable desktop windows.
- **Desktop window** – own title bar in the app's design, rounded corners with shadow, square when maximised
  or snapped, full keyboard control (digits, operators, Enter, Backspace, Esc, arrows, Ctrl+X/C/V).
- **Calculator key** – the calculator key on your keyboard opens it (KDE Plasma, Windows).
- **80 languages**, including right-to-left languages.

## Download

Get the files for your platform from the [latest release](../../releases/latest).

| Platform | File | Install |
|---|---|---|
| Android 9+ | `materialos-rechner-vX.X.X.apk` | open the file on your phone |
| Windows 10/11 (64-bit) | `materialos-rechner-vX.X.X.exe` | run the setup (no administrator rights needed) |
| Linux (Flatpak) | `materialos-rechner-vX.X.X.flatpak` | `flatpak install --user materialos-rechner-vX.X.X.flatpak` |
| Fedora (RPM) | `materialos-rechner-vX.X.X.rpm` | `sudo dnf install ./materialos-rechner-vX.X.X.rpm` |

**Version numbers:** all platforms normally share one version (`v1.0.0`). If a single platform gets an extra
fix, its own number is appended to the file name, e.g. `materialos-rechner-v1.0.0-w1.0.1.exe`
(`w` Windows · `a` Android · `l` Linux · `f` Flatpak · `r` RPM · `d` DEB).

### Notes

- **Android:** the APK is signed with the author's key
  (SHA-256 `91:21:68:ed:b3:66:9f:4c:68:67:97:d3:fa:49:38:b2:6f:e3:51:df:0b:e0:ff:c4:83:71:86:56:a6:a1:48:c4`).
  Updates install over older versions signed with the same key.
- **Windows:** the setup is not code-signed yet, so Windows SmartScreen may show "Windows protected your
  PC". Choose *More info* → *Run anyway*. The setup follows your Windows language (55 languages) and can be
  removed under *Settings → Apps*; uninstalling gives the calculator key back to the Windows calculator.
- **Flatpak** needs the KDE runtime from Flathub (`flatpak remote-add --user --if-not-exists flathub
  https://dl.flathub.org/repo/flathub.flatpakrepo`); it is installed automatically with the app.

## Privacy

The calculator has no internet access and asks for no permissions. History, memory and settings are stored
only on your device (Android: app data · Linux: `~/.local/share/m3e` · Flatpak:
`~/.var/app/de.materialos.qt.Calculator/data/m3e` · Windows: `%APPDATA%\m3e`).

## How it is built

| Part | Technology |
|---|---|
| Logic (calculation, input rules, history, memory, layout, colours, languages) | **Rust** |
| Interface | **Qt 6 / QML** – own Material 3 Expressive components, no Qt Quick Controls |
| Bridge | a thin C++ layer that only connects Qt and Rust (no logic) |
| Android extras | two small Java classes (splash screen, predictive back) – no androidx, no Kotlin |

Material 3 Expressive comes from MaterialOS's own component library (M3E), which is shared with other
MaterialOS apps.

### Building from source

Requirements: Qt 6.9 or newer, Rust (stable), CMake, Ninja, a C++20 compiler. Android additionally needs
the Android SDK/NDK and JDK 17; the Windows build is cross-compiled from Fedora (mingw64 Qt, NSIS).

```sh
tools/test.sh            # Rust tests, desktop build, start check
tools/install-linux.sh   # build and add to the Linux start menu
tools/build-apk.sh       # Android
tools/build-rpm.sh       # Fedora RPM
tools/build-flatpak.sh   # Flatpak
tools/build-windows.sh   # Windows setup
```

Developer notes (German): [`docs/ENTWICKLUNG.md`](docs/ENTWICKLUNG.md).

## License

The calculator's own code is licensed under the **MIT License** (see [`LICENSE`](LICENSE)).

It includes or uses these third-party parts:

| Part | License |
|---|---|
| Google Sans Flex (font) | SIL Open Font License 1.1 |
| Material Symbols (icon outlines) | Apache License 2.0 |
| material-color-utilities (Material colour system) | Apache License 2.0 |
| material-colors (Rust port of the above) | MIT or Apache License 2.0 |
| Material shapes and rounding (ported from AndroidX) | Apache License 2.0 |
| Qt 6 (dynamically linked) | GNU LGPL 3.0 |

The full license texts are in [`LICENSES/`](LICENSES/). The Windows setup additionally ships the libraries
Qt needs on Windows (such as ICU, zlib, libpng, FreeType, HarfBuzz); their licenses are included in the setup.
