// Dreistufiges Zieh-Sheet (zu / angedeutet / ganz offen) mit Einrast-Anschlag, Haptik und Feder –
// Vorbild Google-Rechner-Verlauf. Zustand und Entscheidungen in Rust (native/src/m3e/motion.rs, `Sheet`);
// hier nur die Feder (Bildtakt), Haptik und die Anbindung an QML.
//
// QML:
//   M3StagedSheet { id: sheet; travel: höhe - griff; peekHeight: 140 }
//   DragHandler { yAxis.enabled: true; xAxis.enabled: false
//                 onActiveChanged: active ? sheet.startDrag() : sheet.endDrag(centroid.velocity.y)
//                 onTranslationChanged: sheet.dragTo(translation.y) }
//   y: sheet.progress * sheet.travel

#pragma once

#include "spring.h"

#include <QObject>
#include <QtQml/qqmlregistration.h>

struct M3eSheet;

class M3StagedSheet : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    Q_PROPERTY(Stage stage READ stage WRITE setStage NOTIFY stageChanged)
    Q_PROPERTY(bool open READ open NOTIFY stageChanged)
    Q_PROPERTY(bool dragging READ dragging NOTIFY draggingChanged)
    /// Bewegt sich gerade (Finger oder Feder)? Inhalte können ihr Layout so lange festhalten.
    Q_PROPERTY(bool moving READ moving NOTIFY movingChanged)
    /// Fortschritt 0 … 1 (Feder oder Finger).
    Q_PROPERTY(double progress READ progress NOTIFY progressChanged)
    /// Gesamter Ziehweg in Pixeln.
    Q_PROPERTY(double travel READ travel WRITE setTravel NOTIFY travelChanged)
    /// Höhe der angedeuteten Stufe in Pixeln.
    Q_PROPERTY(double peekHeight READ peekHeight WRITE setPeekHeight NOTIFY travelChanged)
    /// Anteil der angedeuteten Stufe am Ziehweg (0 … 1).
    Q_PROPERTY(double peekShare READ peekShare NOTIFY travelChanged)
    Q_PROPERTY(bool haptic MEMBER m_haptic NOTIFY hapticChanged)
    /// Mit angedeuteter Stufe (sonst nur zu und ganz offen).
    Q_PROPERTY(bool peekEnabled READ peekEnabled WRITE setPeekEnabled NOTIFY hapticChanged)

public:
    enum Stage { Closed, Peek, Open };
    Q_ENUM(Stage)

    explicit M3StagedSheet(QObject *parent = nullptr);
    ~M3StagedSheet() override;

    Stage stage() const;
    void setStage(Stage stage);
    bool open() const { return stage() != Closed; }
    bool dragging() const;
    bool moving() const { return dragging() || m_spring.running(); }
    double progress() const;
    double travel() const;
    void setTravel(double travel);
    double peekHeight() const;
    void setPeekHeight(double height);
    bool peekEnabled() const;
    void setPeekEnabled(bool enabled);
    double peekShare() const;

    /// Kurzform zum Öffnen oder Schließen.
    Q_INVOKABLE void show(bool open) { setStage(open ? Open : Closed); }
    Q_INVOKABLE void startDrag();
    /// Finger um `translation` Pixel seit dem Start verschoben (nach unten positiv).
    Q_INVOKABLE void dragTo(double translation);
    /// Losgelassen mit `velocity` Pixeln je Sekunde (nach unten positiv).
    Q_INVOKABLE void endDrag(double velocity);

signals:
    void stageChanged();
    void draggingChanged();
    void movingChanged();
    void progressChanged();
    void travelChanged();
    void hapticChanged();

private:
    void haptic();

    M3eSheet *m_sheet;
    bool m_haptic = true;
    M3Spring m_spring{M3Spring::DefaultSpatial, 0};
};
