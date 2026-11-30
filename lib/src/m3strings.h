// Qt-Brücke zu den Sprachen (Logik in Rust: native/src/m3e/strings.rs). Hier nur: Sprachdateien aus den
// Ressourcen lesen und an Rust geben, Systemsprache (Android/Qt), qsTr-Übersetzer und retranslate().
//
// Sprachen wie in m3e: jede Sprache ist eine Textdatei (`sprachen/<tag>.txt`), Englisch ist die Grundsprache.
// Die Dateien sind dieselben wie in m3e (Bibliothek: m3e/packages/m3e/sprachen, App: <app>/sprachen);
// gleiche Schlüssel in der App überschreiben die der Bibliothek.
//
// QML nutzt `qsTr("schlüssel")`: Ein eigener QTranslator liefert die Texte aus den Dateien, und beim
// Sprachwechsel baut `retranslate()` alle Texte neu – ohne dass Bindungen etwas davon wissen müssen.
// Platzhalter: `M3Strings.fill(qsTr("copied"), {value: x})`. Mehrzahl: `M3Strings.plural(...)`.
//
// Zahlen: intern ist `,` das Dezimalzeichen und `.` die Tausendertrennung; `localize()` macht daraus
// die Schreibweise der Sprache (`@decimal`, `@group`, `@grouping = indian`).

#pragma once

#include <QObject>
#include <QStringList>
#include <QVariantList>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

class QQmlEngine;
class QJSEngine;
class M3Translator;

class M3Strings : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(QString tag READ tag NOTIFY languageChanged)
    Q_PROPERTY(QString decimal READ decimal NOTIFY languageChanged)
    Q_PROPERTY(QString group READ group NOTIFY languageChanged)
    Q_PROPERTY(bool rtl READ rtl NOTIFY languageChanged)

public:
    static M3Strings *instance();
    static M3Strings *create(QQmlEngine *engine, QJSEngine *);

    QString tag() const { return get(0); }
    QString decimal() const { return get(1); }
    QString group() const { return get(2); }
    bool rtl() const { return !get(3).isEmpty(); }

    /// Text zu `key` mit `{name}`-Platzhaltern; unbekannt → Englisch → der Schlüssel selbst.
    Q_INVOKABLE QString t(const QString &key, const QVariantMap &args = {}) const;
    /// Platzhalter in einem schon übersetzten Text ersetzen.
    Q_INVOKABLE QString fill(const QString &text, const QVariantMap &args) const;
    /// Mehrzahl: `key.<kategorie>`, sonst `key.other`, sonst `key`; `{count}` wird eingesetzt.
    Q_INVOKABLE QString plural(const QString &key, double count, const QVariantMap &args = {}) const;
    /// Text oder leer, wenn es ihn nicht gibt (für den Übersetzer).
    QString lookup(const QString &key) const;

    /// Alle Sprachen als [{tag, name}], nach Namen sortiert.
    Q_INVOKABLE QVariantList languages() const;
    /// Gewählte Sprache (leer = Systemsprache). Android 13+: die App-Sprache des Systems.
    Q_INVOKABLE QString chosenLanguage() const;
    /// Sprache setzen (leer = Systemsprache). Android 13+: über die App-Sprache des Systems.
    Q_INVOKABLE void setLanguage(const QString &tag);

    // ── Zahlen und Daten ──
    Q_INVOKABLE QString localize(const QString &internal) const;
    /// Cursor im lokalisierten Text zu einer Position ohne Tausendertrennung – und zurück.
    Q_INVOKABLE int displayCursor(const QString &localized, int rawCursor) const;
    Q_INVOKABLE int rawCursor(const QString &localized, int displayPosition) const;
    /// „Heute“, „Gestern“, „Früher“ (epochMs ≤ 0) oder Datum in der Sprache.
    Q_INVOKABLE QString relativeDayLabel(double epochMs) const;

    /// Einmal beim Start: Sprache wählen und den Übersetzer anmelden.
    void apply();

signals:
    void languageChanged();

protected:
    bool eventFilter(QObject *watched, QEvent *event) override;

private:
    explicit M3Strings(QObject *parent = nullptr);
    ~M3Strings() override;
    QStringList available() const;
    QString get(unsigned field) const;
    QString resolve(const QStringList &locales) const;
    /// Sprache wählen (leer = gewählte bzw. Systemsprache) und Texte neu laden.
    void select(const QString &tag, bool force);

    struct Strings *m_strings = nullptr;
    M3Translator *m_translator = nullptr;
    QQmlEngine *m_engine = nullptr;
};
