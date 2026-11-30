// Snackbar (M3): kurze Rückmeldung unten (inverse-surface, 4 Ecken, Elevation 3), gleitet mit Feder ein
// und verschwindet nach `duration`. Eine neue Snackbar ersetzt die alte sofort.

import QtQuick
import M3E

M3Overlay {
    id: host

    property string text
    property int duration: 4000

    readonly property var c: M3Theme.colors

    // Eine Snackbar ist nur eine Rückmeldung: „Zurück“ gehört weiter der Seite darunter (wie Android).
    closesOnBack: false
    // Berührungen gehen durch, außer auf der Snackbar selbst
    enabled: false
    onClosed: {
        if (M3Ui.snackbar === host)
            M3Ui.snackbar = null
    }

    /// Sofort weg (eine neue Snackbar kommt).
    function dismissNow() {
        host.destroy()
    }

    Timer {
        running: true
        interval: host.duration
        onTriggered: host.close()
    }

    Item {
        id: bar
        anchors.horizontalCenter: parent.horizontalCenter
        width: Math.min(560, host.width - 32, label.implicitWidth + 32)
        height: Math.max(48, label.implicitHeight + 24)
        y: host.height - 16 - M3Ui.insetBottom - height + 28 * (1 - host.open)
        opacity: host.fade

        M3Shadow {
            anchors.fill: parent
            level: 3
            radius: 4
        }
        Rectangle {
            anchors.fill: parent
            radius: 4
            color: host.c["inverse-surface"]
        }
        Text {
            id: label
            x: 16
            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, Math.min(560, host.width - 32) - 32)
            text: host.text
            color: host.c["inverse-on-surface"]
            font: M3Fonts.type(M3Fonts.BodyMedium)
            wrapMode: Text.Wrap
        }
    }
}
