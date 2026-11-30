//! C-Schnittstelle für die Qt-Brücke: ein Rechner-Objekt, Aktionen und Zustand lesen.
//!
//! Texte gehen als UTF-8 hinein; Lesefunktionen schreiben in einen Puffer und liefern die nötige Länge
//! (ist der Puffer zu klein, ruft die Brücke mit passender Größe noch einmal auf).

use std::path::PathBuf;

use crate::ffi::{text, write};

use super::calculator::Calculator;
use super::digits::{Digits, Kind};

/// Rechner samt endlosen Stellen und Hell/Dunkel aus Version 1.4 (einmal nach dem Laden abzuholen).
pub struct App {
    calc: Calculator,
    digits: Digits,
    legacy_design: String,
}

/// Neuer Rechner; `dir` = Datenordner (leer: nichts speichern).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_new(dir: *const u8, len: u32) -> *mut App {
    let dir = unsafe { text(dir, len) };
    let dir = (!dir.is_empty()).then(|| PathBuf::from(dir));
    Box::into_raw(Box::new(App { calc: Calculator::new(dir), digits: Digits::default(), legacy_design: String::new() }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_free(app: *mut App) {
    if !app.is_null() {
        drop(unsafe { Box::from_raw(app) });
    }
}

/// Aktion ausführen; liefert, was sich geändert hat (`calculator::changed`).
///
/// 0 laden · 1 Zeichen · 2 Rechenzeichen · 3 Klammer · 4 Löschen · 5 AC · 6 „=“ · 7 Cursor setzen (n) ·
/// 8 Cursor bewegen (n) · 9 Verlaufsergebnis (n) · 10 Verlauf leeren · 11 Grad/Bogen · 12 Inv ·
/// 13 MS · 14 M+ · 15 M− · 16 MC · 17 MR · 18 Zahl einfügen · 19 Rechenzeichen mit genauer Zahl ·
/// 20 Text einfügen (`dezimal\x1ftausender\x1ftext`)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_action(app: *mut App, action: u32, arg: *const u8, len: u32, n: i64) -> u32 {
    let Some(app) = (unsafe { app.as_mut() }) else { return 0 };
    let t = unsafe { text(arg, len) };
    let c = &mut app.calc;
    let flags = match action {
        0 => {
            let (flags, legacy) = c.load();
            app.legacy_design = legacy;
            flags
        }
        1 => c.type_token(t, false),
        2 => c.type_token(t, true),
        3 => c.toggle_parenthesis(),
        4 => c.backspace(),
        5 => c.clear(),
        6 => c.equals(),
        7 => c.set_shown_cursor(n),
        8 => c.move_cursor(n as i32),
        9 => c.use_history_result(n.max(0) as usize),
        10 => c.clear_history(),
        11 => c.toggle_degrees(),
        12 => c.toggle_inverse(),
        13 => c.memory_store(t),
        14 => c.memory_add(t),
        15 => c.memory_subtract(t),
        16 => c.memory_clear(),
        17 => c.memory_recall(),
        18 => c.use_result(t),
        // Rechenzeichen mit genau übernommener Zahl: `zeichen\x1fzahl`, n = 1 wenn die Vorschau gewischt ist
        19 => {
            let (op, precise) = t.split_once('\x1f').unwrap_or((t, ""));
            c.type_operator_precise(op, precise, n != 0)
        }
        20 => {
            let mut parts = t.splitn(3, '\x1f');
            let (dec, grp, text) = (parts.next().unwrap_or(","), parts.next().unwrap_or("."), parts.next().unwrap_or(""));
            c.paste(&super::paste::expression(text, dec, grp))
        }
        _ => 0,
    };
    // neue Aufträge für endlose Stellen (die Brücke holt sie mit `rechner_app_job`)
    app.digits.after_action(flags, &app.calc);
    flags
}

/// Text lesen: 0 Ausdruck · 1 Anzeige (mit Tausendertrennung) · 2 Vorschau · 3 Fehlerkennung ·
/// 4 letzter Ausdruck · 5 Speicher · 6 Kopierwert · 7 Hell/Dunkel aus 1.4 · 10 Verlauf-Ausdruck (i) ·
/// 11 Verlauf-Ergebnis (i) · 20 endlose Stellen des Ergebnisses · 21 der Vorschau (`minus|ganz|nachkomma`,
/// −1 = keine)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_text(app: *const App, field: u32, index: u32, buf: *mut u8, cap: u32) -> i64 {
    let Some(app) = (unsafe { app.as_ref() }) else { return 0 };
    if field == 20 || field == 21 {
        // Ergebnis-Stellen nur, solange das Ergebnis steht; Vorschau-Stellen nur ohne Fehler und mit Vorschau
        let c = &app.calc;
        let (kind, shown) = if field == 20 { (Kind::Result, c.shows_result()) } else { (Kind::Preview, !c.has_error() && !c.preview().is_empty()) };
        return match app.digits.get(kind).filter(|_| shown) {
            Some(d) => unsafe { write(d, buf, cap) },
            None => -1,
        };
    }
    let c = &app.calc;
    let entry = c.history().get(index as usize);
    let value: String = match field {
        0 => c.expression().into(),
        1 => c.display_text(),
        2 => c.preview(),
        3 => c.error_id().into(),
        4 => c.last_expression().into(),
        5 => c.memory().into(),
        6 => c.copy_value(),
        7 => app.legacy_design.clone(),
        10 => entry.map(|e| e.expression.clone()).unwrap_or_default(),
        11 => entry.map(|e| e.result.clone()).unwrap_or_default(),
        _ => String::new(),
    };
    unsafe { write(&value, buf, cap) }
}

/// Zahl lesen: 0 Cursor (in der Anzeige) · 1 zeigt Ergebnis · 2 Fehler · 3 Grad · 4 Inv · 5 Grad beim letzten Ergebnis ·
/// 6 Verlaufslänge · 7 Verlauf-Zeitpunkt (i) · 8 Hell/Dunkel aus 1.4 (0 keins · 1 hell · 2 dunkel)
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_number(app: *const App, field: u32, index: u32) -> i64 {
    let Some(app) = (unsafe { app.as_ref() }) else { return 0 };
    let c = &app.calc;
    match field {
        0 => c.shown_cursor() as i64,
        1 => c.shows_result() as i64,
        2 => c.has_error() as i64,
        3 => c.degrees() as i64,
        4 => c.inverse() as i64,
        5 => c.last_degrees() as i64,
        6 => c.history().len() as i64,
        7 => c.history().get(index as usize).map_or(0, |e| e.time),
        8 => match app.legacy_design.as_str() {
            "hell" => 1,
            "dunkel" => 2,
            _ => 0,
        },
        _ => 0,
    }
}

/// Auftrag für endlose Stellen (siehe `digits`), wie ihn `rechner_app_job` liefert.
#[repr(C)]
pub struct JobC {
    pub kind: u32,
    pub degrees: u32,
    pub count: u32,
    pub generation: u64,
}

/// Nächster offener Auftrag: füllt `out`, schreibt den Ausdruck in den Puffer und liefert seine Länge;
/// −1 = keiner. Der Auftrag bleibt liegen, bis `rechner_app_job_pop` ihn abholt.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_job(app: *const App, out: *mut JobC, buf: *mut u8, cap: u32) -> i64 {
    let Some(job) = (unsafe { app.as_ref() }).and_then(|a| a.digits.peek_job()) else { return -1 };
    if let Some(o) = unsafe { out.as_mut() } {
        *o = JobC { kind: job.kind as u32, degrees: job.degrees as u32, count: job.count as u32, generation: job.generation };
    }
    unsafe { write(&job.expression, buf, cap) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_job_pop(app: *mut App) {
    if let Some(app) = unsafe { app.as_mut() } {
        app.digits.pop_job();
    }
}

/// Ergebnis eines Auftrags (`found` 0 = nichts Endloses); 1, wenn sich die Anzeige ändert.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_job_done(app: *mut App, kind: u32, generation: u64, digits: *const u8, len: u32, found: u32) -> u32 {
    let Some(app) = (unsafe { app.as_mut() }) else { return 0 };
    let digits = (found != 0).then(|| unsafe { text(digits, len) }.to_string());
    app.digits.done(Kind::from(kind), generation, digits) as u32
}

/// Beim Wischen mehr Stellen (`kind` 0 Ergebnis · 1 Vorschau); legt bei Bedarf einen Auftrag an.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_app_request_digits(app: *mut App, kind: u32, count: u32) {
    if let Some(app) = unsafe { app.as_mut() } {
        let App { calc, digits, .. } = app;
        digits.request_more(Kind::from(kind), count as usize, calc);
    }
}

/// Endlose Stellen für die Anzeige (`display::endless_digits`): schreibt `minus|ganz|nachkomma` und liefert
/// die Länge – oder −1, wenn es nichts Endloses zu zeigen gibt.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_endless_digits(expr: *const u8, len: u32, degrees: u32, count: u32, buf: *mut u8, cap: u32) -> i64 {
    match super::display::endless_digits(unsafe { text(expr, len) }, degrees != 0, count as usize) {
        Some(d) => unsafe { write(&format!("{}|{}|{}", if d.negative { "-" } else { "" }, d.integer, d.fraction), buf, cap) },
        None => -1,
    }
}

/// Text für die Anzeige: Tausendertrennung und lange Zahlen gekürzt (Ausdruck, Verlauf).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_display(expr: *const u8, len: u32, buf: *mut u8, cap: u32) -> i64 {
    unsafe { write(&super::calculator::display(text(expr, len)), buf, cap) }
}

/// Was die Anzeige wo wie groß zeigt (`display::plan`, als C-Struktur `display::Plan`).
/// `flags`: 1 Ergebnis · 2 Fehler · 4 Vorschau · 8 endlos.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_display_plan(mode: u32, width: f64, height: f64, digit_em: f64, flags: u32, result_len: u32, out: *mut super::display::Plan) {
    use super::display::{Mode, Situation, plan};
    if let Some(out) = unsafe { out.as_mut() } {
        *out = plan(&Situation {
            mode: Mode::from_index(mode),
            width,
            height,
            digit_em,
            shows_result: flags & 1 != 0,
            has_error: flags & 2 != 0,
            has_preview: flags & 4 != 0,
            result_endless: flags & 8 != 0,
            result_len: result_len as usize,
        });
    }
}
