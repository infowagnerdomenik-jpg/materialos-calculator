#include "displaytext.h"

#include <QFontMetricsF>
#include <QPainter>
#include <QTextOption>

#include <algorithm>
#include <cstdint>
#include <vector>

extern "C" {
struct M3eFitParams {
    double maxSize, minSize, absoluteMinSize, sizeStep, lineHeight, availableHeight;
    uint32_t wrap;
};
uint32_t m3e_text_fit_candidates(const M3eFitParams *p, double *out, uint32_t cap);
double m3e_text_fit_choose(const M3eFitParams *p, const double *widths, uint32_t n, double width, uint32_t *wrap);
double m3e_text_line_offset(double width, double naturalWidth, double cursorX);
double m3e_text_vertical_offset(double height, uint32_t lines, double size, double lineHeight);
uint32_t m3e_text_line_at(double y, double dy, double size, double lineHeight, uint32_t lines);
void m3e_text_cursor_rect(double lineY, double cursorX, double dx, double dy, double size, double lineHeight, double width, double *out);
double m3e_text_baseline_offset(double size, double lineHeight, double ascent, double descent);
int32_t m3e_font_pixels(double size);
}

namespace {
/// Breite, wenn das Element noch keine hat.
constexpr double kFallbackWidth = 320;
}

M3DisplayText::M3DisplayText(QQuickItem *parent)
    : QQuickPaintedItem(parent)
{
    setAntialiasing(true);
    connect(this, &M3DisplayText::changed, this, [this] {
        relayout();
        update();
    });
}

void M3DisplayText::setText(const QString &text)
{
    if (text == m_text)
        return;
    m_text = text;
    emit changed();
}

void M3DisplayText::setFont(const QFont &font)
{
    if (font == m_font)
        return;
    m_font = font;
    emit changed();
}

void M3DisplayText::geometryChange(const QRectF &newGeometry, const QRectF &oldGeometry)
{
    QQuickPaintedItem::geometryChange(newGeometry, oldGeometry);
    if (newGeometry.width() != oldGeometry.width())
        relayout();
}

void M3DisplayText::layoutAt(double size, bool wrap)
{
    QFont f = m_font;
    f.setPixelSize(m3e_font_pixels(size));
    m_layout = std::make_unique<QTextLayout>(m_text, f);
    // einzeilig links ausgerichtet und selbst verschoben (updateOffset), umbrochen rechtsbündig
    QTextOption option(wrap ? Qt::AlignRight : Qt::AlignLeft);
    option.setWrapMode(wrap ? QTextOption::WrapAtWordBoundaryOrAnywhere : QTextOption::NoWrap);
    option.setTextDirection(Qt::LeftToRight);
    m_layout->setTextOption(option);
    const double w = width() > 0 ? width() : kFallbackWidth;
    const QFontMetricsF metrics(f);
    const double lineBox = size * m_lineHeight;
    const double offset = m3e_text_baseline_offset(size, m_lineHeight, metrics.ascent(), metrics.descent());
    m_layout->beginLayout();
    for (int i = 0;; ++i) {
        QTextLine line = m_layout->createLine();
        if (!line.isValid())
            break;
        line.setLineWidth(w);
        line.setPosition(QPointF(0, i * lineBox + offset));
    }
    m_layout->endLayout();
    m_size = size;
}

int M3DisplayText::lines() const
{
    return m_layout ? m_layout->lineCount() : 0;
}

void M3DisplayText::relayout()
{
    if (m_relayouting)
        return;
    m_relayouting = true;
    const M3eFitParams p{m_maxSize, m_minSize, m_absoluteMinSize, m_sizeStep, m_lineHeight, m_availableHeight, m_wrap ? 1u : 0u};
    // Rust nennt die Größen, Qt misst die einzeilige Breite je Größe, Rust wählt
    std::vector<double> sizes(m3e_text_fit_candidates(&p, nullptr, 0));
    m3e_text_fit_candidates(&p, sizes.data(), uint32_t(sizes.size()));
    std::vector<double> widths;
    widths.reserve(sizes.size());
    for (double size : sizes) {
        QFont f = m_font;
        f.setPixelSize(m3e_font_pixels(size));
        widths.push_back(QFontMetricsF(f).horizontalAdvance(m_text));
    }
    uint32_t wrap = 0;
    const double size = m3e_text_fit_choose(&p, widths.data(), uint32_t(widths.size()), width() > 0 ? width() : kFallbackWidth, &wrap);
    layoutAt(size, wrap != 0);
    updateOffset();
    const double maxHeight = m_availableHeight >= 0 ? m_availableHeight : 1e9;
    setImplicitHeight(std::min(maxHeight, std::max(1, lines()) * m_size * m_lineHeight));
    m_relayouting = false;
    emit laidOut();
}

void M3DisplayText::updateOffset()
{
    m_dx = 0;
    if (!m_layout || lines() != 1 || m_layout->textOption().alignment() != Qt::AlignLeft)
        return;
    const QTextLine line = m_layout->lineAt(0);
    const double cursorX = m_cursor >= 0 ? line.cursorToX(std::clamp(m_cursor, 0, int(m_text.size()))) : -1;
    m_dx = m3e_text_line_offset(width() > 0 ? width() : kFallbackWidth, line.naturalTextWidth(), cursorX);
}

double M3DisplayText::dy() const
{
    return m3e_text_vertical_offset(height(), uint32_t(lines()), m_size, m_lineHeight);
}

int M3DisplayText::positionAt(double x, double y)
{
    if (lines() == 0)
        return 0;
    const int index = int(m3e_text_line_at(y, dy(), m_size, m_lineHeight, uint32_t(lines())));
    return m_layout->lineAt(index).xToCursor(x - m_dx);
}

void M3DisplayText::paint(QPainter *painter)
{
    if (!m_layout)
        return;
    painter->setRenderHint(QPainter::Antialiasing);
    painter->setRenderHint(QPainter::TextAntialiasing);
    painter->setClipRect(QRectF(0, 0, width(), height()));
    painter->setPen(m_color);
    const double y = dy();
    m_layout->draw(painter, QPointF(m_dx, y));
    if (m_cursor < 0 || !m_cursorVisible || !m_cursorColor.isValid())
        return;
    const int pos = std::clamp(m_cursor, 0, int(m_text.size()));
    const QTextLine line = m_layout->lineForTextPosition(pos);
    if (!line.isValid())
        return;
    double r[4];
    m3e_text_cursor_rect(line.y(), line.cursorToX(pos), m_dx, y, m_size, m_lineHeight, width(), r);
    painter->fillRect(QRectF(r[0], r[1], r[2], r[3]), m_cursorColor);
}
