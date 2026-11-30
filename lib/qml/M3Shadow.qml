// M3-Elevation als Schatten (zwei Schatten aus dem Rust-Kern, Schattenfarbe des Farbsystems).
// Liegt hinter einer Fläche gleicher Form: `M3Shadow { anchors.fill: fläche; radius: 16; level: 2 }`.

import QtQuick
import QtQuick.Effects
import M3E

Item {
    id: shadow

    property int level: 2
    property real radius: 0
    /// Deckkraft-Faktor (für Ein- und Ausblenden).
    property real strength: 1

    Repeater {
        model: M3Theme.elevation(shadow.level)
        RectangularShadow {
            required property var modelData
            anchors.fill: parent
            radius: shadow.radius
            offset.y: modelData.y
            blur: modelData.blur
            spread: modelData.spread
            color: M3Theme.alpha(M3Theme.colors["shadow"], modelData.alpha * shadow.strength)
        }
    }
}
