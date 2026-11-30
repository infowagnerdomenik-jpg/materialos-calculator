# m3e-qt – Material 3 Expressive für Qt Quick (QML-Modul „M3E“, statisch in jede App gelinkt).
#
# Rust: der Kern aus m3e (m3e-core) und app-eigene Kerne werden über native/ zu einer statischen
# Bibliothek gebündelt (cargo, passend zur Zielplattform). Gemeinsame Dateien (Schrift, Symbole,
# Sprachen) kommen unverändert aus ../m3e.

set(M3E_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../../m3e" CACHE PATH "m3e-Ordner (Flutter-Original) mit Rust-Kern, Schrift, Symbolen, Sprachen")

# ── Rust-Bündel ──
if(ANDROID)
    if(ANDROID_ABI STREQUAL "arm64-v8a")
        set(M3E_RUST_TARGET aarch64-linux-android)
    elseif(ANDROID_ABI STREQUAL "x86_64")
        set(M3E_RUST_TARGET x86_64-linux-android)
    else()
        message(FATAL_ERROR "Nicht unterstützte Android-ABI: ${ANDROID_ABI}")
    endif()
    set(M3E_RUST_LIB "${CMAKE_BINARY_DIR}/cargo/${M3E_RUST_TARGET}/release/libm3eqt_native.a")
    set(M3E_CARGO_TARGET --target ${M3E_RUST_TARGET})
    # m3e-core und rechner-core bauen nebenbei auch ihre .so (für Flutter) – dafür braucht cargo den NDK-Linker
    string(TOUPPER "${M3E_RUST_TARGET}" M3E_RUST_TARGET_ENV)
    string(REPLACE "-" "_" M3E_RUST_TARGET_ENV "${M3E_RUST_TARGET_ENV}")
    set(M3E_NDK_BIN "${ANDROID_NDK}/toolchains/llvm/prebuilt/linux-x86_64/bin")
    set(M3E_CARGO_ENV
        "CARGO_TARGET_${M3E_RUST_TARGET_ENV}_LINKER=${M3E_NDK_BIN}/${M3E_RUST_TARGET}28-clang"
        "AR_${M3E_RUST_TARGET}=${M3E_NDK_BIN}/llvm-ar"
        "CC_${M3E_RUST_TARGET}=${M3E_NDK_BIN}/${M3E_RUST_TARGET}28-clang")
elseif(WIN32 AND MINGW)
    # Windows mit MinGW (auch von Linux aus über Fedoras mingw64-Qt gebaut)
    set(M3E_RUST_TARGET x86_64-pc-windows-gnu)
    set(M3E_RUST_LIB "${CMAKE_BINARY_DIR}/cargo/${M3E_RUST_TARGET}/release/libm3eqt_native.a")
    set(M3E_CARGO_TARGET --target ${M3E_RUST_TARGET})
    find_program(M3E_MINGW_GCC x86_64-w64-mingw32-gcc REQUIRED)
    set(M3E_CARGO_ENV "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=${M3E_MINGW_GCC}")
elseif(WIN32)
    set(M3E_RUST_LIB "${CMAKE_BINARY_DIR}/cargo/release/m3eqt_native.lib")
else()
    set(M3E_RUST_LIB "${CMAKE_BINARY_DIR}/cargo/release/libm3eqt_native.a")
endif()

find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" REQUIRED)
file(GLOB_RECURSE M3E_RUST_SOURCES CONFIGURE_DEPENDS
    "${CMAKE_CURRENT_SOURCE_DIR}/../native/src/*.rs"
    "${M3E_ROOT}/crates/m3e-core/src/*.rs"
    "${M3E_ROOT}/apps/rechner/native/src/*.rs")
add_custom_command(
    OUTPUT "${M3E_RUST_LIB}"
    COMMAND ${CMAKE_COMMAND} -E env CARGO_TARGET_DIR=${CMAKE_BINARY_DIR}/cargo ${M3E_CARGO_ENV}
            ${CARGO} build --release --manifest-path "${CMAKE_CURRENT_SOURCE_DIR}/../native/Cargo.toml" ${M3E_CARGO_TARGET}
    DEPENDS ${M3E_RUST_SOURCES} "${CMAKE_CURRENT_SOURCE_DIR}/../native/Cargo.toml"
    COMMENT "Rust-Kerne bauen (m3e-core, rechner-core)"
    VERBATIM)
add_custom_target(m3e_rust DEPENDS "${M3E_RUST_LIB}")
add_library(m3e_native STATIC IMPORTED GLOBAL)
set_target_properties(m3e_native PROPERTIES IMPORTED_LOCATION "${M3E_RUST_LIB}")
add_dependencies(m3e_native m3e_rust)

# ── QML-Modul ──
qt_add_library(m3e STATIC)

set(M3E_QML
    qml/M3Ui.qml
    qml/M3AppWindow.qml
    qml/M3WindowControls.qml
    qml/M3WindowDragArea.qml
    qml/M3Overlay.qml
    qml/M3Splash.qml
    qml/M3Pressable.qml
    qml/M3IconButton.qml
    qml/M3Button.qml
    qml/M3PadKey.qml
    qml/M3Shadow.qml
    qml/M3BlurSurface.qml
    qml/M3DragHandle.qml
    qml/M3SheetHandleBar.qml
    qml/M3Divider.qml
    qml/M3PageHost.qml
    qml/M3MenuHost.qml
    qml/M3DialogHost.qml
    qml/M3SnackbarHost.qml
    qml/M3SettingsPage.qml
    qml/M3Group.qml
    qml/M3Row.qml
    qml/M3SettingsSection.qml
    qml/M3Switch.qml
    qml/M3Radio.qml
    qml/M3ChoiceCircle.qml
    qml/M3TextField.qml
    qml/M3HueWheel.qml
    qml/M3DesignPage.qml
    qml/M3LanguagePage.qml
    qml/M3AboutPage.qml
    qml/M3LicensesPage.qml
    qml/M3TextPage.qml
)
set_source_files_properties(qml/M3Ui.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

qt_add_qml_module(m3e
    URI M3E
    VERSION 1.0
    QML_FILES ${M3E_QML}
    SOURCES
        src/core.h src/core.cpp
        src/spring.h src/spring.cpp
        src/platform.h src/platform.cpp
        src/settings.h src/settings.cpp
        src/theme.h src/theme.cpp
        src/m3strings.h src/m3strings.cpp
        src/fonts.h src/fonts.cpp
        src/paint.h src/paint.cpp
        src/displaytext.h src/displaytext.cpp
        src/stagedsheet.h src/stagedsheet.cpp
        src/velocitytracker.h src/velocitytracker.cpp
        src/rust.h
        src/licenses.h src/licenses.cpp
)

# Gemeinsame Dateien aus m3e (unverändert) und eigene Lizenztexte als Ressourcen unter :/m3e/…
set(M3E_RESOURCES)
set(M3E_ALIASES)
function(m3e_resource source alias)
    set_source_files_properties("${source}" PROPERTIES QT_RESOURCE_ALIAS "${alias}")
    set(M3E_RESOURCES ${M3E_RESOURCES} "${source}" PARENT_SCOPE)
endfunction()
m3e_resource("${M3E_ROOT}/packages/m3e/fonts/GoogleSansFlex.ttf" "fonts/GoogleSansFlex.ttf")
m3e_resource("${M3E_ROOT}/packages/m3e/assets/symbols.tsv" "symbols.tsv")
file(GLOB M3E_LANGUAGES "${M3E_ROOT}/packages/m3e/sprachen/*.txt")
foreach(f ${M3E_LANGUAGES})
    get_filename_component(name "${f}" NAME)
    m3e_resource("${f}" "sprachen/${name}")
endforeach()
foreach(name MIT OFL Apache LGPL GPL)
    m3e_resource("${CMAKE_CURRENT_SOURCE_DIR}/licenses/${name}.txt" "licenses/${name}.txt")
endforeach()
qt_add_resources(m3e "m3e_assets" PREFIX "/m3e" FILES ${M3E_RESOURCES})

target_include_directories(m3e PUBLIC src)
target_link_libraries(m3e PUBLIC Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::Svg m3e_native)
if(ANDROID)
    target_link_libraries(m3e PUBLIC log dl)
elseif(UNIX AND NOT APPLE)
    find_package(Qt6 COMPONENTS DBus)
    if(TARGET Qt6::DBus)
        target_link_libraries(m3e PUBLIC Qt6::DBus)
        target_compile_definitions(m3e PRIVATE M3E_HAS_DBUS)
    endif()
    # Fensterrahmen: Wayland-Schnittstelle des Fensters (angedockt erkennen, platform.cpp)
    find_package(Qt6 REQUIRED COMPONENTS GuiPrivate)
    target_link_libraries(m3e PRIVATE Qt6::GuiPrivate)
    target_link_libraries(m3e PUBLIC dl pthread m)
elseif(WIN32)
    target_link_libraries(m3e PUBLIC ws2_32 userenv bcrypt ntdll synchronization dwmapi)
endif()

# Java-Hülle für Predictive Back (wird ins Android-Paket der App kopiert)
set(M3E_ANDROID_SOURCES "${CMAKE_CURRENT_SOURCE_DIR}/android" CACHE INTERNAL "")
