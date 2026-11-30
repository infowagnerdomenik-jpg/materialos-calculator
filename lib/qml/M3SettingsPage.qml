// Gerüst einer Einstellungsseite: Zurück, großer Titel (wandert beim Scrollen in die Kopfleiste), Inhalt
// höchstens 760 breit. Inhalt als Kinder: `M3SettingsPage { title: …; M3Group { … } }`.

import QtQuick
import M3E

Item {
    id: page

    property string title
    default property alias content: column.data
    signal back()

    readonly property var c: M3Theme.colors
    readonly property real insetTop: M3Ui.insetTop
    readonly property real insetBottom: M3Ui.insetBottom
    readonly property real insetLeft: M3Ui.insetLeft
    readonly property real insetRight: M3Ui.insetRight

    anchors.fill: parent

    M3Spring { id: bar; kind: M3Spring.DefaultEffects; target: flick.contentY > 64 ? 1 : 0 }
    readonly property real s: Math.max(0, Math.min(1, bar.value))

    Flickable {
        id: flick
        anchors.top: header.bottom
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        contentHeight: body.height + 8 + 32 + page.insetBottom
        boundsBehavior: Flickable.DragOverBounds
        clip: true
        // Schwung wie Android (Qts Vorgabe begrenzt Würfe auf 2500 px/s, das wirkt zäh)
        maximumFlickVelocity: 8000
        flickDeceleration: 2500

        Item {
            id: body
            x: page.insetLeft + 16 + Math.max(0, (flick.width - page.insetLeft - page.insetRight - 32 - width) / 2)
            y: 8
            width: Math.min(760, flick.width - page.insetLeft - page.insetRight - 32)
            height: titleText.height + 32 + column.height

            Text {
                id: titleText
                x: 8
                y: 8
                width: body.width - 16
                text: page.title
                color: page.c["on-surface"]
                font: M3Fonts.type(M3Fonts.DisplaySmall)
                // nie mitten im Wort trennen: lieber kleiner (höchstens zwei Zeilen)
                wrapMode: Text.WordWrap
                fontSizeMode: Text.HorizontalFit
                minimumPixelSize: 12
                maximumLineCount: 2
                elide: Text.ElideRight
            }

            Column {
                id: column
                y: titleText.y + titleText.height + 24
                width: body.width
                spacing: 16
            }
        }
    }

    Rectangle {
        id: header
        width: parent.width
        height: page.insetTop + 64
        color: M3Theme.lerp(page.c["app-background"], page.c["surface-container"], page.s)

        // PC: zugleich Fensterleiste
        M3WindowDragArea {
            anchors.fill: parent
        }
        M3WindowControls {
            id: windowControls
            anchors.right: parent.right
            anchors.rightMargin: 8
            y: page.insetTop + (64 - height) / 2
        }

        M3IconButton {
            id: backButton
            x: page.insetLeft + 4
            y: page.insetTop + (64 - height) / 2
            icon: "arrow_back"
            tooltip: qsTr("m3e.back")
            onClicked: page.back()
            // in Rechts-nach-links-Sprachen zeigt der Pfeil nach rechts
            transform: Scale { origin.x: backButton.width / 2; xScale: page.LayoutMirroring.enabled ? -1 : 1 }
        }

        Text {
            anchors.left: backButton.right
            anchors.leftMargin: 8
            anchors.right: windowControls.visible ? windowControls.left : parent.right
            anchors.rightMargin: 16
            y: page.insetTop + (64 - height) / 2
            text: page.title
            opacity: page.s
            color: page.c["on-surface"]
            font: M3Fonts.type(M3Fonts.TitleLarge)
            elide: Text.ElideRight
        }
    }
}
