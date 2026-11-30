// Gemeinsamer Lebenszyklus aller Überlagerungen (Seite, Menü, Dialog, Snackbar):
// erscheinen (Feder ein), sich in „Zurück“ eintragen, schließen (Feder aus) und sich entfernen, sobald die
// Ausblend-Feder zur Ruhe gekommen ist – ohne feste Wartezeiten.
//
//   M3Overlay { openKind: M3Spring.DefaultSpatial; … open … fade … }   (open/fade: 0 … 1)

import QtQuick
import M3E

Item {
    id: overlay

    /// Federn für Bewegung (`open`) und Deckkraft (`fade`).
    property int openKind: M3Spring.FastSpatial
    property int fadeKind: M3Spring.FastEffects
    /// In „Zurück“ eintragen (Taste, Geste, Esc schließen dann zuerst diese Überlagerung).
    property bool closesOnBack: true
    /// Eintrag für „Zurück“; Seiten ergänzen ihn um die Predictive-Back-Geste (start, progress, cancel).
    property var backEntry: ({close: () => overlay.close()})

    property bool shown: false
    property bool closing: false
    readonly property real open: openSpring.value
    readonly property real fade: Math.max(0, Math.min(1, fadeSpring.value))

    signal closed()

    anchors.fill: parent
    enabled: !closing

    function close() {
        if (closing)
            return
        closing = true
        if (closesOnBack)
            M3Ui.removeBack(backEntry)
        closed()
        if (!fadeSpring.running && fadeSpring.value <= 0.001)
            Qt.callLater(overlay.destroy)
    }

    Component.onCompleted: {
        if (closesOnBack)
            M3Ui.pushBack(backEntry)
        Qt.callLater(() => overlay.shown = true)
    }

    M3Spring {
        id: openSpring
        kind: overlay.openKind
        target: overlay.shown && !overlay.closing ? 1 : 0
    }
    M3Spring {
        id: fadeSpring
        kind: overlay.fadeKind
        target: overlay.shown && !overlay.closing ? 1 : 0
        // ausgeblendet: weg damit
        onRunningChanged: {
            if (!running && overlay.closing)
                overlay.destroy()
        }
    }
}
