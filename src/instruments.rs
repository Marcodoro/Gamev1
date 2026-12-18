//! Draw from the same world coordinates and thresholds as the physical tools.
use crate::{pixel::*, table::Table};
use bevy::math::Vec2;

fn reticle(c: &mut Canvas, at: Vec2, r: i32, ready: bool) {
    let (x, y) = (at.x as i32, at.y as i32);
    let col = if ready { MINT } else { GOLD };
    c.ring(x, y, r + 1, NIGHT);
    c.ring(x, y, r, col);
    for d in [-1, 1] {
        c.r(x + r * d - 2, y - 1, 5, 3, col);
        c.r(x - 1, y + r * d - 2, 3, 5, col);
    }
}
fn flake(c: &mut Canvas, x: i32, y: i32, col: Ink) {
    c.cross(x, y, 2, col);
    for d in [-1, 1] {
        c.line(x - 6, y - 6 * d, x + 6, y + 6 * d, col);
    }
}
pub fn syringe(c: &mut Canvas, b: &Table, t: f32) {
    let a = usize::from(b.targets[0] == Table::PORTS[1]);
    let mut colors = [0x5bc9da, 0xff925c];
    if b.shadow {
        colors[a] = 0xd896ff;
    }
    let serum = colors[a];
    let pulse = (t * 4.).sin().round() as i32;
    let full = b.completed[0];
    let fraction = if full { 1. - b.progress } else { b.progress };
    for (i, p) in Table::PORTS.into_iter().enumerate() {
        let x = p.x as i32;
        let y = p.y as i32;
        let active = i == a && !full;
        c.frame(x - 24, y - 25, 77, 50, NIGHT, SLATE);
        c.frame(x - 21, y - 22, 71, 44, STEEL, INK);
        c.frame(x + 19, y - 14, 24, 30, NIGHT, LIGHT);
        c.frame(x + 22, y - 19, 18, 6, NIGHT, STEEL);
        let fluid = if i == a {
            if full {
                2
            } else {
                22 - (20. * fraction) as i32
            }
        } else {
            22
        };
        c.r(x + 21, y + 14 - fluid, 20, fluid, colors[i]);
        c.r(x + 22, y - 10, 2, 20, WHITE);
        c.frame(x + 25, y - 6, 13, 14, NIGHT, PAPER);
        c.center(
            x + 31,
            y - 2,
            if b.shadow && i == a {
                "X"
            } else if i == 0 {
                "A"
            } else {
                "B"
            },
            INK,
            1,
        );
        c.dot(x, y, 11, NIGHT);
        c.dot(x, y, 8, colors[i]);
        c.dot(x, y, 4, INK);
        if active {
            reticle(c, p, 16 + pulse, b.ready());
        }
    }
    c.frame(28, 78, 97, 32, INK, NIGHT);
    c.text(
        36,
        84,
        if full {
            "2  Injizieren"
        } else {
            "1  Aufziehen"
        },
        WHITE,
    );
    c.text(
        36,
        98,
        if b.shadow {
            "Nulllicht X"
        } else if a == 0 {
            "Serum A"
        } else {
            "Serum B"
        },
        serum,
    );
    let target = b.targets[1];
    let (tx, ty) = (target.x as i32, target.y as i32);
    for i in 0..7 {
        let d = Vec2::from_angle(i as f32 * 0.89) * (21. + (t * 3. + i as f32).sin() * 3.);
        let xy = target + d;
        if !full || b.progress < (i + 1) as f32 / 7. {
            c.dot(xy.x as i32, xy.y as i32, 3, 0xce704e);
            c.cross(xy.x as i32, xy.y as i32, 1, GOLD);
        }
    }
    c.dot(tx, ty, 12, WOOD);
    c.dot(tx, ty, 10, if full { TEAL } else { 0xbd7147 });
    c.cross(tx, ty, 2, PAPER);
    if full {
        reticle(c, target, 15 + pulse, b.ready());
    }
    if b.broken {
        return;
    }
    let pos = b.pos();
    let x = pos.x.round() as i32;
    let y = pos.y.round() as i32;
    let fill = (fraction * 33.).round() as i32;
    c.frame(x - 24, y - 4, 51, 17, SLATE, SLATE);
    // Graduated transparent barrel. The plunger follows partial presses.
    c.frame(x - 21, y - 10, 44, 21, NIGHT, SILVER);
    c.r(x - 19, y - 8, 40, 17, LIGHT);
    c.r(x + 19 - fill, y - 7, fill, 15, serum);
    c.frame(x + 22, y - 5, 8, 11, INK, GOLD);
    c.r(x + 30, y - 1, 12, 3, INK);
    c.r(x + 30, y - 1, 11, 1, WHITE);
    c.r(x - 18, y - 7, 37, 2, WHITE);
    for i in 0..9 {
        c.r(
            x - 15 + i * 4,
            y - 8,
            1,
            if i % 2 == 0 { 5 } else { 3 },
            SLATE,
        );
    }
    c.frame(x - 26, y - 3, 45 - fill, 7, INK, STEEL);
    c.r(x + 15 - fill, y - 7, 5, 15, INK);
    c.frame(x - 23, y - 13, 5, 27, NIGHT, STEEL);
    let end = x - 31 - fill / 3;
    c.frame(end, y - 3, x - 22 - end, 7, INK, SILVER);
    c.frame(end - 3, y - 10, 7, 21, NIGHT, CORAL);
    c.ring(x + 41, y, 5, INK);
    c.ring(x + 41, y, 4, if b.ready() { MINT } else { WHITE });
}
pub fn cool(c: &mut Canvas, b: &Table, t: f32) {
    let ice = Table::ICE;
    c.frame(292, 65, 94, 53, NIGHT, STEEL);
    c.frame(295, 68, 88, 47, LIGHT, 0x285679);
    for i in 0..7 {
        let u = 303 + i * 11;
        let v = 95 + i * 5 % 9;
        c.frame(u - 4, v - 4, 11, 11, TEAL, 0x80cddd);
        c.r(u - 2, v - 2, 5, 2, LIGHT);
    }
    c.center(
        339,
        74,
        if b.double_pack {
            "Doppelpack"
        } else {
            "Eisfach"
        },
        WHITE,
        1,
    );
    if b.needs_ice {
        reticle(c, ice, 21, b.ready());
    }
    for (i, p) in b.targets.iter().enumerate() {
        let x = p.x as i32;
        let y = p.y as i32;
        if b.completed[i] {
            c.dot(x, y, 15, TEAL);
            flake(c, x, y, MINT);
            continue;
        }
        c.dot(x, y, 15, RUST);
        c.dot(x, y, 12, CORAL);
        c.center(x, y - 4, if i == 0 { "1" } else { "2" }, INK, 1);
        for j in -1..=1 {
            let u = x + j * 8;
            let v = y - 19 - ((t * 13. + j as f32 * 2.).rem_euclid(7.)) as i32;
            c.line(u, v, u + 2, v - 4, GOLD);
            c.line(u + 2, v - 4, u, v - 7, PAPER);
        }
        if i == b.goal() && !b.needs_ice {
            reticle(c, *p, 18, b.ready());
        }
    }
    if b.broken {
        return;
    }
    let (x, y) = (b.pos().x as i32, b.pos().y as i32);
    c.oval(x + 3, y + 10, 23, 9, SLATE);
    c.frame(
        x - 23,
        y - 14,
        47,
        29,
        NIGHT,
        if b.needs_ice { GOLD } else { LIGHT },
    );
    c.frame(
        x - 20,
        y - 11,
        41,
        23,
        INK,
        if b.needs_ice { WOOD } else { 0x458cb5 },
    );
    for u in [-16, 16] {
        c.r(x + u, y - 8, 2, 17, SILVER);
    }
    flake(c, x, y, if b.needs_ice { GOLD } else { WHITE });
}
pub fn xray(c: &mut Canvas, b: &Table, t: f32) {
    for y in [105, 238] {
        c.frame(72, y, 283, 10, NIGHT, STEEL);
        c.r(79, y + 2, 269, 2, SILVER);
        for x in (80..350).step_by(10) {
            c.r(x, y + 5, 1, 3, SLATE);
        }
    }
    let edge = b.scan_edge() as i32;
    let (left, right) = if b.reverse_scan() {
        (edge, 330)
    } else {
        (95, edge)
    };
    for x in left..right {
        c.r(
            x,
            115,
            1,
            123,
            if x % 12 == 0 { 0x1e4355 } else { 0x173447 },
        );
        let y = 173 - (x - 210) / 15;
        let split = !b.glass && (x - 218 - 2 * b.scan_offset).abs() < 4;
        for dy in [-14, 14] {
            let h = if (x - 205).abs() > 94 { 10 } else { 6 };
            if !split {
                c.r(x, y + dy - h, 1, 2 * h, SILVER);
                c.r(x, y + dy - h + 2, 1, 2 * h - 4, 0x507987);
                c.r(x, y + dy - h + 1, 1, 2, MINT);
            }
        }
        if x % 18 == 0 {
            c.r(x, 119, 1, 4, STEEL);
        }
    }
    if b.glass {
        for p in b.targets {
            let (x, y) = (p.x as i32, p.y as i32);
            if x - 9 > left && x + 9 < right {
                c.ring(x, y, 9, GOLD);
                c.line(x - 4, y + 6, x + 2, y - 6, WHITE);
                c.line(x, y + 6, x + 2, y - 6, WHITE);
            }
        }
    }
    c.frame(124, 67, 205, 27, INK, NIGHT);
    c.text(136, 77, "Röntgen", MINT);
    c.bar(190, 77, 90, b.progress, MINT, SLATE);
    c.right(316, 77, &format!("{}%", (b.progress * 100.) as i32), PAPER);
    if b.broken {
        return;
    }
    let x = b.pos().x.round() as i32;
    for y in [103, 237] {
        c.frame(x - 15, y, 31, 13, NIGHT, SILVER);
        c.r(x - 8, y + 4, 17, 5, SLATE);
    }
    c.frame(x - 10, 115, 21, 124, NIGHT, SLATE);
    c.r(x + 5, 117, 3, 120, MINT);
    c.r(x + 6, 117, 1, 120, WHITE);
    c.frame(x - 15, 154, 31, 42, NIGHT, GOLD);
    for i in 0..6 {
        c.r(x - 10, 161 + i * 5, 21, 2, WOOD);
    }
    let u = (if b.reverse_scan() { 93 } else { 332 }) + (t * 3.).sin() as i32;
    for i in 0..8 {
        c.r(
            u + if b.reverse_scan() { -i } else { i },
            167 + i,
            2,
            17 - i * 2,
            GOLD,
        );
    }
}
