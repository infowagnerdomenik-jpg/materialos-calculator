// Skalierbare Raster-Taste (M3 Expressive): rund bzw. Pille, beim Drücken mit schneller Feder eckiger.
// Schrift und Symbol passen sich der Zellengröße an – für Tastenfelder (Rechner, PIN, Wähltastatur).

import QtQuick
import M3E

M3Pressable {
    id: key

    enum Style { Surface, Tonal, PrimaryContainer, Tertiary, Primary }

    property string label: ""
    /// Material-Symbol statt Text (z. B. `backspace`).
    property string icon: ""
    property int style: M3PadKey.Style.Surface

    readonly property var c: M3Theme.colors
    readonly property real shortest: Math.min(width, height)
    /// Schrift relativ zur Zelle (Höhe 45 %, Breite 40 %), Symbole 85 % davon.
    readonly property real fontSize: Math.max(1, Math.min(height * 0.45, width * 0.40))

    accessibleName: label

    readonly property var colors: {
        if (!interactive)
            return {bg: M3Theme.alpha(c["on-surface"], 0.12), fg: M3Theme.alpha(c["on-surface"], 0.38)}
        switch (style) {
        case M3PadKey.Style.Tonal: return {bg: c["secondary-container"], fg: c["on-secondary-container"]}
        case M3PadKey.Style.PrimaryContainer: return {bg: c["primary-container"], fg: c["on-primary-container"]}
        case M3PadKey.Style.Tertiary: return M3Theme.dark ? {bg: c["tertiary"], fg: c["on-tertiary"]} : {bg: c["tertiary-container"], fg: c["on-tertiary-container"]}
        case M3PadKey.Style.Primary: return {bg: c["primary"], fg: c["on-primary"]}
        }
        return {bg: c["surface-container-high"], fg: c["on-surface"]}
    }

    M3Spring {
        id: press
        kind: M3Spring.FastSpatial
        target: key.pressed ? 1 : 0
    }

    // rund → gedrückt 28 % der kürzeren Seite
    readonly property real radius: Math.max(0, shortest / 2 + (shortest * 0.28 - shortest / 2) * press.value)

    Rectangle {
        anchors.fill: parent
        radius: key.radius
        color: key.colors.bg
    }
    Rectangle {
        anchors.fill: parent
        radius: key.radius
        color: M3Theme.alpha(key.colors.fg, key.stateLayer)
    }
    Rectangle {
        visible: key.focused
        anchors.fill: parent
        anchors.margins: -3.5
        radius: key.radius + 3.5
        color: "transparent"
        border.width: 3
        border.color: key.c["secondary"]
    }

    M3Icon {
        visible: key.icon !== ""
        anchors.centerIn: parent
        width: key.fontSize * 0.85
        height: width
        name: key.icon
        color: key.colors.fg
    }

    Text {
        visible: key.icon === ""
        anchors.fill: parent
        anchors.leftMargin: 6
        anchors.rightMargin: 6
        text: key.label
        color: key.colors.fg
        font: M3Fonts.type(M3Fonts.HeadlineLarge, false, key.fontSize)
        fontSizeMode: Text.HorizontalFit
        minimumPixelSize: 6
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideNone
    }
}
