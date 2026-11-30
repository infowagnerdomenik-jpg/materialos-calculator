// Gespeicherte Design- und Spracheinstellungen (Datei und Format wie m3e/Flutter; Lesen/Schreiben in Rust):
// `m3e-einstellungen.txt` im privaten Datenordner, Zeilen `schlüssel = wert`.

#pragma once

#include <QRgb>
#include <QString>

#include <optional>

struct M3SettingsData {
    enum Brightness { Auto, Light, Dark };

    /// Feste Quellfarbe; leer = Systemfarben.
    std::optional<QRgb> seed;
    Brightness brightness = Auto;
    /// Extra dunkel (AMOLED), nur im Dunkelmodus.
    bool amoled = false;
    /// Sprach-Tag; leer = Systemsprache.
    QString language;

    static M3SettingsData &shared();
    void load();
    void save() const;
};
