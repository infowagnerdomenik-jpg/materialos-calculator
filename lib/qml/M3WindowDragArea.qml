// Ziehfläche des eigenen Fensterrahmens (PC): ziehen verschiebt das Fenster (mit Andocken an Ränder, das
// macht das System), doppelt klicken maximiert bzw. stellt wieder her. Liegt hinter den Knöpfen einer Kopfzeile.

import QtQuick
import M3E

Item {
    enabled: M3Platform.desktop && M3Ui.appWindow !== null

    DragHandler {
        target: null
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad | PointerDevice.Stylus
        onActiveChanged: if (active) M3Ui.appWindow.startSystemMove()
    }
    TapHandler {
        acceptedDevices: PointerDevice.Mouse | PointerDevice.TouchPad | PointerDevice.Stylus
        onDoubleTapped: M3Ui.appWindow.toggleMaximized()
    }
}
