// Open-Source-Lizenzen: was jede m3e-App mitbringt (Schrift, Symbole, Farblogik, Qt) und die der App.

import QtQuick
import M3E

M3SettingsPage {
    id: licenses

    property var page
    property var extra: []

    title: qsTr("m3e.about.licenses")
    onBack: page.close()

    Component { id: textPage; M3TextPage {} }

    M3Group {
        Repeater {
            model: M3Licenses.credits().concat(licenses.extra)
            M3Row {
                required property var modelData
                title: modelData.name
                subtitle: modelData.license
                clickable: true
                onClicked: M3Ui.showPage(textPage, {title: modelData.name, body: M3Licenses.text(modelData.file, modelData.copyright || "")})
                trailing: M3Icon {
                    width: 24
                    height: 24
                    name: "chevron_right"
                    color: M3Theme.colors["on-surface-variant"]
                    transform: Scale { origin.x: 12; xScale: licenses.LayoutMirroring.enabled ? -1 : 1 }
                }
            }
        }
    }
}
