//! The clinic's public night service rewards two qualifying cases per shift.
//! Checkpoints store committed results only. Previewing a bill is side-effect free.
use crate::{career::Career, game::Game};

pub const GRANT: i32 = 80;
pub const EXPRESS: usize = 0;
pub const COURIER: usize = 1;
pub const PRECISION: usize = 2;
pub const SCAN_FEE: i32 = 24;
pub const DELIVERY: i32 = 18;
pub const PROJECTS: [(&str, i32, i32, &str); 3] = [
    (
        "Eillabor",
        1,
        150,
        "Befund sofort für 24 $ Aufpreis. Keine Messung nötig.",
    ),
    (
        "Botendienst",
        2,
        240,
        "Station für 18 $ erledigen lassen. Keine Prämie.",
    ),
    (
        "Meisterprüfung",
        4,
        380,
        "Engere Ziele. +65 $ bei 90% Stabilität in 45 Sekunden.",
    ),
];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub stars: i32,
    pub hits: i32,
    pub installed: i32,
    pub extra: i32,
    pub history: [i32; 6],
}
impl Progress {
    pub fn fields(&self) -> [i32; 10] {
        let mut a = [0; 10];
        a[..4].copy_from_slice(&[self.stars, self.hits, self.installed, self.extra]);
        a[4..].copy_from_slice(&self.history);
        a
    }
    pub fn parse(words: &mut std::str::SplitWhitespace<'_>) -> Option<Self> {
        let mut v = [0; 10];
        for n in &mut v {
            *n = words.next()?.parse::<i32>().ok()?;
        }
        if !(0..=1_000_000).contains(&v[0])
            || !(0..=2).contains(&v[1])
            || !(0..=7).contains(&v[2])
            || !(0..=10000).contains(&v[3])
            || v[3] % 100 != 0
            || v[4..].iter().any(|n| n.unsigned_abs() > 100_000_000)
        {
            return None;
        }
        Some(Self {
            stars: v[0],
            hits: v[1],
            installed: v[2],
            extra: v[3],
            history: v[4..].try_into().ok()?,
        })
    }
    pub fn has(&self, i: usize) -> bool {
        self.installed & (1 << i) != 0
    }
    pub fn grant(&self) -> i32 {
        if self.hits == 2 { GRANT } else { 0 }
    }
    pub fn advance(&mut self, net: i32) {
        self.history.rotate_left(1);
        self.history[5] = net;
        self.hits = 0;
        self.extra = 0;
    }
}
impl Career {
    pub fn objective(&self) -> (&'static str, &'static str) {
        match (self.day - 1) % 5 {
            0 => ("Wohlbefinden", "90% Zufriedenheit erreichen"),
            1 => ("Eigenleistung", "Station selbst abschließen"),
            2 => ("Präzision", "Korrekt und 100% stabil"),
            3 => ("Vertrauen", "Korrekt und regulär abrechnen"),
            _ => ("Zusatzleistung", "Fallprämie verdienen"),
        }
    }
    pub fn next_project(&self) -> String {
        for (i, &(name, stars, price, _)) in PROJECTS.iter().enumerate() {
            if self.progress.has(i) {
                continue;
            }
            if self.progress.stars < stars {
                let n = stars - self.progress.stars;
                return format!(
                    "{name}    /    Noch {n} {} bis zur Freigabe. Sterne bleiben erhalten.",
                    if n == 1 { "Nachtziel" } else { "Nachtziele" }
                );
            }
            if self.cash < price {
                return format!(
                    "{name} freigeschaltet. Noch {} $ bis zum Kauf.",
                    price - self.cash
                );
            }
            return format!("{name} für {price} $ verfügbar. Im Büro auf Projekte klicken.");
        }
        "Alle Projekte aktiv. Den Bauplan findest du in der Kasse.".into()
    }
    pub fn can_install(&self, i: usize) -> bool {
        let (_, stars, price, _) = PROJECTS[i];
        self.progress.stars >= stars && self.cash >= price && !self.progress.has(i)
    }
    pub fn repayment(&self) -> i32 {
        if !self.day_complete() || self.lost() {
            return 0;
        }
        self.story
            .as_ref()
            .map_or(0, |s| s.debt.min(500).min(self.cash / 100 * 100))
    }
    pub fn net(&self) -> i32 {
        self.receipts
            - self.expenses
            - self.bills()
            - self.fines
            - self.progress.extra
            - self.story.as_ref().map_or(0, |s| s.installment)
    }
}
impl Game {
    pub fn qualified(&self, option: usize) -> bool {
        if self.training() || self.failed || self.shadow || self.c.progress.hits >= 2 {
            return false;
        }
        match (self.c.day - 1) % 5 {
            0 => self.satisfaction() >= 90,
            1 => self.c.paid & 2 != 0,
            2 => !self.wrong && self.hp == 100,
            3 => self.clean() && option == 1,
            _ => self.bonus() > 0,
        }
    }
    pub fn exam_won(&self) -> bool {
        self.exam && !self.failed && !self.wrong && self.seconds <= 45. && self.hp >= 90
    }
    pub fn express_cost(&self) -> i32 {
        SCAN_FEE
            + if self.is_film(self.c.cases) {
                self.xray_cost()
            } else {
                self.scan_cost()
            }
    }
}
