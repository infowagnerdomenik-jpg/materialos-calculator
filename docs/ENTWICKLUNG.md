# Entwicklung: m3e-qt – Material 3 Expressive mit Qt

(Englische Übersicht für GitHub: `README.md`.)

Testprojekt: dieselbe M3E-Bibliothek wie `../m3e`, aber mit **Qt Quick (QML)** statt Flutter.
Die **Rust-Kerne aus m3e werden unverändert benutzt** (Farben, Formen, Federn, Maße, SVG, Android-System-
funktionen, Rechenkern). `../m3e` selbst wird nicht verändert; Schrift, Symbole und Sprachdateien kommen
beim Bauen direkt von dort.

```
native/            Rust: alle Logik außer Oberfläche, eine statische Bibliothek (eine Rust-Laufzeit)
  src/m3e/         Sprachen, Zahlenschreibweise, Einstellungen, Farbrollen (+ m3e-core unverändert)
  src/rechner/     Rechner: Zustand, Eingaberegeln, Verlauf, Zahlenspeicher, Speichern, Anzeige-Plan
                   (was wo wie groß steht) (+ rechner-core)
lib/               Bibliothek „M3E“ (QML-Modul, statisch)
  src/             Qt-Brücke (C++, nur Beiwerk der Plattform): reicht Rust an QML weiter, Federn-Treiber,
                   Schrift-Messung, Zeichnen (Symbole, Formen), Plattform (Haptik, Systemfarben, Zurück)
  qml/             Bausteine: Fenster, Tasten, Icon-Buttons, Menü, Dialog, Snackbar, Blur-Fläche, Seiten,
                   Einstellungsbausteine, Design-/Sprach-/Info-Seite
  android/         Plattform-Beiwerk: Activity (Theme), Zurück-Geste (Predictive Back)
  licenses/        Lizenztexte für „Über die App“
apps/rechner/      MaterialOS Rechner (de.materialos.qt.Calculator) – neben dem Flutter-Rechner installierbar
  src/             Qt-Brücke zur Rust-Logik, endlose Stellen im Hintergrund nachrechnen
  qml/             Seite, Anzeige, Tastenfeld, Verlauf
  android/         Manifest, Ressourcen (Icon, Startbild), Gradle ohne Fremdbibliotheken
tools/build-apk.sh     Android-APK → target/ (eigener Schlüssel, Passwort in tools/signing.local.sh – nie hochladen;
                       ohne: Debug-Schlüssel)
tools/build-rpm.sh     Fedora-Paket (gegen System-Qt)
tools/build-flatpak.sh Flatpak (KDE-Laufzeit, baut ohne Netz)
tools/build-windows.sh Windows-Setup (von Linux aus: mingw64-Qt + NSIS, 55 Sprachen)
tools/release-name.sh  Dateinamen der Pakete (materialos-rechner-vX.X.X…, siehe apps/rechner/CMakeLists.txt)
tools/source-tarball.sh Quellpaket (m3e-qt + nötige Teile aus m3e)
tools/install-linux.sh Linux: bauen und „Rechner“ ins Startmenü eintragen, Rechner-Taste (ohne root; --remove)
tools/test.sh          alles prüfen: Rust-Tests, Linux-Build, Start ohne QML-Fehler
tools/shot.sh          Prüfhilfe: ohne Bildschirm starten, Skript ausführen, Bild speichern
                       (M3E_TOUCH='x1,y1,x2,y2' wischt bzw. drückt lang mit echten Touch-Ereignissen)
```

## Regeln (wie m3e)

- Oberfläche nur aus eigenen Bausteinen auf Qt Quick – **kein `QtQuick.Controls`, kein Qt-Material-Stil**
  (der wäre altes M3, nicht M3E). Keine fremden Bibliotheken, keine Symbol-Schrift, keine Telemetrie.
- **Logik nur in Rust**, Oberfläche nur in Qt/QML. C++ ist nur die unvermeidbare Brücke zu Qt: Qt-Objekte, Plattformaufrufe, Messen und Zeichnen – keine Entscheidungen.
- Keine Fremdbibliotheken (auch kein androidx/Kotlin), **keine Berechtigungen**.
- Federn bewegen normierte Werte (0 … 1), nicht Pixel – beim Ändern der Fenstergröße federt nichts nach.
- Blur ist kein Glas und keine Transparenz: getönte Fläche, darunter der weichgezeichnete Hintergrund.
- Texte über die Sprachdateien (`qsTr("schlüssel")` liest sie über einen eigenen Übersetzer).
- Vorbild ist Googles Rechner (Verhalten, Maße); Fehler aus der Flutter-Fassung werden nicht übernommen.

## Der Rechner

- **Anzeige:** vor „=“ oben die Eingabe (einzeilig, wird kleiner, läuft dann links aus dem Bild), darunter
  die Vorschau; bei Fehler die Meldung (bleibt immer sichtbar); nach „=“ unten das Ergebnis, darüber der
  Ausdruck. Endliche Zahlen genau (bis 25 Zeichen), endlose mit beliebig vielen Stellen zum Wischen.
- **Genau weiterrechnen:** Rechenzeichen nach gewischter Vorschau oder endlosem Ergebnis übernimmt die
  Zahl mit allen Stellen (angezeigt `3,141592…`).
- **Markieren:** langes Drücken/Rechtsklick auf Ergebnis/Vorschau → MS · M+ · M− · Kopieren; auf die Eingabe → Ausschneiden · Kopieren · Einfügen (+ MR · MC).
- **Verlauf:** Rechenfläche nach unten ziehen – erst gestaucht (angedeutet), dann ganz offen (wie Google).
- **Speichern:** `rechner-verlauf.json` (Format des Flutter-Rechners + `speicher`), Einstellungen in
  `m3e-einstellungen.txt` – Linux `$XDG_DATA_HOME/m3e` bzw. `~/.local/share/m3e` (Flatpak: eigener Ordner
  der App), Windows `%APPDATA%\m3e`, Android im App-Ordner (Wahl in Rust: `native/src/m3e/settings.rs`).

## Warum Qt (Unterschiede zur Flutter-Fassung)

- **Linux:** echtes Desktop-Fenster mit Qt (Wayland/X11), Akzentfarbe und Hell/Dunkel über das
  Freedesktop-Portal bzw. Qt, Maus (Wischen, Mausrad in der Ergebniszeile), Tastatur, Hi-DPI.
- **Blur:** MultiEffect auf der GPU (Menü, Farbkreis-Dialog).
- **Schrift:** variable Achsen von Google Sans Flex direkt (`wght`, `wdth`, `tnum`).
- **Android:** randlos (SafeArea), Material-You-Farben, App-Sprache des Systems, Haptik, Predictive Back.

## Werkzeuge (einmalig)

Qt 6.12 (Desktop gcc_64 + Android arm64) unter `~/Qt` (über aqtinstall), Android SDK 37 / NDK 30 unter
`~/Android/Sdk`, JDK 17 unter `~/.local/share/m3e-qt-tools/jdk17`, Rust mit Ziel `aarch64-linux-android`.

## Bauen

```sh
# Linux (bauen und ins Startmenü)
tools/install-linux.sh
tools/test.sh                    # alles: Rust-Tests, Build, Start ohne Fehler

# Android (APK → target/)
tools/build-apk.sh
```

Der Android-Build liegt unter `~/.cache/m3e-qt/android`, weil androiddeployqt keine Leerzeichen in
QML-Importpfaden verträgt („Material OS“).
