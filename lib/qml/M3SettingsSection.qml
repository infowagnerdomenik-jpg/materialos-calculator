// Abschnitt einer Einstellungsseite: Titel (primary) und Inhalt auf einer Fläche.
// bleed: Inhalt reicht bis an beide Ränder (z. B. waagerecht scrollende Reihe), nur der Titel ist eingerückt.

import QtQuick
import M3E

Item {
    id: section

    property string title: ""
    property bool bleed: false
    property bool groupFirst: true
    property bool groupLast: true
    default property alias content: body.data

    width: parent ? parent.width : 0
    implicitHeight: 20 + (title !== "" ? heading.implicitHeight + 16 : 0) + body.childrenRect.height + 20
    height: implicitHeight
    clip: bleed

    Rectangle {
        anchors.fill: parent
        color: M3Theme.colors["list-container"]
        topLeftRadius: section.groupFirst ? 20 : 4
        topRightRadius: section.groupFirst ? 20 : 4
        bottomLeftRadius: section.groupLast ? 20 : 4
        bottomRightRadius: section.groupLast ? 20 : 4
        antialiasing: true
    }

    Text {
        id: heading
        visible: section.title !== ""
        x: 20
        y: 20
        width: section.width - 40
        text: section.title
        color: M3Theme.colors["primary"]
        font: M3Fonts.type(M3Fonts.TitleMedium, true)
    }

    Item {
        id: body
        x: section.bleed ? 0 : 20
        y: 20 + (section.title !== "" ? heading.implicitHeight + 16 : 0)
        width: section.width - (section.bleed ? 0 : 40)
        height: childrenRect.height
    }
}
