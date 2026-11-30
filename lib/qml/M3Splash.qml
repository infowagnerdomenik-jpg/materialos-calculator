// Startbild der App (alle Systeme): Hintergrundfarbe der App, mittig das Icon (Kreis, 160 px) – genau wie das
// Android-Startbild (res/drawable/launch_background), damit die Übergabe nicht zu sehen ist.
//
// exit() blendet aus wie Android seinen Startbildschirm (SplashScreen-Standardanimation): Das Icon
// verblasst und schrumpft leicht, kurz danach öffnet sich die Fläche als wachsender Kreis aus der Mitte.

import QtQuick
import QtQuick.Effects
import M3E

Item {
    id: splash

    /// Icon (SVG im adaptiven 108er-Raster); leer = kein Startbild.
    property string icon: ""

    /// Zeiten wie Android (ms): Icon ausblenden, Verzögerung und Dauer des Kreises.
    readonly property int iconFadeDuration: 133
    readonly property int revealDelay: 83
    readonly property int revealDuration: 350

    visible: icon !== "" && !done
    property bool done: false
    property real reveal: 0 // Radius des Lochs 0 … 1

    // Berührungen gehen nicht durch, solange das Startbild steht
    MouseArea {
        anchors.fill: parent
        enabled: splash.visible
    }

    function exit() {
        if (!visible) {
            done = true
            return
        }
        exitAnimation.start()
    }

    Item {
        id: face
        anchors.fill: parent
        layer.enabled: splash.reveal > 0
        layer.effect: MultiEffect {
            maskEnabled: true
            maskInverted: true
            maskSource: hole
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        Rectangle {
            anchors.fill: parent
            color: M3Theme.colors["surface"]
        }

        M3SvgImage {
            id: iconImage
            anchors.centerIn: parent
            width: 160
            height: 160
            source: splash.icon
            circle: true
            inset: 1 / 6 // sichtbarer Kreis des adaptiven Rasters (18 … 90 von 108)
        }
    }

    // Loch der Fläche: wachsender Kreis aus der Mitte
    Item {
        id: hole
        anchors.fill: parent
        visible: false
        layer.enabled: true
        Rectangle {
            readonly property real full: Math.sqrt(splash.width * splash.width + splash.height * splash.height)
            width: full * splash.reveal
            height: width
            radius: width / 2
            anchors.centerIn: parent
            color: "black"
            antialiasing: true
        }
    }

    ParallelAnimation {
        id: exitAnimation
        NumberAnimation {
            target: iconImage
            property: "opacity"
            to: 0
            duration: splash.iconFadeDuration
            easing.type: Easing.Linear
        }
        NumberAnimation {
            target: iconImage
            property: "scale"
            to: 0.9
            duration: splash.iconFadeDuration
            easing.type: Easing.InCubic
        }
        SequentialAnimation {
            PauseAnimation { duration: splash.revealDelay }
            NumberAnimation {
                target: splash
                property: "reveal"
                to: 1
                duration: splash.revealDuration
                easing.type: Easing.BezierSpline
                easing.bezierCurve: [0.05, 0.7, 0.1, 1, 1, 1] // M3 „emphasized decelerate“
            }
        }
        onFinished: splash.done = true
    }
}
