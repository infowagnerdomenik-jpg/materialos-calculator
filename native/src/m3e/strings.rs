//! Sprachen wie in m3e: jede Sprache ist eine Textdatei (`sprachen/<tag>.txt`, `schlüssel = wert`),
//! Englisch ist die Grundsprache. Gleiche Schlüssel der App überschreiben die der Bibliothek.
//!
//! Die Oberfläche liest nur die Dateien (sie liegen in den Programm-Ressourcen) und gibt sie hierher;
//! Auswahl, Mehrzahl, Platzhalter, Zahlenschreibweise und Datumsangaben stehen hier.
//!
//! Zahlen: intern ist `,` das Dezimalzeichen und `.` die Tausendertrennung; [`Strings::localize`] macht
//! daraus die Schreibweise der Sprache (`@decimal`, `@group`, `@grouping = indian`).

use std::collections::{BTreeMap, HashMap};

/// Liest eine Sprachdatei (`schlüssel = wert`, `#` Kommentar, `\n` und `\uXXXX` erlaubt).
pub fn parse(text: &str, into: &mut HashMap<String, String>) {
    for raw in text.split('\n') {
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(i) = line.find('=') else { continue };
        if i == 0 {
            continue;
        }
        let value = line[i + 1..].trim().replace("\\n", "\n");
        into.insert(line[..i].trim().to_string(), unescape_unicode(&value));
    }
}

fn unescape_unicode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(p) = rest.find("\\u") {
        out.push_str(&rest[..p]);
        let hex = rest.get(p + 2..p + 6).filter(|h| h.chars().all(|c| c.is_ascii_hexdigit()));
        match hex.and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32) {
            Some(c) => {
                out.push(c);
                rest = &rest[p + 6..];
            }
            None => {
                out.push_str("\\u");
                rest = &rest[p + 2..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Sprache beim Start bzw. nach einer Änderung: zuerst die App-Sprache von Android 13+ (`app`, falls das
/// System eine meldet), dann die in der App gewählte (`chosen`, wenn es sie gibt), sonst die passende zu den
/// Systemsprachen.
pub fn choose(app: Option<&str>, chosen: &str, locales: &[&str], tags: &[String]) -> String {
    if let Some(app) = app.filter(|a| !a.is_empty()) {
        return resolve(&[app], tags);
    }
    if !chosen.is_empty() && tags.iter().any(|t| t == chosen) {
        return chosen.to_string();
    }
    resolve(locales, tags)
}

/// Gewählte Sprache für die Sprachliste (leer = „wie das System“): App-Sprache von Android, sonst die Einstellung.
pub fn chosen(app: Option<&str>, setting: &str, tags: &[String]) -> String {
    match app {
        Some("") => String::new(),
        Some(a) => resolve(&[a], tags),
        None => setting.to_string(),
    }
}

/// Passende Sprache für die Systemsprachen (in deren Reihenfolge), sonst Englisch.
pub fn resolve(locales: &[&str], tags: &[String]) -> String {
    let has = |t: &str| tags.iter().any(|x| x == t);
    for l in locales {
        let parts: Vec<&str> = l.split(['-', '_']).filter(|p| !p.is_empty()).collect();
        let Some(first) = parts.first() else { continue };
        let mut lang = first.to_lowercase();
        let (mut script, mut region) = (String::new(), String::new());
        for p in &parts[1..] {
            if p.len() == 4 {
                script = p.to_string();
            } else if p.len() == 2 || p.len() == 3 {
                region = p.to_uppercase();
            }
        }
        lang = match lang.as_str() {
            "iw" => "he",
            "in" => "id",
            "ji" => "yi",
            "no" | "nn" => "nb",
            "fil" => "tl",
            other => other,
        }
        .to_string();
        let mut candidates = Vec::new();
        if !region.is_empty() {
            candidates.push(format!("{lang}-{region}"));
        }
        if lang == "zh" {
            if script == "Hant" || ["TW", "HK", "MO"].contains(&region.as_str()) {
                candidates.extend(["zh-TW".into(), "zh-HK".into()]);
            } else {
                candidates.push("zh-CN".into());
            }
        }
        if lang == "pt" {
            candidates.push(if region == "PT" { "pt-PT" } else { "pt-BR" }.into());
        }
        if lang == "sr" && script == "Latn" {
            candidates.push("sr-Latn".into());
        }
        if lang == "es" && !region.is_empty() && region != "ES" {
            candidates.push("es-419".into());
        }
        candidates.push(lang);
        if let Some(c) = candidates.into_iter().find(|c| has(c)) {
            return c;
        }
    }
    "en".into()
}

/// Mehrzahl-Kategorie (CLDR) einer Zahl für eine Sprache: zero, one, two, few, many, other.
pub fn plural_category(tag: &str, n: f64) -> &'static str {
    let lang = tag.split('-').next().unwrap_or("");
    let i = n.abs().floor() as i64;
    let integer = n == n.floor();
    let (m10, m100) = (i % 10, i % 100);
    let in_ = |list: &[&str]| list.contains(&lang);
    let slavic_few = (2..=4).contains(&m10) && !(12..=14).contains(&m100);
    if in_(&["ja", "zh", "ko", "vi", "th", "id", "ms", "lo", "km", "my"]) {
        return "other";
    }
    if in_(&["tr", "az", "ka", "hu", "mn", "ky", "kk", "uz", "fa", "si"]) {
        return if integer && i == 1 { "one" } else { "other" };
    }
    if in_(&["fr", "hi", "mr", "bn", "as", "gu", "pa", "kn", "am", "zu", "hy"]) {
        return if i == 0 || i == 1 { "one" } else { "other" };
    }
    match lang {
        "pt" if tag == "pt-PT" => return if integer && i == 1 { "one" } else { "other" },
        "pt" => return if i == 0 || i == 1 { "one" } else { "other" },
        "ru" | "uk" | "be" => {
            return if !integer {
                "other"
            } else if m10 == 1 && m100 != 11 {
                "one"
            } else if slavic_few {
                "few"
            } else {
                "many"
            };
        }
        "sr" | "hr" | "bs" => {
            return if !integer {
                "other"
            } else if m10 == 1 && m100 != 11 {
                "one"
            } else if slavic_few {
                "few"
            } else {
                "other"
            };
        }
        "pl" => {
            return if !integer {
                "other"
            } else if i == 1 {
                "one"
            } else if slavic_few {
                "few"
            } else {
                "many"
            };
        }
        "cs" | "sk" => {
            return if !integer {
                "many"
            } else if i == 1 {
                "one"
            } else if (2..=4).contains(&i) {
                "few"
            } else {
                "other"
            };
        }
        "sl" => {
            return match m100 {
                1 => "one",
                2 => "two",
                3 | 4 => "few",
                _ if !integer => "few",
                _ => "other",
            };
        }
        "lt" => {
            let teen = (11..=19).contains(&m100);
            return if m10 == 1 && !teen {
                "one"
            } else if (2..=9).contains(&m10) && !teen {
                "few"
            } else if integer {
                "other"
            } else {
                "many"
            };
        }
        "lv" => {
            return if m10 == 0 || (11..=19).contains(&m100) {
                "zero"
            } else if m10 == 1 && m100 != 11 {
                "one"
            } else {
                "other"
            };
        }
        "ro" => {
            return if integer && i == 1 {
                "one"
            } else if !integer || i == 0 || (2..=19).contains(&m100) {
                "few"
            } else {
                "other"
            };
        }
        "ar" => {
            return match i {
                0 => "zero",
                1 => "one",
                2 => "two",
                _ if (3..=10).contains(&m100) => "few",
                _ if (11..=99).contains(&m100) => "many",
                _ => "other",
            };
        }
        "he" => {
            return if integer && i == 1 {
                "one"
            } else if integer && i == 2 {
                "two"
            } else {
                "other"
            };
        }
        "mk" | "is" => return if integer && m10 == 1 && m100 != 11 { "one" } else { "other" },
        "ga" | "cy" => return if i == 1 { "one" } else { "other" },
        _ => {}
    }
    if integer && i == 1 { "one" } else { "other" }
}

/// Platzhalter `{name}` ersetzen.
pub fn fill(text: &str, args: &[(&str, &str)]) -> String {
    let mut s = text.to_string();
    for (k, v) in args {
        s = s.replace(&format!("{{{k}}}"), v);
    }
    s
}

/// `1234567` → `12.34.567` (intern `.` als Trennung).
fn group_indian(digits: &str) -> String {
    let chars: Vec<char> = digits.chars().collect();
    if chars.len() <= 3 {
        return digits.to_string();
    }
    let (head, tail) = chars.split_at(chars.len() - 3);
    let mut out = String::new();
    for (i, c) in head.iter().enumerate() {
        if i > 0 && (head.len() - i) % 2 == 0 {
            out.push('.');
        }
        out.push(*c);
    }
    out.push('.');
    out.extend(tail);
    out
}

/// Tage seit 1970-01-01 für ein Datum (gregorianisch).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Kalenderdatum (Jahr, Monat, Tag) in der Ortszeit – das liefert die Oberfläche (Uhr und Zeitzone).
pub type Date = (i64, i64, i64);

/// Texte einer Sprache samt aller verfügbaren Sprachdateien.
#[derive(Debug, Default)]
pub struct Strings {
    /// Tag → (Bibliothek, App) als Rohtext
    files: BTreeMap<String, (String, String)>,
    tag: String,
    texts: HashMap<String, String>,
    english: HashMap<String, String>,
}

impl Strings {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sprachdatei bekannt machen (`app`: Datei der App, sonst der Bibliothek).
    pub fn add_file(&mut self, tag: &str, text: &str, app: bool) {
        let entry = self.files.entry(tag.to_string()).or_default();
        if app { entry.1 = text.to_string() } else { entry.0 = text.to_string() }
        if tag == "en" {
            self.english = self.load(tag);
        }
    }

    fn load(&self, tag: &str) -> HashMap<String, String> {
        let mut map = HashMap::new();
        if let Some((lib, app)) = self.files.get(tag) {
            parse(lib, &mut map);
            parse(app, &mut map);
        }
        map
    }

    /// Verfügbare Sprachen, Englisch zuerst.
    pub fn available(&self) -> Vec<String> {
        let mut tags: Vec<String> = self.files.keys().cloned().collect();
        if !tags.iter().any(|t| t == "en") {
            tags.push("en".into());
        }
        tags.sort_by(|a, b| (a != "en").cmp(&(b != "en")).then(a.cmp(b)));
        tags
    }

    pub fn tag(&self) -> &str {
        &self.tag
    }

    /// Sprache wählen; `false`, wenn sie schon gewählt war.
    pub fn select(&mut self, tag: &str) -> bool {
        if tag == self.tag {
            return false;
        }
        self.tag = tag.to_string();
        self.texts = if tag == "en" { self.english.clone() } else { self.load(tag) };
        true
    }

    /// Text zu `key` (aktuelle Sprache, sonst Englisch); `None`, wenn es ihn nicht gibt.
    pub fn lookup(&self, key: &str) -> Option<&str> {
        self.texts.get(key).or_else(|| self.english.get(key)).map(String::as_str)
    }

    /// Text zu `key` mit Platzhaltern; unbekannt → der Schlüssel selbst.
    pub fn t(&self, key: &str, args: &[(&str, &str)]) -> String {
        fill(self.lookup(key).unwrap_or(key), args)
    }

    /// Mehrzahl: `key.<kategorie>`, sonst `key.other`, sonst `key`; `{count}` wird eingesetzt.
    pub fn plural(&self, key: &str, count: f64, args: &[(&str, &str)]) -> String {
        let count_text = if count == count.floor() { format!("{}", count as i64) } else { format!("{count}") };
        let mut all: Vec<(&str, &str)> = args.to_vec();
        all.push(("count", &count_text));
        let specific = format!("{key}.{}", plural_category(&self.tag, count));
        let other = format!("{key}.other");
        for k in [specific.as_str(), other.as_str()] {
            if self.lookup(k).is_some() {
                return self.t(k, &all);
            }
        }
        self.t(key, &all)
    }

    fn setting(&self, key: &str) -> Option<&str> {
        self.texts.get(key).map(String::as_str)
    }

    pub fn decimal(&self) -> &str {
        self.lookup("@decimal").unwrap_or(".")
    }
    pub fn group(&self) -> &str {
        self.lookup("@group").unwrap_or(",")
    }
    pub fn rtl(&self) -> bool {
        self.setting("@rtl") == Some("true")
    }
    fn indian_grouping(&self) -> bool {
        self.setting("@grouping") == Some("indian")
    }

    /// Alle Sprachen als (Tag, Name), nach Namen sortiert.
    pub fn languages(&self) -> Vec<(String, String)> {
        let mut list: Vec<(String, String)> = self
            .available()
            .into_iter()
            .map(|tag| {
                let name = if tag == self.tag { self.texts.get("@name").cloned() } else { self.load(&tag).remove("@name") };
                let name = name.filter(|n| !n.is_empty()).unwrap_or_else(|| tag.clone());
                (tag, name)
            })
            .collect();
        list.sort_by_key(|(_, name)| name.to_lowercase());
        list
    }

    /// Zahl in interner Schreibweise → Schreibweise der Sprache.
    pub fn localize(&self, internal: &str) -> String {
        let mut text = internal.to_string();
        if self.indian_grouping() {
            text = regroup_indian(&text);
        }
        let (dec, grp) = (self.decimal(), self.group());
        if dec == "," && grp == "." {
            return text;
        }
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                ',' => out.push_str(dec),
                '.' => out.push_str(grp),
                c => out.push(c),
            }
        }
        out
    }

    /// Cursor im lokalisierten Text zu einer Position ohne Tausendertrennung (Positionen in Zeichen).
    pub fn display_cursor(&self, localized: &str, raw_cursor: usize) -> usize {
        let grp: Vec<char> = self.group().chars().collect();
        let chars: Vec<char> = localized.chars().collect();
        let (mut raw, mut shown) = (0, 0);
        while raw < raw_cursor && shown < chars.len() {
            if grp.first() != Some(&chars[shown]) || grp.len() != 1 {
                raw += 1;
            }
            shown += 1;
        }
        shown
    }

    /// Position ohne Tausendertrennung zu einem Cursor im lokalisierten Text.
    pub fn raw_cursor(&self, localized: &str, display_position: usize) -> usize {
        let grp: Vec<char> = self.group().chars().collect();
        localized.chars().take(display_position).filter(|c| grp.len() != 1 || grp[0] != *c).count()
    }

    /// „Heute“, „Gestern“, „Früher“ (ohne Datum) oder Datum in der Sprache.
    pub fn relative_day_label(&self, date: Option<Date>, today: Date) -> String {
        let Some((y, m, d)) = date else { return self.t("m3e.date.earlier", &[]) };
        let days_ago = days_from_civil(today.0, today.1, today.2) - days_from_civil(y, m, d);
        match days_ago {
            0 => self.t("m3e.date.today", &[]),
            1 => self.t("m3e.date.yesterday", &[]),
            _ => {
                let month = self.t(&format!("m3e.month.{m}"), &[]);
                let (day, year) = (d.to_string(), y.to_string());
                let key = if y == today.0 { "m3e.date.short" } else { "m3e.date.full" };
                self.t(key, &[("day", &day), ("month", &month), ("year", &year)])
            }
        }
    }
}

/// Dreiergruppen ganzer Zahlen (nicht hinter einem Komma) in indische Gruppen umsetzen.
fn regroup_indian(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let after_number = i > 0 && (chars[i - 1].is_ascii_digit() || chars[i - 1] == ',');
        if chars[i].is_ascii_digit() && !after_number {
            // Ziffern und Trennpunkte am Stück
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || (chars[i] == '.' && chars.get(i + 1).is_some_and(|c| c.is_ascii_digit()))) {
                i += 1;
            }
            let run: String = chars[start..i].iter().collect();
            let groups: Vec<&str> = run.split('.').collect();
            let well_formed = groups.len() > 1 && groups[0].len() <= 3 && groups[1..].iter().all(|g| g.len() == 3);
            out.push_str(&if well_formed { group_indian(&run.replace('.', "")) } else { run });
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn sprache_aufloesen() {
        let t = tags(&["en", "de", "pt-BR", "pt-PT", "zh-CN", "zh-TW", "es", "es-419", "nb", "he"]);
        assert_eq!(resolve(&["de-DE"], &t), "de");
        assert_eq!(resolve(&["pt-PT"], &t), "pt-PT");
        assert_eq!(resolve(&["pt"], &t), "pt-BR");
        assert_eq!(resolve(&["zh-Hant-HK"], &t), "zh-TW");
        assert_eq!(resolve(&["es-MX"], &t), "es-419");
        assert_eq!(resolve(&["no"], &t), "nb");
        assert_eq!(resolve(&["iw-IL"], &t), "he");
        assert_eq!(resolve(&["xx"], &t), "en");
    }

    #[test]
    fn mehrzahl() {
        assert_eq!(plural_category("de", 1.0), "one");
        assert_eq!(plural_category("de", 2.0), "other");
        assert_eq!(plural_category("ru", 3.0), "few");
        assert_eq!(plural_category("ru", 11.0), "many");
        assert_eq!(plural_category("ar", 0.0), "zero");
        assert_eq!(plural_category("fr", 0.0), "one");
    }

    #[test]
    fn datei_lesen() {
        let mut m = HashMap::new();
        parse("# Kommentar\na = b\nzeile = 1\\n2\nherz = \\u2764\nleer\n=x\n", &mut m);
        assert_eq!(m.get("a").unwrap(), "b");
        assert_eq!(m.get("zeile").unwrap(), "1\n2");
        assert_eq!(m.get("herz").unwrap(), "❤");
        assert_eq!(m.len(), 3);
    }

    fn strings(de: &str) -> Strings {
        let mut s = Strings::new();
        s.add_file("en", "@name = English\n@decimal = .\n@group = ,\ncopied = Copied: {value}\nn.one = {count} item\nn.other = {count} items\nm3e.date.today = Today\nm3e.date.yesterday = Yesterday\nm3e.date.short = {month} {day}\nm3e.date.full = {month} {day}, {year}\nm3e.month.3 = March\n", false);
        s.add_file("de", de, false);
        s
    }

    #[test]
    fn texte_mehrzahl_und_zahlen() {
        let mut s = strings("@name = Deutsch\n@decimal = ,\n@group = .\ncopied = Kopiert: {value}\n");
        s.select("de");
        assert_eq!(s.t("copied", &[("value", "3")]), "Kopiert: 3");
        assert_eq!(s.plural("n", 2.0, &[]), "2 items"); // Englisch als Rückfall
        assert_eq!(s.localize("1.234,5"), "1.234,5");
        s.select("en");
        assert_eq!(s.localize("1.234,5"), "1,234.5");
        assert_eq!(s.display_cursor("1,234", 2), 3);
        assert_eq!(s.raw_cursor("1,234", 3), 2);
        assert_eq!(s.languages(), vec![("de".into(), "Deutsch".into()), ("en".into(), "English".into())]);
    }

    #[test]
    fn indische_gruppen() {
        let mut s = strings("@name = हिन्दी\n@grouping = indian\n");
        s.select("de");
        assert_eq!(s.localize("1.234.567,891"), "12,34,567.891");
        assert_eq!(s.localize("0,1234"), "0.1234");
    }

    #[test]
    fn tage() {
        let s = strings("");
        let today = (2026, 3, 10);
        assert_eq!(s.relative_day_label(Some((2026, 3, 10)), today), "Today");
        assert_eq!(s.relative_day_label(Some((2026, 3, 9)), today), "Yesterday");
        assert_eq!(s.relative_day_label(Some((2026, 3, 1)), today), "March 1");
        assert_eq!(s.relative_day_label(Some((2025, 3, 1)), today), "March 1, 2025");
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11017);
    }

}

#[cfg(test)]
mod sprachdateien {
    use super::*;

    /// Jede Sprachdatei des Rechners (aus m3e) hat alle Texte, die er braucht, und es sind mindestens 80.
    #[test]
    fn alle_sprachdateien_des_rechners() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../m3e/apps/rechner/sprachen");
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).expect("Sprachordner") {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "txt") {
                continue;
            }
            count += 1;
            let mut map = HashMap::new();
            parse(&std::fs::read_to_string(&path).unwrap(), &mut map);
            for key in ["app.name", "copied", "error.div_zero", "key.equals"] {
                assert!(map.contains_key(key), "{} {key}", path.display());
            }
        }
        assert!(count >= 80, "{count} Sprachen");
    }
}
