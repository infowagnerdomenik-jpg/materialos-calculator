// Verlauf: chronologisch, neueste unten direkt über der Rechenfläche, nach Tagen gruppiert.
// Antippen übernimmt das Ergebnis, langes Drücken kopiert es.

import QtQuick
import M3E

Item {
    id: list

    /// Neuester Eintrag zuerst: [{expression, result, time}]
    property var history: []
    /// Macht aus einem internen Text Anzeigetext.
    property var format: s => s

    signal selected(int index)
    signal copyRequested(int index)

    readonly property var c: M3Theme.colors
    // Neueste zuerst (die Liste baut von unten nach oben: neuester Eintrag unten direkt über der Anzeige).
    // Nach den Einträgen eines Tages folgt seine Überschrift ({day, divider}) – sie steht damit über ihnen;
    // ältere Tage bekommen darüber eine Trennlinie.
    readonly property var entries: {
        void M3Strings.tag // Tagesüberschriften folgen dem Sprachwechsel
        const out = []
        for (let i = 0; i < history.length; i++) {
            const e = history[i]
            out.push({index: i, expression: e.expression, result: e.result})
            const day = M3Strings.relativeDayLabel(e.time)
            const next = i + 1 < history.length ? M3Strings.relativeDayLabel(history[i + 1].time) : null
            if (next !== day)
                out.push({day: day, divider: next !== null || false, oldest: next === null})
        }
        return out
    }

    // leer wie bei Google: Verlaufssymbol, darunter der Hinweis
    Column {
        visible: list.history.length === 0
        anchors.centerIn: parent
        width: parent.width - 48
        spacing: 8
        M3Icon {
            anchors.horizontalCenter: parent.horizontalCenter
            width: 24
            height: 24
            name: "history"
            color: list.c["on-surface-variant"]
        }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.Wrap
            text: qsTr("history.empty")
            color: list.c["on-surface"]
            font: M3Fonts.type(M3Fonts.TitleLarge)
        }
    }

    ListView {
        id: view
        anchors.fill: parent
        visible: list.history.length > 0
        model: list.entries
        clip: true
        // von unten nach oben: wenige Einträge stehen unten (wie Google), viele scrollen, der neueste unten
        verticalLayoutDirection: ListView.BottomToTop
        topMargin: 8
        bottomMargin: 8
        boundsBehavior: Flickable.StopAtBounds
        maximumFlickVelocity: 8000 // Schwung wie Android (Qt-Vorgabe 2500 wirkt zäh)
        flickDeceleration: 2500
        delegate: Loader {
            id: row
            required property var modelData
            width: view.width
            sourceComponent: modelData.day !== undefined ? dayHeader : entryRow
        }

        onCountChanged: Qt.callLater(positionViewAtBeginning)
        onHeightChanged: Qt.callLater(positionViewAtBeginning)
        Component.onCompleted: positionViewAtBeginning()
    }

    // Tagesüberschrift (ab dem zweiten Tag mit Trennlinie darüber)
    Component {
        id: dayHeader
        Column {
            readonly property var modelData: parent ? parent.modelData : ({})
            width: parent ? parent.width : 0
            M3Divider {
                width: parent.width
                visible: !parent.modelData.oldest
            }
            Text {
                x: 24
                width: parent.width - 48
                topPadding: 20
                text: parent.modelData.day || ""
                color: list.c["on-surface-variant"]
                font: M3Fonts.type(M3Fonts.BodyLarge)
            }
        }
    }

    // Eintrag: Ausdruck klein, Ergebnis groß; Antippen übernimmt, langes Drücken/Rechtsklick kopiert
    Component {
        id: entryRow
        Item {
            id: entry
            readonly property var modelData: parent ? parent.modelData : ({})
            width: parent ? parent.width : 0
            height: texts.height + 32

            // am PC: Rechtsklick kopiert wie langes Drücken
            TapHandler {
                acceptedButtons: Qt.RightButton
                onTapped: list.copyRequested(entry.modelData.index)
            }
            TapHandler {
                onTapped: list.selected(entry.modelData.index)
                onLongPressed: {
                    M3Platform.haptic(M3Platform.Medium)
                    list.copyRequested(entry.modelData.index)
                }
            }
            Accessible.role: Accessible.Button
            Accessible.name: expressionText.text + " = " + resultText.text

            Column {
                id: texts
                x: 24
                y: 16
                width: parent.width - 48
                spacing: 4
                Text {
                    id: expressionText
                    width: parent.width
                    horizontalAlignment: Text.AlignRight
                    wrapMode: Text.WrapAnywhere
                    text: list.format(entry.modelData.expression || "")
                    color: list.c["on-surface-variant"]
                    font: M3Fonts.type(M3Fonts.HeadlineMedium)
                }
                Text {
                    id: resultText
                    width: parent.width
                    horizontalAlignment: Text.AlignRight
                    wrapMode: Text.WrapAnywhere
                    text: list.format(entry.modelData.result || "")
                    color: list.c["on-surface"]
                    font: M3Fonts.type(M3Fonts.DisplaySmall)
                }
            }
        }
    }
}
