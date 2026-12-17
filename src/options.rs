use crate::{game::Game, pixel::*, props, table::Task};
use bevy::math::{Vec2, vec2};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    pub volume: u8,
    pub fullscreen: bool,
    pub guides: bool,
    pub zoom: bool,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            volume: 4,
            fullscreen: false,
            guides: true,
            zoom: false,
        }
    }
}
impl Prefs {
    pub fn load(path: Option<&Path>) -> Self {
        let Some(s) = path.and_then(|p| fs::read_to_string(p.with_extension("cfg")).ok()) else {
            return Self::default();
        };
        let mut words = s.split_whitespace();
        let tuple = (
            words.next(),
            words.next().and_then(|n| n.parse::<u8>().ok()),
            words.next(),
            words.next(),
            words.next(),
        );
        match tuple {
            (
                Some("SK1"),
                Some(v @ 0..=5),
                Some(f @ ("0" | "1")),
                Some(g @ ("0" | "1")),
                Some(z @ ("0" | "1")),
            ) => Self {
                volume: v,
                fullscreen: f == "1",
                guides: g == "1",
                zoom: z == "1",
            },
            _ => Self::default(),
        }
    }
    pub fn save(self, path: Option<&Path>) -> bool {
        path.is_none_or(|p| {
            fs::write(
                p.with_extension("cfg"),
                format!(
                    "SK1 {} {} {} {}\n",
                    self.volume, self.fullscreen as u8, self.guides as u8, self.zoom as u8
                ),
            )
            .is_ok()
        })
    }
}
pub fn hit(p: Vec2) -> Option<usize> {
    if (175.0..465.).contains(&p.x) {
        for i in 0..4 {
            let y = 90. + 37. * i as f32;
            if (y..y + 31.).contains(&p.y) {
                return Some(i + 1);
            }
        }
        if (263.0..293.).contains(&p.y) {
            return Some(if p.x < 320. { 5 } else { 9 });
        }
    }
    None
}
pub fn settings(c: &mut Canvas, g: &Game, p: Vec2, muted: bool) {
    let o = g.prefs;
    let h = hit(p);
    c.r(157, 43, 338, 275, NIGHT);
    c.frame(151, 37, 338, 275, NIGHT, STEEL);
    c.frame(155, 41, 330, 267, LIGHT, SLATE);
    c.frame(160, 46, 320, 257, STEEL, INK);
    c.cross(185, 65, 3, CORAL);
    c.print(206, 58, "Einstellungen", PAPER, 2);
    c.text(417, 63, "V 0.6", SILVER);
    c.dash(175, 80, 290, STEEL);
    for (i, (name, val)) in [
        (
            "Lautstärke",
            if muted {
                "Stumm".into()
            } else {
                format!("{} %", o.volume * 20)
            },
        ),
        (
            "Bildmodus",
            if o.fullscreen { "Vollbild" } else { "Fenster" }.to_owned(),
        ),
        ("Zielpfad", if o.guides { "Ein" } else { "Aus" }.into()),
        ("Lupe", if o.zoom { "4x" } else { "2x" }.into()),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 90 + i as i32 * 37;
        c.frame(
            175,
            y,
            290,
            31,
            if h == Some(i + 1) { GOLD } else { NIGHT },
            SLATE,
        );
        c.frame(181, y + 6, 18, 19, NIGHT, PAPER);
        c.center(190, y + 12, &(i + 1).to_string(), INK, 1);
        c.text(208, y + 12, name, WHITE);
        if i == 0 {
            for j in 0..5 {
                c.r(
                    338 + 10 * j,
                    y + 18 - 2 * j,
                    7,
                    5 + 2 * j,
                    if j < o.volume as i32 && !muted {
                        MINT
                    } else {
                        INK
                    },
                );
            }
        }
        c.right(442, y + 12, &val, MINT);
        c.text(451, y + 12, ">", GOLD);
    }
    c.center(
        320,
        241,
        if g.options_error {
            "Speichern fehlgeschlagen"
        } else {
            "Klick wechselt den Wert. M schaltet stumm."
        },
        if g.options_error { CORAL } else { LIGHT },
        1,
    );
    for (x, id, label) in [(175, 5, "5  Standard"), (322, 9, "Esc  Zurück")] {
        c.frame(
            x,
            263,
            143,
            30,
            if h == Some(id) { GOLD } else { NIGHT },
            if id == 9 { TEAL } else { SLATE },
        );
        c.center(x + 71, 275, label, WHITE, 1);
    }
}

pub fn help(c: &mut Canvas, g: &Game) {
    if let Some(station) = &g.counter {
        let item = station
            .wishes
            .first()
            .copied()
            .unwrap_or(crate::room::Kind::Kit);
        let lines = [
            "Links halten. Auf die Mitte zielen.",
            "Rechts oder Leertaste dazu halten.",
            "Hochziehen und nach rechts bewegen.",
            "Zum Ablegen die rechte Taste lösen.",
            if g.c.care {
                "Nur Gewünschtes rechts liegen lassen."
            } else {
                "Gewichte bis zur Zielsumme kombinieren."
            },
        ];
        let t = g.demo_time * 0.5;
        sheet(c, t, "Greifer", item, lines);
        c.frame(371, 115, 223, 181, SLATE, INK);
        c.r(484, 124, 101, 125, TEAL);
        c.r(381, 243, 204, 6, if t < 4. { GOLD } else { MINT });
        let carry = (t - 2.).clamp(0., 1.);
        let at = vec2(
            427. + carry * 107.,
            243. - item.half().y - 56. * (carry * std::f32::consts::PI).sin(),
        );
        props::paint(c, item, at, 0.);
        let x = at.x as i32;
        let y = at.y as i32 - ((1. - t).max(0.) * 63.) as i32;
        let grip = (1.0..3.0).contains(&t);
        let col = if grip { MINT } else { GOLD };
        c.r(x - 1, 120, 3, y - 142, STEEL);
        c.frame(x - 14, y - 25, 29, 8, NIGHT, col);
        for sign in [-1, 1] {
            let jaw = x + sign * if grip { 12 } else { 28 };
            c.line(x + sign * 11, y - 19, jaw, y - 5, col);
            c.r(jaw - 2, y - 5, 5, 11, col);
        }
        c.center(
            482,
            267,
            [
                "Links halten",
                "Rechts dazu",
                "Beide halten",
                "Rechts lösen",
                "Kurz warten",
            ][t as usize % 5],
            PAPER,
            1,
        );
        return;
    }
    let Some(b) = g.table.as_ref() else { return };
    let lines = match b.task {
        Task::Inject => [
            "Links den Spritzenkörper greifen und halten.",
            "Spitze zum goldenen Ring am Serum ziehen.",
            "Leertaste oder rechts halten, bis sie voll ist.",
            "Taste lösen. Spitze auf das markierte Kreuz.",
            "Wieder Leertaste oder rechts halten.",
        ],
        Task::Cool => [
            "Das blaue Kühlpack mit links greifen.",
            "Über der 1 halten, bis der Ring voll ist.",
            "Zum Eisfach oben rechts ziehen und warten.",
            "Wenn die Flocke erscheint, zur 2 ziehen.",
            "Ruhig halten, bis auch sie blau wird.",
        ],
        Task::Xray => [
            "Den gelben Griff am Schlitten greifen.",
            "Links halten und dem Pfeil folgen.",
            "Der Schlitten läuft auf einer Schiene.",
            "Die Platte füllt sich hinter dem Licht.",
            if b.reverse_scan() {
                "Bis zum linken Anschlag ziehen."
            } else {
                "Bis zum rechten Anschlag ziehen."
            },
        ],
        Task::Probe => [
            "Den runden Kopf links greifen.",
            "Kreuz im Kreis 1 ruhig halten.",
            "Nach dem Haken zur 2 weiterziehen.",
            "Wieder ruhig halten, bis der Ring voll ist.",
            "Danach den Befund lesen.",
        ],
        Task::Patch => [
            "Das Pflaster im Spender links greifen.",
            "Das weiße Polster auf eine Wunde ziehen.",
            "Kurz stillhalten, bis der Haken erscheint.",
            "Erst jetzt die linke Maustaste lösen.",
            "Das nächste Pflaster am Spender nehmen.",
        ],
        Task::Extract => [
            "Links halten. Spitzenring auf Glas ziehen.",
            "Zusätzlich rechts oder Leertaste halten.",
            "Beide Tasten halten. Langsam zur Ablage.",
            "Über der Schale die rechte Taste lösen.",
            "Dasselbe beim zweiten Splitter wiederholen.",
        ],
        Task::Align => [
            "Die Schiene in der Mitte greifen.",
            "Links halten und zum Kreuz ziehen.",
            "Mit Q oder E die Schiene drehen.",
            "Beide Enden auf die Kreise ausrichten.",
            "Kurz stillhalten, bis sie einrastet.",
        ],
        Task::Press => [
            "Die Presse oben links greifen.",
            "Über den gelben Stift ziehen.",
            "Dem Pfeil langsam nach unten folgen.",
            "Nach dem Haken wieder nach oben ziehen.",
            "Den zweiten Stift ebenso eindrücken.",
        ],
    };

    let phase = g.demo_time * 0.5;
    sheet(c, phase, b.task.kind().label(), b.task.kind(), lines);
    demo(c, b, phase);
}
fn sheet(c: &mut Canvas, phase: f32, title: &str, kind: crate::room::Kind, lines: [&str; 5]) {
    c.r(38, 61, 573, 251, NIGHT);
    c.frame(33, 56, 573, 251, INK, PAPER);
    c.r(37, 60, 565, 47, TEAL);
    props::paint(c, kind, vec2(80., 84.), 0.);
    c.print(121, 76, title, WHITE, 2);
    c.right(580, 79, "Beispiel   /   Spiel pausiert", MINT);
    for (j, line) in lines.iter().enumerate() {
        let y = 125 + j as i32 * 26;
        let active = phase as usize == j;
        if active {
            c.r(42, y - 8, 322, 24, 0xf6d88c);
        }
        c.dot(58, y + 3, 9, if active { TEAL } else { SLATE });
        c.center(58, y, &(j + 1).to_string(), WHITE, 1);
        c.text(79, y, line, INK);
    }
    c.dash(48, 249, 316, RULE);
    c.frame(61, 262, 282, 27, NIGHT, TEAL);
    c.center(202, 272, "H oder Klick   /   Weiter", PAPER, 1);
}

// The animated sheet runs independently from the paused treatment. Each movement
// corresponds to the numbered instruction on its left.
fn demo(c: &mut Canvas, b: &crate::table::Table, t: f32) {
    let step = t.floor() as usize;
    let ease = |start: f32, end: f32| {
        let a = ((t - start) / (end - start)).clamp(0., 1.);
        a * a * (3. - 2. * a)
    };
    let from = vec2(422., 221.);
    let first = vec2(467., 186.);
    let second = vec2(542., 177.);
    let tray = vec2(556., 139.);
    c.frame(371, 115, 223, 181, SLATE, INK);
    c.frame(376, 120, 213, 128, NIGHT, 0x23535a);
    for i in 0..10 {
        c.r(388 + i * 21, 121, 1, 126, 0x2b6167);
    }
    c.oval(487, 182, 91, 24, 0xd78b61);
    c.oval(483, 178, 90, 20, 0xffbd8c);
    c.frame(386, 156, 32, 49, SLATE, LIGHT);
    c.cross(402, 179, 2, RUST);
    let dot = |c: &mut Canvas, p: Vec2, ok: bool| {
        let (x, y) = (p.x as i32, p.y as i32);
        c.dot(x, y, 10, INK);
        c.ring(x, y, 9, if ok { MINT } else { GOLD });
        c.cross(x, y, 1, if ok { MINT } else { WHITE });
    };
    let mut at = from;
    let mut angle = 0.;
    let mut label = "Links halten";
    match b.task {
        Task::Inject => {
            let p = vec2(496., 139.);
            c.frame(479, 124, 80, 30, INK, SLATE);
            c.frame(511, 128, 44, 21, NIGHT, PAPER);
            c.center(
                533,
                135,
                if b.targets[0].x < 200. { "A" } else { "B" },
                INK,
                1,
            );
            dot(c, p, t > 2.65);
            dot(c, second, t > 4.65);
            at = from
                .lerp(p - Vec2::X * 25., ease(1., 1.78))
                .lerp(second - Vec2::X * 25., ease(3., 3.84));
            if step == 2 || step == 4 {
                label = "Links + Leertaste";
            }
            if step == 3 {
                label = "Nur links halten";
            }
            c.bar(465, 229, 104, ease(2., 2.8) - ease(4., 4.8), MINT, INK);
        }
        Task::Cool => {
            c.frame(530, 124, 53, 30, NIGHT, 0x5ca6bf);
            c.center(556, 136, "Eis", WHITE, 1);
            dot(c, first, t > 1.8);
            dot(c, second, t > 4.5);
            at = from
                .lerp(first, ease(0.7, 1.35))
                .lerp(tray, ease(2., 2.47))
                .lerp(second, ease(3., 3.7));
            if step == 2 {
                label = "Im Eisfach halten";
            }
        }
        Task::Xray => {
            let u = ease(0.75, 4.62);
            let x = (404. + 157. * if b.reverse_scan() { 1. - u } else { u }) as i32;
            let (left, w) = if b.reverse_scan() {
                (x, 562 - x)
            } else {
                (403, x - 403)
            };
            c.r(left, 150, w, 65, INK);
            for y in [174, 190] {
                c.r(left, y, w, 6, SILVER);
            }
            c.frame(x - 7, 146, 15, 74, INK, STEEL);
            c.frame(x - 10, 171, 21, 24, NIGHT, GOLD);
            for j in 0..4 {
                c.r(x - 6, 176 + 4 * j, 13, 2, WOOD);
            }
            label = if b.reverse_scan() {
                "Nach links ziehen"
            } else {
                "Nach rechts ziehen"
            };
        }
        Task::Probe => {
            dot(c, first, t > 2.5);
            dot(c, second, t > 4.35);
            at = from
                .lerp(first, ease(0.8, 1.6))
                .lerp(second, ease(2.5, 3.35));
        }
        Task::Patch => {
            dot(c, first, t > 3.);
            dot(c, second, t > 4.8);
            at = from.lerp(first, ease(1., 1.85));
            if t > 2. {
                c.dot(467, 165, 8, TEAL);
                c.line(463, 165, 466, 168, WHITE);
                c.line(466, 168, 472, 161, WHITE);
            }
            if t > 3. {
                label = "Links lösen";
            }
            if t > 4. {
                props::paint(c, b.task.kind(), first, 0.);
                at = from.lerp(second, ease(4., 4.84));
            }
        }
        Task::Extract => {
            c.frame(530, 123, 53, 31, NIGHT, STEEL);
            c.center(556, 128, "Ablage", WHITE, 1);
            let dir = Vec2::from_angle(-0.5) * 24.;
            at = from
                .lerp(first - dir, ease(0., 0.87))
                .lerp(tray - dir, ease(2., 2.87));
            angle = -0.5;
            let shard = first.lerp(tray, ease(2., 2.87));
            for p in [shard, second] {
                c.dot(p.x as i32, p.y as i32, 6, INK);
                c.line(
                    p.x as i32 - 2,
                    p.y as i32 + 3,
                    p.x as i32 + 2,
                    p.y as i32 - 3,
                    MINT,
                );
            }
            if step == 1 || step == 2 {
                label = "Links + rechts halten";
            }
            if step == 3 {
                label = "Rechts lösen";
            }
            if step == 4 {
                at = at.lerp(second - dir, ease(4., 4.9));
            }
        }
        Task::Align => {
            let center = vec2(492., 179.);
            let end = Vec2::from_angle(b.angle) * 31.;
            dot(c, center - end, t > 3.5);
            dot(c, center + end, t > 3.5);
            at = from.lerp(center, ease(1., 1.88));
            angle = b.angle * ease(2., 3.6);
            if step == 2 || step == 3 {
                label = if b.angle > 0. {
                    "Links + E"
                } else {
                    "Links + Q"
                };
            }
        }
        Task::Press => {
            for p in [first, second] {
                c.frame(p.x as i32 - 9, p.y as i32 - 5, 19, 12, INK, GOLD);
            }
            let up = vec2(0., 41.);
            at = vec2(403., 138.)
                .lerp(first - up, ease(1., 1.8))
                .lerp(first, ease(2., 2.8))
                .lerp(first - up, ease(3., 3.48))
                .lerp(second - up, ease(3.48, 4.))
                .lerp(second, ease(4., 4.8));
            if step == 2 || step == 4 {
                label = "Langsam abwärts";
            }
        }
    }
    if b.task != Task::Xray {
        props::paint(c, b.task.kind(), at, angle);
    }
    c.center(482, 260, label, MINT, 1);
    for i in 0..5 {
        c.bar(
            386 + i * 39,
            278,
            34,
            (t - i as f32).clamp(0., 1.),
            GOLD,
            SLATE,
        );
    }
}
