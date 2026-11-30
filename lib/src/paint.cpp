#include "paint.h"

#include "core.h"
#include "rust.h"

#include <QFile>
#include <QHash>
#include <QPainter>
#include <QConicalGradient>
#include <QSvgRenderer>

#include <cmath>

extern "C" {
void m3e_symbols_load(const uint8_t *tsv, uint32_t len);
int64_t m3e_symbol_resolve(const uint8_t *name, uint32_t len, uint32_t fill, uint8_t *buf, uint32_t cap);
uint32_t m3e_symbol_segments(const uint8_t *key, uint32_t len, double *out, uint32_t cap);
void m3e_shape_lerp(const double *a, const double *b, uint32_t n, double t, double *out);
void m3e_shape_ring(double ringAmount, double ringWidth, double ringGap, double radius, double *out);
}

namespace {

/// Symbole einmal aus den Ressourcen an Rust geben; gebaute Pfade je Symbol zwischenspeichern.
QHash<QString, QPainterPath> &symbolPaths()
{
    static QHash<QString, QPainterPath> paths = [] {
        QFile f(QStringLiteral(":/m3e/symbols.tsv"));
        if (f.open(QIODevice::ReadOnly)) {
            const QByteArray all = f.readAll();
            m3e_symbols_load(rust::bytes(all), uint32_t(all.size()));
        }
        return QHash<QString, QPainterPath>();
    }();
    return paths;
}

/// Segmente aus Rust (je 7 Zahlen: Art 0 Move, 1 Line, 2 Quad, 3 Cubic, 4 Close) → Pfad.
QPainterPath toPath(const std::vector<double> &v, size_t segments)
{
    QPainterPath path;
    for (size_t i = 0; i < segments; ++i) {
        const double *s = &v[i * 7];
        switch (int(s[0])) {
        case 0: path.moveTo(s[1], s[2]); break;
        case 1: path.lineTo(s[1], s[2]); break;
        case 2: path.quadTo(s[1], s[2], s[3], s[4]); break;
        case 3: path.cubicTo(s[1], s[2], s[3], s[4], s[5], s[6]); break;
        case 4: path.closeSubpath(); break;
        default: break;
        }
    }
    path.setFillRule(Qt::WindingFill);
    return path;
}

} // namespace

// ───────────────────────────── M3Icon ─────────────────────────────

M3Icon::M3Icon(QQuickItem *parent)
    : QQuickPaintedItem(parent)
{
    setAntialiasing(true);
    setImplicitSize(24, 24);
}

void M3Icon::setName(const QString &name)
{
    if (name == m_name)
        return;
    m_name = name;
    emit nameChanged();
    update();
}

void M3Icon::setColor(const QColor &color)
{
    if (color == m_color)
        return;
    m_color = color;
    emit colorChanged();
    update();
}

void M3Icon::setFill(bool fill)
{
    if (fill == m_fill)
        return;
    m_fill = fill;
    emit fillChanged();
    update();
}

QPainterPath M3Icon::path(const QString &name, bool fill)
{
    auto &paths = symbolPaths();
    const QByteArray n = name.toUtf8();
    const QString key = rust::readText([&](uint8_t *buf, uint32_t cap) { return m3e_symbol_resolve(rust::bytes(n), uint32_t(n.size()), fill ? 1 : 0, buf, cap); });
    const auto cached = paths.constFind(key);
    if (cached != paths.cend())
        return *cached;
    const QByteArray k = key.toUtf8();
    const uint32_t count = m3e_symbol_segments(rust::bytes(k), uint32_t(k.size()), nullptr, 0);
    std::vector<double> v(size_t(count) * 7);
    m3e_symbol_segments(rust::bytes(k), uint32_t(k.size()), v.data(), uint32_t(v.size()));
    return paths[key] = toPath(v, count);
}

void M3Icon::paint(QPainter *painter)
{
    const QPainterPath p = path(m_name, m_fill);
    painter->setRenderHint(QPainter::Antialiasing);
    painter->scale(width(), height());
    painter->fillPath(p, m_color);
}

// ───────────────────────────── M3MorphShape ─────────────────────────────

M3MorphShape::M3MorphShape(QQuickItem *parent)
    : QQuickPaintedItem(parent)
{
    setAntialiasing(true);
    setImplicitSize(72, 72);
    m_from = m3e::shapeSamples(0);
    m_to = m_from;
    for (M3Spring *s : {&m_t, &m_rotation, &m_ringAmount})
        connect(s, &M3Spring::valueChanged, this, [this] { update(); });
    connect(this, &M3MorphShape::changed, this, [this] { update(); });
}

std::vector<double> M3MorphShape::current() const
{
    std::vector<double> out(std::min(m_from.size(), m_to.size()));
    m3e_shape_lerp(m_from.data(), m_to.data(), uint32_t(out.size()), m_t.value(), out.data());
    return out;
}

void M3MorphShape::setIndex(int index)
{
    if (index == m_index)
        return;
    m_index = index;
    emit indexChanged();
    if (!isComponentComplete()) {
        m_from = m3e::shapeSamples(index);
        m_to = m_from;
        update();
        return;
    }
    // aktuellen Zwischenstand als Start nehmen, dann mit einer Vierteldrehung zur neuen Form
    m_from = current();
    m_to = m3e::shapeSamples(index);
    m_t.snap(0);
    m_t.setTarget(1);
    m_spin += 90;
    m_rotation.setTarget(m_spin);
}

void M3MorphShape::setColor(const QColor &c)
{
    if (c == m_color)
        return;
    m_color = c;
    emit changed();
}

void M3MorphShape::setSecondColor(const QColor &c)
{
    if (c == m_second)
        return;
    m_second = c;
    emit changed();
}

void M3MorphShape::setRingColor(const QColor &c)
{
    // durchsichtig oder ungültig = kein Ring (die Farbe bleibt fürs Ausblenden erhalten)
    const bool on = c.isValid() && c.alpha() > 0;
    if (on)
        m_ring = c;
    m_ringAmount.setTarget(on ? 1 : 0);
    if (!isComponentComplete())
        m_ringAmount.snap(on ? 1 : 0);
    emit changed();
}

void M3MorphShape::paint(QPainter *painter)
{
    const double size = std::min(width(), height());
    const double r = size / 2;
    const QPainterPath outline = m3e::shapeOutline(m_from, m_to, m_t.value(), r, r, r, m_rotation.value());
    // Rust: Skalierung der Füllung und der Ringlinie, Deckkraft des Rings
    double ring[3];
    m3e_shape_ring(m_ringAmount.value(), m_ringWidth, m_ringGap, r, ring);
    auto scaled = [&](double f) {
        QTransform m;
        m.translate(r, r);
        m.scale(f, f);
        m.translate(-r, -r);
        return m.map(outline);
    };
    painter->setRenderHint(QPainter::Antialiasing);
    const QPainterPath fill = scaled(ring[0]);
    painter->fillPath(fill, m_color);
    if (m_second.isValid() && m_second.alpha() > 0) {
        painter->save();
        painter->setClipRect(QRectF(size / 2, 0, size / 2, size));
        painter->fillPath(fill, m_second);
        painter->restore();
    }
    if (m_ring.isValid() && ring[2] > 0) {
        QColor c = m_ring;
        c.setAlphaF(c.alphaF() * ring[2]);
        QPen pen(c, m_ringWidth);
        pen.setJoinStyle(Qt::RoundJoin);
        painter->strokePath(scaled(ring[1]), pen);
    }
}

// ───────────────────────────── M3SvgImage ─────────────────────────────

M3SvgImage::M3SvgImage(QQuickItem *parent)
    : QQuickPaintedItem(parent)
{
    setAntialiasing(true);
    connect(this, &M3SvgImage::changed, this, [this] { update(); });
}

void M3SvgImage::setSource(const QString &source)
{
    if (source == m_source)
        return;
    m_source = source;
    emit changed();
}

void M3SvgImage::paint(QPainter *painter)
{
    QSvgRenderer svg(m_source.startsWith(QLatin1String("qrc:")) ? m_source.mid(3) : m_source);
    if (!svg.isValid())
        return;
    const QRectF box(0, 0, width(), height());
    painter->setRenderHint(QPainter::Antialiasing);
    if (m_circle) {
        QPainterPath clip;
        clip.addEllipse(box);
        painter->setClipPath(clip);
    } else {
        painter->setClipRect(box);
    }
    const double grow = 1 / (1 - 2 * m_inset);
    const QRectF target(-width() * (grow - 1) / 2, -height() * (grow - 1) / 2, width() * grow, height() * grow);
    svg.render(painter, target);
}

// ───────────────────────────── M3HueRing ─────────────────────────────

/// So weit ragt der Griff über den Ring hinaus (Pixel); das Element ist rundum so viel größer.
constexpr double kHueRingOverhang = 4;

M3HueRing::M3HueRing(QQuickItem *parent)
    : QQuickPaintedItem(parent)
{
    setAntialiasing(true);
    setImplicitSize(260, 260);
    connect(this, &M3HueRing::changed, this, [this] { update(); });
}

void M3HueRing::paint(QPainter *painter)
{
    // Das Element ist rundum kHueRingOverhang größer als der Ring: Der Griff ragt über den Ring hinaus
    // (wie m3e), Qt zeichnet aber nur innerhalb des Elements.
    const double size = std::min(width(), height()) - 2 * kHueRingOverhang;
    const QPointF c(width() / 2, height() / 2);
    const double outer = size / 2, ring = size * 0.16, mid = outer - ring / 2;
    // Qt-Verläufe laufen gegen den Uhrzeigersinn ab 3 Uhr; der Farbton wächst im Uhrzeigersinn ab 12 Uhr
    QConicalGradient gradient(c, 90);
    for (int i = 0; i <= 36; ++i) {
        const double p = i / 36.0;
        gradient.setColorAt(p, m3e::hctToColor(std::fmod(360 - p * 360, 360), m_chroma, m_tone));
    }
    QPainterPath annulus;
    annulus.addEllipse(c, outer, outer);
    annulus.addEllipse(c, outer - ring, outer - ring);
    annulus.setFillRule(Qt::OddEvenFill);
    painter->setRenderHint(QPainter::Antialiasing);
    painter->fillPath(annulus, gradient);
    const QColor selected = m3e::hctToColor(m_hue, m_chroma, m_tone);
    // Griff auf dem Ring
    const double a = (m_hue - 90) * M_PI / 180;
    const QPointF p = c + QPointF(std::cos(a), std::sin(a)) * mid;
    painter->setPen(Qt::NoPen);
    painter->setBrush(Qt::white);
    painter->drawEllipse(p, ring / 2 + 3.5, ring / 2 + 3.5);
    painter->setBrush(selected);
    painter->drawEllipse(p, ring / 2 + 0.5, ring / 2 + 0.5);
    // Mitte: gewählte Farbe
    painter->drawEllipse(c, outer - ring - 16, outer - ring - 16);
}
