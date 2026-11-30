// Listeneintrag: Icon, Titel, Untertitel, Zusatz rechts (`trailing`). Rundung je nach Lage in der Gruppe.

import QtQuick
import M3E

Item {
    id: row

    property string title
    property string subtitle: ""
    property string icon: ""
    property bool selected: false
    property bool clickable: false
    property alias trailing: trailingBox.data
    property bool groupFirst: true
    property bool groupLast: true

    signal clicked()

    readonly property var c: M3Theme.colors
    readonly property color bg: selected ? c["list-selected"] : c["list-container"]
    readonly property color fg: selected ? c["on-list-selected"] : c["on-surface"]
    readonly property color fgVar: selected ? c["on-list-selected"] : c["on-surface-variant"]

    width: parent ? parent.width : 0
    implicitHeight: Math.max(32, texts.implicitHeight, trailingBox.childrenRect.height) + 24
    height: implicitHeight

    Rectangle {
        id: shape
        anchors.fill: parent
        color: row.bg
        topLeftRadius: row.groupFirst ? 20 : 4
        topRightRadius: row.groupFirst ? 20 : 4
        bottomLeftRadius: row.groupLast ? 20 : 4
        bottomRightRadius: row.groupLast ? 20 : 4
        antialiasing: true

        Rectangle {
            anchors.fill: parent
            topLeftRadius: shape.topLeftRadius
            topRightRadius: shape.topRightRadius
            bottomLeftRadius: shape.bottomLeftRadius
            bottomRightRadius: shape.bottomRightRadius
            color: M3Theme.alpha(row.c["on-surface"], press.stateLayer)
        }
    }

    M3Pressable {
        id: press
        anchors.fill: parent
        interactive: row.clickable
        haptic: M3Platform.Selection
        accessibleName: row.title
        onClicked: row.clicked()
    }

    M3Icon {
        id: leading
        visible: row.icon !== ""
        x: 16
        anchors.verticalCenter: parent.verticalCenter
        width: 24
        height: 24
        name: row.icon
        color: row.fgVar
    }

    Column {
        id: texts
        anchors.verticalCenter: parent.verticalCenter
        anchors.left: parent.left
        anchors.leftMargin: row.icon !== "" ? 56 : 16
        anchors.right: trailingBox.left
        anchors.rightMargin: trailingBox.childrenRect.width > 0 ? 8 : 0

        Text {
            width: parent.width
            text: row.title
            color: row.fg
            font: M3Fonts.type(M3Fonts.BodyLarge)
            wrapMode: Text.Wrap
        }
        Text {
            visible: row.subtitle !== ""
            width: parent.width
            text: row.subtitle
            color: row.fgVar
            font: M3Fonts.type(M3Fonts.BodyMedium)
            wrapMode: Text.Wrap
        }
    }

    Item {
        id: trailingBox
        anchors.right: parent.right
        anchors.rightMargin: 16
        anchors.verticalCenter: parent.verticalCenter
        width: childrenRect.width
        height: childrenRect.height
    }
}
