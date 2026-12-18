//! Campaign-only accounts. Targets follow the saved queue, not the order of UI clicks.
use crate::{
    career::Career,
    game::{Game, Page},
    shift,
};
pub const FUNDS: usize = 0;
pub const MOB: usize = 1;
pub const FACTION: [&str; 2] = ["Krankenkasse", "Mafia"];
pub const REWARD: [i32; 2] = [75, 190];
pub const RISK: [i32; 2] = [12, 23];

#[derive(Clone, Debug, PartialEq)]
pub struct Story {
    pub debt: i32,
    pub standing: [i32; 2],
    pub accepted: u8,
    pub done: u8,
    pub installment: i32,
    pub missed: bool,
    pub cover: bool,
}
impl Default for Story {
    fn default() -> Self {
        Self {
            debt: 10_000,
            standing: [50; 2],
            accepted: 0,
            done: 0,
            installment: 0,
            missed: false,
            cover: false,
        }
    }
}
impl Story {
    pub fn fields(&self) -> [i32; 8] {
        [
            self.debt,
            self.standing[0],
            self.standing[1],
            self.accepted as i32,
            self.done as i32,
            self.installment,
            self.missed as i32,
            self.cover as i32,
        ]
    }
    pub fn parse(v: &[i32]) -> Option<Self> {
        if !(0..=10_000).contains(&v[0])
            || v[0] % 100 != 0
            || !(1..=100).contains(&v[1])
            || !(1..=100).contains(&v[2])
            || !(0..=3).contains(&v[3])
            || v[4] & !v[3] != 0
            || !matches!(v[5], 0 | 100)
            || !(0..=1).contains(&v[6])
            || !(0..=1).contains(&v[7])
        {
            return None;
        }
        Some(Self {
            debt: v[0],
            standing: [v[1], v[2]],
            accepted: v[3] as u8,
            done: v[4] as u8,
            installment: v[5],
            missed: v[6] != 0,
            cover: v[7] != 0,
        })
    }
    pub fn next_night(&mut self) {
        self.accepted = 0;
        self.done = 0;
        self.installment = 0;
        self.cover = false;
    }
    pub fn close(&mut self, cash: &mut i32) {
        for (i, score) in self.standing.iter_mut().enumerate() {
            if self.accepted & (1 << i) != 0 && self.done & (1 << i) == 0 {
                *score = (*score - 5).max(1);
            }
        }
        let due = self.debt.min(100);
        if *cash < due {
            self.missed = true;
        } else {
            *cash -= due;
            self.debt -= due;
            self.installment = due;
        }
    }
    pub fn earnings(&self) -> i32 {
        (0..2)
            .filter(|i| self.done & (1 << i) != 0)
            .map(|i| REWARD[i])
            .sum()
    }
}
impl Career {
    pub fn ending(&self) -> Option<&'static str> {
        let s = self.story.as_ref()?;
        if self.heat >= 100 {
            Some("Die Polizei hat die Klinik geschlossen.")
        } else if s.missed {
            Some("Die Rate von 100 € konnte nicht bezahlt werden.")
        } else if s.standing[FUNDS] < 20 {
            Some("Die Kasse hat den Vertrag gekündigt.")
        } else if s.standing[MOB] < 20 {
            Some("Die Mafia hat dir den Schutz entzogen.")
        } else if self.rep == 0 {
            Some("Die Klinik hat ihren Ruf verloren.")
        } else if s.debt == 0 {
            Some("Die letzte Rate ist bezahlt. St. Klemm gehört dir.")
        } else {
            None
        }
    }
    pub fn target(&self, i: usize) -> i32 {
        let first = shift::draw(self.seed, self.day, 771) % 3;
        let other = (first + 1 + shift::draw(self.seed, self.day, 772) % 2) % 3;
        let id = [first, other][i];
        self.roster.iter().position(|&n| n == id).unwrap() as i32
    }
    pub fn active(&self, i: usize) -> bool {
        self.target(i) == self.cases
            && self
                .story
                .as_ref()
                .is_some_and(|s| s.accepted & (1 << i) != 0 && s.done & (1 << i) == 0)
    }
    pub fn fulfill(&mut self, i: usize) {
        if !self.active(i) {
            return;
        }
        let s = self.story.as_mut().unwrap();
        s.done |= 1 << i;
        s.standing[i] = (s.standing[i] + 15).min(100);
        self.receive(REWARD[i]);
        self.add_heat(RISK[i]);
    }
}
impl Game {
    pub fn contract(&self, i: usize) -> &'static str {
        if i == MOB {
            "Attentat mit Nulllicht"
        } else if self.is_film(self.c.target(i)) {
            "Scan fälschen"
        } else {
            "Reha bescheinigen"
        }
    }
    pub fn instruction(&self) -> Option<String> {
        use Page::*;
        let s = self.c.story.as_ref()?;
        if !matches!(
            self.page,
            Desk | Admission | Work | Diagnosis | Station | Bill | Lobby
        ) {
            return None;
        }
        let (slot, i) = (0..2)
            .map(|i| (self.c.target(i), i))
            .filter(|&(slot, i)| {
                slot >= self.c.cases && s.accepted & (1 << i) != 0 && s.done & (1 << i) == 0
            })
            .min()?;
        let name = self.name(slot);
        let step = if slot > self.c.cases {
            "Wartet noch. Aktuellen Fall abschließen."
        } else if i == MOB {
            if self.shadow {
                if self.table.as_ref().is_some_and(|b| b.completed[0]) {
                    "2/2  Zum violetten Ziel und erneut rechts halten."
                } else {
                    "1/2  Nulllicht am violetten Ring aufnehmen."
                }
            } else if matches!(self.page, Desk | Admission | Lobby) {
                "Im OP vor der Behandlung Nulllicht wählen."
            } else {
                "Reguläre Behandlung gewählt. Auftrag verfällt."
            }
        } else if self.failed {
            "Übergeben. Kein Bericht möglich."
        } else if self.page == Bill {
            "2/2  Den rot markierten Auftrag abrechnen."
        } else {
            "1/2  Behandlung abschließen. Auftrag am Beleg wählen."
        };
        Some(format!(
            "Nr. {}  /  {}  /  {}    {}",
            slot + 1,
            name,
            self.contract(i),
            step
        ))
    }
}
