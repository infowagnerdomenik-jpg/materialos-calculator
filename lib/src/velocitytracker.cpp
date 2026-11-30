#include "velocitytracker.h"

#include <cstdint>

extern "C" {
M3eVelocity *m3e_velocity_new();
void m3e_velocity_free(M3eVelocity *v);
void m3e_velocity_add(M3eVelocity *v, double time, double position, uint32_t reset);
double m3e_velocity_best(const M3eVelocity *v, double qtVelocity, double now);
}

M3VelocityTracker::M3VelocityTracker(QObject *parent)
    : QObject(parent)
    , m_v(m3e_velocity_new())
{
    m_clock.start();
}

M3VelocityTracker::~M3VelocityTracker()
{
    m3e_velocity_free(m_v);
}

void M3VelocityTracker::reset(double position)
{
    m3e_velocity_add(m_v, double(m_clock.elapsed()), position, 1);
}

void M3VelocityTracker::add(double position)
{
    m3e_velocity_add(m_v, double(m_clock.elapsed()), position, 0);
}

double M3VelocityTracker::best(double qtVelocity) const
{
    return m3e_velocity_best(m_v, qtVelocity, double(m_clock.elapsed()));
}
