// Selbst gezeichnete Bausteine (QQuickPaintedItem): Material Symbol, morphende Form, SVG-Bild.
//
// * M3Icon – Material Symbols Rounded aus den originalen SVGs (m3e/packages/m3e/assets/symbols.tsv),
//   gelesen vom SVG-Parser im Rust-Kern – keine Symbol-Schrift.
// * M3MorphShape – Form aus der M3E-Formbibliothek des Kerns, morpht mit Feder (z. B. Kreis → Keks).
// * M3SvgImage – SVG-Datei (App-Icon), auf Wunsch rund beschnitten.

#pragma once

#include "spring.h"

#include <QColor>
#include <QPainterPath>
#include <QQuickPaintedItem>
#include <QtQml/qqmlregistration.h>

#include <vector>

class M3Icon : public QQuickPaintedItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString name READ name WRITE setName NOTIFY nameChanged)
    Q_PROPERTY(QColor color READ color WRITE setColor NOTIFY colorChanged)
    Q_PROPERTY(bool fill READ fill WRITE setFill NOTIFY fillChanged)

public:
    explicit M3Icon(QQuickItem *parent = nullptr);

    QString name() const { return m_name; }
    void setName(const QString &name);
    QColor color() const { return m_color; }
    void setColor(const QColor &color);
    bool fill() const { return m_fill; }
    void setFill(bool fill);

    void paint(QPainter *painter) override;

    /// Pfad eines Symbols im Einheitsquadrat (Name wie `toggle-on`, `ms-toggle-on-symbolic` oder `toggle_on`;
    /// gefüllt, wenn es die Fassung gibt; unbekannt → `help`). Auflösung in Rust (native/src/m3e/text.rs).
    static QPainterPath path(const QString &name, bool fill = false);

signals:
    void nameChanged();
    void colorChanged();
    void fillChanged();

private:
    QString m_name;
    QColor m_color = Qt::black;
    bool m_fill = false;
};

class M3MorphShape : public QQuickPaintedItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(int index READ index WRITE setIndex NOTIFY indexChanged)
    Q_PROPERTY(QColor color READ color WRITE setColor NOTIFY changed)
    Q_PROPERTY(QColor secondColor READ secondColor WRITE setSecondColor NOTIFY changed)
    Q_PROPERTY(QColor ringColor READ ringColor WRITE setRingColor NOTIFY changed)
    Q_PROPERTY(double ringWidth MEMBER m_ringWidth NOTIFY changed)
    Q_PROPERTY(double ringGap MEMBER m_ringGap NOTIFY changed)

public:
    explicit M3MorphShape(QQuickItem *parent = nullptr);

    int index() const { return m_index; }
    void setIndex(int index);
    QColor color() const { return m_color; }
    void setColor(const QColor &c);
    QColor secondColor() const { return m_second; }
    void setSecondColor(const QColor &c);
    QColor ringColor() const { return m_ring; }
    void setRingColor(const QColor &c);

    void paint(QPainter *painter) override;

signals:
    void indexChanged();
    void changed();

private:
    std::vector<double> current() const;

    int m_index = 0;
    QColor m_color = Qt::gray, m_second, m_ring;
    double m_ringWidth = 3, m_ringGap = 4;
    std::vector<double> m_from, m_to;
    double m_spin = 0;
    M3Spring m_t{M3Spring::DefaultSpatial, 1};
    M3Spring m_rotation{M3Spring::DefaultSpatial, 0};
    M3Spring m_ringAmount{M3Spring::FastSpatial, 0};
};

class M3SvgImage : public QQuickPaintedItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString source READ source WRITE setSource NOTIFY changed)
    Q_PROPERTY(bool circle MEMBER m_circle NOTIFY changed)
    /// Anteil, der an jedem Rand abgeschnitten wird (adaptives Icon: 18/108).
    Q_PROPERTY(double inset MEMBER m_inset NOTIFY changed)

public:
    explicit M3SvgImage(QQuickItem *parent = nullptr);

    QString source() const { return m_source; }
    void setSource(const QString &source);
    void paint(QPainter *painter) override;

signals:
    void changed();

private:
    QString m_source;
    bool m_circle = false;
    double m_inset = 0;
};

/// Farbkreis-Ring (HCT-Farbtöne bei fester Buntheit und Helligkeit) mit Griff am gewählten Farbton.
class M3HueRing : public QQuickPaintedItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(double hue MEMBER m_hue NOTIFY changed)
    Q_PROPERTY(double chroma MEMBER m_chroma NOTIFY changed)
    Q_PROPERTY(double tone MEMBER m_tone NOTIFY changed)

public:
    explicit M3HueRing(QQuickItem *parent = nullptr);
    void paint(QPainter *painter) override;

signals:
    void changed();

private:
    double m_hue = 0, m_chroma = 48, m_tone = 50;
};
