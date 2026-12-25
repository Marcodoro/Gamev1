//! The first three files are the old appointments. Additional referrals
//! compete for the same three treatment slots and never extend the shift.
use crate::{
    game::{Game, PATIENT_COUNT},
    shift,
    table::Task,
};

pub const ROSTER: [usize; 6] = [0, 1, 2, 3, 4, 5];
pub const ECHO: usize = 4;
pub const TRAUMA: usize = 5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Visit {
    pub person: usize,
    previous: Task,
}

impl Visit {
    // Keep storage independent of the order of Task variants.
    const HISTORY: [Task; 5] = [
        Task::Seal,
        Task::Patch,
        Task::Press,
        Task::Inject,
        Task::Cool,
    ];
    pub fn field(self) -> usize {
        let history = Self::HISTORY
            .iter()
            .position(|&task| task == self.previous)
            .unwrap();
        1 + self.person + history * PATIENT_COUNT
    }

    pub fn parse(field: usize) -> Option<Self> {
        let n = field.checked_sub(1)?;
        Some(Self {
            person: n % PATIENT_COUNT,
            previous: *Self::HISTORY.get(n / PATIENT_COUNT)?,
        })
    }

    // Profile 12 has a blue reading, 13 a violet one.
    pub fn case(self) -> (usize, &'static str) {
        match self.previous {
            Task::Seal => (13, "Die Klammern singen im Chor!"),
            Task::Patch => (12, "Mein Pflaster summt im Schlaf."),
            Task::Press => (13, "Meine Schiene blinkt im Takt!"),
            Task::Inject => (12, "Seit dem Serum dampfe ich!"),
            Task::Cool => (13, "Seit dem Eis leuchte ich lila!"),
            _ => unreachable!(),
        }
    }
}

impl Game {
    pub fn file(&self, slot: i32) -> usize {
        self.c.roster[slot.clamp(0, 5) as usize]
    }

    pub fn appointments(&self) -> [usize; 3] {
        if self.c.story.is_some() && self.c.day == 1 {
            [10, 1, 6]
        } else {
            shift::queue(self.c.seed, self.c.day)
        }
    }

    pub fn can_choose(&self) -> bool {
        self.c.seed != 0 && !self.training() && self.c.paid == 0 && !self.c.day_complete()
    }

    pub fn available(&self, slot: i32) -> bool {
        self.can_choose()
            && (self.c.cases..6).contains(&slot)
            && match self.file(slot) {
                ECHO => self.c.levels[1] > 0,
                TRAUMA => self.c.levels[2] > 0,
                _ => true,
            }
    }

    // One stable price shared by the waiting room, receipt and payment.
    pub fn base_fee(&self, slot: i32) -> i32 {
        match self.file(slot) {
            3 if self.c.returning.is_some() => 132,
            ECHO => 138,
            TRAUMA => 168,
            _ if self.c.seed != 0 && self.is_film(slot) => 114,
            _ => 92,
        }
    }

    pub fn returning(&self, slot: i32) -> Option<Visit> {
        self.c.returning.filter(|_| self.file(slot) == 3)
    }

    pub fn visit(&self) -> Visit {
        Visit {
            person: self.identity(self.c.cases),
            previous: self
                .closure
                .or_else(|| self.order())
                .or_else(|| self.special())
                .unwrap_or(Task::Press),
        }
    }

    pub fn can_book(&self) -> bool {
        self.c.seed != 0
            && !self.training()
            && !self.shadow
            && self.c.tomorrow.is_none()
            && self.returning(self.c.cases).is_none()
            && self.clean()
    }

    pub fn books_return(&self, option: usize) -> bool {
        self.can_book()
            && self.served
            && self.satisfaction() >= 70
            && self.c.paid & 2 != 0
            && option == 1
    }

    pub fn workup(&self, slot: i32) -> (&'static str, i32) {
        if self.is_film(slot) {
            ("Röntgen", self.xray_cost())
        } else {
            match self.queue_id(slot) {
                6 | 7 => ("Serum", 0),
                8 | 9 => ("Kühlpack", 0),
                _ => ("Sonde", self.scan_cost()),
            }
        }
    }
}
