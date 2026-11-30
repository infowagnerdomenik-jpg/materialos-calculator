// M3-Expressive-Menü am Anker (M3Ui.showMenu): getrennte Gruppenkarten mit Blur (16 außen, 4 innen,
// Elevation 2), Einträge 40 hoch. Gruppen: `groupStart: true` beginnt eine neue Karte.
// items = [{label, icon?, trailing?, selected?, groupStart?, action?}]

import QtQuick
import M3E

M3Overlay {
    id: host

    property rect anchorRect
    property var items: []
    property var onSelectCallback: null

    readonly property var c: M3Theme.colors
    readonly property color bg: c["surface-container-low"]
    readonly property color fg: M3Theme.ensureContrast(bg, c["on-surface"])
    readonly property color fgMuted: M3Theme.ensureContrast(bg, c["on-surface-variant"])
    readonly property color selBg: c["secondary-container"]
    readonly property color selFg: M3Theme.ensureContrast(selBg, c["on-secondary-container"])

    /// Einträge in Gruppen geteilt: [[{index, item}], …]
    readonly property var groups: {
        const out = []
        let cur = []
        for (let i = 0; i < items.length; i++) {
            if (items[i].groupStart && cur.length > 0) {
                out.push(cur)
                cur = []
            }
            cur.push({index: i, item: items[i]})
        }
        if (cur.length > 0)
            out.push(cur)
        return out
    }

    function select(index) {
        M3Platform.haptic(M3Platform.Selection)
        const item = items[index]
        close()
        if (item.action)
            item.action()
        if (onSelectCallback)
            onSelectCallback(index)
    }


    // Tippen daneben schließt
    MouseArea {
        anchors.fill: parent
        onPressed: host.close()
    }

    // wie m3e: Die Zeilen füllen die größte erlaubte Breite (280), höchstens die Fensterbreite − 16
    readonly property real menuWidth: Math.max(180, Math.min(280, width - 16))

    Column {
        id: menu
        spacing: 2
        width: host.menuWidth

        // Lage wie m3e: unter dem Anker (sonst darüber), links bündig (sonst rechts bündig), im Fenster
        readonly property real margin: 8
        x: {
            const m = menu.margin, a = host.anchorRect
            const maxX = Math.max(m, host.width - m - menu.width)
            const preferred = a.x + menu.width <= host.width - m ? a.x : a.x + a.width - menu.width
            return Math.max(m, Math.min(maxX, preferred))
        }
        y: {
            const m = menu.margin
            const minY = m
            const maxY = Math.max(minY, host.height - m - menu.height)
            const a = host.anchorRect
            const below = a.y + a.height + 6
            const above = a.y - menu.height - 6
            return Math.max(minY, Math.min(maxY, below + menu.height <= host.height - m ? below : above))
        }
        opacity: host.fade
        transform: Scale {
            origin.x: menu.width / 2
            origin.y: 0
            xScale: 0.92 + 0.08 * host.open
            yScale: 0.92 + 0.08 * host.open
        }

        Repeater {
            model: host.groups
            M3BlurSurface {
                id: card
                required property var modelData
                required property int index
                width: menu.width
                height: rows.height + 8
                color: host.bg
                elevation: 2
                radius: 4
                topLeftRadius: index === 0 ? 16 : 4
                topRightRadius: index === 0 ? 16 : 4
                bottomLeftRadius: index === host.groups.length - 1 ? 16 : 4
                bottomRightRadius: index === host.groups.length - 1 ? 16 : 4

                Column {
                    id: rows
                    x: 4
                    y: 4
                    width: parent.width - 8
                    spacing: 2

                    Repeater {
                        model: card.modelData
                        M3Pressable {
                            id: row
                            required property var modelData
                            readonly property var item: modelData.item
                            readonly property color rowFg: item.selected ? host.selFg : host.fg
                            width: rows.width
                            height: 40
                            haptic: M3Platform.None
                            accessibleName: item.label
                            onClicked: host.select(modelData.index)

                            Rectangle {
                                anchors.fill: parent
                                radius: 12
                                color: row.item.selected ? host.selBg : "transparent"
                            }
                            Rectangle {
                                anchors.fill: parent
                                radius: 12
                                color: M3Theme.alpha(row.rowFg, row.stateLayer)
                            }
                            Row {
                                anchors.fill: parent
                                anchors.leftMargin: 12
                                anchors.rightMargin: 12
                                spacing: 12
                                M3Icon {
                                    visible: !!row.item.icon
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 20
                                    height: 20
                                    name: row.item.icon || ""
                                    color: row.rowFg
                                }
                                Text {
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: parent.width - (row.item.icon ? 32 : 0) - (row.item.selected ? 26 : 0)
                                    text: row.item.label
                                    color: row.rowFg
                                    font: M3Fonts.type(M3Fonts.LabelLarge)
                                    elide: Text.ElideRight
                                }
                                M3Icon {
                                    visible: !!row.item.selected
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 18
                                    height: 18
                                    name: "check"
                                    color: row.rowFg
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
