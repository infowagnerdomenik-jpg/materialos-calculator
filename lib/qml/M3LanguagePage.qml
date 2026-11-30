// Standard-Sprachauswahl: Systemsprache oder eine der vorhandenen Sprachdateien (nach Namen sortiert).
// Android 13+: über die App-Sprache des Systems (dieselbe Einstellung wie Einstellungen → Apps → Sprache).

import QtQuick
import M3E

M3SettingsPage {
    id: languages

    property var page
    property string chosen: M3Strings.chosenLanguage()
    readonly property var list: M3Strings.languages()

    title: qsTr("m3e.language.title")
    onBack: page.close()

    function choose(tag) {
        chosen = tag
        // erst nach dem Bild umschalten: die Auswahl ist sofort sichtbar
        Qt.callLater(() => M3Strings.setLanguage(tag))
    }

    M3Group {
        M3Row {
            icon: "translate"
            title: qsTr("m3e.language.system")
            clickable: true
            onClicked: languages.choose("")
            trailing: M3Radio {
                checked: languages.chosen === ""
                onClicked: languages.choose("")
            }
        }
    }

    M3Group {
        Repeater {
            model: languages.list
            M3Row {
                required property var modelData
                title: modelData.name
                clickable: true
                onClicked: languages.choose(modelData.tag)
                trailing: M3Radio {
                    checked: languages.chosen === modelData.tag
                    onClicked: languages.choose(modelData.tag)
                }
            }
        }
    }
}
