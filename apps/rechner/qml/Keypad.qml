// Tastenfeld in drei Anordnungen:
// * Hochformat: 5 Reihen (Höhe wie Google); aufgeklappt teilen sich 8 Reihen dieselbe Höhe
// * Querformat: Wissenschafts- und Haupttasten nebeneinander
// * kompakt (Splitscreen): 4 Reihen × 5
// Jede Taste ist genau einmal beschrieben; die Anordnungen wählen nur aus.

import QtQuick
import M3E
import Rechner

Item {
    id: keypad

    required property Calculator calculator
    /// Maße aus Rust (L.of: Anordnung, Tastenfeld-Höhe, Reihenhöhen)
    required property var layout
    property bool scientificOpen: false
    /// Stand der Aufklapp-Animation 0 … 1.
    property real scientificProgress: 0

    readonly property bool inverse: calculator.inverse
    readonly property bool degrees: calculator.degrees

    // ── Tasten ──
    function digit(d) { return {label: d, style: M3PadKey.Style.Surface, action: () => calculator.type(d)} }
    /// Rechenzeichen eingeben (die Seite übergibt dabei die gezeigte Zahl genau, wie Google).
    property var typeOperator: symbol => calculator.type(symbol, true)
    function operator(symbol, name) { return {label: symbol, style: M3PadKey.Style.Tonal, name: name, action: () => keypad.typeOperator(symbol)} }
    function fn(label, token, isOperator, name) { return {label: label, style: M3PadKey.Style.Tonal, name: name || "", action: () => isOperator ? keypad.typeOperator(token) : calculator.type(token)} }

    readonly property var clearKey: ({label: "AC", style: M3PadKey.Style.PrimaryContainer, name: "key.clear_all", action: () => calculator.clear()})
    readonly property var parenthesesKey: ({label: "( )", style: M3PadKey.Style.Tonal, name: "key.parentheses", action: () => calculator.toggleParenthesis()})
    readonly property var percentKey: operator("%", "key.percent")
    readonly property var divideKey: operator("÷", "key.divide")
    readonly property var multiplyKey: operator("×", "key.multiply")
    readonly property var minusKey: operator("−", "key.minus")
    readonly property var plusKey: operator("+", "key.plus")
    readonly property var decimalKey: ({label: M3Strings.decimal, style: M3PadKey.Style.Surface, name: "key.decimal", action: () => calculator.type(",")})
    readonly property var backspaceKey: ({label: "", icon: "backspace", style: M3PadKey.Style.Surface, name: "key.backspace", action: () => calculator.backspace()})
    readonly property var equalsKey: ({label: "=", style: M3PadKey.Style.Tertiary, name: "key.equals", action: () => calculator.equals()})

    /// Haupttasten: 5 Reihen × 4 (wie Pixel).
    readonly property var mainRows: [
        [clearKey, parenthesesKey, percentKey, divideKey],
        [digit("7"), digit("8"), digit("9"), multiplyKey],
        [digit("4"), digit("5"), digit("6"), minusKey],
        [digit("1"), digit("2"), digit("3"), plusKey],
        [digit("0"), decimalKey, backspaceKey, equalsKey]
    ]
    /// Kompakt für niedrige Fenster (Splitscreen), wie Google: 4 Reihen × 5.
    readonly property var compactRows: [
        [digit("7"), digit("8"), digit("9"), clearKey, multiplyKey],
        [digit("4"), digit("5"), digit("6"), parenthesesKey, minusKey],
        [digit("1"), digit("2"), digit("3"), percentKey, plusKey],
        [digit("0"), decimalKey, backspaceKey, divideKey, equalsKey]
    ]
    /// Wissenschaftliche Tasten wie Pixel: √ π ^ ! · Deg sin cos tan · Inv e ln log (mit Inv umgeschaltet).
    readonly property var scientificRows: [
        [
            inverse ? fn("x²", "²", true, "key.square") : fn("√", "√", false, "key.sqrt"),
            fn("π", "π"),
            fn("^", "^", true, "key.power"),
            fn("!", "!", true, "key.factorial")
        ],
        [
            {label: degrees ? "Rad" : "Deg", style: M3PadKey.Style.Tonal, name: degrees ? "key.to_rad" : "key.to_deg", action: () => calculator.toggleDegrees()},
            inverse ? fn("sin⁻¹", "sin⁻¹(") : fn("sin", "sin("),
            inverse ? fn("cos⁻¹", "cos⁻¹(") : fn("cos", "cos("),
            inverse ? fn("tan⁻¹", "tan⁻¹(") : fn("tan", "tan(")
        ],
        [
            {label: "Inv", style: inverse ? M3PadKey.Style.Primary : M3PadKey.Style.Tonal, name: "key.inverse", action: () => calculator.toggleInverse()},
            fn("e", "e"),
            inverse ? fn("eˣ", "e^(") : fn("ln", "ln("),
            inverse ? fn("10ˣ", "10^(") : fn("log", "log(")
        ]
    ]

    component KeyRow: Row {
        id: keyRow
        property var keys: []
        spacing: L.keyGap
        Repeater {
            model: keyRow.keys.length
            M3PadKey {
                required property int index
                readonly property var spec: keyRow.keys[index]
                width: (keyRow.width - (keyRow.keys.length - 1) * L.keyGap) / keyRow.keys.length
                height: keyRow.height
                label: spec.label
                icon: spec.icon || ""
                style: spec.style
                // eigener Name für den Screenreader („Mal“ statt „×“)
                accessibleName: spec.name ? qsTr(spec.name) : spec.label
                onClicked: spec.action()
            }
        }
    }

    // ── Hochformat: das Tastenfeld bleibt immer gleich hoch, aufgeklappt teilen sich acht Reihen den Platz (wie Google) ──
    readonly property real fiveRows: layout.fiveRows
    readonly property real eightRows: layout.eightRows
    // aufgeklappt: Reihen gehen mit der Animation von fünf auf acht über
    readonly property real scientificRow: scientificProgress * eightRows
    readonly property real mainRow: fiveRows + (eightRows - fiveRows) * scientificProgress
    readonly property real compactRow: layout.compactRow

    implicitHeight: layout.keypadHeight

    Column {
        visible: keypad.layout.mode === L.Portrait
        anchors.fill: parent
        anchors.leftMargin: L.edgePadding
        anchors.rightMargin: L.edgePadding

        Repeater {
            model: keypad.scientificRows.length
            Item {
                required property int index
                width: parent.width
                height: keypad.scientificRow + keypad.scientificProgress * L.keyGap
                KeyRow {
                    width: parent.width
                    height: keypad.scientificRow
                    visible: keypad.scientificRow >= 1
                    opacity: keypad.scientificProgress
                    enabled: keypad.scientificOpen
                    keys: keypad.scientificRows[index]
                }
            }
        }
        Column {
            width: parent.width
            spacing: L.keyGap
            Repeater {
                model: keypad.mainRows.length
                KeyRow {
                    required property int index
                    width: parent.width
                    height: keypad.mainRow
                    keys: keypad.mainRows[index]
                }
            }
        }
    }

    Row {
        visible: keypad.layout.mode === L.Landscape
        anchors.fill: parent
        anchors.leftMargin: L.edgePadding
        anchors.rightMargin: L.edgePadding
        spacing: 12
        readonly property real unit: (width - spacing) / 9

        Column {
            width: parent.unit * 4
            height: parent.height
            spacing: L.keyGap
            Repeater {
                model: keypad.scientificRows.length
                KeyRow {
                    required property int index
                    width: parent.width
                    height: (parent.height - 2 * L.keyGap) / 3
                    keys: keypad.scientificRows[index]
                }
            }
        }
        Column {
            width: parent.unit * 5
            height: parent.height
            spacing: L.keyGap
            Repeater {
                model: keypad.mainRows.length
                KeyRow {
                    required property int index
                    width: parent.width
                    height: (parent.height - 4 * L.keyGap) / 5
                    keys: keypad.mainRows[index]
                }
            }
        }
    }

    Column {
        visible: keypad.layout.mode === L.Compact
        anchors.fill: parent
        anchors.leftMargin: L.edgePadding
        anchors.rightMargin: L.edgePadding
        spacing: L.keyGap
        Repeater {
            model: keypad.compactRows.length
            KeyRow {
                required property int index
                width: parent.width
                height: keypad.compactRow
                keys: keypad.compactRows[index]
            }
        }
    }
}
