#pragma once

// Fingertempo beim Loslassen – Brücke zu Rust (native/src/m3e/motion.rs, `Velocity`); hier nur die Uhr.
//
//   M3VelocityTracker { id: v }
//   DragHandler { onActiveChanged: active ? v.reset(centroid.scenePosition.x) : fling(v.best(centroid.velocity.x))
//                 onTranslationChanged: v.add(centroid.scenePosition.x) }

#include <QElapsedTimer>
#include <QObject>
#include <QtQml/qqmlregistration.h>

struct M3eVelocity;

class M3VelocityTracker : public QObject
{
    Q_OBJECT
    QML_ELEMENT

public:
    explicit M3VelocityTracker(QObject *parent = nullptr);
    ~M3VelocityTracker() override;

    /// Neue Geste ab Position `position`.
    Q_INVOKABLE void reset(double position);
    /// Neue Position (eine Achse, Pixel).
    Q_INVOKABLE void add(double position);
    /// Eigene Messung (px/s; 0, wenn der Finger vor dem Loslassen stand).
    Q_INVOKABLE double velocity() const { return best(0); }
    /// Qts Tempo `qtVelocity`, wenn es eins gibt, sonst die eigene Messung.
    Q_INVOKABLE double best(double qtVelocity) const;

private:
    QElapsedTimer m_clock;
    M3eVelocity *m_v;
};
