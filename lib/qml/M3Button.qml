// Button (M3 Expressive): Stile filled/tonal/outlined/text, Größe XS–XL, beim Drücken eckiger (Feder).

import QtQuick
import M3E

M3Pressable {
    id: button

    enum Style { Elevated, Filled, Tonal, Outlined, Text }

    property string label
    property int style: M3Button.Style.Filled
    /// 0 XS … 4 XL
    property int size: 1

    readonly property var c: M3Theme.colors
    readonly property var m: M3Theme.buttonMetrics(size)
    readonly property var colors: {
        if (!interactive)
            return {bg: style === M3Button.Style.Text || style === M3Button.Style.Outlined ? "transparent" : M3Theme.alpha(c["on-surface"], 0.10),
                    fg: M3Theme.alpha(c["on-surface"], 0.38), outline: M3Theme.alpha(c["on-surface"], 0.12)}
        switch (style) {
        case M3Button.Style.Elevated: return {bg: c["surface-container-low"], fg: c["primary"], outline: "transparent"}
        case M3Button.Style.Filled: return {bg: c["primary"], fg: c["on-primary"], outline: "transparent"}
        case M3Button.Style.Tonal: return {bg: c["secondary-container"], fg: c["on-secondary-container"], outline: "transparent"}
        case M3Button.Style.Outlined: return {bg: "transparent", fg: c["on-surface-variant"], outline: c["outline-variant"]}
        }
        return {bg: "transparent", fg: c["primary"], outline: "transparent"}
    }

    implicitHeight: m.height
    implicitWidth: caption.implicitWidth + 2 * m.padding
    accessibleName: label

    M3Spring { id: press; kind: M3Spring.FastSpatial; target: button.pressed ? 1 : 0 }
    readonly property real radius: Math.min(height / 2, height / 2 + (m.pressedRadius - height / 2) * press.value)

    Rectangle {
        anchors.fill: parent
        radius: button.radius
        color: button.colors.bg
        border.width: button.style === M3Button.Style.Outlined ? button.m.outline : 0
        border.color: button.colors.outline
    }
    Rectangle {
        anchors.fill: parent
        radius: button.radius
        color: M3Theme.alpha(button.colors.fg, button.stateLayer)
    }
    Rectangle {
        visible: button.focused
        anchors.fill: parent
        anchors.margins: -3.5
        radius: button.radius + 3.5
        color: "transparent"
        border.width: 3
        border.color: button.c["secondary"]
    }
    Text {
        id: caption
        anchors.centerIn: parent
        text: button.label
        color: button.colors.fg
        font: M3Fonts.type(button.size <= 1 ? M3Fonts.LabelLarge : (button.size === 2 ? M3Fonts.TitleMedium : (button.size === 3 ? M3Fonts.HeadlineSmall : M3Fonts.HeadlineLarge)))
    }
}
