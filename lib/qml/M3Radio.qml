// Optionsfeld (M3): Ring 18, Punkt 10 mit Feder, Zustandsebene 40.

import QtQuick
import M3E

M3Pressable {
    id: radio

    property bool checked: false

    readonly property var c: M3Theme.colors
    readonly property color ring: interactive ? (checked ? c["primary"] : c["on-surface-variant"]) : M3Theme.alpha(c["on-surface"], 0.38)

    implicitWidth: 40
    implicitHeight: 40
    Accessible.role: Accessible.RadioButton
    Accessible.checked: checked

    M3Spring { id: dot; kind: M3Spring.FastSpatial; target: radio.checked ? 1 : 0 }

    Rectangle {
        anchors.centerIn: parent
        width: 40
        height: 40
        radius: 20
        color: M3Theme.alpha(radio.checked ? radio.c["primary"] : radio.c["on-surface"], radio.interactive ? radio.stateLayer : 0)
        border.width: radio.focused ? 3 : 0
        border.color: radio.c["secondary"]
    }
    Rectangle {
        anchors.centerIn: parent
        width: 20
        height: 20
        radius: 10
        color: "transparent"
        border.width: 2
        border.color: radio.ring
    }
    Rectangle {
        anchors.centerIn: parent
        readonly property real d: 10 * Math.max(0, Math.min(1.2, dot.value))
        visible: d > 0.1
        width: d
        height: d
        radius: d / 2
        color: radio.ring
    }
}
