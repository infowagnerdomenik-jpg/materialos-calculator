//! Zustand des Rechners: Eingabe mit Cursor, Ergebnis, Fehler, Winkelmodus, Verlauf und Zahlenspeicher.
//!
//! Die Oberfläche (Qt) ruft nur Aktionen auf und liest den Zustand; gerechnet wird mit `rechner_core`.
//! Endlose Stellen rechnet die Oberfläche im Hintergrund über [`rechner_core::digits`] nach.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rechner_core::{CalcError, format_result, group};

use super::expression::{self as ex, BINARY_OPERATORS};
use super::store::{self, Calculation, StoredState};

/// Höchstens so viele Einträge behält der Verlauf.
pub const MAX_HISTORY: usize = 100;

/// Fehlerkennung, wenn „=“ auf einen unvollständigen Ausdruck trifft.
pub const INCOMPLETE_ERROR_ID: &str = "incomplete";

/// Ergebnis einer Rechnung.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Number(String),
    Error(String),
    Incomplete,
}

/// Endliche Ergebnisse bis zu so vielen Zeichen werden genau gezeigt (passt in die Ergebniszeile, wie Google);
/// längere und endlose wie gewohnt auf 12 signifikante Stellen.
pub const EXACT_MAX_CHARS: usize = 25;

/// Rechnet `expression` aus (interne Schreibweise): endliche Zahlen genau, sonst 12 signifikante Stellen.
pub fn evaluate(expression: &str, degrees: bool) -> Outcome {
    match rechner_core::evaluate(expression, degrees) {
        Ok(v) => Outcome::Number(exact(expression, degrees, v).unwrap_or_else(|| format_result(v))),
        Err(CalcError::Incomplete) => Outcome::Incomplete,
        Err(e) => Outcome::Error(e.id().to_string()),
    }
}

/// Genaue Schreibweise einer endlichen Zahl (z. B. `121932631112635269`, `0,5`), wenn sie höchstens
/// [`EXACT_MAX_CHARS`] Zeichen hat; sonst `None`.
fn exact(expression: &str, degrees: bool, value: f64) -> Option<String> {
    let d = rechner_core::digits(expression, degrees, 60).ok()?;
    if !d.finite {
        return None;
    }
    let (integer, fraction) = round_finite(&d.integer, &d.fraction);
    let mut text = format!("{}{}", if d.negative && (integer != "0" || !fraction.is_empty()) { "−" } else { "" }, integer);
    if !fraction.is_empty() {
        text.push(',');
        text.push_str(&fraction);
    }
    // Absicherung: nie „0“ zeigen, wo der Kern nicht 0 gerechnet hat (er setzt erst unter 10⁻¹³ auf 0)
    if text == "0" && value != 0.0 {
        return None;
    }
    (ex::len(&text) <= EXACT_MAX_CHARS).then_some(text)
}

/// Endliche Zahl aufräumen: Rechenrest `…49999…` aufrunden (mit Übertrag), Nullen am Ende weg.
fn round_finite(integer: &str, fraction: &str) -> (String, String) {
    let mut int: Vec<u8> = integer.bytes().map(|b| b - b'0').collect();
    let mut frac: Vec<u8> = fraction.bytes().map(|b| b - b'0').collect();
    let nines = frac.iter().rev().take_while(|&&d| d == 9).count();
    // nur echte Reste (lange Neunerfolge) runden
    if nines >= 20 {
        frac.truncate(frac.len() - nines);
        let mut carry = true;
        for d in frac.iter_mut().rev().chain(int.iter_mut().rev()) {
            if *d == 9 {
                *d = 0;
            } else {
                *d += 1;
                carry = false;
                break;
            }
        }
        if carry {
            int.insert(0, 1);
        }
    }
    while frac.last() == Some(&0) {
        frac.pop();
    }
    let digits = |v: &[u8]| v.iter().map(|d| char::from(b'0' + d)).collect::<String>();
    let int = digits(&int);
    let int = int.trim_start_matches('0');
    (if int.is_empty() { "0".into() } else { int.to_string() }, digits(&frac))
}

/// Was sich durch eine Aktion geändert hat (die Oberfläche aktualisiert nur das Nötige).
pub mod changed {
    pub const STATE: u32 = 1;
    pub const HISTORY: u32 = 2;
    pub const MEMORY: u32 = 4;
    /// Neues Ergebnis nach „=“: endlose Stellen dafür nachrechnen.
    pub const RESULT: u32 = 8;
}

#[derive(Debug, Default)]
pub struct Calculator {
    expression: String,
    /// Cursor in Zeichen
    cursor: usize,
    shows_result: bool,
    error_id: String,
    degrees: bool,
    inverse: bool,
    last_expression: String,
    last_degrees: bool,
    history: Vec<Calculation>,
    memory: String,
    /// Datenordner; `None` = nichts speichern (Tests)
    dir: Option<PathBuf>,
    loaded: bool,
    /// Vorschau zum letzten Stand (Eingabe|Grad) – sie wird oft gelesen, aber nur nach Änderungen neu gerechnet.
    preview_cache: std::cell::RefCell<(String, String)>,
}

impl Calculator {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Calculator { dir, ..Default::default() }
    }

    // ── Zustand ──

    pub fn expression(&self) -> &str {
        &self.expression
    }
    pub fn cursor(&self) -> usize {
        self.cursor
    }
    pub fn shows_result(&self) -> bool {
        self.shows_result
    }
    pub fn error_id(&self) -> &str {
        &self.error_id
    }
    pub fn has_error(&self) -> bool {
        !self.error_id.is_empty()
    }
    pub fn degrees(&self) -> bool {
        self.degrees
    }
    pub fn inverse(&self) -> bool {
        self.inverse
    }
    pub fn last_expression(&self) -> &str {
        &self.last_expression
    }
    pub fn last_degrees(&self) -> bool {
        self.last_degrees
    }
    pub fn history(&self) -> &[Calculation] {
        &self.history
    }
    pub fn memory(&self) -> &str {
        &self.memory
    }

    /// Eingabe für die Anzeige: Tausendertrennung, lange Zahlen gekürzt (interne Schreibweise).
    pub fn display_text(&self) -> String {
        display(&self.expression)
    }

    /// Cursor in der Anzeige (lange Zahlen gekürzt, ohne Tausendertrennung).
    pub fn shown_cursor(&self) -> usize {
        ex::to_shown(&self.expression, self.cursor)
    }

    /// Vorschau unter der Eingabe (leer bei Fehler, Ergebnis oder wenn sie nur die Eingabe wiederholen würde).
    pub fn preview(&self) -> String {
        if self.has_error() || self.expression.is_empty() || self.shows_result {
            return String::new();
        }
        let key = format!("{}|{}", self.expression, self.degrees);
        let mut cache = self.preview_cache.borrow_mut();
        if cache.0 != key {
            let value = match evaluate(&self.expression, self.degrees) {
                Outcome::Number(text) if text != self.expression => group(&text),
                _ => String::new(),
            };
            *cache = (key, value);
        }
        cache.1.clone()
    }

    /// Was „Ergebnis kopieren“ kopiert (interne Schreibweise).
    pub fn copy_value(&self) -> String {
        if self.shows_result || self.expression.is_empty() {
            return if self.expression.is_empty() { "0".into() } else { self.expression.clone() };
        }
        match evaluate(&self.expression, self.degrees) {
            Outcome::Number(text) => text,
            _ => self.expression.clone(),
        }
    }

    fn before(&self) -> &str {
        ex::left(&self.expression, self.cursor)
    }
    fn after(&self) -> &str {
        ex::right_from(&self.expression, self.cursor)
    }

    // ── gespeicherter Stand ──

    /// Lädt den gespeicherten Stand. Liefert Hell/Dunkel aus Version 1.4, falls es noch zu übernehmen ist.
    pub fn load(&mut self) -> (u32, String) {
        self.loaded = true;
        let Some(state) = self.dir.as_deref().and_then(store::load) else {
            return (changed::STATE, String::new());
        };
        self.history = state.history;
        self.degrees = state.degrees;
        self.memory = state.memory;
        if !state.legacy_design.is_empty() {
            self.save(); // ohne den alten Schlüssel
        }
        (changed::STATE | changed::HISTORY | changed::MEMORY, state.legacy_design)
    }

    fn save(&self) {
        // erst nach dem Laden speichern (sonst würde ein vorhandener Verlauf überschrieben)
        if let (true, Some(dir)) = (self.loaded, &self.dir) {
            store::save(
                dir,
                &StoredState { history: self.history.clone(), degrees: self.degrees, legacy_design: String::new(), memory: self.memory.clone() },
            );
        }
    }

    // ── Cursor ──

    /// Cursor aus der Anzeige setzen (Position in der gekürzten Anzeige ohne Tausendertrennung).
    pub fn set_shown_cursor(&mut self, shown: i64) -> u32 {
        let raw = ex::from_shown(&self.expression, shown.max(0) as usize);
        self.set_cursor(raw as i64)
    }

    pub fn set_cursor(&mut self, position: i64) -> u32 {
        self.cursor = ex::snap_cursor(&self.expression, position);
        self.shows_result = false;
        self.error_id.clear();
        changed::STATE
    }

    pub fn move_cursor(&mut self, direction: i32) -> u32 {
        if direction < 0 && self.cursor > 0 {
            let step = ex::last_step_length(self.before());
            self.set_cursor(self.cursor as i64 - step as i64)
        } else if direction > 0 && self.cursor < ex::len(&self.expression) {
            let step = ex::next_step_length(self.after());
            self.set_cursor((self.cursor + step) as i64)
        } else {
            0
        }
    }

    // ── Eingabe ──

    pub fn type_token(&mut self, token: &str, is_operator: bool) -> u32 {
        let mut token = token.to_string();
        self.error_id.clear();
        if self.shows_result {
            self.shows_result = false;
            if !is_operator {
                self.expression.clear();
                self.cursor = 0;
            }
        }
        let mut b = self.before().to_string();
        let a = self.after().to_string();
        if token == "," {
            // Komma: in einer Zahl nur einmal, am Anfang „0,“
            if ex::number_has_comma(&b, &a) {
                return changed::STATE;
            }
            if ex::starts_number(&b) {
                token = "0,".into();
            }
        }
        let replaces_operator = BINARY_OPERATORS.contains(&token.as_str()) && token != "−";
        // ersetzt das Rechenzeichen davor – auch ein Paar wie „×−“ (wie Google: „5×−“ + „+“ → „5+“)
        while replaces_operator && BINARY_OPERATORS.iter().any(|op| b.ends_with(op)) {
            b.pop();
        }
        if replaces_operator && b.is_empty() {
            b = "0".into();
        }
        self.cursor = ex::len(&b) + ex::len(&token);
        self.expression = b + &token + &a;
        changed::STATE
    }

    /// Rechenzeichen, wobei die gezeigte Zahl genau übernommen wird (wie Google): Steht nach „=“ ein endloses
    /// Ergebnis da oder ist die Vorschau gewischt (`scrolled`), geht es mit dieser Zahl samt allen berechneten
    /// Stellen (`precise`) weiter statt mit der gerundeten.
    pub fn type_operator_precise(&mut self, operator: &str, precise: &str, scrolled: bool) -> u32 {
        if !precise.is_empty() && (self.shows_result || scrolled) && !self.has_error() {
            self.expression = precise.to_string();
            self.cursor = ex::len(precise);
            self.shows_result = false;
        }
        self.type_token(operator, true)
    }

    pub fn toggle_parenthesis(&mut self) -> u32 {
        let b = if self.shows_result { self.expression.clone() } else { self.before().to_string() };
        if ex::should_close_parenthesis(&b) { self.type_token(")", true) } else { self.type_token("(", false) }
    }

    pub fn backspace(&mut self) -> u32 {
        self.error_id.clear();
        self.shows_result = false;
        if self.cursor == 0 {
            return changed::STATE;
        }
        let n = ex::last_step_length(self.before());
        let b = ex::left(self.before(), self.cursor - n).to_string();
        self.expression = b + self.after();
        self.cursor -= n;
        changed::STATE
    }

    pub fn clear(&mut self) -> u32 {
        self.expression.clear();
        self.cursor = 0;
        self.error_id.clear();
        self.shows_result = false;
        changed::STATE
    }

    pub fn equals(&mut self) -> u32 {
        // „=“ auf ein Ergebnis noch einmal: nichts ändern (wie Google)
        if self.expression.is_empty() || self.shows_result {
            return 0;
        }
        match evaluate(&self.expression, self.degrees) {
            Outcome::Number(text) => self.show_result(text),
            Outcome::Error(id) => {
                self.error_id = id;
                changed::STATE
            }
            Outcome::Incomplete => {
                self.error_id = INCOMPLETE_ERROR_ID.into();
                changed::STATE
            }
        }
    }

    fn show_result(&mut self, result: String) -> u32 {
        let mut flags = changed::STATE | changed::RESULT;
        if result != self.expression {
            let time = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
            self.history.insert(0, Calculation { expression: self.expression.clone(), result: result.clone(), time });
            self.history.truncate(MAX_HISTORY);
            self.save();
            flags |= changed::HISTORY;
        }
        self.last_expression = std::mem::take(&mut self.expression);
        self.last_degrees = self.degrees;
        self.cursor = ex::len(&result);
        self.expression = result;
        self.shows_result = true;
        self.error_id.clear();
        flags
    }

    pub fn use_history_result(&mut self, index: usize) -> u32 {
        match self.history.get(index) {
            Some(entry) => {
                let result = entry.result.clone();
                self.use_result(&result)
            }
            None => 0,
        }
    }

    /// Fügt eine Zahl an der Cursorstelle ein (nach einem Ergebnis bzw. in eine leere Eingabe: ersetzt).
    /// Mitten im Ausdruck verschmilzt sie nicht mit einer Zahl daneben (dann „×“ dazwischen), und eine
    /// negative Zahl kommt in Klammern (sonst würde ihr „−“ zum Rechenzeichen).
    pub fn use_result(&mut self, value: &str) -> u32 {
        if self.expression.is_empty() || self.shows_result {
            self.expression = value.to_string();
            self.cursor = ex::len(value);
        } else {
            let (b, a) = (self.before().to_string(), self.after().to_string());
            let mut text = if value.starts_with('−') && !b.is_empty() { format!("({value})") } else { value.to_string() };
            if b.chars().next_back().is_some_and(ends_value) {
                text.insert(0, '×');
            }
            if a.chars().next().is_some_and(starts_value) {
                text.push('×');
            }
            self.cursor = ex::len(&b) + ex::len(&text);
            self.expression = format!("{b}{text}{a}");
        }
        self.shows_result = false;
        self.error_id.clear();
        changed::STATE
    }

    /// Eingefügter Text (schon in interner Schreibweise, siehe `paste`) an der Cursorstelle. Nach einem
    /// Ergebnis ersetzt er es – außer er beginnt mit einem Rechenzeichen, dann geht es damit weiter.
    pub fn paste(&mut self, text: &str) -> u32 {
        if text.is_empty() {
            return 0;
        }
        if self.shows_result {
            self.shows_result = false;
            if !BINARY_OPERATORS.iter().any(|op| text.starts_with(op)) {
                self.expression.clear();
            }
            self.cursor = ex::len(&self.expression);
        }
        self.error_id.clear();
        let (b, a) = (self.before().to_string(), self.after().to_string());
        self.cursor = ex::len(&b) + ex::len(text);
        self.expression = format!("{b}{text}{a}");
        changed::STATE
    }

    pub fn clear_history(&mut self) -> u32 {
        self.history.clear();
        self.save();
        changed::STATE | changed::HISTORY
    }

    pub fn toggle_degrees(&mut self) -> u32 {
        self.degrees = !self.degrees;
        self.save();
        changed::STATE
    }

    pub fn toggle_inverse(&mut self) -> u32 {
        self.inverse = !self.inverse;
        changed::STATE
    }

    // ── Zahlenspeicher wie Google (MS, M+, M−, MR, MC), mit voller Genauigkeit ──

    pub fn memory_store(&mut self, value: &str) -> u32 {
        if value.is_empty() || value == self.memory {
            return 0;
        }
        self.memory = value.to_string();
        self.save();
        changed::MEMORY
    }

    pub fn memory_add(&mut self, value: &str) -> u32 {
        let sum = if self.memory.is_empty() { value.to_string() } else { combine(&self.memory, "+", value) };
        self.memory_store(&sum)
    }

    pub fn memory_subtract(&mut self, value: &str) -> u32 {
        let base = if self.memory.is_empty() { "0".to_string() } else { self.memory.clone() };
        self.memory_store(&combine(&base, "−", value))
    }

    pub fn memory_clear(&mut self) -> u32 {
        if self.memory.is_empty() {
            return 0;
        }
        self.memory.clear();
        self.save();
        changed::MEMORY
    }

    /// Gespeicherte Zahl an der Cursorstelle einfügen.
    pub fn memory_recall(&mut self) -> u32 {
        if self.memory.is_empty() {
            return 0;
        }
        let value = self.memory.clone();
        self.use_result(&value)
    }
}

/// Endet hier ein Wert (Zahl, Konstante, Klammer zu, Fakultät, Prozent)?
fn ends_value(c: char) -> bool {
    c.is_ascii_digit() || ",)πe!%²".contains(c)
}

/// Beginnt hier ein Wert (Zahl, Konstante, Klammer auf, Funktion, Wurzel)?
fn starts_value(c: char) -> bool {
    c.is_ascii_digit() || ",(πe√".contains(c) || c.is_alphabetic()
}

/// Ausdruck für die Anzeige: Tausendertrennung, lange Zahlen gekürzt (`3,141592…`).
pub fn display(expression: &str) -> String {
    if expression.is_empty() { String::new() } else { group(&ex::abbreviate(expression)) }
}

/// Nachkommastellen einer Zahl in interner Schreibweise.
fn fraction_length(value: &str) -> usize {
    value.split_once(',').map_or(0, |(_, f)| ex::len(f))
}

/// `a op b` mit voller Genauigkeit (alle Stellen beider Zahlen), interne Schreibweise; leer bei Fehler.
pub fn combine(a: &str, op: &str, b: &str) -> String {
    let count = fraction_length(a).max(fraction_length(b)) + 2;
    let Ok(d) = rechner_core::digits(&format!("({a}){op}({b})"), false, count) else {
        return String::new();
    };
    let mut fraction = d.fraction;
    if d.finite {
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let mut text = format!("{}{}", if d.negative { "−" } else { "" }, d.integer);
    if !fraction.is_empty() {
        text.push(',');
        text.push_str(&fraction);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc() -> Calculator {
        let mut c = Calculator::new(None);
        c.load();
        c
    }

    fn typed(c: &mut Calculator, keys: &[&str]) {
        for k in keys {
            let op = BINARY_OPERATORS.contains(k) || *k == ")" || *k == "%" || *k == "!";
            c.type_token(k, op);
        }
    }

    #[test]
    fn rechnet_und_merkt_verlauf() {
        let mut c = calc();
        typed(&mut c, &["1", "+", "2"]);
        assert_eq!(c.preview(), "3");
        let f = c.equals();
        assert!(f & changed::RESULT != 0 && f & changed::HISTORY != 0);
        assert!(c.shows_result());
        assert_eq!(c.expression(), "3");
        assert_eq!(c.last_expression(), "1+2");
        assert_eq!(c.history()[0].result, "3");
        // Ziffer nach Ergebnis beginnt neu, Operator rechnet weiter
        typed(&mut c, &["×", "4"]);
        assert_eq!(c.expression(), "3×4");
    }

    #[test]
    fn operatoren_ersetzen_sich_minus_bleibt_vorzeichen() {
        let mut c = calc();
        typed(&mut c, &["5", "+", "×"]);
        assert_eq!(c.expression(), "5×");
        typed(&mut c, &["−"]);
        assert_eq!(c.expression(), "5×−");
        let mut d = calc();
        typed(&mut d, &["×"]);
        assert_eq!(d.expression(), "0×");
    }

    #[test]
    fn komma_einmal_je_zahl() {
        let mut c = calc();
        typed(&mut c, &[",", "5", ","]);
        assert_eq!(c.expression(), "0,5");
    }

    #[test]
    fn loeschen_und_cursor_ganze_bausteine() {
        let mut c = calc();
        typed(&mut c, &["2", "+", "sin("]);
        c.backspace();
        assert_eq!(c.expression(), "2+");
        typed(&mut c, &["sin(", "3", "0"]);
        c.set_cursor(4);
        assert_eq!(c.cursor(), 6);
        c.move_cursor(-1);
        assert_eq!(c.cursor(), 2);
    }

    #[test]
    fn unvollstaendig_und_fehler() {
        let mut c = calc();
        typed(&mut c, &["2", "+"]);
        c.equals();
        assert_eq!(c.error_id(), INCOMPLETE_ERROR_ID);
        let mut d = calc();
        typed(&mut d, &["1", "÷", "0"]);
        d.equals();
        assert_eq!(d.error_id(), "div_zero");
    }

    #[test]
    fn klammer_umschalten() {
        let mut c = calc();
        c.toggle_parenthesis();
        typed(&mut c, &["2"]);
        c.toggle_parenthesis();
        assert_eq!(c.expression(), "(2)");
    }

    #[test]
    fn speicher_mit_voller_genauigkeit() {
        let mut c = calc();
        let pi = rechner_core::digits("π", false, 120).unwrap();
        let pi = format!("{},{}", pi.integer, pi.fraction);
        assert_eq!(c.memory_store(&pi), changed::MEMORY);
        c.memory_add(&pi);
        assert!(c.memory().starts_with("6,28318530717958647692528676655900576839433879875021164194988918461563281257241799725606965"));
        c.memory_subtract("6");
        assert!(c.memory().starts_with("0,2831853"));
        c.memory_store("−2");
        typed(&mut c, &["5", "×"]);
        c.memory_recall();
        assert_eq!(c.expression(), "5×(−2)");
        c.memory_clear();
        assert!(c.memory().is_empty());
        assert_eq!(c.memory_recall(), 0);
    }

    #[test]
    fn speichert_und_laedt() {
        let dir = std::env::temp_dir().join(format!("m3eqt-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        {
            let mut c = Calculator::new(Some(dir.clone()));
            c.load();
            typed(&mut c, &["7", "×", "6"]);
            c.equals();
            c.toggle_degrees();
            c.memory_store("42");
        }
        let mut c = Calculator::new(Some(dir.clone()));
        let (flags, _) = c.load();
        assert!(flags & changed::HISTORY != 0);
        assert_eq!(c.history()[0].result, "42");
        assert!(c.degrees());
        assert_eq!(c.memory(), "42");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn anzeige_mit_tausendertrennung_und_vorschau() {
        let mut c = calc();
        typed(&mut c, &["1", "2", "3", "4", "×", "2"]);
        assert_eq!(c.display_text(), "1.234×2");
        assert_eq!(c.preview(), "2.468");
        c.equals();
        assert_eq!(c.expression(), "2468");
        assert_eq!(c.last_expression(), "1234×2");
    }

    #[test]
    fn gleich_zweimal_aendert_nichts() {
        let mut c = calc();
        typed(&mut c, &["6", "×", "7"]);
        c.equals();
        assert_eq!(c.equals(), 0);
        assert_eq!(c.expression(), "42");
        assert_eq!(c.history().len(), 1);
    }

    #[test]
    fn verlaufsergebnis_einfuegen() {
        let mut c = calc();
        typed(&mut c, &["1", "+", "1"]);
        c.equals();
        c.clear();
        c.use_history_result(0);
        assert_eq!(c.expression(), "2");
        typed(&mut c, &["+"]);
        c.use_result("9");
        assert_eq!(c.expression(), "2+9");
    }

    #[test]
    fn wurzel_null_stuerzt_nicht_ab() {
        let mut c = calc();
        typed(&mut c, &["√", "0"]);
        c.equals();
        assert_eq!(c.expression(), "0");
    }

    #[test]
    fn vor_dem_laden_wird_nichts_gespeichert() {
        let dir = std::env::temp_dir().join(format!("m3eqt-leer-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut c = Calculator::new(Some(dir.clone()));
        typed(&mut c, &["1", "+", "1"]);
        c.equals();
        assert!(!dir.join(store::FILE_NAME).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn weitere_regeln() {
        assert_eq!(ex::last_step_length("10^("), 4);
        assert_eq!(ex::last_step_length("2π"), 1);
        assert_eq!(ex::snap_cursor("2+sin(30", 4), 6);
        assert_eq!(ex::snap_cursor("2+sin(30", 2), 2);
        assert!(ex::number_has_comma("1", ",5"));
        assert!(!ex::starts_number("2+3"));
        assert!(ex::should_close_parenthesis("sin(π"));
        assert!(ex::should_close_parenthesis("(3!"));
    }

    #[test]
    fn gewischte_zahl_genau_uebernehmen() {
        let pi = rechner_core::digits("π", false, 300).unwrap();
        let precise = format!("{},{}", pi.integer, pi.fraction);
        let mut c = calc();
        typed(&mut c, &["π"]);
        // nicht gewischt: π bleibt π
        c.type_operator_precise("+", &precise, false);
        assert_eq!(c.expression(), "π+");
        c.clear();
        typed(&mut c, &["π"]);
        c.type_operator_precise("+", &precise, true);
        assert_eq!(c.display_text(), "3,141592…+");
        assert_eq!(c.shown_cursor(), ex::len("3,141592…+"));
        typed(&mut c, &["5"]);
        // die Vorschau rechnet mit allen Stellen weiter
        let d = rechner_core::digits(c.expression(), false, 290).unwrap();
        assert_eq!(d.integer, "8");
        assert_eq!(&d.fraction[..280], &pi.fraction[..280]);
        // Löschen nimmt die lange Zahl am Stück
        c.backspace();
        c.backspace();
        c.backspace();
        assert_eq!(c.expression(), "");
        // nach „=“ mit endlosem Ergebnis: genau weiter
        typed(&mut c, &["1", "÷", "7"]);
        c.equals();
        let seventh = rechner_core::digits("1÷7", false, 200).unwrap();
        c.type_operator_precise("×", &format!("0,{}", seventh.fraction), false);
        assert_eq!(c.display_text(), "0,142857…×");
        // Cursor aus der Anzeige mitten in die gekürzte Zahl → ans Ende der Zahl
        c.set_shown_cursor(3);
        assert_eq!(c.shown_cursor(), ex::len("0,142857…"));
    }

    #[test]
    fn endliche_zahlen_genau() {
        assert_eq!(evaluate("123456789×987654321", false), Outcome::Number("121932631112635269".into()));
        assert_eq!(evaluate("0,1+0,2", false), Outcome::Number("0,3".into()));
        assert_eq!(evaluate("sin(30)", true), Outcome::Number("0,5".into()));
        assert_eq!(evaluate("2−5", false), Outcome::Number("−3".into()));
        assert_eq!(evaluate("1÷8", false), Outcome::Number("0,125".into()));
        // zu lang oder endlos: wie gewohnt
        assert_eq!(evaluate("99!", false), Outcome::Number(format_result(rechner_core::evaluate("99!", false).unwrap())));
        assert_eq!(evaluate("1÷3", false), Outcome::Number("0,333333333333".into()));
        assert_eq!(round_finite("0", "4999999999999999999999999"), ("0".into(), "5".into()));
        assert_eq!(round_finite("9", "9999999999999999999999999"), ("10".into(), String::new()));
        assert_eq!(round_finite("12", "5000"), ("12".into(), "5".into()));
    }

    #[test]
    fn fehlerfaelle() {
        // Rechenzeichen-Paar wird ersetzt
        let mut c = calc();
        typed(&mut c, &["5", "×", "−", "+"]);
        assert_eq!(c.expression(), "5+");
        // Zahl einfügen verschmilzt nicht
        let mut d = calc();
        typed(&mut d, &["1", "2"]);
        d.use_result("3,5");
        assert_eq!(d.expression(), "12×3,5");
        d.clear();
        typed(&mut d, &["5", "−"]);
        d.use_result("−2");
        assert_eq!(d.expression(), "5−(−2)");
        d.set_cursor(0);
        d.use_result("4");
        assert_eq!(d.expression(), "4×5−(−2)");
        // getippte lange Zahl bleibt sichtbar
        let mut e = calc();
        typed(&mut e, &["0", ","]);
        for _ in 0..25 {
            typed(&mut e, &["1"]);
        }
        assert_eq!(e.display_text().chars().filter(|c| *c == '1').count(), 25);
    }

    #[test]
    fn einfuegen() {
        let mut c = calc();
        typed(&mut c, &["1", "+"]);
        c.paste("23");
        assert_eq!((c.expression(), c.cursor()), ("1+23", 4));
        c.set_cursor(1);
        c.paste("×2");
        assert_eq!(c.expression(), "1×2+23");
        c.equals();
        c.paste("+1");
        assert_eq!(c.expression(), "25+1");
        c.equals();
        c.paste("7");
        assert_eq!(c.expression(), "7");
        assert_eq!(c.paste(""), 0);
    }
}
