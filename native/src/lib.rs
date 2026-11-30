//! Statische Rust-Bibliothek für m3e-qt.
//!
//! Enthält unverändert die C-Schnittstellen aus m3e:
//! * `m3e_core` – Farben (Spezifikation 2025), Formen, Federn, Maße, SVG-Pfade, Android-Systemfunktionen (JNI)
//! * `rechner_core` – Rechenkern des Rechners (`calculator_evaluate`, `calculator_digits`, `calculator_group`)
//!
//! Die `extern "C"`-Funktionen stehen in den beiden Kisten selbst; hier werden sie nur eingebunden,
//! damit sie in der `.a`-Datei landen und die Qt-Brücke sie direkt aufrufen kann.
//!
//! Dazu kommt die App-Logik der m3e-qt-Apps ([`rechner`]): Die Qt-Seite ist nur Oberfläche und Brücke.

pub use m3e_core;
pub use rechner_core;

/// Gemeinsame Hilfen der C-Schnittstellen.
mod ffi;

/// Bibliothekslogik von m3e-qt (Sprachen, Zahlenschreibweise, Einstellungen, Farbrollen).
pub mod m3e;

/// App-Logik des Rechners (Zustand, Regeln, Verlauf, Speicher) – alles außer Oberfläche.
pub mod rechner;
