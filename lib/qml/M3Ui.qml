// Zentrale der App-Oberfläche: Ebenen des Fensters, offene Überlagerungen und Zurück.
//
// * Seiten (showPage) liegen im Hintergrund-Inhalt – Dialoge darüber zeichnen sie mit Blur weich.
// * Menüs, Dialoge, Snackbars (showMenu, showDialog, showSnackbar) liegen in der obersten Ebene.
// * Zurück (Taste, Geste, Esc) schließt zuerst die oberste Überlagerung, dann eingetragene Bereiche
//   (pushBack, z. B. der offene Verlauf). Ist nichts offen, gehört die Geste dem System.

pragma Singleton
import QtQuick
import M3E

QtObject {
    id: ui

    /// Gesetzt von M3AppWindow.
    property var appWindow: null
    property Item window: null
    property Item backdrop: null
    property Item pageLayer: null
    property Item overlayLayer: null

    /// Randabstände durch Systemleisten und Aussparungen (px) – eine Stelle für alle Seiten.
    readonly property real insetTop: appWindow ? appWindow.insetTop : 0
    readonly property real insetBottom: appWindow ? appWindow.insetBottom : 0
    readonly property real insetLeft: appWindow ? appWindow.insetLeft : 0
    readonly property real insetRight: appWindow ? appWindow.insetRight : 0

    /// Offene Einträge, neuester zuletzt: {close(), start(left)?, progress(p)?, cancel()?}.
    property var backStack: []
    readonly property bool canGoBack: backStack.length > 0

    onCanGoBackChanged: M3Platform.backEnabled = canGoBack

    function pushBack(entry) {
        if (backStack.indexOf(entry) < 0)
            backStack = backStack.concat([entry])
    }

    function removeBack(entry) {
        const i = backStack.indexOf(entry)
        if (i >= 0) {
            const copy = backStack.slice()
            copy.splice(i, 1)
            backStack = copy
        }
    }

    /// Schließt die oberste Überlagerung; false, wenn nichts offen ist.
    function back() {
        if (backStack.length === 0)
            return false
        backStack[backStack.length - 1].close()
        return true
    }

    function top() {
        return backStack.length > 0 ? backStack[backStack.length - 1] : null
    }

    property Connections platform: Connections {
        target: M3Platform
        function onBackInvoked() { ui.back() }
        function onBackStarted(left) { const t = ui.top(); if (t && t.start) t.start(left) }
        function onBackProgressed(progress) { const t = ui.top(); if (t && t.progress) t.progress(progress) }
        function onBackCancelled() { const t = ui.top(); if (t && t.cancel) t.cancel() }
    }

    // ── Seiten, Menüs, Dialoge, Snackbar ──

    property Component pageHost: Component { M3PageHost {} }
    property Component menuHost: Component { M3MenuHost {} }
    property Component dialogHost: Component { M3DialogHost {} }
    property Component snackbarHost: Component { M3SnackbarHost {} }
    property Item snackbar: null

    /// Öffnet eine Seite über der App. `content` ist eine Component; sie bekommt `page` (mit close()).
    function showPage(content, properties) {
        return pageHost.createObject(pageLayer, {content: content, contentProperties: properties || {}})
    }

    /// Menü am Anker: items = [{label, icon, action}], onSelect(index) optional.
    function showMenu(anchor, items, onSelect) {
        const p = anchor.mapToItem(overlayLayer, 0, 0)
        return menuHost.createObject(overlayLayer, {
            anchorRect: Qt.rect(p.x, p.y, anchor.width, anchor.height),
            items: items,
            onSelectCallback: onSelect || null
        })
    }

    /// Dialog; `content` bekommt `dialog` (mit close()). blur: Fläche zeichnet weich, was dahinter liegt.
    function showDialog(content, blur, properties) {
        return dialogHost.createObject(overlayLayer, {content: content, blur: !!blur, contentProperties: properties || {}})
    }

    function showSnackbar(text, durationMs) {
        if (snackbar)
            snackbar.dismissNow()
        snackbar = snackbarHost.createObject(overlayLayer, {text: text, duration: durationMs || 4000})
        return snackbar
    }
}
