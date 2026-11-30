// Die Seite des Rechners – eine für Handy und PC: Kopfzeile (Verlauf, ⋮-Menü) · Karte mit Verlauf und
// Anzeige · Aufklapp-Knopf · Tastenfeld. Den Verlauf macht man größer, indem man den Griff (oder die Anzeige)
// nach unten zieht oder den Verlauf-Knopf tippt: Das Tastenfeld gleitet weg, die Karte füllt die Seite.
// Der Rechner selbst bleibt immer links → rechts (wie bei Google), Menüs und Seiten folgen der Sprache.

import QtQuick
import M3E
import Rechner

Item {
    id: page
    objectName: "calculatorPage"

    /// Für Prüfskripte (tools/shot.sh) erreichbar.
    readonly property alias calculator: calc
    readonly property alias historySheet: sheet
    readonly property alias topBarItem: topBar

    readonly property var c: M3Theme.colors
    readonly property real insetTop: M3Ui.insetTop
    readonly property real insetBottom: M3Ui.insetBottom
    readonly property real insetLeft: M3Ui.insetLeft
    readonly property real insetRight: M3Ui.insetRight
    readonly property real availableWidth: width - insetLeft - insetRight
    readonly property real availableHeight: height - insetTop - insetBottom

    /// Alle Maße der Seite (Anordnung, Tasten, Tastenfeld, Karte) – berechnet in Rust (native/src/rechner/layout.rs)
    readonly property var layout: L.of(availableWidth, availableHeight)
    /// Große Fenster: Der Rechner ist höchstens `layout.contentWidth` breit und steht mittig.
    readonly property real contentX: insetLeft + (availableWidth - layout.contentWidth) / 2
    /// Für Prüfskripte: die Anzeige
    readonly property alias activeDisplay: display

    property bool scientificOpen: false
    /// Aufklappbar, solange acht Reihen im gleich hohen Tastenfeld hoch genug werden (wie Google); sonst kein Knopf und zu
    readonly property bool canScientific: layout.canScientific
    readonly property bool scientificShown: scientificOpen && canScientific
    property bool cursorOn: true

    Calculator {
        id: calc
        Component.onCompleted: load()
        onChanged: page.restartBlinking()
    }

    // Verlauf größer: zu (Tasten sichtbar) oder ganz offen (Tasten weggeglitten, Karte füllt die Seite)
    M3StagedSheet {
        id: sheet
        travel: Math.max(1, column.keysHeight)
        peekEnabled: false
    }

    // Zurück schließt den offenen Verlauf
    readonly property var backEntry: ({close: () => sheet.show(false)})
    Connections {
        target: sheet
        function onStageChanged() {
            if (sheet.open)
                M3Ui.pushBack(page.backEntry)
            else
                M3Ui.removeBack(page.backEntry)
        }
    }

    // Blinkender Cursor (530 ms), neu ab jeder Änderung
    Timer {
        id: blink
        interval: 530
        repeat: true
        running: true
        onTriggered: page.cursorOn = !page.cursorOn
    }
    function restartBlinking() {
        cursorOn = true
        blink.restart()
    }

    function localized(internal) {
        void M3Strings.tag // Bindungen folgen dem Sprachwechsel
        return M3Strings.localize(calc.group(internal))
    }

    /// Ergebnis (oder Eingabe) in die Zwischenablage, in der Schreibweise der Sprache.
    function copy() {
        const value = M3Strings.localize(calc.copyValue())
        M3Platform.copy(value)
        M3Ui.showSnackbar(M3Strings.fill(qsTr("copied"), {value: value}), 3000)
    }

    /// Markierten Text (ganze berechnete Zahl) kopieren.
    function copyText(text) {
        M3Platform.copy(text)
        M3Ui.showSnackbar(M3Strings.fill(qsTr("copied"), {value: text.length > 40 ? text.substring(0, 40) + "…" : text}), 3000)
    }

    function copyHistoryResult(index) {
        const entry = calc.history[index]
        M3Platform.copy(entry.result)
        M3Ui.showSnackbar(M3Strings.fill(qsTr("copied"), {value: localized(entry.result)}), 3000)
    }

    function openMenu(anchor) {
        M3Ui.showMenu(anchor, [
            {label: qsTr("menu.clear_history"), icon: "delete_history", action: () => { if (!calc.historyEmpty) calc.clearHistory() }},
            {label: qsTr("menu.copy_result"), icon: "content_copy", action: () => page.copy()},
            {label: qsTr("m3e.design.title"), icon: "palette", action: () => page.openPage("design")},
            {label: qsTr("m3e.language.title"), icon: "translate", action: () => page.openPage("language")},
            {label: qsTr("m3e.about.title"), icon: "info", action: () => page.openPage("about")}
        ])
    }

    /// Design-, Sprach- oder Info-Seite öffnen.
    function openPage(name) {
        return M3Ui.showPage({design: designPage, language: languagePage, about: aboutPage}[name])
    }

    Component { id: designPage; M3DesignPage {} }
    Component { id: languagePage; M3LanguagePage {} }
    Component {
        id: aboutPage
        M3AboutPage {
            name: qsTr("app.name")
            version: AppInfo.version
            iconSource: ":/icon/rechner.svg"
        }
    }

    // ── Hardware-Tastatur: Ziffern, Rechenzeichen, Enter, ⌫, Esc, Pfeile, Strg+X/C/V, H für den Verlauf ──
    focus: true
    // Fokus zurückholen, sobald Menü, Dialog oder Seite zu sind (ein Eingabefeld darin hatte ihn vielleicht)
    Connections {
        target: M3Ui
        function onBackStackChanged() {
            if (M3Ui.backStack.length === 0 || M3Ui.top() === page.backEntry)
                page.forceActiveFocus()
        }
    }
    Component.onCompleted: forceActiveFocus()
    Keys.onPressed: event => {
        if (M3Ui.backStack.length > 0 && M3Ui.top() !== page.backEntry)
            return // Menü, Dialog oder Seite offen
        if (event.matches(StandardKey.Copy)) {
            // markierte Zahl (alle Stellen), sonst das Ergebnis
            if (!display.copySelected())
                page.copy()
            event.accepted = true
            return
        }
        if (event.matches(StandardKey.Cut)) {
            display.cutInput()
            event.accepted = true
            return
        }
        if (event.matches(StandardKey.Paste)) {
            display.paste()
            event.accepted = true
            return
        }
        switch (event.key) {
        case Qt.Key_Return:
        case Qt.Key_Enter: calc.equals(); break
        case Qt.Key_Backspace: calc.backspace(); break
        case Qt.Key_Delete: calc.clear(); break
        case Qt.Key_Escape:
            if (sheet.open) sheet.show(false); else calc.clear()
            break
        case Qt.Key_Left: calc.moveCursor(-1); break
        case Qt.Key_Right: calc.moveCursor(1); break
        default:
            event.accepted = page.typeCharacter(event.text)
            return
        }
        event.accepted = true
    }

    readonly property var typedCharacters: ({
        "0": ["0", false], "1": ["1", false], "2": ["2", false], "3": ["3", false], "4": ["4", false],
        "5": ["5", false], "6": ["6", false], "7": ["7", false], "8": ["8", false], "9": ["9", false],
        ",": [",", false], ".": [",", false], "+": ["+", true], "-": ["−", true], "*": ["×", true],
        "/": ["÷", true], "%": ["%", true], "^": ["^", true], "!": ["!", true], "(": ["(", false], ")": [")", true]
    })

    /// Rechenzeichen: Ist die gezeigte Zahl gewischt bzw. nach „=“ endlos, geht es mit ihr samt allen
    /// berechneten Stellen weiter (wie Google), sonst wie getippt.
    function typeOperator(op) {
        const p = display.preciseValue()
        calc.typeOperatorPrecise(op, p.value, p.scrolled)
    }

    function typeCharacter(ch) {
        if (!ch)
            return false
        const typed = typedCharacters[ch]
        if (typed) {
            if (typed[1])
                page.typeOperator(typed[0])
            else
                calc.type(typed[0], false)
            return true
        }
        if (ch === "=") {
            calc.equals()
            return true
        }
        if (ch === "h" || ch === "H") {
            sheet.show(!sheet.open)
            return true
        }
        return false
    }

    // ── Aufbau ──
    Rectangle {
        anchors.fill: parent
        color: page.c["surface"]
    }

    Item {
        id: column
        x: page.contentX
        y: page.insetTop
        width: page.layout.contentWidth
        height: page.availableHeight
        clip: true

        readonly property bool portrait: page.layout.mode === L.Portrait
        /// Tastenblock (Aufklapp-Knopf + Tasten) und wo er zu steht
        readonly property real keysHeight: page.layout.keysHeight
        readonly property real keysTop: height - keysHeight
        /// Karte zu (Verlauf klein): Anfang und Höhe
        readonly property real cardTop: page.layout.cardTop
        readonly property real closedCardHeight: page.layout.closedCardHeight
        /// So weit ist der Verlauf aufgezogen (Tastenblock gleitet um so viel nach unten)
        readonly property real shift: sheet.progress * keysHeight
        /// Wenig Höhe (Splitscreen): kein Griff, kein Verlaufsrest – die Anzeige bekommt die ganze Karte
        /// (der Verlauf geht dann über den Verlauf-Knopf auf)
        readonly property bool roomy: page.layout.roomy
        readonly property real handleSize: page.layout.handleSize
        /// Platz der Anzeige (danach plant sie); sie selbst nimmt nur, was ihr Inhalt braucht – der Rest der
        /// Karte gehört dem Verlauf. Zu und offen gleich hoch.
        readonly property real displayRoom: page.layout.displayRoom
        readonly property real displayHeight: roomy ? Math.min(displayRoom, display.contentHeight) : closedCardHeight

        TopBar {
            id: topBar
            visible: page.layout.mode !== L.Compact
            width: parent.width
            height: visible ? L.topBarHeight : 0
            historyOpen: sheet.open
            onHistory: sheet.show(!sheet.open)
            onMenu: anchor => page.openMenu(anchor)
        }

        // Karte: oben der Verlauf (läuft nach oben weiter), darüber der Griff, unten die Anzeige
        Rectangle {
            id: card
            x: L.cardMargin
            y: column.cardTop
            width: parent.width - 2 * L.cardMargin
            height: column.closedCardHeight + column.shift
            radius: L.cardRadius
            color: page.c["surface-container"]
            clip: true

            HistoryList {
                anchors.top: parent.top
                anchors.bottom: handle.top
                width: parent.width
                // ohne Platz (kleines Fenster, Verlauf zu) nichts zeigen – auch nicht „Noch keine Berechnungen“
                clip: true
                visible: height > 1
                history: calc.history
                format: page.localized
                onSelected: index => {
                    calc.useHistoryResult(index)
                    sheet.show(false)
                }
                onCopyRequested: index => page.copyHistoryResult(index)
            }

            // Griff: ziehen macht den Verlauf größer/kleiner, antippen öffnet/schließt (auch mit der Maus)
            Item {
                id: handle
                anchors.bottom: display.top
                width: parent.width
                height: column.handleSize
                visible: height > 0
                M3Divider {
                    anchors.verticalCenter: parent.verticalCenter
                    width: parent.width
                    opacity: 0.6
                }
                Rectangle {
                    anchors.centerIn: parent
                    width: 40
                    height: L.handleHeight
                    color: card.color
                    M3DragHandle {
                        anchors.centerIn: parent
                    }
                }
                TapHandler {
                    onTapped: sheet.show(!sheet.open)
                }
                DragHandler {
                    target: null
                    xAxis.enabled: false
                    yAxis.enabled: true
                    onActiveChanged: {
                        if (active) {
                            handleVelocity.reset(centroid.scenePosition.y)
                            sheet.startDrag()
                        } else {
                            sheet.endDrag(handleVelocity.best(centroid.velocity.y))
                        }
                    }
                    onTranslationChanged: {
                        handleVelocity.add(centroid.scenePosition.y)
                        sheet.dragTo(translation.y)
                    }
                }
                M3VelocityTracker { id: handleVelocity }
                Accessible.role: Accessible.Button
                Accessible.name: qsTr("history")
            }

            Display {
                id: display
                anchors.bottom: parent.bottom
                // wenig Höhe: die Anzeige füllt die Karte und gleitet beim Aufziehen des Verlaufs nach unten
                // hinaus, damit der Verlauf den Platz bekommt
                anchors.bottomMargin: column.roomy ? 0 : -column.displayHeight * sheet.progress
                opacity: column.roomy ? 1 : 1 - sheet.progress
                width: parent.width
                height: column.displayHeight
                planHeight: column.displayRoom
                calculator: calc
                layout: page.layout
                cursorVisible: page.cursorOn
                onCopyText: text => page.copyText(text)

                // mit dem Finger auch an der Anzeige ziehen (mit der Maus markiert und wischt man hier)
                DragHandler {
                    target: null
                    xAxis.enabled: false
                    yAxis.enabled: true
                    acceptedDevices: PointerDevice.TouchScreen | PointerDevice.Stylus
                    onActiveChanged: {
                        if (active) {
                            displayVelocity.reset(centroid.scenePosition.y)
                            sheet.startDrag()
                        } else {
                            sheet.endDrag(displayVelocity.best(centroid.velocity.y))
                        }
                    }
                    onTranslationChanged: {
                        displayVelocity.add(centroid.scenePosition.y)
                        sheet.dragTo(translation.y)
                    }
                }
                M3VelocityTracker { id: displayVelocity }
            }
        }

        // Knopf zum Auf- und Zuklappen der wissenschaftlichen Tasten
        Item {
            id: expandRow
            y: column.keysTop + column.shift
            width: parent.width
            height: page.layout.expandRowHeight
            visible: column.portrait
            opacity: 1 - sheet.progress
            M3IconButton {
                x: 12
                anchors.verticalCenter: parent.verticalCenter
                visible: page.canScientific
                icon: page.scientificOpen ? "unfold_less" : "unfold_more"
                tooltip: page.scientificOpen ? qsTr("key.scientific_hide") : qsTr("key.scientific")
                onClicked: page.scientificOpen = !page.scientificOpen
            }
        }

        M3Spring {
            id: scientific
            kind: M3Spring.DefaultSpatial
            target: page.scientificShown ? 1 : 0
        }

        Keypad {
            id: keypad
            y: expandRow.y + expandRow.height
            width: parent.width
            height: implicitHeight
            calculator: calc
            layout: page.layout
            scientificOpen: page.scientificShown
            scientificProgress: Math.max(0, Math.min(1, scientific.value))
            typeOperator: op => page.typeOperator(op)
            opacity: 1 - sheet.progress
            enabled: !sheet.open
        }
    }
}
