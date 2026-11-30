//! Schrift und Zeichnen: Größenwahl und Verschiebung des großen Anzeige-Texts, Kalibrierung der
//! Schriftbreite (Google Sans Flex), Material Symbols nach Namen, Zwischenstände der Formen.
//! Die Qt-Seite misst nur (Textbreiten) und zeichnet; entschieden und gerechnet wird hier.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use crate::ffi::{text, write};

// ── Großer Anzeige-Text ──

/// Breite des Cursors (px).
pub const CURSOR_WIDTH: f64 = 2.0;

/// Maße für die Größenwahl des Anzeige-Texts.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct FitParams {
    pub max_size: f64,
    pub min_size: f64,
    pub absolute_min_size: f64,
    pub size_step: f64,
    pub line_height: f64,
    /// Höchstens so viel Höhe (px); negativ = beliebig.
    pub available_height: f64,
    /// Bei `min_size` umbrechen (sonst einzeilig, links aus dem Bild).
    pub wrap: u32,
}

impl FitParams {
    fn max_height(&self) -> f64 {
        if self.available_height >= 0.0 { self.available_height } else { 1e9 }
    }
    /// Kleinste Größe, die noch probiert wird (wenig Höhe: kleiner als `min_size`, nie unter `absolute_min_size`).
    fn lowest(&self) -> f64 {
        self.min_size.min(self.absolute_min_size.max(self.max_height() / self.line_height))
    }
}

/// Größen, die der Reihe nach probiert werden (von groß nach klein).
pub fn fit_candidates(p: &FitParams) -> Vec<f64> {
    let lowest = p.lowest();
    let mut out = Vec::new();
    let mut size = p.max_size;
    while size > lowest && p.size_step > 0.0 {
        out.push(size);
        size -= p.size_step;
    }
    out
}

/// Wahl aus den gemessenen einzeiligen Breiten (`widths[i]` zur Größe `fit_candidates()[i]`):
/// (Größe, umbrechen?). Die erste, die einzeilig passt und nicht zu hoch ist; sonst die kleinste.
pub fn fit_choose(p: &FitParams, widths: &[f64], width: f64) -> (f64, bool) {
    let max_height = p.max_height();
    for (size, w) in fit_candidates(p).into_iter().zip(widths) {
        if *w <= width + 0.5 && size * p.line_height <= max_height {
            return (size, false);
        }
    }
    let lowest = p.lowest();
    if lowest < p.min_size { (lowest, false) } else { (p.min_size, p.wrap != 0) }
}

/// Waagerechte Verschiebung einer einzelnen Zeile: rechtsbündig; zu lang negativ (Anfang links aus dem
/// Bild), aber so, dass der Cursor (`cursor_x`, −1 = keiner) sichtbar bleibt.
pub fn line_offset(width: f64, natural_width: f64, cursor_x: f64) -> f64 {
    let mut dx = width - natural_width;
    if dx < 0.0 && cursor_x >= 0.0 && cursor_x + dx < CURSOR_WIDTH {
        dx = (CURSOR_WIDTH - cursor_x).min(0.0);
    }
    dx
}

/// Senkrechte Verschiebung: zu hoch → nach oben, damit das Ende sichtbar bleibt.
pub fn vertical_offset(height: f64, lines: u32, size: f64, line_height: f64) -> f64 {
    (height - lines.max(1) as f64 * size * line_height).min(0.0)
}

/// Zeile unter der Höhe `y` (für den Cursor beim Antippen).
pub fn line_at(y: f64, dy: f64, size: f64, line_height: f64, lines: u32) -> u32 {
    let line_box = size * line_height;
    if lines == 0 || line_box <= 0.0 {
        return 0;
    }
    (((y - dy) / line_box).floor().max(0.0) as u32).min(lines - 1)
}

/// Rechteck des Cursors (x, y, Breite, Höhe) zu Zeilenanfang `line_y`, Cursor-x in der Zeile `cursor_x`.
pub fn cursor_rect(line_y: f64, cursor_x: f64, dx: f64, dy: f64, size: f64, line_height: f64, width: f64) -> [f64; 4] {
    let line_box = size * line_height;
    let top = (line_y / line_box + 0.5).floor() * line_box;
    let x = (cursor_x + dx).clamp(0.0, (width - CURSOR_WIDTH).max(0.0));
    [x, top + dy + line_box * 0.08, CURSOR_WIDTH, line_box * 0.84]
}

/// Schrift senkrecht mittig in der Zeilenbox (Zeilenhöhe = Größe × Faktor wie in Flutter).
pub fn baseline_offset(size: f64, line_height: f64, ascent: f64, descent: f64) -> f64 {
    (size * line_height - (ascent + descent)) / 2.0
}

// ── Schrift ──

/// Grenzen der Breiten-Achse der Google Sans Flex.
const MIN_WIDTH_AXIS: f64 = 25.0;
const MAX_WIDTH_AXIS: f64 = 151.0;
const SEARCH_STEPS: u32 = 14;
/// Messgröße (px) für die Kalibrierung.
pub const MEASURE_SIZE: f64 = 100.0;
/// Referenz für Wörter neben Ziffern (an Googles Rechner gemessen).
pub const CALIBRATION_WORD: &str = "Formatfehler";
pub const CALIBRATION_WORD_WIDTH_EM: f64 = 4.852;
/// Tabellenziffern: zehn Ziffern.
pub const DIGIT_SAMPLE: &str = "0000000000";

/// Pixelgröße als ganze Zahl (Qt Quick zeichnet Schrift in ganzen Pixeln), mindestens 1.
pub fn pixels(size: f64) -> i32 {
    (size.round() as i32).max(1)
}

/// Schriftgewicht auf Hunderter gerundet (100 … 900).
pub fn stepped_weight(weight: f64) -> i32 {
    (((weight / 100.0).round() as i32) * 100).clamp(100, 900)
}

/// Halbierungssuche nach dem Wert der Breiten-Achse, bei dem `sample` `target_em` breit ist. Die Qt-Seite
/// misst je Schritt (`next` → messen → `report`), bis `next` nichts mehr liefert.
pub struct AxisSearch {
    low: f64,
    high: f64,
    step: u32,
    target_em: f64,
}

impl AxisSearch {
    pub fn new(target_em: f64) -> Self {
        AxisSearch { low: MIN_WIDTH_AXIS, high: MAX_WIDTH_AXIS, step: 0, target_em }
    }
    /// Nächster zu messender Achsenwert.
    pub fn next(&self) -> Option<f64> {
        (self.step < SEARCH_STEPS).then(|| (self.low + self.high) / 2.0)
    }
    /// Gemessene Breite in em beim zuletzt gelieferten Wert.
    pub fn report(&mut self, measured_em: f64) {
        let mid = (self.low + self.high) / 2.0;
        if measured_em < self.target_em { self.low = mid } else { self.high = mid }
        self.step += 1;
    }
    pub fn result(&self) -> f64 {
        (self.low + self.high) / 2.0
    }
}

// ── Material Symbols ──

/// Alle Symbole: Name → SVG-Pfad (`d`), aus `symbols.tsv`.
fn symbols() -> &'static Mutex<HashMap<String, String>> {
    static S: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn load_symbols(tsv: &str) {
    let mut map = symbols().lock().unwrap_or_else(|e| e.into_inner());
    for line in tsv.lines() {
        if let Some((name, d)) = line.split_once('\t') {
            map.insert(name.to_string(), d.to_string());
        }
    }
}

/// `toggle-on`, `ms-toggle-on-symbolic` oder `toggle_on` → `toggle_on` (gefüllt: `…-fill`).
pub fn normalize_symbol(name: &str) -> String {
    let mut n = name.strip_prefix("ms-").unwrap_or(name);
    n = n.strip_suffix("-symbolic").unwrap_or(n);
    let (base, fill) = match n.strip_suffix("-fill") {
        Some(b) => (b, true),
        None => (n, false),
    };
    let base = base.replace('-', "_");
    if fill { format!("{base}-fill") } else { base }
}

/// Name des zu zeichnenden Symbols: gefüllt, wenn gewünscht und vorhanden; unbekannt → `help`.
pub fn resolve_symbol(name: &str, fill: bool) -> String {
    let map = symbols().lock().unwrap_or_else(|e| e.into_inner());
    let base = normalize_symbol(name);
    let filled = format!("{base}-fill");
    if fill && map.contains_key(&filled) {
        filled
    } else if map.contains_key(&base) {
        base
    } else {
        "help".into()
    }
}

/// Pfad eines Symbols im Einheitsquadrat: je Segment 7 Zahlen (Art 0 Move, 1 Line, 2 Quad, 3 Cubic, 4 Close).
pub fn symbol_segments(key: &str) -> Vec<f64> {
    let map = symbols().lock().unwrap_or_else(|e| e.into_inner());
    map.get(key).map(|d| m3e_core::svg::flatten_symbol(&m3e_core::svg::parse(d))).unwrap_or_default()
}

// ── Formen ──

/// Zwischenstand zweier abgetasteter Formen (für den Start einer neuen Morph-Bewegung).
pub fn lerp_samples(a: &[f64], b: &[f64], t: f64) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x + (y - x) * t).collect()
}

/// Ring um eine Form: (Skalierung der Füllung, Skalierung der Ringlinie, Deckkraft des Rings).
pub fn ring_scales(ring_amount: f64, ring_width: f64, ring_gap: f64, radius: f64) -> [f64; 3] {
    let ring = ring_amount.clamp(0.0, 1.2);
    let shown = ring.clamp(0.0, 1.0);
    if radius <= 0.0 {
        return [1.0, 1.0, 0.0];
    }
    [1.0 - shown * (ring_width + ring_gap) / radius, 1.0 - ring_width / 2.0 / radius, if ring > 0.01 { shown } else { 0.0 }]
}

// ── C-Schnittstelle ──

/// Zu probierende Größen nach `out` (höchstens `cap`); liefert ihre Anzahl.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_text_fit_candidates(p: *const FitParams, out: *mut f64, cap: u32) -> u32 {
    let Some(p) = (unsafe { p.as_ref() }) else { return 0 };
    let sizes = fit_candidates(p);
    if !out.is_null() {
        let n = sizes.len().min(cap as usize);
        unsafe { std::ptr::copy_nonoverlapping(sizes.as_ptr(), out, n) };
    }
    sizes.len() as u32
}

/// Größe wählen; schreibt 1 nach `wrap`, wenn umbrochen werden soll.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_text_fit_choose(p: *const FitParams, widths: *const f64, n: u32, width: f64, wrap: *mut u32) -> f64 {
    let Some(p) = (unsafe { p.as_ref() }) else { return 0.0 };
    let widths = if widths.is_null() { &[][..] } else { unsafe { std::slice::from_raw_parts(widths, n as usize) } };
    let (size, w) = fit_choose(p, widths, width);
    if let Some(out) = unsafe { wrap.as_mut() } {
        *out = w as u32;
    }
    size
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_text_line_offset(width: f64, natural_width: f64, cursor_x: f64) -> f64 {
    line_offset(width, natural_width, cursor_x)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_text_vertical_offset(height: f64, lines: u32, size: f64, line_height: f64) -> f64 {
    vertical_offset(height, lines, size, line_height)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_text_line_at(y: f64, dy: f64, size: f64, line_height: f64, lines: u32) -> u32 {
    line_at(y, dy, size, line_height, lines)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_text_cursor_rect(line_y: f64, cursor_x: f64, dx: f64, dy: f64, size: f64, line_height: f64, width: f64, out: *mut f64) {
    let r = cursor_rect(line_y, cursor_x, dx, dy, size, line_height, width);
    if !out.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(r.as_ptr(), out, 4) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_text_baseline_offset(size: f64, line_height: f64, ascent: f64, descent: f64) -> f64 {
    baseline_offset(size, line_height, ascent, descent)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_font_pixels(size: f64) -> i32 {
    pixels(size)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_font_weight(weight: f64) -> i32 {
    stepped_weight(weight)
}

/// Kalibrierung der Breiten-Achse: `which` 0 = Tabellenziffern, 1 = Wörter. Liefert Probetext, Ziel (em)
/// und Messgröße; der Ablauf läuft über `m3e_axis_search_*`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_font_calibration(which: u32, digit_width_em: f64, target_em: *mut f64, buf: *mut u8, cap: u32) -> i64 {
    let (sample, target) = if which == 0 { (DIGIT_SAMPLE, digit_width_em * 10.0) } else { (CALIBRATION_WORD, CALIBRATION_WORD_WIDTH_EM) };
    if let Some(t) = unsafe { target_em.as_mut() } {
        *t = target;
    }
    unsafe { write(sample, buf, cap) }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_font_measure_size() -> f64 {
    MEASURE_SIZE
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_axis_search_new(target_em: f64) -> *mut AxisSearch {
    Box::into_raw(Box::new(AxisSearch::new(target_em)))
}

/// Nächster zu messender Achsenwert; NaN = fertig.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_axis_search_next(s: *const AxisSearch) -> f64 {
    unsafe { s.as_ref() }.and_then(AxisSearch::next).unwrap_or(f64::NAN)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_axis_search_report(s: *mut AxisSearch, measured_em: f64) {
    if let Some(s) = unsafe { s.as_mut() } {
        s.report(measured_em);
    }
}

/// Ergebnis lesen und die Suche freigeben.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_axis_search_finish(s: *mut AxisSearch) -> f64 {
    if s.is_null() {
        return 0.0;
    }
    let s = unsafe { Box::from_raw(s) };
    s.result()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_symbols_load(tsv: *const u8, len: u32) {
    load_symbols(unsafe { text(tsv, len) });
}

/// Name des zu zeichnenden Symbols (normalisiert, gefüllt wenn vorhanden, sonst `help`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_symbol_resolve(name: *const u8, len: u32, fill: u32, buf: *mut u8, cap: u32) -> i64 {
    let name = unsafe { text(name, len) };
    unsafe { write(&resolve_symbol(name, fill != 0), buf, cap) }
}

/// Pfad eines (aufgelösten) Symbols: Segmente nach `out`; liefert ihre Anzahl (je 7 Zahlen).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_symbol_segments(key: *const u8, len: u32, out: *mut f64, cap: u32) -> u32 {
    let flat = symbol_segments(unsafe { text(key, len) });
    if !out.is_null() {
        let n = flat.len().min(cap as usize);
        unsafe { std::ptr::copy_nonoverlapping(flat.as_ptr(), out, n) };
    }
    (flat.len() / 7) as u32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_shape_lerp(a: *const f64, b: *const f64, n: u32, t: f64, out: *mut f64) {
    if a.is_null() || b.is_null() || out.is_null() {
        return;
    }
    let (a, b) = unsafe { (std::slice::from_raw_parts(a, n as usize), std::slice::from_raw_parts(b, n as usize)) };
    let r = lerp_samples(a, b, t);
    unsafe { std::ptr::copy_nonoverlapping(r.as_ptr(), out, r.len()) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_shape_ring(ring_amount: f64, ring_width: f64, ring_gap: f64, radius: f64, out: *mut f64) {
    let r = ring_scales(ring_amount, ring_width, ring_gap, radius);
    if !out.is_null() {
        unsafe { std::ptr::copy_nonoverlapping(r.as_ptr(), out, 3) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> FitParams {
        FitParams { max_size: 72.0, min_size: 36.0, absolute_min_size: 16.0, size_step: 2.0, line_height: 1.15, available_height: -1.0, wrap: 1 }
    }

    #[test]
    fn groesse_passt_sich_an() {
        let p = params();
        let sizes = fit_candidates(&p);
        assert_eq!(sizes.first(), Some(&72.0));
        assert_eq!(sizes.last(), Some(&38.0));
        // Breite proportional zur Größe: 5 px je px Größe, Platz 300 → 60 px
        let widths: Vec<f64> = sizes.iter().map(|s| s * 5.0).collect();
        assert_eq!(fit_choose(&p, &widths, 300.0), (60.0, false));
        // passt nie: kleinste Größe, umbrochen
        let wide: Vec<f64> = sizes.iter().map(|s| s * 100.0).collect();
        assert_eq!(fit_choose(&p, &wide, 300.0), (36.0, true));
        // wenig Höhe: kleiner als min_size, einzeilig
        let low = FitParams { available_height: 23.0, ..p };
        assert_eq!(fit_choose(&low, &[], 300.0), (20.0, false));
    }

    #[test]
    fn verschiebung_haelt_cursor_sichtbar() {
        assert_eq!(line_offset(300.0, 200.0, -1.0), 100.0);
        assert_eq!(line_offset(300.0, 500.0, -1.0), -200.0);
        assert_eq!(line_offset(300.0, 500.0, 50.0), -48.0);
        assert!((vertical_offset(100.0, 2, 50.0, 1.15) + 15.0).abs() < 1e-9);
        assert_eq!(line_at(80.0, 0.0, 50.0, 1.0, 3), 1);
    }

    #[test]
    fn achsensuche_findet_ziel() {
        // gemessene Breite wächst linear mit der Achse: em = achse / 50 → Ziel 2 em bei Achse 100
        let mut s = AxisSearch::new(2.0);
        while let Some(axis) = s.next() {
            s.report(axis / 50.0);
        }
        assert!((s.result() - 100.0).abs() < 0.05);
    }

    #[test]
    fn symbole_nach_namen() {
        load_symbols("toggle_on\tM0 0L1 1Z\ntoggle_on-fill\tM0 0L1 0Z\nhelp\tM0 0Z\n");
        assert_eq!(normalize_symbol("ms-toggle-on-symbolic"), "toggle_on");
        assert_eq!(resolve_symbol("toggle-on", true), "toggle_on-fill");
        assert_eq!(resolve_symbol("toggle_on", false), "toggle_on");
        assert_eq!(resolve_symbol("gibtsnicht", false), "help");
        assert!(!symbol_segments("toggle_on").is_empty());
    }

    #[test]
    fn ring_und_zwischenstand() {
        assert_eq!(lerp_samples(&[0.0, 10.0], &[10.0, 20.0], 0.5), vec![5.0, 15.0]);
        assert_eq!(ring_scales(0.0, 3.0, 4.0, 35.0), [1.0, 1.0 - 1.5 / 35.0, 0.0]);
        assert_eq!(ring_scales(1.0, 3.0, 4.0, 35.0)[0], 0.8);
    }
}

/// Breite einer Tabellenziffer in em (an Googles Rechner gemessen).
pub const DIGIT_WIDTH_EM: f64 = 0.483;

#[unsafe(no_mangle)]
pub extern "C" fn m3e_font_digit_width_em() -> f64 {
    DIGIT_WIDTH_EM
}
