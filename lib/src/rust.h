// Gemeinsame Hilfen der Qt-Brücke für Aufrufe der Rust-Schnittstellen (native/src/ffi.rs):
// Texte gehen als UTF-8 hinein; Lesefunktionen schreiben in einen Puffer und liefern die nötige Länge
// (−1 = gibt es nicht). Ist der Puffer zu klein, wird mit passender Größe noch einmal gelesen.

#pragma once

#include <QByteArray>
#include <QString>

#include <algorithm>
#include <cstdint>

namespace rust {

inline const uint8_t *bytes(const QByteArray &a)
{
    return reinterpret_cast<const uint8_t *>(a.constData());
}

/// Liest einen Text über `read(puffer, kapazität) → länge` (−1 = keiner; `found` meldet das).
template<typename Read>
QString readText(Read read, bool *found = nullptr)
{
    QByteArray buf(256, Qt::Uninitialized);
    int64_t n = read(reinterpret_cast<uint8_t *>(buf.data()), uint32_t(buf.size()));
    if (n > buf.size()) {
        buf.resize(int(n));
        n = read(reinterpret_cast<uint8_t *>(buf.data()), uint32_t(buf.size()));
    }
    if (found)
        *found = n >= 0;
    return n < 0 ? QString() : QString::fromUtf8(buf.constData(), int(std::min<int64_t>(n, buf.size())));
}

} // namespace rust
