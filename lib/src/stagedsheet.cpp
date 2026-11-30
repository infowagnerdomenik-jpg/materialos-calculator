#include "stagedsheet.h"

#include "platform.h"

#include <cmath>
#include <cstdint>

extern "C" {
struct M3eRelease {
    double from, target, velocity;
    uint32_t haptic, stageChanged;
};
M3eSheet *m3e_sheet_new();
void m3e_sheet_free(M3eSheet *s);
double m3e_sheet_get(const M3eSheet *s, uint32_t field);
void m3e_sheet_set_peek(M3eSheet *s, double height, uint32_t enabled);
double m3e_sheet_set_travel(M3eSheet *s, double travel);
uint32_t m3e_sheet_set_stage(M3eSheet *s, int32_t stage, double *target);
double m3e_sheet_progress(const M3eSheet *s, double springValue);
void m3e_sheet_start_drag(M3eSheet *s, double springValue);
uint32_t m3e_sheet_drag_to(M3eSheet *s, double translation);
uint32_t m3e_sheet_end_drag(M3eSheet *s, double velocity, M3eRelease *out);
}

namespace {
enum Field { kStage, kDragging, kTravel, kPeekHeight, kPeekShare, kPeekEnabled };
}

M3StagedSheet::M3StagedSheet(QObject *parent)
    : QObject(parent)
    , m_sheet(m3e_sheet_new())
{
    connect(&m_spring, &M3Spring::valueChanged, this, &M3StagedSheet::progressChanged);
    connect(&m_spring, &M3Spring::runningChanged, this, &M3StagedSheet::movingChanged);
    connect(this, &M3StagedSheet::draggingChanged, this, &M3StagedSheet::movingChanged);
}

M3StagedSheet::~M3StagedSheet()
{
    m3e_sheet_free(m_sheet);
}

M3StagedSheet::Stage M3StagedSheet::stage() const { return Stage(int(m3e_sheet_get(m_sheet, kStage))); }
bool M3StagedSheet::dragging() const { return m3e_sheet_get(m_sheet, kDragging) != 0; }
double M3StagedSheet::travel() const { return m3e_sheet_get(m_sheet, kTravel); }
double M3StagedSheet::peekHeight() const { return m3e_sheet_get(m_sheet, kPeekHeight); }
double M3StagedSheet::peekShare() const { return m3e_sheet_get(m_sheet, kPeekShare); }
bool M3StagedSheet::peekEnabled() const { return m3e_sheet_get(m_sheet, kPeekEnabled) != 0; }
double M3StagedSheet::progress() const { return m3e_sheet_progress(m_sheet, m_spring.value()); }

void M3StagedSheet::setPeekHeight(double height)
{
    m3e_sheet_set_peek(m_sheet, height, peekEnabled() ? 1 : 0);
    emit travelChanged();
}

void M3StagedSheet::setPeekEnabled(bool enabled)
{
    m3e_sheet_set_peek(m_sheet, peekHeight(), enabled ? 1 : 0);
    emit hapticChanged();
}

void M3StagedSheet::setTravel(double travel)
{
    if (travel == this->travel() || travel <= 0)
        return;
    const double target = m3e_sheet_set_travel(m_sheet, travel);
    emit travelChanged();
    if (!std::isnan(target))
        m_spring.setTarget(target);
    emit progressChanged();
}

void M3StagedSheet::setStage(Stage stage)
{
    double target = 0;
    const bool changed = m3e_sheet_set_stage(m_sheet, int32_t(stage), &target) != 0;
    if (changed)
        emit stageChanged();
    m_spring.setTarget(target);
}

void M3StagedSheet::startDrag()
{
    m3e_sheet_start_drag(m_sheet, m_spring.value());
    emit draggingChanged();
}

void M3StagedSheet::dragTo(double translation)
{
    if (!dragging())
        return;
    if (m3e_sheet_drag_to(m_sheet, translation))
        haptic();
    emit progressChanged();
}

void M3StagedSheet::endDrag(double velocity)
{
    M3eRelease r{};
    if (!m3e_sheet_end_drag(m_sheet, velocity, &r))
        return;
    if (r.haptic)
        haptic();
    // nahtlos: Feder übernimmt Stand und Tempo des Fingers
    m_spring.springFrom(r.from, r.target, r.velocity);
    emit draggingChanged();
    if (r.stageChanged)
        emit stageChanged();
}

void M3StagedSheet::haptic()
{
    if (m_haptic)
        M3Platform::instance()->haptic(M3Platform::Medium);
}
