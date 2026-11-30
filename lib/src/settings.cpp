// Qt-Brücke: Lesen und Schreiben der Einstellungsdatei steht in Rust (native/src/m3e/strings.rs).

#include "settings.h"

#include "platform.h"
#include "rust.h"

#include <QByteArray>

#include <cstdint>

extern "C" {
struct SettingsC {
    uint32_t has_seed, seed, brightness, amoled;
};
int64_t m3e_settings_load(const uint8_t *dir, uint32_t dirLen, SettingsC *out, uint8_t *buf, uint32_t cap);
void m3e_settings_save(const uint8_t *dir, uint32_t dirLen, const SettingsC *values, const uint8_t *language, uint32_t languageLen);
}

M3SettingsData &M3SettingsData::shared()
{
    static M3SettingsData data = [] {
        M3SettingsData d;
        d.load();
        return d;
    }();
    return data;
}

void M3SettingsData::load()
{
    const QByteArray dir = M3Platform::dataDir().toUtf8();
    SettingsC s{};
    language = rust::readText([&](uint8_t *buf, uint32_t cap) { return m3e_settings_load(rust::bytes(dir), uint32_t(dir.size()), &s, buf, cap); });
    seed = s.has_seed ? std::optional<QRgb>(QRgb(s.seed)) : std::nullopt;
    brightness = Brightness(std::min<uint32_t>(s.brightness, 2));
    amoled = s.amoled != 0;
}

void M3SettingsData::save() const
{
    const QByteArray dir = M3Platform::dataDir().toUtf8();
    const QByteArray lang = language.toUtf8();
    const SettingsC s{seed.has_value() ? 1u : 0u, seed.value_or(0), uint32_t(brightness), amoled ? 1u : 0u};
    m3e_settings_save(rust::bytes(dir), uint32_t(dir.size()), &s, rust::bytes(lang), uint32_t(lang.size()));
}
