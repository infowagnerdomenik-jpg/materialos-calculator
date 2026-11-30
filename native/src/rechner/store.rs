//! Verlauf, Winkelmodus und Zahlenspeicher im privaten Datenordner (`rechner-verlauf.json`).
//!
//! Gleiches Format wie der Flutter-Rechner (kurze Schlüssel `a`, `e`, `z`), dazu `speicher` für MS.
//! Ohne Fremdbibliothek: Das Format ist klein, ein eigener JSON-Leser und -Schreiber genügt.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Ein Eintrag im Verlauf (interne Schreibweise: `,` Dezimalzeichen, ohne Tausendertrennung).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Calculation {
    pub expression: String,
    pub result: String,
    /// Zeitpunkt (ms seit 1970); 0 bei Einträgen aus alten Versionen.
    pub time: i64,
}

/// Gespeicherter Stand.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StoredState {
    pub history: Vec<Calculation>,
    pub degrees: bool,
    /// Hell/Dunkel aus Version 1.4 („hell“, „dunkel“, „system“), falls noch gespeichert.
    pub legacy_design: String,
    /// Zahlenspeicher (MS/M+/M−), interne Schreibweise; leer = nichts gespeichert.
    pub memory: String,
}

pub const FILE_NAME: &str = "rechner-verlauf.json";

fn file(dir: &Path) -> PathBuf {
    dir.join(FILE_NAME)
}

/// Gespeicherter Stand; `None`, wenn noch nichts (Lesbares) gespeichert ist.
pub fn load(dir: &Path) -> Option<StoredState> {
    parse(&fs::read_to_string(file(dir)).ok()?)
}

/// Speichert sicher: erst in eine Nebendatei, dann umbenennen (nie eine halbe Datei).
pub fn save(dir: &Path, state: &StoredState) {
    let path = file(dir);
    let temp = path.with_extension("json.neu");
    if fs::write(&temp, to_json(state)).is_ok() {
        let _ = fs::rename(&temp, &path);
    }
}

/// Liest das Format; `None` bei kaputter Datei (dann bleibt der Verlauf leer, wie bisher).
pub fn parse(text: &str) -> Option<StoredState> {
    let Json::Object(root) = Parser::new(text).document()? else {
        return None;
    };
    let Some(Json::Array(list)) = root.get("verlauf") else {
        return None;
    };
    let mut state = StoredState::default();
    for item in list {
        let Json::Object(e) = item else { return None };
        let (Some(Json::String(a)), Some(Json::String(r))) = (e.get("a"), e.get("e")) else {
            return None;
        };
        let time = match e.get("z") {
            Some(Json::Number(z)) => *z as i64,
            _ => 0,
        };
        state.history.push(Calculation { expression: a.clone(), result: r.clone(), time });
    }
    state.degrees = matches!(root.get("grad"), Some(Json::Bool(true)));
    if let Some(Json::String(d)) = root.get("design") {
        state.legacy_design = d.clone();
    }
    if let Some(Json::String(m)) = root.get("speicher") {
        state.memory = m.clone();
    }
    Some(state)
}

/// Schreibt das Format (kompakt, Schlüsselreihenfolge wie Flutter).
pub fn to_json(state: &StoredState) -> String {
    let mut out = String::from("{\"grad\":");
    out.push_str(if state.degrees { "true" } else { "false" });
    out.push_str(",\"verlauf\":[");
    for (i, c) in state.history.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"a\":");
        quote(&mut out, &c.expression);
        out.push_str(",\"e\":");
        quote(&mut out, &c.result);
        if c.time > 0 {
            out.push_str(&format!(",\"z\":{}", c.time));
        }
        out.push('}');
    }
    out.push(']');
    if !state.memory.is_empty() {
        out.push_str(",\"speicher\":");
        quote(&mut out, &state.memory);
    }
    out.push('}');
    out
}

fn quote(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

// ───────────────────────────── kleiner JSON-Leser ─────────────────────────────

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

struct Parser<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Parser { chars: text.chars().peekable() }
    }

    fn document(&mut self) -> Option<Json> {
        let value = self.value()?;
        self.space();
        self.chars.peek().is_none().then_some(value)
    }

    fn space(&mut self) {
        while self.chars.peek().is_some_and(|c| c.is_whitespace()) {
            self.chars.next();
        }
    }

    fn expect(&mut self, word: &str) -> Option<()> {
        word.chars().all(|w| self.chars.next() == Some(w)).then_some(())
    }

    fn value(&mut self) -> Option<Json> {
        self.space();
        match *self.chars.peek()? {
            '{' => self.object(),
            '[' => self.array(),
            '"' => self.string().map(Json::String),
            't' => self.expect("true").map(|_| Json::Bool(true)),
            'f' => self.expect("false").map(|_| Json::Bool(false)),
            'n' => self.expect("null").map(|_| Json::Null),
            _ => self.number(),
        }
    }

    fn object(&mut self) -> Option<Json> {
        self.chars.next();
        let mut map = BTreeMap::new();
        self.space();
        if self.chars.peek() == Some(&'}') {
            self.chars.next();
            return Some(Json::Object(map));
        }
        loop {
            self.space();
            let key = self.string()?;
            self.space();
            self.expect(":")?;
            let value = self.value()?;
            map.insert(key, value);
            self.space();
            match self.chars.next()? {
                ',' => continue,
                '}' => return Some(Json::Object(map)),
                _ => return None,
            }
        }
    }

    fn array(&mut self) -> Option<Json> {
        self.chars.next();
        let mut list = Vec::new();
        self.space();
        if self.chars.peek() == Some(&']') {
            self.chars.next();
            return Some(Json::Array(list));
        }
        loop {
            list.push(self.value()?);
            self.space();
            match self.chars.next()? {
                ',' => continue,
                ']' => return Some(Json::Array(list)),
                _ => return None,
            }
        }
    }

    fn hex4(&mut self) -> Option<u32> {
        let mut v = 0;
        for _ in 0..4 {
            v = v * 16 + self.chars.next()?.to_digit(16)?;
        }
        Some(v)
    }

    fn string(&mut self) -> Option<String> {
        self.expect("\"")?;
        let mut out = String::new();
        loop {
            match self.chars.next()? {
                '"' => return Some(out),
                '\\' => match self.chars.next()? {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{8}'),
                    'f' => out.push('\u{c}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let high = self.hex4()?;
                        let code = if (0xD800..0xDC00).contains(&high) {
                            self.expect("\\u")?;
                            let low = self.hex4()?;
                            0x10000 + ((high - 0xD800) << 10) + (low.checked_sub(0xDC00)? & 0x3FF)
                        } else {
                            high
                        };
                        out.push(char::from_u32(code)?);
                    }
                    _ => return None,
                },
                c => out.push(c),
            }
        }
    }

    fn number(&mut self) -> Option<Json> {
        let mut text = String::new();
        while self.chars.peek().is_some_and(|c| c.is_ascii_digit() || "+-.eE".contains(*c)) {
            text.push(self.chars.next()?);
        }
        text.parse().ok().map(Json::Number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_das_flutter_format() {
        let s = parse(r#"{"grad":true,"verlauf":[{"a":"1÷7","e":"0,142857142857","z":1700000000000},{"a":"2+2","e":"4"}]}"#).unwrap();
        assert!(s.degrees);
        assert_eq!(s.history.len(), 2);
        assert_eq!(s.history[0].expression, "1÷7");
        assert_eq!(s.history[0].time, 1_700_000_000_000);
        assert_eq!(s.history[1].time, 0);
        assert!(s.memory.is_empty());
    }

    #[test]
    fn schreibt_und_liest_wieder() {
        let state = StoredState {
            history: vec![Calculation { expression: "π×\"2\"".into(), result: "6,28".into(), time: 5 }],
            degrees: false,
            legacy_design: String::new(),
            memory: "3,14159".into(),
        };
        assert_eq!(parse(&to_json(&state)), Some(state));
    }

    #[test]
    fn kaputte_datei_ist_kein_stand() {
        assert_eq!(parse("{\"verlauf\":[{\"a\":1}]}"), None);
        assert_eq!(parse("nichts"), None);
        assert_eq!(parse(r#"{"grad":false}"#), None);
    }
}
