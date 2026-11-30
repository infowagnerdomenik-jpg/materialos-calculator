//! Bewegung und Gesten: Fingertempo beim Loslassen und das dreistufige Zieh-Blatt (zu / angedeutet /
//! ganz offen, Vorbild Google-Rechner-Verlauf). Die Qt-Seite liefert nur Zeit, Positionen und die Feder
//! (Bildtakt); entschieden wird hier.

use std::collections::VecDeque;

// ── Fingertempo ──

/// Nur so junge Punkte zählen (ms), und eine Pause länger als diese gilt als Stillstand (ms).
const HORIZON_MS: f64 = 100.0;
const STOP_GAP_MS: f64 = 40.0;
const MAX_SAMPLES: usize = 20;
/// Ab diesem Betrag (px/s) gilt Qts eigenes Tempo.
const QT_VELOCITY_MIN: f64 = 1.0;

/// Fingertempo über die letzten 100 ms (Gerade durch die Punkte, kleinste Quadrate), wie Flutters
/// VelocityTracker. Zeit in Millisekunden, Position in Pixeln (eine Achse).
#[derive(Default)]
pub struct Velocity {
    samples: VecDeque<(f64, f64)>,
}

impl Velocity {
    pub fn reset(&mut self, time: f64, position: f64) {
        self.samples.clear();
        self.add(time, position);
    }

    pub fn add(&mut self, time: f64, position: f64) {
        self.samples.push_back((time, position));
        if self.samples.len() > MAX_SAMPLES {
            self.samples.pop_front();
        }
    }

    /// Tempo in px/s zum Zeitpunkt `now`; 0, wenn der Finger vor dem Loslassen stand.
    pub fn velocity(&self, now: f64) -> f64 {
        let Some(&(newest, _)) = self.samples.back() else { return 0.0 };
        if self.samples.len() < 2 || now - newest > STOP_GAP_MS {
            return 0.0;
        }
        let (mut n, mut st, mut sp, mut stt, mut stp) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let mut previous = newest;
        for &(time, position) in self.samples.iter().rev() {
            if newest - time > HORIZON_MS || previous - time > STOP_GAP_MS {
                break;
            }
            previous = time;
            let t = (time - newest) / 1000.0;
            n += 1.0;
            st += t;
            sp += position;
            stt += t * t;
            stp += t * position;
        }
        let denominator = n * stt - st * st;
        if n < 2.0 || denominator <= 1e-12 { 0.0 } else { (n * stp - st * sp) / denominator }
    }

    /// Qts Tempo (aus den Zeitstempeln der Ereignisse), wenn es eins gibt, sonst die eigene Messung.
    pub fn best(&self, qt_velocity: f64, now: f64) -> f64 {
        if qt_velocity.abs() > QT_VELOCITY_MIN { qt_velocity } else { self.velocity(now) }
    }
}

// ── Zieh-Blatt ──

/// Ab diesem Tempo (px/s) entscheidet die Wischrichtung statt der Nähe zur Stufe.
const FLING_VELOCITY: f64 = 400.0;
/// Reste unter 0,5 % gelten als exakt 0 bzw. 1.
const SETTLE_EPSILON: f64 = 0.005;
/// Mindest- und Höchstanteil der angedeuteten Stufe am Ziehweg.
const MIN_PEEK_SHARE: f64 = 0.10;
const MAX_PEEK_SHARE: f64 = 0.60;
const TOLERANCE: f64 = 0.001;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stage {
    Closed = 0,
    Peek = 1,
    Open = 2,
}

impl Stage {
    fn from(i: i32) -> Stage {
        match i.clamp(0, 2) {
            0 => Stage::Closed,
            1 => Stage::Peek,
            _ => Stage::Open,
        }
    }
}

/// Ergebnis des Loslassens: Feder von `from` mit `velocity` (Anteil/s) zu `target`.
#[repr(C)]
#[derive(Default, Debug)]
pub struct Release {
    pub from: f64,
    pub target: f64,
    pub velocity: f64,
    /// 1, wenn eine Haptik fällig ist.
    pub haptic: u32,
    /// 1, wenn sich die Stufe geändert hat.
    pub stage_changed: u32,
}

pub struct Sheet {
    pub stage: Stage,
    pub travel: f64,
    pub peek_height: f64,
    pub peek_enabled: bool,
    pub dragging: bool,
    drag_start: f64,
    drag: f64,
    drag_min: f64,
    drag_max: f64,
    at_stop: bool,
}

impl Default for Sheet {
    fn default() -> Self {
        Sheet {
            stage: Stage::Closed,
            travel: 1.0,
            peek_height: 140.0,
            peek_enabled: true,
            dragging: false,
            drag_start: 0.0,
            drag: 0.0,
            drag_min: 0.0,
            drag_max: 1.0,
            at_stop: false,
        }
    }
}

impl Sheet {
    pub fn peek_share(&self) -> f64 {
        if self.travel > 0.0 { (self.peek_height / self.travel).clamp(MIN_PEEK_SHARE, MAX_PEEK_SHARE) } else { 0.25 }
    }

    pub fn stage_value(&self, stage: Stage) -> f64 {
        match stage {
            Stage::Closed => 0.0,
            Stage::Peek => self.peek_share(),
            Stage::Open => 1.0,
        }
    }

    /// Fortschritt 0 … 1: beim Ziehen der Finger, sonst der Stand der Feder.
    pub fn progress(&self, spring_value: f64) -> f64 {
        let raw = (if self.dragging { self.drag } else { spring_value }).clamp(0.0, 1.0);
        if raw < SETTLE_EPSILON {
            0.0
        } else if raw > 1.0 - SETTLE_EPSILON {
            1.0
        } else {
            raw
        }
    }

    /// Neuer Ziehweg; liefert das neue Federziel, wenn die angedeutete Stufe gerade steht.
    pub fn set_travel(&mut self, travel: f64) -> Option<f64> {
        if travel <= 0.0 || travel == self.travel {
            return None;
        }
        self.travel = travel;
        (!self.dragging && self.stage == Stage::Peek).then(|| self.stage_value(Stage::Peek))
    }

    /// Nächste Stufe in Richtung −1/+1 (überspringt die angedeutete, wenn sie aus ist).
    fn neighbour(&self, direction: i32) -> Stage {
        let mut i = (self.stage as i32 + direction).clamp(0, 2);
        if !self.peek_enabled && Stage::from(i) == Stage::Peek {
            i = (i + direction).clamp(0, 2);
        }
        Stage::from(i)
    }

    /// Stufe setzen; liefert (Stufe geändert?, Federziel).
    pub fn set_stage(&mut self, stage: Stage) -> (bool, f64) {
        let stage = if !self.peek_enabled && stage == Stage::Peek { Stage::Open } else { stage };
        let changed = stage != self.stage;
        self.stage = stage;
        (changed, self.stage_value(stage))
    }

    pub fn start_drag(&mut self, shown: f64) {
        self.drag_start = shown;
        self.drag = shown;
        self.drag_min = self.stage_value(self.neighbour(-1)).min(shown);
        self.drag_max = self.stage_value(self.neighbour(1)).max(shown);
        self.at_stop = false;
        self.dragging = true;
    }

    /// Finger um `translation` px seit dem Start verschoben; true, wenn er gerade am Anschlag ankommt (Haptik).
    pub fn drag_to(&mut self, translation: f64) -> bool {
        if !self.dragging || self.travel <= 0.0 {
            return false;
        }
        let raw = self.drag_start + translation / self.travel;
        let current = self.stage_value(self.stage);
        let at_stop = (raw <= self.drag_min && self.drag_min < current) || (raw >= self.drag_max && self.drag_max > current);
        let haptic = at_stop && !self.at_stop;
        self.at_stop = at_stop;
        self.drag = raw.clamp(self.drag_min, self.drag_max);
        haptic
    }

    /// Losgelassen mit `velocity` px/s (nach unten positiv).
    pub fn end_drag(&mut self, velocity: f64) -> Option<Release> {
        if !self.dragging {
            return None;
        }
        let v = self.drag;
        let target = self.target_stage(v, velocity);
        let haptic = target != self.stage && !self.at_stop;
        let changed = target != self.stage;
        self.dragging = false;
        self.at_stop = false;
        self.stage = target;
        Some(Release {
            from: v,
            target: self.stage_value(target),
            velocity: if self.travel > 0.0 { velocity / self.travel } else { 0.0 },
            haptic: haptic as u32,
            stage_changed: changed as u32,
        })
    }

    fn target_stage(&self, v: f64, velocity: f64) -> Stage {
        let mut stages = vec![self.neighbour(-1), self.stage, self.neighbour(1)];
        stages.sort();
        stages.dedup();
        let value = |s: Stage| self.stage_value(s);
        let last = stages.len() - 1;
        if velocity > FLING_VELOCITY {
            let i = stages.iter().position(|&s| value(s) >= v - TOLERANCE).unwrap_or(last);
            return if value(stages[i]) <= v + TOLERANCE && i != last && !self.at_stop { stages[i + 1] } else { stages[i] };
        }
        if velocity < -FLING_VELOCITY {
            let i = stages.iter().rposition(|&s| value(s) <= v + TOLERANCE).unwrap_or(0);
            return if value(stages[i]) >= v - TOLERANCE && i != 0 && !self.at_stop { stages[i - 1] } else { stages[i] };
        }
        *stages
            .iter()
            .min_by(|a, b| (value(**a) - v).abs().total_cmp(&(value(**b) - v).abs()))
            .unwrap_or(&self.stage)
    }
}

// ── C-Schnittstelle ──

#[unsafe(no_mangle)]
pub extern "C" fn m3e_velocity_new() -> *mut Velocity {
    Box::into_raw(Box::default())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_velocity_free(v: *mut Velocity) {
    if !v.is_null() {
        drop(unsafe { Box::from_raw(v) });
    }
}

/// `reset` 1 = neue Geste ab hier, 0 = Punkt anhängen.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_velocity_add(v: *mut Velocity, time: f64, position: f64, reset: u32) {
    if let Some(v) = unsafe { v.as_mut() } {
        if reset != 0 { v.reset(time, position) } else { v.add(time, position) }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_velocity_best(v: *const Velocity, qt_velocity: f64, now: f64) -> f64 {
    unsafe { v.as_ref() }.map_or(0.0, |v| v.best(qt_velocity, now))
}

#[unsafe(no_mangle)]
pub extern "C" fn m3e_sheet_new() -> *mut Sheet {
    Box::into_raw(Box::default())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_free(s: *mut Sheet) {
    if !s.is_null() {
        drop(unsafe { Box::from_raw(s) });
    }
}

/// Zahl lesen: 0 Stufe · 1 zieht? · 2 Ziehweg · 3 Höhe der angedeuteten Stufe · 4 ihr Anteil · 5 angedeutete Stufe an?
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_get(s: *const Sheet, field: u32) -> f64 {
    let Some(s) = (unsafe { s.as_ref() }) else { return 0.0 };
    match field {
        0 => s.stage as i32 as f64,
        1 => s.dragging as u32 as f64,
        2 => s.travel,
        3 => s.peek_height,
        4 => s.peek_share(),
        5 => s.peek_enabled as u32 as f64,
        _ => 0.0,
    }
}

/// Höhe der angedeuteten Stufe (px) und ob es sie gibt.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_set_peek(s: *mut Sheet, height: f64, enabled: u32) {
    if let Some(s) = unsafe { s.as_mut() } {
        s.peek_height = height;
        s.peek_enabled = enabled != 0;
    }
}

/// Neuer Ziehweg; neues Federziel oder NaN (keins).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_set_travel(s: *mut Sheet, travel: f64) -> f64 {
    unsafe { s.as_mut() }.and_then(|s| s.set_travel(travel)).unwrap_or(f64::NAN)
}

/// Stufe setzen: schreibt das Federziel nach `target`; 1, wenn sich die Stufe geändert hat.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_set_stage(s: *mut Sheet, stage: i32, target: *mut f64) -> u32 {
    let Some(s) = (unsafe { s.as_mut() }) else { return 0 };
    let (changed, value) = s.set_stage(Stage::from(stage));
    if let Some(t) = unsafe { target.as_mut() } {
        *t = value;
    }
    changed as u32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_progress(s: *const Sheet, spring_value: f64) -> f64 {
    unsafe { s.as_ref() }.map_or(0.0, |s| s.progress(spring_value))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_start_drag(s: *mut Sheet, spring_value: f64) {
    if let Some(s) = unsafe { s.as_mut() } {
        let shown = s.progress(spring_value);
        s.start_drag(shown);
    }
}

/// Finger verschoben; 1, wenn eine Haptik fällig ist (Anschlag erreicht).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_drag_to(s: *mut Sheet, translation: f64) -> u32 {
    unsafe { s.as_mut() }.is_some_and(|s| s.drag_to(translation)) as u32
}

/// Losgelassen; 1 und `out` gefüllt, wenn gerade gezogen wurde.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn m3e_sheet_end_drag(s: *mut Sheet, velocity: f64, out: *mut Release) -> u32 {
    let Some(release) = (unsafe { s.as_mut() }).and_then(|s| s.end_drag(velocity)) else { return 0 };
    if let Some(o) = unsafe { out.as_mut() } {
        *o = release;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tempo_aus_gleichmaessiger_bewegung() {
        let mut v = Velocity::default();
        v.reset(0.0, 0.0);
        for i in 1..=6 {
            v.add(i as f64 * 10.0, i as f64 * 10.0); // 10 px je 10 ms = 1000 px/s
        }
        assert!((v.velocity(60.0) - 1000.0).abs() < 1.0);
        assert_eq!(v.velocity(200.0), 0.0); // Finger stand
        assert_eq!(v.best(-300.0, 60.0), -300.0); // Qts Tempo hat Vorrang
    }

    #[test]
    fn blatt_rastet_ein() {
        let mut s = Sheet { travel: 1000.0, peek_enabled: false, ..Sheet::default() };
        s.start_drag(0.0);
        assert!(s.drag_to(2000.0)); // bis zum Anschlag (ganz offen): Haptik
        let r = s.end_drag(0.0).unwrap();
        assert_eq!(s.stage, Stage::Open);
        assert_eq!(r.target, 1.0);
        assert_eq!(r.stage_changed, 1);
        // schneller Wisch nach oben schließt
        s.start_drag(1.0);
        s.drag_to(-50.0);
        s.end_drag(-900.0).unwrap();
        assert_eq!(s.stage, Stage::Closed);
        // angedeutete Stufe aus: Peek wird zu Open
        assert_eq!(s.set_stage(Stage::Peek), (true, 1.0));
    }
}
