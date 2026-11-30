// Runde Auswahl mit Beschriftung; ausgewählt morpht sie zum Keks mit Ring (M3 Expressive).
// Zwei Farben: links/rechts geteilt (z. B. „Automatisch“: hell | dunkel).

import QtQuick
import M3E

M3Pressable {
    id: choice

    property string label
    property color color
    property color secondColor: "transparent"
    property bool hasSecondColor: false
    property bool selected: false

    // Formen der M3E-Bibliothek: 0 Kreis, 13 Keks
    readonly property int cookie: 13

    implicitWidth: 88
    implicitHeight: 72 + 8 + caption.implicitHeight
    haptic: M3Platform.Selection
    accessibleName: label
    Accessible.selected: selected

    M3MorphShape {
        anchors.horizontalCenter: parent.horizontalCenter
        width: 72
        height: 72
        index: choice.selected ? choice.cookie : 0
        color: choice.color
        secondColor: choice.hasSecondColor ? choice.secondColor : "transparent"
        ringColor: choice.selected ? M3Theme.colors["primary"] : "transparent"
        ringWidth: 3
        ringGap: 4
    }

    Text {
        id: caption
        y: 80
        width: parent.width
        text: choice.label
        horizontalAlignment: Text.AlignHCenter
        elide: Text.ElideRight
        maximumLineCount: 1
        color: choice.selected ? M3Theme.colors["on-surface"] : M3Theme.colors["on-surface-variant"]
        font: M3Fonts.type(M3Fonts.LabelLarge, choice.selected)
    }
}
