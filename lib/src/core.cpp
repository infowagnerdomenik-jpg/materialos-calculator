#include "core.h"

#include <QByteArray>

namespace m3e {

std::pair<double, double> springPreset(SpringKind kind)
{
    double out[2] = {0, 0};
    m3e_spring_preset(uint32_t(kind), out);
    return {out[0], out[1]};
}

TypeRole typeRole(int role)
{
    double o[5] = {};
    m3e_type_role(uint32_t(role), o);
    return {o[0], o[1], o[2], o[3], o[4]};
}

IconButtonMetrics iconButtonMetrics(int size)
{
    double o[8] = {};
    m3e_icon_button_metrics(uint32_t(size), o);
    return {o[0], o[1], o[2], o[3], o[4], o[5], o[6], o[7]};
}

std::pair<Shadow, Shadow> elevation(int level)
{
    double o[8] = {};
    m3e_elevation(uint32_t(level), o);
    return {{o[0], o[1], o[2], o[3]}, {o[4], o[5], o[6], o[7]}};
}

QHash<QString, QColor> colorRoles(QRgb seed, int style, bool dark, double contrast)
{
    const uint32_t len = m3e_color_roles(seed, uint32_t(style), dark ? 1 : 0, contrast, nullptr, 0);
    QByteArray buf(int(len), Qt::Uninitialized);
    m3e_color_roles(seed, uint32_t(style), dark ? 1 : 0, contrast, reinterpret_cast<uint8_t *>(buf.data()), len);
    QHash<QString, QColor> roles;
    for (const QByteArray &line : buf.split('\n')) {
        const int tab = line.indexOf('\t');
        if (tab <= 0)
            continue;
        roles.insert(QString::fromUtf8(line.left(tab)), QColor::fromRgba(QRgb(line.mid(tab + 1).toLongLong())));
    }
    return roles;
}

QColor paletteTone(QRgb seed, int style, int palette, double tone)
{
    return QColor::fromRgba(m3e_palette_tone(seed, uint32_t(style), uint32_t(palette), tone));
}

QColor hctToColor(double hue, double chroma, double tone)
{
    return QColor::fromRgba(m3e_hct_to_argb(hue, chroma, tone));
}

std::tuple<double, double, double> colorToHct(QRgb argb)
{
    double o[3] = {};
    m3e_argb_to_hct(argb, o);
    return {o[0], o[1], o[2]};
}

ButtonMetrics buttonMetrics(int size)
{
    double o[7] = {};
    m3e_button_metrics(uint32_t(size), o);
    return {o[0], o[1], o[2], o[3], o[4], o[5], o[6]};
}

int shapeCount()
{
    return int(m3e_shape_count());
}

int shapeSamplesLength()
{
    return int(m3e_shape_samples_len());
}

std::vector<double> shapeSamples(int index)
{
    std::vector<double> out(m3e_shape_samples_len());
    m3e_shape_samples(uint32_t(index % shapeCount()), out.data());
    return out;
}

QPainterPath shapeOutline(const std::vector<double> &a, const std::vector<double> &b, double t, double cx, double cy, double radius, double rotation)
{
    const uint32_t n = uint32_t(std::min(a.size(), b.size()));
    std::vector<double> points(2 * n);
    m3e_shape_outline(a.data(), b.data(), n, t, cx, cy, radius, rotation, points.data());
    QPainterPath path;
    if (n == 0)
        return path;
    path.moveTo(points[0], points[1]);
    for (uint32_t i = 1; i < n; ++i)
        path.lineTo(points[2 * i], points[2 * i + 1]);
    path.closeSubpath();
    return path;
}

QString system(int op, const QString &arg, bool *ok)
{
    const QByteArray a = arg.toUtf8();
    QByteArray out(4096, Qt::Uninitialized);
    for (;;) {
        const int32_t n = m3e_system(uint32_t(op), reinterpret_cast<const uint8_t *>(a.constData()), uint32_t(a.size()),
                                     reinterpret_cast<uint8_t *>(out.data()), uint32_t(out.size()));
        if (n < 0) {
            if (ok)
                *ok = false;
            return {};
        }
        if (n > out.size()) {
            out.resize(n);
            continue;
        }
        if (ok)
            *ok = true;
        return QString::fromUtf8(out.constData(), n);
    }
}

} // namespace m3e
