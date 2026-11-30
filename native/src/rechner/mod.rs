//! App-Logik des Rechners (alles außer Oberfläche): Eingaberegeln, Zustand, Verlauf, Zahlenspeicher,
//! Speichern im Datenordner. Baut auf dem unveränderten Rechenkern `rechner_core` aus m3e auf.

pub mod calculator;
pub mod digits;
pub mod layout;
pub mod display;
pub mod expression;
mod ffi;
pub mod paste;
pub mod store;
