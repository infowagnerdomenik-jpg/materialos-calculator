// Kopfzeile: links der Verlauf (getönt, solange er offen ist), rechts das ⋮-Menü – am PC zugleich die
// Fensterleiste (ziehen, Doppelklick, Fensterknöpfe).

import QtQuick
import M3E

Item {
    id: bar

    property bool historyOpen: false
    /// Verlauf-Knopf zeigen (am PC steht der Verlauf immer in der Karte)
    property bool historyButton: true
    signal history()
    signal menu(Item anchor)
    /// Für Prüfskripte: Menü wie per Antippen öffnen.
    function openMenu() { menu(more) }

    M3WindowDragArea {
        anchors.fill: parent
    }

    M3IconButton {
        x: 12
        visible: bar.historyButton
        anchors.verticalCenter: parent.verticalCenter
        icon: "history"
        style: bar.historyOpen ? M3IconButton.Style.Tonal : M3IconButton.Style.Standard
        tooltip: qsTr("history")
        onClicked: bar.history()
    }

    M3IconButton {
        id: more
        anchors.right: windowControls.visible ? windowControls.left : parent.right
        anchors.rightMargin: windowControls.visible ? 4 : 12
        anchors.verticalCenter: parent.verticalCenter
        icon: "more_vert"
        tooltip: qsTr("more_options")
        onClicked: bar.menu(more)
    }

    M3WindowControls {
        id: windowControls
        anchors.right: parent.right
        anchors.rightMargin: 8
        anchors.verticalCenter: parent.verticalCenter
    }
}
