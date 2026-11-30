# MaterialOS Rechner (Qt) – Paket de.materialos.qt.Calculator (neben dem Flutter-Rechner installierbar).
set(RECHNER_VERSION "1.0.0")
set(RECHNER_BUILD "30")
# Nur für Dateinamen (tools/release-name.sh): Weicht eine Plattform ab, bekommt sie eine eigene Nummer, die an
# den Namen angehängt wird (materialos-rechner-v2.1.10-w2.1.11.exe). Leer = wie RECHNER_VERSION.
# w Windows · a Android · l Linux (alle Linux-Pakete) · f Flatpak · r RPM · d DEB (f/r/d gehen vor l)
set(RECHNER_VERSION_W "")
set(RECHNER_VERSION_A "")
set(RECHNER_VERSION_L "")
set(RECHNER_VERSION_F "")
set(RECHNER_VERSION_R "")
set(RECHNER_VERSION_D "")

qt_add_executable(rechner
    src/main.cpp
)

qt_add_qml_module(rechner
    URI Rechner
    VERSION 1.0
    QML_FILES
        qml/Main.qml
        qml/CalculatorPage.qml
        qml/TopBar.qml
        qml/Display.qml
        qml/ResultField.qml
        qml/Keypad.qml
        qml/HistoryList.qml
    SOURCES
        src/appinfo.h
        src/calculator.h src/calculator.cpp
        src/layout.h src/layout.cpp
)

# Sprachen des Rechners (unverändert aus m3e) und App-Icon
file(GLOB RECHNER_LANGUAGES "${M3E_ROOT}/apps/rechner/sprachen/*.txt")
foreach(f ${RECHNER_LANGUAGES})
    get_filename_component(name "${f}" NAME)
    set_source_files_properties("${f}" PROPERTIES QT_RESOURCE_ALIAS "sprachen/${name}")
endforeach()
qt_add_resources(rechner "rechner_assets" PREFIX "/" FILES ${RECHNER_LANGUAGES} icon/rechner.svg icon/rechner-rund.svg)

# Kennung der Desktop-Datei (Fenster ↔ Startmenü-Eintrag, Taskleisten-Icon). Jede Linux-Installationsart hat
# ihre eigene, damit sie sich nicht verdecken: Flatpak de.materialos.qt.Calculator (= App-ID), RPM
# de.materialos.qt.Calculator.rpm, Entwickler-Build …Devel (tools/install-linux.sh).
set(RECHNER_DESKTOP_ID "de.materialos.qt.Calculator" CACHE STRING "Kennung der Desktop-Datei")
target_compile_definitions(rechner PRIVATE RECHNER_VERSION="${RECHNER_VERSION}" RECHNER_BUILD="${RECHNER_BUILD}"
                           RECHNER_DESKTOP_ID="${RECHNER_DESKTOP_ID}")
target_include_directories(rechner PRIVATE src)
target_link_libraries(rechner PRIVATE m3e m3eplugin)
# Prüfhilfen (M3E_SCRIPT, M3E_TOUCH, M3E_KEYS …) nur in Entwickler-Builds für den PC; Pakete (RPM, Flatpak,
# Windows) bauen ohne: -DRECHNER_TEST_HOOKS=OFF
option(RECHNER_TEST_HOOKS "Prüfhilfen für tools/test.sh und tools/shot.sh" ON)
if(NOT ANDROID AND RECHNER_TEST_HOOKS)
    find_package(Qt6 REQUIRED COMPONENTS Test)
    target_link_libraries(rechner PRIVATE Qt6::Test)
    target_compile_definitions(rechner PRIVATE M3E_TOUCH_TEST)
endif()

# Windows: Icon der .exe (Explorer, Taskleiste)
if(WIN32)
    target_sources(rechner PRIVATE icon/rechner.rc)
endif()

set_target_properties(rechner PROPERTIES
    OUTPUT_NAME rechner
    WIN32_EXECUTABLE TRUE
)

if(ANDROID)
    # Android-Paket: Manifest und Ressourcen der App + Java-Hülle der Bibliothek (Predictive Back)
    set(RECHNER_PACKAGE_DIR "${CMAKE_CURRENT_BINARY_DIR}/android-package")
    file(REMOVE_RECURSE "${RECHNER_PACKAGE_DIR}")
    file(COPY "${CMAKE_CURRENT_SOURCE_DIR}/android/" DESTINATION "${RECHNER_PACKAGE_DIR}")
    file(COPY "${M3E_ANDROID_SOURCES}/src" DESTINATION "${RECHNER_PACKAGE_DIR}")
    set_target_properties(rechner PROPERTIES
        QT_ANDROID_PACKAGE_SOURCE_DIR "${RECHNER_PACKAGE_DIR}"
        QT_ANDROID_PACKAGE_NAME "de.materialos.qt.Calculator"
        QT_ANDROID_APP_NAME "Rechner"
        QT_ANDROID_VERSION_NAME "${RECHNER_VERSION}"
        QT_ANDROID_VERSION_CODE "${RECHNER_BUILD}"
        QT_ANDROID_MIN_SDK_VERSION 28
        QT_ANDROID_TARGET_SDK_VERSION 36
        # Bibliotheken gepackt (kleinerer Download; Android entpackt sie bei der Installation)
        QT_ANDROID_LEGACY_PACKAGING ON
    )
    # Nur, was der Rechner braucht: keine Debug-, Netzwerk-, Bildformat- oder Offscreen-Plugins
    qt_import_plugins(rechner
        EXCLUDE_BY_TYPE qmltooling imageformats iconengines tls networkinformation
        EXCLUDE Qt6::QOffscreenIntegrationPlugin)
    # Debug-Symbole nicht ins Paket
    target_link_options(rechner PRIVATE $<$<CONFIG:Release>:-s>)
endif()

# Tests der Logik laufen in Rust (cargo test in native/), die Oberfläche prüft tools/test.sh.
