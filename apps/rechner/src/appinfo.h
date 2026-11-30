// Angaben über die App (für „Über die App“).

#pragma once

#include <QObject>
#include <QtQml/qqmlregistration.h>

class AppInfo : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString version READ version CONSTANT)

public:
    using QObject::QObject;
    /// Version und Build-Nummer (setzt CMake beim Bauen).
    QString version() const { return QStringLiteral(RECHNER_VERSION " (" RECHNER_BUILD ")"); }
};
