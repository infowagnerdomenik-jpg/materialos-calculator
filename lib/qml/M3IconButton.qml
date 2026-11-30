// Icon-Button (M3 Expressive): Stile standard/filled/tonal/outlined, Größe XS–XL, beim Drücken eckiger
// (Feder), Umschalter. Maße aus dem Rust-Kern.

import QtQuick
import M3E

M3Pressable {
    id: button

    enum Style { Standard, Filled, Tonal, Outlined }

    property string icon
    property int style: M3IconButton.Style.Standard
    /// 0 XS … 4 XL
    property int size: 1
    property bool square: false
    /// Umschalter: null = keiner
    property var selected: null
    property string tooltip: ""

    readonly property var c: M3Theme.colors
    readonly property var m: M3Theme.iconButtonMetrics(size)
    readonly property bool toggle: selected !== null && selected !== undefined
    readonly property bool sel: toggle && selected === true

    implicitWidth: m.standard
    implicitHeight: m.height
    accessibleName: tooltip

    readonly property var colors: {
        let bg = null, fg = sel ? c["primary"] : c["on-surface-variant"], outline = null
        switch (style) {
        case M3IconButton.Style.Filled:
            if (toggle && !sel) { bg = c["surface-container"]; fg = c["on-surface-variant"] } else { bg = c["primary"]; fg = c["on-primary"] }
            break
        case M3IconButton.Style.Tonal:
            if (toggle && !sel) { bg = c["secondary-container"]; fg = c["on-secondary-container"] }
            else { bg = toggle ? c["secondary"] : c["secondary-container"]; fg = toggle ? c["on-secondary"] : c["on-secondary-container"] }
            break
        case M3IconButton.Style.Outlined:
            if (sel) { bg = c["inverse-surface"]; fg = c["inverse-on-surface"] } else { fg = c["on-surface-variant"]; outline = c["outline-variant"] }
            break
        }
        if (!interactive) {
            bg = bg === null ? null : M3Theme.alpha(c["on-surface"], 0.10)
            fg = M3Theme.alpha(c["on-surface"], 0.38)
            outline = outline === null ? null : M3Theme.alpha(c["on-surface"], 0.12)
        }
        return {bg: bg === null ? "transparent" : bg, fg: fg, outline: outline === null ? "transparent" : outline, hasOutline: outline !== null}
    }

    M3Spring {
        id: press
        kind: M3Spring.FastSpatial
        target: button.pressed ? 1 : 0
    }

    readonly property real round: height / 2
    readonly property real restRadius: (toggle && sel ? !square : square) ? m.squareRadius : round
    readonly property real radius: Math.min(round, restRadius + (m.pressedRadius - restRadius) * press.value)

    // Fläche mit Zustandsebene und Fokusring
    Rectangle {
        anchors.fill: parent
        radius: button.radius
        color: button.colors.bg
        border.width: button.colors.hasOutline ? button.m.outline : 0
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

    M3Icon {
        anchors.centerIn: parent
        width: button.m.icon
        height: button.m.icon
        name: button.icon
        color: button.colors.fg
        fill: button.sel
    }
}
