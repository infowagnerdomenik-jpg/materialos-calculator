// MaterialOS Rechner (Qt) – Material 3 Expressive nach Pixel-Rechner.

import QtQuick
import M3E
import Rechner

M3AppWindow {
    title: qsTr("app.name")
    // PC: Fenster in Rechner-Größe (Android nimmt immer den ganzen Bildschirm)
    // (dazu der Schattenrand des eigenen Fensterrahmens)
    width: M3Platform.android ? 412 : L.desktopWindowWidth + 2 * shadowSize
    height: M3Platform.android ? 860 : L.desktopWindowHeight + 2 * shadowSize
    minimumHeight: M3Platform.android ? 320 : L.desktopMinWindowHeight + 2 * shadowSize
    splashIcon: ":/icon/rechner.svg"
    home: Component { CalculatorPage {} }
}
