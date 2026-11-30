// Seite als Ebene über der App (M3Ui.showPage): gleitet mit Feder herein; Predictive Back (Android 14+)
// lässt die Seite mit der Geste schrumpfen, Loslassen schließt sie.

import QtQuick
import QtQuick.Effects
import M3E

M3Overlay {
    id: host

    property Component content
    property var contentProperties: ({})

    property bool backActive: false
    property real backProgress: 0
    property bool leftEdge: true

    openKind: M3Spring.DefaultSpatial
    fadeKind: M3Spring.DefaultEffects
    backEntry: ({
        close: () => host.close(),
        start: left => { host.leftEdge = left; host.backProgress = 0; host.backActive = true },
        progress: p => { host.backProgress = p },
        cancel: () => { host.backActive = false }
    })

    Component.onCompleted: content.createObject(frame, Object.assign({page: host}, contentProperties))

    M3Spring {
        id: back
        kind: M3Spring.FastSpatial
        target: host.backActive ? host.backProgress : 0
    }

    readonly property real t: host.open
    readonly property real b: back.value
    readonly property real direction: LayoutMirroring.enabled ? -1 : 1

    Item {
        id: frame
        width: host.width
        height: host.height
        opacity: host.fade
        transform: [
            Scale {
                origin.x: host.width / 2
                origin.y: host.height / 2
                xScale: 1 - 0.1 * host.b
                yScale: 1 - 0.1 * host.b
            },
            Translate {
                x: host.direction * host.width * 0.25 * (1 - host.t) + (host.leftEdge ? 1 : -1) * 8 * host.b
            }
        ]
        // runde Ecken nur während der Zurück-Geste
        layer.enabled: host.b > 0.001
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: roundMask
        }

        Rectangle {
            anchors.fill: parent
            color: M3Theme.colors["app-background"]
        }
    }

    Item {
        id: roundMask
        width: host.width
        height: host.height
        visible: false
        layer.enabled: true
        Rectangle {
            anchors.fill: parent
            radius: 32 * Math.min(1, host.b)
            color: "black"
        }
    }
}
