// Anzeige über dem Tastenfeld. Was wo wie groß steht, entscheidet der Anzeige-Plan in Rust
// (native/src/rechner/display.rs, Regeln und Maße an einer Stelle); hier wird nur danach gezeichnet:
// * vor „=“: oben groß die Eingabe, darunter die Vorschau
// * Fehler: Eingabe rot und kleiner, darunter die Meldung (bleibt immer sichtbar)
// * nach „=“: unten groß das Ergebnis, darüber klein der Ausdruck

import QtQuick
import M3E
import Rechner

Item {
    id: display

    required property Calculator calculator
    required property var layout
    property bool cursorVisible: true

    clip: true

    signal copyRequested()

    readonly property var c: M3Theme.colors
    /// Farbe von Ergebnis und Vorschau: wie die „=“-Taste.
    readonly property color resultColor: M3Theme.dark ? c["tertiary"] : c["on-tertiary-container"]
    readonly property real digitEm: M3Fonts.digitWidthEm
    readonly property string resultText: loc(calculator.displayText)
    /// Platz, den die Anzeige höchstens bekommt (danach plant sie Schriftgrößen und Zeilen); ihre echte Höhe
    /// ist die feste Höhe aus dem Plan (Eingabezeile + Vorschauzeile) – unabhängig vom Inhalt, damit der
    /// Verlauf darüber beim Tippen nicht verrutscht. Den Rest der Karte bekommt der Verlauf.
    property real planHeight: height
    readonly property real contentHeight: plan.fixedHeight
    readonly property var plan: calculator.displayPlan(layout.mode, width, planHeight, digitEm,
                                                       !!calculator.previewDigits || calculator.preview !== "",
                                                       !!calculator.resultDigits, resultText.length)

    // Zahlen in der Schreibweise der Sprache. Das Lesen von M3Strings.tag macht jede Bindung, die diese
    // Funktionen nutzt, vom Sprachwechsel abhängig (Methodenaufrufe allein verfolgt QML nicht).
    function loc(internal) {
        void M3Strings.tag
        return M3Strings.localize(internal)
    }
    function localized(internal) {
        return loc(calculator.group(internal))
    }

    // Langes Drücken markiert die Zahl wie Text (wie Google), darüber MS · M+ · M− · Kopieren – mit der ganzen
    // Zahl samt allen bisher berechneten Stellen. Langes Drücken bzw. Rechtsklick auf die Eingabe:
    // Ausschneiden · Kopieren · Einfügen (+ MR · MC, wenn etwas gespeichert ist). Antippen daneben,
    // Wischen oder eine neue Eingabe heben es auf.
    signal copyText(string text)
    property Item selectedField: null
    property bool inputBar: false
    readonly property Item activeField: display.calculator.showsResult ? result : preview
    readonly property bool hasMemory: display.calculator.memory !== ""
    function select() {
        const f = activeField
        if (!f || !f.visible || display.calculator.hasError || (f.text === "" && !f.digits))
            return
        M3Platform.haptic(M3Platform.Medium)
        inputBar = false
        selectedField = f
    }
    function selectInput() {
        M3Platform.haptic(M3Platform.Medium)
        selectedField = null
        inputBar = true
    }
    /// Gezeigte Zahl genau (alle berechneten Stellen) und ob die Vorschau gewischt ist – für Rechenzeichen.
    function preciseValue() {
        if (display.calculator.showsResult)
            return {value: result.fullText(), scrolled: false}
        return {value: preview.fullText(), scrolled: preview.offset > 0}
    }
    function deselect() {
        selectedField = null
        inputBar = false
    }
    /// Markierte Zahl in interner Schreibweise (bei endlosen Zahlen alle berechneten Stellen).
    function selectedValue() {
        const f = selectedField
        if (!f)
            return ""
        const full = f.fullText()
        if (full !== "")
            return full
        return display.calculator.showsResult ? display.calculator.displayText : display.calculator.preview
    }
    readonly property var barActions: {
        if (inputBar) {
            const edit = []
            if (display.calculator.expression !== "") {
                edit.push({label: qsTr("m3e.edit.cut"), run: () => display.cutInput()})
                edit.push({label: qsTr("m3e.edit.copy"), run: () => display.copyInput()})
            }
            edit.push({label: qsTr("m3e.edit.paste"), run: () => display.paste()})
            if (hasMemory) {
                edit.push({label: "MR", run: () => display.calculator.memoryRecall()})
                edit.push({label: "MC", run: () => display.calculator.memoryClear()})
            }
            return edit
        }
        if (!selectedField)
            return []
        const list = [{label: "MS", run: () => display.calculator.memoryStore(display.selectedValue())}]
        if (hasMemory) {
            list.push({label: "M+", run: () => display.calculator.memoryAdd(display.selectedValue())})
            list.push({label: "M−", run: () => display.calculator.memorySubtract(display.selectedValue())})
        }
        list.push({label: qsTr("m3e.edit.copy"), run: () => display.copyText(display.loc(display.selectedValue()))})
        return list
    }
    Connections {
        target: display.calculator
        function onChanged() { display.deselect() }
    }

    TapHandler {
        onLongPressed: display.select()
        onTapped: display.deselect()
    }
    // am PC: Rechtsklick markiert wie langes Drücken
    TapHandler {
        acceptedButtons: Qt.RightButton
        onTapped: display.select()
    }

    /// Ganze Eingabe kopieren / ausschneiden (Strg+C bzw. Strg+X); false, wenn sie leer ist.
    function copyInput() {
        if (display.calculator.expression === "")
            return false
        copyText(localized(display.calculator.expression))
        return true
    }
    function cutInput() {
        if (!copyInput())
            return false
        display.calculator.clear()
        return true
    }
    /// Zwischenablage an der Cursorstelle einfügen (Strg+V); Rust übersetzt Zahlen und Rechenzeichen.
    function paste() {
        display.calculator.paste(M3Strings.decimal, M3Strings.group, M3Platform.clipboardText())
    }

    /// Markierte Zahl kopieren (Strg+C); false, wenn nichts markiert ist.
    function copySelected() {
        if (!selectedField)
            return false
        copyText(loc(selectedValue()))
        deselect()
        return true
    }

    Item {
        id: box
        x: 24
        y: display.plan.top
        width: display.width - 48
        height: display.height - display.plan.top - display.plan.bottom

        // ───────── nach „=“: Ausdruck klein, Ergebnis groß (unten) ─────────
        Item {
            id: resultLines
            anchors.fill: parent
            visible: display.calculator.showsResult
            readonly property var digits: display.calculator.resultDigits

            Text {
                id: expressionLine
                visible: display.plan.expressionSize > 0
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: result.top
                height: 48
                text: display.localized(display.calculator.lastExpression)
                color: display.c["on-surface-variant"]
                font: M3Fonts.type(M3Fonts.DisplaySmall, false, Math.max(1, display.plan.expressionSize))
                fontSizeMode: Text.HorizontalFit
                // lesbar bleiben; was dann nicht passt, wird vorn mit „…“ gekürzt (das Ende bleibt sichtbar)
                minimumPixelSize: 20
                elide: Text.ElideLeft
                horizontalAlignment: Text.AlignRight
                verticalAlignment: Text.AlignVCenter
            }

            ResultField {
                id: result
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                height: implicitHeight
                digits: resultLines.digits
                text: display.resultText
                format: display.localized
                fontSize: display.plan.resultSize
                lineHeight: display.plan.lineHeight
                wordScale: display.plan.wordScale
                color: display.resultColor
                mutedColor: display.c["on-surface-variant"]
                scrollable: !!resultLines.digits
                dragArea: display
                selected: display.selectedField === result
                onDragStarted: display.deselect()
                accessibleName: qsTr("a11y.result")
                onMoreDigits: count => display.calculator.requestMoreDigits(count)
            }
        }

        // ───────── vor „=“: Eingabe groß (oben), darunter Vorschau bzw. Fehlermeldung ─────────
        Item {
            id: inputLines
            anchors.fill: parent
            visible: !display.calculator.showsResult

            readonly property bool error: display.calculator.hasError
            readonly property string text: display.resultText

            M3DisplayText {
                id: input
                width: parent.width
                height: implicitHeight
                availableHeight: display.plan.inputHeight
                text: inputLines.text
                cursor: M3Strings.displayCursor(inputLines.text, display.calculator.cursor)
                // Fehler wie bei Google: Ausdruck rot, breitere Schrift (wie die Meldung), kleiner
                font: inputLines.error ? M3Fonts.word(57) : M3Fonts.type(M3Fonts.DisplayLarge)
                color: inputLines.error ? display.c["error"] : display.c["on-surface"]
                maxSize: display.plan.inputMax
                minSize: display.plan.inputMin
                cursorColor: display.c["primary"]
                // wie Google: einzeilig, zu lang läuft der Anfang links aus dem Bild
                wrap: false
                cursorVisible: display.cursorVisible
                Accessible.role: Accessible.EditableText
                Accessible.name: qsTr("a11y.input")
                Accessible.description: inputLines.text

                // am PC: Rechtsklick auf die Eingabe → Bearbeiten-Leiste (nimmt den Klick ganz, die Anzeige sieht ihn nicht)
                TapHandler {
                    acceptedButtons: Qt.RightButton
                    gesturePolicy: TapHandler.ReleaseWithinBounds
                    onTapped: display.selectInput()
                }
                TapHandler {
                    onLongPressed: display.selectInput()
                    onTapped: eventPoint => {
                        const pos = input.positionAt(eventPoint.position.x, eventPoint.position.y)
                        display.calculator.setCursor(M3Strings.rawCursor(inputLines.text, pos))
                    }
                }
            }

            // Vorschau (so viele Stellen, wie in die Zeile passen) oder Fehlermeldung
            ResultField {
                id: preview
                visible: fontSize > 0
                anchors.left: parent.left
                anchors.right: parent.right
                y: input.height
                height: implicitHeight
                digits: display.calculator.previewDigits
                text: inputLines.error ? qsTr("error." + display.calculator.errorId) : display.loc(display.calculator.preview)
                format: display.localized
                fontSize: inputLines.error ? display.plan.errorSize : display.plan.previewSize
                lineHeight: display.plan.lineHeight
                wordScale: display.plan.wordScale
                color: inputLines.error ? display.c["error"] : display.resultColor
                mutedColor: display.c["on-surface-variant"]
                accessibleName: qsTr("a11y.preview")
                // wischbar wie das Ergebnis (wie Google), Stellen werden nachgeladen
                scrollable: !!display.calculator.previewDigits
                dragArea: display
                selected: display.selectedField === preview
                onDragStarted: display.deselect()
                onMoreDigits: count => display.calculator.requestMorePreviewDigits(count)
            }
        }
    }

    // Leiste über der markierten Zahl bzw. der Eingabe (schwebend wie bei Android-Textauswahl)
    Rectangle {
        id: actionBar
        visible: display.barActions.length > 0
        readonly property Item anchorItem: display.inputBar ? input : display.selectedField
        readonly property point anchorPoint: anchorItem ? anchorItem.mapToItem(display, anchorItem.width / 2, 0) : Qt.point(0, 0)
        width: actionRow.width + 16
        height: 48
        radius: height / 2
        x: Math.max(8, Math.min(display.width - width - 8, anchorPoint.x - width / 2))
        y: Math.max(0, anchorPoint.y - height - 12)
        color: display.c["surface-container-high"]
        z: 10

        M3Shadow {
            anchors.fill: parent
            z: -1
            radius: parent.radius
            level: 2
        }

        Row {
            id: actionRow
            anchors.centerIn: parent
            Repeater {
                model: display.barActions
                Item {
                    required property var modelData
                    width: label.implicitWidth + 32
                    height: 48
                    Text {
                        id: label
                        anchors.centerIn: parent
                        text: modelData.label
                        color: display.c["on-surface"]
                        font: M3Fonts.type(M3Fonts.LabelLarge)
                    }
                    TapHandler {
                        // erst ausführen (braucht die markierte Zahl), dann die Markierung aufheben
                        onTapped: {
                            modelData.run()
                            display.deselect()
                        }
                    }
                }
            }
        }
    }
}
