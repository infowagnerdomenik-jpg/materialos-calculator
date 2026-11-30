// Fenster einer m3e-App: Farben, Hell/Dunkel, Systemleisten, Ebenen (Inhalt · Seiten · Überlagerungen),
// Zurück (Android-Taste/-Geste, Esc) und Randabstände (SafeArea, randlos auf Android).
// PC (Linux, Windows): eigener Fensterrahmen statt der Systemleiste – runde Ecken mit Schatten, eckig und
// randlos, wenn das Fenster maximiert, im Vollbild oder angedockt ist; Knöpfe und Ziehfläche liefern die
// Kopfzeilen (M3WindowControls, M3WindowDragArea), die Größe ändert man am Schattenrand.
//
//   M3AppWindow { title: "Rechner"; home: Component { RechnerSeite {} } }

import QtQuick
import QtQuick.Window
import QtQuick.Effects
import M3E

Window {
    id: win

    /// Startseite der App.
    property Component home
    /// Startbild: Icon der App (SVG im adaptiven 108er-Raster, sichtbarer Kreis r 36) – leer = kein Startbild.
    property string splashIcon: ""

    readonly property var c: M3Theme.colors
    /// Randabstände durch Systemleisten und Aussparungen (Pixel).
    readonly property real insetTop: contentItem.SafeArea.margins.top
    readonly property real insetBottom: contentItem.SafeArea.margins.bottom
    readonly property real insetLeft: contentItem.SafeArea.margins.left
    readonly property real insetRight: contentItem.SafeArea.margins.right

    // ── Eigener Fensterrahmen (PC) ──
    readonly property bool customFrame: M3Platform.desktop
    /// Platz für den Schatten rund ums Fenster (gehört zum Fenster; Apps rechnen ihn zur Startgröße dazu).
    readonly property real shadowSize: 28
    readonly property bool maximized: visibility === Window.Maximized || visibility === Window.FullScreen
    // angedockt: fragt nach jeder Größenänderung nach (das System dockt immer mit neuer Größe an)
    readonly property bool tiled: customFrame && width > 0 && height > 0 && visibility !== Window.Hidden
                                  && M3Platform.windowTiled(win)
    /// Eckig und ohne Schattenrand (maximiert, Vollbild, angedockt; Android immer).
    readonly property bool squared: !customFrame || maximized || tiled
    readonly property real frameMargin: squared ? 0 : shadowSize
    readonly property real frameRadius: squared ? 0 : 20

    function toggleMaximized() {
        if (visibility === Window.Maximized)
            showNormal()
        else
            showMaximized()
    }

    width: 412
    height: 860
    minimumWidth: 280
    minimumHeight: 320
    visible: true
    color: customFrame ? "transparent" : c["surface"]
    // Android: Inhalt unter Status- und Navigationsleiste (randlos), Abstände über SafeArea
    flags: M3Platform.android ? (Qt.Window | Qt.ExpandedClientAreaHint | Qt.NoTitleBarBackgroundHint)
                              : (Qt.Window | Qt.FramelessWindowHint)

    Component.onCompleted: {
        M3Ui.appWindow = win
        M3Ui.window = root
        M3Ui.backdrop = backdrop
        M3Ui.pageLayer = pageLayer
        M3Ui.overlayLayer = overlayLayer
        M3Platform.setSystemBars(M3Theme.dark)
        if (customFrame)
            M3Platform.prepareFramelessWindow(win)
    }

    // Erstes fertiges Bild (Startseite geladen): Android-Startbild weg (das gleich aussehende Startbild hier
    // liegt schon darunter), dann blendet dieses wie Android aus.
    property bool firstFrameDone: false
    onFrameSwapped: {
        if (!firstFrameDone && homeLoader.status === Loader.Ready) {
            firstFrameDone = true
            M3Platform.firstFrameShown()
            splash.exit()
        }
    }

    Connections {
        target: M3Theme
        function onColorsChanged() { M3Platform.setSystemBars(M3Theme.dark) }
    }

    // Fensterschatten (kräftiger als M3-Elevation, wie Desktop-Fenster; aktives Fenster deutlicher)
    Item {
        anchors.fill: frame
        visible: !win.squared
        RectangularShadow {
            anchors.fill: parent
            radius: win.frameRadius
            offset.y: 5
            blur: 24
            spread: 2
            color: Qt.rgba(0, 0, 0, win.active ? 0.55 : 0.35)
        }
        RectangularShadow {
            anchors.fill: parent
            radius: win.frameRadius
            blur: 4
            color: Qt.rgba(0, 0, 0, 0.25)
        }
    }

    /// Das eigentliche Fenster (PC: mit Abstand für den Schatten, runde Ecken über eine Maske).
    Item {
        id: frame
        anchors.fill: parent
        anchors.margins: win.frameMargin
        layer.enabled: win.frameRadius > 0
        layer.effect: MultiEffect {
            maskEnabled: true
            maskSource: frameMask
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }

        // Fokusbereich: Tasten gehen an die Startseite (bzw. an ein Eingabefeld darin); was dort niemand annimmt
        // (Zurück, Esc), landet hier
        FocusScope {
            id: root
            anchors.fill: parent
            focus: true
            LayoutMirroring.enabled: M3Strings.rtl
            LayoutMirroring.childrenInherit: true

            // Android unter 13 und Desktop: Zurück-Taste bzw. Esc
            Keys.onBackPressed: event => { event.accepted = M3Ui.back() }
            Keys.onEscapePressed: event => { event.accepted = M3Ui.back() }

            /// Alles, was Blur-Flächen weichzeichnen: Startseite und Seiten.
            Item {
                id: backdrop
                anchors.fill: parent

                Rectangle {
                    anchors.fill: parent
                    color: win.c["surface"]
                }

                Loader {
                    id: homeLoader
                    anchors.fill: parent
                    sourceComponent: win.home
                    focus: true
                    // die App selbst schreibt immer links → rechts, wo nötig (der Rechner), sonst wie die Sprache
                    LayoutMirroring.enabled: false
                    LayoutMirroring.childrenInherit: true
                }

                Item {
                    id: pageLayer
                    anchors.fill: parent
                }
            }

            /// Menüs, Dialoge, Snackbars.
            Item {
                id: overlayLayer
                anchors.fill: parent
            }
        }

        M3Splash {
            id: splash
            anchors.fill: parent
            icon: win.splashIcon
        }
    }

    Item {
        id: frameMask
        width: frame.width
        height: frame.height
        visible: false
        layer.enabled: true
        layer.smooth: true
        Rectangle {
            anchors.fill: parent
            radius: win.frameRadius
            color: "black"
            antialiasing: true
        }
    }

    // Größe ändern am Schattenrand (Ecken etwas größer, reichen ein Stück ins Fenster)
    component ResizeArea: MouseArea {
        property int edges
        visible: !win.squared
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton
        onPressed: win.startSystemResize(edges)
    }
    readonly property real grip: shadowSize + 4
    readonly property real cornerGrip: shadowSize + 16
    ResizeArea { edges: Qt.TopEdge; x: win.cornerGrip; width: win.width - 2 * win.cornerGrip; height: win.grip; cursorShape: Qt.SizeVerCursor }
    ResizeArea { edges: Qt.BottomEdge; x: win.cornerGrip; y: win.height - height; width: win.width - 2 * win.cornerGrip; height: win.grip; cursorShape: Qt.SizeVerCursor }
    ResizeArea { edges: Qt.LeftEdge; y: win.cornerGrip; width: win.grip; height: win.height - 2 * win.cornerGrip; cursorShape: Qt.SizeHorCursor }
    ResizeArea { edges: Qt.RightEdge; x: win.width - width; y: win.cornerGrip; width: win.grip; height: win.height - 2 * win.cornerGrip; cursorShape: Qt.SizeHorCursor }
    ResizeArea { edges: Qt.TopEdge | Qt.LeftEdge; width: win.cornerGrip; height: win.cornerGrip; cursorShape: Qt.SizeFDiagCursor }
    ResizeArea { edges: Qt.BottomEdge | Qt.RightEdge; x: win.width - width; y: win.height - height; width: win.cornerGrip; height: win.cornerGrip; cursorShape: Qt.SizeFDiagCursor }
    ResizeArea { edges: Qt.TopEdge | Qt.RightEdge; x: win.width - width; width: win.cornerGrip; height: win.cornerGrip; cursorShape: Qt.SizeBDiagCursor }
    ResizeArea { edges: Qt.BottomEdge | Qt.LeftEdge; y: win.height - height; width: win.cornerGrip; height: win.cornerGrip; cursorShape: Qt.SizeBDiagCursor }
}
