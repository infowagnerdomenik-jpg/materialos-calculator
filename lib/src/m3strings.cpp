#include "m3strings.h"

#include <optional>

#include "core.h"
#include "rust.h"
#include "settings.h"

#include <QByteArray>
#include <QCoreApplication>
#include <QDate>
#include <QDateTime>
#include <QDir>
#include <QEvent>
#include <QFile>
#include <QLocale>
#include <QQmlEngine>
#include <QTranslator>

#include <cstdint>

// C-Schnittstelle der Sprachlogik (native/src/m3e/ffi.rs)
extern "C" {
Strings *m3e_strings_new();
void m3e_strings_free(Strings *s);
void m3e_strings_add_file(Strings *s, const uint8_t *tag, uint32_t tagLen, const uint8_t *text, uint32_t textLen, uint32_t app);
uint32_t m3e_strings_select(Strings *s, const uint8_t *tag, uint32_t len);
int64_t m3e_strings_resolve(const Strings *s, const uint8_t *locales, uint32_t len, uint8_t *buf, uint32_t cap);
int64_t m3e_strings_get(const Strings *s, uint32_t field, uint8_t *buf, uint32_t cap);
int64_t m3e_strings_lookup(const Strings *s, const uint8_t *key, uint32_t len, uint8_t *buf, uint32_t cap);
int64_t m3e_strings_t(const Strings *s, const uint8_t *key, uint32_t keyLen, const uint8_t *args, uint32_t argsLen, uint32_t plural, double count,
                      uint8_t *buf, uint32_t cap);
int64_t m3e_strings_fill(const uint8_t *text, uint32_t textLen, const uint8_t *args, uint32_t argsLen, uint8_t *buf, uint32_t cap);
int64_t m3e_strings_localize(const Strings *s, const uint8_t *internal, uint32_t len, uint8_t *buf, uint32_t cap);
uint32_t m3e_strings_cursor(const Strings *s, const uint8_t *localized, uint32_t len, uint32_t position, uint32_t toDisplay);
int64_t m3e_strings_choose(const Strings *s, uint32_t hasApp, const uint8_t *app, uint32_t appLen, const uint8_t *chosen, uint32_t chosenLen,
                           const uint8_t *locales, uint32_t localesLen, uint8_t *buf, uint32_t cap);
int64_t m3e_strings_chosen(const Strings *s, uint32_t hasApp, const uint8_t *app, uint32_t appLen, const uint8_t *setting, uint32_t settingLen,
                           uint8_t *buf, uint32_t cap);
int64_t m3e_strings_day_label(const Strings *s, uint32_t hasDate, int32_t y, int32_t m, int32_t d, int32_t ty, int32_t tm, int32_t td, uint8_t *buf,
                              uint32_t cap);
}

/// Liefert QML (`qsTr`) die Texte aus den Sprachdateien.
class M3Translator : public QTranslator
{
public:
    using QTranslator::QTranslator;
    QString translate(const char *, const char *sourceText, const char *, int) const override
    {
        return M3Strings::instance()->lookup(QString::fromUtf8(sourceText));
    }
    bool isEmpty() const override { return false; }
};

using rust::bytes;
using rust::readText;

namespace {

// Speicherorte der Sprachdateien in den Ressourcen: erst die Bibliothek, dann die App (überschreibt)
const QString kLibraryDir = QStringLiteral(":/m3e/sprachen");
const QString kAppDir = QStringLiteral(":/sprachen");

/// Platzhalter für Rust: `name\x1fwert\x1e…`.
QByteArray encodeArgs(const QVariantMap &args)
{
    QString s;
    for (auto it = args.cbegin(); it != args.cend(); ++it) {
        if (!s.isEmpty())
            s += QChar(0x1e);
        s += it.key() + QChar(0x1f) + it.value().toString();
    }
    return s.toUtf8();
}

} // namespace

M3Strings::M3Strings(QObject *parent)
    : QObject(parent)
    , m_strings(m3e_strings_new())
    , m_translator(new M3Translator(this))
{
    // alle Sprachdateien an Rust geben (Bibliothek, dann App)
    for (const QString &dir : {kLibraryDir, kAppDir}) {
        for (const QString &f : QDir(dir).entryList({QStringLiteral("*.txt")}, QDir::Files)) {
            QFile file(dir + QLatin1Char('/') + f);
            if (!file.open(QIODevice::ReadOnly))
                continue;
            const QByteArray tag = f.chopped(4).toUtf8(), text = file.readAll();
            m3e_strings_add_file(m_strings, bytes(tag), uint32_t(tag.size()), bytes(text), uint32_t(text.size()), dir == kAppDir ? 1 : 0);
        }
    }
    // Sprachwechsel im System (Android: auch die App-Sprache unter Einstellungen → Apps)
    QCoreApplication::instance()->installEventFilter(this);
}

M3Strings::~M3Strings()
{
    m3e_strings_free(m_strings);
}

M3Strings *M3Strings::instance()
{
    static M3Strings *strings = new M3Strings(QCoreApplication::instance());
    return strings;
}

M3Strings *M3Strings::create(QQmlEngine *engine, QJSEngine *)
{
    auto *s = instance();
    s->m_engine = engine;
    QQmlEngine::setObjectOwnership(s, QQmlEngine::CppOwnership);
    return s;
}

bool M3Strings::eventFilter(QObject *watched, QEvent *event)
{
    if (watched == QCoreApplication::instance() && event->type() == QEvent::LocaleChange)
        QMetaObject::invokeMethod(this, [this] { select(QString(), false); }, Qt::QueuedConnection);
    return QObject::eventFilter(watched, event);
}

QString M3Strings::get(unsigned field) const
{
    return readText([&](uint8_t *buf, uint32_t cap) { return m3e_strings_get(m_strings, field, buf, cap); });
}

QStringList M3Strings::available() const
{
    return get(4).split(QLatin1Char('\n'), Qt::SkipEmptyParts);
}

QString M3Strings::resolve(const QStringList &locales) const
{
    const QByteArray in = locales.join(QLatin1Char('\n')).toUtf8();
    return readText([&](uint8_t *buf, uint32_t cap) { return m3e_strings_resolve(m_strings, bytes(in), uint32_t(in.size()), buf, cap); });
}

void M3Strings::apply()
{
    QCoreApplication::installTranslator(m_translator);
    select(QString(), true);
}

namespace {

/// App-Sprache von Android 13+ (Einstellungen → Apps → Sprache), falls das System eine meldet.
std::optional<QString> androidAppLanguage()
{
#ifdef Q_OS_ANDROID
    bool ok = false;
    const QString app = m3e::system(3, {}, &ok);
    if (ok)
        return app;
#endif
    return std::nullopt;
}

} // namespace

void M3Strings::select(const QString &requested, bool force)
{
    QString tag = requested;
    if (tag.isEmpty()) {
        // Reihenfolge entscheidet Rust (strings::choose): App-Sprache von Android, Einstellung, Systemsprachen
        const auto app = androidAppLanguage();
        const QByteArray a = app.value_or(QString()).toUtf8(), c = M3SettingsData::shared().language.toUtf8(),
                         l = QLocale::system().uiLanguages().join(QLatin1Char('\n')).toUtf8();
        tag = readText([&](uint8_t *buf, uint32_t cap) {
            return m3e_strings_choose(m_strings, app ? 1 : 0, bytes(a), uint32_t(a.size()), bytes(c), uint32_t(c.size()), bytes(l), uint32_t(l.size()), buf, cap);
        });
    }
    const QByteArray t = tag.toUtf8();
    const bool changed = m3e_strings_select(m_strings, bytes(t), uint32_t(t.size())) != 0;
    if (!changed && !force)
        return;
    emit languageChanged();
    if (m_engine)
        m_engine->retranslate();
}

QString M3Strings::lookup(const QString &key) const
{
    const QByteArray k = key.toUtf8();
    return readText([&](uint8_t *buf, uint32_t cap) { return m3e_strings_lookup(m_strings, bytes(k), uint32_t(k.size()), buf, cap); });
}

QString M3Strings::t(const QString &key, const QVariantMap &args) const
{
    const QByteArray k = key.toUtf8(), a = encodeArgs(args);
    return readText([&](uint8_t *buf, uint32_t cap) { return m3e_strings_t(m_strings, bytes(k), uint32_t(k.size()), bytes(a), uint32_t(a.size()), 0, 0, buf, cap); });
}

QString M3Strings::fill(const QString &text, const QVariantMap &args) const
{
    const QByteArray s = text.toUtf8(), a = encodeArgs(args);
    return readText([&](uint8_t *buf, uint32_t cap) { return m3e_strings_fill(bytes(s), uint32_t(s.size()), bytes(a), uint32_t(a.size()), buf, cap); });
}

QString M3Strings::plural(const QString &key, double count, const QVariantMap &args) const
{
    const QByteArray k = key.toUtf8(), a = encodeArgs(args);
    return readText([&](uint8_t *buf, uint32_t cap) { return m3e_strings_t(m_strings, bytes(k), uint32_t(k.size()), bytes(a), uint32_t(a.size()), 1, count, buf, cap); });
}

QVariantList M3Strings::languages() const
{
    QVariantList out;
    for (const QString &entry : get(5).split(QChar(0x1e), Qt::SkipEmptyParts)) {
        const QStringList parts = entry.split(QChar(0x1f));
        if (parts.size() == 2)
            out.append(QVariantMap{{QStringLiteral("tag"), parts[0]}, {QStringLiteral("name"), parts[1]}});
    }
    return out;
}

QString M3Strings::chosenLanguage() const
{
    const auto app = androidAppLanguage();
    const QByteArray a = app.value_or(QString()).toUtf8(), setting = M3SettingsData::shared().language.toUtf8();
    return readText([&](uint8_t *buf, uint32_t cap) {
        return m3e_strings_chosen(m_strings, app ? 1 : 0, bytes(a), uint32_t(a.size()), bytes(setting), uint32_t(setting.size()), buf, cap);
    });
}

void M3Strings::setLanguage(const QString &tag)
{
    auto &settings = M3SettingsData::shared();
#ifdef Q_OS_ANDROID
    bool ok = false;
    if (m3e::system(2, tag, &ok) == QLatin1String("1") && ok) {
        // Android merkt sich die App-Sprache selbst (sichtbar unter Einstellungen → Apps → Sprache)
        settings.language.clear();
        settings.save();
        select(tag, false);
        return;
    }
#endif
    settings.language = tag;
    settings.save();
    select(tag, false);
}

// ───────────────────────────── Zahlen und Daten ─────────────────────────────

QString M3Strings::localize(const QString &internal) const
{
    const QByteArray in = internal.toUtf8();
    return readText([&](uint8_t *buf, uint32_t cap) { return m3e_strings_localize(m_strings, bytes(in), uint32_t(in.size()), buf, cap); });
}

int M3Strings::displayCursor(const QString &localized, int rawCursor) const
{
    const QByteArray in = localized.toUtf8();
    return int(m3e_strings_cursor(m_strings, bytes(in), uint32_t(in.size()), uint32_t(std::max(0, rawCursor)), 1));
}

int M3Strings::rawCursor(const QString &localized, int displayPosition) const
{
    const QByteArray in = localized.toUtf8();
    return int(m3e_strings_cursor(m_strings, bytes(in), uint32_t(in.size()), uint32_t(std::max(0, displayPosition)), 0));
}

QString M3Strings::relativeDayLabel(double epochMs) const
{
    // Uhr und Zeitzone kommen vom System (Qt), die Benennung aus Rust
    const QDate today = QDate::currentDate();
    const QDate date = epochMs > 0 ? QDateTime::fromMSecsSinceEpoch(qint64(epochMs)).date() : QDate();
    return readText([&](uint8_t *buf, uint32_t cap) {
        return m3e_strings_day_label(m_strings, date.isValid() ? 1 : 0, date.year(), date.month(), date.day(), today.year(), today.month(), today.day(), buf, cap);
    });
}
