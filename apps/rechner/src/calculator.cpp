#include "calculator.h"

#include "platform.h"
#include "rust.h"
#include "theme.h"

#include <QByteArray>
#include <QPointer>
#include <QStringList>
#include <QGuiApplication>
#include <QThreadPool>
#include <QVariantMap>

#include <algorithm>
#include <cstdint>

// C-Schnittstelle der Rust-Logik (native/src/rechner/ffi.rs) und des Rechenkerns (m3e, rechner_core)
extern "C" {
App *rechner_app_new(const uint8_t *dir, uint32_t len);
void rechner_app_free(App *app);
uint32_t rechner_app_action(App *app, uint32_t action, const uint8_t *arg, uint32_t len, int64_t n);
int64_t rechner_app_text(const App *app, uint32_t field, uint32_t index, uint8_t *buf, uint32_t cap);
int64_t rechner_app_number(const App *app, uint32_t field, uint32_t index);
int64_t rechner_endless_digits(const uint8_t *expr, uint32_t len, uint32_t degrees, uint32_t count, uint8_t *buf, uint32_t cap);
struct JobC {
    uint32_t kind, degrees, count;
    uint64_t generation;
};
int64_t rechner_app_job(const App *app, JobC *out, uint8_t *buf, uint32_t cap);
void rechner_app_job_pop(App *app);
uint32_t rechner_app_job_done(App *app, uint32_t kind, uint64_t generation, const uint8_t *digits, uint32_t len, uint32_t found);
void rechner_app_request_digits(App *app, uint32_t kind, uint32_t count);
/// Anzeige-Plan (gleiche Felder und Reihenfolge wie `display::Plan` in Rust)
struct PlanC {
    double top, bottom, input_max, input_min, input_height, preview_size, error_size, expression_size, result_size, line_height, word_scale, fixed_height;
};
void rechner_display_plan(uint32_t mode, double width, double height, double digitEm, uint32_t flags, uint32_t resultLen, PlanC *out);
int64_t rechner_display(const uint8_t *expr, uint32_t len, uint8_t *buf, uint32_t cap);
}

using rust::bytes;
using rust::readText;

namespace {

// Änderungen, die Rust meldet (native/src/rechner/calculator.rs, `changed`)
constexpr uint32_t kState = 1, kHistory = 2, kMemory = 4;

} // namespace

Calculator::Calculator(QObject *parent)
    : QObject(parent)
{
    const QByteArray dir = M3Platform::dataDir().toUtf8();
    m_app = rechner_app_new(bytes(dir), uint32_t(dir.size()));
}

Calculator::~Calculator()
{
    rechner_app_free(m_app);
}

QString Calculator::text(unsigned field, unsigned index) const
{
    return readText([&](uint8_t *buf, uint32_t cap) { return rechner_app_text(m_app, field, index, buf, cap); });
}

qint64 Calculator::number(unsigned field, unsigned index) const
{
    return rechner_app_number(m_app, field, index);
}

QString Calculator::group(const QString &text) const
{
    const QByteArray in = text.toUtf8();
    return readText([&](uint8_t *buf, uint32_t cap) { return rechner_display(bytes(in), uint32_t(in.size()), buf, cap); });
}

QVariantMap Calculator::displayPlan(int mode, double width, double height, double digitEm, bool hasPreview, bool endless, int resultLength) const
{
    const uint32_t flags = (showsResult() ? 1u : 0u) | (hasError() ? 2u : 0u) | (hasPreview ? 4u : 0u) | (endless ? 8u : 0u);
    PlanC p{};
    rechner_display_plan(uint32_t(std::max(0, mode)), width, height, digitEm, flags, uint32_t(std::max(0, resultLength)), &p);
    return {{QStringLiteral("top"), p.top}, {QStringLiteral("bottom"), p.bottom}, {QStringLiteral("inputMax"), p.input_max},
            {QStringLiteral("inputMin"), p.input_min}, {QStringLiteral("inputHeight"), p.input_height}, {QStringLiteral("previewSize"), p.preview_size},
            {QStringLiteral("errorSize"), p.error_size}, {QStringLiteral("expressionSize"), p.expression_size}, {QStringLiteral("resultSize"), p.result_size},
            {QStringLiteral("lineHeight"), p.line_height}, {QStringLiteral("wordScale"), p.word_scale},
            {QStringLiteral("fixedHeight"), p.fixed_height}};
}

void Calculator::act(unsigned action, const QString &arg, qint64 n)
{
    const QByteArray a = arg.toUtf8();
    apply(rechner_app_action(m_app, action, bytes(a), uint32_t(a.size()), n));
}

void Calculator::load()
{
    act(0);
    // Hell/Dunkel aus Version 1.4 einmal in die Design-Einstellungen übernehmen (1 hell · 2 dunkel)
    if (const qint64 legacy = number(8))
        M3Theme::instance()->setBrightness(legacy == 1 ? M3Theme::Light : M3Theme::Dark);
}

void Calculator::apply(unsigned flags)
{
    if (flags & kHistory)
        emit historyChanged();
    if (flags & kMemory)
        emit memoryChanged();
    if (flags & (kState | kHistory))
        emit changed();
    runJobs();
}

QVariantList Calculator::historyVariant() const
{
    QVariantList out;
    const int count = int(number(6));
    out.reserve(count);
    for (int i = 0; i < count; ++i)
        out.append(QVariantMap{{QStringLiteral("expression"), text(10, i)}, {QStringLiteral("result"), text(11, i)}, {QStringLiteral("time"), double(number(7, i))}});
    return out;
}

// ── endlose Stellen (im Hintergrund) ──

QVariant Calculator::digitsVariant(unsigned kind) const
{
    const QString d = text(20 + kind, 0);
    const QStringList parts = d.split(QLatin1Char('|'));
    if (d.isNull() || parts.size() != 3)
        return {};
    return QVariantMap{{QStringLiteral("negative"), parts[0] == QLatin1String("-")}, {QStringLiteral("integer"), parts[1]},
                       {QStringLiteral("fraction"), parts[2]}};
}

void Calculator::runJobs()
{
    for (;;) {
        JobC job{};
        bool found = false;
        const QString expression = readText([&](uint8_t *buf, uint32_t cap) { return rechner_app_job(m_app, &job, buf, cap); }, &found);
        if (!found)
            return;
        rechner_app_job_pop(m_app);
        QPointer<Calculator> self(this);
        QThreadPool::globalInstance()->start([self, job, expression] {
            const QByteArray in = expression.toUtf8();
            bool any = false;
            const QByteArray digits = readText([&](uint8_t *buf, uint32_t cap) {
                return rechner_endless_digits(bytes(in), uint32_t(in.size()), job.degrees, job.count, buf, cap);
            }, &any).toUtf8();
            QMetaObject::invokeMethod(qApp, [self, job, digits, any] {
                if (self && rechner_app_job_done(self->m_app, job.kind, job.generation, bytes(digits), uint32_t(digits.size()), any ? 1 : 0))
                    emit self->changed();
            }, Qt::QueuedConnection);
        });
    }
}

void Calculator::requestMoreDigits(int count)
{
    rechner_app_request_digits(m_app, 0, uint32_t(std::max(0, count)));
    runJobs();
}

void Calculator::requestMorePreviewDigits(int count)
{
    rechner_app_request_digits(m_app, 1, uint32_t(std::max(0, count)));
    runJobs();
}
