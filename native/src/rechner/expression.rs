//! Regeln für das Bearbeiten eines Ausdrucks (reine Funktionen auf Text, ohne Zustand).
//!
//! Positionen zählen Zeichen (`char`). Alle Zeichen des Rechners liegen in der Basisebene von Unicode,
//! deshalb stimmen sie mit den UTF-16-Positionen der Oberfläche überein.

/// Mehrzeichen-Bausteine, die Löschen und Cursor als Ganzes behandeln.
pub const WHOLE_TOKENS: [&str; 10] = ["sin⁻¹(", "cos⁻¹(", "tan⁻¹(", "sin(", "cos(", "tan(", "ln(", "log(", "e^(", "10^("];

/// Zweistellige Operatoren: Zwei hintereinander ersetzen sich (außer Minus als Vorzeichen).
pub const BINARY_OPERATORS: [&str; 5] = ["+", "−", "×", "÷", "^"];

/// Ab so vielen Nachkommastellen ist eine Zahl „genau übernommen“ (π gewischt, endloses Ergebnis – die haben
/// mindestens 80) und wird gekürzt angezeigt; von Hand getippte Zahlen sind kürzer und bleiben sichtbar.
pub const LONG_NUMBER_DIGITS: usize = 40;

/// So viele Nachkommastellen zeigt eine gekürzte Zahl vor dem „…“ (wie Google: `3,141592…`).
pub const SHOWN_DIGITS: usize = 6;

/// Lange Zahlen im Ausdruck als (Anfang, Ende, Länge der Anzeige) in Zeichen.
pub fn long_numbers(expression: &str) -> Vec<(usize, usize, usize)> {
    let chars: Vec<char> = expression.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !(chars[i].is_ascii_digit() || chars[i] == ',') {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == ',') {
            i += 1;
        }
        let run = &chars[start..i];
        if let Some(comma) = run.iter().position(|&c| c == ',') {
            if run.len() - comma - 1 > LONG_NUMBER_DIGITS {
                out.push((start, i, comma + 1 + SHOWN_DIGITS + 1));
            }
        }
    }
    out
}

/// Ausdruck für die Anzeige: lange Zahlen gekürzt (`3,141592…`).
pub fn abbreviate(expression: &str) -> String {
    let chars: Vec<char> = expression.chars().collect();
    let mut out = String::new();
    let mut last = 0;
    for (start, end, shown) in long_numbers(expression) {
        out.extend(&chars[last..start]);
        out.extend(&chars[start..start + shown - 1]);
        out.push('…');
        last = end;
    }
    out.extend(&chars[last..]);
    out
}

/// Cursor im Ausdruck → Cursor in der gekürzten Anzeige.
pub fn to_shown(expression: &str, raw: usize) -> usize {
    let mut shift = 0;
    for (start, end, shown) in long_numbers(expression) {
        if raw >= end {
            shift += end - start - shown;
        } else if raw > start {
            return start - shift + shown;
        }
    }
    raw - shift
}

/// Cursor in der gekürzten Anzeige → Cursor im Ausdruck (in einer gekürzten Zahl: an ihr Ende).
pub fn from_shown(expression: &str, shown_pos: usize) -> usize {
    let mut shift = 0;
    for (start, end, shown) in long_numbers(expression) {
        let shown_start = start - shift;
        if shown_pos <= shown_start {
            break;
        }
        if shown_pos < shown_start + shown {
            return end;
        }
        shift += end - start - shown;
    }
    shown_pos + shift
}

/// Anzahl Zeichen.
pub fn len(text: &str) -> usize {
    text.chars().count()
}

/// Die ersten `n` Zeichen.
pub fn left(text: &str, n: usize) -> &str {
    match text.char_indices().nth(n) {
        Some((i, _)) => &text[..i],
        None => text,
    }
}

/// Alles ab Zeichen `n`.
pub fn right_from(text: &str, n: usize) -> &str {
    &text[left(text, n).len()..]
}

/// Länge des letzten Bausteins vor dem Cursor (`sin(` oder eine lange Zahl am Stück, sonst ein Zeichen).
pub fn last_step_length(before: &str) -> usize {
    let total = len(before);
    if let Some((start, end, _)) = long_numbers(before).last() {
        if *end == total {
            return end - start;
        }
    }
    WHOLE_TOKENS
        .iter()
        .find(|t| before.ends_with(*t))
        .map_or(1, |t| len(t))
}

/// Länge des nächsten Bausteins nach dem Cursor (eine lange Zahl am Stück, sonst ein Zeichen).
pub fn next_step_length(after: &str) -> usize {
    match long_numbers(after).first() {
        Some((0, end, _)) => *end,
        _ => 1,
    }
}

/// Cursorposition, die nie mitten in einem Baustein wie `sin(` liegt.
pub fn snap_cursor(expression: &str, position: i64) -> usize {
    let total = len(expression);
    let mut p = position.clamp(0, total as i64) as usize;
    for (start, end, _) in long_numbers(expression) {
        if p > start && p < end {
            p = end;
        }
    }
    for token in WHOLE_TOKENS {
        let token_len = len(token);
        for (byte, _) in expression.match_indices(token) {
            let start = len(&expression[..byte]);
            let end = start + token_len;
            if p > start && p < end {
                p = end;
            }
        }
    }
    p
}

fn is_number_char(c: char) -> bool {
    c.is_ascii_digit() || c == ','
}

/// Hat die Zahl am Cursor schon ein Komma?
pub fn number_has_comma(before: &str, after: &str) -> bool {
    before.chars().rev().take_while(|&c| is_number_char(c)).any(|c| c == ',')
        || after.chars().take_while(|&c| is_number_char(c)).any(|c| c == ',')
}

/// Steht links vom Cursor keine Ziffer (dann wird ein Komma zu „0,“)?
pub fn starts_number(before: &str) -> bool {
    !before.chars().next_back().is_some_and(is_number_char)
}

/// „( )“: schließen, wenn vor dem Cursor eine Klammer offen ist und ein Wert steht – sonst öffnen.
pub fn should_close_parenthesis(before: &str) -> bool {
    let open = before.matches('(').count() as i64 - before.matches(')').count() as i64;
    let value_end = before.chars().next_back().is_some_and(|c| c.is_ascii_digit() || ")πe%!²".contains(c));
    open > 0 && value_end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bausteine_am_stueck() {
        assert_eq!(last_step_length("2+sin("), 4);
        assert_eq!(last_step_length("sin⁻¹("), 6);
        assert_eq!(last_step_length("12"), 1);
        assert_eq!(snap_cursor("sin(30)", 2), 4);
        assert_eq!(snap_cursor("sin(30)", 99), 7);
    }

    #[test]
    fn lange_zahlen_gekuerzt_und_am_stueck() {
        let pi = "3,14159265358979323846264338327950288419716939937510";
        let e = format!("{pi}+5");
        assert_eq!(abbreviate(&e), "3,141592…+5");
        assert_eq!(to_shown(&e, len(&e)), len("3,141592…+5"));
        assert_eq!(to_shown(&e, 3), 9);
        assert_eq!(from_shown(&e, 9), len(pi));
        assert_eq!(from_shown(&e, 4), len(pi));
        assert_eq!(from_shown(&e, 11), len(&e));
        assert_eq!(last_step_length(pi), len(pi));
        assert_eq!(next_step_length(&e), len(pi));
        assert_eq!(snap_cursor(&e, 5), len(pi) as usize);
        assert_eq!(abbreviate("0,12345+1"), "0,12345+1");
    }

    #[test]
    fn komma_und_klammern() {
        assert!(number_has_comma("1,5", ""));
        assert!(!number_has_comma("1,5+2", ""));
        assert!(starts_number("2+"));
        assert!(!starts_number("2"));
        assert!(should_close_parenthesis("(2"));
        assert!(!should_close_parenthesis("(2+"));
        assert!(!should_close_parenthesis("2"));
    }
}
