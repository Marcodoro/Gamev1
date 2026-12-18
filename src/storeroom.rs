//! The shelf rails and release targets share coordinates with the Rapier scene.
use crate::{
    game::Game,
    pixel::*,
    props,
    stock::{Supply, TRAY, bay, target},
};
use bevy::math::Vec2;

pub fn at_door(p: Vec2) -> bool {
    (5. ..94.).contains(&p.x) && (126. ..224.).contains(&p.y)
}
pub fn door(c: &mut Canvas, g: &Game, p: Vec2) {
    let lit = at_door(p);
    c.frame(5, 126, 88, 98, NIGHT, if lit { GOLD } else { WOOD });
    c.frame(10, 131, 78, 93, INK, TEAL);
    c.r(14, 135, 70, 86, 0x296264);
    c.frame(16, 137, 65, 21, NIGHT, if lit { GOLD } else { LIGHT });
    c.center(48, 144, "< Lager", INK, 1);
    c.frame(22, 164, 45, 24, INK, STEEL);
    for j in 0..3 {
        c.r(25, 168 + j * 6, 39, 2, SLATE);
    }
    c.r(15, 192, 6, 16, NIGHT);
    c.r(16, 194, 16, 4, GOLD);
    c.dot(
        39,
        199,
        4,
        if g.c.packed().is_some() {
            MINT
        } else if g.c.stock.expired(g.c.day) > 0 {
            CORAL
        } else {
            SLATE
        },
    );
    for (j, i) in [0, 4].into_iter().enumerate() {
        for n in 0..g.c.levels[i] {
            c.r(75, 166 + j as i32 * 15 + 4 * n as i32, 6, 2, GOLD);
        }
    }
}

fn inside(p: Vec2, x: i32, y: i32, w: i32, h: i32) -> bool {
    (x as f32..(x + w) as f32).contains(&p.x) && (y as f32..(y + h) as f32).contains(&p.y)
}
const NAV: [(i32, i32, usize, &str); 3] = [
    (15, 111, 4, "< Arztbüro"),
    (138, 119, 22, "Klinik-PC"),
    (498, 125, 23, "Fallwahl >"),
];
pub fn hit(g: &Game, p: Vec2) -> Option<usize> {
    if g.scene()?.held().is_some() {
        return None;
    }
    if g.inspected.is_some() && inside(p, 357, 155, 235, 25) {
        return Some(21);
    }
    NAV.iter()
        .find(|&&(x, w, _, _)| inside(p, x, 318, w, 26))
        .map(|&(_, _, id, _)| id)
}
fn crate_box(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    c.frame(x, y, w, h, BROWN, 0xa36538);
    for i in 1..4 {
        c.r(x + 1, y + h * i / 4, w - 2, 2, WOOD);
    }
    c.r(x + 4, y, 6, h, 0xc58a53);
    c.r(x + w - 11, y, 6, h, 0xc58a53);
    c.r(x + 1, y + 1, w - 2, 3, 0xe8a566);
    c.frame(x + w / 2 - 13, y + 8, 26, 17, WOOD, RULE);
    c.cross(x + w / 2, y + 16, 3, RUST);
}
pub fn draw(c: &mut Canvas, g: &Game, p: Vec2, t: f32) {
    let s = &g.c;
    let room = g.scene().unwrap();
    let hover = room.hover(p);
    let held = room.held();
    let selected = held.or(hover).map(|id| s.stock.slot(id)).or(g.inspected);
    let rack = s.rack;
    let edge = if rack { STEEL } else { 0x824c37 };
    c.r(0, 0, 640, 360, if rack { 0x759790 } else { 0x827965 });
    for x in (0..640).step_by(42) {
        c.r(x, 0, 2, 270, if rack { 0x628480 } else { 0x726857 });
    }
    for y in (0..275).step_by(34) {
        c.r(0, y, 640, 2, if rack { 0x688682 } else { 0x685e52 });
    }
    c.r(0, 183, 640, 89, if rack { TEAL } else { 0x4c5c58 });
    c.r(0, 180, 640, 5, SLATE);
    if !rack {
        for (x, y) in [(7, 67), (323, 130), (606, 47), (277, 8)] {
            for j in 0..12 {
                c.line(
                    x + (j % 2) * 5,
                    y + 5 * j,
                    x + ((j + 1) % 2) * 5,
                    y + 5 * j + 5,
                    BROWN,
                );
            }
        }
    }
    for y in 0..5 {
        for i in 0..12 {
            c.r(
                i * 59 - 12,
                272 + y * 18,
                58,
                17,
                if (i + y) % 2 == 0 { SLATE } else { 0x3c5356 },
            );
        }
    }
    c.frame(14, 11, 606, 30, NIGHT, INK);
    c.cross(31, 26, 3, MINT);
    c.print(46, 19, "Lager", PAPER, 2);
    c.text(
        140,
        23,
        if rack {
            "Kühlregal   /   isoliert"
        } else {
            "Keller 03   /   leicht undicht"
        },
        SILVER,
    );
    c.right(
        603,
        23,
        &format!(
            "Nacht {}    /    Belegt {} von {}",
            s.day,
            s.stock.count(),
            s.capacity()
        ),
        GOLD,
    );
    c.frame(
        24,
        56,
        287,
        210,
        NIGHT,
        if rack { 0x355457 } else { 0x4b3935 },
    );
    for x in [21, 304] {
        c.frame(x, 50, 12, 240, NIGHT, edge);
        for j in 0..13 {
            c.r(x + 4, 58 + j * 18, 4, 4, INK);
        }
    }
    for y in [55, 143, 242] {
        c.frame(21, y, 296, 12, NIGHT, edge);
        c.r(23, y + 1, 292, 3, if rack { MINT } else { 0xd69953 });
        for x in [27, 306] {
            c.dot(x, y + 7, 2, SILVER);
        }
    }
    if !rack {
        crate_box(c, 40, 186, 95, 56);
        crate_box(c, 137, 202, 71, 40);
        crate_box(c, 217, 174, 79, 68);
        c.frame(58, 207, 225, 23, NIGHT, INK);
        c.center(170, 215, "Kühlregal im PC ausbauen", GOLD, 1);
    }
    crate_box(c, 562, 239, 60, 54);
    crate_box(c, 572, 206, 45, 33);
    c.r(329, 281, 220, 10, INK);
    for x in [355, 532] {
        c.r(x, 277, 7, 23, STEEL);
        c.dot(x + 3, 302, 8, NIGHT);
        c.dot(x + 3, 302, 4, STEEL);
    }
    c.frame(349, 267, 212, 15, INK, SEA);
    c.r(353, 268, 203, 5, MINT);
    let active = held.and_then(|_| target(p, s.capacity()));
    for i in (0..s.capacity()).chain([TRAY]) {
        let (x, y) = bay(i);
        let lit = active == Some(i);
        let tray = i == TRAY;
        let edge = if lit {
            GOLD
        } else if tray {
            MINT
        } else if selected == Some(i) {
            GOLD
        } else {
            STEEL
        };
        c.frame(
            x - 61,
            y - 63,
            122,
            62,
            edge,
            if lit {
                TEAL
            } else if tray {
                0x144342
            } else {
                0x26373e
            },
        );
        let label = if tray {
            "OP-Tablett".into()
        } else if s.stock.packed == Some(i) {
            "Reserviert".into()
        } else {
            format!("Fach {}", i + 1)
        };
        c.center(x, y - 56, &label, edge, 1);
        if tray && s.stock.packed.is_none() {
            let at = y - 31 + (t * 4.).sin().round() as i32 * 2;
            c.line(x - 6, at, x, at + 6, MINT);
            c.line(x + 6, at, x, at + 6, MINT);
            c.center(x, y - 14, "Hier ablegen", WHITE, 1);
        }
    }
    // Inspection ticket
    c.r(340, 57, 281, 138, NIGHT);
    c.frame(335, 51, 281, 138, WOOD, PAPER);
    c.frame(433, 46, 87, 12, SLATE, STEEL);
    c.r(437, 48, 78, 2, LIGHT);
    if let Some(i) = selected
        && let Some(lot) = s.stock.slots[i]
    {
        let expired = lot.until < s.day;
        c.print(
            352,
            66,
            lot.kind.label(),
            if expired { RUST } else { TEAL },
            2,
        );
        c.right(
            602,
            70,
            if lot.shady { "Nachtware" } else { "Klinikware" },
            if lot.shady { RUST } else { SLATE },
        );
        c.text(
            352,
            91,
            &format!("Fach {}   /   Gültig bis Nacht {}", i + 1, lot.until),
            WOOD,
        );
        for (i, l) in crate::rooms::wrap(lot.kind.effect(), 43).iter().enumerate() {
            c.text(352, 110 + i as i32 * 12, l, INK);
        }
        let on = hit(g, p) == Some(21);
        c.frame(
            357,
            155,
            235,
            25,
            NIGHT,
            if on {
                GOLD
            } else if expired {
                RUST
            } else {
                TEAL
            },
        );
        c.center(
            474,
            164,
            if expired {
                "Abgelaufen   /   entsorgen"
            } else if s.stock.packed == Some(i) {
                "Zurück ins Regal"
            } else {
                "Auf OP-Tablett legen"
            },
            if on { INK } else { WHITE },
            1,
        );
    } else {
        c.print(352, 74, "Lieferbuch", TEAL, 2);
        c.text(352, 107, "Keine Packung im Regal.", INK);
        c.text(352, 130, "Am Klinik-PC Nachschub bestellen.", WOOD);
    }
    for (id, kind, at, angle) in room.objects() {
        let i = s.stock.slot(id);
        let lot = s.stock.slots[i].unwrap();
        let (x, y) = (at.x as i32, at.y as i32);
        if held == Some(id) {
            c.oval(x, y + 18, 23, 4, NIGHT);
            if g.prefs.guides {
                let (u, v) = bay(TRAY);
                for k in 1..13 {
                    let a = (k as f32 + (t * 3.).fract()) / 14.;
                    c.dot(
                        x + ((u - x) as f32 * a) as i32,
                        y + ((v - 20 - y) as f32 * a) as i32,
                        1,
                        GOLD,
                    );
                }
            }
        }
        props::paint(c, kind, at, angle);
        if lot.kind == Supply::Film {
            c.dot(x, y, 9, WOOD);
            c.ring(x, y, 7, GOLD);
            c.dot(x, y, 3, PAPER);
        }
        if lot.shady {
            c.frame(x + 11, y - 15, 11, 12, INK, RUST);
            c.text(x + 14, y - 13, "!", WHITE);
        }
        if lot.until < s.day {
            for j in -1..2 {
                c.line(x - 21, y - 14 + j, x + 21, y + 12 + j, CORAL);
                c.line(x + 21, y - 14 + j, x - 21, y + 12 + j, CORAL);
            }
        }
    }
    c.r(0, 311, 640, 49, NIGHT);
    for (x, w, n, label) in NAV {
        let on = hit(g, p) == Some(n);
        c.frame(
            x,
            318,
            w,
            26,
            STEEL,
            if on {
                GOLD
            } else if n == 23 {
                TEAL
            } else {
                SLATE
            },
        );
        c.center(x + w / 2, 328, label, if on { INK } else { WHITE }, 1);
    }
    c.center(
        378,
        327,
        if held.is_some() {
            "Im Ziel loslassen"
        } else {
            "Packung anklicken oder ziehen"
        },
        MINT,
        1,
    );
}
