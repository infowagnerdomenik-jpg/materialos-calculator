// Maße und Aufteilung der Rechnerseite für QML (`L.keyGap`, `L.of(breite, höhe)`) – Brücke zu Rust
// (native/src/rechner/layout.rs); hier wird nichts gerechnet.

#pragma once

#include <QObject>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

class RechnerLayout : public QObject
{
    Q_OBJECT
    QML_NAMED_ELEMENT(L)
    QML_SINGLETON
    Q_PROPERTY(double keyGap READ keyGap CONSTANT)
    Q_PROPERTY(double edgePadding READ edgePadding CONSTANT)
    Q_PROPERTY(double cardMargin READ cardMargin CONSTANT)
    Q_PROPERTY(double cardRadius READ cardRadius CONSTANT)
    Q_PROPERTY(double cardGap READ cardGap CONSTANT)
    Q_PROPERTY(double handleHeight READ handleHeight CONSTANT)
    Q_PROPERTY(double topBarHeight READ topBarHeight CONSTANT)
    Q_PROPERTY(double desktopWindowWidth READ desktopWindowWidth CONSTANT)
    Q_PROPERTY(double desktopWindowHeight READ desktopWindowHeight CONSTANT)
    Q_PROPERTY(double desktopMinWindowHeight READ desktopMinWindowHeight CONSTANT)

public:
    enum Mode { Portrait, Landscape, Compact };
    Q_ENUM(Mode)

    using QObject::QObject;

    static double constant(unsigned index);
    double keyGap() const { return constant(0); }
    double edgePadding() const { return constant(1); }
    double cardMargin() const { return constant(2); }
    double cardRadius() const { return constant(3); }
    double cardGap() const { return constant(4); }
    double handleHeight() const { return constant(5); }
    double topBarHeight() const { return constant(6); }
    double desktopWindowWidth() const { return constant(7); }
    double desktopWindowHeight() const { return constant(8); }
    double desktopMinWindowHeight() const { return constant(9); }

    /// Alle Maße der Seite für die verfügbare Größe (siehe `Page` in Rust).
    Q_INVOKABLE QVariantMap of(double width, double height) const;
};
