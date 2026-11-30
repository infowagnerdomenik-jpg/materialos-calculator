# m3e-qt – MaterialOS 2.0 (Test): Material 3 Expressive mit Qt Quick statt Flutter.
# Rust-Kerne aus m3e unverändert, Oberfläche in QML, Android/Linux/Windows aus einem Code.
cmake_minimum_required(VERSION 3.24)
project(m3e_qt VERSION 2.0.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 6.9 REQUIRED COMPONENTS Core Gui Qml Quick QuickEffects Svg)
qt_standard_project_setup(REQUIRES 6.9)
qt_policy(SET QTP0004 NEW)

# QML-Module liegen gesammelt unter build/<URI> (Werkzeuge wie qmllint und androiddeployqt finden sie dort)
set(QT_QML_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}")

add_subdirectory(lib)
add_subdirectory(apps/rechner)
