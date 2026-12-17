use crate::{
    coach,
    game::{Game, Page::*},
    pixel::*,
    room::Room,
    rooms,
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
        if g.page == Work {
            a.push(Choice::new(2, "Fall abgeben  /  0 $").risk());
        }
        a.push(Choice::new(3, "Zum Titel"));
        a.push(Choice::new(4, "Tutorial öffnen"));
        return a;
    }
    match g.page {
        Start => {
            let mut a = vec![];
            if let Some(s) = &g.checkpoint {
                a.push(Choice::new(3, format!("Weiter  /  Nacht {}", s.day)));
            }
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
            Choice::new(1, "Fall zum OP"),
            Choice::new(2, "Personal + Geräte"),
            Choice::new(3, "Zur Lobby"),
            Choice::new(
                4,
                if c.complaints > 0 {
                    "Kasse  !"
                } else {
                    "Kasse + Bau"
                },
            ),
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
                2,
                if c.calibrated {
                    "Werkbank kalibriert"
                } else {
                    "Kalibrieren  -145 $"
                },
            )
            .available(!c.calibrated),
            Choice::new(
                3,
                if c.assistant {
                    "Mia entlassen"
                } else if c.can_hire() {
                    "Mia einstellen  -42 $/Nacht"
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
        Admission => vec![
            Choice::new(1, format!("Sonde   -{} $", g.scan_cost())),
            Choice::new(2, "Ohne Befund"),
            Choice::new(3, format!("Röntgen  -{} $", g.scan_cost() + 6)),
            Choice::new(4, "Zum Büro"),
        ],
        Diagnosis => vec![Choice::new(1, "Fremdkörper"), Choice::new(2, "Fraktur")],
        Work => vec![Choice::new(
            7,
            if g.overview { "Zum Tisch" } else { "OP-Raum" },
        )],
        Ledger => {
            let built = g.training() && (c.lounge || c.depot);
            vec![
                Choice::new(
                    1,
                    if c.lounge {
                        "Ruheraum gebaut".into()
                    } else {
                        format!("Ruheraum   -{} $", Game::LOUNGE)
                    },
                )
                .available(!built && !c.lounge && c.cash >= Game::LOUNGE),
                Choice::new(
                    2,
                    if c.depot {
                        "Depot gebaut".into()
                    } else {
                        format!("Depot   -{} $", Game::DEPOT)
                    },
                )
                .available(!built && !c.depot && c.cash >= Game::DEPOT),
                Choice::new(3, format!("Klären   -{} $", crate::career::Career::REFUND))
                    .available(c.complaints > 0 && c.cash >= crate::career::Career::REFUND),
                Choice::new(
                    4,
                    if g.training() {
                        "Zur Nachtbilanz"
                    } else {
                        "Zurück ins Büro"
                    },
                )
                .available(!g.training() || built),
            ]
        }
        Station => {
            let mut a = vec![
                Choice::new(1, "Zur Rechnung")
                    .available(g.counter.as_ref().is_some_and(|s| s.ready())),
            ];
            if !g.training() {
                a.push(Choice::new(2, "Ohne Bonus weiter"));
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
                    Choice::new(2, "Reha-Provision  +60 $").risk(),
                    Choice::new(3, "Schein-Scan  +95 $").risk(),
                ]
            }
        }
        Report if g.training() => vec![Choice::new(1, "Übung beenden")],
        Report => vec![Choice::new(
            1,
            if c.lost() {
                "Zum Titel"
            } else {
                "Nächste Nacht"
            },
        )],
    }
}

const SHIFT: Vec2 = Vec2::new(109., 10.);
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
        Start | Replace => Button(X, 280 - 26 * (total - 1 - i) as i32, 178, 22),
        Tutorial => Button(209, 112 + 26 * j, 222, 22),
        Graduated => Button(231, 280 - 26 * (total - 1 - i) as i32, 178, 22),
        Duty => Button(115 + 221 * j, 232, 189, 33),
        Desk if g.training() => Button(232, 268, 176, 29),
        Desk => Button(52 + j * 135, 268, 131, 29),
        Lobby => Button(409 + 107 * j, 295, 101, 26),
        Office => Button(205, 266 - 29 * (total - 1 - i) as i32, 230, 24),
        Admission if n == 3 => Button(24, 292, 154, 22),
        Admission if n == 1 && g.order().is_some() => Button(459, 265, 154, 26),
        Admission => Button(
            [0, 24, 459, 0, 253][n],
            265,
            if n == 4 { 135 } else { 154 },
            26,
        ),
        Work if g.overview => Button(246, 268, 148, 25),
        Work => Button(538, 260, 94, 26),
        Diagnosis => Button(161 + j * 164, 232, 154, 29),
        Bill => Button(359, 194 + 33 * j, 198, 28),
        Station => Button(if total == 1 { 235 } else { 142 + 183 * j }, 297, 174, 24),
        Ledger => Button(339, [101, 145, 211, 260][i], 237, 23),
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
fn controls(c: &mut Canvas, g: &Game, p: Vec2) {
    let a = actions(g);
    let focus = hit(g, p);
    for (i, b) in a.iter().enumerate() {
        let Button(x, y, w, h) = layout(g, i, a.len(), b.n);
        let hover = b.enabled && focus == Some(b.n);
        let old = !g.paused && matches!(g.page, Start | Tutorial | Replace | Graduated);
        let base = if !b.enabled {
            STEEL
        } else if b.danger {
            RUST
        } else if i == 0 && g.page != Diagnosis {
            TEAL
        } else {
            SLATE
        };
        let key = match b.n {
            4 if !g.paused && g.page == Start => "F1".into(),
            7 if g.page == Work => "Tab".into(),
            _ => b.n.to_string(),
        };
        let pad = if b.n == 7 && g.page == Work { 26 } else { 17 };
        let row = y + h / 2;
        if old && i > 0 && !hover {
            c.r(x, y + h - 1, w, 1, RULE);
            c.frame(x + 3, row - 8, pad, 16, INK, base);
            c.center(x + 3 + pad / 2, row - 3, &key, WHITE, 1);
            c.text(x + 26, row - 3, &b.label, base);
        } else {
            c.r(x + 1, y + 3, w, h, NIGHT);
            c.frame(
                x,
                y,
                w,
                h,
                if hover { GOLD } else { NIGHT },
                if hover { INK } else { base },
            );
            c.r(
                x + 2,
                y + 1,
                w - 4,
                1,
                if hover {
                    GOLD
                } else if b.danger {
                    CORAL
                } else {
                    SILVER
                },
            );
            c.frame(
                x + 5,
                row - 8,
                pad,
                16,
                INK,
                if hover {
                    GOLD
                } else if b.enabled {
                    PAPER
                } else {
                    SILVER
                },
            );
            c.center(x + 5 + pad / 2, row - 3, &key, INK, 1);
            c.text(
                x + 10 + pad,
                row - 3,
                &b.label,
                if hover {
                    GOLD
                } else if b.enabled {
                    WHITE
                } else {
                    LIGHT
                },
            );
        }
    }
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

pub fn draw(c: &mut Canvas, g: &Game, p: Vec2, t: f32, muted: bool) {
    match g.location() {
        _ if g.page == Station => crate::station::draw(c, g, p, t),
        Some(Room::Study) => rooms::study(c, g, t),
        Some(Room::Op) if g.page == Work && !g.overview => work(c, g, p, t),
        Some(Room::Op) => rooms::operating(c, g, t),
        _ => ward::ward(c, g, t, p),
    }
    if g.page != Work || g.overview {
        rooms::loose(c, g, p, t);
    }
    if g.settings {
        crate::options::settings(c, g, p, muted);
        return;
    }
    if g.help {
        crate::options::help(c, g);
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
                "Zum Titel verwirft den laufenden Fall."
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
            Start | Replace => {
                paper(c);
                menu(c, g);
                if g.page == Start {
                    plate(c, p, 31, 325, 157, 25, "F2   Einstellungen");
                    plate(c, p, 201, 325, 169, 25, "5   Spritze üben");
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
            Desk | Lobby | Admission => {}
            Office => office(c, g, t),
            Work => {}
            Diagnosis => diagnosis(c, g),
            Bill => bill(c, g, p),
            Station => {
                plate(c, p, 18, 297, 100, 24, "H   Greifer");
                plate(c, p, 521, 297, 100, 24, "R   Neustart");
            }
            Report | Ledger => ledger(c, g, p),
        }
    }
    controls(c, g, p);
    if g.paused {
        return;
    }
    let s = g.scene();
    // Keep floor items visible and grabbable behind contextual hints.
    let caption_y = if g.free_room()
        && s.is_some_and(|s| {
            s.objects()
                .any(|(_, _, at, _)| at.y > 300. && at.x > 98. && at.x < 542.)
        }) {
        9
    } else {
        324
    };
    if g.save_error {
        caption(
            c,
            328,
            "Speichern fehlgeschlagen. Schreibrechte prüfen.",
            CORAL,
        );
    } else if g.notice_secs > 0. {
        caption(c, caption_y, &g.notice, GOLD);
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
                    Some(2) => {
                        "Mia einstellen, Werkbank kalibrieren oder das Angebot am Telefon prüfen."
                    }
                    Some(3) => "In der Lobby siehst du die wartenden Patienten.",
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
                        if g.training() {
                            "Sonde anklicken oder zum goldenen Kreuz ziehen."
                        } else {
                            "Sonde oder Röntgen für den Befund. Gerät anklicken oder zum Kreuz ziehen."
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
                "Patient anklicken oder die Akte öffnen",
                PAPER,
            );
        }
    } else if muted && g.page == Start {
        c.frame(22, 308, 90, 20, STEEL, INK);
        c.text(31, 315, "M   Ton an", GOLD);
    }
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
            c.r(X, 62, 177, 22, INK);
            c.center(524, 66, "Nachtdienst", PAPER, 2);
            c.text(X, 97, "22.00 Uhr    /    Station 03", RUST);
            lines(
                c,
                114,
                &[
                    "Drei Fälle bis zum Morgen.",
                    "Der OP ist deiner. Die Rechnung",
                    "leider auch.",
                ],
            );
            c.dash(X, 155, 177, RULE);
            c.text(X, 166, "Arcade mit Greifhilfe", TEAL);
            c.text(X, 181, "Realismus mit Zeitdruck", RUST);
            if g.checkpoint.is_none() {
                c.text(X, 207, "Erster Dienst? Hier üben.", INK);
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
                        "Mit 4 im Büro öffnest du",
                        "Kasse und Klinikausbau.",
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
            "Weniger Schaden bei Stößen.",
        ),
        (
            "Verwaltung",
            s.admin,
            RUST,
            "Pakete wiegen. Geld verdienen.",
            "Weniger Verdacht bei Prüfung.",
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
        c.text(x + 54, 139, &format!("{points} Punkte"), INK);
        c.text(x + 54, 155, "Aufstieg bei 2 und 6", WOOD);
        c.dash(x + 12, 177, 183, STEEL);
        c.text(x + 12, 185, a, INK);
        c.text(x + 12, 199, b, SLATE);
        c.text(
            x + 12,
            213,
            if j == 0 {
                "+1 Punkt für gute Versorgung."
            } else {
                "+1 für reguläre Rechnungen."
            },
            TEAL,
        );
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
            if s.hard { "Realismus" } else { "Arcade" }
        ),
        GOLD,
    );
}

fn office(c: &mut Canvas, g: &Game, t: f32) {
    let s = &g.c;
    let n = g.office_choice;
    let trade = if s.embargo {
        "Polizei sperrt den Handel bis morgen.".into()
    } else {
        format!(
            "Falsche Wartemarken   +{} Verdacht",
            s.risk(38 + s.contacts.min(3) * 5)
        )
    };
    let wage = if s.mia_worked {
        "Lohn für heute schon fällig."
    } else {
        "42 $ je Nacht."
    };
    let kit = "Kalibrierung macht das Zielen leichter.";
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
    if n == 2 {
        c.frame(157, 49, 326, 258, NIGHT, WOOD);
        c.frame(161, 53, 318, 250, BROWN, STEEL);
        c.frame(166, 58, 308, 151, NIGHT, SLATE);
        c.print(182, 71, "Werkstatt", PAPER, 2);
        c.right(457, 76, &format!("Kasse {} $", s.cash), GOLD);
        c.dash(182, 98, 275, SILVER);
        for i in 0..23 {
            let col = if s.calibrated || i == 11 {
                MINT
            } else if (9..14).contains(&i) {
                GOLD
            } else {
                STEEL
            };
            c.r(186 + i * 12, 113, 6, if i % 3 == 0 { 16 } else { 10 }, col);
        }
        let x = 321
            + if s.calibrated {
                0
            } else {
                (36. * (t * 3.).sin()) as i32
            };
        for j in 0..7 {
            c.r(x - j, 129 + j, 2 * j + 1, 1, CORAL);
        }
        c.center(
            320,
            151,
            if s.calibrated {
                "Präzision verbessert"
            } else {
                "Feinjustierung der Instrumente"
            },
            WHITE,
            1,
        );
        c.center(320, 170, kit, LIGHT, 1);
        c.center(320, 189, "Einmal für alle Nächte.", MINT, 1);
        c.frame(166, 219, 308, 80, NIGHT, INK);
        for x in [177, 418] {
            c.frame(x, 204, 44, 19, INK, STEEL);
            c.r(x + 4, 209, 36, 3, SILVER);
        }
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
        c.text(271, 166, "5 weniger Schaden je Stoß.", SLATE);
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
    let rows = [trade.as_str(), kit, "Mia mindert jeden Schaden um 5."];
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
            for (x, y) in [(199, 125), (229, 177)] {
                c.ring(x, y, 8, GOLD);
                c.line(x - 2, y + 3, x + 2, y - 3, WHITE);
                c.line(x, y + 3, x + 2, y - 2, WHITE);
            }
        } else {
            for i in 0..5 {
                c.line(212 + i, 169, 226 + i, 135, NIGHT);
            }
            c.ring(221, 152, 20, CORAL);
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
        ("Zwei Einschlüsse.", "Knochen durchgehend.")
    } else {
        ("Knochenlinie unterbrochen.", "Keine Einschlüsse.")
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

fn bill(c: &mut Canvas, g: &Game, p: Vec2) {
    let n = hit(g, p).filter(|n| (1..=3).contains(n)).unwrap_or(1);
    let next = g.invoice(n);
    let mut forecast = next.clone();
    forecast.finish_day();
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
    let entries = g
        .charges()
        .into_iter()
        .chain([("Zusatzhonorar", next.cash - g.c.cash - g.fee())]);
    let mut y = 94;
    if g.failed {
        c.text(80, y, "Übergabe ohne Honorar", RUST);
    } else {
        for (label, v) in entries {
            if v == 0 {
                continue;
            }
            c.text(80, y, label, INK);
            c.right(299, y, &format!("{v:+} $"), if v < 0 { RUST } else { TEAL });
            y += 13;
        }
    }
    c.dash(80, 202, 219, RULE);
    c.text(80, 211, "Zahlung", INK);
    c.right(299, 211, &format!("+{} $", next.cash - g.c.cash), TEAL);
    let paid = if g.xray {
        g.scan_cost() + 6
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
        &format!("Zufriedenheit  {} / 100", g.satisfaction()),
        INK,
    );
    c.bar(
        80,
        261,
        218,
        g.satisfaction() as f32 / 100.,
        if g.satisfaction() < 70 { RUST } else { TEAL },
        RULE,
    );
    c.text(
        80,
        276,
        if complaint {
            if n == 3 {
                "Beschwerde wegen Schein-Scan"
            } else {
                "Unter 70   /   Beschwerde"
            }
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
            "Rechne mit 1 regulär ab."
        } else {
            "Maus über eine Option bewegen."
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
        if audit { CORAL } else { PAPER },
    );
    let last = next.cases == 3 || next.rep == 0;
    let line = if audit {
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
    c.text(335, 133, &line, if audit { CORAL } else { GOLD });
    if next.deal && next.heat >= next.risk_limit() {
        c.text(335, 149, "Polizei sperrt morgen den Handel.", CORAL);
    }
    if !g.training() && !g.failed {
        c.text(
            335,
            162,
            &format!("Provision  +{} Verdacht", g.c.risk(32)),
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

fn ledger(c: &mut Canvas, g: &Game, p: Vec2) {
    let s = &g.c;
    let done = g.page == Report;
    let mut final_day = s.clone();
    if !done {
        final_day.finish_day();
    }
    let heat = final_day.audit_heat;
    let fine = final_day.fines;
    let net = s.receipts - s.expenses - s.bills() - fine;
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
    let start = final_day.cash - net;
    for (i, (label, v)) in [
        ("Zu Schichtbeginn", start),
        ("Abrechnungen", s.receipts - s.market),
        ("Markenverkauf", s.market),
        ("Untersuchungen / Altposten", -s.supplies()),
        ("Reparaturen", -s.repairs),
        ("Investitionen", -s.investment),
        ("Erstattungen", -s.resolved * crate::career::Career::REFUND),
        ("Miete", -s.rent()),
        ("Gehälter", -s.wages()),
        ("Strafe", -fine),
        ("Schichtsaldo", net),
        ("Kasse bei Schluss", final_day.cash),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 76 + i as i32 * 15 + if i >= 7 { 19 } else { 0 } + if i >= 10 { 7 } else { 0 };
        c.text(62, y, label, if i == 0 || i >= 10 { INK } else { SLATE });
        c.right(
            302,
            y,
            &format!("{v:+} $"),
            if v < 0 {
                RUST
            } else if v == 0 {
                STEEL
            } else {
                TEAL
            },
        );
    }
    c.r(61, 177, 242, 16, RULE);
    c.text(
        67,
        182,
        if done {
            "Bei Schichtende abgezogen"
        } else {
            "Prognose ohne weitere Einnahmen"
        },
        WOOD,
    );
    c.dash(61, 240, 240, WOOD);
    c.text(
        62,
        282,
        &format!("Mia   /   {} $ im Lohn enthalten", s.wages() - 125),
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
    c.text(
        341,
        70,
        &format!(
            "Kasse {} $    Ruf {}    Verdacht {}/{}",
            s.cash,
            s.rep,
            heat,
            s.risk_limit()
        ),
        INK,
    );
    if done {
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
        c.text(341, 88, "Dauerhaft   /   Beide Dienste", TEAL);
        c.text(342, 129, "Alle Patienten   +8 Zufriedenheit", INK);
        c.text(342, 173, "Jede Sonde und jedes Röntgen   -6 $", INK);
        c.dash(340, 188, 234, STEEL);
        c.text(
            342,
            197,
            &format!("Beschwerden   {} offen", s.complaints),
            if s.complaints > 0 { RUST } else { SLATE },
        );
        c.text(342, 238, "Je Klärung   +3 Ruf   -12 Verdacht", INK);
        let tip = match hit(g, p) {
            Some(1 | 2) if g.training() && (s.lounge || s.depot) => {
                "Ausbau erledigt. Mit 4 die Nacht abschließen.".into()
            }
            Some(1 | 2) => {
                let lounge = hit(g, p) == Some(1);
                let (owned, cost) = if lounge {
                    (s.lounge, Game::LOUNGE)
                } else {
                    (s.depot, Game::DEPOT)
                };
                if owned {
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
    if !g.training() {
        let lines = rooms::wrap(g.goal_text(), 14);
        c.frame(5, 242, 101, 32 + lines.len() as i32 * 12, STEEL, INK);
        c.center(55, 250, "Bonus +12 $", GOLD, 1);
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
        c.center(585, 80, "Platte", MINT, 1);
    } else if b.task == Task::Inject {
        c.center(
            585,
            80,
            if b.completed[0] {
                "2  Ziel"
            } else {
                "1  Serum"
            },
            MINT,
            1,
        );
    } else if b.needs_ice {
        c.center(585, 80, "Zum Eis", GOLD, 1);
    } else if b.task != Task::Align {
        c.center(585, 80, &format!("{} von 2", b.count()), MINT, 1);
    } else {
        c.center(585, 80, "Q / E drehen", MINT, 1);
    }
    coach::lens(c, b, SHIFT, g.prefs.zoom);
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
        Task::Press => b.load,
        _ => b.progress,
    };

    c.bar(548, 95, 74, value, MINT, INK);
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
