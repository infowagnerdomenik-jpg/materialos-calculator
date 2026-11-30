// Feder (M3 Expressive): Physik aus dem Rust-Kern, Bildtakt aus Qts Animationstreiber (vsync).
//
// QML:
//   M3Spring { id: press; target: area.pressed ? 1 : 0; kind: M3Spring.FastSpatial }
//   radius: round + (pressedRadius - round) * press.value
//
// Bis die Komponente fertig ist, springt der Wert direkt aufs Ziel (keine Animation beim Start).
// Federn sollten normierte Größen bewegen (0 … 1), nicht Pixel – dann federt beim Ändern der
// Fenstergröße nichts nach.

#pragma once

#include "core.h"

#include <QObject>
#include <QQmlParserStatus>
#include <QtQml/qqmlregistration.h>

class M3Spring : public QObject, public QQmlParserStatus
{
    Q_OBJECT
    Q_INTERFACES(QQmlParserStatus)
    QML_ELEMENT
    Q_PROPERTY(double target READ target WRITE setTarget NOTIFY targetChanged)
    Q_PROPERTY(double value READ value NOTIFY valueChanged)
    Q_PROPERTY(double velocity READ velocity NOTIFY valueChanged)
    Q_PROPERTY(Kind kind READ kind WRITE setKind NOTIFY kindChanged)
    Q_PROPERTY(bool running READ running NOTIFY runningChanged)

public:
    enum Kind { FastSpatial, DefaultSpatial, SlowSpatial, FastEffects, DefaultEffects, SlowEffects };
    Q_ENUM(Kind)

    explicit M3Spring(QObject *parent = nullptr);
    M3Spring(Kind kind, double value, QObject *parent = nullptr);
    ~M3Spring() override;

    double target() const { return m_state.target; }
    void setTarget(double target);
    double value() const { return m_state.value; }
    double velocity() const { return m_state.velocity; }
    Kind kind() const { return m_kind; }
    void setKind(Kind kind);
    bool running() const { return m_running; }

    /// Wert hart setzen (ohne Feder), Ziel bleibt.
    Q_INVOKABLE void snap(double value);
    /// Von `value` mit Tempo `velocity` (je Sekunde) zum Ziel `target` laufen – nahtlos nach einer Geste.
    Q_INVOKABLE void springFrom(double value, double target, double velocity = 0);

    void classBegin() override {}
    void componentComplete() override;

    /// Einen Schritt rechnen (vom Treiber); false, wenn die Feder ruht.
    bool step(double dt);

signals:
    void targetChanged();
    void valueChanged();
    void kindChanged();
    void runningChanged();

private:
    void start();
    void setRunning(bool running);

    M3eSpring m_state{};
    Kind m_kind = DefaultSpatial;
    bool m_complete = false;
    bool m_running = false;
};
