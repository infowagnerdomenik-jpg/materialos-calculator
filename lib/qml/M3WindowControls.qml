// Eigene Fensterknöpfe (PC: Linux, Windows) – Minimieren, Maximieren/Wiederherstellen, Schließen – in einer
// Kopfzeile, rechts. Auf Android unsichtbar (dort gibt es kein Fenster).

import QtQuick
import QtQuick.Window
import M3E

Row {
    id: controls

    readonly property var win: M3Ui.appWindow
    readonly property bool maximized: win && (win.visibility === Window.Maximized || win.visibility === Window.FullScreen)

    visible: M3Platform.desktop && win !== null
    spacing: 0

    M3IconButton {
        icon: "minimize"
        onClicked: controls.win.showMinimized()
    }
    M3IconButton {
        icon: controls.maximized ? "filter_none" : "crop_square"
        onClicked: controls.win.toggleMaximized()
    }
    M3IconButton {
        icon: "close"
        tooltip: qsTr("m3e.close")
        onClicked: controls.win.close()
    }
}
