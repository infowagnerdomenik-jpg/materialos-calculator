#!/bin/sh
# Prüfhilfe: Rechner (Linux-Build) ohne Bildschirm starten, Skript ausführen, Bild speichern.
#   tools/shot.sh bild.png "calc.type('1'); calc.equals()" [breite höhe] [verzögerung-ms]
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$1"; SCRIPT="$2"; W="${3:-412}"; H="${4:-860}"; DELAY="${5:-2000}"
export M3E_DATA_DIR="${M3E_DATA_DIR:-$(mktemp -d)}"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=rhi QSG_RHI_BACKEND=opengl M3E_SCREENSHOT="$OUT" M3E_SCRIPT="$SCRIPT" M3E_SCREENSHOT_DELAY="$DELAY" \
  M3E_WINDOW_SIZE="${W}x${H}" timeout 30 "$ROOT/build/linux/apps/rechner/rechner"
