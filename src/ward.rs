//! Oblique cutaway of reception. Back to front: skyline, wall, seats, staff, desk.
use crate::{
    game::{Game, Page},
    pixel::*,
};
use bevy::math::Vec2;

pub fn on_patient(g: &Game, p: Vec2) -> bool {
    let x = 50 + 51 * g.c.cases;
    g.page == Page::Lobby
        && !g.paused
        && (p.x - x as f32).abs() < 23.
        && (139. ..235.).contains(&p.y)
}

pub fn file_at(g: &Game, p: Vec2) -> Option<i32> {
    (g.c.cases..6).find(|&slot| {
        let left = 9. + slot as f32 * 104.;
        let card = (left..left + 100.).contains(&p.x) && (39. ..137.).contains(&p.y);
        let seat =
            slot < 3 && (p.x - 50. - 51. * slot as f32).abs() < 23. && (139. ..235.).contains(&p.y);
        g.available(slot) && (card || seat)
    })
}

pub fn files(c: &mut Canvas, g: &Game, p: Vec2) {
    let hover = file_at(g, p);
    c.frame(202, 6, 429, 25, NIGHT, INK);
    c.text(
        212,
        15,
        &format!("Aufnahme   /   Noch {} Plätze", 3 - g.c.cases),
        MINT,
    );
    c.right(
        620,
        15,
        &format!("Kasse {} $    Ruf {}", g.c.cash, g.c.rep),
        PAPER,
    );
    for slot in 0..6 {
        let x = 9 + 104 * slot;
        let id = g.file(slot);
        let selected = hover == Some(slot);
        let open = g.available(slot);
        c.r(x + 2, 42, 100, 98, NIGHT);
        c.frame(
            x,
            39,
            100,
            98,
            if selected { GOLD } else { NIGHT },
            if open { PAPER } else { INK },
        );
        if !open {
            if slot < g.c.cases {
                c.center(x + 50, 62, g.name(slot), SILVER, 1);
                c.center(x + 50, 85, "Erledigt", MINT, 1);
                c.dash(x + 12, 109, 76, TEAL);
            } else {
                let echo = id == crate::clinic::ECHO;
                c.cross(x + 50, 57, 3, STEEL);
                c.center(
                    x + 50,
                    78,
                    if echo { "Echoambulanz" } else { "Splitter-OP" },
                    WHITE,
                    1,
                );
                c.center(
                    x + 50,
                    96,
                    if echo { "Depot I" } else { "Werkstatt I" },
                    GOLD,
                    1,
                );
                c.center(x + 50, 114, if echo { "90 $" } else { "125 $" }, LIGHT, 1);
            }
            continue;
        }
        let (tool, cost) = g.workup(slot);
        let (level, accent) = match id {
            3 if g.c.returning.is_some() => ("Nachsorge", 0x634884),
            crate::clinic::ECHO => ("Echoambulanz", 0x634884),
            crate::clinic::TRAUMA => ("Splitter-OP", RUST),
            _ if g.is_film(slot) => ("Komplex", RUST),
            _ if matches!(g.queue_id(slot), 6..=9) => ("Routine", TEAL),
            _ => ("Diagnostik", SLATE),
        };
        c.r(x + 2, 41, 96, 17, if selected { GOLD } else { accent });
        c.center(x + 50, 46, level, if selected { INK } else { WHITE }, 1);
        c.center(x + 50, 65, g.name(slot), INK, 1);
        let price = if cost == 0 {
            format!("{tool} gratis")
        } else {
            format!("{tool} -{cost} $")
        };
        c.center(x + 50, 79, &price, WOOD, 1);
        c.dash(x + 8, 92, 84, RULE);
        c.center(
            x + 50,
            99,
            &format!("+{} $", g.base_fee(slot) + if id == 2 { 52 } else { 0 }),
            TEAL,
            1,
        );
        let pack = g.c.packed().filter(|l| g.suits(slot, l.kind));
        if pack.is_some() {
            c.cross(x + 13, 102, 2, TEAL);
        }
        let job = (0..2).any(|i| {
            g.c.target(i) == slot
                && g.c
                    .story
                    .as_ref()
                    .is_some_and(|s| s.accepted & (1 << i) != 0)
        });
        c.frame(
            x + 5,
            113,
            90,
            19,
            INK,
            if selected { GOLD } else { accent },
        );
        c.center(
            x + 50,
            119,
            if selected {
                "Aufnehmen >"
            } else if job {
                "Auftrag"
            } else if let Some(lot) = pack {
                lot.kind.label()
            } else if id == 2 {
                "VIP inkl."
            } else {
                "Wählen >"
            },
            if selected { NIGHT } else { WHITE },
            1,
        );
    }
}

pub fn ward(c: &mut Canvas, g: &Game, t: f32, mouse: Vec2) {
    let title = matches!(g.page, Page::Start | Page::Replace | Page::Tutorial);
    let slot = if title { 0 } else { g.c.cases };
    c.r(0, 0, 640, 360, 0x88aaab);
    for x in (0..640).step_by(82) {
        c.line(x, 0, x + 12, 29, STEEL);
    }
    for x in [24, 253, 464] {
        c.frame(x, 6, 142, 13, SLATE, STEEL);
        c.r(x + 3, 8, 136, 9, LIGHT);
        c.r(x + 4, 10, 134, 3, WHITE);
    }
    for y in (38..188).step_by(24) {
        c.r(0, y, 640, 1, 0x75999e);
        for x in (4..640).step_by(36) {
            c.r(x, y, 1, 24, 0x75999e);
            c.r(x + 1, y + 1, 35, 1, 0x97b6b2);
        }
    }
    c.r(0, 141, 640, 50, 0x47787b);
    c.r(0, 138, 640, 5, 0x244954);
    c.r(0, 137, 640, 2, SILVER);
    c.r(0, 189, 640, 8, SLATE);
    c.r(0, 197, 640, 163, 0x61858b);
    for y in (197..360).step_by(21) {
        for x in (-100..620).step_by(48) {
            let xx = x + (y - 197) / 21 * 12;
            for dy in 0..20 {
                let col = if ((x + 100) / 48 + (y - 197) / 21) % 2 == 0 {
                    0x8cacab
                } else {
                    0x7d9d9f
                };
                c.r(xx + dy * 12 / 21, y + dy, 47, 1, col);
            }
        }
    }
    c.r(0, 197, 640, 6, 0x577a82);
    // Change the light as the night progresses. Reflections follow the floor perspective.
    for i in 0..103 {
        for k in 0..3 {
            let x = 14 + k * 51 + i / 2;
            if (i + k) % 5 != 1 && i % 21 != 0 {
                c.r(
                    x,
                    198 + i,
                    if i % 3 == 0 { 29 } else { 34 },
                    1,
                    if slot >= 2 { 0xadb4a1 } else { 0x91b3ad },
                );
            }
        }
    }
    for y in 0..36 {
        let w = 71 - y / 3;
        c.r(268 + y / 2, 200 + y, w, 1, 0x476d71);
        c.r(
            270 + y / 2,
            200 + y,
            w - 4,
            1,
            if y % 3 == 0 { 0x527b7b } else { 0x5c8482 },
        );
    }
    c.r(0, 29, 640, 5, 0x527781);
    c.r(0, 34, 640, 2, SLATE);
    c.r(0, 36, 640, 1, LIGHT);
    city(c, t, slot);
    // Keep the sign in front of the metal beam.
    c.r(16, 8, 177, 31, SLATE);
    c.frame(13, 5, 177, 31, NIGHT, STEEL);
    c.frame(16, 8, 171, 25, SILVER, INK);
    c.cross(33, 21, 3, CORAL);
    c.print(51, 14, "St. Klemm", PAPER, 2);
    for x in [171, 179] {
        c.dot(x, 20, 2, MINT);
    }

    // Door, rubber bump rails, wired glass, illuminated sign.
    c.r(266, 47, 106, 151, SLATE);
    c.frame(260, 42, 108, 155, INK, 0xbad0c5);
    c.frame(265, 47, 98, 149, SLATE, 0x38666b);
    for x in [267, 315] {
        c.frame(x, 49, 46, 145, INK, 0x568b85);
        c.r(x + 1, 50, 44, 2, 0x87b6a8);
        c.frame(x + 8, 78, 30, 51, INK, SILVER);
        c.frame(x + 10, 80, 26, 47, SLATE, 0x284955);
        for i in 0..4 {
            c.r(x + 11, 82 + i * 11, 24, 1, 0x3d6069);
        }
        // Moving silhouettes in the lit corridor behind wired glass.
        let u = (t * 12.) as i32 % 124 - 12;
        let dx = u - (x - 267);
        if (17..=26).contains(&dx) {
            c.dot(x + dx, 98, 5, INK);
            c.oval(x + dx, 114, 6, 11, INK);
            c.r(x + dx - 4, 93, 9, 2, STEEL);
        }
        c.line(x + 12, 100, x + 28, 84, STEEL);
        c.line(x + 12, 106, x + 34, 84, STEEL);
        c.r(x + 1, 168, 44, 20, SLATE);
        c.r(x + 2, 170, 42, 2, STEEL);
        c.r(x + 4, 143, 38, 5, INK);
        c.r(x + 4, 142, 38, 2, LIGHT);
        c.frame(x + 7, 189, 33, 4, SLATE, STEEL);
    }
    c.frame(264, 41, 100, 26, INK, SLATE);
    c.frame(267, 44, 94, 19, NIGHT, INK);
    c.cross(280, 54, 2, MINT);
    c.text(294, 50, "Notfall", WHITE);
    c.text(345, 50, ">", MINT);
    // Wall clock and a decidedly small bureaucracy.
    c.dot(224, 74, 22, SLATE);
    c.dot(221, 71, 22, INK);
    c.dot(221, 71, 19, PAPER);
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        c.r(
            220 + (a.sin() * 16.) as i32,
            70 - (a.cos() * 16.) as i32,
            2,
            2,
            WOOD,
        );
    }
    let hour = (22. + slot as f32 * 2.5) * std::f32::consts::TAU / 12.;
    let dx = (hour.sin() * 11.) as i32;
    let dy = -(hour.cos() * 11.) as i32;
    for i in 0..2 {
        c.line(221 + i, 71, 221 + dx + i, 71 + dy, NIGHT);
    }
    c.line(221, 71, 221, if slot % 2 == 0 { 57 } else { 85 }, NIGHT);
    let angle = t * 0.105;
    c.line(
        221,
        71,
        221 + (16. * angle.sin()) as i32,
        71 - (16. * angle.cos()) as i32,
        RUST,
    );
    c.dot(221, 71, 2, RUST);
    c.frame(196, 106, 51, 37, INK, WOOD);
    c.frame(199, 109, 45, 31, BROWN, 0xbb8356);
    for (x, y, w, h, col) in [
        (202, 113, 18, 22, PAPER),
        (222, 111, 18, 14, MINT),
        (226, 126, 15, 12, GOLD),
    ] {
        c.r(x + 1, y + 1, w, h, WOOD);
        c.r(x, y, w, h, col);
        c.r(x + w / 2, y, 2, 2, RUST);
        for i in 1..h / 4 {
            c.r(x + 3, y + 4 * i, w - 6, 1, 0x927c65);
        }
    }
    if g.page != Page::Lobby {
        plant(c, 393, 217, 1);
    }
    if g.page == Page::Lobby {
        c.frame(443, 48, 165, 81, SLATE, WOOD);
        c.frame(447, 52, 157, 73, BROWN, 0xbf8656);
        for (x, y, w, h, col) in [
            (456, 57, 58, 56, PAPER),
            (526, 60, 67, 25, MINT),
            (542, 89, 44, 28, GOLD),
        ] {
            c.r(x + 2, y + 2, w, h, BROWN);
            c.r(x, y, w, h, col);
            c.dot(x + w / 2, y + 3, 2, RUST);
        }
        c.cross(485, 76, 3, RUST);
        c.center(485, 95, "Hygiene", INK, 1);
        c.text(531, 70, "OP 03", TEAL);
        c.text(547, 100, "Ruhe!", WOOD);
        c.frame(451, 209, 158, 70, INK, SLATE);
        c.r(452, 210, 156, 5, LIGHT);
        for x in [456, 532] {
            c.frame(x, 218, 72, 54, INK, STEEL);
            c.r(x + 27, 224, 17, 3, LIGHT);
        }
    }
    // Damp plaster, emergency repairs and the later renovations.
    let levels = if title {
        g.checkpoint.as_ref().map(|s| s.levels).unwrap_or_default()
    } else {
        g.c.levels
    };
    if levels[2] == 0 {
        c.r(257, 8, 134, 9, SLATE);
        for x in [261, 315, 369] {
            c.r(
                x,
                12,
                16,
                3,
                if (t * 3.) as i32 % 9 == 2 {
                    PAPER
                } else {
                    STEEL
                },
            );
        }
        for (x, y) in [(196, 58), (389, 52), (287, 22)] {
            c.line(x, y, x - 9, y + 7, INK);
            c.line(x - 9, y + 7, x - 5, y + 14, INK);
            c.line(x - 5, y + 14, x - 16, y + 25, SLATE);
            c.r(x - 18, y + 25, 5, 3, STEEL);
        }
    }
    if levels[0] == 0 {
        c.oval(85, 270, 49, 6, SLATE);
        c.oval(77, 269, 36, 3, STEEL);
        c.frame(62, 244, 27, 24, INK, 0x956442);
        c.r(60, 243, 31, 5, INK);
        c.r(65, 250, 4, 15, 0xc79962);
        c.r(74, 49 + (t * 78.) as i32 % 195, 2, 6, MINT);
        c.ring(75, 267, 2 + (t * 11.) as i32 % 6, SILVER);
    } else {
        c.frame(48, 256, 86, 17, WOOD, TEAL);
        c.center(91, 261, "Ruhezone", PAPER, 1);
    }
    // Waiting room with three linked vinyl chairs.
    c.oval(97, 231, 96, 10, 0x496b77);
    for x in [24, 75, 126] {
        c.frame(x + 9, 210, 6, 20, INK, STEEL);
        c.frame(x + 41, 210, 6, 20, INK, STEEL);
        c.frame(x, 161, 46, 44, INK, 0x244850);
        c.frame(x + 2, 163, 42, 36, SLATE, 0x2e7474);
        c.r(x + 4, 165, 38, 2, 0x639e95);
        c.r(x + 4, 195, 38, 3, TEAL);
        c.frame(x + 6, 200, 46, 15, INK, 0x285459);
        c.r(x + 7, 201, 44, 7, 0x4c9589);
        c.r(x + 8, 202, 42, 1, 0x71b0a1);
        c.r(x + 4, 219, 49, 4, INK);
    }
    for i in slot..3 {
        let x = 50 + i * 51;
        let id = if title { i as usize } else { g.identity(i) };
        patient(c, x, 201, id, t);
        if g.page == Page::Lobby && g.can_choose() && !g.paused {
            if file_at(g, mouse) == Some(i) {
                c.frame(x - 24, 139, 49, 12, NIGHT, GOLD);
                c.center(x, 142, "Zum OP", INK, 1);
            }
        } else if i == slot && g.page == Page::Lobby && !g.paused {
            let y = 125 + (t * 3.).sin().round() as i32 * 2;
            let col = if on_patient(g, mouse) { MINT } else { GOLD };
            let text = if on_patient(g, mouse) {
                "Aufnehmen"
            } else {
                g.patient().name
            };
            let w = width(text) + 14;
            c.frame(x - w / 2, y, w, 15, NIGHT, col);
            c.center(x, y + 4, text, INK, 1);
            for j in 0..6 {
                c.r(x - 5 + j, y + 15 + j, 11 - 2 * j, 1, col);
            }
        }
    }
    // Coat rack tag and the VIP's brass-trimmed case.
    if slot < 3 && g.page != Page::Lobby {
        c.oval(144, 237, 18, 4, 0x426375);
        c.frame(138, 214, 11, 8, BROWN, GOLD);
        c.frame(135, 217, 18, 19, NIGHT, WOOD);
        c.r(136, 220, 16, 2, GOLD);
        c.r(143, 219, 3, 6, RULE);
        c.r(137, 231, 3, 3, GOLD);
        c.r(148, 231, 3, 3, GOLD);
    }
    kiosk(c, t, slot);
    if !title && g.c.assistant {
        nurse(c, 377, 197, t + 2., true);
    }
    nurse(c, 254, 225, t, false);
    // The clinic's cleaning robot follows the aisle once the first seat is empty.
    if slot > 0 && g.page != Page::Lobby {
        let x = 103 + (t * 1.1).sin().round() as i32 * 2;
        c.oval(x, 281, 24, 7, SLATE);
        c.oval(x, 276, 19, 7, INK);
        c.oval(x, 272, 19, 7, SILVER);
        c.oval(x, 270, 16, 5, LIGHT);
        c.frame(x - 7, 264, 14, 8, SLATE, INK);
        c.r(x - 4, 267, 3, 2, MINT);
        c.r(x + 2, 267, 3, 2, MINT);
        c.r(x - 6, 276, 12, 2, TEAL);
    }
    reception(c, t, g.page == Page::Lobby);
    if g.page != Page::Lobby {
        plant(c, 23, 318, 2);
    }
}

fn city(c: &mut Canvas, t: f32, slot: i32) {
    let sky = [0x203753, 0x233d57, 0x475f77, 0x788897][slot as usize];
    c.r(13, 49, 169, 96, SLATE);
    c.frame(10, 44, 168, 95, INK, 0xcedbca);
    c.frame(15, 49, 158, 85, SLATE, sky);
    for i in 0..23 {
        c.r(19 + (i * 79) % 150, 55 + (i * 31) % 35, 1, 1, SILVER);
    }
    if slot < 3 {
        c.dot(134 - slot * 23, 78, 13, 0xffdc8c);
        c.dot(139 - slot * 23, 74, 11, sky);
    } else {
        c.r(16, 77, 156, 55, 0xd78d6a);
        c.r(16, 86, 156, 23, 0xffbe76);
        c.dot(87, 88, 10, PAPER);
    }
    for (x, y) in [(31, 75), (91, 70), (145, 85)] {
        let col = if slot < 3 { 0x3a5870 } else { 0xe0ad83 };
        c.r(x - 10, y, 21, 2, col);
        c.r(x - 3, y - 2, 11, 2, col);
    }
    for (i, h) in [40, 29, 44, 20, 33, 52, 36, 21, 30].iter().enumerate() {
        let x = 16 + i as i32 * 18;
        c.r(x, 133 - h, 13, 8, 0x355473);
        c.r(x, 136 - h, 17.min(172 - x), h - 3, 0x355473);
        for j in 0..(h - 8) / 7 {
            c.r(
                x + 3,
                139 - h + j * 7,
                4,
                3,
                if (j + i as i32) % 4 == 0 {
                    GOLD
                } else {
                    0x658692
                },
            );
        }
    }
    for (i, h) in [15, 30, 14, 24, 11, 21, 18].iter().enumerate() {
        let x = 16 + i as i32 * 22;
        c.r(x, 133 - h, 22, *h, NIGHT);
        c.r(x + 6, 129 - h, 6, 5, NIGHT);
        for j in 0..(h - 4) / 8 {
            for k in 0..3 {
                c.r(
                    x + 3 + k * 6,
                    136 - h + j * 8,
                    3,
                    4,
                    if (i as i32 + 3 * j + k) % 5 == 0 {
                        0xffac5b
                    } else {
                        SLATE
                    },
                );
            }
        }
    }
    for i in 0..(34 - 11 * slot) {
        let y = 55 + (i * 53 + (t * 74.) as i32) % 73;
        let x = 22 + (i * 37 - y / 5 + 155) % 146;
        c.line(x, y, x - 1, y + 3, 0x64879a);
    }
    // Passing emergency vehicle.
    let car = (t * 29.) as i32 % 255 - 48;
    if (16..=140).contains(&car) {
        c.r(car, 122, 23, 9, LIGHT);
        c.r(car + 23, 125, 7, 6, SILVER);
        c.r(car + 3, 126, 25, 2, RUST);
        c.cross(car + 9, 126, 1, CORAL);
        c.r(car + 19, 123, 4, 3, SLATE);
        for x in [car + 5, car + 23] {
            c.dot(x, 131, 2, INK);
        }
        c.r(
            car + 14,
            120,
            5,
            2,
            if (t * 3.) as i32 % 2 == 0 {
                MINT
            } else {
                STEEL
            },
        );
    }
    for x in [65, 119] {
        c.r(x, 49, 5, 85, INK);
        c.r(x + 1, 49, 2, 85, SILVER);
    }
    c.r(15, 91, 157, 4, INK);
    c.r(15, 91, 157, 2, SILVER);
    c.r(6, 134, 176, 6, INK);
    c.r(7, 134, 174, 3, LIGHT);
    for i in 0..4 {
        c.r(10, 43 + i * 5, 168, 4, SLATE);
        c.r(11, 43 + i * 5, 166, 2, STEEL);
    }
    c.r(165, 51, 1, 29, PAPER);
    c.r(164, 78, 3, 5, GOLD);
}

pub fn skin(i: usize) -> [Ink; 3] {
    [
        [0xad5944, 0xda825b, 0xffbc8c],
        [0x713b33, 0x985139, 0xb97450],
        [0x994937, 0xc6734e, 0xe39c70],
    ][i % 3]
}
pub fn patient(c: &mut Canvas, x: i32, y: i32, i: usize, t: f32) {
    let coat = [0xc4704e, 0x527a9c, 0x886385, 0xb78135, 0x356b89, 0xa65743][i % 6];
    let skin = skin(i)[2];
    let hair = [0xdfb67b, SLATE, 0xb24432, BROWN, SILVER, 0x48252a][i % 6];
    for u in [-7, 6] {
        c.frame(x + u, y + 2, 10, 26, NIGHT, SLATE);
        c.frame(x + u, y + 21, 14, 8, NIGHT, INK);
        c.r(x + u + 1, y + 27, 12, 1, RULE);
    }
    let y = y + (t * 1.6 + i as f32 * 2.).sin().round() as i32;
    c.frame(x - 14, y - 19, 32, 28, INK, coat);
    c.r(x + 1, y - 17, 2, 24, INK);
    c.frame(x - 13, y - 8, 9, 15, INK, coat);
    c.frame(x + 11, y - 9, 8, 16, INK, coat);
    c.frame(x - 10, y - 2, 24, 8, INK, LIGHT);
    for u in [-6, 0, 6] {
        c.line(x + u, y - 1, x + u + 2, y + 4, STEEL);
    }
    c.r(x + 10, y, 6, 4, skin);
    // Head, rim light, ear, hair, different expressions and accessories.
    c.frame(x - 11, y - 44, 27, 26, NIGHT, skin);
    c.r(x - 8, y - 19, 21, 4, INK);
    c.r(x - 7, y - 20, 19, 3, skin);
    c.r(x - 13, y - 32, 5, 8, skin);
    c.r(x - 12, y - 44, 27, 8, NIGHT);
    c.r(x - 8, y - 47, 20, 4, NIGHT);
    c.r(x - 11, y - 43, 25, 6, hair);
    c.r(x - 7, y - 46, 18, 5, hair);
    c.r(x - 11, y - 39, 5, 9, hair);
    c.r(x - 4, y - 42, 6, 8, hair);
    c.r(x - 7, y - 45, 12, 1, RULE);
    let blink = ((t * 2.7) as i32 + i as i32) % 13 == 0;
    for u in [-2, 9] {
        c.r(x + u, y - 30, 2, if blink { 1 } else { 4 }, NIGHT);
        c.r(x + u - 1, y - 33, 5, 1, BROWN);
        if i % 2 == 0 {
            c.ring(x + u + 1, y - 29, 5, INK);
        }
    }
    c.r(x + 3, y - 22, 5, 1, BROWN);
    if i == 1 || i == 5 {
        c.r(x - 6, y - 24, 16, 2, if i == 1 { SLATE } else { PAPER });
        c.r(x - 7, y - 23, 4, 2, SLATE);
    }
    if i == 0 || i == 4 {
        c.dot(x - 10, y - 45, 6, INK);
        c.dot(x - 10, y - 45, 5, hair);
        c.r(x - 12, y - 43, 6, 2, CORAL);
        c.r(x - 12, y - 26, 3, 3, GOLD);
    }
    if i % 3 == 2 {
        c.r(x - 17, y - 41, 37, 4, NIGHT);
        c.frame(x - 9, y - 54, 20, 15, NIGHT, INK);
        c.r(x - 8, y - 45, 18, 3, GOLD);
        c.r(x + 14, y - 26, 3, 4, GOLD);
    }
}
pub fn nurse(c: &mut Canvas, x: i32, y: i32, t: f32, second: bool) {
    let y = y + (t * 1.8).sin().round() as i32;
    let hair = if second { WOOD } else { 0x692f2d };
    let shirt = if second { STEEL } else { TEAL };
    c.frame(x - 23, y - 8, 46, 48, NIGHT, shirt);
    c.r(x - 20, y - 5, 40, 4, SEA);
    for i in 0..9 {
        c.r(x - 9 + i, y - 5 + i, 18 - i * 2, 1, PAPER);
    }
    c.frame(x - 16, y + 7, 13, 9, INK, LIGHT);
    c.r(x - 14, y + 9, 4, 5, CORAL);
    c.line(x + 12, y - 4, x + 14, y + 10, NIGHT);
    c.dot(x + 14, y + 12, 4, NIGHT);
    c.dot(x + 14, y + 12, 2, SILVER);
    c.dot(x + 16, y - 38, 13, NIGHT);
    c.dot(x + 16, y - 38, 11, hair);
    c.frame(x - 18, y - 39, 36, 33, NIGHT, 0xffbf89);
    c.r(x - 14, y - 8, 22, 4, BROWN);
    c.r(x - 13, y - 9, 20, 4, 0xe59164);
    c.r(x - 19, y - 40, 39, 12, NIGHT);
    c.r(x - 18, y - 39, 37, 10, hair);
    c.r(x + 9, y - 32, 10, 10, hair);
    c.r(x - 2, y - 36, 6, 10, hair);
    c.r(x - 13, y - 36, 9, 1, 0xd36540);
    c.r(x - 17, y - 46, 32, 13, NIGHT);
    c.r(x - 16, y - 45, 30, 10, LIGHT);
    c.cross(x - 2, y - 40, 1, RUST);
    for u in [-12, 0] {
        c.r(
            x + u,
            y - 23,
            3,
            if (t * 3.) as i32 % 15 == 0 { 1 } else { 4 },
            NIGHT,
        );
        c.r(x + u - 1, y - 26, 6, 1, WOOD);
    }
    c.r(x - 7, y - 14, 6, 1, WOOD);
    c.r(x + 7, y - 18, 5, 2, CORAL);
    c.frame(x + 10, y + 23, 14, 9, INK, 0xffbf89);
}
fn kiosk(c: &mut Canvas, t: f32, n: i32) {
    c.frame(202, 167, 34, 40, NIGHT, STEEL);
    c.frame(193, 156, 52, 30, NIGHT, SLATE);
    c.frame(196, 159, 46, 24, STEEL, NIGHT);
    c.center(219, 164, ["01", "02", "03", "--"][n as usize], GOLD, 2);
    c.dot(
        241,
        160,
        1,
        if (t * 2.) as i32 % 2 == 0 {
            CORAL
        } else {
            WOOD
        },
    );
}
fn reception(c: &mut Canvas, t: f32, interactive: bool) {
    c.oval(321, 310, 172, 18, 0x486873);
    for i in 0..29 {
        c.r(
            150 + i,
            238 + i,
            298,
            1,
            if i < 2 { BROWN } else { 0xc48355 },
        );
    }
    for i in 0..29 {
        c.r(150 + i, 238 + i, 1, 50, BROWN);
        c.r(152 + i, 246 + i, 1, 39, WOOD);
    }
    c.frame(178, 266, 302, 51, NIGHT, WOOD);
    c.r(179, 267, 301, 4, 0xe5a66c);
    c.r(180, 272, 298, 5, BROWN);
    for x in (188..450).step_by(18) {
        c.r(x, 277, 2, 34, 0x703732);
        c.r(x + 2, 277, 1, 34, 0xad5a3b);
    }
    c.r(178, 311, 271, 6, NIGHT);
    c.r(179, 311, 276, 2, BROWN);
    c.frame(214, 279, 158, 27, BROWN, 0xf5c17e);
    c.frame(216, 281, 154, 23, WOOD, INK);
    c.cross(231, 293, 2, CORAL);
    c.print(247, 286, "Aufnahme", PAPER, 2);
    if interactive {
        return;
    }
    // CRT, chart, coffee, pen.
    c.oval(202, 255, 37, 5, WOOD);
    c.frame(183, 244, 44, 10, INK, SLATE);
    c.frame(163, 201, 65, 47, NIGHT, 0x8b9b8c);
    c.frame(166, 198, 62, 46, INK, 0xdaceab);
    c.frame(170, 202, 50, 35, SLATE, 0x123538);
    for i in 0..4 {
        c.r(173, 205 + i * 7, 43, 1, 0x214849);
    }
    for i in 0..43 {
        let phase = (i + (t * 24.) as i32) % 43;
        let y = 222
            + [
                0, 0, -1, -2, 1, 4, 0, -6, -12, -5, 2, 6, 1, 0, 0, -1, -2, -1,
            ]
            .get(phase as usize)
            .unwrap_or(&0);
        c.r(173 + i, y, 1, 2, MINT);
    }
    c.r(221, 207, 4, 14, STEEL);
    c.r(220, 232, 5, 3, TEAL);
    c.frame(233, 250, 51, 11, INK, RULE);
    for i in 0..8 {
        c.r(236 + i * 6, 252, 4, 3, SLATE);
    }
    c.r(247, 257, 21, 2, STEEL);
    c.frame(294, 240, 41, 20, BROWN, PAPER);
    for i in 0..3 {
        c.r(300, 245 + i * 4, 24 - i * 3, 1, STEEL);
    }
    c.r(307, 239, 14, 4, SLATE);
    c.line(320, 257, 335, 243, NIGHT);
    c.line(321, 257, 336, 243, INK);
    c.ring(354, 246, 6, INK);
    c.frame(338, 236, 14, 19, INK, CORAL);
    c.oval(345, 236, 7, 3, PAPER);
    c.oval(345, 236, 5, 2, BROWN);
    for i in 0..7 {
        c.r(
            345 + ((t * 3. + i as f32 * 0.72).sin() * 2.) as i32,
            230 - i * 2,
            1,
            2,
            LIGHT,
        );
    }
    // Task lamp.
    c.oval(388, 249, 18, 5, BROWN);
    c.oval(387, 246, 17, 4, INK);
    for i in 0..4 {
        c.line(387 + i, 245, 371 + i, 200, INK);
        c.line(371 + i, 200, 388 + i, 173, INK);
    }
    c.dot(373, 200, 6, INK);
    c.dot(373, 200, 3, GOLD);
    c.dot(388, 176, 8, INK);
    for i in 0..15 {
        c.r(378 - i, 176 + i, 18 + i * 2, 1, INK);
        c.r(380 - i, 177 + i, 14 + i * 2, 1, TEAL);
    }
    c.oval(387, 192, 23, 5, INK);
    c.oval(387, 192, 20, 3, GOLD);
    c.oval(387, 193, 10, 3, WHITE);
}

fn plant(c: &mut Canvas, x: i32, y: i32, s: i32) {
    c.oval(x, y, 19 * s, 4 * s, SLATE);
    for (u, v) in [
        (-14, 38),
        (11, 43),
        (1, 50),
        (-8, 24),
        (16, 28),
        (-20, 31),
        (6, 34),
    ] {
        c.line(x, y - 13 * s, x + u * s, y - v * s, INK);
        c.oval(x + u * s, y - v * s, 6 * s, 9 * s, INK);
        c.oval(
            x + u * s,
            y - v * s,
            5 * s,
            8 * s,
            if u < 0 { TEAL } else { SEA },
        );
        c.line(x + u * s, y - (v + 6) * s, x + u * s, y - (v - 6) * s, TEAL);
    }
    c.frame(x - 10 * s, y - 17 * s, 20 * s, 17 * s, NIGHT, WOOD);
    c.r(x - 8 * s, y - 16 * s, 11 * s, 14 * s, 0xbd6340);
    c.frame(x - 13 * s, y - 21 * s, 26 * s, 6 * s, INK, 0xde8d54);
}
