#include "theme.h"

#include "rust.h"

#include <cstdint>

#include "core.h"
#include "settings.h"

#include <QGuiApplication>
#include <algorithm>
#include <cmath>
#include <QJsonDocument>
#include <QJsonObject>
#include <QQmlEngine>
#include <QStyleHints>

#if defined(M3E_HAS_DBUS)
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusPendingCallWatcher>
#include <QDBusPendingReply>
#include <QDBusVariant>
#endif
#ifdef Q_OS_WIN
#include <QSettings>
#endif

extern "C" {
int64_t m3e_theme_compose(uint32_t seed, uint32_t dark, double contrast, uint32_t amoled, const uint8_t *system, uint32_t len, uint8_t *buf, uint32_t cap);
uint32_t m3e_theme_ensure_contrast(uint32_t background, uint32_t preferred);
uint32_t m3e_theme_dark(uint32_t brightness, uint32_t platformDark);
uint32_t m3e_theme_brightness_preview(uint32_t light, uint32_t dark, uint32_t night);
uint32_t m3e_color_lerp(uint32_t a, uint32_t b, double t);
uint32_t m3e_color_alpha(uint32_t argb, double a);
uint32_t m3e_accent_from_abgr(uint32_t abgr);
uint32_t m3e_accent_from_unit_rgb(double r, double g, double b);
}

namespace {

/// Standard-Quellfarbe von MaterialOS.
constexpr QRgb kDefaultSeed = 0xFF0B57D0;

#if defined(M3E_HAS_DBUS)
/// `(ddd)` des Desktop-Portals → Farbe (Umrechnung und Prüfung in Rust); keine = „keine Akzentfarbe gesetzt“.
std::optional<QRgb> parseAccent(const QVariant &value)
{
    QVariant v = value;
    if (v.canConvert<QDBusVariant>())
        v = v.value<QDBusVariant>().variant();
    if (!v.canConvert<QDBusArgument>())
        return std::nullopt;
    const QDBusArgument arg = v.value<QDBusArgument>();
    double r = -1, g = -1, b = -1;
    arg.beginStructure();
    arg >> r >> g >> b;
    arg.endStructure();
    const uint32_t argb = m3e_accent_from_unit_rgb(r, g, b);
    return argb ? std::optional<QRgb>(argb) : std::nullopt;
}
#endif

} // namespace

M3Theme::M3Theme(QObject *parent)
    : QObject(parent)
{
    auto *hints = QGuiApplication::styleHints();
    m_platformDark = hints->colorScheme() == Qt::ColorScheme::Dark;
    connect(hints, &QStyleHints::colorSchemeChanged, this, [this](Qt::ColorScheme scheme) {
        m_platformDark = scheme == Qt::ColorScheme::Dark;
        readSystem();
        rebuild();
    });
    // Akzentfarbe kann sich geändert haben, während die App im Hintergrund war
    connect(qApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
        if (state == Qt::ApplicationActive)
            readSystem();
    });
    readSystem();
    rebuild();
}

M3Theme *M3Theme::instance()
{
    static M3Theme *theme = new M3Theme(qApp);
    return theme;
}

M3Theme *M3Theme::create(QQmlEngine *, QJSEngine *)
{
    auto *t = instance();
    QQmlEngine::setObjectOwnership(t, QQmlEngine::CppOwnership);
    return t;
}

bool M3Theme::dark() const
{
    return m3e_theme_dark(uint32_t(M3SettingsData::shared().brightness), m_platformDark ? 1 : 0) != 0;
}

bool M3Theme::amoled() const
{
    return M3SettingsData::shared().amoled && dark();
}

bool M3Theme::amoledSetting() const
{
    return M3SettingsData::shared().amoled;
}

M3Theme::Brightness M3Theme::brightness() const
{
    return Brightness(M3SettingsData::shared().brightness);
}

void M3Theme::setBrightness(Brightness b)
{
    M3SettingsData::shared().brightness = M3SettingsData::Brightness(b);
    persist();
}

bool M3Theme::usesSystemColors() const
{
    return !M3SettingsData::shared().seed.has_value();
}

QColor M3Theme::seed() const
{
    const auto &s = M3SettingsData::shared().seed;
    return QColor::fromRgba(s ? *s : (m_systemSeed ? *m_systemSeed : kDefaultSeed));
}

QColor M3Theme::defaultSeed() const
{
    return QColor::fromRgba(kDefaultSeed);
}

void M3Theme::setSeed(const QColor &seed)
{
    M3SettingsData::shared().seed = seed.rgba() | 0xFF000000;
    persist();
}

void M3Theme::useSystemColors()
{
    M3SettingsData::shared().seed.reset();
    persist();
}

void M3Theme::setAmoled(bool on)
{
    M3SettingsData::shared().amoled = on;
    persist();
}

void M3Theme::persist()
{
    M3SettingsData::shared().save();
    emit settingsChanged();
    rebuild();
}

QColor M3Theme::systemPrimary(bool dark) const
{
    const auto &roles = dark ? m_systemDark : m_systemLight;
    if (roles.contains(QStringLiteral("primary")))
        return roles.value(QStringLiteral("primary"));
    if (!m_systemSeed)
        return {};
    return m3e::paletteTone(*m_systemSeed, 0, 0, dark ? 80 : 40);
}

QColor M3Theme::swatch(const QColor &seed) const
{
    return m3e::paletteTone(seed.rgba() | 0xFF000000, 0, 0, dark() ? 80 : 40);
}

QColor M3Theme::schemeRole(const QColor &seed, bool dark, const QString &role) const
{
    return m3e::colorRoles(seed.rgba() | 0xFF000000, 0, dark, 0).value(role);
}

QColor M3Theme::activeRole(bool dark, const QString &role) const
{
    if (usesSystemColors()) {
        const auto &roles = dark ? m_systemDark : m_systemLight;
        if (roles.contains(role))
            return roles.value(role);
    }
    return schemeRole(seed(), dark, role);
}

QColor M3Theme::brightnessPreview(bool night) const
{
    const QString role = QStringLiteral("primary-container");
    return QColor::fromRgba(m3e_theme_brightness_preview(activeRole(false, role).rgba(), activeRole(true, role).rgba(), night ? 1 : 0));
}

QColor M3Theme::alpha(const QColor &c, double a) const
{
    return QColor::fromRgba(m3e_color_alpha(c.rgba(), a));
}

QColor M3Theme::lerp(const QColor &a, const QColor &b, double t) const
{
    return QColor::fromRgba(m3e_color_lerp(a.rgba(), b.rgba(), t));
}

QColor M3Theme::hct(double hue, double chroma, double tone) const
{
    return m3e::hctToColor(hue, chroma, tone);
}

double M3Theme::hueOf(const QColor &c) const
{
    return std::get<0>(m3e::colorToHct(c.rgba() | 0xFF000000));
}

QColor M3Theme::ensureContrast(const QColor &background, const QColor &preferred) const
{
    return QColor::fromRgba(m3e_theme_ensure_contrast(background.rgba(), preferred.rgba()));
}

QVariantList M3Theme::elevation(int level) const
{
    const auto [a, b] = m3e::elevation(level);
    QVariantList out;
    for (const m3e::Shadow &s : {a, b}) {
        if (s.alpha > 0)
            out.append(QVariantMap{{QStringLiteral("y"), s.y}, {QStringLiteral("blur"), s.blur}, {QStringLiteral("spread"), s.spread}, {QStringLiteral("alpha"), s.alpha}});
    }
    return out;
}

QVariantMap M3Theme::iconButtonMetrics(int size) const
{
    const m3e::IconButtonMetrics m = m3e::iconButtonMetrics(size);
    return {{QStringLiteral("height"), m.height}, {QStringLiteral("icon"), m.icon}, {QStringLiteral("squareRadius"), m.squareRadius},
            {QStringLiteral("pressedRadius"), m.pressedRadius}, {QStringLiteral("narrow"), m.narrow}, {QStringLiteral("standard"), m.standard},
            {QStringLiteral("wide"), m.wide}, {QStringLiteral("outline"), m.outline}};
}

QVariantMap M3Theme::buttonMetrics(int size) const
{
    const m3e::ButtonMetrics m = m3e::buttonMetrics(size);
    return {{QStringLiteral("height"), m.height}, {QStringLiteral("pressedRadius"), m.pressedRadius}, {QStringLiteral("padding"), m.padding},
            {QStringLiteral("icon"), m.icon}, {QStringLiteral("squareRadius"), m.squareRadius}, {QStringLiteral("gap"), m.gap}, {QStringLiteral("outline"), m.outline}};
}

void M3Theme::rebuild()
{
    // Zusammensetzen in Rust (native/src/m3e/theme.rs); fertige Systemrollen (Android 14+) haben Vorrang
    QByteArray system;
    if (usesSystemColors() && m_contrast == 0) {
        const auto &roles = dark() ? m_systemDark : m_systemLight;
        for (auto it = roles.cbegin(); it != roles.cend(); ++it)
            system += it.key().toUtf8() + '=' + QByteArray::number(it.value().rgba(), 16) + '\n';
    }
    const QString roles = rust::readText([&](uint8_t *buf, uint32_t cap) {
        return m3e_theme_compose(seed().rgba(), dark() ? 1 : 0, m_contrast, amoled() ? 1 : 0, rust::bytes(system), uint32_t(system.size()), buf, cap);
    });
    m_colors.clear();
    m_colorMap.clear();
    for (const QString &line : roles.split(QLatin1Char('\n'), Qt::SkipEmptyParts)) {
        const qsizetype eq = line.indexOf(QLatin1Char('='));
        if (eq <= 0)
            continue;
        const QString name = line.left(eq);
        const QColor color = QColor::fromRgba(line.mid(eq + 1).toUInt(nullptr, 16));
        m_colors.insert(name, color);
        m_colorMap.insert(name, color);
    }
    emit colorsChanged();
}

void M3Theme::setSystemSeed(std::optional<QRgb> seed)
{
    if (seed == m_systemSeed)
        return;
    m_systemSeed = seed;
    rebuild();
}

void M3Theme::readSystem()
{
#ifdef Q_OS_ANDROID
    // Material You über den Rust-Kern (JNI): Akzentfarbe, ab Android 14 die fertigen Farbrollen
    QStringList names = m3e::colorRoles(kDefaultSeed, 0, false, 0).keys();
    bool ok = false;
    const QString json = m3e::system(1, names.join(QLatin1Char('\n')), &ok);
    if (!ok)
        return;
    const QJsonObject o = QJsonDocument::fromJson(json.toUtf8()).object();
    auto roles = [](const QJsonValue &v) {
        QHash<QString, QColor> out;
        const QJsonObject obj = v.toObject();
        for (auto it = obj.begin(); it != obj.end(); ++it)
            out.insert(it.key(), QColor::fromRgba(QRgb(it.value().toInteger()) | 0xFF000000));
        return out;
    };
    m_systemLight = roles(o.value(QStringLiteral("light")));
    m_systemDark = roles(o.value(QStringLiteral("dark")));
    const QJsonValue s = o.value(QStringLiteral("seed"));
    m_systemSeed = s.isUndefined() ? std::nullopt : std::optional<QRgb>(QRgb(s.toInteger()) | 0xFF000000);
    rebuild();
#else
    readDesktopAccent();
#endif
}

void M3Theme::readDesktopAccent()
{
#if defined(M3E_HAS_DBUS)
    static bool subscribed = false;
    auto bus = QDBusConnection::sessionBus();
    if (!bus.isConnected())
        return;
    const QString service = QStringLiteral("org.freedesktop.portal.Desktop"), path = QStringLiteral("/org/freedesktop/portal/desktop"),
                  iface = QStringLiteral("org.freedesktop.portal.Settings");
    QDBusMessage msg = QDBusMessage::createMethodCall(service, path, iface, QStringLiteral("ReadOne"));
    msg << QStringLiteral("org.freedesktop.appearance") << QStringLiteral("accent-color");
    auto *watcher = new QDBusPendingCallWatcher(bus.asyncCall(msg, 2000), this);
    connect(watcher, &QDBusPendingCallWatcher::finished, this, [this](QDBusPendingCallWatcher *w) {
        const QDBusMessage reply = w->reply();
        if (reply.type() == QDBusMessage::ReplyMessage && !reply.arguments().isEmpty())
            setSystemSeed(parseAccent(reply.arguments().constFirst()));
        w->deleteLater();
    });
    if (!subscribed) {
        subscribed = bus.connect(service, path, iface, QStringLiteral("SettingChanged"), this, SLOT(readDesktopAccent()));
    }
#elif defined(Q_OS_WIN)
    // AccentColor (ABGR) aus der Registry
    QSettings dwm(QStringLiteral("HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\DWM"), QSettings::NativeFormat);
    bool ok = false;
    const uint abgr = dwm.value(QStringLiteral("AccentColor")).toUInt(&ok);
    if (ok)
        setSystemSeed(m3e_accent_from_abgr(abgr));
#endif
}
