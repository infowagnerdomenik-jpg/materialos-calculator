//! Anzeige-Plan des Rechners: was in der Anzeige steht, wo und wie groß – eine Stelle für alle Regeln
//! (Maße an Googles Rechner gemessen, wie im Flutter-Rechner). Die Oberfläche misst nur die Schrift
//! (Breite einer Ziffer) und zeichnet nach dem Plan.
//!
//! Zustände:
//! * **vor „=“**: oben groß die Eingabe, darunter die Vorschau. Reicht die Höhe nicht, entfällt die Vorschau.
//! * **Fehler**: Eingabe rot und kleiner, darunter die Meldung so groß wie ein Ergebnis – die Meldung bleibt
//!   immer sichtbar (ohne sie wäre die rote Eingabe unverständlich), notfalls wird die Eingabe kleiner.
//! * **nach „=“**: unten groß das Ergebnis, darüber klein der Ausdruck. Reicht die Höhe nicht, wird erst das
//!   Ergebnis kleiner (bis zu einer Mindestgröße), dann entfällt der Ausdruck – das Ergebnis springt nie auf
//!   eine andere Größe.

/// Anordnung des Rechners (wie `Layout.js`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    /// Hochformat
    Portrait,
    /// Querformat mit Wissenschaftstasten daneben
    Landscape,
    /// Niedriges Fenster (Splitscreen), ohne Kopfzeile
    Compact,
}

impl Mode {
    pub fn from_index(i: u32) -> Self {
        match i {
            1 => Mode::Landscape,
            2 => Mode::Compact,
            _ => Mode::Portrait,
        }
    }
}

/// Maße einer Anordnung.
struct Measures {
    /// größte und kleinste Schrift der Eingabe (px)
    input_max: f64,
    input_min: f64,
    /// Zeichen je Zeile: Vorschau, Ergebnis (höchstens)
    preview_chars: f64,
    result_chars: f64,
    /// Abstand oben und unten in der Anzeige (px)
    top: f64,
    bottom: f64,
}

fn measures(mode: Mode) -> Measures {
    match mode {
        Mode::Portrait => Measures { input_max: PORTRAIT_INPUT_MAX, input_min: 44.0, preview_chars: 34.0, result_chars: 25.0, top: 8.0, bottom: 8.0 },
        Mode::Landscape => Measures { input_max: 64.0, input_min: 36.0, preview_chars: 57.0, result_chars: 50.0, top: 0.0, bottom: 8.0 },
        Mode::Compact => Measures { input_max: 52.0, input_min: 28.0, preview_chars: 57.0, result_chars: 34.0, top: 0.0, bottom: 4.0 },
    }
}

/// Zeilenhöhe einer Ziffernzeile relativ zur Schriftgröße.
pub const LINE_HEIGHT: f64 = 1.25;
/// Zeilenhöhe der Eingabe relativ zur Schriftgröße.
pub const INPUT_LINE_HEIGHT: f64 = 1.15;
/// Wörter (Fehlermeldung) sind 1,16 × so groß wie Ziffern (an Google gemessen: 35,2 zu 30,4 dp).
pub const WORD_SCALE: f64 = 1.158;
/// Grenzen der Schrift einer Ziffernzeile (px).
pub const MIN_DIGIT_SIZE: f64 = 10.0;
pub const MAX_DIGIT_SIZE: f64 = 72.0;
/// Ausdruckszeile über dem Ergebnis: Höhe und größte Schrift (px).
pub const EXPRESSION_LINE: f64 = 48.0;
pub const EXPRESSION_SIZE: f64 = 34.0;
/// Die Eingabe braucht so viel Höhe, damit darunter noch eine Vorschau Platz hat (px).
pub const MIN_INPUT_HEIGHT: f64 = 72.0;
/// Kleiner wird ein Ergebnis nicht, solange darüber der Ausdruck steht (px).
pub const MIN_RESULT_SIZE: f64 = 28.0;
/// Bei einem Fehler ist die Eingabe so viel kleiner (gemessen: 72 statt 120 dp).
pub const ERROR_INPUT_SCALE: f64 = 0.6;
/// Endliche Ergebnisse brauchen mindestens so viele Zeichen Platz (sonst wird die Schrift zu groß).
pub const MIN_RESULT_CHARS: f64 = 9.0;
/// Querformat: Eingabe höchstens so groß wie im Hochformat, und höchstens dieser Anteil der Anzeigehöhe.
pub const PORTRAIT_INPUT_MAX: f64 = 120.0;
pub const LANDSCAPE_INPUT_SHARE: f64 = 0.3;
/// Kleinste Schrift überhaupt (px), auch wenn die Höhe sehr knapp ist.
pub const ABSOLUTE_MIN_SIZE: f64 = 16.0;

/// Was die Anzeige wissen muss.
#[derive(Debug, Clone, Copy)]
pub struct Situation {
    pub mode: Mode,
    /// ganze Anzeige (px)
    pub width: f64,
    pub height: f64,
    /// Breite einer Tabellenziffer in em (von der Oberfläche gemessen)
    pub digit_em: f64,
    pub shows_result: bool,
    pub has_error: bool,
    /// Gibt es eine Vorschau (Text oder endlose Stellen)?
    pub has_preview: bool,
    /// Ergebnis nach „=“: endlos (füllt die Zeile) oder Länge des Textes in Zeichen
    pub result_endless: bool,
    pub result_len: usize,
}

/// Was wo wie groß steht. Schriftgrößen in px; Zeilen ohne Größe entfallen (0).
/// Geht unverändert als C-Struktur an die Oberfläche (Reihenfolge der Felder nicht ändern).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Plan {
    /// Ränder innen (Seitenrand ist fest 24 px)
    pub top: f64,
    pub bottom: f64,
    /// vor „=“: Eingabe (größte/kleinste Schrift, verfügbare Höhe)
    pub input_max: f64,
    pub input_min: f64,
    pub input_height: f64,
    /// vor „=“: Vorschau bzw. Fehlermeldung darunter (Ziffernschrift; das Wort ist × [`WORD_SCALE`])
    pub preview_size: f64,
    pub error_size: f64,
    /// nach „=“: Ausdruck oben (0 = entfällt) und Ergebnis unten
    pub expression_size: f64,
    pub result_size: f64,
    /// zum Zeichnen einer Ziffernzeile: Zeilenhöhe und Wortgröße relativ zur Schrift
    pub line_height: f64,
    pub word_scale: f64,
    /// Feste Höhe, die die Anzeige braucht: Eingabezeile in voller Größe + Vorschauzeile – unabhängig vom
    /// Inhalt, damit beim Tippen (Schrift wird kleiner, Vorschau kommt/geht) nichts daneben verrutscht.
    pub fixed_height: f64,
}

/// Längere Vorkommateile zeigt die Anzeige nicht endlos an (bis 20 passen samt Trennpunkten in die Zeile;
/// Google zeigt so große Zahlen auch ausgeschrieben).
pub const MAX_ENDLESS_INTEGER_DIGITS: usize = 20;

/// Endlose Stellen zum Zeigen (Wischen) – `None` bei Fehler, wenn die Zahl endet oder zu groß ist.
pub fn endless_digits(expression: &str, degrees: bool, count: usize) -> Option<rechner_core::Digits> {
    rechner_core::digits(expression, degrees, count).ok().filter(|d| !d.finite && d.integer.len() <= MAX_ENDLESS_INTEGER_DIGITS)
}

/// Schrift, bei der `chars` Ziffern in die Breite passen.
fn digit_size(width: f64, chars: f64, digit_em: f64) -> f64 {
    (width / chars / digit_em.max(0.1)).clamp(MIN_DIGIT_SIZE, MAX_DIGIT_SIZE).floor()
}

/// Der Plan für eine Situation.
pub fn plan(s: &Situation) -> Plan {
    let m = measures(s.mode);
    let width = (s.width - 48.0).max(1.0);
    let height = (s.height - m.top - m.bottom).max(0.0);
    let mut p = Plan { top: m.top, bottom: m.bottom, line_height: LINE_HEIGHT, word_scale: WORD_SCALE, ..Default::default() };
    // Querformat: auf dem Handy ist die Anzeige niedrig (64 px), in großen Fenstern darf die Eingabe mit der
    // Höhe wachsen – höchstens so groß wie im Hochformat
    let input_max = if s.mode == Mode::Landscape { (height * LANDSCAPE_INPUT_SHARE).clamp(m.input_max, PORTRAIT_INPUT_MAX) } else { m.input_max };
    // Feste Höhe (unabhängig vom Inhalt, damit der Verlauf nicht springt): so viel, wie Eingabe + Vorschau
    // bzw. Rechnung + größtmögliches Ergebnis brauchen – höchstens der verfügbare Platz
    let input_state = input_max * INPUT_LINE_HEIGHT + digit_size(width, m.preview_chars, s.digit_em) * LINE_HEIGHT;
    let largest_result = digit_size(width, MIN_RESULT_CHARS, s.digit_em).min(((height - EXPRESSION_LINE) / LINE_HEIGHT).floor());
    let result_state = if s.mode != Mode::Compact { EXPRESSION_LINE + largest_result.max(0.0) * LINE_HEIGHT } else { 0.0 };
    p.fixed_height = m.top + m.bottom + input_state.max(result_state).min(height);

    if s.shows_result {
        let chars = if s.result_endless { m.result_chars } else { ((s.result_len + 1) as f64).clamp(MIN_RESULT_CHARS, m.result_chars) };
        let largest = digit_size(width, chars, s.digit_em);
        let below_expression = ((height - EXPRESSION_LINE) / LINE_HEIGHT).floor();
        if s.mode != Mode::Compact && below_expression >= MIN_RESULT_SIZE.min(largest) {
            p.expression_size = EXPRESSION_SIZE;
            p.result_size = largest.min(below_expression);
        } else {
            p.result_size = largest.min((height / LINE_HEIGHT).floor()).max(ABSOLUTE_MIN_SIZE.min(largest));
        }
        return p;
    }

    p.input_max = input_max * if s.has_error { ERROR_INPUT_SCALE } else { 1.0 };
    p.input_min = m.input_min;
    if s.has_error {
        // Meldung so groß wie ein Ergebnis (Hochformat) – sie bleibt immer stehen
        let chars = if s.mode == Mode::Portrait { m.result_chars } else { m.preview_chars };
        let size = digit_size(width, chars, s.digit_em);
        let line = size * WORD_SCALE * LINE_HEIGHT;
        let size = if height - line >= ABSOLUTE_MIN_SIZE * INPUT_LINE_HEIGHT { size } else { ((height / 2.0) / (WORD_SCALE * LINE_HEIGHT)).floor().max(MIN_DIGIT_SIZE) };
        p.error_size = size;
        p.input_height = (height - size * WORD_SCALE * LINE_HEIGHT).max(0.0);
        return p;
    }
    let size = digit_size(width, m.preview_chars, s.digit_em);
    let line = size * LINE_HEIGHT;
    if s.has_preview && height >= MIN_INPUT_HEIGHT + line {
        p.preview_size = size;
        p.input_height = height - line;
    } else {
        p.input_height = height;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn situation(mode: Mode, width: f64, height: f64) -> Situation {
        Situation {
            mode,
            width,
            height,
            digit_em: 0.483,
            shows_result: false,
            has_error: false,
            has_preview: true,
            result_endless: false,
            result_len: 0,
        }
    }

    #[test]
    fn hochformat_eingabe_und_vorschau() {
        let p = plan(&situation(Mode::Portrait, 412.0, 360.0));
        assert_eq!((p.input_max, p.input_min), (120.0, 44.0));
        assert_eq!(p.preview_size, 22.0); // 364 px / 34 Zeichen / 0,483
        assert!(p.input_height > 300.0);
    }

    #[test]
    fn wenig_hoehe_ohne_vorschau_aber_fehler_bleibt() {
        let mut s = situation(Mode::Portrait, 412.0, 90.0);
        assert_eq!(plan(&s).preview_size, 0.0);
        s.has_error = true;
        let p = plan(&s);
        assert!(p.error_size > 0.0, "Fehlermeldung muss sichtbar bleiben");
        assert_eq!(p.input_max, 72.0);
    }

    #[test]
    fn ergebnis_wird_kleiner_statt_zu_springen() {
        // Querformat, wenig Höhe: kurzes Ergebnis mit Ausdruck darüber, kleiner als es könnte
        let mut s = situation(Mode::Landscape, 892.0, 120.0);
        s.shows_result = true;
        s.result_len = 1;
        let p = plan(&s);
        assert_eq!(p.expression_size, EXPRESSION_SIZE);
        assert!(p.result_size >= MIN_RESULT_SIZE && p.result_size <= 72.0);
        // endloses Ergebnis im selben Fenster: ebenfalls mit Ausdruck
        s.result_endless = true;
        assert_eq!(plan(&s).expression_size, EXPRESSION_SIZE);
    }

    #[test]
    fn kompakt_nur_ergebnis() {
        let mut s = situation(Mode::Compact, 412.0, 60.0);
        s.shows_result = true;
        s.result_len = 3;
        let p = plan(&s);
        assert_eq!(p.expression_size, 0.0);
        assert!(p.result_size > 0.0);
    }

    #[test]
    fn hochformat_ergebnis_wie_google() {
        let mut s = situation(Mode::Portrait, 412.0, 360.0);
        s.shows_result = true;
        s.result_endless = true;
        let p = plan(&s);
        assert_eq!(p.result_size, 30.0); // 25 Zeichen
        assert_eq!(p.expression_size, EXPRESSION_SIZE);
        s.result_endless = false;
        s.result_len = 1;
        assert_eq!(plan(&s).result_size, 72.0); // kurz: so groß wie möglich
    }

    #[test]
    fn grosses_querformat_eingabe_waechst() {
        // Handy quer: Anzeige niedrig → 64
        assert_eq!(plan(&situation(Mode::Landscape, 892.0, 120.0)).input_max, 64.0);
        // großes Fenster: mit der Höhe, höchstens wie im Hochformat
        let p = plan(&situation(Mode::Landscape, 1100.0, 600.0));
        assert!(p.input_max > 64.0 && p.input_max <= 120.0);
    }

    #[test]
    fn feste_hoehe_unabhaengig_vom_inhalt() {
        let mut s = situation(Mode::Portrait, 412.0, 260.0);
        let leer = plan(&s).fixed_height;
        s.has_preview = false;
        assert_eq!(plan(&s).fixed_height, leer);
        s.shows_result = true;
        assert_eq!(plan(&s).fixed_height, leer);
        s.has_error = true;
        s.shows_result = false;
        assert_eq!(plan(&s).fixed_height, leer);
        assert!(leer >= 120.0 * INPUT_LINE_HEIGHT);
    }

    #[test]
    fn ergebnis_passt_in_die_feste_hoehe() {
        // Querformat am PC (Anzeige 227 px Platz): Rechnung + Ergebnis dürfen nicht abgeschnitten werden
        let mut s = situation(Mode::Landscape, 990.0, 227.0);
        s.shows_result = true;
        s.result_len = 2;
        let p = plan(&s);
        let needed = p.top + p.bottom + EXPRESSION_LINE + p.result_size * LINE_HEIGHT;
        assert!(needed <= p.fixed_height + 0.01, "{needed} > {}", p.fixed_height);
    }
}
