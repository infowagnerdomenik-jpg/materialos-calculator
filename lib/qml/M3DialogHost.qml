// Dialog über der App (M3Ui.showDialog): Scrim, 28 Ecken, surface-container-high, 24 Innenabstand.
// blur: Die Dialogfläche zeichnet weich, was hinter ihr liegt; der Rest wird nur abgedunkelt.
// Der Blur ist vom ersten Bild an voll da (nur Tönung und Inhalt blenden ein), beim Schließen klingt er aus.

import QtQuick
import M3E

M3Overlay {
    id: host

    property Component content
    property var contentProperties: ({})
    property bool blur: false

    readonly property var c: M3Theme.colors
    readonly property real f: fade

    openKind: M3Spring.DefaultSpatial
    fadeKind: M3Spring.DefaultEffects

    Component.onCompleted: content.createObject(body, Object.assign({dialog: host}, contentProperties))

    Rectangle {
        anchors.fill: parent
        color: M3Theme.alpha(host.c["scrim"], 0.32 * host.f)
        MouseArea {
            anchors.fill: parent
            onClicked: host.close()
        }
    }

    Item {
        id: panel
        anchors.centerIn: parent
        // M3: höchstens 560 breit, 24 Abstand zum Fensterrand
        width: Math.min(560, host.width - 48)
        height: body.childrenRect.height + 48
        scale: 0.9 + 0.1 * host.open

        // Klicks auf den Dialog schließen ihn nicht
        MouseArea { anchors.fill: parent }

        M3BlurSurface {
            anchors.fill: parent
            visible: host.blur
            blurEnabled: host.blur
            radius: 28
            elevation: 3
            level: M3BlurSurface.Level.Strong
            color: host.c["surface-container-high"]
            tintAlpha: M3Theme.amoled ? 0.84 : 0.78
            fade: host.f
            blurAmount: host.closing ? host.f : 1
        }

        M3Shadow {
            anchors.fill: parent
            visible: !host.blur
            level: 3
            radius: 28
            strength: host.f
        }
        Rectangle {
            anchors.fill: parent
            visible: !host.blur
            radius: 28
            color: host.c["surface-container-high"]
            opacity: host.f
        }

        Item {
            id: body
            x: 24
            y: 24
            width: panel.width - 48
            height: childrenRect.height
            opacity: host.f
        }
    }
}
