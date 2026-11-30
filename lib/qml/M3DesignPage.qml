// Standard-Design-Seite: Vorschau, Systemfarbe und feste Farben, eigene Farbe (Farbkreis, Hex),
// Helligkeit (Automatisch/Tag/Nacht) und Extra-Dunkelmodus (AMOLED). Wie M3DesignPage in m3e.

import QtQuick
import M3E

M3SettingsPage {
    id: design

    property var page
    title: qsTr("m3e.design.title")
    onBack: page.close()

    readonly property var presets: [
        {key: "m3e.color.standard", seed: M3Theme.defaultSeed},
        {key: "m3e.color.teal", seed: "#00897B"},
        {key: "m3e.color.green", seed: "#34A853"},
        {key: "m3e.color.yellow", seed: "#FBBC04"},
        {key: "m3e.color.orange", seed: "#F57C00"},
        {key: "m3e.color.red", seed: "#EA4335"},
        {key: "m3e.color.pink", seed: "#D81B60"},
        {key: "m3e.color.purple", seed: "#6750A4"}
    ]

    function hex(color) {
        return ("#" + color.toString().slice(-6)).toUpperCase()
    }

    function sameColor(a, b) {
        return hex(Qt.color(a)) === hex(Qt.color(b))
    }

    // ── Vorschau ──
    Rectangle {
        width: parent.width
        height: 148 + 28
        radius: 40
        color: design.c["surface-container-highest"]

        Rectangle {
            anchors.fill: parent
            anchors.margins: 14
            radius: 28
            color: design.c["surface"]

            Rectangle {
                x: 20
                anchors.verticalCenter: parent.verticalCenter
                width: 6
                height: 120
                radius: 3
                color: design.c["primary"]
            }
            Column {
                x: 46
                anchors.verticalCenter: parent.verticalCenter
                spacing: 8
                Text {
                    text: qsTr("m3e.design.preview")
                    color: design.c["on-surface"]
                    font: M3Fonts.type(M3Fonts.TitleLarge)
                }
                Item { width: 1; height: 4 }
                Rectangle { width: 160; height: 12; radius: 6; color: design.c["surface-container-high"] }
                Rectangle { width: 110; height: 12; radius: 6; color: design.c["surface-container-high"] }
                Item { width: 1; height: 4 }
                Rectangle {
                    width: 112
                    height: 36
                    radius: 24
                    color: design.c["secondary-container"]
                    Rectangle {
                        anchors.centerIn: parent
                        width: 80
                        height: 12
                        radius: 6
                        color: M3Theme.alpha(design.c["on-secondary-container"], 0.6)
                    }
                }
            }
            Rectangle {
                anchors.right: parent.right
                anchors.rightMargin: 24
                anchors.verticalCenter: parent.verticalCenter
                width: 56
                height: 56
                radius: 16
                color: design.c["primary-container"]
            }
        }
    }

    M3Group {
        // ── Thema & Farbe ──
        M3SettingsSection {
            title: qsTr("m3e.design.theme")
            bleed: true

            Flickable {
                width: parent.width
                height: colors.height
                contentWidth: colors.width + 24
                flickableDirection: Flickable.HorizontalFlick
                boundsBehavior: Flickable.StopAtBounds
                maximumFlickVelocity: 8000 // Schwung wie Android (Qt-Vorgabe 2500 wirkt zäh)
                flickDeceleration: 2500
                clip: true

                Row {
                    id: colors
                    x: 12
                    M3ChoiceCircle {
                        label: qsTr("m3e.design.system")
                        color: {
                            const s = M3Theme.systemPrimary(M3Theme.dark)
                            return s.valid ? s : M3Theme.swatch(M3Theme.defaultSeed)   // (hängt über systemPrimary an M3Theme.dark)
                        }
                        selected: M3Theme.usesSystemColors
                        onClicked: M3Theme.useSystemColors()
                    }
                    Repeater {
                        model: design.presets
                        M3ChoiceCircle {
                            required property var modelData
                            label: qsTr(modelData.key)
                            color: M3Theme.dark, M3Theme.swatch(modelData.seed)   // neu bei Tag/Nacht
                            selected: !M3Theme.usesSystemColors && design.sameColor(M3Theme.seed, modelData.seed)
                            onClicked: M3Theme.setSeed(modelData.seed)
                        }
                    }
                }
            }
        }

        // ── Eigene Farbe ──
        M3SettingsSection {
            title: qsTr("m3e.design.custom")

            Item {
                width: parent.width
                height: 56

                M3Pressable {
                    id: customSwatch
                    width: 56
                    height: 56
                    accessibleName: qsTr("m3e.design.wheel")
                    onClicked: design.openWheel()
                    Rectangle {
                        anchors.fill: parent
                        radius: 28
                        // bei Systemfarben die echte Farbe des Systems (die gemeldete Grundfarbe kann z. B. grau sein,
                        // daraus berechnet wäre sie blau)
                        color: M3Theme.usesSystemColors, M3Theme.colors, M3Theme.activeRole(M3Theme.dark, "primary")
                    }
                }
                M3TextField {
                    id: hexField
                    anchors.left: customSwatch.right
                    anchors.leftMargin: 16
                    anchors.right: wheelButton.left
                    anchors.rightMargin: 8
                    label: qsTr("m3e.design.hex")
                    text: design.hex(M3Theme.seed)
                    onSubmitted: value => {
                        const v = value.replace("#", "").trim()
                        if (/^[0-9a-fA-F]{6}$/.test(v))
                            M3Theme.setSeed("#" + v)
                        hexField.text = Qt.binding(() => design.hex(M3Theme.seed))
                    }
                }
                M3IconButton {
                    id: wheelButton
                    anchors.right: parent.right
                    anchors.verticalCenter: parent.verticalCenter
                    icon: "palette"
                    style: M3IconButton.Style.Tonal
                    tooltip: qsTr("m3e.design.wheel")
                    onClicked: design.openWheel()
                }
            }
        }

        // ── Helligkeit ──
        M3SettingsSection {
            title: qsTr("m3e.design.brightness")

            Flow {
                width: parent.width
                M3ChoiceCircle {
                    label: qsTr("m3e.design.auto")
                    color: M3Theme.usesSystemColors, M3Theme.seed, M3Theme.brightnessPreview(false)
                    secondColor: M3Theme.usesSystemColors, M3Theme.seed, M3Theme.brightnessPreview(true)
                    hasSecondColor: true
                    selected: M3Theme.brightness === M3Theme.Auto
                    onClicked: M3Theme.brightness = M3Theme.Auto
                }
                M3ChoiceCircle {
                    label: qsTr("m3e.design.light")
                    color: M3Theme.usesSystemColors, M3Theme.seed, M3Theme.brightnessPreview(false)
                    selected: M3Theme.brightness === M3Theme.Light
                    onClicked: M3Theme.brightness = M3Theme.Light
                }
                M3ChoiceCircle {
                    label: qsTr("m3e.design.dark")
                    color: M3Theme.usesSystemColors, M3Theme.seed, M3Theme.brightnessPreview(true)
                    selected: M3Theme.brightness === M3Theme.Dark
                    onClicked: M3Theme.brightness = M3Theme.Dark
                }
            }
        }

        M3Row {
            title: qsTr("m3e.design.amoled")
            subtitle: qsTr("m3e.design.amoled_hint")
            clickable: true
            onClicked: M3Theme.setAmoled(!M3Theme.amoledSetting)
            trailing: M3Switch {
                checked: M3Theme.amoledSetting
                onToggled: value => M3Theme.setAmoled(value)
            }
        }
    }

    // ── Farbkreis-Dialog (mit Blur) ──
    function openWheel() {
        M3Ui.showDialog(wheelDialog, true)
    }

    Component {
        id: wheelDialog
        Column {
            id: body
            property var dialog
            property real hue: M3Theme.hueOf(M3Theme.seed)
            width: parent ? parent.width : 300
            spacing: 24

            Text {
                width: body.width
                text: qsTr("m3e.design.custom")
                color: M3Theme.colors["on-surface"]
                font: M3Fonts.type(M3Fonts.HeadlineSmall)
            }
            M3HueWheel {
                anchors.horizontalCenter: parent.horizontalCenter
                width: Math.min(260, body.width)
                height: width
                hue: body.hue
                onMoved: h => body.hue = h
            }
            Text {
                width: body.width
                text: qsTr("m3e.design.wheel_hint")
                horizontalAlignment: Text.AlignHCenter
                wrapMode: Text.Wrap
                color: M3Theme.colors["on-surface-variant"]
                font: M3Fonts.type(M3Fonts.BodyMedium)
            }
            Row {
                anchors.right: parent.right
                spacing: 8
                M3Button {
                    label: qsTr("m3e.cancel")
                    style: M3Button.Style.Text
                    onClicked: body.dialog.close()
                }
                M3Button {
                    label: qsTr("m3e.apply")
                    style: M3Button.Style.Filled
                    onClicked: {
                        M3Theme.setSeed(M3Theme.hct(body.hue, 48, 50))
                        body.dialog.close()
                    }
                }
            }
        }
    }
}
