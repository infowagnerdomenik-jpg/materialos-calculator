//! Gespeicherte Design- und Spracheinstellungen – gleiche Datei und gleiches Format wie m3e (Flutter):
//! `m3e-einstellungen.txt` im Datenordner, Zeilen `schlüssel = wert`.

use std::collections::HashMap;
use std::path::Path;

use super::strings::parse;

/// Einstellungen der App.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Settings {
    /// Feste Quellfarbe (ARGB); `None` = Systemfarben.
    pub seed: Option<u32>,
    /// 0 automatisch, 1 hell, 2 dunkel
    pub brightness: u8,
    /// Extra dunkel (AMOLED), nur im Dunkelmodus.
    pub amoled: bool,
    /// Sprach-Tag; leer = Systemsprache.
    pub language: String,
}

pub const SETTINGS_FILE: &str = "m3e-einstellungen.txt";

impl Settings {
    pub fn parse(text: &str) -> Self {
        let mut m = HashMap::new();
        parse(text, &mut m);
        Settings {
            seed: m.get("seed").and_then(|s| u32::from_str_radix(s, 16).ok()),
            brightness: match m.get("brightness").map(String::as_str) {
                Some("light") => 1,
                Some("dark") => 2,
                _ => 0,
            },
            amoled: m.get("amoled").is_some_and(|a| a == "true"),
            language: m.get("language").cloned().unwrap_or_default(),
        }
    }

    pub fn to_text(&self) -> String {
        format!(
            "seed = {}\nbrightness = {}\namoled = {}\nlanguage = {}\n",
            self.seed.map(|s| format!("{s:x}")).unwrap_or_default(),
            ["auto", "light", "dark"][self.brightness.min(2) as usize],
            self.amoled,
            self.language
        )
    }

    /// Liest die Datei im Datenordner (fehlt sie: Vorgaben).
    pub fn load(dir: &Path) -> Self {
        std::fs::read_to_string(dir.join(SETTINGS_FILE)).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    /// Speichert sicher: erst in eine Nebendatei, dann umbenennen (nie eine halbe Datei).
    pub fn save(&self, dir: &Path) {
        let path = dir.join(SETTINGS_FILE);
        let temp = path.with_extension("txt.neu");
        if std::fs::write(&temp, self.to_text()).is_ok() {
            let _ = std::fs::rename(&temp, &path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn einstellungen() {
        let s = Settings { seed: Some(0xff6750a4), brightness: 2, amoled: true, language: "de".into() };
        assert_eq!(Settings::parse(&s.to_text()), s);
        assert_eq!(Settings::parse(""), Settings::default());
    }
}

/// Datenordner aller m3e-Apps auf dem PC (Verlauf, Einstellungen), angelegt falls nötig:
/// `M3E_DATA_DIR` (Tests) · Windows `%APPDATA%\m3e` · sonst `$XDG_DATA_HOME/m3e` (Flatpak: der eigene Ordner
/// der App) bzw. `~/.local/share/m3e` · notfalls im Temp-Ordner. Android liefert den Ordner über das System.
pub fn data_dir() -> std::path::PathBuf {
    use std::env::var_os;
    use std::path::PathBuf;
    let non_empty = |name: &str| var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = non_empty("M3E_DATA_DIR")
        .or_else(|| if cfg!(windows) { non_empty("APPDATA").map(|p| p.join("m3e")) } else { None })
        .or_else(|| non_empty("XDG_DATA_HOME").map(|p| p.join("m3e")))
        .or_else(|| non_empty("HOME").map(|p| p.join(".local/share/m3e")))
        .unwrap_or_else(|| std::env::temp_dir().join("m3e"));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Datenordner (siehe `data_dir`) als UTF-8 in den Puffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_data_dir(buf: *mut u8, cap: u32) -> i64 {
    unsafe { crate::ffi::write(&data_dir().to_string_lossy(), buf, cap) }
}

#[cfg(test)]
mod data_dir_tests {
    #[test]
    fn ordner_wird_angelegt() {
        let d = super::data_dir();
        assert!(d.is_dir());
    }
}
