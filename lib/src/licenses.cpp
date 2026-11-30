#include "licenses.h"

#include <QFile>
#include <QVariantMap>

namespace {

QVariantMap credit(const char *name, const char *license, const char *file, const char *copyright)
{
    return {{QStringLiteral("name"), QString::fromUtf8(name)},
            {QStringLiteral("license"), QString::fromUtf8(license)},
            {QStringLiteral("file"), QString::fromUtf8(file)},
            {QStringLiteral("copyright"), QString::fromUtf8(copyright)}};
}

} // namespace

QVariantList M3Licenses::credits() const
{
    return {
        credit("Google Sans Flex", "SIL Open Font License 1.1", "OFL", "Copyright 2015 Google LLC. All Rights Reserved."),
        credit("Material Symbols", "Apache License 2.0", "Apache", "Copyright Google LLC."),
        credit("material-color-utilities", "Apache License 2.0", "Apache", "Copyright Google LLC."),
        credit("material-colors (Rust)", "Apache License 2.0 / MIT", "Apache", "Copyright (c) Savchenko Ivan \"Aiving\" 2023-2024."),
        credit("AndroidX graphics shapes (MaterialShapes, RoundedPolygon)", "Apache License 2.0", "Apache",
               "Copyright The Android Open Source Project.\nShape definitions and rounding, ported to Rust."),
        credit("Qt 6 (Core, Gui, Qml, Quick, Svg)", "GNU LGPL 3.0", "LGPL",
               "Copyright (C) The Qt Company Ltd. and other contributors.\n"
               "Qt is used under the GNU Lesser General Public License v3, dynamically linked; source: https://download.qt.io"),
        credit("GNU General Public License 3.0", "Referenced by the LGPL 3.0", "GPL", ""),
    };
}

QString M3Licenses::text(const QString &file, const QString &copyright) const
{
    QFile f(QStringLiteral(":/m3e/licenses/%1.txt").arg(file));
    const QString body = f.open(QIODevice::ReadOnly) ? QString::fromUtf8(f.readAll()) : QString();
    return copyright.isEmpty() ? body : copyright + QStringLiteral("\n\n") + body;
}
