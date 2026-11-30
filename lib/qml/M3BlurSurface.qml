// Fläche mit Blur (M3 Expressive): zeichnet weich, was hinter ihr liegt, darüber eine tonale Tönung
// und eine feine Kontur. Blur ist weder Glas noch Transparenz: Die Fläche ist eingefärbt und nur so
// durchscheinend, dass der weichgezeichnete Hintergrund Tiefe gibt.
//
// Technik: Der Hintergrund-Inhalt (M3Ui.backdrop) wird unter der Fläche abgegriffen (ShaderEffectSource,
// mit Rand, damit der Blur an den Kanten nicht ausfranst), mit MultiEffect weichgezeichnet und auf die
// abgerundete Form beschnitten. Fällt bei hohem Kontrast oder `blurEnabled: false` auf eine volle Fläche zurück.

import QtQuick
import QtQuick.Effects
import M3E

Item {
    id: surface

    enum Level { Subtle, Medium, Strong }

    property color color: M3Theme.colors["surface-container-high"]
    property real radius: 28
    /// Einzelne Ecken (−1 = `radius`).
    property real topLeftRadius: -1
    property real topRightRadius: -1
    property real bottomLeftRadius: -1
    property real bottomRightRadius: -1
    property int elevation: 2
    property int level: M3BlurSurface.Level.Medium
    property bool border: true
    property bool blurEnabled: true
    /// Deckkraft von Tönung, Kontur und Schatten (der Blur selbst ist sofort voll da, wie in m3e).
    property real fade: 1
    /// Stärke des Blurs 0 … 1 (z. B. zum Ausklingen beim Schließen).
    property real blurAmount: 1

    default property alias content: contentItem.data

    readonly property var c: M3Theme.colors
    readonly property bool useBlur: blurEnabled && M3Theme.contrast < 0.9 && M3Ui.backdrop !== null
    // Stufen wie m3e: (Sigma, Deckkraft der Tönung)
    readonly property real sigma: level === M3BlurSurface.Level.Subtle ? 16 : (level === M3BlurSurface.Level.Strong ? 32 : 24)
    /// Eigene Deckkraft der Tönung (−1 = nach Stufe).
    property real tintAlpha: -1
    readonly property real tint: {
        if (tintAlpha >= 0)
            return tintAlpha
        const base = level === M3BlurSurface.Level.Subtle ? 0.86 : (level === M3BlurSurface.Level.Strong ? 0.76 : 0.80)
        return M3Theme.amoled ? Math.min(0.92, base + 0.06) : base
    }
    readonly property real pad: sigma * 2

    function corner(r) { return r < 0 ? radius : r }

    M3Shadow {
        anchors.fill: parent
        level: surface.elevation
        // RectangularShadow kennt nur einen Radius: der größte, sonst ragen eckige Schatten über runde Ecken
        radius: Math.max(surface.corner(surface.topLeftRadius), surface.corner(surface.topRightRadius),
                         surface.corner(surface.bottomLeftRadius), surface.corner(surface.bottomRightRadius))
        strength: surface.fade
        visible: surface.elevation > 0
    }

    // ── Blur des Hintergrunds unter der Fläche ──
    Item {
        id: blurLayer
        anchors.fill: parent
        visible: surface.useBlur

        // Abgegriffener Bereich: Fläche plus Rand, aber nie über den Hintergrund hinaus. Außerhalb gäbe es
        // nur Leere, die der Blur als hellen bzw. dunklen Streifen an den Rand zöge; so wiederholt der Blur
        // an der Bildschirmkante die letzten Pixel (ClampToEdge). Jedes Bild neu: die Fläche kann sich bewegen.
        property rect region: Qt.rect(0, 0, 0, 0)
        property rect local: Qt.rect(0, 0, 0, 0)
        function track() {
            const back = M3Ui.backdrop
            if (!back)
                return
            const a = surface.mapToItem(back, -surface.pad, -surface.pad)
            const b = surface.mapToItem(back, surface.width + surface.pad, surface.height + surface.pad)
            const x0 = Math.max(0, a.x), y0 = Math.max(0, a.y)
            const x1 = Math.min(back.width, b.x), y1 = Math.max(y0, Math.min(back.height, b.y))
            region = Qt.rect(x0, y0, Math.max(0, x1 - x0), y1 - y0)
            const p = surface.mapFromItem(back, x0, y0)
            const q = surface.mapFromItem(back, Math.max(x0, x1), y1)
            local = Qt.rect(p.x, p.y, q.x - p.x, q.y - p.y)
        }
        FrameAnimation {
            running: blurLayer.visible && surface.visible
            onTriggered: blurLayer.track()
        }
        Component.onCompleted: track()

        ShaderEffectSource {
            id: grab
            sourceItem: M3Ui.backdrop
            sourceRect: blurLayer.region
            live: true
            hideSource: false
            visible: false
            width: Math.max(1, blurLayer.local.width)
            height: Math.max(1, blurLayer.local.height)
        }

        Item {
            id: mask
            width: Math.max(1, blurLayer.local.width)
            height: Math.max(1, blurLayer.local.height)
            visible: false
            layer.enabled: true
            Rectangle {
                x: -blurLayer.local.x
                y: -blurLayer.local.y
                width: surface.width
                height: surface.height
                radius: surface.radius
                topLeftRadius: surface.corner(surface.topLeftRadius)
                topRightRadius: surface.corner(surface.topRightRadius)
                bottomLeftRadius: surface.corner(surface.bottomLeftRadius)
                bottomRightRadius: surface.corner(surface.bottomRightRadius)
                color: "black"
                antialiasing: true
            }
        }

        MultiEffect {
            x: blurLayer.local.x
            y: blurLayer.local.y
            width: Math.max(1, blurLayer.local.width)
            height: Math.max(1, blurLayer.local.height)
            source: grab
            autoPaddingEnabled: false
            blurEnabled: true
            blurMax: 64
            blur: Math.min(1, surface.sigma * 2 / 64) * surface.blurAmount
            maskEnabled: true
            maskSource: mask
            maskThresholdMin: 0.5
            maskSpreadAtMin: 1
        }
    }

    // ── Tönung und Kontur ──
    Rectangle {
        anchors.fill: parent
        radius: surface.radius
        topLeftRadius: surface.corner(surface.topLeftRadius)
        topRightRadius: surface.corner(surface.topRightRadius)
        bottomLeftRadius: surface.corner(surface.bottomLeftRadius)
        bottomRightRadius: surface.corner(surface.bottomRightRadius)
        color: surface.useBlur ? M3Theme.alpha(surface.color, surface.tint * surface.fade) : M3Theme.alpha(surface.color, surface.fade)
        border.width: surface.border ? 1 : 0
        border.color: M3Theme.alpha(surface.c["outline-variant"], (M3Theme.dark ? 0.36 : 0.48) * surface.fade)
        antialiasing: true
    }

    Item {
        id: contentItem
        anchors.fill: parent
        opacity: surface.fade
    }
}
