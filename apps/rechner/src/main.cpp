// MaterialOS Rechner (Qt) – Material 3 Expressive nach Pixel-Rechner.
//
// Aufbau:
// * src/   Rechenkern-Anbindung (Rust), Zustand und Regeln, Verlauf speichern – ohne Oberfläche
// * qml/   Seite, Anzeige, Tastenfeld, Verlauf – nur aus der Bibliothek M3E (m3e-qt/lib)

#include "fonts.h"
#include "m3strings.h"
#include "theme.h"

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQmlExpression>
#include <QQuickItem>
#include <QIcon>
#include <QKeyEvent>
#include <QQuickWindow>
#ifdef M3E_TOUCH_TEST
#include <QTest>
#endif
#include <QTimer>
#include <QtQml/qqmlextensionplugin.h>

Q_IMPORT_QML_PLUGIN(M3EPlugin)

namespace {
/// Sucht ein Element im sichtbaren Baum (Loader-Inhalte hängen nicht im QObject-Baum).
QQuickItem *findItem(QQuickItem *item, const QString &name)
{
    if (item->objectName() == name)
        return item;
    for (QQuickItem *child : item->childItems()) {
        if (QQuickItem *found = findItem(child, name))
            return found;
    }
    return nullptr;
}
} // namespace

int main(int argc, char *argv[])
{
    QGuiApplication app(argc, argv);
#ifndef Q_OS_ANDROID
    // eigener Fensterrahmen (runde Ecken, Schatten): durchsichtiges Fenster
    QQuickWindow::setDefaultAlphaBuffer(true);
#endif
    QGuiApplication::setApplicationName(QStringLiteral("Rechner"));
    QGuiApplication::setOrganizationName(QStringLiteral("MaterialOS"));
    QGuiApplication::setDesktopFileName(QStringLiteral(RECHNER_DESKTOP_ID));
    // Fenster-Icon (rund wie auf Android): X11, Windows und Wayland (Qt übergibt es KWin direkt)
    // Mit festen Größen: Qt reicht das Icon unter Wayland als Bilder weiter (xdg-toplevel-icon) – ein SVG ohne
    // Größen käme bei KWin leer an, dann stünde dort ein allgemeines Icon.
    QIcon windowIcon;
    for (const int size : {16, 22, 24, 32, 48, 64, 96, 128, 256, 512})
        windowIcon.addFile(QStringLiteral(":/icon/rechner-rund.svg"), QSize(size, size));
    QGuiApplication::setWindowIcon(windowIcon);

    // Schrift, Sprache und Farben vor der ersten Zeile Oberfläche
    M3Fonts::instance();
    M3Strings::instance()->apply();
    M3Theme::instance();

    QQmlApplicationEngine engine;
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreationFailed, &app, [] { QCoreApplication::exit(1); }, Qt::QueuedConnection);
    engine.loadFromModule("Rechner", "Main");

#ifdef M3E_TOUCH_TEST
    // Prüfhilfe (nur Entwickler-Builds, nicht in Paketen; zum Testen ohne Bildschirm):
    //   M3E_SCRIPT='js'          führt nach dem Start JavaScript in der Rechnerseite aus (z. B. "calc.type('1')")
    //   M3E_WINDOW_SIZE=BxH      Fenstergröße
    //   M3E_SCREENSHOT=datei.png speichert danach ein Bild des Fensters und beendet (M3E_SCREENSHOT_DELAY=ms)
    const QString shot = qEnvironmentVariable("M3E_SCREENSHOT");
    if (!shot.isEmpty() && !engine.rootObjects().isEmpty()) {
        auto *window = qobject_cast<QQuickWindow *>(engine.rootObjects().constFirst());
        const QStringList size = qEnvironmentVariable("M3E_WINDOW_SIZE").split(QLatin1Char('x'));
        if (size.size() == 2)
            window->resize(size[0].toInt(), size[1].toInt());
        const QString script = qEnvironmentVariable("M3E_SCRIPT");
        QTimer::singleShot(500, &app, [window, script] {
            auto *page = findItem(window->contentItem(), QStringLiteral("calculatorPage"));
            if (page && !script.isEmpty()) {
                QQmlExpression expr(qmlContext(page), page, script);
                expr.evaluate();
                if (expr.hasError())
                    qWarning() << expr.error();
            }
        });
#ifdef M3E_TOUCH_TEST
        // M3E_TOUCH='x1,y1,x2,y2' wischt nach 1,2 s mit dem Finger von (x1,y1) nach (x2,y2), in 12 Schritten à 16 ms;
        // gleiche Punkte = 1 s lang drücken
        const QStringList touch = qEnvironmentVariable("M3E_TOUCH").split(QLatin1Char(','));
        if (touch.size() == 4) {
            QTimer::singleShot(1200, &app, [window, touch] {
                static QPointingDevice *device = QTest::createTouchDevice();
                const QPointF a(touch[0].toDouble(), touch[1].toDouble()), b(touch[2].toDouble(), touch[3].toDouble());
                QTest::touchEvent(window, device).press(0, a.toPoint(), window);
                if (a == b) { // gleiche Punkte: lang drücken (1 s, mit leichtem Zittern wie ein Finger)
                    for (int i = 0; i < 20; ++i) {
                        QTest::qWait(50);
                        QTest::touchEvent(window, device).move(0, (a + QPointF(i % 2, (i / 2) % 2)).toPoint(), window);
                    }
                    QTest::touchEvent(window, device).release(0, a.toPoint(), window);
                    return;
                }
                for (int i = 1; i <= 12; ++i) {
                    QTest::qWait(16);
                    QTest::touchEvent(window, device).move(0, (a + (b - a) * i / 12.0).toPoint(), window);
                }
                QTest::touchEvent(window, device).release(0, b.toPoint(), window);
            });
        }
#endif
#ifdef M3E_TOUCH_TEST
        // M3E_KEYS='12+3=' tippt nach 1,2 s auf der Tastatur (echte Tastenereignisse ans Fenster)
        const QString keys = qEnvironmentVariable("M3E_KEYS");
        if (!keys.isEmpty())
            QTimer::singleShot(1200, &app, [window, keys] {
                for (const QChar ch : keys) {
                    // Steuerzeichen \x01…\x1a (außer \b) = Strg+Buchstabe, z. B. \x16 = Strg+V
                    const ushort u = ch.unicode();
                    const bool ctrl = u >= 1 && u <= 26 && ch != QLatin1Char('\b');
                    const int key = ctrl ? Qt::Key_A + u - 1 : ch == QLatin1Char('\b') ? Qt::Key_Backspace : Qt::Key_unknown;
                    const auto mods = ctrl ? Qt::ControlModifier : Qt::NoModifier;
                    QKeyEvent press(QEvent::KeyPress, key, mods, QString(ch));
                    QKeyEvent release(QEvent::KeyRelease, key, mods, QString(ch));
                    QCoreApplication::sendEvent(window, &press);
                    QCoreApplication::sendEvent(window, &release);
                }
            });
#endif
        const int delay = qEnvironmentVariableIntValue("M3E_SCREENSHOT_DELAY");
        QTimer::singleShot(delay > 0 ? delay : 2000, &app, [window, shot] {
            window->grabWindow().save(shot);
            QCoreApplication::quit();
        });
    }
#endif
    return app.exec();
}
