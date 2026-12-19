//! Room art and furniture. All portable items are drawn separately from the solver.
use crate::{
    game::{Game, Page},
    pixel::*,
    props,
    room::{ARM, Kind, Room},
    ward,
};
use bevy::math::{Vec2, vec2};

fn tiles(c: &mut Canvas, top: i32, colors: [Ink; 3]) {
    c.r(0, top, 640, 360 - top, colors[0]);
    for y in 0..(360 - top) {
        let k = y / 23;
        if y % 23 == 0 {
            continue;
        }
        for x in -2..15 {
            let u = x * 53 + (y % 46) / 2;
            let col = colors[1 + (k + x).rem_euclid(2) as usize];
            c.r(u, top + y, 52, 1, col);
            if y % 23 == 1 {
                c.r(u, top + y, 50, 1, colors[2]);
            }
        }
    }
}
fn window(c: &mut Canvas, phase: i32, t: f32) {
    let dusk = phase.min(3) as usize;
    let sky = [0x213553, 0x243450, 0x394765, 0xb87160][dusk];
    c.frame(194, 8, 250, 151, BROWN, 0x7d5037);
    c.frame(198, 11, 241, 140, NIGHT, sky);
    for i in 0..32 {
        c.r(202 + i * 31 % 230, 21 + i * 37 % 55, 1, 1, 0xc0c1ad);
    }
    c.dot(396, 59, 17, 0xffdb92);
    if dusk < 3 {
        c.dot(403, 54, 15, sky);
    }
    for i in 0..13 {
        let x = 199 + 18 * i;
        let y = 73 + i * 19 % 33;
        c.r(x, y, 18, 150 - y, 0x496074);
        c.r(x + 4, y - 4, 9, 4, SLATE);
        for j in 0..5 {
            let col = if (j + i) % 3 == 0 { 0xf6b961 } else { 0x8195a3 };
            c.r(x + 3, y + 4 + j * 9, 4, 4, col);
            c.r(x + 10, y + 4 + j * 9, 4, 4, col);
        }
    }
    for i in 0..8 {
        let x = 199 + 30 * i;
        let y = 95 + i * 11 % 21;
        c.r(x, y, 29, 150 - y, NIGHT);
        c.r(x + 5, y - 7, 5, 8, INK);
        for j in 0..3 {
            for k in 0..4 {
                c.r(
                    x + 3 + k * 6,
                    y + 5 + j * 8,
                    3,
                    4,
                    if (j + k + i) % 5 == 0 {
                        0xce8144
                    } else {
                        SLATE
                    },
                );
            }
        }
    }
    for i in 0..40 {
        let y = 18 + (i * 29 + (t * 79.) as i32) % 123;
        let x = 203 + (i * 53 + 237 - y / 4) % 231;
        c.line(x, y, x - 2, y + 5, 0x7197aa);
    }
    for x in [201, 277, 358, 432] {
        c.r(x, 13, 6, 138, BROWN);
        c.r(x + 1, 13, 2, 138, 0xba7a54);
    }
    for i in 0..5 {
        c.r(194, 9 + i * 6, 250, 5, 0x58372e);
        c.r(194, 9 + i * 6, 250, 2, 0xbe8051);
    }
    c.r(426, 28, 1, 59, RULE);
    c.r(424, 85, 5, 8, GOLD);
    c.frame(188, 148, 262, 13, BROWN, 0x996145);
    c.r(190, 149, 258, 3, 0xe29b5f);
}

pub fn study(c: &mut Canvas, g: &Game, t: f32) {
    let lit = g
        .scene()
        .is_none_or(|s| s.glow && s.pos(Kind::Lamp).is_some());
    c.r(0, 0, 640, 360, if lit { 0x907451 } else { 0x675c51 });
    for x in (0..640).step_by(16) {
        c.r(x, 0, 1, 218, 0x765b42);
        c.r(x + 3, 0, 1, 165, 0xa27d50);
    }
    c.r(0, 145, 640, 80, 0x613a31);
    for x in (0..640).step_by(29) {
        c.r(x, 151, 1, 66, BROWN);
        c.r(x + 2, 151, 2, 65, WOOD);
    }
    c.r(0, 141, 640, 10, BROWN);
    c.r(0, 142, 640, 2, 0xbf8255);
    c.r(0, 0, 640, 8, BROWN);
    c.r(0, 7, 640, 2, 0xc6905f);
    tiles(c, 222, [0x513433, 0x825042, 0x945f48]);
    window(c, g.c.cases, t);
    // Fitted shelves, hanging nameplate and pigeonholes.
    for &(l, r, y) in &crate::room::surfaces(Room::Study)[1..3] {
        c.r(l + 2, y + 5, r - l, 8, 0x5c382c);
        c.frame(l - 3, y, r - l + 6, 10, BROWN, WOOD);
        c.r(l - 1, y + 1, r - l + 2, 3, 0xe8a761);
        for u in [l + 8, r - 14] {
            c.frame(u, y + 9, 7, 12, BROWN, 0x603e30);
        }
    }
    c.frame(18, 16, 167, 35, BROWN, 0xc79a59);
    c.frame(21, 19, 161, 29, WOOD, INK);
    c.cross(36, 33, 2, GOLD);
    c.print(53, 26, "Arztbüro", PAPER, 2);
    c.frame(461, 18, 162, 43, BROWN, 0xc49b61);
    c.frame(464, 21, 156, 37, WOOD, INK);
    c.text(
        471,
        28,
        &format!(
            "Nacht {:02}   /   Fall {} von {}",
            g.c.day,
            (g.c.cases + 1).min(3),
            if g.training() { 2 } else { 3 }
        ),
        LIGHT,
    );
    c.text(
        471,
        43,
        &format!("Kasse {} $", g.c.cash),
        if g.c.cash < 0 { CORAL } else { GOLD },
    );
    c.right(612, 43, &format!("Ruf {}", g.c.rep), MINT);
    for x in [9, 450] {
        c.frame(x, 151, 181, 74, NIGHT, SLATE);
        for j in 0..3 {
            for i in 0..2 {
                let u = x + 4 + i * 86;
                let v = 155 + j * 22;
                c.frame(u, v, 84, 21, INK, if j % 2 == 0 { STEEL } else { 0x58808a });
                c.r(u + 2, v + 1, 80, 2, SILVER);
                c.frame(u + 28, v + 5, 27, 9, SLATE, RULE);
                c.r(u + 33, v + 8, 15, 1, BROWN);
                c.r(u + 32, v + 15, 19, 3, INK);
            }
        }
    }
    // Brass nameplates and lit pips on the office cabinets track actual purchases.
    for (i, &level) in g.c.levels.iter().enumerate() {
        if level == 0 {
            continue;
        }
        let x = [16, 102, 456, 542, 16][i];
        let y = [157, 195, 152, 188, 179][i];
        c.frame(x, y, 80, 16, BROWN, INK);
        c.text(
            x + 4,
            y + 5,
            ["Ruhe", "Depot", "Technik", "Station", "Büro"][i],
            PAPER,
        );
        for j in 0..3 {
            c.dot(
                x + 54 + j * 9,
                y + 8,
                3,
                if j < level as i32 { GOLD } else { SLATE },
            );
        }
    }
    // Recessed bays. Their bottom lips follow the actual collision planes.
    for &(l, r, y) in &crate::room::surfaces(Room::Study)[3..5] {
        let top = 133;
        c.frame(l - 6, top - 5, r - l + 12, y - top + 14, NIGHT, BROWN);
        c.r(l - 2, top, r - l + 4, y - top, 0x342c32);
        for k in 0..6 {
            c.r(l + k, top + k, 1, y - top - k, 0x795044);
            c.r(r - k, top + k, 1, y - top - k, 0x4b3331);
        }
        for k in 0..5 {
            c.r(l + 5 - k, y - 5 + k, r - l - 10 + k * 2, 1, WOOD);
        }
        c.frame(l - 5, y, r - l + 10, 9, BROWN, 0x985a3d);
        c.r(l - 3, y + 1, r - l + 6, 2, 0xfab75c);
    }
    // A brass rail fills with stamps and a new enamel plate for each project.
    c.frame(64, 51, 77, 15, BROWN, INK);
    for j in 0..5 {
        let ink = if j < g.c.progress.stars { GOLD } else { STEEL };
        c.cross(73 + j * 15, 58, 2, ink);
    }
    for j in 0..3 {
        if g.c.progress.has(j) {
            let x = 193 + j as i32 * 22;
            c.frame(x, 167, 19, 24, NIGHT, WOOD);
            c.r(x + 2, 169, 15, 20, [TEAL, RUST, STEEL][j]);
            c.cross(x + 9, 179, 2, GOLD);
            c.r(x + 4, 186, 11, 1, PAPER);
        }
    }
    c.oval(329, 300, 285, 32, 0x57382f);
    for x in [75, 542] {
        c.frame(x, 269, 29, 53, BROWN, WOOD);
        c.r(x + 3, 274, 4, 43, 0xac6a45);
        c.r(x, 314, 29, 8, INK);
    }
    // The doctor sits in the middle of the room, behind the actual movable file.
    c.oval(316, 183, 51, 43, BROWN);
    c.oval(316, 181, 48, 40, INK);
    c.r(268, 182, 96, 55, INK);
    c.frame(280, 186, 72, 52, NIGHT, LIGHT);
    c.r(282, 190, 68, 35, SILVER);
    c.r(290, 189, 51, 32, WHITE);
    for j in 0..21 {
        c.r(296 + j, 190 + j, 41 - 2 * j, 1, TEAL);
    }
    let dy = (t * 2.).sin().round() as i32;
    c.frame(295, 145 + dy, 43, 46, NIGHT, 0xe58c64);
    c.r(299, 148 + dy, 38, 38, 0xffbe88);
    c.oval(316, 147 + dy, 24, 12, NIGHT);
    c.oval(316, 146 + dy, 22, 10, 0x734234);
    c.r(295, 149 + dy, 6, 18, BROWN);
    c.r(325, 142 + dy, 11, 3, 0xbf7451);
    c.r(306, 154 + dy, 5, 5, WOOD);
    for x in [308, 327] {
        c.dot(x, 169 + dy, 9, INK);
        c.dot(x, 169 + dy, 7, 0xf0cd96);
        c.r(
            x - 1,
            168 + dy,
            3,
            if (t * 3.) as i32 % 13 == 0 { 1 } else { 4 },
            INK,
        );
        c.line(x + 2, 164 + dy, x + 5, 167 + dy, WHITE);
    }
    c.r(316, 168 + dy, 4, 2, INK);
    c.r(312, 182 + dy, 10, 1, WOOD);
    c.cross(341, 202, 2, RUST);
    c.frame(351, 72, 87, 63, BROWN, 0xd1934d);
    c.frame(354, 75, 81, 57, INK, PAPER);
    c.text(361, 83, "Dienst", WOOD);
    c.dash(360, 94, 67, RULE);
    c.text(360, 100, g.c.rank(), TEAL);
    c.text(
        360,
        115,
        if g.c.care { "Pflege" } else { "Verwaltung" },
        INK,
    );
    // Front edge of the desk is also the collision plane.
    for i in 0..36 {
        c.r(
            63 - i,
            217 + i,
            515 + 2 * i,
            1,
            if i == 0 {
                BROWN
            } else if i % 7 == 0 {
                0xc38451
            } else {
                0xd1945a
            },
        );
    }
    // Leather writing pad, raised monitor stand and reflection of the blinds.
    for i in 0..26 {
        c.r(
            243 - i / 2,
            222 + i,
            99 + i,
            1,
            if i == 0 || i == 25 { INK } else { 0x336059 },
        );
    }
    for i in 0..4 {
        c.r(
            331 + i * 23,
            222 + i * 5,
            59,
            2,
            if lit { 0xffca79 } else { WOOD },
        );
    }
    c.oval(496, 241, 50, 5, 0x814630);
    c.frame(451, 228, 86, 14, BROWN, WOOD);
    c.r(453, 229, 82, 2, 0xffcb71);
    c.frame(462, 233, 62, 7, NIGHT, 0x41323a);
    c.r(470, 234, 43, 3, RULE);
    c.frame(28, 250, 585, 63, BROWN, 0x864532);
    c.r(30, 251, 581, 5, 0xe89c54);
    c.r(30, 257, 581, 3, 0x663530);
    for x in (34..605).step_by(19) {
        c.r(x, 261, 1, 50, BROWN);
        c.r(x + 2, 261, 1, 50, 0x9b5438);
    }
    c.frame(46, 262, 548, 42, BROWN, 0x6a382f);
    if lit && let Some(lamp) = g.scene().and_then(|s| s.pos(Kind::Lamp)) {
        let x = lamp.x as i32;
        if lamp.y < 242. && lamp.y > 168. && x > 44 && x < 593 {
            c.oval(x - 5, 240, 54, 9, 0xdf9a44);
            c.oval(x - 5, 240, 45, 7, 0xf2bc69);
            c.oval(x - 5, 238, 32, 4, 0xffd989);
        }
    }
    // Call slip pinned to the wall.
    c.frame(203, 53, 128, 73, BROWN, 0xe2c189);
    c.r(205, 55, 124, 68, PAPER);
    c.dot(268, 56, 3, RUST);
    c.text(
        211,
        65,
        if g.vip() {
            "VIP   +52 $"
        } else if let Some(task) = g.order() {
            task.kind().label()
        } else {
            "Untersuchung"
        },
        RUST,
    );
    c.text(211, 81, g.patient().name, INK);
    c.dash(211, 95, 109, RULE);
    c.text(
        211,
        104,
        &format!(
            "Fixkosten {} $",
            g.c.bills() + if g.c.story.is_some() { 100 } else { 0 }
        ),
        WOOD,
    );
    c.text(
        211,
        114,
        &format!("Verdacht {}/{}", g.c.heat, g.c.risk_limit()),
        RUST,
    );
    if g.c.assistant {
        ward::nurse(c, 414, 192, t, true);
    }
}

fn wheels(c: &mut Canvas, x: i32, y: i32, w: i32) {
    for u in [x + 12, x + w - 12] {
        c.r(u - 3, y, 6, 15, SLATE);
        c.dot(u, y + 15, 7, NIGHT);
        c.dot(u, y + 15, 4, STEEL);
        c.dot(u, y + 15, 2, SILVER);
    }
}

pub fn operating(c: &mut Canvas, g: &Game, t: f32) {
    c.r(0, 0, 640, 360, 0x59888a);
    for y in (0..230).step_by(23) {
        for x in (0..640).step_by(37) {
            c.r(
                x,
                y,
                36,
                22,
                if (x / 37 + y / 23) % 3 == 0 {
                    0x82a8a0
                } else {
                    0x789f9b
                },
            );
            c.r(x + 1, y + 1, 34, 1, 0x9ab8ab);
        }
    }
    c.r(0, 137, 640, 8, SLATE);
    c.r(0, 139, 640, 2, MINT);
    c.r(0, 213, 640, 43, 0x335862);
    c.r(0, 227, 640, 6, INK);
    tiles(c, 237, [0x3e626e, 0x547784, 0x648995]);
    // High bay and the articulated surgical lamp.
    c.frame(195, 0, 252, 159, INK, 0x285363);
    for x in (205..435).step_by(13) {
        c.r(x, 3, 2, 150, 0x345f6a);
    }
    for x in [211, 422] {
        c.frame(x, 13, 8, 127, SLATE, SILVER);
        c.r(x + 2, 16, 4, 120, LIGHT);
    }
    {
        #[cfg(debug_assertions)]
        let (dx, dy) = g.debug.offset("op_lamp");
        #[cfg(debug_assertions)]
        let mut layer = c.offset(dx, dy);
        #[cfg(debug_assertions)]
        let c = &mut layer;
        c.frame(234, -3, 58, 21, NIGHT, STEEL);
        for i in -5..=5 {
            c.line(
                265 + i,
                16,
                305 + i,
                41,
                if i.abs() > 3 { INK } else { STEEL },
            );
            c.line(
                305,
                41 + i,
                358,
                18 + i,
                if i.abs() > 3 { INK } else { SILVER },
            );
        }
        for (x, y) in [(264, 16), (305, 40), (358, 19)] {
            c.dot(x, y, 9, NIGHT);
            c.dot(x, y, 6, STEEL);
            c.dot(x, y, 3, SILVER);
        }
        c.frame(353, 20, 12, 30, INK, SILVER);
        c.oval(358, 57, 57, 28, NIGHT);
        c.oval(358, 55, 55, 25, STEEL);
        c.oval(358, 60, 52, 23, LIGHT);
        c.oval(358, 60, 48, 20, SLATE);
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.;
            let x = 358 + (a.cos() * 35.) as i32;
            let y = 60 + (a.sin() * 11.) as i32;
            c.oval(x, y, 8, 6, INK);
            c.oval(x, y, 7, 5, GOLD);
            c.oval(x, y - 1, 5, 4, WHITE);
        }
        c.oval(358, 61, 13, 8, NIGHT);
        c.oval(358, 60, 10, 6, MINT);
    }
    {
        #[cfg(debug_assertions)]
        let (dx, dy) = g.debug.offset("op_shelves");
        #[cfg(debug_assertions)]
        let mut layer = c.offset(dx, dy);
        #[cfg(debug_assertions)]
        let c = &mut layer;
        // Wall sockets and equipment shelf.
        c.frame(423, 121, 214, 11, INK, STEEL);
        c.r(425, 122, 210, 3, LIGHT);
        c.frame(420, 189, 217, 9, INK, STEEL);
        c.r(422, 190, 213, 3, LIGHT);
        for x in [490, 565] {
            c.r(x, 112, 3, 9, SLATE);
            c.r(x, 180, 3, 9, SLATE);
        }
        for x in [464, 605] {
            c.frame(x, 198, 9, 10, SLATE, SILVER);
        }
    }
    c.frame(454, 15, 164, 34, INK, SLATE);
    c.frame(458, 19, 156, 26, NIGHT, TEAL);
    c.cross(477, 32, 3, WHITE);
    let lab = g.c.levels[1] > 0;
    let trauma = g.c.levels[2] > 0;
    c.print(
        499,
        25,
        match g.file(g.c.cases) {
            crate::clinic::ECHO => "ECHO",
            crate::clinic::TRAUMA => "OP  04",
            _ => "OP  03",
        },
        MINT,
        2,
    );
    // Installed departments have a real presence behind the treatment bed.
    if lab {
        c.frame(246, 102, 84, 38, NIGHT, STEEL);
        c.frame(249, 105, 78, 32, INK, NIGHT);
        c.text(255, 111, "Echo", MINT);
        for i in 0..66 {
            let a = (t * 5. + i as f32 * 0.24).sin();
            let y = 127 + (a * (2. + (i % 18) as f32 * 0.22)) as i32;
            c.r(255 + i, y, 1, 2, MINT);
        }
        c.r(283, 139, 8, 8, STEEL);
        c.r(268, 147, 38, 3, SLATE);
    }
    if trauma {
        c.frame(339, 103, 71, 47, NIGHT, STEEL);
        c.frame(342, 106, 65, 41, SLATE, INK);
        c.center(374, 112, "Sog", LIGHT, 1);
        for j in 0..3 {
            c.frame(350 + j * 18, 125, 13, 16, STEEL, TEAL);
            c.r(353 + j * 18, 129, 7, 3, MINT);
        }
        c.line(399, 150, 409, 162, NIGHT);
        c.line(409, 162, 425, 162, NIGHT);
    }
    c.r(
        596,
        25,
        9,
        13,
        if (t * 2.5) as i32 % 3 == 0 {
            GOLD
        } else {
            MINT
        },
    );
    // Theatre trolley, instrument cabinets, counter tops.
    for (x, y) in [(15, 253), (450, 251)] {
        #[cfg(debug_assertions)]
        let (dx, dy) = g.debug.offset(if x == 15 { "op_trolley_left" } else { "op_trolley_right" });
        #[cfg(debug_assertions)]
        let mut layer = c.offset(dx, dy);
        #[cfg(debug_assertions)]
        let c = &mut layer;
        c.oval(x + 86, 327, 93, 13, SLATE);
        wheels(c, x, y + 55, 174);
        c.frame(x, y, 175, 59, NIGHT, STEEL);
        c.r(x + 1, y + 1, 173, 4, LIGHT);
        c.frame(x + 5, y + 7, 165, 46, INK, SLATE);
        c.r(x + 9, y + 10, 157, 1, SILVER);
        for u in [x + 9, x + 163] {
            c.dot(u, y + 29, 2, NIGHT);
        }
    }
    {
        #[cfg(debug_assertions)]
        let (dx, dy) = g.debug.offset("op_table");
        #[cfg(debug_assertions)]
        let mut layer = c.offset(dx, dy);
        #[cfg(debug_assertions)]
        let c = &mut layer;
        c.oval(317, 304, 137, 18, 0x345261);
        wheels(c, 229, 278, 175);
        c.frame(228, 269, 176, 15, INK, STEEL);
        c.frame(283, 230, 63, 46, INK, SILVER);
        c.frame(292, 237, 45, 34, STEEL, SLATE);
        c.r(301, 242, 27, 4, SILVER);
        c.frame(202, 211, 235, 23, NIGHT, STEEL);
        c.r(204, 214, 231, 6, LIGHT);
        c.r(205, 222, 229, 3, SLATE);
        c.oval(228, 196, 31, 16, INK);
        c.oval(228, 194, 30, 15, LIGHT);
        let breath = (t * 2.).sin().round() as i32;
        let id = g.identity(g.c.cases);
        let [_, shade, skin] = ward::skin(id);
        let cap = [MINT, GOLD, 0x9acaec, 0xf29a7a][id % 4];
        c.dot(240, 178 + breath, 24, NIGHT);
        c.dot(240, 178 + breath, 22, skin);
        c.oval(235, 163 + breath, 21, 10, INK);
        c.oval(235, 162 + breath, 19, 9, cap);
        c.r(229, 178 + breath, 6, 2, WOOD);
        c.r(244, 178 + breath, 6, 2, WOOD);
        if id % 2 == 0 {
            c.ring(232, 179 + breath, 6, INK);
            c.ring(247, 179 + breath, 6, INK);
            c.r(238, 178 + breath, 4, 1, INK);
        }
        c.frame(235, 183 + breath, 22, 12, INK, SEA);
        c.line(237, 185 + breath, 217, 178 + breath, WHITE);
        c.oval(339, 193 + breath, 87, 25, INK);
        c.oval(339, 193 + breath, 85, 23, TEAL);
        c.r(264, 187, 154, 29, SEA);
        c.r(264, 207, 157, 8, TEAL);
        for x in [269, 276, 361, 371, 399] {
            c.line(x, 188, x + 6, 209, TEAL);
        }
        c.frame(279, 183, 73, 24, INK, shade);
        c.r(281, 185, 69, 11, skin);
        c.frame(287, 182, 10, 25, SLATE, LIGHT);
        c.cross(292, 193, 1, RUST);
        if g.leg() {
            c.frame(344, 182, 14, 25, INK, PAPER);
            c.r(347, 183, 3, 23, RUST);
            c.oval(367, 187, 14, 20, INK);
            c.oval(367, 187, 12, 18, cap);
            c.r(376, 175, 3, 26, WHITE);
            for y in [183, 188, 193] {
                c.r(356, y, 9, 2, WHITE);
            }
        } else {
            c.oval(350, 194, 12, 11, skin);
    }
    if g.page == Page::Admission
        && let Some(s) = g.scene()
    {
        let ready = s.in_place(g.primary(), false);
        c.ring(319, 195, 16, INK);
        c.ring(319, 195, 15, if ready { MINT } else { GOLD });
        c.cross(319, 195, 2, if ready { TEAL } else { WOOD });
    }
    }
    {
        #[cfg(debug_assertions)]
        let (dx, dy) = g.debug.offset("op_display");
        #[cfg(debug_assertions)]
        let mut layer = c.offset(dx, dy);
        #[cfg(debug_assertions)]
        let c = &mut layer;
        // Medical display fixed to the wall.
        c.frame(12, 14, 169, 147, NIGHT, STEEL);
        c.frame(16, 18, 161, 139, SILVER, INK);
        c.r(20, 22, 153, 22, TEAL);
        c.text(27, 30, g.patient().name, WHITE);
        c.right(164, 30, &format!("{} J.", g.patient().age), MINT);
        for (i, w) in wrap(g.patient().complaint, 24).iter().enumerate() {
            c.text(27, 53 + i as i32 * 11, w, PAPER);
        }
        c.dash(27, 80, 137, STEEL);
        c.text(
            27,
            89,
            if g.training() {
                "Übungsfall"
            } else if g.returning(g.c.cases).is_some() {
                "Nachsorge   Ziel +12 $"
            } else if g.file(g.c.cases) == crate::clinic::TRAUMA {
                "Splitter-OP   Ziel +12 $"
            } else if g.file(g.c.cases) == crate::clinic::ECHO {
                "Echoambulanz   +12 $"
            } else if g.vip() {
                "VIP +52 $   Ziel +12 $"
            } else if g.patient().sensitive {
                "Empfindlich  Ziel +12 $"
            } else {
                "Zusatz  +12 $"
            },
            GOLD,
        );
        let goal = if g.training() {
            "Sonde auf das Kreuz ziehen"
        } else {
            g.goal_text()
        };
        for (i, w) in wrap(goal, 23).iter().enumerate() {
            c.text(27, 104 + i as i32 * 11, w, LIGHT);
        }
        c.text(
            27,
            137,
            if g.training() {
                "Ohne Zeitlimit"
            } else {
                match g.order() {
                    Some(task) => task.kind().label(),
                    _ if g.is_film(g.c.cases) => "Röntgen erforderlich",
                    _ if g.special().is_some() => "Sonde erforderlich",
                    _ => "Befund mildert Schaden",
                }
            },
            MINT,
        );
    }
}

pub fn wrap(s: &str, limit: usize) -> Vec<String> {
    let mut out = vec![];
    let mut line = String::new();
    for word in s.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > limit {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

pub fn loose(c: &mut Canvas, g: &Game, p: Vec2, t: f32) {
    let Some(s) = g.scene() else { return };
    let active = g.free_room() && !g.paused;
    let cursor = if active { p } else { Vec2::splat(-200.) };
    if active && s.hover(p).is_none() && !s.dragging() {
        let mark = |c: &mut Canvas, kind: Kind, label: &str| {
            if let Some(at) = s.pos(kind) {
                props::tag(
                    c,
                    at - vec2(0., kind.half().y + 15. + (t * 3.).sin()),
                    label,
                    GOLD,
                );
            }
        };
        match g.page {
            Page::Desk => {
                mark(
                    c,
                    Kind::File,
                    if g.parked.is_some() {
                        "Fortsetzen"
                    } else if g.can_choose() {
                        "Fall wählen"
                    } else {
                        "Fall öffnen"
                    },
                );
                if g.parked.is_none() && !g.training() {
                    mark(c, Kind::Terminal, "Klinik-PC");
                }
                if g.parked.is_none() && s.hint_time > 0. {
                    mark(c, Kind::Phone, "Anruf");
                }
            }
            Page::Admission => {
                mark(c, g.primary(), g.primary().label());
            }
            Page::Work => {
                if let Some(b) = &g.table {
                    mark(c, b.task.kind(), "Weiter");
                }
            }
            _ => {}
        }
    }
    let mut label = None;
    if active
        && g.page == Page::Admission
        && let Some(index) = s.held().or_else(|| s.hover(p))
        && let Some((_, kind, at, _)) = s.objects().find(|it| it.0 == index)
        && kind == g.primary()
    {
        let path = ARM - at;
        let mut d = 24. + (t * 32.) % 11.;
        while g.prefs.guides && d < path.length() - 19. {
            let pt = at + path.normalize() * d;
            c.dot(pt.x as i32, pt.y as i32, 2, INK);
            c.dot(pt.x as i32, pt.y as i32, 1, GOLD);
            d += 11.;
        }
        label = Some(if s.in_place(g.primary(), false) {
            "Jetzt loslassen"
        } else if s.dragging() {
            "Langsam zum Kreuz"
        } else {
            "Klick oder zum Kreuz ziehen"
        });
    }
    if g.page == Page::Desk
        && !s.dragging()
        && !g.training()
        && let Some(i) = s.hover(cursor)
        && let Some((_, kind, _, _)) = s.objects().find(|it| it.0 == i)
    {
        label = match kind {
            Kind::Globe => Some("Projekte und Verlauf"),
            Kind::Clock => Some("Schichtkasse öffnen"),
            Kind::PenCup => Some("Personal und Handel"),
            Kind::Kit => Some("Lager öffnen"),
            Kind::Terminal | Kind::Keyboard => Some("Klinik-PC öffnen"),
            _ => None,
        };
    }
    props::draw(c, s, cursor, label);
}
