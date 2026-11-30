// Gruppe von Einträgen: 2 Abstand, außen 20 und innen 4 gerundet (M3 Expressive), optional mit Titel.

import QtQuick
import M3E

Column {
    id: group

    property string title: ""
    default property alias items: list.data

    width: parent ? parent.width : 0
    spacing: 8

    Text {
        visible: group.title !== ""
        x: 16
        width: group.width - 32
        text: group.title
        color: M3Theme.colors["primary"]
        font: M3Fonts.type(M3Fonts.TitleSmall)
    }

    Column {
        id: list
        width: group.width
        spacing: 2

        function position() {
            const shown = []
            for (let i = 0; i < children.length; i++) {
                if (children[i].visible && children[i].groupFirst !== undefined)
                    shown.push(children[i])
            }
            for (let j = 0; j < shown.length; j++) {
                shown[j].groupFirst = j === 0
                shown[j].groupLast = j === shown.length - 1
            }
        }
        onChildrenChanged: position()
        Component.onCompleted: position()
    }
}
