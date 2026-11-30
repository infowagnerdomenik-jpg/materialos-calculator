// Seite mit einem langen Text (Lizenztexte), immer links → rechts.

import QtQuick
import M3E

M3SettingsPage {
    id: textPage

    property var page
    property string body

    onBack: page.close()

    Text {
        width: parent.width
        text: textPage.body
        wrapMode: Text.Wrap
        textFormat: Text.PlainText
        color: M3Theme.colors["on-surface-variant"]
        font: M3Fonts.type(M3Fonts.BodyMedium)
        horizontalAlignment: Text.AlignLeft
        LayoutMirroring.enabled: false
    }
}
