#!/bin/sh
# Baut den Rechner als Android-APK (Release) → target/. Signiert mit deinem Schlüssel; solange unten kein
# Passwort eingetragen oder die SSD mit dem Schlüssel nicht eingehängt ist, mit dem Debug-Schlüssel (nur zum Testen).
#
#   tools/build-apk.sh
#
# Erwartet (siehe README): Qt 6.12 für Android unter ~/Qt, Android SDK/NDK unter ~/Android/Sdk,
# JDK 17 unter ~/.local/share/m3e-qt-tools/jdk17, Rust mit Ziel aarch64-linux-android.
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
QT="${QT_ROOT:-$HOME/Qt/6.12.1}"
export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$(ls -d "$ANDROID_SDK_ROOT"/ndk/* | sort -V | tail -1)}"
export JAVA_HOME="${JAVA_HOME:-$HOME/.local/share/m3e-qt-tools/jdk17}"
export PATH="$HOME/.cargo/bin:$HOME/.local/share/m3e-qt-tools/venv/bin:$JAVA_HOME/bin:$PATH"

# ── Signieren ──
# Dein Schlüssel (für alle deinen Android-Apps):
RELEASE_KEY="/run/media/domenik/500GB Sata SSD/Programieren/ProjektBackup/key/key"
RELEASE_ALIAS="key0"
# Passwort: steht in tools/signing.local.sh (nur auf diesem PC, in .gitignore – kommt nie auf GitHub).
# Fehlt die Datei, dort eintragen:  RELEASE_PASSWORT="DEINPASSWORT"
RELEASE_PASSWORT="DEINPASSWORT"
[ -f "$ROOT/tools/signing.local.sh" ] && . "$ROOT/tools/signing.local.sh"

if [ -f "$RELEASE_KEY" ] && [ "$RELEASE_PASSWORT" != "DEINPASSWORT" ]; then
    echo "Signiere mit deinem Schlüssel ($RELEASE_ALIAS)"
    export QT_ANDROID_KEYSTORE_PATH="$RELEASE_KEY" QT_ANDROID_KEYSTORE_ALIAS="$RELEASE_ALIAS" \
           QT_ANDROID_KEYSTORE_STORE_PASS="$RELEASE_PASSWORT" QT_ANDROID_KEYSTORE_KEY_PASS="$RELEASE_PASSWORT"
else
    # Debug-Schlüssel (wie Android Studio: ~/.android/debug.keystore, Passwort „android“) – nur zum Testen
    echo "Signiere mit dem Debug-Schlüssel (Passwort nicht eingetragen oder Schlüssel nicht gefunden)"
    KEYSTORE="$HOME/.android/debug.keystore"
    if [ ! -f "$KEYSTORE" ]; then
        mkdir -p "$HOME/.android"
        keytool -genkeypair -v -keystore "$KEYSTORE" -storepass android -alias androiddebugkey -keypass android \
            -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
    fi
    export QT_ANDROID_KEYSTORE_PATH="$KEYSTORE" QT_ANDROID_KEYSTORE_ALIAS=androiddebugkey \
           QT_ANDROID_KEYSTORE_STORE_PASS=android QT_ANDROID_KEYSTORE_KEY_PASS=android
fi

# Build-Ordner ohne Leerzeichen im Pfad (androiddeployqt verträgt keine Leerzeichen in QML-Importpfaden)
BUILD="${M3E_BUILD_DIR:-$HOME/.cache/m3e-qt/android}"
"$QT/android_arm64_v8a/bin/qt-cmake" -S "$ROOT" -B "$BUILD" -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DQT_HOST_PATH="$QT/gcc_64" \
    -DANDROID_SDK_ROOT="$ANDROID_SDK_ROOT" \
    -DANDROID_NDK_ROOT="$ANDROID_NDK_ROOT" \
    -DQT_ANDROID_SIGN_APK=ON \
    -DQT_ANDROID_BUILD_ALL_ABIS=OFF
# alte Bibliotheken aus früheren Paketen entfernen (androiddeployqt kopiert nur dazu)
rm -rf "$BUILD/apps/rechner/android-build/libs" "$BUILD/apps/rechner/android-build/build" "$BUILD/apps/rechner/android-build/rechner.apk"
cmake --build "$BUILD" --target apk

VERSION=$(sed -n 's/^set(RECHNER_VERSION "\(.*\)")/\1/p' "$ROOT/apps/rechner/CMakeLists.txt")
APK=$(find "$BUILD/apps/rechner" -name "*release-signed.apk" | head -1)
[ -n "$APK" ] || APK=$(find "$BUILD/apps/rechner" -name "*.apk" | head -1)
mkdir -p "$ROOT/target"
NAME=$("$ROOT/tools/release-name.sh" a apk)
cp "$APK" "$ROOT/target/$NAME"
ls -la "$ROOT/target/$NAME"
