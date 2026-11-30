// Farbsystem nach Material You (Spezifikation 2025, gerechnet im Rust-Kern) und Hell/Dunkel.
//
// Farbquelle „System“:
// * Android 14+: die fertigen Farbrollen von Android, Android 12/13: Akzentfarbe → Schema aus dem Kern
// * Linux: Akzentfarbe aus den Freedesktop-Einstellungen (Portal, über Qt D-Bus), Windows: DWM-Akzentfarbe
// Sonst eine feste Quellfarbe (Voreinstellung oder Farbkreis). Hell/Dunkel „Automatisch“ folgt dem System.
//
// QML: `M3Theme.colors["on-surface"]`, `M3Theme.dark`, `M3Theme.alpha(farbe, 0.38)`.

#pragma once

#include <QColor>
#include <QHash>
#include <QObject>
#include <QVariantList>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

class QQmlEngine;
class QJSEngine;

class M3Theme : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QVariantMap colors READ colors NOTIFY colorsChanged)
    Q_PROPERTY(bool dark READ dark NOTIFY colorsChanged)
    Q_PROPERTY(bool amoled READ amoled NOTIFY colorsChanged)
    Q_PROPERTY(bool amoledSetting READ amoledSetting NOTIFY settingsChanged)
    Q_PROPERTY(Brightness brightness READ brightness WRITE setBrightness NOTIFY settingsChanged)
    Q_PROPERTY(bool usesSystemColors READ usesSystemColors NOTIFY settingsChanged)
    Q_PROPERTY(QColor seed READ seed NOTIFY colorsChanged)
    Q_PROPERTY(double contrast READ contrast NOTIFY colorsChanged)
    Q_PROPERTY(QColor defaultSeed READ defaultSeed CONSTANT)

public:
    enum Brightness { Auto, Light, Dark };
    Q_ENUM(Brightness)

    static M3Theme *instance();
    static M3Theme *create(QQmlEngine *, QJSEngine *);

    QVariantMap colors() const { return m_colorMap; }
    QColor color(const QString &role) const { return m_colors.value(role, QColor(0xFF00FF)); }
    bool dark() const;
    bool amoled() const;
    bool amoledSetting() const;
    Brightness brightness() const;
    void setBrightness(Brightness b);
    bool usesSystemColors() const;
    QColor seed() const;
    double contrast() const { return m_contrast; }
    QColor defaultSeed() const;

    /// Feste Quellfarbe setzen.
    Q_INVOKABLE void setSeed(const QColor &seed);
    /// Zurück zu den Systemfarben.
    Q_INVOKABLE void useSystemColors();
    Q_INVOKABLE void setAmoled(bool on);

    /// Primärfarbe des Systems im gewünschten Hell/Dunkel (ungültig, wenn das System keine liefert).
    Q_INVOKABLE QColor systemPrimary(bool dark) const;
    /// Farbe eines Auswahlkreises: Primärton der Quellfarbe im aktuellen Hell/Dunkel.
    Q_INVOKABLE QColor swatch(const QColor &seed) const;
    /// Eine Farbrolle zu einer Quellfarbe (z. B. Vorschau hell/dunkel auf der Design-Seite).
    Q_INVOKABLE QColor schemeRole(const QColor &seed, bool dark, const QString &role) const;
    /// Rolle des gerade gewählten Farbschemas (bei Systemfarben die echten Farben des Systems, sonst aus der
    /// gewählten Farbe) – für Vorschauen wie Eigene Farbe und Helligkeit.
    Q_INVOKABLE QColor activeRole(bool dark, const QString &role) const;
    /// Vorschau-Farbe für Tag bzw. Nacht (Design-Seite): Primärcontainer des gewählten Schemas, Tag immer heller.
    Q_INVOKABLE QColor brightnessPreview(bool night) const;

    Q_INVOKABLE QColor alpha(const QColor &c, double a) const;
    Q_INVOKABLE QColor lerp(const QColor &a, const QColor &b, double t) const;
    Q_INVOKABLE QColor hct(double hue, double chroma, double tone) const;
    Q_INVOKABLE double hueOf(const QColor &c) const;
    /// Bessere der beiden Farben für Text auf `background` (Kontrast ≥ 4,5 : 1, sonst Schwarz/Weiß).
    Q_INVOKABLE QColor ensureContrast(const QColor &background, const QColor &preferred) const;
    /// Elevation 0–5 als zwei Schatten: [{y, blur, spread, alpha}, …].
    Q_INVOKABLE QVariantList elevation(int level) const;
    /// Icon-Button-Maße einer Größe 0 (XS) … 4 (XL): {height, icon, squareRadius, pressedRadius, narrow, standard, wide, outline}.
    Q_INVOKABLE QVariantMap iconButtonMetrics(int size) const;
    /// Button-Maße einer Größe 0 (XS) … 4 (XL): {height, pressedRadius, padding, icon, squareRadius, gap, outline}.
    Q_INVOKABLE QVariantMap buttonMetrics(int size) const;

signals:
    void colorsChanged();
    void settingsChanged();

private:
    explicit M3Theme(QObject *parent = nullptr);
    void rebuild();
    void readSystem();
    Q_SLOT void readDesktopAccent();
    void setSystemSeed(std::optional<QRgb> seed);
    void persist();

    QHash<QString, QColor> m_colors;
    QVariantMap m_colorMap;
    std::optional<QRgb> m_systemSeed;
    QHash<QString, QColor> m_systemLight, m_systemDark;
    bool m_platformDark = false;
    double m_contrast = 0;
};
