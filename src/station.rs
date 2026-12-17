//! A short bedside delivery or stock order. Only the active counter owns a world.
use crate::{
    room::{Kind, Scene},
    shift,
    table::Hand,
};
use bevy::math::{Vec2, vec2};

pub const EDGE: i32 = 360;
pub struct Counter {
    pub scene: Scene,
    pub hook: Vec2,
    pub wishes: Vec<Kind>,
    pub target: i32,
    pub value: i32,
    pub extra: bool,
    pub level: u8,
    complete: bool,
    pub closed: bool,
}
impl Counter {
    pub fn new(care: bool, variant: usize, hard: bool, teaching: bool) -> Self {
        use Kind::*;
        let roll = |key| shift::mix(variant as u32 ^ key) as usize;
        let mut items = if care {
            [Mug, Books, Radio, Phone, Plant]
        } else {
            [Dressing, Ice, Press, Case, Kit]
        };
        let count = if teaching {
            1
        } else {
            1 + hard as usize + roll(19) % 2
        };
        let wishes = if care {
            let first = roll(233) % items.len();
            (0..count)
                .map(|i| items[(first + 2 * i) % items.len()])
                .collect()
        } else {
            vec![]
        };
        // Any target can be made from 1..5, with at least two valid subsets.
        let target = if care {
            count as i32
        } else if teaching {
            5
        } else {
            5 + (roll(102) % 4) as i32 + if hard { 2 } else { 0 }
        };
        for i in (1..items.len()).rev() {
            items.swap(i, roll(i as u32 + 78) % (i + 1));
        }
        let stock: Vec<_> = items
            .iter()
            .enumerate()
            .map(|(i, &kind)| {
                (
                    kind,
                    38 + i as i32 * 62 + (roll(81 + i as u32) % 7) as i32,
                    238,
                )
            })
            .collect();
        Self {
            scene: Scene::station(&stock),
            hook: vec2(165., 145.),
            wishes,
            target,
            value: 0,
            extra: false,
            level: 0,
            complete: false,
            closed: false,
        }
    }
    pub fn ready(&self) -> bool {
        self.complete
    }
    pub fn update(&mut self, dt: f32, hand: Hand) -> Option<(u16, f32)> {
        if self.complete {
            self.scene.update(dt, Hand::default());
            return None;
        }
        let held = self.scene.held();
        if hand.down {
            self.hook = hand.cursor.clamp(vec2(4., 88.), vec2(636., 236.));
        }
        let grip = hand.down && hand.pinch;
        let mut response = self.scene.update(
            dt,
            Hand {
                cursor: self.hook,
                clicked: grip && held.is_none() && self.scene.hover(self.hook).is_some(),
                down: grip,
                ..hand
            },
        );
        if held.is_none() && self.scene.held().is_some() {
            response.sound = 1220;
        }
        self.closed = grip;
        let mut extras = 0;
        self.value = 0;
        self.extra = false;
        for (i, k, at, _) in self.scene.objects() {
            if at.x < EDGE as f32 || self.scene.held() == Some(i) {
                continue;
            }

            if self.wishes.is_empty() {
                self.value += k.units();
            } else if self.wishes.contains(&k) {
                self.value += 1;
            } else {
                extras += 1;
            }
        }
        self.extra = extras > if self.level >= 2 { 1 } else { 0 };
        let tolerance = i32::from(self.wishes.is_empty() && self.level >= 3);
        // Score the drop, not the velocities of unrelated props. Once credited,
        // lock the order but let the counter settle visually.
        self.complete = self.scene.held().is_none()
            && !self.extra
            && (self.target..=self.target + tolerance).contains(&self.value);
        if self.complete {
            None
        } else if response.sound != 0 {
            Some((response.sound, response.volume.unwrap_or(0.8)))
        } else {
            None
        }
    }
}

// The same plane is used for picking, weighing and drawing the counter.
pub fn draw(c: &mut crate::pixel::Canvas, g: &crate::game::Game, p: Vec2, time: f32) {
    use crate::{pixel::*, props};
    let s = g.counter.as_ref().unwrap();
    let care = g.c.care;
    let active = s.scene.held();
    let (dark, mid, light) = if care {
        (0x683f36, 0xb36a48, 0xe8a764)
    } else {
        (INK, SLATE, STEEL)
    };
    let lit = if s.ready() { MINT } else { GOLD };
    c.r(0, 0, 640, 360, NIGHT);
    c.r(0, 80, 640, 168, mid);
    for x in (0..640).step_by(40) {
        c.r(x, 84, 1, 160, dark);
        c.r(x + 1, 84, 1, 160, light);
    }
    for y in [86, 124, 164, 204] {
        c.r(0, y, 640, 1, dark);
        c.r(0, y + 1, 640, 1, light);
    }
    c.frame(0, 0, 640, 84, NIGHT, dark);
    c.frame(12, 9, 355, 63, NIGHT, PAPER);
    c.r(17, 14, 4, 53, if care { TEAL } else { RUST });
    c.dot(44, 40, 15, if care { TEAL } else { RUST });
    if care {
        c.cross(44, 40, 3, PAPER);
    } else {
        c.frame(34, 34, 21, 14, WHITE, WOOD);
        c.r(42, 34, 5, 14, PAPER);
        c.r(34, 39, 21, 1, PAPER);
    }
    c.print(69, 18, if care { "Pflege" } else { "Versand" }, INK, 2);
    c.right(
        352,
        21,
        if care {
            g.patient().name
        } else {
            "Verwaltung  /  Lager"
        },
        WOOD,
    );
    let goal = if care {
        format!(
            "Gewünscht   {}",
            s.wishes
                .iter()
                .map(|k| k.label())
                .collect::<Vec<_>>()
                .join(" + ")
        )
    } else {
        if s.level >= 3 {
            format!(
                "Packe {} oder {} kg. Kombiniere frei.",
                s.target,
                s.target + 1
            )
        } else {
            format!("Packe genau {} kg. Kombiniere die Pakete frei.", s.target)
        }
    };
    c.text(69, 40, &goal, INK);
    c.text(
        69,
        55,
        &if care {
            format!("+12 Zufriedenheit   +2 Ruf   +{} $", g.service_pay())
        } else {
            format!("+9 Zufriedenheit   -9 Verdacht   +{} $", g.service_pay())
        },
        TEAL,
    );
    c.frame(380, 9, 247, 63, NIGHT, INK);
    c.center(
        503,
        18,
        &format!(
            "{}   /   Reha {}",
            if care { "Nachttisch" } else { "Paketwaage" },
            g.rehab().0
        ),
        WHITE,
        1,
    );
    let units = if care { "Wünsche" } else { "kg" };
    c.center(
        503,
        34,
        &format!("{} / {} {}", s.value, s.target, units),
        lit,
        2,
    );
    c.bar(
        400,
        57,
        207,
        s.value as f32 / s.target as f32,
        if !s.ready() && (s.value > s.target || s.extra) {
            CORAL
        } else {
            MINT
        },
        SLATE,
    );
    c.frame(0, 74, 640, 11, NIGHT, STEEL);
    c.r(0, 77, 640, 2, SILVER);
    c.r(EDGE, 86, 640 - EDGE, 152, TEAL);
    for x in (EDGE + 10..640).step_by(24) {
        c.line(x, 87, x - 10, 97, SEA);
        c.line(x, 235, x + 10, 225, SEA);
    }
    c.r(EDGE, 86, 2, 152, lit);
    c.r(638, 86, 2, 152, lit);
    c.dash(EDGE + 5, 101, 267, SEA);
    let dy = (time * 4.).sin().round() as i32 * 3;
    c.center(
        497,
        116,
        if s.ready() {
            "Fertig!"
        } else if care {
            "Hier ablegen"
        } else {
            "Hier wiegen"
        },
        WHITE,
        2,
    );
    for x in [404, 497, 590] {
        c.r(x - 1, 145 + dy, 3, 14, lit);
        for j in 0..7 {
            c.r(x - 7 + j, 154 + dy + j, 15 - 2 * j, 1, lit);
        }
    }
    c.frame(0, 238, 640, 20, NIGHT, dark);
    c.r(0, 238, EDGE, 4, light);
    c.r(EDGE, 238, 640 - EDGE, 4, lit);
    c.text(12, 246, "Vorrat", WHITE);
    c.text(EDGE + 10, 246, "Ziel", lit);
    c.right(
        626,
        246,
        if care {
            if s.level >= 2 {
                "1 Extra erlaubt"
            } else {
                "Nur Wünsche"
            }
        } else {
            if s.level >= 3 {
                "1 kg mehr erlaubt"
            } else {
                "Gewichte addieren"
            }
        },
        PAPER,
    );
    for (i, k, at, a) in s.scene.objects() {
        let x = at.x.round() as i32;
        let y = at.y.round() as i32;
        c.oval(x, 238, k.half().x as i32, 3, INK);
        if active != Some(i) {
            let wanted = s.wishes.contains(&k);
            if wanted && x < EDGE {
                c.ring(x, y, k.half().max_element() as i32 + 5 + dy / 2, GOLD);
            }
            if !care || wanted {
                let tag = if care {
                    k.label().to_string()
                } else {
                    format!("{} kg", k.units())
                };
                let w = width(&tag) + 8;
                let tx = (x - w / 2).clamp(1, 638 - w);
                let ty = (y - k.half().y as i32 - 23).max(86);
                c.frame(tx, ty, w, 14, NIGHT, if x < EDGE { GOLD } else { MINT });
                c.text(tx + 4, ty + 4, &tag, INK);
            }
        }
        props::paint(c, k, at, a);
    }
    let x = s.hook.x as i32;
    let y = s.hook.y as i32;
    c.frame(x - 14, 73, 29, 14, NIGHT, light);
    c.r(x - 6, 77, 13, 4, INK);
    c.r(x - 2, 85, 5, (y - 103).max(0), NIGHT);
    c.r(x, 85, 1, (y - 103).max(0), SILVER);
    let near = s.scene.hover(s.hook).is_some();
    let grip_col = if active.is_some() {
        MINT
    } else if s.closed {
        CORAL
    } else {
        GOLD
    };
    c.frame(x - 10, y - 21, 21, 8, NIGHT, grip_col);
    for side in [-1, 1] {
        let jaw = x + side * if s.closed { 9 } else { 17 };
        for j in -2i32..=2 {
            let color = if j.abs() == 2 { NIGHT } else { grip_col };
            c.line(x + side * 8 + j, y - 14, jaw + j, y - 4, color);
            c.line(jaw + j, y - 4, jaw + j, y + 6, color);
        }
        c.r(jaw - 2, y + 5, 5, 3, NIGHT);
    }
    c.ring(x, y, 3, if near { MINT } else { WHITE });
    let focus = active.or_else(|| s.scene.hover(p));
    if let Some((_, kind, _, _)) = s.scene.objects().find(|(i, _, _, _)| Some(*i) == focus) {
        let label = if care {
            kind.label().into()
        } else {
            format!("{}   {} kg", kind.label(), kind.units())
        };
        c.center(190, 246, &label, PAPER, 1);
    }
    let hint = if s.ready() {
        "Prämie bezahlt. Zur Rechnung anklicken."
    } else if active.is_some() {
        "Erst anheben, dann nach rechts ziehen. Zum Ablegen rechts lösen."
    } else if s.extra {
        "Falscher Gegenstand auf dem Nachttisch. Bring ihn nach links zurück."
    } else if s.value > s.target {
        "Zu schwer. Nimm ein Paket zurück und tausche es aus."
    } else if s.value == s.target {
        "Zum Ablegen rechts lösen."
    } else if s.closed {
        "Greifer leer. Über einem Gegenstand mit rechts zupacken."
    } else if near {
        "Rechts zusätzlich halten, dann zum Ziel ziehen."
    } else {
        "Links halten und zur Mitte eines Gegenstands ziehen."
    };
    c.center(320, 268, hint, lit, 1);
    c.center(
        320,
        282,
        "Links bewegt    /    Rechts oder Leertaste greift    /    Loslassen legt ab",
        LIGHT,
        1,
    );
    if g.notice_secs <= 0. {
        c.center(
            320,
            333,
            if g.training() {
                "Übung    /    Die Station abschließen oder mit F1 das Tutorial verlassen."
            } else {
                "Kein Zeitlimit    /    Überspringen verzichtet nur auf den Stationsbonus."
            },
            SILVER,
            1,
        );
    }
}
