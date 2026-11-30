//! Eigener Fensterrahmen (PC): wann das Fenster als angedockt gilt (dann eckig und ohne Schattenrand) –
//! die Qt-Seite liefert nur, was das System meldet.

/// Angedockt? `tiling`: Bitmaske des Systems (Wayland: links 1, rechts 2, oben 4, unten 8; −1 = unbekannt).
/// Ohne Meldung (Windows, X11) zählt die Lage: liegt das Fenster oben und unten oder links und rechts am
/// Rand des Arbeitsbereichs an (`window`, `area`: links, oben, rechts, unten in Pixeln).
pub fn tiled(maximized: bool, tiling: i32, window: [i32; 4], area: [i32; 4]) -> bool {
    if maximized {
        return false;
    }
    if tiling >= 0 {
        return tiling != 0;
    }
    let [l, t, r, b] = window;
    let [al, at, ar, ab] = area;
    (t <= at && b >= ab) || (l <= al && r >= ar)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_window_tiled(maximized: u32, tiling: i32, window: *const i32, area: *const i32) -> u32 {
    let read = |p: *const i32| -> [i32; 4] {
        if p.is_null() { [0; 4] } else { unsafe { [*p, *p.add(1), *p.add(2), *p.add(3)] } }
    };
    tiled(maximized != 0, tiling, read(window), read(area)) as u32
}

#[cfg(test)]
mod tests {
    use super::tiled;

    #[test]
    fn angedockt() {
        assert!(tiled(false, 1 | 4 | 8, [0; 4], [0; 4]));
        assert!(!tiled(false, 0, [0; 4], [0; 4]));
        assert!(!tiled(true, 15, [0; 4], [0; 4]));
        // Windows: linke Hälfte, volle Höhe
        assert!(tiled(false, -1, [0, 0, 959, 1039], [0, 0, 1919, 1039]));
        assert!(!tiled(false, -1, [100, 100, 600, 900], [0, 0, 1919, 1039]));
    }
}
