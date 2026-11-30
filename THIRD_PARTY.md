# Third-party components

The calculator's own code is licensed under the MIT License ([`LICENSE`](LICENSE)). It includes or uses
the following third-party components. Full license texts: [`LICENSES/`](LICENSES/).

| Component | Used for | Copyright | License | Text |
|---|---|---|---|---|
| Google Sans Flex | font of the whole interface | © 2015 Google LLC | SIL Open Font License 1.1 | [`OFL-1.1.txt`](LICENSES/OFL-1.1.txt) |
| Material Symbols Rounded | icon outlines (original SVG paths) | © Google LLC | Apache License 2.0 | [`Apache-2.0.txt`](LICENSES/Apache-2.0.txt) |
| material-color-utilities | Material colour system (HCT, schemes) | © Google LLC | Apache License 2.0 | [`Apache-2.0.txt`](LICENSES/Apache-2.0.txt) |
| material-colors | Rust port of material-color-utilities | © 2023–2024 Savchenko Ivan "Aiving" | MIT or Apache License 2.0 | [`MIT-material-colors.txt`](LICENSES/MIT-material-colors.txt), [`Apache-2.0.txt`](LICENSES/Apache-2.0.txt) |
| AndroidX graphics shapes (`MaterialShapes`, `RoundedPolygon`) | shape definitions and rounding, ported to Rust | © The Android Open Source Project | Apache License 2.0 | [`Apache-2.0.txt`](LICENSES/Apache-2.0.txt) |
| Qt 6 (Core, Gui, Qml, Quick, Svg) | user interface framework, dynamically linked | © The Qt Company Ltd. and contributors | GNU LGPL 3.0 | [`LGPL-3.0.txt`](LICENSES/LGPL-3.0.txt), [`GPL-3.0.txt`](LICENSES/GPL-3.0.txt) |

Qt is used unmodified under the GNU LGPL 3.0 and linked dynamically; its source code is available at
https://download.qt.io. The GPL 3.0 text is included because the LGPL 3.0 refers to it.

## Platform packages

- **Android (APK):** Qt libraries (LGPL 3.0) and the C++ runtime `libc++` (Apache 2.0 with LLVM exception).
- **Linux (RPM, Flatpak):** Qt comes from Fedora or the KDE Flatpak runtime and is not shipped with the app.
- **Windows (setup):** the setup ships Qt and the libraries Qt needs on Windows (from Fedora's MinGW
  packages, such as ICU, zlib, libpng, FreeType, HarfBuzz, PCRE2, GLib and the GCC runtime). Their license
  texts are installed in the `licenses` folder next to the program.
