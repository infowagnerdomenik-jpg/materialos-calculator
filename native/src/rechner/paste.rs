//! Eingefügter Text (Zwischenablage) → Schreibweise des Rechners.
//!
//! Zahlen dürfen in der Schreibweise der Sprache oder einer anderen kommen („1.234,5“, „1,234.5“,
//! „3.14“, „1 234“): Kommen Punkt und Komma vor, ist das letzte das Dezimalzeichen; kommt nur eins
//! vor, entscheidet die Sprache – das Tausenderzeichen der Sprache gilt nur vor genau drei Ziffern als
//! Trennung, sonst als Dezimalzeichen („3.14“ bleibt auch auf Deutsch 3,14). Rechenzeichen werden
//! übersetzt (`*` → `×`, `/` → `÷`, `-` → `−`, `sqrt` → `√` …), alles Unbekannte fällt weg, und
//! ab „=“ wird nichts übernommen (eine kopierte Rechnung „2+3 = 5“ ergibt „2+3“).

/// Zeichen, die innerhalb einer Zahl Tausender trennen können (außer Punkt und Komma).
const GROUP_ONLY: [char; 5] = [' ', '\u{a0}', '\u{202f}', '\u{2009}', '\''];
/// Wörter und Zeichen → Bausteine des Rechners (längere zuerst).
const WORDS: [(&str, &str); 22] = [
    ("arcsin(", "sin⁻¹("), ("arccos(", "cos⁻¹("), ("arctan(", "tan⁻¹("),
    ("sin⁻¹(", "sin⁻¹("), ("cos⁻¹(", "cos⁻¹("), ("tan⁻¹(", "tan⁻¹("),
    ("asin(", "sin⁻¹("), ("acos(", "cos⁻¹("), ("atan(", "tan⁻¹("),
    ("sqrt(", "√("), ("sin(", "sin("), ("cos(", "cos("), ("tan(", "tan("), ("log(", "log("), ("ln(", "ln("),
    ("sqrt", "√"), ("sin", "sin("), ("cos", "cos("), ("tan", "tan("), ("log", "log("), ("ln", "ln("),
    ("pi", "π"),
];
const SINGLE: [(char, &str); 22] = [
    ('+', "+"), ('-', "−"), ('−', "−"), ('–', "−"), ('*', "×"), ('×', "×"), ('·', "×"), ('x', "×"),
    ('/', "÷"), ('÷', "÷"), (':', "÷"), ('^', "^"), ('(', "("), (')', ")"), ('[', "("), (']', ")"),
    ('%', "%"), ('!', "!"), ('π', "π"), ('e', "e"), ('√', "√"), ('²', "²"),
];

/// Text aus der Zwischenablage in interne Schreibweise (Dezimalkomma, keine Tausendertrennung).
pub fn expression(text: &str, decimal: &str, group: &str) -> String {
    let text = text.split('=').next().unwrap_or("").to_lowercase().replace("**", "^");
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut i) = (String::new(), 0);
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() || ((c == ',' || c == '.') && chars.get(i + 1).is_some_and(char::is_ascii_digit)) {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || is_separator(chars[i]) && chars.get(i + 1).is_some_and(char::is_ascii_digit)) {
                i += 1;
            }
            out += &number(&chars[start..i], decimal, group);
            continue;
        }
        let rest: String = chars[i..].iter().collect();
        if let Some((word, token)) = WORDS.iter().find(|(w, _)| rest.starts_with(w)) {
            out += token;
            i += word.chars().count();
            continue;
        }
        if let Some((_, token)) = SINGLE.iter().find(|(s, _)| *s == c) {
            out += token;
        }
        i += 1;
    }
    out
}

fn is_separator(c: char) -> bool {
    c == '.' || c == ',' || GROUP_ONLY.contains(&c)
}

/// Eine Zahl samt Trennzeichen → Ziffern mit Dezimalkomma.
fn number(chars: &[char], decimal: &str, group: &str) -> String {
    let marks: Vec<(usize, char)> = chars.iter().copied().enumerate().filter(|(_, c)| *c == '.' || *c == ',').collect();
    let decimal_at = match marks.last() {
        None => None,
        Some(&(at, last)) => {
            let count = marks.iter().filter(|(_, c)| *c == last).count();
            let mixed = marks.iter().any(|(_, c)| *c != last);
            if count > 1 {
                None
            } else if mixed || decimal == last.to_string() {
                Some(at)
            } else {
                // nur ein Zeichen, nicht das Dezimalzeichen der Sprache: Tausendertrennung nur vor genau drei Ziffern
                let digits_after = chars[at + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
                let ends = at + 1 + digits_after == chars.len();
                if group == last.to_string() && digits_after == 3 && ends { None } else { Some(at) }
            }
        }
    };
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if c.is_ascii_digit() {
            out.push(*c);
        } else if Some(i) == decimal_at {
            if out.is_empty() {
                out.push('0');
            }
            out.push(',');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::expression;

    #[test]
    fn zahlen_in_jeder_schreibweise() {
        let de = |t| expression(t, ",", ".");
        let en = |t| expression(t, ".", ",");
        assert_eq!(de("1.234,5"), "1234,5");
        assert_eq!(de("1,234.5"), "1234,5");
        assert_eq!(de("3.14"), "3,14");
        assert_eq!(de("1.234"), "1234");
        assert_eq!(de("1.234.567"), "1234567");
        assert_eq!(de("1 234,5"), "1234,5");
        assert_eq!(de(".5"), "0,5");
        assert_eq!(en("1,234"), "1234");
        assert_eq!(en("1,5"), "1,5");
        assert_eq!(en("3.14"), "3,14");
        assert_eq!(en("1,23,456.7"), "123456,7");
        assert_eq!(expression("1'234.5", ".", "'"), "1234,5");
    }

    #[test]
    fn rechenzeichen_und_funktionen() {
        let de = |t| expression(t, ",", ".");
        assert_eq!(de("2*3 - 4/5"), "2×3−4÷5");
        assert_eq!(de("sqrt(2)+pi"), "√(2)+π");
        assert_eq!(de("asin(0.5) + sin 30"), "sin⁻¹(0,5)+sin(30");
        assert_eq!(de("2**8"), "2^8");
        assert_eq!(de("12 + 3 = 15"), "12+3");
        assert_eq!(de("Hallo 5 €"), "5");
        assert_eq!(de("3x4"), "3×4");
        assert_eq!(de(""), "");
    }
}
