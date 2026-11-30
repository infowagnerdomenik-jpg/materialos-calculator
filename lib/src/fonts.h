// Schrift: nur Google Sans Flex (lokal mitgeliefert), Typoskala aus dem Rust-Kern, variable Achsen.
//
// * `type(rolle)` – Schrift einer M3-Schriftrolle (Größe, Gewicht über die `wght`-Achse, Laufweite)
// * `tabular(größe)` – schmale, gleich breite Ziffern wie im Pixel-Rechner (`tnum` + kalibrierte `wdth`-Achse)
// * `word(größe)` – Wörter in passender Breite neben solchen Ziffern (z. B. Fehlermeldungen)
//
// Die Breiten-Achse wird einmal auf dem Gerät vermessen, damit Ziffern auf jeder Plattform genau
// gleich breit sind (wie M3WidthAxisCalibrator in m3e).

#pragma once

#include <QFont>
#include <QHash>
#include <QObject>
#include <QtQml/qqmlregistration.h>

class QQmlEngine;
class QJSEngine;

class M3Fonts : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString family READ family CONSTANT)
    Q_PROPERTY(double digitWidthEm READ digitWidthEm CONSTANT)

public:
    /// Schriftrollen der M3-Typoskala (Reihenfolge wie im Kern).
    enum Role {
        DisplayLarge, DisplayMedium, DisplaySmall,
        HeadlineLarge, HeadlineMedium, HeadlineSmall,
        TitleLarge, TitleMedium, TitleSmall,
        BodyLarge, BodyMedium, BodySmall,
        LabelLarge, LabelMedium, LabelSmall,
    };
    Q_ENUM(Role)

    static M3Fonts *instance();
    static M3Fonts *create(QQmlEngine *, QJSEngine *);

    QString family() const { return m_family; }
    /// Breite einer Tabellenziffer in em (schmal wie im Pixel-Rechner).
    double digitWidthEm() const;

    /// Schrift einer Rolle; `size > 0` ersetzt die Größe der Rolle (Pixel).
    Q_INVOKABLE QFont type(int role, bool emphasized = false, double size = 0) const;
    /// Zeilenhöhe einer Rolle in Pixeln.
    Q_INVOKABLE double lineHeight(int role) const;
    /// Schmale Tabellenziffern in `size` Pixeln.
    Q_INVOKABLE QFont tabular(double size, double weight = 400) const;
    /// Wörter neben Tabellenziffern in `size` Pixeln.
    Q_INVOKABLE QFont word(double size, double weight = 400) const;
    /// Breite von `text` in `font` (Pixel).
    Q_INVOKABLE double advance(const QFont &font, const QString &text) const;

private:
    explicit M3Fonts(QObject *parent = nullptr);
    QFont base(double size, double weight) const;
    /// Sucht den `wdth`-Wert, bei dem `sample` genau `targetEm` em breit ist.
    double calibrate(unsigned which, bool tabular, double weight) const;

    QString m_family;
    mutable QHash<QString, double> m_axisCache;
};
