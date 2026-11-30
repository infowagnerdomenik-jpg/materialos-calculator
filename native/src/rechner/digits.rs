//! Endlose Stellen im Hintergrund (Vorschau und Ergebnis nach „=“): wann welche Stellen nachgerechnet
//! werden, wie viele, und ob ein fertiges Ergebnis noch gilt. Die Qt-Seite holt sich die Aufträge, rechnet
//! sie in einem Hintergrund-Thread (`display::endless_digits`) und meldet das Ergebnis zurück.

use std::collections::VecDeque;

use super::calculator::{Calculator, changed};

/// Nachkommastellen für die Vorschau und für ein Ergebnis nach „=“ (beim Wischen werden es mehr).
pub const PREVIEW_DIGITS: usize = 80;
pub const RESULT_DIGITS: usize = 200;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Result = 0,
    Preview = 1,
}

impl Kind {
    pub fn from(i: u32) -> Kind {
        if i == 0 { Kind::Result } else { Kind::Preview }
    }
}

/// Auftrag: Stellen von `expression` (Grad: `degrees`) bis `count` Nachkommastellen.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub kind: Kind,
    pub generation: u64,
    pub expression: String,
    pub degrees: bool,
    pub count: usize,
}

/// Fertige Stellen: `minus|ganz|nachkomma` (wie `rechner_endless_digits`).
#[derive(Default)]
struct Slot {
    generation: u64,
    loading: bool,
    digits: Option<String>,
}

impl Slot {
    fn fraction_len(&self) -> usize {
        self.digits.as_deref().and_then(|d| d.rsplit('|').next()).map_or(0, |f| f.chars().count())
    }
}

#[derive(Default)]
pub struct Digits {
    result: Slot,
    preview: Slot,
    preview_for: String,
    jobs: VecDeque<Job>,
}

impl Digits {
    fn slot(&mut self, kind: Kind) -> &mut Slot {
        match kind {
            Kind::Result => &mut self.result,
            Kind::Preview => &mut self.preview,
        }
    }

    /// Fertige Stellen (`minus|ganz|nachkomma`), falls es welche gibt.
    pub fn get(&self, kind: Kind) -> Option<&str> {
        match kind {
            Kind::Result => self.result.digits.as_deref(),
            Kind::Preview => self.preview.digits.as_deref(),
        }
    }

    /// Nach einer Aktion (`flags` aus `changed`): neue Aufträge anlegen, veraltete Stellen verwerfen.
    pub fn after_action(&mut self, flags: u32, calc: &Calculator) {
        if flags & changed::RESULT != 0 {
            let slot = &mut self.result;
            slot.generation += 1;
            slot.digits = None;
            slot.loading = true;
            let job = Job {
                kind: Kind::Result,
                generation: slot.generation,
                expression: calc.last_expression().to_string(),
                degrees: calc.last_degrees(),
                count: RESULT_DIGITS,
            };
            self.jobs.push_back(job);
        }
        if flags & (changed::STATE | changed::HISTORY) != 0 {
            let expression = calc.expression();
            let key = format!("{expression}|{}|{}", calc.degrees(), calc.shows_result());
            if key == self.preview_for {
                return;
            }
            self.preview_for = key;
            let slot = &mut self.preview;
            slot.generation += 1;
            slot.digits = None;
            slot.loading = false;
            if !expression.is_empty() && !calc.shows_result() {
                let job = Job {
                    kind: Kind::Preview,
                    generation: slot.generation,
                    expression: expression.to_string(),
                    degrees: calc.degrees(),
                    count: PREVIEW_DIGITS,
                };
                self.jobs.push_back(job);
            }
        }
    }

    /// Beim Wischen: mindestens `count` Nachkommastellen (wenigstens doppelt so viele wie bisher).
    pub fn request_more(&mut self, kind: Kind, count: usize, calc: &Calculator) {
        let slot = self.slot(kind);
        let have = slot.fraction_len();
        if slot.loading || slot.digits.is_none() || have >= count {
            return;
        }
        slot.loading = true;
        let generation = slot.generation;
        let (expression, degrees) = match kind {
            Kind::Result => (calc.last_expression().to_string(), calc.last_degrees()),
            Kind::Preview => (calc.expression().to_string(), calc.degrees()),
        };
        self.jobs.push_back(Job { kind, generation, expression, degrees, count: count.max(have * 2) });
    }

    /// Nächster offener Auftrag (bleibt liegen bis `pop_job`).
    pub fn peek_job(&self) -> Option<&Job> {
        self.jobs.front()
    }

    pub fn pop_job(&mut self) {
        self.jobs.pop_front();
    }

    /// Ergebnis eines Auftrags (`None`: nichts Endloses); true, wenn sich die Anzeige ändert.
    pub fn done(&mut self, kind: Kind, generation: u64, digits: Option<String>) -> bool {
        let slot = self.slot(kind);
        if generation != slot.generation {
            return false;
        }
        slot.loading = false;
        match digits {
            Some(d) => {
                slot.digits = Some(d);
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calc() -> Calculator {
        Calculator::new(None)
    }

    #[test]
    fn auftraege_und_veraltete_ergebnisse() {
        let mut c = calc();
        let mut d = Digits::default();
        let flags = c.type_token("π", false);
        d.after_action(flags, &c);
        let job = d.peek_job().cloned().unwrap();
        assert_eq!((job.kind, job.count, job.expression.as_str()), (Kind::Preview, PREVIEW_DIGITS, "π"));
        d.pop_job();
        // neue Eingabe, bevor das Ergebnis da ist: altes Ergebnis wird verworfen
        let flags = c.type_token("2", false);
        d.after_action(flags, &c);
        assert!(!d.done(Kind::Preview, job.generation, Some("|3|14".into())));
        let job2 = d.peek_job().cloned().unwrap();
        d.pop_job();
        assert!(d.done(Kind::Preview, job2.generation, Some("|6|28".into())));
        assert_eq!(d.get(Kind::Preview), Some("|6|28"));
        // mehr Stellen: mindestens doppelt so viele wie bisher
        d.request_more(Kind::Preview, 3, &c);
        assert_eq!(d.peek_job().unwrap().count, 4);
        // gleicher Zustand: kein neuer Auftrag
        d.pop_job();
        d.after_action(changed::STATE, &c);
        assert!(d.peek_job().is_none());
    }

    #[test]
    fn ergebnis_nach_gleich() {
        let mut c = calc();
        let mut d = Digits::default();
        c.type_token("π", false);
        let flags = c.equals();
        d.after_action(flags, &c);
        let jobs: Vec<Kind> = std::iter::from_fn(|| {
            let k = d.peek_job().map(|j| j.kind);
            d.pop_job();
            k
        })
        .collect();
        assert!(jobs.contains(&Kind::Result));
    }
}
