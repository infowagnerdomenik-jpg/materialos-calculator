// Farbkreis: Farbton wählen (Tippen oder Ziehen auf dem Ring), Haptik je 30°.

import QtQuick
import M3E

Item {
    id: hueWheel

    property real hue: 0
    signal moved(real hue)

    implicitWidth: 260
    implicitHeight: 260

    property int lastSector: -1

    function hueAt(x, y) {
        const dx = x - width / 2, dy = y - height / 2
        if (Math.sqrt(dx * dx + dy * dy) < width * 0.18)
            return -1
        let deg = Math.atan2(dx, -dy) * 180 / Math.PI
        return deg < 0 ? deg + 360 : deg
    }

    function update(x, y) {
        const h = hueAt(x, y)
        if (h < 0)
            return
        const sector = Math.floor(h / 30)
        if (sector !== lastSector) {
            lastSector = sector
            M3Platform.haptic(M3Platform.Selection)
        }
        hue = h
        moved(h)
    }

    M3HueRing {
        anchors.fill: parent
        anchors.margins: -4 // Platz für den überstehenden Griff (kHueRingOverhang)
        hue: hueWheel.hue
    }

    MouseArea {
        anchors.fill: parent
        preventStealing: true
        onPressed: mouse => hueWheel.update(mouse.x, mouse.y)
        onPositionChanged: mouse => hueWheel.update(mouse.x, mouse.y)
    }
}
