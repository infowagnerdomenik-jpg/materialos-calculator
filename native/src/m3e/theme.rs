//! Farbrollen der App zusammensetzen (wie m3e): Schema aus der Quellfarbe (m3e-core), fertige Systemrollen
//! (Android 14+) mit Vorrang, Extra dunkel (AMOLED) und die Komponenten-Rollen; dazu die Kontrastprüfung.

use m3e_core::color;

/// Mischt zwei Farben (0xAARRGGBB) kanalweise; `t` 0 … 1.
pub fn lerp(a: u32, b: u32, t: f64) -> u32 {
    let k = t.clamp(0.0, 1.0);
    let mix = |shift: u32| {
        let (x, y) = (f64::from((a >> shift) & 0xFF), f64::from((b >> shift) & 0xFF));
        ((x + (y - x) * k).round() as u32) << shift
    };
    mix(24) | mix(16) | mix(8) | mix(0)
}

fn luminance(c: u32) -> f64 {
    let channel = |shift: u32| {
        let v = f64::from((c >> shift) & 0xFF) / 255.0;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// Kontrastverhältnis (WCAG) zweier Farben.
pub fn contrast_ratio(a: u32, b: u32) -> f64 {
    let (la, lb) = (luminance(a) + 0.05, luminance(b) + 0.05);
    if la > lb { la / lb } else { lb / la }
}

/// `preferred`, wenn es auf `background` gut lesbar ist (≥ 4,5), sonst fast Schwarz oder Weiß.
pub fn ensure_contrast(background: u32, preferred: u32) -> u32 {
    if contrast_ratio(background, preferred) >= 4.5 {
        return preferred;
    }
    let (dark, light) = (0xFF14_1218, 0xFFFF_FFFF);
    if contrast_ratio(background, dark) >= contrast_ratio(background, light) { dark } else { light }
}

/// Alle Farbrollen der App.
///
/// `system`: fertige Rollen des Systems (nur bei Systemfarben und Kontrast 0 – sonst leer übergeben).
pub fn compose(seed: u32, dark: bool, contrast: f64, amoled: bool, system: &[(String, u32)]) -> Vec<(String, u32)> {
    let mut roles = color::roles(&color::scheme(seed, 0, dark, contrast));
    let set = |roles: &mut Vec<(String, u32)>, name: &str, value: u32| match roles.iter_mut().find(|(n, _)| n == name) {
        Some(entry) => entry.1 = value,
        None => roles.push((name.to_string(), value)),
    };
    for (name, value) in system {
        set(&mut roles, name, *value);
    }
    let get = |roles: &Vec<(String, u32)>, name: &str| roles.iter().find(|(n, _)| n == name).map(|(_, v)| *v);
    // Extra dunkel (AMOLED): Hintergrund und tiefste Flächen schwarz, Container eine Stufe dunkler
    if amoled && dark {
        const BLACK: u32 = 0xFF00_0000;
        for name in ["surface", "background", "surface-dim", "surface-container-lowest"] {
            set(&mut roles, name, BLACK);
        }
        for (name, f) in [("surface-container-low", 0.55), ("surface-container", 0.7), ("surface-container-high", 0.8), ("surface-container-highest", 0.85)] {
            if let Some(v) = get(&roles, name) {
                set(&mut roles, name, lerp(BLACK, v, f));
            }
        }
    }
    // Komponenten-Rollen (hell / dunkel) wie m3e
    let pick = |roles: &Vec<(String, u32)>, light: &str, dark_role: &str| get(roles, if dark { dark_role } else { light }).unwrap_or(0);
    let components = [
        ("app-background", pick(&roles, "surface-container", "surface")),
        ("list-container", pick(&roles, "surface-bright", "surface-container")),
        ("list-selected", pick(&roles, "secondary-container", "secondary-container")),
        ("on-list-selected", pick(&roles, "on-secondary-container", "on-secondary-container")),
        ("search-container", pick(&roles, "surface-bright", "surface-container-high")),
        ("surface-behind", pick(&roles, "surface-container", "surface")),
    ];
    for (name, value) in components {
        set(&mut roles, name, value);
    }
    roles
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(roles: &[(String, u32)], name: &str) -> u32 {
        roles.iter().find(|(n, _)| n == name).unwrap().1
    }

    #[test]
    fn amoled_schwarz_und_systemrollen_vorrang() {
        let r = compose(0xFF0B57D0, true, 0.0, true, &[("primary".into(), 0xFF112233)]);
        assert_eq!(role(&r, "surface"), 0xFF00_0000);
        assert_eq!(role(&r, "app-background"), 0xFF00_0000);
        assert_eq!(role(&r, "primary"), 0xFF112233);
        let light = compose(0xFF0B57D0, false, 0.0, true, &[]);
        assert_ne!(role(&light, "surface"), 0xFF00_0000); // AMOLED nur im Dunkeln
        assert_eq!(role(&light, "app-background"), role(&light, "surface-container"));
    }

    #[test]
    fn kontrast() {
        assert!((contrast_ratio(0xFF000000, 0xFFFFFFFF) - 21.0).abs() < 0.01);
        assert_eq!(ensure_contrast(0xFFFFFFFF, 0xFFFFFF00), 0xFF14_1218);
        assert_eq!(ensure_contrast(0xFF000000, 0xFF101010), 0xFFFF_FFFF);
        assert_eq!(lerp(0xFF000000, 0xFFFFFFFF, 0.5), 0xFF808080);
    }
}

/// Dunkel? `brightness` 0 automatisch (wie das System) · 1 hell · 2 dunkel.
pub fn effective_dark(brightness: u8, platform_dark: bool) -> bool {
    match brightness {
        1 => false,
        2 => true,
        _ => platform_dark,
    }
}

/// Deckkraft einer Farbe (0xAARRGGBB) mit `a` (0 … 1) multiplizieren.
pub fn with_alpha(argb: u32, a: f64) -> u32 {
    let alpha = (f64::from(argb >> 24) * a.clamp(0.0, 1.0)).round() as u32;
    (alpha.min(255) << 24) | (argb & 0x00FF_FFFF)
}

/// Windows-Akzentfarbe (Registry, 0xAABBGGRR) → 0xFFRRGGBB.
pub fn accent_from_abgr(abgr: u32) -> u32 {
    0xFF00_0000 | ((abgr & 0xFF) << 16) | (abgr & 0xFF00) | ((abgr >> 16) & 0xFF)
}

/// Akzentfarbe des Desktop-Portals (r, g, b je 0 … 1) → 0xFFRRGGBB; außerhalb = keine gesetzt.
pub fn accent_from_unit_rgb(r: f64, g: f64, b: f64) -> Option<u32> {
    if [r, g, b].iter().any(|x| !(0.0..=1.0).contains(x)) {
        return None;
    }
    let c = |x: f64| (x * 255.0).round() as u32;
    Some(0xFF00_0000 | (c(r) << 16) | (c(g) << 8) | c(b))
}

/// Vorschau für Tag und Nacht aus derselben Rolle beider Schemata: Tag ist immer die hellere Farbe.
/// (Graue Systemschemata von Android haben ihren Primärcontainer hell bei Nacht und dunkel bei Tag.)
pub fn brightness_previews(light: u32, dark: u32) -> (u32, u32) {
    if luminance(light) >= luminance(dark) { (light, dark) } else { (dark, light) }
}

/// `night` 0 = Vorschau für Tag, 1 = für Nacht.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_brightness_preview(light: u32, dark: u32, night: u32) -> u32 {
    let (day, n) = brightness_previews(light, dark);
    if night != 0 { n } else { day }
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_theme_dark(brightness: u32, platform_dark: u32) -> u32 {
    effective_dark(brightness.min(255) as u8, platform_dark != 0) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_color_lerp(a: u32, b: u32, t: f64) -> u32 {
    lerp(a, b, t)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_color_alpha(argb: u32, a: f64) -> u32 {
    with_alpha(argb, a)
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_accent_from_abgr(abgr: u32) -> u32 {
    accent_from_abgr(abgr)
}

/// 0 = keine Akzentfarbe gesetzt.
#[unsafe(no_mangle)]
pub extern "C" fn m3e_accent_from_unit_rgb(r: f64, g: f64, b: f64) -> u32 {
    accent_from_unit_rgb(r, g, b).unwrap_or(0)
}

#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn farbhilfen() {
        assert!(effective_dark(0, true));
        assert!(!effective_dark(1, true));
        assert!(effective_dark(2, false));
        assert_eq!(with_alpha(0xFF11_2233, 0.5), 0x8011_2233);
        assert_eq!(accent_from_abgr(0x00CC_8800), 0xFF00_88CC);
        assert_eq!(accent_from_unit_rgb(1.0, 0.0, 0.5), Some(0xFFFF_0080));
        assert_eq!(accent_from_unit_rgb(-1.0, 0.0, 0.0), None);
        // grau: dunkler Container bei Tag, heller bei Nacht → vertauscht
        assert_eq!(brightness_previews(0xFF3B_3B3B, 0xFFD4_D4D4), (0xFFD4_D4D4, 0xFF3B_3B3B));
        assert_eq!(brightness_previews(0xFFDA_E2FF, 0xFF34_4573), (0xFFDA_E2FF, 0xFF34_4573));
    }
}
