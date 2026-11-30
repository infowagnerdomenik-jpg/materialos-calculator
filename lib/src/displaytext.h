// Großer Anzeige-Text (Rechner-Eingabe): schrumpft bei Überlänge in Stufen bis `minSize` und bricht erst
// dann um (`wrap`) – oder bleibt einzeilig und läuft links aus dem Bild, wobei der Cursor sichtbar bleibt
// (wie Google). Mit tippbarem Cursor. Wie M3DisplayText in m3e. Größenwahl, Verschiebung und Cursor rechnet
// Rust (native/src/m3e/text.rs); hier wird nur gemessen und gezeichnet.
//
// Höhe: `availableHeight` ist der Platz, den der Text höchstens bekommt; `implicitHeight` ist, was er
// davon braucht. Ist der umbrochene Text höher, bleibt das Ende (unten) sichtbar.

#pragma once

#include <QColor>
#include <QFont>
#include <QQuickPaintedItem>
#include <QTextLayout>
#include <QtQml/qqmlregistration.h>

#include <memory>

class M3DisplayText : public QQuickPaintedItem
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(QString text READ text WRITE setText NOTIFY changed)
    Q_PROPERTY(QFont font READ font WRITE setFont NOTIFY changed)
    Q_PROPERTY(QColor color MEMBER m_color NOTIFY changed)
    Q_PROPERTY(double maxSize MEMBER m_maxSize NOTIFY changed)
    Q_PROPERTY(double minSize MEMBER m_minSize NOTIFY changed)
    Q_PROPERTY(double absoluteMinSize MEMBER m_absoluteMinSize NOTIFY changed)
    Q_PROPERTY(double sizeStep MEMBER m_sizeStep NOTIFY changed)
    Q_PROPERTY(double lineHeight MEMBER m_lineHeight NOTIFY changed)
    Q_PROPERTY(double availableHeight MEMBER m_availableHeight NOTIFY changed)
    /// Bei `minSize` umbrechen (sonst einzeilig, links aus dem Bild).
    Q_PROPERTY(bool wrap MEMBER m_wrap NOTIFY changed)
    /// Cursor-Position im Text; −1 = kein Cursor.
    Q_PROPERTY(int cursor MEMBER m_cursor NOTIFY changed)
    Q_PROPERTY(QColor cursorColor MEMBER m_cursorColor NOTIFY changed)
    Q_PROPERTY(bool cursorVisible MEMBER m_cursorVisible NOTIFY changed)
    /// Aktuell gewählte Schriftgröße (Pixel).
    Q_PROPERTY(double fontSize READ fontSize NOTIFY laidOut)

public:
    explicit M3DisplayText(QQuickItem *parent = nullptr);

    QString text() const { return m_text; }
    void setText(const QString &text);
    QFont font() const { return m_font; }
    void setFont(const QFont &font);
    double fontSize() const { return m_size; }

    /// Textposition unter einem Punkt (für den Cursor).
    Q_INVOKABLE int positionAt(double x, double y);

    void paint(QPainter *painter) override;

signals:
    void changed();
    void laidOut();

protected:
    void geometryChange(const QRectF &newGeometry, const QRectF &oldGeometry) override;

private:
    void relayout();
    /// Legt den Text in `size` aus; `wrap` = mehrzeilig.
    void layoutAt(double size, bool wrap);
    int lines() const;
    double dy() const;
    void updateOffset();

    QString m_text;
    QFont m_font;
    QColor m_color = Qt::black, m_cursorColor = Qt::blue;
    double m_maxSize = 72, m_minSize = 36, m_absoluteMinSize = 16, m_sizeStep = 2, m_lineHeight = 1.15;
    double m_availableHeight = -1;
    int m_cursor = -1;
    bool m_cursorVisible = true;
    bool m_wrap = true;
    double m_dx = 0;
    double m_size = 0;
    std::unique_ptr<QTextLayout> m_layout;
    bool m_relayouting = false;
};
