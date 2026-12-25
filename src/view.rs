use crate::{
    career::Career,
    coach,
    game::{Game, Page::*},
    night,
    pixel::*,
    progress::{COURIER, DELIVERY, EXPRESS, GRANT, PRECISION, PROJECTS},
    room::Room,
    rooms,
    stock::Supply,
    story::{FUNDS, MOB, REWARD},
    table::Task,
    theatre, ward,
};
use bevy::math::Vec2;

const X: i32 = 436;
const R: i32 = 613;

struct Choice {
    n: usize,
    label: String,
    danger: bool,
    enabled: bool,
}
impl Choice {
    fn new(n: usize, label: impl Into<String>) -> Self {
        Self {
            n,
            label: label.into(),
            danger: false,
            enabled: true,
        }
    }
    fn risk(mut self) -> Self {
        self.danger = true;
        self
    }
    fn available(mut self, b: bool) -> Self {
        self.enabled = b;
        self
    }
}

fn actions(g: &Game) -> Vec<Choice> {
    let c = &g.c;
    if g.paused && g.training() {
        let mut a = vec![Choice::new(1, "Weiter üben")];
        if g.page == Work {
            a.push(Choice::new(2, "Schritt neu starten"));
        }
        a.push(Choice::new(3, "Übung auswählen"));
        a.push(Choice::new(4, "Tutorial beenden"));
        return a;
    }
    if g.paused {
        let mut a = vec![Choice::new(1, "Weiterspielen")];
        if g.parked == Some(Work) {
            a.push(Choice::new(2, "Fall abgeben  /  0 $").risk());
        }
        a.push(Choice::new(3, "Zum Hauptmenü"));
        a.push(Choice::new(4, "Tutorial öffnen"));
        return a;
    }
    let mut list = match g.page {
        Title => vec![Choice::new(1, "Spielen"), Choice::new(2, "Einstellungen")],
        Letter => vec![Choice::new(1, "Dienst antreten"), Choice::new(2, "Zurück")],
        Computer | Storage => vec![],
        Market => {
            let mut cards = vec![];
            for i in 0..2 {
                let open =
                    c.target(i) >= c.cases && c.story.as_ref().unwrap().accepted & (1 << i) == 0;
                cards.push(
                    Choice::new(
                        i + 1,
                        if open {
                            "Auftrag annehmen"
                        } else {
                            "Akte geschlossen"
                        },
                    )
                    .available(open),
                );
            }
            cards.push(Choice::new(3, "Zum PC"));
            cards
        }
        Ending => vec![Choice::new(1, "Zum Hauptmenü")],
        Shadow => vec![
            Choice::new(1, "Nulllicht wählen").risk(),
            Choice::new(2, "Zurück zum OP"),
        ],
        Start => {
            let mut a = vec![];
            if let Some(s) = &g.checkpoint {
                a.push(Choice::new(
                    3,
                    if s.ending().is_some() {
                        "Schlussbericht".into()
                    } else {
                        format!("Weiter  /  Nacht {}", s.day)
                    },
                ));
            }
            a.push(Choice::new(6, "Neue Karriere"));
            a.push(Choice::new(4, "Tutorial  /  Üben"));
            a.push(Choice::new(1, "Neu  /  Arcade"));
            a.push(Choice::new(2, "Neu  /  Realismus"));
            a
        }
        Tutorial => vec![
            Choice::new(1, "Geführte Schicht"),
            Choice::new(2, "Pinzette und Pflaster"),
            Choice::new(3, "Schiene und Presse"),
            Choice::new(4, "Nur Pflaster"),
            Choice::new(5, "Spritze"),
            Choice::new(6, "Röntgen"),
            Choice::new(7, "Kühlpack"),
        ],
        Graduated => vec![
            Choice::new(1, "Tutorial verlassen"),
            Choice::new(2, "Noch einmal üben"),
        ],
        Desk if g.parked.is_some() => vec![Choice::new(1, "Fall fortsetzen")],
        Desk if g.training() => vec![Choice::new(1, "Fall aufnehmen")],
        Admission if g.training() => vec![Choice::new(1, "Sonde einsetzen")],
        Replace => vec![
            Choice::new(1, "Neu beginnen").risk(),
            Choice::new(2, "Abbrechen"),
        ],
        Duty => vec![
            Choice::new(1, "Pflege"),
            Choice::new(2, "Verwaltung").available(!g.training()),
        ],
        Desk => vec![
            Choice::new(1, "Direkt zum OP"),
            Choice::new(2, "Personal"),
            Choice::new(3, "Fallwahl"),
            Choice::new(
                4,
                if c.complaints > 0 {
                    "Kasse !"
                } else {
                    "Kasse + Bau"
                },
            ),
            Choice::new(5, "Klinik-PC"),
        ],
        Lobby => vec![Choice::new(1, "Zum OP"), Choice::new(2, "Ins Büro")],
        Office => vec![
            Choice::new(
                1,
                if c.deal {
                    "Schon verkauft".into()
                } else {
                    format!("Marken verkaufen  +{} $", c.deal_value())
                },
            )
            .risk()
            .available(!c.deal && !c.embargo),
            Choice::new(
                3,
                if c.assistant {
                    "Mia entlassen"
                } else if c.can_hire() {
                    if c.levels[4] >= 3 {
                        "Mia einstellen  0 $"
                    } else {
                        "Mia einstellen  -42 $/Nacht"
                    }
                } else {
                    "Mia  /  ab 2 Punkten"
                },
            )
            .available(c.can_hire()),
            Choice::new(4, "Zurück ins Büro"),
        ]
        .into_iter()
        .filter(|a| g.office_choice == 0 || a.n == 4 || a.n == g.office_choice)
        .collect(),
        Admission if g.order().is_some() => vec![
            Choice::new(1, format!("{} nehmen", g.primary().label())),
            Choice::new(4, "Zum Büro"),
        ],
        Admission if g.is_film(c.cases) => vec![
            Choice::new(3, format!("Röntgen  -{} $", g.xray_cost())),
            Choice::new(4, "Zum Büro"),
        ],
        Admission if g.special().is_some() => vec![
            Choice::new(1, format!("Sonde   -{} $", g.scan_cost())),
            Choice::new(4, "Zum Büro"),
        ],
        Admission => vec![
            Choice::new(1, format!("Sonde   -{} $", g.scan_cost())),
            Choice::new(2, "Ohne Befund"),
            Choice::new(4, "Zum Büro"),
        ],
        Diagnosis if g.special() == Some(Task::Seal) => vec![
            Choice::new(1, "Naht  +24 $"),
            Choice::new(2, "Wundstreifen"),
        ],
        Diagnosis if g.special().is_some() => {
            vec![Choice::new(1, "Kühlpack"), Choice::new(2, "Serum")]
        }
        Diagnosis => vec![Choice::new(1, "Fremdkörper"), Choice::new(2, "Fraktur")],
        Work => vec![Choice::new(
            7,
            if g.overview { "Zum Tisch" } else { "OP-Raum" },
        )],
        Build => {
            let mut list = Vec::new();
            for i in 0..5 {
                let (_, price, _) = c.offer(i);
                list.push(
                    Choice::new(
                        i + 1,
                        if price == 0 {
                            "Fertig".into()
                        } else {
                            format!("Stufe {}  -{} $", c.levels[i] + 1, price)
                        },
                    )
                    .available(price > 0 && c.cash >= price),
                );
            }
            list.push(Choice::new(6, "Zur Kasse"));
            list
        }
        Ledger => {
            let built = g.training() && c.built();
            let mut list = Vec::new();
            for i in 0..2 {
                let (name, price, _) = c.offer(i);
                list.push(
                    Choice::new(
                        i + 1,
                        if price == 0 {
                            format!("{name} fertig")
                        } else {
                            format!("{name}  Stufe {}   -{} $", c.levels[i] + 1, price)
                        },
                    )
                    .available(!built && price > 0 && c.cash >= price),
                );
            }
            list.push(
                Choice::new(3, format!("Klären   -{} $", c.refund_cost()))
                    .available(c.complaints > 0 && c.cash >= c.refund_cost()),
            );
            list.push(
                Choice::new(
                    4,
                    if g.training() {
                        "Zur Nachtbilanz"
                    } else {
                        "Ins Büro"
                    },
                )
                .available(!g.training() || built),
            );
            if !g.training() {
                list.push(Choice::new(5, "Alle Ausbauten"));
            }
            list
        }
        Station => {
            let mut a = vec![
                Choice::new(1, "Zur Rechnung")
                    .available(g.counter.as_ref().is_some_and(|s| s.ready())),
            ];
            if !g.training() && !g.served {
                a.push(Choice::new(2, "Überspringen"));
                if c.progress.has(COURIER) {
                    a.push(
                        Choice::new(3, format!("Bote -{DELIVERY} $")).available(c.cash >= DELIVERY),
                    );
                }
            }
            a
        }
        Bill if g.training() => vec![Choice::new(1, "Regulär abrechnen")],
        Bill => {
            if g.failed {
                vec![Choice::new(1, "Fall abschließen")]
            } else {
                vec![
                    Choice::new(1, "Regulär abrechnen"),
                    Choice::new(2, format!("Reha {}  +{} $", g.rehab().0, g.rehab().1)).risk(),
                    Choice::new(3, "Schein-Scan  +95 $").risk(),
                ]
            }
        }
        Report if g.training() => vec![Choice::new(1, "Übung beenden")],
        Report if c.lost() => vec![Choice::new(1, "Zum Hauptmenü")],
        Report => {
            let mut a = vec![
                Choice::new(
                    1,
                    if c.tomorrow.is_some() {
                        "Fallwahl"
                    } else {
                        "Nächster Fall"
                    },
                ),
                Choice::new(2, "Ins Büro"),
                Choice::new(3, "Dienstwahl"),
            ];
            if c.story.is_some() {
                let due = c.repayment();
                a.push(
                    Choice::new(
                        4,
                        if due > 0 {
                            format!("Tilgen -{due} €")
                        } else {
                            "Tilgen ab 100 €".into()
                        },
                    )
                    .available(due > 0),
                );
            }
            a
        }
        Projects => {
            let mut items = Vec::new();
            for (i, &(_, stars, cost, _)) in PROJECTS.iter().enumerate() {
                let label = if c.progress.has(i) {
                    "In Betrieb".into()
                } else if c.progress.stars < stars {
                    format!("Ab {stars} Stern{}", if stars == 1 { "" } else { "en" })
                } else {
                    format!("Bauen  -{cost} $")
                };
                items.push(Choice::new(i + 1, label).available(c.can_install(i)));
            }
            items.push(Choice::new(4, "Ins Büro"));
            items
        }
    };
    if g.page == Desk && !g.training() && g.parked.is_none() {
        if g.can_choose() {
            list.swap(0, 2);
        }
        list.push(Choice::new(
            6,
            format!("{}   {}/2   /   Projekte", c.objective().0, c.progress.hits),
        ));
    }
    if g.page == Admission && g.order().is_none() && c.progress.has(EXPRESS) {
        list.push(
            Choice::new(6, format!("Eillabor  -{} $", g.express_cost()))
                .available(c.cash >= g.express_cost()),
        );
    }
    if g.page == Admission && c.progress.has(PRECISION) {
        list.push(Choice::new(
            7,
            if g.exam {
                "Prüfung an  +65 $"
            } else {
                "Prüfung  +65 $"
            },
        ));
    }
    if g.page == Admission && c.active(MOB) {
        list.push(Choice::new(5, "Mafia / Nulllicht").risk());
    }
    if g.page == Bill && !g.failed && c.active(FUNDS) {
        list.push(Choice::new(4, format!("{}  +{} €", g.contract(FUNDS), REWARD[FUNDS])).risk());
    }
    list
}

const SHIFT: Vec2 = Vec2::new(109., 10.);
#[cfg(debug_assertions)]
pub fn debug_view(g: &Game) -> &'static str {
    if g.settings || g.help { return ""; }
    match g.location() {
        Some(Room::Op) if g.page == Work && !g.overview => "op_closeup",
        Some(Room::Op) => "op_room",
        _ => "",
    }
}
pub fn world_cursor(g: &Game, p: Vec2) -> Vec2 {
    if g.page == Work && !g.overview {
        p - SHIFT
    } else {
        p
    }
}

#[derive(Copy, Clone)]
struct Button(i32, i32, i32, i32);
impl Button {
    fn contains(self, p: Vec2) -> bool {
        let Button(x, y, w, h) = self;
        p.x >= x as f32 && p.x < (x + w) as f32 && p.y >= y as f32 && p.y < (y + h) as f32
    }
}
fn layout(g: &Game, i: usize, total: usize, n: usize) -> Button {
    let j = i as i32;
    if g.paused {
        return Button(214, 157 + 30 * j, 212, 25);
    }
    match g.page {
        Title => Button(46, 205 + 45 * j, 213, 32),
        Letter => Button(141 + 193 * j, 278, 175, 27),
        Computer | Storage => unreachable!(),
        Market if n == 3 => Button(243, 281, 154, 20),
        Market => Button(68 + j * 270, 231, 232, 29),
        Ending => Button(225, 236, 190, 27),
        Shadow => Button(125 + j * 200, 232, 190, 27),
        Start | Replace => Button(X, 280 - 26 * (total - 1 - i) as i32, 178, 22),
        Tutorial => Button(209, 112 + 26 * j, 222, 22),
        Graduated => Button(231, 280 - 26 * (total - 1 - i) as i32, 178, 22),
        Duty => Button(115 + 221 * j, 232, 189, 33),
        Desk if g.training() || g.parked.is_some() => Button(232, 268, 176, 29),
        Desk if n == 6 => Button(202, 9, 238, 25),
        Desk if total == 6 => Button(52 + j * 108, 268, 103, 29),
        Desk => Button(52 + j * 135, 268, 131, 29),
        Lobby => Button(409 + 107 * j, 295, 101, 26),
        Office => Button(205, 266 - 29 * (total - 1 - i) as i32, 230, 24),
        Admission if n == 6 => Button(24, 294, 154, 23),
        Admission if n == 7 => Button(459, 294, 154, 23),
        Admission if n == 5 => Button(227, 294, 186, 23),
        Admission if n == 3 => Button(24, 265, 154, 26),
        Admission if n == 1 && g.order().is_some() => Button(459, 265, 154, 26),
        Admission => Button(
            [0, 24, 459, 0, 253][n],
            265,
            if n == 4 { 135 } else { 154 },
            26,
        ),
        Work if g.overview => Button(246, 268, 148, 25),
        Work => Button(538, 260, 94, 26),
        Diagnosis if total == 1 => Button(225, 232, 190, 29),
        Diagnosis => Button(161 + j * 164, 232, 154, 29),
        Bill if total == 4 => Button(359, 189 + 27 * j, 198, 24),
        Bill => Button(359, 194 + 33 * j, 198, 28),
        Station if total == 3 => Button(124 + j * 132, 297, 128, 24),
        Station => Button(if g.training() { 235 } else { 142 + 183 * j }, 297, 174, 24),
        Ledger if n >= 4 && !g.training() => Button(
            if n == 4 { 339 } else { 442 },
            260,
            if n == 4 { 97 } else { 134 },
            24,
        ),
        Ledger => Button(339, [101, 145, 211, 260][i], 237, 23),
        Build if n == 6 => Button(390, 269, 183, 26),
        Build => Button(425, 75 + j * 38, 148, 24),
        Projects if n == 4 => Button(455, 274, 127, 24),
        Projects => Button(455, 110 + 53 * j, 127, 25),
        Report if total > 1 => match n {
            1 => Button(337, 259, 127, 26),
            2 => Button(469, 259, 109, 26),
            3 => Button(337, 229, if total == 4 { 114 } else { 241 }, 24),
            _ => Button(455, 229, 123, 24),
        },
        Report => Button(339, 254, 237, 28),
    }
}
pub fn hit(g: &Game, p: Vec2) -> Option<usize> {
    if g.settings {
        return crate::options::hit(p);
    }
    if g.help {
        return Some(10);
    }
    if g.page == Computer {
        return crate::pc::hit(g, p);
    }
    if g.page == Market && Button(563, 34, 25, 20).contains(p) {
        return Some(3);
    }
    if g.page == Storage {
        return crate::storeroom::hit(g, p);
    }
    if g.page == Desk
        && !g.paused
        && g.parked.is_none()
        && !g.training()
        && crate::storeroom::at_door(p)
        && !g
            .scene()
            .is_some_and(|s| s.held().is_some() || s.hover(p).is_some())
    {
        return Some(20);
    }
    if g.page == Lobby
        && !g.paused
        && g.can_choose()
        && !g.scene().is_some_and(|s| s.dragging())
        && let Some(slot) = ward::file_at(g, p)
    {
        return Some(11 + slot as usize);
    }
    if g.paused && Button(214, 278, 212, 22).contains(p) {
        return Some(9);
    }
    if g.page == Start && !g.paused {
        if Button(31, 325, 157, 25).contains(p) {
            return Some(9);
        }
        if Button(201, 325, 169, 25).contains(p) {
            return Some(5);
        }
    }
    if g.page == Station && !g.paused {
        if Button(18, 297, 100, 24).contains(p) {
            return Some(10);
        }
        if Button(521, 297, 100, 24).contains(p) {
            return Some(8);
        }
    }
    if g.page == Work && !g.overview && !g.paused && Button(538, 232, 94, 22).contains(p) {
        return Some(10);
    }
    if !g.paused
        && g.parked.is_none()
        && g.free_room()
        && g.scene()
            .is_some_and(|s| s.hover(p).is_some() || s.held().is_some())
    {
        return None;
    }
    if !g.paused
        && g.page == Work
        && !g.overview
        && (Button(538, 294, 94, 20).contains(p)
            || (g.table.as_ref().is_some_and(|b| b.broken)
                && Button(201, 162, 238, 37).contains(p)))
    {
        return Some(8);
    }
    if !g.paused && g.page == Duty {
        if Button(106, 88, 207, 191).contains(p) {
            return Some(1);
        }
        if Button(327, 88, 207, 191).contains(p) {
            return Some(2);
        }
    }
    if ward::on_patient(g, p) {
        return Some(1);
    }
    let a = actions(g);
    a.iter()
        .enumerate()
        .find(|(i, b)| layout(g, *i, a.len(), b.n).contains(p))
        .map(|(_, b)| b.n)
}
// Eleven-pixel pictograms align with the pixel font's baseline.
fn symbol(c: &mut Canvas, x: i32, y: i32, shape: &str, ink: Ink) {
    let rows: [u16; 11] = match shape {
        "play" => [0, 384, 480, 504, 510, 511, 510, 504, 480, 384, 0],
        "back" => [0, 32, 96, 224, 510, 1023, 510, 224, 96, 32, 0],
        "settings" => [0, 96, 2047, 96, 0, 12, 2047, 12, 0, 384, 2047],
        "case" => [112, 136, 1022, 1022, 990, 910, 798, 910, 990, 1022, 1022],
        "book" => [0, 1022, 546, 546, 686, 546, 686, 546, 546, 1022, 32],
        "cash" => [0, 2047, 1025, 1137, 1161, 1161, 1137, 1025, 2047, 0, 0],
        "pc" => [2047, 1025, 1057, 1105, 1935, 1025, 2047, 32, 32, 248, 0],
        "person" => [112, 248, 248, 248, 112, 0, 508, 1022, 2047, 2047, 0],
        "star" => [32, 32, 112, 2047, 1022, 508, 508, 476, 910, 774, 0],
        "tool" => [6, 14, 24, 792, 952, 496, 224, 496, 920, 1804, 1539],
        "warn" => [32, 112, 112, 216, 216, 476, 476, 1022, 990, 2047, 0],
        "ok" => [0, 0, 3, 7, 14, 1052, 1592, 1008, 480, 192, 0],
        "close" => [0, 771, 390, 204, 120, 48, 120, 204, 390, 771, 0],
        _ => [0, 32, 48, 56, 1020, 1022, 1020, 56, 48, 32, 0],
    };
    for (j, bits) in rows.iter().enumerate() {
        for k in 0..11 {
            if bits & (1 << (10 - k)) != 0 {
                c.r(x + k, y + j as i32 - 5, 1, 1, ink);
            }
        }
    }
}
fn controls(c: &mut Canvas, g: &Game, p: Vec2, t: f32) -> Option<usize> {
    let a = actions(g);
    let focus = hit(g, p);
    for (i, b) in a.iter().enumerate() {
        let Button(x, y, w, h) = layout(g, i, a.len(), b.n);
        let hover = b.enabled && focus == Some(b.n);
        let row = y + h / 2;
        let icon = if b.danger {
            "warn"
        } else if b.label.contains("Zurück")
            || b.label.contains("Büro")
            || b.label.contains("Abbrechen")
            || b.label.contains("Hauptmenü")
        {
            "back"
        } else if b.label.contains("Übung") || b.label.contains("Tutorial") {
            "book"
        } else if g.paused {
            "play"
        } else {
            match (g.page, b.n) {
                (Title, 2) => "settings",
                (Title, 1) | (Start, 1 | 2 | 3) => "play",
                (Desk, 6) | (Start, 6) | (Admission, 7) => "star",
                (Desk, 1) | (Duty, 1) | (Admission, 1) | (Report, 1) => "case",
                (Desk, 2 | 3) | (Office, 3) => "person",
                (Desk, 4) | (Report, 4) | (Bill, _) => "cash",
                (Desk, 5) | (Computer, 1) => "pc",
                (Ledger, 5) | (Projects | Build, 1..=5) => "tool",
                (Start, 4) | (Duty, 2) | (Report, 3) => "book",
                (Station, 1) | (Letter, 1) | (Diagnosis, _) => "ok",
                (Station, 2) => "close",
                _ => "arrow",
            }
        };
        let paper = !g.paused && matches!(g.page, Start | Tutorial | Replace | Graduated) && i > 0;
        let prominent =
            i == 0 && g.page != Diagnosis || matches!((g.page, b.n), (Desk, 6) | (Start, 6));
        let base = if paper {
            PAPER
        } else if !b.enabled {
            0x34454e
        } else if b.danger {
            0x823c35
        } else if prominent {
            0x115e5c
        } else {
            0x233d4b
        };
        let accent = if b.danger {
            0xff9b72
        } else if prominent {
            MINT
        } else {
            SILVER
        };
        let fg = if hover {
            INK
        } else if paper {
            if b.danger { RUST } else { INK }
        } else if !b.enabled {
            0xb3c3c4
        } else {
            WHITE
        };
        if paper && !hover {
            c.r(x, y + h - 1, w, 1, RULE);
        } else {
            if !hover {
                c.r(x + 1, y + 2, w, h, NIGHT);
            }
            c.frame(x, y, w, h, NIGHT, if hover { GOLD } else { base });
            c.r(
                x + 1,
                y + 1,
                3,
                h - 2,
                if hover {
                    WHITE
                } else if b.enabled {
                    accent
                } else {
                    STEEL
                },
            );
        }
        let offset = if hover {
            2 + (t * 7.).sin().round() as i32
        } else {
            0
        };
        symbol(
            c,
            x + 8 + offset,
            row,
            icon,
            if hover || paper {
                fg
            } else if b.enabled {
                accent
            } else {
                STEEL
            },
        );
        if g.page == Title && !g.paused {
            c.print(x + 31, row - 7, &b.label, fg, 2);
        } else {
            let pad = if width(&b.label) + 26 > w { 21 } else { 25 };
            c.text(x + pad, row - 3, &b.label, fg);
        }
    }
    focus
}

fn plate(c: &mut Canvas, p: Vec2, x: i32, y: i32, w: i32, h: i32, label: &str) {
    let over = Button(x, y, w, h).contains(p);
    c.r(x + 1, y + 2, w, h, NIGHT);
    c.frame(x, y, w, h, if over { GOLD } else { STEEL }, INK);
    c.center(
        x + w / 2,
        y + h / 2 - 3,
        label,
        if over { GOLD } else { PAPER },
        1,
    );
}
fn caption(c: &mut Canvas, y: i32, label: &str, ink: Ink) {
    let w = width(label) + 22;
    c.r(322 - w / 2, y + 2, w, 20, NIGHT);
    c.frame(320 - w / 2, y, w, 20, STEEL, INK);
    c.center(320, y + 7, label, ink, 1);
}

#[cfg(debug_assertions)]
fn debug_overlay(c: &mut Canvas, g: &Game, p: Vec2) {
    if g.debug.overlay {
        if g.page != Work || g.overview {
            if let Some(room) = g.location() {
                for &(l, r, y) in crate::room::surfaces(room) {
                    c.r(l, y, r - l, 2, CORAL);
                }
                if let Some(scene) = g.scene() {
                    for (_, kind, at, _) in scene.objects() {
                        let half = kind.half();
                        let (x, y) = ((at.x - half.x).round() as i32, (at.y - half.y).round() as i32);
                        let (w, h) = ((half.x * 2.).round() as i32, (half.y * 2.).round() as i32);
                        c.line(x, y, x + w, y, MINT);
                        c.line(x, y, x, y + h, MINT);
                        c.line(x + w, y, x + w, y + h, MINT);
                        c.line(x, y + h, x + w, y + h, MINT);
                    }
                }
            }
        }
        if !g.paused && !matches!(g.page, Computer | Storage) {
            let a = actions(g);
            for (i, b) in a.iter().enumerate() {
                let Button(x, y, w, h) = layout(g, i, a.len(), b.n);
                c.line(x, y, x + w - 1, y, GOLD);
                c.line(x, y, x, y + h - 1, GOLD);
                c.line(x + w - 1, y, x + w - 1, y + h - 1, GOLD);
                c.line(x, y + h - 1, x + w - 1, y + h - 1, GOLD);
            }
        }
    }
    if g.debug.active || g.debug.overlay {
        let label = if g.page == Work && !g.overview {
            let q = world_cursor(g, p);
            format!("({},{}) OP({},{})", p.x.round() as i32, p.y.round() as i32,
                q.x.round() as i32, q.y.round() as i32)
        } else {
            format!("({},{})", p.x.round() as i32, p.y.round() as i32)
        };
        c.r(500, 2, 138, 11, NIGHT);
        c.text(502, 4, &label, GOLD);
    }
}

pub fn draw(c: &mut Canvas, g: &Game, p: Vec2, t: f32, muted: bool) {
    c.euros(g.c.story.is_some() && !matches!(g.page, Title | Start | Replace));
    match g.location() {
        _ if g.page == Computer => crate::pc::draw(c, g, p, t),
        _ if g.page == Market => crate::pc::wallpaper(c, t),
        _ if g.page == Title => night::title(c, t),
        _ if g.page == Station => crate::station::draw(c, g, p, t),
        Some(Room::Storage) => crate::storeroom::draw(c, g, p, t),
        Some(Room::Study) => {
            rooms::study(c, g, t);
            if g.page == Desk && !g.training() && g.parked.is_none() {
                crate::storeroom::door(c, g, p);
            }
        }
        Some(Room::Op) if g.page == Work && !g.overview => work(c, g, p, t),
        Some(Room::Op) => rooms::operating(c, g, t),
        _ => ward::ward(c, g, t, p),
    }
    if !matches!(g.page, Computer | Storage | Market) && (g.page != Work || g.overview) {
        rooms::loose(c, g, p, t);
    }
    if g.settings {
        crate::options::settings(c, g, p, muted, t);
        #[cfg(debug_assertions)]
        debug_overlay(c, g, p);
        #[cfg(debug_assertions)]
        g.debug.draw(debug_view(g), c);
        return;
    }
    if g.help {
        crate::options::help(c, g);
        #[cfg(debug_assertions)]
        g.debug.draw(debug_view(g), c);
        return;
    }
    if matches!(g.page, Computer | Storage) {
        if g.save_error {
            caption(
                c,
                295,
                "Speichern fehlgeschlagen. Schreibrechte prüfen.",
                CORAL,
            );
        } else if g.notice_secs > 0. {
            caption(c, 295, &g.notice, GOLD);
        }
        #[cfg(debug_assertions)]
        g.debug.draw(debug_view(g), c);
        return;
    }
    if g.paused {
        c.r(186, 61, 278, 249, NIGHT);
        c.frame(181, 56, 278, 249, SILVER, INK);
        c.center(320, 73, "Pause", WHITE, 2);
        c.center(
            320,
            101,
            if g.training() {
                "F1 beendet die Übung."
            } else {
                "Hauptmenü verwirft den laufenden Fall."
            },
            LIGHT,
            1,
        );
        c.center(
            320,
            119,
            if muted { "M   Ton an" } else { "M   Ton aus" },
            MINT,
            1,
        );
        c.center(320, 135, "R   Ersatz     /     Esc   Weiter", GOLD, 1);
        plate(c, p, 214, 278, 212, 22, "F2   Einstellungen");
    } else {
        match g.page {
            Title => {}
            Letter => night::letter(c),
            Computer | Storage => unreachable!(),
            Market => night::contracts(c, g, t),
            Shadow => night::confirm(c, g),
            Ending => night::ending(c, g),
            Start | Replace => {
                if g.page == Replace {
                    paper(c);
                }
                menu(c, g);
                if g.page == Start {
                    plate(c, p, 31, 325, 157, 25, "F2   Einstellungen");
                    plate(c, p, 201, 325, 169, 25, "Spritze üben");
                }
            }
            Tutorial => {
                c.r(189, 47, 272, 278, NIGHT);
                c.frame(184, 42, 272, 278, NIGHT, SLATE);
                c.frame(189, 47, 262, 268, STEEL, PAPER);
                c.center(320, 60, "Einarbeitung", INK, 2);
                c.center(320, 82, "Wähle eine Übung. Fehler sind gratis.", TEAL, 1);
                c.dash(203, 100, 234, RULE);
                c.center(320, 298, "F1   Zurück zur Schicht oder zum Titel", WOOD, 1);
            }
            Graduated => {
                c.r(218, 42, 213, 282, NIGHT);
                c.frame(214, 38, 213, 282, TEAL, LIGHT);
                c.frame(219, 43, 203, 272, STEEL, PAPER);
                menu(&mut c.offset(-205, 0), g);
            }
            Duty => duty(c, g, p),
            Lobby if g.can_choose() => ward::files(c, g, p),
            Desk | Lobby | Admission => {}
            Office => office(c, g, t),
            Work => {}
            Diagnosis => diagnosis(c, g),
            Bill => bill(c, g, p, t),
            Station => {
                plate(c, p, 18, 297, 100, 24, "H   Greifer");
                if !g.served {
                    plate(c, p, 521, 297, 100, 24, "R   Neustart");
                }
            }
            Report | Ledger => ledger(c, g, p, t),
            Build => upgrade(c, g, p),
            Projects => projects(c, g, p, t),
        }
    }
    let focus = controls(c, g, p, t);
    if g.paused {
        #[cfg(debug_assertions)]
        g.debug.draw(debug_view(g), c);
        return;
    }
    let s = g.scene();
    // Keep floor items visible and grabbable behind contextual hints.
    let caption_y = if g.page == Lobby && g.can_choose() {
        328
    } else if g.free_room()
        && s.is_some_and(|s| {
            s.objects()
                .any(|(_, _, at, _)| at.y > 300. && at.x > 98. && at.x < 542.)
        })
    {
        9
    } else if g.page == Work && !g.overview {
        336
    } else {
        324
    };
    if !g.save_error && (g.promotion > 0. || g.reward_time > 0.) {
        award(c, g);
        #[cfg(debug_assertions)]
        g.debug.draw(debug_view(g), c);
        return;
    }
    if g.save_error {
        caption(
            c,
            328,
            "Speichern fehlgeschlagen. Schreibrechte prüfen.",
            CORAL,
        );
    } else if g.notice_secs > 0. {
        caption(c, caption_y, &g.notice, GOLD);
    } else if let Some(tip) = action_tip(g, focus) {
        caption(c, caption_y, &tip, GOLD);
    } else if let Some(task) = g
        .instruction()
        .filter(|_| g.parked.is_none() && !s.is_some_and(|s| s.dragging()))
    {
        caption(c, caption_y, &task, GOLD);
    } else if g.free_room() {
        if s.is_some_and(|s| s.dragging()) {
            caption(
                c,
                12,
                "Mausrad oder Q / E drehen    Schwung beim Loslassen wirft",
                GOLD,
            );
        } else if s.is_some_and(|s| s.damaged()) {
            caption(
                c,
                caption_y,
                "R   Raum aufräumen und kaputte Gegenstände ersetzen",
                CORAL,
            );
        } else if g.parked.is_some() {
            caption(
                c,
                caption_y,
                "Fall unterbrochen    /    Akte zum Fortsetzen anklicken    /    Esc Pause",
                GOLD,
            );
        } else if g.page == Desk && g.training() {
            caption(
                c,
                caption_y,
                "Gelbe Akte anklicken. Zum Ausprobieren Dinge ziehen und loslassen.",
                GOLD,
            )
        } else if g.page == Desk {
            caption(
                c,
                caption_y,
                match hit(g, p) {
                    Some(1) => {
                        "Zum OP. Befund vorbereiten, behandeln, Station versorgen und abrechnen."
                    }
                    Some(2) => "Mia einstellen oder das Angebot am Telefon prüfen.",
                    Some(3) => "Patienten vergleichen und einen Fall auswählen.",
                    Some(20) => {
                        "Lager   /   Vorrat prüfen und eine Packung für den OP vorbereiten."
                    }
                    Some(5) => {
                        "Klinik-PC   /   Vorräte bestellen, Kasse prüfen und die Klinik ausbauen."
                    }
                    _ if g.can_choose() && hit(g, p).is_none() => {
                        "Akte öffnen und drei Fälle für die Nacht auswählen."
                    }
                    Some(4) => "Einnahmen prüfen, Beschwerden klären oder dauerhaft ausbauen.",
                    _ if g.c.complaints > 0 => {
                        "Offene Beschwerde in der Kasse. Bei 2 offenen Fällen droht eine Strafe."
                    }
                    _ if g.c.care => {
                        "Pflege    /    Fall aufnehmen, behandeln und Wünsche am Bett erfüllen."
                    }
                    _ => "Verwaltung    /    Fall aufnehmen, behandeln und die Lieferung wiegen.",
                },
                PAPER,
            )
        } else if g.page == Admission {
            caption(
                c,
                caption_y,
                match g.order() {
                    Some(Task::Inject) => {
                        "Spritze im rechten Regal anklicken. Dann das markierte Serum holen."
                    }
                    Some(Task::Cool) => "Blaues Kühlpack rechts anklicken oder zum Kreuz ziehen.",
                    _ => {
                        if g.is_film(g.c.cases) {
                            "Spezialfall. Röntgengerät anklicken oder Aufnahme anklicken."
                        } else if g.training() {
                            "Sonde anklicken oder zum goldenen Kreuz ziehen."
                        } else {
                            "Sonde für den Befund. Gerät anklicken oder zum Kreuz ziehen."
                        }
                    }
                },
                PAPER,
            )
        } else if g.page == Work {
            caption(
                c,
                caption_y,
                "Tab oder das markierte Werkzeug bringt dich zurück zur Behandlung.",
                MINT,
            )
        } else if g.page == Lobby {
            caption(
                c,
                caption_y,
                if g.can_choose() {
                    "Akte wählen    /    Grundhonorar und Befundkosten    /    Maximal drei Fälle"
                } else {
                    "Patient anklicken oder die Akte öffnen"
                },
                PAPER,
            );
        }
    } else if muted && g.page == Start {
        c.frame(22, 308, 90, 20, STEEL, INK);
        c.text(31, 315, "M   Ton an", GOLD);
    }
    #[cfg(debug_assertions)]
    g.debug.draw(debug_view(g), c);
}

fn paper(c: &mut Canvas) {
    c.r(424, 46, 211, 278, NIGHT);
    c.frame(418, 40, 211, 279, NIGHT, WOOD);
    c.frame(421, 43, 205, 273, BROWN, 0xbb7449);
    c.r(428, 52, 194, 260, BROWN);
    c.r(429, 50, 192, 259, RULE);
    c.r(426, 48, 195, 259, PAPER);
    c.r(426, 48, 2, 258, WHITE);
    c.r(428, 305, 191, 2, 0xe9d2a7);
    c.r(478, 44, 92, 10, RULE);
    c.frame(478, 37, 92, 15, INK, STEEL);
    c.frame(493, 33, 62, 11, INK, SILVER);
    c.r(500, 36, 48, 4, SLATE);
    c.r(480, 47, 88, 2, LIGHT);
    for x in [485, 562] {
        c.dot(x, 43, 2, INK);
        c.r(x - 1, 43, 3, 1, LIGHT);
    }
    for y in [79, 156, 233] {
        c.dot(429, y, 2, RULE);
        c.dot(429, y, 1, BROWN);
    }
}
fn title(c: &mut Canvas, text: &str) {
    c.print(X, 63, text, INK, 2);
    c.r(X, 84, R - X, 2, INK);
}
fn lines(c: &mut Canvas, y: i32, labels: &[&str]) {
    for (i, label) in labels.iter().enumerate() {
        c.text(X, y + i as i32 * 13, label, SLATE);
    }
}
fn entry(c: &mut Canvas, y: i32, label: &str, value: &str, col: Ink) {
    c.text(X, y, label, SLATE);
    c.right(R, y, value, col);
}
fn stamp(c: &mut Canvas, y: i32, label: &str, col: Ink) {
    c.frame(X, y, R - X + 1, 19, col, PAPER);
    c.center((X + R) / 2, y + 6, label, col, 1);
}
fn menu(c: &mut Canvas, g: &Game) {
    match g.page {
        Start => {
            // The reception ticket printer doubles as the shift selector.
            c.r(421, 39, 211, 289, NIGHT);
            c.frame(415, 32, 211, 290, INK, SLATE);
            c.frame(420, 37, 201, 280, STEEL, INK);
            c.cross(443, 59, 3, CORAL);
            c.print(465, 52, "Nachtpost", LIGHT, 2);
            c.r(424, 79, 193, 9, NIGHT);
            c.r(427, 82, 187, 1, STEEL);
            c.r(430, 85, 184, 222, PAPER);
            c.r(430, 85, 184, 3, RULE);
            for x in (430..614).step_by(8) {
                c.r(x, 307, 5, 3, PAPER);
            }
            c.text(X, 99, "ST. KLEMM  /  AUFNAHME", WOOD);
            c.right(R, 99, "22.00", RUST);
            c.dash(X, 113, 177, BROWN);
            if let Some(saved) = &g.checkpoint {
                c.text(
                    X,
                    125,
                    if saved.story.is_some() {
                        "Karriere"
                    } else if saved.hard {
                        "Realismus"
                    } else {
                        "Arcade"
                    },
                    TEAL,
                );
                c.right(R, 125, &format!("Nacht {:02}", saved.day), INK);
                let info = if saved.ending().is_some() || saved.lost() && saved.day_complete() {
                    "Schlussbericht öffnen".to_owned()
                } else if let Some(story) = &saved.story {
                    format!("Restschuld   {} €", story.debt)
                } else {
                    format!("Fälle   {}/3     Kasse {} $", saved.cases, saved.cash)
                };
                c.text(X, 143, &info, SLATE);
                c.dash(X, 161, 177, RULE);
            } else {
                c.text(X, 125, "Karriere", RUST);
                c.right(R, 125, "10.000 € Schulden", INK);
                c.text(X, 141, "Drei Fälle. Eine Rate.", SLATE);
                c.dash(X, 157, 177, RULE);
                c.text(X, 176, "Erster Dienst? F1 zum Üben", TEAL);
            }
        }
        Graduated => {
            title(c, "Geschafft!");
            stamp(
                c,
                99,
                match g.lesson {
                    1 => "2 Fälle abgeschlossen",
                    3 => "Schiene sicher fixiert",
                    5 => "Serum verabreicht",
                    6 => "Röntgenbild fertig",
                    7 => "Beide Stellen gekühlt",
                    _ => "Beide Wunden versorgt",
                },
                TEAL,
            );
            if g.lesson == 1 {
                entry(
                    c,
                    134,
                    "Übungshonorar",
                    &format!("{} $", g.c.receipts),
                    TEAL,
                );
                lines(
                    c,
                    156,
                    &[
                        "Im Spiel dauert eine Nacht",
                        "drei Fälle im selben Dienst.",
                        "Im Büro findest du die",
                        "Kasse mit dem Klinikausbau.",
                    ],
                );
            } else {
                lines(
                    c,
                    139,
                    &[
                        "Der Haken bestätigt jeden",
                        "gelungenen Handgriff.",
                        "Mit R holst du das Werkzeug",
                        "zurück an den Start.",
                    ],
                );
            }
            c.text(X, 221, "F1 öffnet die Übungen jederzeit.", TEAL);
        }
        Replace => {
            title(c, "Neuanfang?");
            lines(
                c,
                104,
                &[
                    "Damit ersetzt du den letzten",
                    "Spielstand dieser Klinik.",
                    "",
                    "Der alte Dienstplan landet",
                    "im Aktenvernichter.",
                ],
            );
            stamp(c, 193, "Spielstand ersetzen?", RUST);
        }
        _ => {}
    }
}

fn duty(c: &mut Canvas, g: &Game, p: Vec2) {
    let s = &g.c;
    for (j, (name, points, col, a, b)) in [
        (
            "Pflege",
            s.medical,
            TEAL,
            "Wünsche erfüllen. Ruf stärken.",
            "Korrekt und mind. 70% stabil",
        ),
        (
            "Verwaltung",
            s.admin,
            RUST,
            "Pakete wiegen. Geld verdienen.",
            "Erfolgreich regulär abrechnen",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 106 + j as i32 * 221;
        for i in [68, 125] {
            c.frame(x + i, -2, 14, 100, NIGHT, col);
            c.r(x + i + 4, 0, 2, 96, SILVER);
        }
        let lit = hit(g, p) == Some(j + 1);
        c.r(x + 4, 92, 207, 191, NIGHT);
        c.frame(x, 88, 207, 191, if lit { GOLD } else { INK }, PAPER);
        c.r(x + 3, 91, 201, 37, col);
        c.frame(x + 89, 82, 29, 17, NIGHT, STEEL);
        c.r(x + 94, 86, 19, 3, SILVER);
        c.center(x + 103, 104, name, WHITE, 2);
        if j == 0 {
            c.cross(x + 28, 153, 4, col);
        } else {
            c.frame(x + 16, 141, 25, 24, INK, TEAL);
            c.center(x + 28, 146, "$", WHITE, 2);
        }
        let tier = Career::tier(points);
        c.text(
            x + 50,
            134,
            &format!("{}  /  {points} P.", Career::title(j == 0, tier)),
            INK,
        );
        if let Some(&next) = Career::THRESHOLDS.get(tier) {
            let left = next - points;
            c.bar(x + 50, 147, 143, points as f32 / next as f32, TEAL, RULE);
            c.text(
                x + 50,
                158,
                &format!("Noch {left} bis {}", Career::title(j == 0, tier + 1)),
                WOOD,
            );
            c.text(
                x + 12,
                173,
                &format!(
                    "Dann +{} $ je Fall{}",
                    Career::PAY[tier + 1],
                    if tier == 0 { " / Mia verfügbar" } else { "" }
                ),
                TEAL,
            );
        } else {
            c.text(x + 50, 152, "Höchster Rang", TEAL);
            c.text(x + 12, 173, "+28 $ je Fall", TEAL);
        }
        c.dash(x + 12, 185, 183, STEEL);
        c.text(x + 12, 194, a, INK);
        c.text(x + 12, 211, &format!("+1  {b}"), TEAL);
    }
    if g.training() {
        caption(
            c,
            308,
            "Übung mit 300 $ Startgeld   /   F1 beendet das Tutorial.",
            MINT,
        );
        caption(
            c,
            39,
            "Erst Pflege wählen. Im zweiten Fall übernimmst du die Verwaltung.",
            GOLD,
        );
        return;
    }
    caption(
        c,
        39,
        &format!(
            "Nacht {:02}    /    {}    /    Dienst wählen",
            s.day,
            if s.story.is_some() {
                "Karriere"
            } else if s.hard {
                "Realismus"
            } else {
                "Arcade"
            }
        ),
        GOLD,
    );
}

fn office(c: &mut Canvas, g: &Game, t: f32) {
    let s = &g.c;
    let n = g.office_choice;
    let trade = if s.story.is_some() && s.heat + s.risk(38 + s.contacts.min(3) * 5) >= 100 {
        "100 Verdacht! Verkauf beendet Karriere.".into()
    } else if s.embargo {
        "Polizei sperrt den Handel bis morgen.".into()
    } else {
        format!(
            "Falsche Wartemarken   +{} Verdacht",
            s.risk(38 + s.contacts.min(3) * 5)
        )
    };
    let wage = if s.levels[4] >= 3 {
        "Lohn bezuschusst."
    } else if s.mia_worked {
        "Lohn für heute schon fällig."
    } else {
        "42 $ je Nacht."
    };
    if n == 1 {
        // A live call on the handset. The fee and suspicion are visible before accepting.
        c.r(190, 29, 270, 287, NIGHT);
        c.frame(185, 24, 270, 287, NIGHT, STEEL);
        c.frame(189, 28, 262, 279, INK, NIGHT);
        c.r(296, 33, 48, 3, SLATE);
        c.dot(355, 34, 2, TEAL);
        c.frame(195, 43, 250, 253, SLATE, INK);
        c.text(205, 54, "Mobilfunk   /   Station 03", MINT);
        for i in 0..4 {
            c.r(414 + i * 5, 60 - i * 2, 3, 2 + i * 2, MINT);
        }
        c.center(320, 82, "Unbekannt", WHITE, 2);
        c.center(
            320,
            106,
            &format!("Schwarzmarkt   /   Stufe {}", s.contacts.min(3) + 1),
            CORAL,
            1,
        );
        for i in 0..43 {
            let a = i as f32 * 0.83;
            let h = if s.deal {
                1
            } else {
                2 + ((a + t * 7.).sin() * (a * 2.7 - t * 3.).cos() * 14.).abs() as i32
            };
            c.r(
                235 + i * 4,
                139 - h,
                2,
                h * 2,
                if s.deal { STEEL } else { MINT },
            );
        }
        c.center(
            320,
            172,
            if s.embargo {
                "Kein Anschluss."
            } else if s.deal {
                "Danke. Bis morgen!"
            } else {
                "Interesse an einem kleinen Geschäft?"
            },
            PAPER,
            1,
        );
        c.center(320, 192, &trade, GOLD, 1);
        c.center(
            320,
            211,
            &format!("Verdacht   {} / {}", s.heat, s.risk_limit()),
            CORAL,
            1,
        );
        return;
    }
    if n == 3 {
        for x in [287, 340] {
            c.frame(x, -2, 13, 64, NIGHT, TEAL);
        }
        c.r(159, 59, 331, 248, NIGHT);
        c.frame(154, 54, 331, 248, SLATE, LIGHT);
        c.r(157, 57, 325, 35, TEAL);
        c.frame(301, 47, 38, 19, INK, STEEL);
        c.center(320, 71, "Personal", WHITE, 2);
        c.frame(174, 106, 81, 106, STEEL, SILVER);
        ward::nurse(c, 214, 166, t, true);
        c.print(271, 112, "Mia", INK, 2);
        c.text(
            271,
            137,
            if s.assistant {
                "Im Dienst"
            } else {
                "Assistenz im OP"
            },
            TEAL,
        );
        c.dash(271, 154, 182, STEEL);
        c.text(271, 164, "Eis bereit. Fängt 1 Glasfehler ab.", SLATE);
        c.text(271, 182, wage, WOOD);
        c.text(271, 198, &format!("Kasse {} $", s.cash), TEAL);
        return;
    }
    c.r(162, 49, 326, 268, NIGHT);
    c.frame(157, 43, 326, 267, NIGHT, STEEL);
    c.frame(162, 47, 316, 258, LIGHT, SLATE);
    c.frame(169, 54, 302, 244, NIGHT, 0x103538);
    for y in (57..168).step_by(4) {
        c.r(171, y, 298, 1, 0x133b3c);
    }
    c.dot(451, 68, 4, MINT);
    c.print(185, 65, "Verwaltung", MINT, 2);
    c.dash(184, 88, 270, SEA);
    let status = format!(
        "Kasse {} $    Verdacht {} / {}",
        s.cash,
        s.heat,
        s.risk_limit()
    );
    c.text(185, 98, &status, GOLD);
    let rows = [trade.as_str(), "Mia schützt die Wunde und reicht Eis."];
    for (i, str) in rows.iter().enumerate() {
        c.text(
            185,
            119 + i as i32 * 15,
            str,
            if i == 0 { CORAL } else { LIGHT },
        );
    }
}
fn diagnosis(c: &mut Canvas, g: &Game) {
    if let Some(task) = g.special() {
        let (label, hint, color) = match task {
            Task::Seal => (
                "Offene Naht",
                "Drei Klammern oder zwei schnelle Pflaster?",
                GOLD,
            ),
            Task::Cool => (
                "Wärmesignal",
                "Blaues Signal   /   Kühlpack wählen",
                0x71cee8,
            ),
            _ => (
                "Serummangel",
                "Violettes Signal   /   Serum wählen",
                0xd299ee,
            ),
        };
        c.frame(139, 65, 363, 215, SILVER, INK);
        c.text(163, 84, g.patient().name, MINT);
        c.right(
            475,
            84,
            if g.express {
                "Eillabor"
            } else if g.survey.is_some() {
                "Vollbefund"
            } else {
                "Kurzbefund"
            },
            GOLD,
        );
        c.center(320, 114, label, color, 2);
        for j in 0..3 {
            let x = 280 + j * 40;
            if task == Task::Seal {
                c.r(x - 3, 146, 6, 9, color);
                c.r(x - 3, 167, 6, 9, color);
            } else {
                c.dot(x, 161, 9, color);
                c.cross(x, 161, 2, INK);
            }
        }
        c.center(320, 196, hint, PAPER, 1);
        let detail = if task == Task::Cool && (g.survey.is_some() || g.c.assistant) {
            "Doppelpack bereit. Beide Stellen direkt kühlen."
        } else if g.survey.is_some() {
            "Zweite Messung sichert einen Stoß ab."
        } else {
            "Kein zusätzlicher Stoßschutz."
        };
        c.center(320, 212, detail, MINT, 1);
        return;
    }
    let h = g.patient();
    c.r(144, 70, 363, 215, NIGHT);
    c.frame(139, 65, 363, 215, INK, SILVER);
    c.frame(144, 70, 353, 205, SLATE, INK);
    c.text(163, 84, h.name, MINT);
    c.right(
        475,
        84,
        if g.scanned {
            if g.training() && g.c.cases == 1 {
                "Befund liegt vor"
            } else if g.xray {
                "Röntgenbild"
            } else {
                "Sondenbefund"
            }
        } else {
            "Ohne Untersuchung"
        },
        GOLD,
    );
    c.dash(163, 98, 315, STEEL);
    c.frame(162, 110, 117, 82, STEEL, NIGHT);
    for i in 1..8 {
        c.r(162 + i * 14, 112, 1, 78, INK);
    }
    let scan = g.roll(1, &[50, 30, 20]);
    let offset = if h.shard { 0 } else { [0, -14, 14][scan] };
    if g.scanned {
        for y in [143, 162] {
            for x in [180, 260] {
                c.dot(x, y, 7, SILVER);
                c.dot(x, y, 4, SLATE);
            }
            c.r(181, y - 4, 79, 8, SILVER);
            c.r(183, y - 2, 76, 4, STEEL);
        }
        if h.shard {
            for (x, y) in [(199 + offset, 125), (229 + offset, 177)] {
                c.ring(x, y, 8, GOLD);
                c.line(x - 2, y + 3, x + 2, y - 3, WHITE);
                c.line(x, y + 3, x + 2, y - 2, WHITE);
            }
        } else {
            for i in 0..5 {
                c.line(212 + offset + i, 169, 226 + offset + i, 135, NIGHT);
            }
            c.ring(221 + offset, 152, 20, CORAL);
        }
    } else {
        c.center(220, 139, "?", SILVER, 3);
    }
    for (i, line) in rooms::wrap(h.complaint, 30).iter().enumerate() {
        c.text(291, 115 + i as i32 * 11, line, PAPER);
    }
    let (a, b) = if !g.scanned {
        ("Nur die Aussage liegt vor.", "Wähle die Diagnose.")
    } else if h.shard {
        (
            [
                "Zwei Einschlüsse.",
                "Zwei helle Glassignale.",
                "Zwei glitzernde Splitter.",
            ][scan],
            "Knochen durchgehend.",
        )
    } else {
        (
            [
                "Knochenlinie unterbrochen.",
                "Bruchlinie links.",
                "Bruchlinie rechts.",
            ][scan],
            "Keine Einschlüsse.",
        )
    };
    c.text(291, 155, a, MINT);
    c.text(291, 172, b, MINT);
    c.center(
        320,
        207,
        if !g.training() {
            "Fehldiagnose kostet Ruf und 32 $"
        } else if h.shard {
            "Glas ist ein Fremdkörper."
        } else {
            "Der Bruch ist eine Fraktur."
        },
        GOLD,
        1,
    );
}

fn grade_style(grade: &str) -> (Ink, Ink, &'static str) {
    match grade {
        "A+" => (0x44f07a, 0x113823, "MEGA!"),
        "A" => (MINT, 0x133830, "TOP!"),
        "B" => (TEAL, 0x122d34, "GUT!"),
        "C" => (GOLD, 0x362b12, "OKAY"),
        "D" => (CORAL, 0x3b1f1c, "KNAPP"),
        _ => (RUST, 0x3d1717, "OHJE"),
    }
}

fn grade_stamp(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, grade: &str, praise: &str, t: f32) {
    let (fg, bg, _) = grade_style(grade);
    let top = matches!(grade, "A+" | "A");
    let pulse = (t * 6.).sin();
    let y = y + i32::from(top && pulse > 0.);
    let border = if top && pulse > 0.5 { 0x8dffb0 } else { fg };
    c.frame(x, y, w, h, border, bg);
    c.frame(x + 1, y + 1, w - 2, h - 2, border, bg);
    c.print(x + 8, y + (h - 14) / 2, grade, fg, 2);
    c.text(x + 43, y + (h - 7) / 2, praise, fg);
    if top {
        for (i, (sx, sy)) in [(x + 4, y + 4), (x + w - 5, y + 4),
            (x + 4, y + h - 5), (x + w - 5, y + h - 5)].into_iter().enumerate() {
            c.cross(sx, sy, if (t * 5. + i as f32 * 1.7).sin() > 0. { 1 } else { 0 }, border);
        }
    }
}

fn animated_bar(c: &mut Canvas, x: i32, y: i32, w: i32, ratio: f32, fill: Ink, bg: Ink, shimmer: bool, t: f32) {
    c.frame(x, y, w, 9, STEEL, bg);
    let filled = ((w - 2) as f32 * ratio.clamp(0., 1.)).round() as i32;
    c.r(x + 1, y + 1, filled, 7, fill);
    if shimmer && filled > 0 {
        let at = (t * 35.).rem_euclid((filled + 8) as f32) as i32 - 8;
        let left = at.max(0);
        let right = (at + 8).min(filled);
        if right > left { c.r(x + 1 + left, y + 2, right - left, 2, 0x8dffb0); }
    }
}

fn bill(c: &mut Canvas, g: &Game, p: Vec2, t: f32) {
    let sat = g.satisfaction();
    let grade = if g.failed { "F" } else if sat >= 95 { "A+" } else if sat >= 85 { "A" }
        else if sat >= 75 { "B" } else if sat >= 65 { "C" } else { "D" };
    let n = hit(g, p).filter(|n| (1..=4).contains(n)).unwrap_or(1);
    let next = g.invoice(n);
    let mut forecast = next.clone();
    if next.ending().is_none() {
        forecast.finish_day();
    }
    let danger = next.ending().is_some() || (next.day_complete() && forecast.lost());
    let audit = forecast.fines > 0;
    let complaint = next.complaints > g.c.complaints;
    c.r(57, 42, 536, 272, NIGHT);
    c.frame(52, 37, 536, 272, STEEL, INK);
    c.frame(66, 48, 249, 250, WOOD, PAPER);
    for j in 0..34 {
        c.r(68 + j * 7, 296, 4, 2, WOOD);
    }
    c.print(80, 60, "Rechnung", INK, 2);
    c.right(300, 65, g.patient().name, WOOD);
    c.dash(80, 84, 219, RULE);
    let grant = next.progress.grant() - g.c.progress.grant();
    let entries = g.charges().into_iter().chain([
        ("Nachtziel", grant),
        ("Zusatzhonorar", next.cash - g.c.cash - g.fee() - grant),
    ]);
    let mut y = 92;
    if g.failed {
        c.text(80, y, "Übergabe ohne Honorar", RUST);
    } else {
        for (label, v) in entries {
            if v == 0 {
                continue;
            }
            c.text(80, y, label, INK);
            c.right(299, y, &format!("{v:+} $"), if v < 0 { RUST } else { TEAL });
            y += 10;
        }
    }
    c.text(80, 190, "Prämien schon bezahlt", TEAL);
    c.right(
        299,
        190,
        &format!(
            "+{} $",
            g.bonus()
                + if g.c.paid & 2 != 0 {
                    g.service_pay()
                } else {
                    0
                }
        ),
        TEAL,
    );
    c.dash(80, 202, 219, RULE);
    c.text(80, 211, "Zahlung jetzt", INK);
    c.right(299, 211, &format!("+{} $", next.cash - g.c.cash),
        if next.cash - g.c.cash >= 150 { 0x44f07a } else { TEAL });
    let paid = if g.express {
        g.express_cost()
    } else if g.xray {
        g.xray_cost()
    } else if g.scanned && !(g.training() && g.c.cases == 1) {
        g.scan_cost()
    } else {
        0
    };
    c.text(80, 226, "Untersuchung schon bezahlt", SLATE);
    c.right(299, 226, &format!("{} $", -paid), SLATE);
    c.text(
        80,
        247,
        &format!("Zufriedenheit  {} / 100", sat),
        if sat >= 90 { 0x44f07a } else { INK },
    );
    animated_bar(c,
        80,
        261,
        218,
        sat as f32 / 100.,
        if sat >= 90 { 0x44f07a } else if sat >= 70 { TEAL } else if sat >= 50 { GOLD } else { CORAL },
        RULE,
        sat >= 90, t,
    );
    if sat == 100 { c.dot(294, 265, 1, if (t * 6.).sin() > 0. { WHITE } else { 0x44f07a }); }
    c.text(
        80,
        276,
        if complaint {
            if n == 3 {
                "Beschwerde wegen Schein-Scan"
            } else {
                "Unter 70   /   Beschwerde"
            }
        } else if g.books_return(n) {
            "Morgen zur Nachsorge   +132 $ Basis"
        } else if g.delegated {
            "Botendienst bezahlt   -18 $"
        } else if g.served {
            "Stationsbonus verbucht"
        } else {
            "Keine neue Beschwerde"
        },
        if complaint { RUST } else { TEAL },
    );
    c.print(
        335,
        56,
        if g.training() {
            "Übungsbeleg"
        } else {
            "Vorschau"
        },
        WHITE,
        2,
    );
    c.text(
        335,
        82,
        if g.training() {
            "Regulär abrechnen anklicken."
        } else {
            if grant > 0 {
                "Nachtziel erreicht   +80 $ und Stern"
            } else if g.qualified(n) {
                "Ein Treffer für das Nachtziel"
            } else {
                "Maus über eine Option bewegen."
            }
        },
        SILVER,
    );
    c.text(
        335,
        100,
        &format!("Kasse {} $    Ruf {:+}", next.cash, next.rep - g.c.rep),
        MINT,
    );
    c.text(
        335,
        116,
        &format!(
            "Verdacht {} > {} / {}",
            g.c.heat,
            next.heat,
            next.risk_limit()
        ),
        if danger || audit { CORAL } else { PAPER },
    );
    grade_stamp(c, 472, 45, 104, 34, grade, grade_style(grade).2, t);
    let last = next.day_complete() || next.rep == 0;
    let limit = next.risk_limit() as f32;
    animated_bar(c,
        473,
        117,
        91,
        next.heat as f32 / limit,
        if danger || audit || next.heat as f32 / limit >= 0.8 {
            if (t * 5.).sin() > 0. { CORAL } else { RUST }
        } else if next.heat as f32 / limit >= 0.5 { GOLD } else { MINT },
        SLATE,
        false, t,
    );
    c.r(
        473 + (g.c.heat as f32 * 90. / limit).min(90.) as i32,
        115,
        1,
        9,
        PAPER,
    );
    let line = if danger && next.story.is_some() {
        "Game Over bei dieser Wahl".into()
    } else if audit {
        format!(
            "{}  -{} $",
            if last { "Strafe" } else { "Strafe droht" },
            forecast.fines
        )
    } else if g.training() {
        (if next.cases == 1 {
            "Danach wechselst du ins Lager."
        } else {
            "Danach öffnest du die Kasse."
        })
        .into()
    } else if next.rank() != g.c.rank() {
        format!("Aufstieg   /   {}", next.rank())
    } else if last {
        format!("Nach Abzügen   {} $", forecast.cash)
    } else {
        format!("Offene Beschwerden   {}", next.complaints)
    };
    c.text(335, 133, &line, if danger || audit { CORAL } else { GOLD });
    if !g.c.active(FUNDS)
        && !g.failed
        && !g.training()
        && g.reward_time <= 0.
        && g.notice_secs <= 0.
    {
        caption(
            c,
            324,
            if g.used == Some(Supply::Film) {
                "Echo-Film verbraucht   /   Vollbefund mit einer Messung und Stoßschutz."
            } else if g.used == Some(Supply::Frost) {
                "Frostkern verbraucht   /   Ohne Umweg zur zweiten Stelle."
            } else if g.closure == Some(Task::Seal) && g.drops > 0 {
                "Glasverlust führte zur Naht. Die Wunde ist jetzt versorgt."
            } else if g.drops == 1 && g.c.assistant {
                "Mia hat die Wunde geschützt. Zwei Pflaster haben gereicht."
            } else if g.books_return(n) {
                "Saubere OP, eigene Nachsorge und regulärer Beleg bringen morgen einen Wiederbesuch."
            } else if g.survey.is_some() {
                "Der Vollbefund hat die Behandlung gegen einen Stoß abgesichert."
            } else {
                "Zufriedenheit steigt durch fehlerfreie Arbeit, Zielprämie und Stationsdienst."
            },
            MINT,
        );
    }
    if !g.failed && !(next.story.is_none() && next.deal && next.heat >= next.risk_limit()) {
        let [base, quality, time, goal, care] = g.satisfaction_parts();
        c.text(
            335,
            148,
            &format!(
                "Basis {base}  OP {quality:+}  Zeit {time:+}  Ziel {goal:+}  Komfort {care:+}"
            ),
            SILVER,
        );
    }
    if next.story.is_none() && next.deal && next.heat >= next.risk_limit() {
        c.text(335, 149, "Polizei sperrt morgen den Handel.", CORAL);
    }
    if !g.training() && !g.failed {
        c.text(
            335,
            162,
            &format!("Provision  +{} Verdacht", g.c.risk(g.rehab().2)),
            PAPER,
        );
        c.text(
            335,
            176,
            &format!("Schein-Scan  +{}   -4 Ruf   Beschwerde", g.c.risk(51)),
            CORAL,
        );
    }
    if g.failed {
        c.text(335, 168, "Der Oberarzt übernimmt.", CORAL);
    }
}

fn ledger(c: &mut Canvas, g: &Game, p: Vec2, t: f32) {
    let s = &g.c;
    let done = g.page == Report;
    let mut final_day = s.clone();
    if !done {
        final_day.finish_day();
    }
    let heat = final_day.audit_heat;
    let fine = final_day.fines;
    // A forecast includes the full amount due, even if current funds fall short.
    let rate = if done {
        final_day.story.as_ref().map_or(0, |v| v.installment)
    } else {
        s.story.as_ref().map_or(0, |v| v.debt.min(100))
    };
    let closing = final_day.cash
        - if !done && final_day.story.as_ref().is_some_and(|v| v.missed) {
            rate
        } else {
            0
        };
    let rate = rate + s.progress.extra;
    let net = if done {
        s.net()
    } else {
        s.receipts - s.expenses - s.bills() - fine - rate
    };
    // Open cash book with the left page reserved for reconciled entries.
    c.r(47, 32, 556, 282, NIGHT);
    c.frame(40, 25, 560, 282, BROWN, WOOD);
    c.frame(47, 31, 270, 269, BROWN, PAPER);
    c.frame(323, 31, 270, 269, BROWN, LIGHT);
    for y in (46..290).step_by(30) {
        c.frame(311, y, 18, 6, NIGHT, STEEL);
        c.r(313, y + 1, 13, 1, WHITE);
    }
    c.print(
        62,
        43,
        if done { "Nachtbilanz" } else { "Schichtkasse" },
        INK,
        2,
    );
    c.right(303, 47, &format!("Nacht {}", s.day), WOOD);
    c.dash(61, 66, 241, RULE);

    let start = closing - net;
    let cases_income = s.receipts - s.market - s.story.as_ref().map_or(0, |v| v.earnings());
    let trade_income = s.market + s.story.as_ref().map_or(0, |v| v.earnings());

    let var_rows: Vec<_> = [
        ("Zu Schichtbeginn", start, true, false),
        ("Fälle und Prämien", cases_income, true, true),
        (
            if s.story.is_some() {
                "Handel + Aufträge"
            } else {
                "Markenverkauf"
            },
            trade_income,
            false,
            true,
        ),
        ("Befunde / Lager / Bote", -s.supplies(), false, true),
        ("Reparaturen", -s.repairs, false, true),
        ("Investitionen", -s.investment, false, true),
        ("Erstattungen", -s.refunds, false, true),
    ]
    .into_iter()
    .filter(|&(_, v, keep, _)| keep || v != 0)
    .collect();

    let fix_rows: Vec<_> = [
        ("Miete", -s.rent(), true),
        ("Gehälter", -s.wages(), true),
        (
            if s.story.is_some() {
                "Strafe + Tilgung"
            } else {
                "Strafe"
            },
            -fine - rate,
            fine > 0 || rate > 0,
        ),
    ]
    .into_iter()
    .filter(|&(_, v, keep)| keep || v != 0)
    .collect();

    let step = if var_rows.len() > 5 { 13 } else { 15 };
    let mut y = 76;
    for (label, v, _, is_delta) in var_rows {
        c.text(62, y, label, if is_delta { SLATE } else { INK });
        let text = if is_delta {
            format!("{v:+} $")
        } else {
            format!("{v} $")
        };
        let col = if !is_delta {
            if v < 0 { RUST } else { INK }
        } else if v < 0 {
            RUST
        } else if v == 0 {
            STEEL
        } else {
            TEAL
        };
        c.right(302, y, &text, col);
        y += step;
    }

    c.r(61, y + 3, 242, 15, RULE);
    c.text(
        67,
        y + 7,
        if done {
            "Bei Schichtende abgezogen"
        } else {
            "Prognose ohne weitere Einnahmen"
        },
        WOOD,
    );
    y += 22;

    for (label, v, _) in fix_rows {
        c.text(62, y, label, SLATE);
        c.right(302, y, &format!("{v:+} $"), if v < 0 { RUST } else { STEEL });
        y += step;
    }

    c.dash(61, 229, 240, WOOD);
    let net_col = if net >= 0 { TEAL } else { RUST };
    c.frame(61, 235, 242, 18, net_col, PAPER);
    if done && !s.lost() && !g.training() && net >= 150 {
        c.frame(61, 235, 242, 18, if (t * 3.).sin() > 0. { 0x44f07a } else { TEAL }, PAPER);
    }
    c.text(
        67,
        241,
        if done {
            if net >= 0 { "Gewinn" } else { "Verlust" }
        } else {
            "Prognose Saldo"
        },
        INK,
    );
    c.right(296, 241, &format!("{net:+} $"), net_col);

    c.text(62, 260, "Kasse bei Schluss", INK);
    c.right(
        302,
        260,
        &format!("{closing} $"),
        if closing < 0 { RUST } else { INK },
    );

    c.text(
        62,
        282,
        &if let Some(v) = &s.story {
            format!("Tilgung -{} €   /   Rest {} €", rate, v.debt)
        } else {
            format!("Mia   /   {} $ im Lohn enthalten", s.wages() - 125)
        },
        WOOD,
    );

    c.print(
        341,
        44,
        if done {
            if s.lost() {
                "Geschlossen"
            } else {
                "Feierabend"
            }
        } else {
            "Klinikausbau"
        },
        INK,
        2,
    );
    if done && !s.lost() && !g.training() {
        let grade = if s.complaints == 0 && s.successes >= 3 && s.progress.hits == 2 && net >= 150 {
            "A+"
        } else if s.complaints == 0 && net > 0 && s.successes >= 3 {
            "A"
        } else if net >= 0 && s.complaints <= 1 {
            "B"
        } else if net >= -50 && s.complaints <= 1 {
            "C"
        } else {
            "D"
        };
        grade_stamp(c, 492, 37, 92, 29, grade, grade_style(grade).2, t);
    } else if done && s.lost() {
        grade_stamp(c, 492, 37, 92, 29, "F", "OHJE", t);
    }
    c.text(
        341,
        70,
        &format!(
            "Kasse {} $    Ruf {}    Verdacht {}/{}",
            s.cash,
            s.rep,
            if done { s.heat } else { heat },
            s.risk_limit()
        ),
        INK,
    );
    if done && !s.lost() && !g.training() {
        c.dash(340, 85, 236, STEEL);
        c.text(341, 96, s.objective().0, TEAL);
        c.right(
            576,
            96,
            &format!("{}/2    +{} $", s.progress.hits, s.progress.grant()),
            INK,
        );
        animated_bar(c, 341, 110, 235, s.progress.hits as f32 / 2.,
            if s.progress.hits >= 2 { 0x44f07a } else if s.progress.hits == 1 { GOLD } else { STEEL },
            RULE, s.progress.hits >= 2, t);
        c.text(
            341,
            123,
            &format!("{} versorgt    {} Beschwerden", s.successes, s.complaints),
            SLATE,
        );
        if let Some(story) = &s.story {
            for i in 0..2 {
                let ok = story.done & (1 << i) != 0;
                let x = 341 + i as i32 * 122;
                let delta = if ok {
                    " +15"
                } else if story.accepted & (1 << i) != 0 {
                    " -5"
                } else {
                    ""
                };
                c.text(
                    x,
                    144,
                    &format!(
                        "{}  {}{delta}",
                        if i == 0 { "Vers." } else { "Mafia" },
                        story.standing[i]
                    ),
                    if ok { TEAL } else { RUST },
                );
                animated_bar(c,
                    x,
                    157,
                    110,
                    story.standing[i] as f32 / 100.,
                    if story.standing[i] >= 60 { 0x44f07a }
                    else if story.standing[i] >= 35 { GOLD }
                    else if story.standing[i] < 30 && (t * 5.).sin() < 0. { RUST } else { CORAL },
                    RULE,
                    story.standing[i] >= 60, t,
                );
            }
            c.text(341, 177, "Schulden getilgt", WOOD);
            c.right(576, 177, &format!("{} / 10.000 €", 10000 - story.debt), INK);
            animated_bar(c, 341, 190, 235, 1. - story.debt as f32 / 10000.,
                0x44f07a, RULE, story.debt < 10000, t);
        } else {
            c.text(
                341,
                145,
                s.inspection(heat),
                if fine > 0 { RUST } else { TEAL },
            );
            c.text(
                341,
                169,
                &format!("Strafe {} $    Verdacht jetzt {}", fine, s.heat),
                SLATE,
            );
            animated_bar(c,
                341,
                188,
                235,
                s.heat as f32 / s.risk_limit() as f32,
                RUST,
                RULE,
                false, t,
            );
        }
        let next = if let Some(patient) = g.tomorrow() {
            format!("Nachsorge   /   {patient}")
        } else {
            format!(
                "Morgen   /   {}",
                if s.care { "Pflege" } else { "Verwaltung" }
            )
        };
        c.text(341, 209, &next, INK);
        let stars = s.progress.stars;
        c.cross(581, 212, if (t * 4.).sin() > 0. { 2 } else { 1 }, GOLD);
        c.right(
            576,
            209,
            &format!("{stars} {}", if stars == 1 { "Stern" } else { "Sterne" }),
            WOOD,
        );
    } else if done {
        c.dash(340, 92, 233, STEEL);
        c.text(
            341,
            107,
            &format!(
                "{} von {} versorgt    /    {}",
                s.successes,
                s.cases,
                s.rank()
            ),
            TEAL,
        );
        c.text(
            341,
            126,
            &format!(
                "Beschwerden   {} offen    {} geklärt",
                s.complaints, s.resolved
            ),
            SLATE,
        );
        if let Some(v) = &s.story {
            c.frame(339, 148, 237, 62, TEAL, PAPER);
            for (i, label) in ["Vers.", "Mafia"].iter().enumerate() {
                let ok = v.done & (1 << i) != 0;
                c.text(
                    351,
                    161 + i as i32 * 23,
                    &format!(
                        "{label}   {}   /   Ruf {}",
                        if ok {
                            "erfüllt +15"
                        } else if v.accepted & (1 << i) != 0 {
                            "offen -5"
                        } else {
                            "frei"
                        },
                        v.standing[i]
                    ),
                    if ok { TEAL } else { RUST },
                );
            }
        } else {
            let col = if fine > 0 { RUST } else { TEAL };
            c.frame(339, 148, 237, 62, col, PAPER);
            c.center(457, 160, s.inspection(heat), col, 1);
            let consequence = if heat >= s.risk_limit() {
                format!("-{fine} $   /   Ruf -17   /   Verdacht 22")
            } else if fine > 0 {
                format!("{} mal 25 $ Strafe", s.complaints)
            } else {
                format!("Keine Strafe    /    Verdacht jetzt {}", s.heat)
            };
            c.center(457, 183, &consequence, col, 1);
        }
        c.center(
            457,
            228,
            if s.rep == 0 {
                "Ruf ruiniert"
            } else if s.cash < 0 {
                "Kasse leer"
            } else if g.training() {
                "Beide Dienste abgeschlossen."
            } else if s.deal && heat >= s.risk_limit() {
                "Nächste Nacht kein Markenverkauf."
            } else {
                "Nächster Dienst frei wählbar."
            },
            if s.lost() { RUST } else { TEAL },
            1,
        );
        } else {
        let total_levels: u8 = s.levels.iter().sum();
        let header = if g.training() {
            "Einen Ausbau wählen".to_owned()
        } else if s.levels[2] == 0 {
            format!("Ausgebaut: {total_levels}/15  (auch Werkstatt 168 $)")
        } else {
            format!("Ausgebaut: {total_levels}/15  /  5 Abteilungen")
        };
        c.text(341, 88, &header, TEAL);
        c.text(342, 129, s.offer(0).2, INK);
        c.text(342, 173, s.offer(1).2, INK);
        c.dash(340, 188, 234, STEEL);
        c.text(
            342,
            197,
            &format!("Beschwerden   {} offen", s.complaints),
            if s.complaints > 0 { RUST } else { SLATE },
        );
        c.text(342, 238, "Je Klärung   +3 Ruf   -12 Verdacht", INK);
        let tip = match hit(g, p) {
            Some(1 | 2) if g.training() && s.built() => {
                "Ausbau erledigt. Im Büro die Nacht abschließen.".into()
            }
            Some(1 | 2) => {
                let (_, cost, _) = s.offer(hit(g, p).unwrap() - 1);
                if cost == 0 {
                    "Schon gebaut. Der Vorteil bleibt für alle Nächte.".into()
                } else if s.cash < cost {
                    "Dafür reicht die Kasse noch nicht.".into()
                } else {
                    format!(
                        "Nach dem Kauf bleiben {} $. Lohn und Miete sind noch fällig.",
                        s.cash - cost
                    )
                }
            }
            Some(3) => "Unter 70 Zufriedenheit oder bei Schein-Scan kommt eine Beschwerde.".into(),
            _ if g.training() => {
                "Kaufe einen Ausbau. Links siehst du die Kosten und das Geld nach Schichtende."
                    .into()
            }
            _ if heat >= s.risk_limit() => format!(
                "{}   /   Bis Feierabend Verdacht unter {} senken!",
                s.inspection(heat),
                s.risk_limit()
            ),
            _ if s.story.is_some() => {
                "100 € Rate nach Löhnen und Strafen. Bei 100 Verdacht schließt die Klinik sofort."
                    .into()
            }
            _ => "Ab 2 offenen Beschwerden je 25 $ Strafe. Zu hoher Verdacht kostet mehr.".into(),
        };
        if g.notice_secs <= 0. && !g.save_error {
            caption(c, 324, &tip, GOLD);
        }
    }
}

fn work(c: &mut Canvas, g: &Game, p: Vec2, t: f32) {
    let b = g.table.as_ref().unwrap();
    let hint = coach::current(b);
    c.r(0, 0, 640, 360, 0x203e49);
    for x in (0..640).step_by(35) {
        c.r(x, 0, 1, 360, SLATE);
    }
    for y in (0..360).step_by(26) {
        c.r(0, y, 640, 1, SLATE);
    }
    c.r(118, 62, 414, 264, NIGHT);
    c.frame(120, 310, 399, 34, NIGHT, INK);
    theatre::theatre(
        &mut c.offset(SHIFT.x as i32, SHIFT.y as i32),
        b,
        world_cursor(g, p),
        t,
        g,
    );
    c.frame(119, 4, 400, 46, NIGHT, STEEL);
    c.frame(122, 7, 394, 40, SLATE, PAPER);
    coach::icon(c, 129, 10, hint.gesture, t);
    c.text(
        171,
        13,
        if b.broken {
            "Werkzeug kaputt"
        } else {
            hint.action
        },
        INK,
    );
    c.text(
        171,
        30,
        if b.broken {
            "R für Ersatz"
        } else {
            if b.task == Task::Inject && b.ready() {
                "Leertaste halten"
            } else {
                hint.button()
            }
        },
        TEAL,
    );
    c.r(306, 11, 1, 31, RULE);
    let lines = if b.broken {
        [
            "Ersatz am Monitor anklicken.",
            "Deine Schritte bleiben erhalten.",
        ]
    } else {
        hint.lines
    };
    for (i, str) in lines.iter().enumerate() {
        c.text(315, 13 + i as i32 * 17, str, SLATE);
    }
    c.frame(51, 128, 9, 232, NIGHT, STEEL);
    c.frame(5, 63, 101, 168, NIGHT, STEEL);
    c.frame(8, 66, 95, 162, SILVER, SLATE);
    c.frame(12, 70, 87, 154, NIGHT, INK);
    c.center(55, 80, g.patient().name, WHITE, 1);
    c.center(
        55,
        95,
        if g.vip() {
            "VIP"
        } else if g.patient().sensitive {
            "Sensibel"
        } else {
            if g.leg() { "Bein" } else { "Arm" }
        },
        GOLD,
        1,
    );
    c.r(15, 109, 80, 27, NIGHT);
    let wave = [
        0, 0, 1, 1, 0, -1, -3, 3, 9, 5, -6, -3, 0, 0, 1, 2, 3, 2, 1, 0,
    ];
    let mut last = 122;
    let col = if g.hp >= 60 { MINT } else { CORAL };
    for i in 0..78 {
        let y = 122 - wave.get((i + (t * 41.) as usize) % 41).unwrap_or(&0);
        c.line(16 + i as i32, last, 17 + i as i32, y, col);
        last = y;
    }
    c.center(55, 144, &format!("{}% stabil", g.hp), col, 1);
    c.dash(18, 161, 74, STEEL);
    c.center(
        55,
        175,
        if g.training() {
            "Übung"
        } else if b.started {
            "Zeit"
        } else {
            "Zeit ab Griff"
        },
        PAPER,
        1,
    );
    if g.training() {
        c.center(55, 196, "Ohne Limit", MINT, 1);
    } else {
        c.center(
            55,
            196,
            &format!("{}/{} S", g.seconds as i32, g.limit()),
            if g.overtime() { CORAL } else { MINT },
            1,
        );
    }
    if !g.training() && !g.shadow {
        if g.shield > 0 {
            c.center(55, 212, &format!("Schutz x{}", g.shield), MINT, 1);
        }
        let lines = rooms::wrap(g.goal_text(), 14);
        c.frame(5, 242, 101, 48 + lines.len() as i32 * 12, STEEL, INK);
        c.center(55, 250, "Bonus +12 $", GOLD, 1);
        c.center(
            55,
            271 + 12 * lines.len() as i32,
            &g.bonus_status(),
            MINT,
            1,
        );
        for (i, line) in lines.iter().enumerate() {
            c.center(55, 268 + i as i32 * 12, line, LIGHT, 1);
        }
    }
    c.frame(583, 0, 9, 126, NIGHT, STEEL);
    c.frame(540, 54, 90, 54, NIGHT, SLATE);
    c.center(
        585,
        64,
        match b.task {
            Task::Seal => "Klammer",
            Task::Probe => "Sonde",
            Task::Patch => "Pflaster",
            Task::Align => "Schiene",
            Task::Extract => "Pinzette",
            Task::Press => "Presse",
            Task::Xray => "Röntgen",
            Task::Inject => "Spritze",
            Task::Cool => "Kühlpack",
        },
        PAPER,
        1,
    );
    if b.task == Task::Xray {
        c.center(
            585,
            85,
            if b.reverse_scan() {
                "Nach links"
            } else {
                "Nach rechts"
            },
            MINT,
            1,
        );
    } else if b.task == Task::Inject {
        c.center(
            585,
            80,
            if b.completed[0] {
                "2  Ziel"
            } else {
                if b.shadow { "1  Nulllicht" } else { "1  Serum" }
            },
            MINT,
            1,
        );
    } else if b.task == Task::Seal {
        c.center(585, 80, &format!("{} von 3", b.count()), MINT, 1);
    } else if b.needs_ice {
        c.center(585, 80, "Zum Eis", GOLD, 1);
    } else if b.task != Task::Align {
        c.center(585, 80, &format!("{} von 2", b.count()), MINT, 1);
    } else {
        c.center(585, 80, "Q / E drehen", MINT, 1);
    }
    if b.task != Task::Xray {
        coach::lens(c, b, SHIFT, g.prefs.zoom);
    }
    plate(c, p, 538, 232, 94, 22, "H   Hilfe");
    c.frame(
        538,
        294,
        94,
        20,
        if Button(538, 294, 94, 20).contains(p) || b.broken {
            GOLD
        } else {
            NIGHT
        },
        INK,
    );
    c.center(585, 301, "R   Ersatz", GOLD, 1);
    let value = match b.task {
        Task::Extract if b.attached.is_some() => {
            if b.in_bin() {
                1.
            } else {
                0.55
            }
        }
        Task::Extract => b.pick_up,
        Task::Patch => {
            if b.patch_ready() {
                1.
            } else {
                0.
            }
        }
        Task::Seal => b.count() as f32 / 3.,
        Task::Press => b.load,
        _ => b.progress,
    };

    if b.task != Task::Xray {
        c.bar(548, 95, 74, value, MINT, INK);
    }
    if b.task == Task::Extract && g.c.seed != 0 {
        let msg = if g.c.assistant && g.drops == 0 {
            "Mia bereit"
        } else if g.drops > u8::from(g.c.assistant) {
            "Naht nötig"
        } else {
            "Glas sichern"
        };
        c.center(585, 326, msg, GOLD, 1);
    }
    if b.film {
        c.center(585, 326, "Echo-Film", MINT, 1);
    }
    if b.task == Task::Cool && b.double_pack {
        c.center(
            585,
            326,
            if g.survey.is_some() {
                "Vollbefund"
            } else {
                if g.c.assistant {
                    "Mia kühlt"
                } else {
                    "Frostkern"
                }
            },
            MINT,
            1,
        );
    }
    if b.broken {
        let pos = b.pos() + SHIFT;
        let progress = ((b.elapsed - b.breaking_time) * 2.5).clamp(0., 1.);
        for i in 0..12 {
            let d = Vec2::from_angle(i as f32 * 2.42);
            let xy = pos + d * (9. + (10. + (i % 4) as f32 * 6.) * progress);
            c.frame(
                xy.x as i32,
                xy.y as i32,
                6,
                5,
                NIGHT,
                if i % 3 == 0 { CORAL } else { SILVER },
            );
        }
        let x = pos.x as i32;
        let y = pos.y as i32;
        c.line(x - 7, y - 14, x + 2, y, INK);
        c.line(x + 2, y, x - 5, y, INK);
        c.line(x - 5, y, x + 7, y + 14, INK);
        c.frame(201, 162, 238, 37, NIGHT, RUST);
        c.center(320, 170, "Werkzeug zerbrochen", WHITE, 1);
        c.center(320, 184, "R   Ersatz ohne Fortschrittsverlust", PAPER, 1);
    }
}
fn upgrade(c: &mut Canvas, g: &Game, p: Vec2) {
    c.r(51, 26, 548, 287, NIGHT);
    c.frame(46, 21, 548, 287, WOOD, PAPER);
    c.r(51, 26, 538, 40, TEAL);
    c.print(66, 39, "Bauplan", WHITE, 2);
    c.right(
        569,
        43,
        &format!("Dauerhaft   /   Kasse {} $", g.c.cash),
        MINT,
    );
    for i in 0..5 {
        let (name, price, benefit) = g.c.offer(i);
        let y = 76 + i as i32 * 38;
        let level = g.c.levels[i];
        let lit = hit(g, p) == Some(i + 1);
        if lit {
            c.r(55, y - 5, 528, 35, 0xf6d88c);
        }
        for j in 0..3 {
            c.frame(
                66 + j * 9,
                y + 8 - j * 4,
                7,
                9 + j * 4,
                INK,
                if j < level as i32 { TEAL } else { RULE },
            );
        }
        c.text(104, y, &format!("{name}    {level}/3"), INK);
        c.text(104, y + 14, benefit, if price == 0 { TEAL } else { SLATE });
        c.dash(61, y + 31, 516, RULE);
    }
    let tip = hit(g, p)
        .filter(|n| *n <= 5)
        .map(|n| g.c.offer(n - 1))
        .map(|(_, price, _)| {
            if price == 0 {
                "Voll ausgebaut".into()
            } else if price > g.c.cash {
                format!("Es fehlen {} $", price - g.c.cash)
            } else {
                format!("Danach {} $ vor Fixkosten", g.c.cash - price)
            }
        })
        .unwrap_or_else(|| "Klick kauft die nächste Stufe.".into());
    c.text(66, 278, &tip, WOOD);
}
fn award(c: &mut Canvas, g: &Game) {
    let promotion = g.promotion > 0.;
    let timer = if promotion {
        g.promotion
    } else {
        g.reward_time
    };
    if timer <= 0. {
        return;
    }
    let y = 326 + ((0.25 - timer).max(0.) * 120.) as i32;
    let msg = if promotion {
        format!(
            "Aufstieg   /   {}   /   +{} $ je Fall",
            g.c.rank(),
            g.c.rank_pay()
        )
    } else {
        if g.reward == GRANT {
            format!("Nachtziel    +{GRANT} $    /    +1 Stern")
        } else if REWARD.contains(&g.reward) && g.c.story.is_some() {
            format!("Auftrag erfüllt    +{} €    /    +15 Ruf", g.reward)
        } else {
            format!("Prämie  +{} $    /    Kasse {} $", g.reward, g.c.cash)
        }
    };
    let w = width(&msg) + 64;
    c.frame(320 - w / 2, y, w, 26, GOLD, INK);
    for side in [-1, 1] {
        let x = 320 + side * (w / 2 - 15);
        c.dot(x, y + 13, 9, WOOD);
        c.dot(x, y + 12, 8, GOLD);
        c.center(x, y + 9, if promotion { "+" } else { "$" }, INK, 1);
        for i in 0..3 {
            let h = ((timer * 29.) as i32 + i * 9) % 26;
            c.cross(
                x + side * (24 + i * 6),
                y + 22 - h,
                1,
                if i == 1 { WHITE } else { GOLD },
            );
        }
    }
    c.center(320, y + 10, &msg, MINT, 1);
}
// Paint directly into the game texture while the filesystem task is outstanding.
pub fn loading(c: &mut Canvas, t: f32, stage: usize, slide: i32) {
    let mut layer = c.offset(-slide, 0);
    let c = &mut layer;
    c.r(0, 0, 640, 360, NIGHT);
    c.r(0, 0, 640, 172, INK);
    for i in 0..55 {
        c.dot(
            i * 73 % 637,
            i * 43 % 148,
            1,
            if (i + (t * 3.) as i32) % 5 == 0 {
                PAPER
            } else {
                STEEL
            },
        );
    }
    c.dot(507, 66, 33, PAPER);
    c.dot(496, 58, 32, INK);
    for i in 0..20 {
        let x = i * 34 - 10;
        let y = 96 + i * 31 % 61;
        c.frame(x, y, 36, 190 - y, NIGHT, SLATE);
        for j in 0..4 {
            for k in 0..2 {
                c.r(
                    x + 7 + k * 14,
                    y + 8 + j * 15,
                    7,
                    9,
                    if (i * 3 + j + k) % 5 == 0 { GOLD } else { INK },
                );
            }
        }
    }
    c.r(0, 183, 640, 100, NIGHT);
    c.frame(216, 82, 208, 120, NIGHT, STEEL);
    c.frame(237, 55, 166, 154, INK, LIGHT);
    c.frame(245, 63, 150, 62, TEAL, INK);
    c.cross(269, 94, 5, CORAL);
    c.print(295, 82, "ST.", MINT, 2);
    c.print(295, 100, "KLEMM", PAPER, 2);
    for i in 0..7 {
        c.frame(
            246 + 22 * i,
            134,
            16,
            24,
            SLATE,
            if i % 3 == 0 { GOLD } else { TEAL },
        );
        c.r(247 + 22 * i, 141, 14, 2, INK);
    }
    c.frame(267, 166, 106, 43, INK, TEAL);
    c.center(320, 174, "Nachtdienst", WHITE, 1);
    c.frame(288, 188, 64, 21, NIGHT, SLATE);
    c.r(319, 189, 2, 20, LIGHT);
    c.r(0, 209, 640, 3, STEEL);
    for i in 0..318 {
        let x = 161 + i;
        let p = (i + (t * 78.) as i32) % 109;
        let y: i32 = match p {
            36..=40 => -4,
            41..=44 => 6,
            45..=47 => -12,
            48..=50 => 8,
            _ => 0,
        };
        c.r(
            x,
            234 + y.min(0),
            1,
            y.abs() + 1,
            if p > 52 { SEA } else { MINT },
        );
    }
    c.center(
        320,
        260,
        [
            "",
            "Spielstand und Einstellungen laden",
            "Klinikdaten bereit",
            "Klinik geöffnet",
        ][stage],
        PAPER,
        1,
    );
    c.frame(160, 280, 320, 11, STEEL, INK);
    c.r(163, 283, 314 * stage as i32 / 3, 5, MINT);
    c.center(
        320,
        316,
        [
            "F1   Beide Dienste im Tutorial ausprobieren",
            "H   Werkzeugbewegungen im Spiel ansehen",
            "Im Büro öffnet die Uhr die Kasse",
        ][(t / 3.) as usize % 3],
        GOLD,
        1,
    );
    c.r(637, 0, 3, 360, TEAL);
}
fn action_tip(g: &Game, focus: Option<usize>) -> Option<String> {
    if g.training() {
        return None;
    }
    let s = &g.c;
    match (g.page, focus) {
        (Lobby, Some(n @ 11..=16)) => {
            let slot = n as i32 - 11;
            let (_, cost) = g.workup(slot);
            let note = match g.file(slot) {
                crate::clinic::TRAUMA => "Schweres Glas. Bei Verlust droht eine Naht.",
                crate::clinic::ECHO => "Beide Signale messen spart den Weg zum Eis.",
                3 if let Some(visit) = g.returning(slot) => visit.case().1,
                _ if g.is_film(slot) => "Röntgen und zwei OP-Schritte.",
                _ if matches!(g.queue_id(slot), 6..=9) => {
                    "Direkt behandeln. Keine Untersuchungskosten."
                }
                _ => "Sonde führen und Befund deuten.",
            };
            Some(format!(
                "{}    /    {}    /    Kasse nach Befund {} $",
                g.name(slot),
                note,
                s.cash - cost
            ))
        }
        (Desk, None)
            if g.parked.is_none()
                && s.stock.expired(s.day) > 0
                && !g.scene().is_some_and(|s| s.dragging()) =>
        {
            Some("Packung abgelaufen. Linke Lagertür öffnen und das rote Kreuz prüfen.".into())
        }
        (Desk, None)
            if g.parked.is_none()
                && s.packed().is_some()
                && !g.scene().is_some_and(|s| s.dragging()) =>
        {
            Some(format!(
                "{} bereit   /   Passende Fälle sind in der Fallwahl markiert.",
                s.packed().unwrap().kind.label()
            ))
        }
        (Desk, Some(6) | None)
            if g.parked.is_none()
                && (focus.is_some()
                    || (!g.scene().is_some_and(|v| v.dragging() || v.damaged())
                        && g.instruction().is_none())) =>
        {
            if s.progress.hits == 2 {
                return Some(s.next_project());
            }
            Some(format!(
                "Nachtziel    {}    {}/2    +{} $ und ein Stern",
                s.objective().1,
                s.progress.hits,
                GRANT
            ))
        }
        (Admission, Some(6)) => Some(
            "Eillabor liefert sofort den Befund. Aufpreis 24 $. Selbst untersuchen spart Geld."
                .into(),
        ),
        (Admission, Some(7)) => Some(
            "Prüfung   /   Korrekt, 90% stabil in 45 s für +65 $. Erneut klicken zum Abwählen."
                .into(),
        ),
        (Admission, _)
            if let Some(lot) = g.c.packed()
                && !g.training() =>
        {
            Some(match lot.kind {
                Supply::Film if !g.is_film(s.cases) && g.order().is_none() => {
                    "Echo-Film geladen. Sonde auf die 1 halten für beide Signale.".into()
                }
                Supply::Frost if g.order().or(g.special()) == Some(Task::Cool) && !s.assistant => {
                    "Frostkern bereit. Ohne Doppelpack übernimmt er die zweite Kühlung.".into()
                }
                _ => format!(
                    "{} bleibt für den nächsten passenden Fall im Lager.",
                    lot.kind.label()
                ),
            })
        }
        (Work, _) if !g.overview && g.table.as_ref().is_some_and(|b| b.film) => Some(
            "Echo-Film aktiv   /   Links auf der 1 halten. Der grüne Ring misst für dich mit."
                .into(),
        ),
        (Work, _)
            if !g.overview
                && g.table
                    .as_ref()
                    .is_some_and(|b| b.quick_probe && !b.completed[0]) =>
        {
            Some(
                "Beide Punkte messen für Stoßschutz. Rechts an Punkt 1 halten für den Kurzbefund."
                    .into(),
            )
        }
        (Work, _) if !g.overview && g.table.as_ref().is_some_and(|b| b.chute && b.count() == 0) => {
            Some(
                "Früher ablegen? Im grünen Trichter lösen. Der Sog zieht das Glas in die Schale."
                    .into(),
            )
        }
        (Work, _) if g.exam && !g.shadow => {
            let label = if g.exam_won() {
                "+65 $ möglich"
            } else {
                "Ziel verpasst. Grundhonorar bleibt."
            };
            Some(format!(
                "Meisterprüfung   /   {} von 45 s    {}% stabil    {}",
                g.seconds as i32, g.hp, label
            ))
        }
        (Station, Some(3)) => Some(
            "Der Bote übernimmt. Zufriedenheit und Dienstvorteil bleiben, keine Stationsprämie."
                .into(),
        ),
        (Station, _) if g.can_book() => Some(
            "Wiederbesuch ab 70 Zufriedenheit. Station selbst erledigen und regulär abrechnen."
                .into(),
        ),
        (Report, _) if !s.lost() => Some(match focus {
            Some(4) if s.story.as_ref().is_some_and(|v| v.debt == s.repayment()) => {
                "Letzte Zahlung. Damit bist du schuldenfrei und gewinnst die Karriere.".into()
            }
            Some(4) => format!(
                "Sondertilgung jetzt. Danach noch {} € verfügbar. Die nächste Rate bleibt fällig.",
                s.cash - s.repayment()
            ),
            Some(1) if s.tomorrow.is_some() => {
                "Nachsorge oder neue Fälle? Im gleichen Dienst die Akten vergleichen.".into()
            }
            Some(1) => {
                "Gleicher Dienst. Direkt zum ersten Fall. Vom OP kommst du zurück ins Büro.".into()
            }
            Some(2) => "Gleicher Dienst. Erst Aufträge prüfen oder investieren.".into(),
            Some(3) => "Vor dem ersten Fall zwischen Pflege und Verwaltung wählen.".into(),
            _ if g.tomorrow().is_some() => format!(
                "{} kommt zur Nachsorge. Morgen in der Fallwahl für 132 $ aufnehmen.",
                g.tomorrow().unwrap()
            ),
            _ => s.next_project(),
        }),
        _ => None,
    }
}
fn projects(c: &mut Canvas, g: &Game, p: Vec2, t: f32) {
    let s = &g.c;
    c.r(41, 28, 567, 289, NIGHT);
    c.frame(35, 22, 567, 289, STEEL, INK);
    c.print(56, 39, "Projekte", PAPER, 2);
    c.right(
        581,
        43,
        &format!("{} Sterne    /    Kasse {} $", s.progress.stars, s.cash),
        GOLD,
    );
    c.dash(55, 64, 525, STEEL);
    c.text(
        56,
        77,
        &format!(
            "Nachtziel   /   {}    {}/2",
            s.objective().1,
            s.progress.hits
        ),
        MINT,
    );
    c.right(580, 77, "+80 $ und Stern", GOLD);
    for (i, &(name, stars, cost, hint)) in PROJECTS.iter().enumerate() {
        let y = 104 + i as i32 * 53;
        if hit(g, p) == Some(i + 1) {
            c.r(47, y - 7, 540, 47, SLATE);
        }
        c.print(56, y, name, if s.progress.has(i) { MINT } else { PAPER }, 2);
        c.text(
            280,
            y + 4,
            &format!(
                "{} $   /   {} Stern{}",
                cost,
                stars,
                if stars > 1 { "e" } else { "" }
            ),
            GOLD,
        );
        c.bar(
            393,
            y + 5,
            48,
            s.progress.stars as f32 / stars as f32,
            GOLD,
            STEEL,
        );
        c.text(56, y + 23, hint, LIGHT);
        c.dash(55, y + 41, 525, STEEL);
    }
    c.text(56, 266, "Letzte Nachtsalden", SILVER);
    c.text(56, 283, "nach allen Abzügen", SILVER);
    c.r(180, 281, 258, 1, STEEL);
    if s.day == 1 {
        c.text(183, 263, "Ab der zweiten Nacht", SILVER);
    }
    let scale = s
        .progress
        .history
        .iter()
        .map(|n| n.abs())
        .max()
        .unwrap_or(0)
        .max(1);
    for (i, n) in s.progress.history.iter().enumerate() {
        let h = (*n as f32 * 17. / scale as f32) as i32;
        let x = 186 + i as i32 * 43;
        c.r(
            x,
            281 - h.max(0),
            25,
            h.abs().max(1),
            if *n > 0 {
                MINT
            } else if *n < 0 {
                CORAL
            } else {
                STEEL
            },
        );
        if p.x >= x as f32
            && p.x < (x + 30) as f32
            && (257.0..304.).contains(&p.y)
            && s.day + i as i32 > 6
        {
            caption(
                c,
                324,
                &format!("Nacht {}    {:+} $", s.day + i as i32 - 6, n),
                GOLD,
            );
            return;
        }
    }
    c.dot(
        179,
        46,
        3,
        if (t * 2.) as i32 % 2 == 0 { GOLD } else { WOOD },
    );
    if g.notice_secs <= 0. {
        caption(c, 324, &s.next_project(), GOLD);
    }
}
