// Textfeld (M3, umrandet): schwebende Beschriftung mit Feder, Kontur 1,2 → 2 beim Fokus (primary).

import QtQuick
import M3E

Item {
    id: field

    property string label
    property alias text: input.text
    signal submitted(string text)

    readonly property var c: M3Theme.colors
    readonly property bool focused: input.activeFocus
    readonly property color accent: focused ? c["primary"] : c["on-surface-variant"]

    implicitHeight: 56
    implicitWidth: 200

    M3Spring { id: up; kind: M3Spring.DefaultSpatial; target: field.focused || input.text !== "" ? 1 : 0 }
    M3Spring { id: focusSpring; kind: M3Spring.DefaultSpatial; target: field.focused ? 1 : 0 }

    Rectangle {
        anchors.fill: parent
        radius: 4
        color: M3Theme.alpha(field.c["primary"], 0.04 * focusSpring.value)
        border.width: 1.2 + 0.8 * focusSpring.value
        border.color: field.focused ? field.c["primary"] : field.c["outline"]
    }

    // Beschriftung: schwebt beim Fokus in den Rand (16 → 12, mit Aussparung in der Kontur)
    Rectangle {
        x: 12
        y: labelText.y + labelText.height / 2 - 1
        width: (labelText.implicitWidth + 8) * up.value
        height: 3
        color: field.c["list-container"]
        visible: up.value > 0.01
    }
    Text {
        id: labelText
        x: 16
        y: 18 + (-8 - 18) * up.value
        text: field.label
        color: field.accent
        font: M3Fonts.type(M3Fonts.BodyLarge, field.focused, 16 + (12 - 16) * up.value)
    }

    TextInput {
        id: input
        x: 16
        width: parent.width - 32
        anchors.verticalCenter: parent.verticalCenter
        color: field.c["on-surface"]
        font: M3Fonts.type(M3Fonts.BodyLarge)
        selectionColor: M3Theme.alpha(field.c["primary"], 0.28)
        selectedTextColor: field.c["on-surface"]
        cursorDelegate: Rectangle { width: 2; color: field.c["primary"] }
        selectByMouse: true
        clip: true
        onAccepted: {
            field.submitted(text)
            focus = false
        }
        onEditingFinished: if (!activeFocus) field.submitted(text)
    }
}
