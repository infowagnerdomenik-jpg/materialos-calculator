// Ziffernzeile wie bei Googles Rechner (Ergebnis oder Vorschau): schmale, gleich breite Ziffern in der
// Größe aus dem Anzeige-Plan.
//
// Mit `digits` (endlose Zahl) wird die Zeile mit Stellen gefüllt; ist `scrollable` gesetzt, lässt sie sich
// seitlich wischen (Finger, Maus, Mausrad) – dann steht vorn „…“ und hinten grau „E−n“ (n = Position der
// letzten sichtbaren Stelle). Ohne `digits` zeigt sie `text` (endliche Zahl oder Fehlermeldung).

import QtQuick
import M3E

Item {
    id: field

    /// {negative, integer, fraction} oder null
    property var digits: null
    property string text: ""
    /// Schriftgröße der Ziffern (px), Zeilenhöhe und Wortgröße relativ dazu – aus dem Anzeige-Plan (Rust).
    property real fontSize: 30
    property real lineHeight: 1.25
    property real wordScale: 1.158
    property color color
    property color mutedColor
    property bool scrollable: false
    /// Macht aus einer internen Zahl Anzeigetext (Tausendertrennung, Schreibweise der Sprache).
    property var format: s => s
    property string accessibleName: ""
    /// Fläche, auf der seitliches Wischen die Stellen verschiebt (Standard: die Zeile selbst). Die Anzeige gibt
    /// sich selbst an, damit man nicht genau die schmale Zeile treffen muss.
    property Item dragArea: field

    signal moreDigits(int count)
    /// Wischen beginnt (hebt eine Markierung auf).
    signal dragStarted()

    /// Markiert (langes Drücken, wie Google): die Zeile ist hinterlegt wie ausgewählter Text.
    property bool selected: false
    /// Die ganze Zahl wie gerechnet – bei endlosen Zahlen mit allen bisher berechneten Stellen (intern).
    function fullText() {
        if (digits)
            return (digits.negative ? "−" : "") + digits.integer + "," + digits.fraction
        return ""
    }

    // Breite einer Ziffer bei der Schriftgröße
    readonly property real advance100: M3Fonts.advance(M3Fonts.tabular(100), "0")
    readonly property real size: fontSize
    readonly property real charWidth: advance100 * size / 100
    /// Zeichen, die nicht zu einer Zahl gehören, machen den Text zum Wort (Fehlermeldung).
    readonly property bool isWord: !digits && /[^\d\s.,'’−+\-E∞…]/.test(text)

    implicitHeight: size * (isWord ? wordScale : 1) * lineHeight
    clip: true

    Accessible.role: Accessible.StaticText
    Accessible.name: accessibleName
    Accessible.description: line.text

    // ── Verschiebung beim Wischen (in Zeichen) ──
    property real offset: 0
    property real velocity: 0
    readonly property string head: digits ? format((digits.negative ? "−" : "") + digits.integer + ",") : ""
    readonly property int capacity: Math.floor(width / charWidth)
    readonly property int free: Math.max(1, capacity - head.length)
    readonly property real maxOffset: scrollable && digits ? Math.max(0, digits.fraction.length - free) : 0
    readonly property int shift: Math.floor(Math.max(0, Math.min(maxOffset, offset)))

    onDigitsChanged: {
        // andere Zahl → wieder an den Anfang (nachgeladene Stellen derselben Zahl behalten die Lage)
        if (!digits || !lastDigits || lastDigits.integer !== digits.integer || lastDigits.negative !== digits.negative
                || lastDigits.fraction.substring(0, 40) !== digits.fraction.substring(0, 40))
            offset = 0
        lastDigits = digits
    }
    property var lastDigits: null

    function scrollBy(chars) {
        offset = Math.max(0, Math.min(maxOffset, offset + chars))
        if (digits)
            moreDigits(digits.fraction.length + (offset + 400 > maxOffset ? 600 : 0))
    }

    // Anzeige: endlose Zahl (mit „…“ und „E−n“) oder Text
    readonly property string firstDigits: digits ? head + digits.fraction.substring(0, Math.min(free, digits.fraction.length)) : ""
    readonly property string position: "E−" + (free + shift)
    readonly property string shownDigits: {
        if (!digits)
            return ""
        if (shift === 0)
            return firstDigits
        const last = free + shift
        const visible = Math.max(1, capacity - 1 - position.length)
        return "…" + digits.fraction.substring(Math.max(0, last - visible), last)
    }

    // Markierung wie ausgewählter Text
    Rectangle {
        visible: field.selected
        readonly property real textWidth: field.digits ? digitsRow.width : Math.min(field.width, plainText.contentWidth)
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        width: textWidth
        height: parent.height
        color: M3Theme.alpha(M3Theme.colors["primary"], 0.38)
    }

    Row {
        id: digitsRow
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        visible: !!field.digits
        Text {
            id: line
            text: field.digits ? field.shownDigits : field.text
            color: field.color
            font: M3Fonts.tabular(field.size)
        }
        Text {
            visible: field.shift > 0
            text: field.position
            color: field.mutedColor
            font: M3Fonts.tabular(field.size)
        }
    }

    // endliche Zahl oder Wort (breiter und größer wie bei Google); zu lang → kleiner
    Text {
        id: plainText
        visible: !field.digits
        anchors.fill: parent
        text: field.text
        color: field.color
        font: field.isWord ? M3Fonts.word(field.size * field.wordScale) : M3Fonts.tabular(field.size)
        fontSizeMode: Text.HorizontalFit
        minimumPixelSize: 6
        horizontalAlignment: Text.AlignRight
        verticalAlignment: Text.AlignVCenter
    }

    // Wischen mit Schwung (Finger/Maus) und Mausrad
    DragHandler {
        id: drag
        parent: field.dragArea
        enabled: field.scrollable && !!field.digits && field.visible
        target: null
        xAxis.enabled: true
        yAxis.enabled: false
        property real lastX: 0
        onActiveChanged: {
            if (active) {
                field.dragStarted()
                fling.running = false
                lastX = 0
                tracker.reset(centroid.scenePosition.x)
            } else {
                // Tempo aus Qt (echte Zeitstempel der Ereignisse); nur wenn das fehlt, die eigene Messung
                field.velocity = -tracker.best(centroid.velocity.x) / field.charWidth
                if (Math.abs(field.velocity) > 2)
                    fling.running = true
            }
        }
        onTranslationChanged: {
            tracker.add(centroid.scenePosition.x)
            field.scrollBy(-(translation.x - lastX) / field.charWidth)
            lastX = translation.x
        }
    }
    M3VelocityTracker { id: tracker }
    WheelHandler {
        parent: field.dragArea
        enabled: field.scrollable && !!field.digits && field.visible
        onWheel: event => {
            const delta = event.pixelDelta.x !== 0 || event.pixelDelta.y !== 0 ? -(event.pixelDelta.x + event.pixelDelta.y) : -(event.angleDelta.x + event.angleDelta.y) / 8
            field.scrollBy(delta / field.charWidth)
        }
    }
    FrameAnimation {
        id: fling
        onTriggered: {
            field.velocity *= Math.exp(-2.5 * frameTime)
            field.scrollBy(field.velocity * frameTime)
            if (Math.abs(field.velocity) < 2 || field.offset <= 0 || field.offset >= field.maxOffset)
                running = false
        }
    }
}
