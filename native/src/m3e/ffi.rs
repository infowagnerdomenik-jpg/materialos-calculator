//! C-Schnittstelle für die Qt-Brücke (M3Strings, Einstellungen). Texte als UTF-8; Lesefunktionen schreiben
//! in einen Puffer und liefern die nötige Länge (−1 = gibt es nicht).

use std::path::Path;

use crate::ffi::{text, write};

use super::settings::Settings;
use super::strings::{self, Strings};

/// Platzhalter als `name\x1fwert\x1e…`.
fn args(encoded: &str) -> Vec<(&str, &str)> {
    encoded.split('\x1e').filter_map(|pair| pair.split_once('\x1f')).collect()
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_strings_new() -> *mut Strings {
    Box::into_raw(Box::new(Strings::new()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_free(s: *mut Strings) {
    if !s.is_null() {
        drop(unsafe { Box::from_raw(s) });
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_add_file(s: *mut Strings, tag: *const u8, tag_len: u32, txt: *const u8, txt_len: u32, app: u32) {
    if let Some(s) = unsafe { s.as_mut() } {
        s.add_file(unsafe { text(tag, tag_len) }, unsafe { text(txt, txt_len) }, app != 0);
    }
}

/// Sprache wählen; 1, wenn sie sich geändert hat.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_select(s: *mut Strings, tag: *const u8, len: u32) -> u32 {
    unsafe { s.as_mut() }.map_or(0, |s| s.select(unsafe { text(tag, len) }) as u32)
}

/// Passende verfügbare Sprache zu Systemsprachen (zeilenweise, in ihrer Reihenfolge).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_resolve(s: *const Strings, locales: *const u8, len: u32, buf: *mut u8, cap: u32) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    let list: Vec<&str> = unsafe { text(locales, len) }.lines().collect();
    unsafe { write(&strings::resolve(&list, &s.available()), buf, cap) }
}

/// Sprache wählen (siehe `strings::choose`): `has_app` 1, wenn Android eine App-Sprache meldet (`app`, auch leer).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_choose(
    s: *const Strings,
    has_app: u32,
    app: *const u8,
    app_len: u32,
    chosen: *const u8,
    chosen_len: u32,
    locales: *const u8,
    locales_len: u32,
    buf: *mut u8,
    cap: u32,
) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    let app = (has_app != 0).then(|| unsafe { text(app, app_len) });
    let list: Vec<&str> = unsafe { text(locales, locales_len) }.lines().collect();
    let chosen = unsafe { text(chosen, chosen_len) };
    unsafe { write(&strings::choose(app, chosen, &list, &s.available()), buf, cap) }
}

/// Gewählte Sprache für die Sprachliste (siehe `strings::chosen`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_chosen(s: *const Strings, has_app: u32, app: *const u8, app_len: u32, setting: *const u8, setting_len: u32, buf: *mut u8, cap: u32) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    let app = (has_app != 0).then(|| unsafe { text(app, app_len) });
    let setting = unsafe { text(setting, setting_len) };
    unsafe { write(&strings::chosen(app, setting, &s.available()), buf, cap) }
}

/// Text lesen: 0 Sprache · 1 Dezimalzeichen · 2 Tausendertrennung · 3 rechts→links („1“/„“) ·
/// 4 verfügbare Sprachen (zeilenweise) · 5 Sprachen mit Namen (`tag\x1fname\x1e…`, nach Namen sortiert)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_get(s: *const Strings, field: u32, buf: *mut u8, cap: u32) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    let value = match field {
        0 => s.tag().to_string(),
        1 => s.decimal().to_string(),
        2 => s.group().to_string(),
        3 => if s.rtl() { "1".into() } else { String::new() },
        4 => s.available().join("\n"),
        5 => s.languages().into_iter().map(|(t, n)| format!("{t}\x1f{n}")).collect::<Vec<_>>().join("\x1e"),
        _ => return -1,
    };
    unsafe { write(&value, buf, cap) }
}

/// Text zu einem Schlüssel; −1, wenn es ihn nicht gibt.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_lookup(s: *const Strings, key: *const u8, len: u32, buf: *mut u8, cap: u32) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    match s.lookup(unsafe { text(key, len) }) {
        Some(v) => unsafe { write(v, buf, cap) },
        None => -1,
    }
}

/// Text mit Platzhaltern (`plural` 0: ohne Mehrzahl, 1: Mehrzahl zu `count`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_t(
    s: *const Strings,
    key: *const u8,
    key_len: u32,
    encoded_args: *const u8,
    args_len: u32,
    plural: u32,
    count: f64,
    buf: *mut u8,
    cap: u32,
) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    let key = unsafe { text(key, key_len) };
    let a = args(unsafe { text(encoded_args, args_len) });
    let value = if plural != 0 { s.plural(key, count, &a) } else { s.t(key, &a) };
    unsafe { write(&value, buf, cap) }
}

/// Platzhalter in einem schon übersetzten Text ersetzen.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_fill(txt: *const u8, txt_len: u32, encoded_args: *const u8, args_len: u32, buf: *mut u8, cap: u32) -> i64 {
    let value = strings::fill(unsafe { text(txt, txt_len) }, &args(unsafe { text(encoded_args, args_len) }));
    unsafe { write(&value, buf, cap) }
}

/// Zahl in interner Schreibweise → Schreibweise der Sprache.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_localize(s: *const Strings, internal: *const u8, len: u32, buf: *mut u8, cap: u32) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    unsafe { write(&s.localize(text(internal, len)), buf, cap) }
}

/// Cursor umrechnen (Zeichen): `to_display` 1 = ohne Trennung → angezeigt, 0 = zurück.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_cursor(s: *const Strings, localized: *const u8, len: u32, position: u32, to_display: u32) -> u32 {
    let Some(s) = (unsafe { s.as_ref() }) else { return position };
    let l = unsafe { text(localized, len) };
    (if to_display != 0 { s.display_cursor(l, position as usize) } else { s.raw_cursor(l, position as usize) }) as u32
}

/// „Heute“, „Gestern“, Datum (Ortsdatum von Eintrag und heute; `has_date` 0 = „Früher“).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_strings_day_label(
    s: *const Strings,
    has_date: u32,
    y: i32,
    m: i32,
    d: i32,
    ty: i32,
    tm: i32,
    td: i32,
    buf: *mut u8,
    cap: u32,
) -> i64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return -1 };
    let date = (has_date != 0).then_some((i64::from(y), i64::from(m), i64::from(d)));
    unsafe { write(&s.relative_day_label(date, (i64::from(ty), i64::from(tm), i64::from(td))), buf, cap) }
}

// ── Einstellungen (Datei im Datenordner) ──

/// Einstellungen in C-Form: Quellfarbe (nur gültig, wenn `has_seed`), Helligkeit 0/1/2, AMOLED.
#[repr(C)]
pub struct SettingsC {
    pub has_seed: u32,
    pub seed: u32,
    pub brightness: u32,
    pub amoled: u32,
}

/// Liest die Einstellungen; schreibt die Sprache in `buf` und liefert deren Länge.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_settings_load(dir: *const u8, dir_len: u32, out: *mut SettingsC, buf: *mut u8, cap: u32) -> i64 {
    let s = Settings::load(Path::new(unsafe { text(dir, dir_len) }));
    if let Some(out) = unsafe { out.as_mut() } {
        *out = SettingsC { has_seed: s.seed.is_some() as u32, seed: s.seed.unwrap_or(0), brightness: u32::from(s.brightness), amoled: s.amoled as u32 };
    }
    unsafe { write(&s.language, buf, cap) }
}

/// Speichert die Einstellungen (sicher: Nebendatei, dann umbenennen).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_settings_save(dir: *const u8, dir_len: u32, values: *const SettingsC, language: *const u8, language_len: u32) {
    let Some(v) = (unsafe { values.as_ref() }) else { return };
    let dir = Path::new(unsafe { text(dir, dir_len) });
    let s = Settings {
        seed: (v.has_seed != 0).then_some(v.seed),
        brightness: v.brightness.min(2) as u8,
        amoled: v.amoled != 0,
        language: unsafe { text(language, language_len) }.to_string(),
    };
    s.save(dir);
}

// ── Farben ──

/// Farbrollen als Zeilen `name=AARRGGBB` (hex). `system`: fertige Systemrollen im selben Format.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_theme_compose(seed: u32, dark: u32, contrast: f64, amoled: u32, system: *const u8, len: u32, buf: *mut u8, cap: u32) -> i64 {
    let system: Vec<(String, u32)> = unsafe { text(system, len) }
        .lines()
        .filter_map(|l| l.split_once('='))
        .filter_map(|(n, v)| u32::from_str_radix(v, 16).ok().map(|v| (n.to_string(), v)))
        .collect();
    let roles = super::theme::compose(seed, dark != 0, contrast, amoled != 0, &system);
    let out: Vec<String> = roles.iter().map(|(n, v)| format!("{n}={v:08x}")).collect();
    unsafe { write(&out.join("\n"), buf, cap) }
}

/// Lesbare Vordergrundfarbe auf einem Hintergrund (0xAARRGGBB).
#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_ensure_contrast(background: u32, preferred: u32) -> u32 {
    super::theme::ensure_contrast(background, preferred)
}
