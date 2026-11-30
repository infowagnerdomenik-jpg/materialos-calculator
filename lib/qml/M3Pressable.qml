// Bedien-Zustände für alle Bausteine: Hover, Fokus (Tastatur), Gedrückt, Deaktiviert – mit Haptik.
// M3: Zustandsebene in der Inhaltsfarbe (Hover 8 %, Fokus 10 %, Gedrückt 10 %), weich mit Feder.
//
// Bausteine legen ihr Aussehen hinein und lesen `pressed`, `hovered`, `stateLayer`.

import QtQuick
import M3E

Item {
    id: control

    property bool interactive: true
    property int haptic: M3Platform.Light
    /// Name für Screenreader (ersetzt den sichtbaren Text).
    property string accessibleName: ""
    property bool longPressEnabled: false

    readonly property bool pressed: area.pressed && interactive
    readonly property bool hovered: area.containsMouse && interactive
    readonly property bool focused: activeFocus && interactive
    /// Deckkraft der Zustandsebene 0 … 0,10 (Feder).
    readonly property real stateLayer: layerSpring.value

    signal clicked()
    signal longPressed()

    activeFocusOnTab: interactive
    Accessible.role: Accessible.Button
    Accessible.name: accessibleName
    Accessible.onPressAction: activate()

    function activate() {
        if (!interactive)
            return
        M3Platform.haptic(haptic)
        clicked()
    }

    M3Spring {
        id: layerSpring
        kind: M3Spring.DefaultEffects
        target: control.pressed ? 0.10 : (control.focused ? 0.10 : (control.hovered ? 0.08 : 0))
    }

    Keys.onSpacePressed: activate()
    Keys.onReturnPressed: activate()
    Keys.onEnterPressed: activate()

    MouseArea {
        id: area
        anchors.fill: parent
        enabled: control.interactive
        hoverEnabled: true
        cursorShape: control.interactive ? Qt.PointingHandCursor : Qt.ArrowCursor
        pressAndHoldInterval: 500
        onClicked: control.activate()
        onPressAndHold: {
            if (!control.longPressEnabled)
                return
            M3Platform.haptic(M3Platform.Medium)
            control.longPressed()
        }
    }
}
