#include "fonts.h"

#include "rust.h"

#include "core.h"

#include <QFontDatabase>
#include <QFontMetricsF>
#include <QGuiApplication>
#include <QQmlEngine>

#include <cmath>

namespace {

const QFont::Tag kWidth("wdth"), kWeight("wght"), kTabular("tnum");

} // namespace

extern "C" {
int32_t m3e_font_pixels(double size);
int32_t m3e_font_weight(double weight);
double m3e_font_digit_width_em();
int64_t m3e_font_calibration(uint32_t which, double digitWidthEm, double *targetEm, uint8_t *buf, uint32_t cap);
double m3e_font_measure_size();
struct M3eAxisSearch;
M3eAxisSearch *m3e_axis_search_new(double targetEm);
double m3e_axis_search_next(const M3eAxisSearch *s);
void m3e_axis_search_report(M3eAxisSearch *s, double measuredEm);
double m3e_axis_search_finish(M3eAxisSearch *s);
}


M3Fonts::M3Fonts(QObject *parent)
    : QObject(parent)
{
    const int id = QFontDatabase::addApplicationFont(QStringLiteral(":/m3e/fonts/GoogleSansFlex.ttf"));
    const QStringList families = QFontDatabase::applicationFontFamilies(id);
    m_family = families.isEmpty() ? QStringLiteral("Google Sans Flex") : families.constFirst();
    QFont app = base(16, 400);
    QGuiApplication::setFont(app);
}

M3Fonts *M3Fonts::instance()
{
    static M3Fonts *fonts = new M3Fonts(qApp);
    return fonts;
}

M3Fonts *M3Fonts::create(QQmlEngine *, QJSEngine *)
{
    auto *f = instance();
    QQmlEngine::setObjectOwnership(f, QQmlEngine::CppOwnership);
    return f;
}

QFont M3Fonts::base(double size, double weight) const
{
    QFont f(m_family);
    f.setPixelSize(m3e_font_pixels(size));
    f.setWeight(QFont::Weight(m3e_font_weight(weight)));
    f.setVariableAxis(kWeight, float(weight));
    f.setHintingPreference(QFont::PreferNoHinting);
    f.setStyleStrategy(QFont::PreferAntialias);
    return f;
}

QFont M3Fonts::type(int role, bool emphasized, double size) const
{
    const m3e::TypeRole r = m3e::typeRole(role);
    QFont f = base(size > 0 ? size : r.size, emphasized ? r.emphasizedWeight : r.weight);
    f.setLetterSpacing(QFont::AbsoluteSpacing, r.tracking);
    return f;
}

double M3Fonts::lineHeight(int role) const
{
    return m3e::typeRole(role).lineHeight;
}

QFont M3Fonts::tabular(double size, double weight) const
{
    QFont f = base(size, weight);
    f.setFeature(kTabular, 1);
    f.setVariableAxis(kWidth, float(calibrate(0, true, weight)));
    return f;
}

QFont M3Fonts::word(double size, double weight) const
{
    QFont f = base(size, weight);
    f.setVariableAxis(kWidth, float(calibrate(1, false, weight)));
    return f;
}

double M3Fonts::advance(const QFont &font, const QString &text) const
{
    return QFontMetricsF(font).horizontalAdvance(text);
}

double M3Fonts::digitWidthEm() const
{
    return m3e_font_digit_width_em();
}

double M3Fonts::calibrate(unsigned which, bool tabular, double weight) const
{
    const QString key = QStringLiteral("%1|%2").arg(which).arg(weight);
    const auto cached = m_axisCache.constFind(key);
    if (cached != m_axisCache.cend())
        return *cached;
    // Rust nennt Probetext, Ziel und die Messpunkte (Halbierungssuche), Qt misst die Breite
    double targetEm = 0;
    const QString sample = rust::readText([&](uint8_t *buf, uint32_t cap) { return m3e_font_calibration(which, digitWidthEm(), &targetEm, buf, cap); });
    const double measureSize = m3e_font_measure_size();
    M3eAxisSearch *search = m3e_axis_search_new(targetEm);
    for (double axis = m3e_axis_search_next(search); !std::isnan(axis); axis = m3e_axis_search_next(search)) {
        QFont f = base(measureSize, weight);
        if (tabular)
            f.setFeature(kTabular, 1);
        f.setVariableAxis(kWidth, float(axis));
        m3e_axis_search_report(search, QFontMetricsF(f).horizontalAdvance(sample) / measureSize);
    }
    return m_axisCache[key] = m3e_axis_search_finish(search);
}
