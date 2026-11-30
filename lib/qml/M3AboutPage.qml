// Standard-Seite „Über die App“: Icon, Name, Version, Entwickler, Lizenz, Datenschutz, Open-Source-Lizenzen.

import QtQuick
import M3E

M3SettingsPage {
    id: about

    property var page
    property string name
    property string version
    property string iconSource: ""
    property string developer: "Domenik"
    /// Zusätzliche Fremdkomponenten der App: [{name, license, file}]
    property var credits: []

    title: qsTr("m3e.about.title")
    onBack: page.close()

    function openText(title, file) {
        M3Ui.showPage(textPage, {title: title, body: M3Licenses.text(file)})
    }

    Component { id: textPage; M3TextPage {} }
    Component { id: licensesPage; M3LicensesPage {} }

    Column {
        width: parent.width
        spacing: 4
        M3SvgImage {
            visible: about.iconSource !== ""
            anchors.horizontalCenter: parent.horizontalCenter
            width: 96
            height: 96
            source: about.iconSource
            circle: true
            inset: 18 / 108
        }
        Item { width: 1; height: 12 }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: about.name
            color: M3Theme.colors["on-surface"]
            font: M3Fonts.type(M3Fonts.HeadlineMedium)
        }
        Text {
            width: parent.width
            horizontalAlignment: Text.AlignHCenter
            text: qsTr("m3e.about.version") + " " + about.version
            color: M3Theme.colors["on-surface-variant"]
            font: M3Fonts.type(M3Fonts.BodyLarge)
        }
        Item { width: 1; height: 16 }
    }

    M3Group {
        M3Row { icon: "person"; title: qsTr("m3e.about.developer"); subtitle: about.developer }
        M3Row {
            icon: "gavel"
            title: qsTr("m3e.about.license")
            subtitle: qsTr("m3e.about.license_mit")
            clickable: true
            onClicked: about.openText("MaterialOS · MIT", "MIT")
        }
    }

    M3Group {
        M3Row { icon: "shield_lock"; title: qsTr("m3e.about.privacy"); subtitle: qsTr("m3e.about.privacy_text") }
    }

    M3Group {
        M3Row {
            icon: "description"
            title: qsTr("m3e.about.licenses")
            subtitle: qsTr("m3e.about.licenses_hint")
            clickable: true
            onClicked: M3Ui.showPage(licensesPage, {extra: about.credits})
            trailing: M3Icon {
                width: 24
                height: 24
                name: "chevron_right"
                color: M3Theme.colors["on-surface-variant"]
                transform: Scale { origin.x: 12; xScale: about.LayoutMirroring.enabled ? -1 : 1 }
            }
        }
    }
}
