# MaterialOS Calculator

A calculator in **Material 3 Expressive** for **Android, Linux and Windows**. Inspired by Google's
calculator, made to feel just as much at home in a desktop window as on a phone.

No internet, no permissions, no ads, no tracking – just a calculator.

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

## What it can do

- **Calculate as you type** – the result appears as a live preview while you enter the expression, and
  long inputs shrink smoothly instead of being cut off.
- **Exact results** – numbers are shown exactly instead of rounded. Endless numbers like π or 1/3 can be
  scrolled sideways for as many digits as you like, and the next calculation continues with all of them.
- **History** – pull the display down to see earlier calculations; tap one to use its result again.
- **Memory** – MS, M+, M−, MR and MC, as on a classic calculator.
- **Scientific functions** – √, π, powers, factorial, sin/cos/tan and their inverses, e, ln, log,
  degrees or radians.
- **Copy and paste** – long press or right click. Pasted numbers and formulas from anywhere are understood
  (`1,234.5 * 2`, `3.14`, `sqrt(2)` …).
- **Your colours** – follows the colours of your system (wallpaper colours on Android, accent colour on
  KDE Plasma and Windows) and changes along instantly. Or pick one of the preset colours or your own.
  Light, dark and an extra-dark mode for AMOLED screens.
- **Every screen size** – phone, tablet, split screen, landscape and freely resizable desktop windows.
- **At home on the desktop** – its own title bar in the calculator's design, rounded corners, full
  keyboard control, and the calculator key on your keyboard opens it.
- **80 languages**, including right-to-left languages.

## Download

Get the files for your platform from the [latest release](../../releases/latest).

| Platform | File | Install |
|---|---|---|
| Android 9+ | `materialos-rechner-vX.X.X.apk` | open the file on your phone |
| Windows 10/11 (64-bit) | `materialos-rechner-vX.X.X.exe` | run the setup (no administrator rights needed) |
| Linux (Flatpak) | `materialos-rechner-vX.X.X.flatpak` | `flatpak install --user materialos-rechner-vX.X.X.flatpak` |
| Fedora (RPM) | `materialos-rechner-vX.X.X.rpm` | `sudo dnf install ./materialos-rechner-vX.X.X.rpm` |

- **Windows:** the setup is not code-signed yet, so Windows may warn "Windows protected your PC" –
  choose *More info* → *Run anyway*.
- **Flatpak** needs Flathub (`flatpak remote-add --user --if-not-exists flathub
  https://dl.flathub.org/repo/flathub.flatpakrepo`).

## Privacy

The calculator never connects to the internet and asks for no permissions. History, memory and settings
stay on your device.

## Under the hood

The calculator's logic is written in **Rust**, the interface in **Qt 6 / QML** with its own Material 3
Expressive components.

Build it yourself – development guide: **[English](docs/DEVELOPMENT.md)** · [German / Deutsch](docs/ENTWICKLUNG.md)

## License

MIT License – see [`LICENSE`](LICENSE). The font (Google Sans Flex, SIL OFL 1.1), the Material Symbols and
colour system (Apache 2.0) and Qt (LGPL 3.0) keep their own licenses; details in
[`THIRD_PARTY.md`](THIRD_PARTY.md).
