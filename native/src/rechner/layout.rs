//! Aufteilung der Rechnerseite (wie layout.dart im Flutter-Rechner, an Googles Rechner ausgemessen):
//! Anordnung (Hochformat, Querformat, kompakt), Tastenhöhen, Tastenfeld, Karte mit Verlauf und Anzeige.
//! Die Oberfläche fragt mit der verfügbaren Größe und bekommt alle Maße fertig.

/// Abstand zwischen den Tasten und zum Fensterrand.
pub const KEY_GAP: f64 = 4.0;
pub const EDGE_PADDING: f64 = 5.0;
/// Karte mit Verlauf und Anzeige: Rand, Ecken, Abstand zu den Tasten, Höhe des Griffs.
pub const CARD_MARGIN: f64 = 8.0;
pub const CARD_RADIUS: f64 = 28.0;
pub const CARD_GAP: f64 = 8.0;
pub const HANDLE_HEIGHT: f64 = 24.0;
/// Anzeige in der Karte: höchstens so hoch (Eingabe + Vorschau); sie nimmt nur, was ihr Inhalt braucht.
pub const MIN_DISPLAY_HEIGHT: f64 = 150.0;
pub const MAX_DISPLAY_HEIGHT: f64 = 260.0;
/// Zugeklappt hat mindestens ein ganzer Verlaufseintrag Platz (Ausdruck + Ergebnis); sonst werden die Tasten
/// niedriger (wie Google in der angedeuteten Stufe).
pub const MIN_HISTORY_HEIGHT: f64 = 116.0;
/// Kopfzeile mit Verlauf- und Menüknopf.
pub const TOP_BAR_HEIGHT: f64 = 64.0;
/// Niedriger werden Tasten nicht, um dem Verlauf Platz zu machen …
pub const MIN_KEY_ROW_HEIGHT: f64 = 56.0;
/// … bei wenig Höhe (Splitscreen) aber bis hierhin, damit die Anzeige lesbar bleibt (Karte mindestens so hoch).
pub const MIN_SPLIT_KEY_ROW_HEIGHT: f64 = 32.0;
pub const MIN_SPLIT_CARD_HEIGHT: f64 = 48.0;
/// Aufklappen der Wissenschaftstasten geht, solange acht Reihen im (gleich hohen) Tastenfeld so hoch werden.
pub const MIN_SCIENTIFIC_ROW: f64 = 18.0;
/// Große Fenster (Desktop, Vollbild): Der Rechner wächst nur bis zu dieser Breite und steht dann mittig;
/// Tasten werden höchstens so hoch. Auf dem Handy greift das nicht (≈ 412 px breit, Tasten ≈ 94 px).
pub const MAX_PORTRAIT_WIDTH: f64 = 560.0;
pub const MAX_LANDSCAPE_WIDTH: f64 = 1100.0;
pub const MAX_ROW_HEIGHT: f64 = 96.0;
pub const MAX_LANDSCAPE_ROW_HEIGHT: f64 = 80.0;
/// Fenster am PC: Startgröße und kleinste Größe.
pub const DESKTOP_WINDOW_WIDTH: f64 = 480.0;
pub const DESKTOP_WINDOW_HEIGHT: f64 = 900.0;
pub const DESKTOP_MIN_WINDOW_HEIGHT: f64 = 600.0;
/// Querformat erst ab dieser Breite.
const LANDSCAPE_MIN_WIDTH: f64 = 600.0;
/// Darunter ist das Hochformat zu niedrig: kompakte Tasten (fünf Spalten).
const COMPACT_ROW_HEIGHT: f64 = 40.0;
/// Platz über dem Tastenfeld, der im Hochformat mindestens bleibt.
const KEYPAD_HEADROOM: f64 = 56.0;

pub const PORTRAIT: u32 = 0;
pub const LANDSCAPE: u32 = 1;
pub const COMPACT: u32 = 2;

/// Alle Maße der Seite für eine verfügbare Größe (px).
#[repr(C)]
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Page {
    /// 0 Hochformat · 1 Querformat · 2 kompakt
    pub mode: u32,
    /// Tastenhöhe (Hochformat: so, dass die Karte darüber Platz behält)
    pub row_height: f64,
    pub window_height: f64,
    /// So breit ist der Rechner (große Fenster: begrenzt, dann mittig).
    pub content_width: f64,
    /// Zeile mit dem Aufklapp-Knopf (nur Hochformat; in niedrigen Fenstern knapper, wie Google)
    pub expand_row_height: f64,
    /// Tastenfeld: Höhe, Reihen (5 bzw. aufgeklappt 8) im Hochformat, Reihe im kompakten Format
    pub keypad_height: f64,
    pub five_rows: f64,
    pub eight_rows: f64,
    pub compact_row: f64,
    /// Wissenschaftstasten aufklappbar?
    pub can_scientific: u32,
    /// Tastenblock (Aufklapp-Zeile + Tasten + Rand)
    pub keys_height: f64,
    /// Karte zu: Anfang und Höhe
    pub card_top: f64,
    pub closed_card_height: f64,
    /// Genug Höhe für Griff und Verlaufsrest? (Splitscreen: nein – die Anzeige bekommt die ganze Karte)
    pub roomy: u32,
    pub handle_size: f64,
    /// Platz der Anzeige (danach plant sie; sie selbst nimmt nur, was ihr Inhalt braucht)
    pub display_room: f64,
}

/// Zeile mit dem Aufklapp-Knopf (Hochformat).
pub fn expand_row_height(height: f64) -> f64 {
    if height < 500.0 { 40.0 } else { 56.0 }
}

pub fn page(width: f64, height: f64) -> Page {
    let landscape = width > height && width >= LANDSCAPE_MIN_WIDTH;
    let content_width = width.min(if landscape { MAX_LANDSCAPE_WIDTH } else { MAX_PORTRAIT_WIDTH });
    let key_width = (content_width - 2.0 * EDGE_PADDING - 3.0 * KEY_GAP) / 4.0;
    // Tastenhöhe wie Google: 57 % der Fensterhöhe für 5 Reihen, höchstens fast quadratisch
    let google_row = (key_width * 0.957).min((0.57 * height - 4.0 * KEY_GAP) / 5.0).min(MAX_ROW_HEIGHT);
    let mode = if landscape { LANDSCAPE } else if google_row < COMPACT_ROW_HEIGHT { COMPACT } else { PORTRAIT };
    let portrait = mode == PORTRAIT;
    let expand = if portrait { expand_row_height(height) } else { 0.0 };

    // Hochformat: Tasten höchstens so hoch, dass über ihnen Anzeige + Griff + ein ganzer Verlaufseintrag Platz
    // haben (Tasten ≥ MIN_KEY_ROW_HEIGHT), bei wenig Höhe wenigstens eine lesbare Anzeige (bis
    // MIN_SPLIT_KEY_ROW_HEIGHT); nie größer als nach der Google-Regel
    let row_height = if portrait {
        let fixed = TOP_BAR_HEIGHT + CARD_GAP + expand + EDGE_PADDING + 4.0 * KEY_GAP;
        let with_history = (height - fixed - (MIN_DISPLAY_HEIGHT + HANDLE_HEIGHT + MIN_HISTORY_HEIGHT)) / 5.0;
        let display_only = (height - fixed - MIN_SPLIT_CARD_HEIGHT) / 5.0;
        let row = if with_history >= MIN_KEY_ROW_HEIGHT {
            with_history
        } else {
            display_only.min(MIN_KEY_ROW_HEIGHT).max(MIN_SPLIT_KEY_ROW_HEIGHT)
        };
        google_row.min(row)
    } else {
        google_row
    };

    // Tastenfeld: im Hochformat immer gleich hoch, aufgeklappt teilen sich acht Reihen den Platz (wie Google)
    let portrait_height = (5.0 * row_height + 4.0 * KEY_GAP).min(height - expand_row_height(height) - KEYPAD_HEADROOM).max(0.0);
    let five_rows = (portrait_height - 4.0 * KEY_GAP) / 5.0;
    let eight_rows = (portrait_height - 7.0 * KEY_GAP) / 8.0;
    let compact_row = ((0.63 * height - 3.0 * KEY_GAP) / 4.0).min(56.0).max(28.0);
    let keypad_height = match mode {
        LANDSCAPE => (height * 0.62).min(5.0 * MAX_LANDSCAPE_ROW_HEIGHT + 4.0 * KEY_GAP),
        COMPACT => 4.0 * compact_row + 3.0 * KEY_GAP,
        _ => portrait_height,
    };

    // Karte mit Verlauf und Anzeige über dem Tastenblock
    let keys_height = expand + keypad_height + EDGE_PADDING;
    let card_top = if mode == COMPACT { CARD_GAP } else { TOP_BAR_HEIGHT };
    let closed_card_height = (height - keys_height - CARD_GAP - card_top).max(0.0);
    let roomy = closed_card_height >= MIN_DISPLAY_HEIGHT + HANDLE_HEIGHT + MIN_HISTORY_HEIGHT / 2.0;
    let display_room = if roomy {
        (closed_card_height - HANDLE_HEIGHT - MIN_HISTORY_HEIGHT).min(MAX_DISPLAY_HEIGHT).max(MIN_DISPLAY_HEIGHT)
    } else {
        closed_card_height
    };

    Page {
        mode,
        row_height,
        window_height: height,
        content_width,
        expand_row_height: expand,
        keypad_height,
        five_rows,
        eight_rows,
        compact_row,
        can_scientific: (eight_rows >= MIN_SCIENTIFIC_ROW) as u32,
        keys_height,
        card_top,
        closed_card_height,
        roomy: roomy as u32,
        handle_size: if roomy { HANDLE_HEIGHT } else { 0.0 },
        display_room,
    }
}

/// Feste Maße für die Oberfläche: 0 Tastenabstand · 1 Rand · 2 Kartenrand · 3 Kartenecken · 4 Kartenabstand ·
/// 5 Griff · 6 Kopfzeile · 7–9 PC-Fenster (Breite, Höhe, kleinste Höhe)
pub fn constant(index: u32) -> f64 {
    match index {
        0 => KEY_GAP,
        1 => EDGE_PADDING,
        2 => CARD_MARGIN,
        3 => CARD_RADIUS,
        4 => CARD_GAP,
        5 => HANDLE_HEIGHT,
        6 => TOP_BAR_HEIGHT,
        7 => DESKTOP_WINDOW_WIDTH,
        8 => DESKTOP_WINDOW_HEIGHT,
        9 => DESKTOP_MIN_WINDOW_HEIGHT,
        _ => 0.0,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rechner_page_layout(width: f64, height: f64, out: *mut Page) {
    if let Some(out) = unsafe { out.as_mut() } {
        *out = page(width, height);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rechner_layout_constant(index: u32) -> f64 {
    constant(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handy_hochformat() {
        let p = page(412.0, 892.0);
        assert_eq!(p.mode, PORTRAIT);
        assert_eq!(p.content_width, 412.0);
        assert!(p.roomy == 1 && p.handle_size == HANDLE_HEIGHT);
        assert_eq!(p.can_scientific, 1);
        // Karte und Tasten füllen die Höhe
        assert!((p.card_top + p.closed_card_height + CARD_GAP + p.keys_height - 892.0).abs() < 1e-9);
    }

    #[test]
    fn splitscreen_und_kompakt() {
        let split = page(412.0, 420.0);
        assert_eq!(split.mode, PORTRAIT);
        assert_eq!(split.roomy, 0);
        assert!(split.row_height >= MIN_SPLIT_KEY_ROW_HEIGHT);
        assert_eq!(page(412.0, 300.0).mode, COMPACT);
        assert_eq!(page(1200.0, 700.0).mode, LANDSCAPE);
    }

    #[test]
    fn grosse_fenster_begrenzt() {
        let p = page(1920.0, 1080.0);
        assert_eq!(p.content_width, MAX_LANDSCAPE_WIDTH);
        assert!(page(560.0, 2000.0).row_height <= MAX_ROW_HEIGHT);
    }
}
