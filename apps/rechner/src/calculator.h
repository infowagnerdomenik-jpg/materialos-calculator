// Qt-Brücke zum Rechner (App-Logik in Rust: native/src/rechner). Hier steht keine Rechnerlogik – nur
// Weiterreichen an Rust, Signale für QML und das Nachrechnen endloser Stellen in einem Hintergrund-Thread
// (Qt-Threads, damit die Oberfläche flüssig bleibt).
//
// Alle Texte sind intern geschrieben (`,` Dezimalzeichen, `.` Tausendertrennung) und ohne Sprache;
// Fehler kommen als Kennung (errorId). Die Oberfläche übersetzt beides.

#pragma once

#include <QObject>
#include <QVariantList>
#include <QVariantMap>
#include <QtQml/qqmlregistration.h>

struct App;

class Calculator : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString expression READ expression NOTIFY changed)
    Q_PROPERTY(int cursor READ cursor NOTIFY changed)
    Q_PROPERTY(bool showsResult READ showsResult NOTIFY changed)
    Q_PROPERTY(QString errorId READ errorId NOTIFY changed)
    Q_PROPERTY(bool hasError READ hasError NOTIFY changed)
    Q_PROPERTY(bool degrees READ degrees NOTIFY changed)
    Q_PROPERTY(bool inverse READ inverse NOTIFY changed)
    Q_PROPERTY(QString displayText READ displayText NOTIFY changed)
    Q_PROPERTY(QString preview READ preview NOTIFY changed)
    Q_PROPERTY(QString lastExpression READ lastExpression NOTIFY changed)
    /// Ergebnis mit vielen Stellen, solange es angezeigt wird und nicht endet: {negative, integer, fraction} oder null.
    Q_PROPERTY(QVariant resultDigits READ resultDigitsVariant NOTIFY changed)
    /// Vorschau als endlose Zahl oder null (dann `preview` als Text zeigen).
    Q_PROPERTY(QVariant previewDigits READ previewDigitsVariant NOTIFY changed)
    /// Verlauf, neuester zuerst: [{expression, result, time}].
    Q_PROPERTY(QVariantList history READ historyVariant NOTIFY historyChanged)
    Q_PROPERTY(bool historyEmpty READ historyEmpty NOTIFY historyChanged)
    /// Zahlenspeicher (MS/M+/M−) in interner Schreibweise; leer = nichts gespeichert.
    Q_PROPERTY(QString memory READ memory NOTIFY memoryChanged)

public:
    explicit Calculator(QObject *parent = nullptr);
    ~Calculator() override;

    QString expression() const { return text(0); }
    int cursor() const { return int(number(0)); }
    bool showsResult() const { return number(1) != 0; }
    QString errorId() const { return text(3); }
    bool hasError() const { return number(2) != 0; }
    bool degrees() const { return number(3) != 0; }
    bool inverse() const { return number(4) != 0; }
    QString displayText() const { return text(1); }
    QString preview() const { return text(2); }
    QString lastExpression() const { return text(4); }
    QString memory() const { return text(5); }
    bool historyEmpty() const { return number(6) == 0; }

    Q_INVOKABLE QString copyValue() const { return text(6); }
    /// Ausdruck für die Anzeige: Tausendertrennung, lange Zahlen gekürzt (`3,141592…`).
    Q_INVOKABLE QString group(const QString &text) const;

    Q_INVOKABLE void load();
    Q_INVOKABLE void setCursor(int position) { act(7, {}, position); }
    Q_INVOKABLE void moveCursor(int direction) { act(8, {}, direction); }
    Q_INVOKABLE void type(const QString &token, bool isOperator = false) { act(isOperator ? 2 : 1, token); }
    Q_INVOKABLE void toggleParenthesis() { act(3); }
    Q_INVOKABLE void backspace() { act(4); }
    Q_INVOKABLE void clear() { act(5); }
    Q_INVOKABLE void equals() { act(6); }
    Q_INVOKABLE void useHistoryResult(int index) { act(9, {}, index); }
    Q_INVOKABLE void clearHistory() { act(10); }
    Q_INVOKABLE void toggleDegrees() { act(11); }
    Q_INVOKABLE void toggleInverse() { act(12); }
    Q_INVOKABLE void memoryStore(const QString &value) { act(13, value); }
    Q_INVOKABLE void memoryAdd(const QString &value) { act(14, value); }
    Q_INVOKABLE void memorySubtract(const QString &value) { act(15, value); }
    Q_INVOKABLE void memoryClear() { act(16); }
    Q_INVOKABLE void memoryRecall() { act(17); }
    /// Rechenzeichen; nach „=“ mit endlosem Ergebnis oder bei gewischter Vorschau (`scrolled`) geht es mit der
    /// gezeigten Zahl `precise` samt allen berechneten Stellen weiter.
    Q_INVOKABLE void typeOperatorPrecise(const QString &op, const QString &precise, bool scrolled)
    {
        act(19, op + QChar(0x1f) + precise, scrolled ? 1 : 0);
    }
    /// Text aus der Zwischenablage an der Cursorstelle einfügen; Rust übersetzt ihn (Schreibweise der
    /// Sprache: `decimal`, `group`) in die Schreibweise des Rechners.
    Q_INVOKABLE void paste(const QString &decimal, const QString &group, const QString &text)
    {
        act(20, decimal + QChar(0x1f) + group + QChar(0x1f) + text);
    }
    /// Anzeige-Plan (Rust: native/src/rechner/display.rs): was wo wie groß steht.
    /// `mode` 0 Hoch · 1 Quer · 2 kompakt; Größen in px; `digitEm` Breite einer Tabellenziffer.
    Q_INVOKABLE QVariantMap displayPlan(int mode, double width, double height, double digitEm, bool hasPreview, bool endless, int resultLength) const;
    /// Mindestens `count` Nachkommastellen nachladen (beim Wischen).
    Q_INVOKABLE void requestMoreDigits(int count);
    /// Wie requestMoreDigits, für die Vorschau.
    Q_INVOKABLE void requestMorePreviewDigits(int count);

signals:
    void changed();
    void memoryChanged();
    void historyChanged();

private:
    QString text(unsigned field, unsigned index = 0) const;
    qint64 number(unsigned field, unsigned index = 0) const;
    /// Aktion in Rust ausführen und die gemeldeten Änderungen weitergeben.
    void act(unsigned action, const QString &arg = {}, qint64 n = 0);
    void apply(unsigned flags);

    /// Offene Aufträge für endlose Stellen aus Rust holen und im Hintergrund rechnen (native/src/rechner/digits.rs).
    void runJobs();
    /// Endlose Stellen (`kind` 0 Ergebnis · 1 Vorschau) als `{negative, integer, fraction}` – oder leer.
    QVariant digitsVariant(unsigned kind) const;
    QVariant resultDigitsVariant() const { return digitsVariant(0); }
    QVariant previewDigitsVariant() const { return digitsVariant(1); }
    QVariantList historyVariant() const;

    App *m_app = nullptr;
};
