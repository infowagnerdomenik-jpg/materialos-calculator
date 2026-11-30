// Plattform: privater Datenordner, Haptik, Zwischenablage, Systemleisten, Zurück-Geste (Predictive Back).
//
// Android: Haptik und Systemleisten über JNI (QJniObject), Predictive Back über die kleine Java-Hülle
// `de.materialos.m3e.M3Back` (Android kennt dafür nur Java-Rückrufe); alles andere aus dem Rust-Kern.

#pragma once

#include <QObject>

#include <QWindow>
#include <QString>
#include <QtQml/qqmlregistration.h>

class QQmlEngine;
class QJSEngine;

class M3Platform : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(bool android READ android CONSTANT)
    Q_PROPERTY(bool desktop READ desktop CONSTANT)
    Q_PROPERTY(bool backEnabled READ backEnabled WRITE setBackEnabled NOTIFY backEnabledChanged)

public:
    /// Taktile Rückmeldung (wie Flutters HapticFeedback).
    enum Haptic { None, Selection, Light, Medium };
    Q_ENUM(Haptic)

    static M3Platform *instance();
    static M3Platform *create(QQmlEngine *, QJSEngine *);

    bool android() const;
    bool desktop() const { return !android(); }

    /// Privater Datenordner der App (Android: interner Speicher; sonst ~/.local/share/m3e wie bei m3e).
    static QString dataDir();

    Q_INVOKABLE void haptic(Haptic kind);
    Q_INVOKABLE void copy(const QString &text);
    Q_INVOKABLE QString clipboardText() const;

    /// Fenster angedockt (an Bildschirmrändern gekachelt, nicht maximiert)? Für den eigenen Fensterrahmen:
    /// dann eckig und ohne Schattenrand. Wayland: Zustand von KWin; sonst: liegt an zwei Rändern gegenüber an.
    Q_INVOKABLE bool windowTiled(QWindow *window) const;
    /// Eigener Fensterrahmen vorbereiten (Windows 11: Systemrundung und -rand aus, die App zeichnet selbst).
    Q_INVOKABLE void prepareFramelessWindow(QWindow *window) const;

    /// Status- und Navigationsleiste durchsichtig, Symbole hell (dunkles Design) oder dunkel.
    Q_INVOKABLE void setSystemBars(bool dark);
    /// Erstes fertiges Bild: Startbild ausblenden (einmalig).
    Q_INVOKABLE void firstFrameShown();

    /// Gibt es etwas zu schließen? Dann gehört die Zurück-Geste der App (sonst dem System: App verlassen).
    bool backEnabled() const { return m_backEnabled; }
    void setBackEnabled(bool enabled);

signals:
    void backEnabledChanged();
    /// Predictive Back (Android 14+): Geste beginnt (`left`: vom linken Rand), Fortschritt 0 … 1, Ende.
    void backStarted(bool left);
    void backProgressed(double progress);
    void backCancelled();
    /// Zurück ausgelöst (Taste, Geste losgelassen).
    void backInvoked();

private:
    explicit M3Platform(QObject *parent = nullptr);
    void registerNatives();

    bool m_backEnabled = false;
};
