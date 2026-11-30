// Ziehgriff (M3E: 32 × 4 abgerundete Pille).

import QtQuick
import M3E

Rectangle {
    implicitWidth: 32
    implicitHeight: 4
    radius: height / 2
    color: M3Theme.alpha(M3Theme.colors["on-surface-variant"], 0.6)
}
