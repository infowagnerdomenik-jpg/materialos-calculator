// Schalter (M3): Spur 52 × 32, Griff 16 (aus) / 24 (an) / 28 (gedrückt), alles mit Feder.

import QtQuick
import M3E

M3Pressable {
    id: sw

    property bool checked: false
    signal toggled(bool value)

    readonly property var c: M3Theme.colors
    readonly property real k: Math.max(0, Math.min(1, pos.value))

    implicitWidth: 52
    implicitHeight: 32
    accessibleName: ""
    Accessible.role: Accessible.CheckBox
    Accessible.checked: checked
    onClicked: toggled(!checked)

    M3Spring { id: pos; kind: M3Spring.FastSpatial; target: sw.checked ? 1 : 0 }
    M3Spring { id: grow; kind: M3Spring.FastSpatial; target: sw.pressed ? 1 : 0 }

    readonly property real base: 16 + 8 * k
    readonly property real diameter: base + (28 - base) * grow.value
    readonly property real cx: 16 + 20 * pos.value

    Rectangle {
        anchors.fill: parent
        radius: height / 2
        color: sw.interactive ? M3Theme.lerp(sw.c["surface-container-highest"], sw.c["primary"], sw.k)
                              : (sw.checked ? M3Theme.alpha(sw.c["on-surface"], 0.12) : M3Theme.alpha(sw.c["surface-container-highest"], 0.12))
        border.width: 2
        border.color: M3Theme.alpha(sw.interactive ? sw.c["outline"] : M3Theme.alpha(sw.c["on-surface"], 0.12), 1 - sw.k)
    }
    // Zustandsebene um den Griff
    Rectangle {
        x: sw.cx - 20
        y: sw.height / 2 - 20
        width: 40
        height: 40
        radius: 20
        color: M3Theme.alpha(sw.checked ? sw.c["primary"] : sw.c["on-surface"], sw.interactive ? sw.stateLayer : 0)
    }
    Rectangle {
        visible: sw.focused
        anchors.fill: parent
        anchors.margins: -3.5
        radius: height / 2
        color: "transparent"
        border.width: 3
        border.color: sw.c["secondary"]
    }
    Rectangle {
        x: sw.cx - sw.diameter / 2
        y: sw.height / 2 - sw.diameter / 2
        width: sw.diameter
        height: sw.diameter
        radius: sw.diameter / 2
        color: !sw.interactive ? (sw.checked ? sw.c["surface"] : M3Theme.alpha(sw.c["on-surface"], 0.38))
                               : M3Theme.lerp(sw.c["outline"], sw.c["on-primary"], sw.k)
    }
}
