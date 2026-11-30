// Griffleiste eines gestuften Sheets (Vorbild: Google-Rechner-Verlauf): Ziehgriff und optionaler Titel
// (z. B. „Aktueller Ausdruck“) auf surface. Blendet mit `progress` ein; bei 0 bleibt nur eine
// unsichtbare Tippfläche.

import QtQuick
import M3E

Item {
    id: bar

    property real progress: 0
    property string label: ""

    signal tapped()

    TapHandler {
        onTapped: bar.tapped()
    }

    Rectangle {
        anchors.fill: parent
        visible: bar.progress > 0
        opacity: bar.progress
        color: M3Theme.colors["surface"]

        M3DragHandle {
            anchors.horizontalCenter: parent.horizontalCenter
            y: 10
        }

        Text {
            visible: bar.label !== ""
            x: 24
            y: 26
            width: parent.width - 48
            text: bar.label
            color: M3Theme.colors["on-surface"]
            font: M3Fonts.type(M3Fonts.TitleMedium)
            elide: Text.ElideRight
        }
    }
}
