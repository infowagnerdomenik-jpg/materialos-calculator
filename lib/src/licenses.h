// Lizenzen: was jede m3e-qt-App mitbringt (Schrift, Symbole, Farblogik, Qt) und die eigene MIT-Lizenz.

#pragma once

#include <QObject>
#include <QVariantList>
#include <QtQml/qqmlregistration.h>

class M3Licenses : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON

public:
    using QObject::QObject;

    /// [{name, license, file, copyright}]
    Q_INVOKABLE QVariantList credits() const;
    /// Voller Lizenztext („MIT“, „OFL“, „Apache“, „LGPL“, „GPL“) mit Urheberzeile davor.
    Q_INVOKABLE QString text(const QString &file, const QString &copyright = {}) const;
};
