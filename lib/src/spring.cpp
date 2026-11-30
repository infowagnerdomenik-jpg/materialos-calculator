#include "spring.h"

#include <QAbstractAnimation>
#include <QCoreApplication>
#include <QPointer>

#include <algorithm>

namespace {

/// Gemeinsamer Takt für alle laufenden Federn. Läuft nur, solange sich eine bewegt.
/// Hängt an der App und wird mit ihr abgebaut – nicht erst beim Programmende (statisch angelegt stürzte das
/// Beenden in QAbstractAnimation::~QAbstractAnimation ab, weil Qt da schon abgebaut ist).
class SpringDriver : public QAbstractAnimation
{
public:
    using QAbstractAnimation::QAbstractAnimation;

    /// Takt der App; nullptr, wenn sie schon abgebaut wird.
    static SpringDriver *instance()
    {
        static QPointer<SpringDriver> driver;
        if (!driver && QCoreApplication::instance() && !QCoreApplication::closingDown())
            driver = new SpringDriver(QCoreApplication::instance());
        return driver.data();
    }

    void add(M3Spring *spring)
    {
        if (!m_springs.contains(spring))
            m_springs.append(spring);
        if (state() != Running) {
            m_last = -1;
            start();
        }
    }

    void remove(M3Spring *spring) { m_springs.removeAll(spring); }

    int duration() const override { return -1; }

protected:
    void updateCurrentTime(int ms) override
    {
        // erster Schritt nach dem Start: ein Bild (1/60 s), danach die echte Zeit, höchstens 50 ms
        const double dt = m_last < 0 ? 1.0 / 60 : std::clamp((ms - m_last) / 1000.0, 0.0, 0.05);
        m_last = ms;
        const auto springs = m_springs;
        for (M3Spring *s : springs) {
            if (!s->step(dt))
                m_springs.removeAll(s);
        }
        if (m_springs.isEmpty())
            stop();
    }

private:
    QList<M3Spring *> m_springs;
    int m_last = -1;
};

} // namespace

M3Spring::M3Spring(QObject *parent)
    : M3Spring(DefaultSpatial, 0, parent)
{
    // aus QML: erst nach componentComplete() wird animiert
    m_complete = false;
}

M3Spring::M3Spring(Kind kind, double value, QObject *parent)
    : QObject(parent)
    , m_kind(kind)
    , m_complete(true) // in C++ angelegt: sofort fertig
{
    const auto [damping, stiffness] = m3e::springPreset(m3e::SpringKind(kind));
    m_state = {value, 0, value, damping, stiffness};
}

M3Spring::~M3Spring()
{
    if (SpringDriver *d = SpringDriver::instance())
        d->remove(this);
}

void M3Spring::componentComplete()
{
    m_complete = true;
}

void M3Spring::setKind(Kind kind)
{
    if (kind == m_kind)
        return;
    m_kind = kind;
    const auto [damping, stiffness] = m3e::springPreset(m3e::SpringKind(kind));
    m_state.damping = damping;
    m_state.stiffness = stiffness;
    emit kindChanged();
}

void M3Spring::setTarget(double target)
{
    if (target == m_state.target && m_complete)
        return;
    m_state.target = target;
    emit targetChanged();
    if (!m_complete) {
        // noch im Aufbau: direkt aufs Ziel, ohne Bewegung beim Start
        m_state.value = target;
        m_state.velocity = 0;
        emit valueChanged();
        return;
    }
    start();
}

void M3Spring::snap(double value)
{
    m_state.value = value;
    m_state.velocity = 0;
    emit valueChanged();
    if (value != m_state.target)
        start();
}

void M3Spring::springFrom(double value, double target, double velocity)
{
    const bool targetChanged = target != m_state.target;
    m_state.value = value;
    m_state.velocity = velocity;
    m_state.target = target;
    if (targetChanged)
        emit this->targetChanged();
    emit valueChanged();
    start();
}

void M3Spring::start()
{
    m_complete = true;
    setRunning(true);
    if (SpringDriver *d = SpringDriver::instance())
        d->add(this);
}

bool M3Spring::step(double dt)
{
    const bool moving = m3e_spring_step(&m_state, dt) != 0;
    emit valueChanged();
    if (!moving)
        setRunning(false);
    return moving;
}

void M3Spring::setRunning(bool running)
{
    if (running == m_running)
        return;
    m_running = running;
    emit runningChanged();
}
