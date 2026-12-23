//! Inventory survives checkpoints. The OP tray reserves a shelf slot, so packing
//! is reversible even with a full rack. The room uses the same slot order.
use crate::{
    career::Career,
    game::Game,
    room::{Kind, Room, Scene},
    table::Hand,
};
use bevy::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Supply {
    Film,
    Frost,
}
impl Supply {
    pub fn label(self) -> &'static str {
        match self {
            Self::Film => "Antiseptik",
            Self::Frost => "Wundauflage",
        }
    }
pub fn effect(self) -> &'static str {
        match self {
            Self::Film => {
                "OP-Hilfe: Sonde nur 1x halten. Misst beide Signale und gibt 1 Fehler frei."
            }
            Self::Frost => {
                "OP-Hilfe: 2x kühlen ohne Eisfach-Gang. Bleibt bei Doppelpack übrig."
            }
        }
    }
    pub fn prop(self) -> Kind {
        match self {
            Self::Film => Kind::Dressing,
            Self::Frost => Kind::Ice,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lot {
    pub kind: Supply,
    pub until: i32,
    pub shady: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Stock {
    pub slots: [Option<Lot>; 4],
    pub packed: Option<usize>,
    pub spent: i32,
}
impl Stock {
    pub fn starter(day: i32) -> Self {
        Self {
            slots: [
                Some(Lot {
                    kind: Supply::Film,
                    until: day + 1,
                    shady: false,
                }),
                None,
                None,
                None,
            ],
            packed: None,
            spent: 0,
        }
    }
    pub fn fields(&self) -> [i32; 6] {
        let mut words = [0; 6];
        words[0] = self.spent;
        words[1] = self.packed.map_or(0, |i| i as i32 + 1);
        for (i, slot) in self.slots.iter().enumerate() {
            if let Some(l) = slot {
                words[i + 2] =
                    l.until * 4 + 2 * i32::from(l.shady) + i32::from(l.kind == Supply::Frost);
            }
        }
        words
    }
    pub fn parse(words: &mut std::str::SplitWhitespace<'_>, day: i32, rack: bool) -> Option<Self> {
        let spent = words.next()?.parse::<i32>().ok()?;
        let index = words.next()?.parse::<usize>().ok()?;
        let mut slots = [None; 4];
        if !(0..=100_000_000).contains(&spent) {
            return None;
        }
        for (i, slot) in slots.iter_mut().enumerate() {
            let code = words.next()?.parse::<i32>().ok()?;
            if code == 0 {
                continue;
            }
            if (!rack && i >= 2) || code < 4 || code / 4 > day.saturating_add(2) {
                return None;
            }
            *slot = Some(Lot {
                kind: if code & 1 == 0 {
                    Supply::Film
                } else {
                    Supply::Frost
                },
                shady: code & 2 != 0,
                until: code / 4,
            });
        }
        let packed = index.checked_sub(1);
        if let Some(i) = packed {
            slots.get(i)?.as_ref()?;
        }
        Some(Self {
            slots,
            packed,
            spent,
        })
    }
    pub fn count(&self) -> usize {
        self.slots.iter().flatten().count()
    }
    pub fn expired(&self, day: i32) -> usize {
        self.slots
            .iter()
            .flatten()
            .filter(|l| l.until < day)
            .count()
    }
    fn indices(&self) -> impl Iterator<Item = usize> + '_ {
        (0..4).filter(|&i| self.slots[i].is_some())
    }
    pub fn slot(&self, object: usize) -> usize {
        self.indices().nth(object).expect("stock scene out of sync")
    }
    pub fn scene(&self) -> Scene {
        let objects: Vec<_> = self
            .indices()
            .map(|i| {
                let (x, y) = bay(if self.packed == Some(i) { TRAY } else { i });
                (self.slots[i].unwrap().kind.prop(), x, y)
            })
            .collect();
        Scene::storage(&objects)
    }
}
impl Career {
    pub fn capacity(&self) -> usize {
        if self.rack { 4 } else { 2 }
    }
    pub fn packed(&self) -> Option<Lot> {
        self.stock.slots[self.stock.packed?].filter(|l| l.until >= self.day)
    }
}

pub const TRAY: usize = 4;
pub fn bay(i: usize) -> (i32, i32) {
    if i == TRAY {
        (455, 277)
    } else {
        (101 + 136 * (i % 2) as i32, 143 + 99 * (i / 2) as i32)
    }
}
pub fn target(p: Vec2, capacity: usize) -> Option<usize> {
    (0..capacity).chain([TRAY]).find(|&i| {
        let (x, y) = bay(i);
        (p.x - x as f32).abs() < 61. && (p.y - y as f32 + 23.).abs() < 38.
    })
}
impl Game {
    pub fn refresh_storage(&mut self) {
        self.rooms[Room::Storage as usize] = Some(Box::new(self.c.stock.scene()));
    }
    pub fn open_storage(&mut self) {
        self.page = crate::game::Page::Storage;
        self.inspected = self
            .inspected
            .filter(|&i| self.c.stock.slots[i].is_some())
            .or(self.c.stock.packed)
            .or_else(|| self.c.stock.slots.iter().position(Option::is_some));
        self.refresh_storage();
        self.sound = 1040;
    }
    pub fn inspect_action(&mut self) {
        let Some(i) = self.inspected else { return };
        let Some(lot) = self.c.stock.slots[i] else {
            return;
        };
        if lot.until < self.c.day {
            self.c.stock.slots[i] = None;
            if self.c.stock.packed == Some(i) {
                self.c.stock.packed = None;
            }
            self.inspected = self.c.stock.slots.iter().position(Option::is_some);
            self.save();
            self.refresh_storage();
            self.announce("Abgelaufenes Material entsorgt. Ein Fach ist frei.", 420);
        } else {
            self.place(
                i,
                Some(if self.c.stock.packed == Some(i) {
                    i
                } else {
                    TRAY
                }),
            );
        }
    }
    fn place(&mut self, from: usize, to: Option<usize>) {
        let item = self.c.stock.slots[from].unwrap();
        let was_ready = self.c.stock.packed == Some(from);
        match to {
            Some(TRAY) if item.until < self.c.day => {
                self.announce("Abgelaufen. Bitte entsorgen.", 205)
            }
            Some(TRAY) => {
                self.c.stock.packed = Some(from);
                self.save();
                self.announce(
                    &format!(
                        "{} bereit. Einsatz beim nächsten passenden Fall.",
                        item.kind.label()
                    ),
                    1221,
                );
            }
            Some(i) => {
                if was_ready || self.c.stock.packed == Some(i) {
                    self.c.stock.packed = None;
                }
                self.c.stock.slots.swap(i, from);
                self.inspected = Some(i);
                self.save();
                self.announce(
                    "Im Regal. Zum Vorbereiten auf das grüne OP-Tablett ziehen.",
                    740,
                );
            }
            None => self.announce("Neben dem Fach. Packung zurückgelegt.", 205),
        }
        self.refresh_storage();
    }
    pub fn storage_step(&mut self, dt: f32, h: Hand) {
        let room = self.rooms[Room::Storage as usize].as_mut().unwrap();
        let held = room.held();
        let moving = room.dragging();
        let response = room.update(dt, h);
        if response.sound != 0 {
            self.effects
                .push((response.sound, response.volume.unwrap_or(1.)));
        }
        if let Some(object) = room
            .held()
            .or(held)
            .or_else(|| room.hover(h.cursor).filter(|_| response.use_item.is_some()))
        {
            let i = self.c.stock.slot(object);
            self.inspected = Some(i);
            if held.is_none() {
                self.notice_secs = 0.;
            }
            if moving && room.held().is_none() {
                let at = room
                    .objects()
                    .find(|o| o.0 == object)
                    .map(|o| o.2)
                    .unwrap_or(Vec2::ZERO);
                let mut dest = target(at, self.c.capacity());
                // Compensate for a short spring lag on release.
                if at.distance(h.cursor) < 60. {
                    dest = target(h.cursor, self.c.capacity()).or(dest);
                }
                self.place(i, dest);
            }
        }
    }
}

pub const NIGHT_RISK: i32 = 10;
pub const CATALOG: [Supply; 2] = [Supply::Film, Supply::Frost];
impl Career {
    pub fn offer_pack(&self, kind: Supply, shady: bool) -> (Lot, i32) {
        if shady {
            return (
                Lot {
                    kind,
                    shady,
                    until: self.day,
                },
                if kind == Supply::Film { 6 } else { 5 },
            );
        }
        (
            Lot {
                kind,
                shady: false,
                until: self.day + 1 + i32::from(self.rack),
            },
            match kind {
                Supply::Film => 38,
                Supply::Frost => 28,
            },
        )
    }
    pub fn order_block(&self, price: i32, shady: bool) -> Option<&'static str> {
        if shady && self.embargo {
            return Some("Handel gesperrt");
        }
        if shady && self.story.is_some() && self.heat + self.risk(NIGHT_RISK) >= 100 {
            return Some("Zu hoher Verdacht");
        }
        if self.stock.count() >= self.capacity() {
            Some("Lager voll")
        } else if price > self.cash {
            Some("Kasse reicht nicht")
        } else {
            None
        }
    }
}
impl Game {
    pub fn suits(&self, slot: i32, kind: Supply) -> bool {
        match kind {
            Supply::Film => !self.is_film(slot) && !matches!(self.queue_id(slot), 6..=9),
            Supply::Frost => !self.c.assistant && matches!(self.queue_id(slot), 8 | 9 | 12),
        }
    }
    pub fn order_pack(&mut self, kind: Supply, shady: bool) {
        let (lot, price) = self.c.offer_pack(kind, shady);
        if let Some(reason) = self.c.order_block(price, shady) {
            self.announce(reason, 205);
            return;
        }
        let i = self.c.stock.slots.iter().position(Option::is_none).unwrap();
        self.c.stock.slots[i] = Some(lot);
        self.inspected = Some(i);
        self.c.spend(price);
        self.c.stock.spent += price;
        if shady {
            self.c.add_heat(NIGHT_RISK);
        }
        self.save();
        if shady {
            self.announce(
                &format!(
                    "Nachtware in Fach {}. Nur heute gültig. Verdacht jetzt {} / {}.",
                    i + 1,
                    self.c.heat,
                    self.c.risk_limit()
                ),
                205,
            );
            return;
        }
        self.announce(
            &format!(
                "{} geliefert   /   Fach {}   /   Im Lager auf das OP-Tablett legen.",
                kind.label(),
                i + 1
            ),
            1222,
        );
    }
}
