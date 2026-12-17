//! Original pixel sprites, inverse-mapped onto each moving collider.
use crate::{
    pixel::*,
    room::{Kind, Room, Scene, surfaces},
};
use Kind::*;
use bevy::math::{Vec2, vec2};
use std::sync::OnceLock;

const SIDE: i32 = 96;
fn atlas() -> &'static [Vec<u8>] {
    static DATA: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut sprites = vec![Vec::new(); Books as usize + 1];
        for kind in [
            Phone, Mug, Plant, Lamp, File, Kit, Badge, Globe, PenCup, Clock, Terminal, Keyboard,
            Case, Scanner, Forceps, Splint, Press, Dressing, Flask, Tank, Monitor, Tube, Syringe,
            Xray, Ice, Ball, Books, Radio,
        ] {
            let mut raw = vec![0; W * H * 4];
            sprite(&mut Canvas::new(&mut raw), kind);
            sprites[kind as usize] = raw
                .chunks_exact(W * 4)
                .take(SIDE as usize)
                .flat_map(|row| &row[..(SIDE * 4) as usize])
                .copied()
                .collect();
        }
        sprites
    })
}
pub fn paint(c: &mut Canvas, kind: Kind, pos: Vec2, angle: f32) {
    let raw = &atlas()[kind as usize];
    let (sin, cos) = angle.sin_cos();
    let half = kind.half();
    let w = (half.x * cos.abs() + half.y * sin.abs()).ceil() as i32 + 3;
    let h = (half.y * cos.abs() + half.x * sin.abs()).ceil() as i32 + 3;
    let (x, y) = (pos.x.round() as i32, pos.y.round() as i32);
    for j in -h..=h {
        if !(0..H as i32).contains(&(y + j)) {
            continue;
        }
        for i in -w..=w {
            if !(0..W as i32).contains(&(x + i)) {
                continue;
            }
            let u = 48 + (i as f32 * cos + j as f32 * sin).round() as i32;
            let v = 48 + (j as f32 * cos - i as f32 * sin).round() as i32;
            if !(0..SIDE).contains(&u) || !(0..SIDE).contains(&v) {
                continue;
            }
            let start = ((v * SIDE + u) * 4) as usize;
            if raw[start + 3] != 0 {
                let idx = ((y + j) as usize * W + (x + i) as usize) * 4;
                c.0[idx..idx + 4].copy_from_slice(&raw[start..start + 4]);
            }
        }
    }
}

fn sprite(c: &mut Canvas, kind: Kind) {
    let (x, y) = (48, 48);
    match kind {
        Syringe => {
            c.frame(31, 43, 29, 11, NIGHT, WHITE);
            c.r(35, 47, 23, 5, SEA);
            c.r(27, 46, 6, 4, SLATE);
            c.frame(23, 41, 5, 14, INK, CORAL);
            c.frame(59, 45, 5, 7, INK, TEAL);
            c.r(64, 47, 10, 2, NIGHT);
            c.r(64, 47, 9, 1, WHITE);
            for i in 0..5 {
                c.r(35 + i * 5, 44, 1, 4, INK);
            }
        }
        Xray => {
            c.frame(26, 31, 44, 34, NIGHT, STEEL);
            c.frame(29, 34, 38, 26, SILVER, INK);
            for y in [42, 51] {
                c.r(37, y, 22, 3, MINT);
                for i in [37, 59] {
                    c.dot(i, y + 1, 3, LIGHT);
                }
            }
            c.r(32, 62, 10, 1, GOLD);
        }
        Ice => {
            c.frame(30, 36, 36, 24, NIGHT, 0x68cbd6);
            c.frame(33, 39, 30, 18, TEAL, 0x3e92ac);
            c.cross(48, 48, 2, WHITE);
            c.line(42, 42, 54, 54, WHITE);
            c.line(54, 42, 42, 54, WHITE);
        }
        Ball => {
            c.dot(48, 48, 14, NIGHT);
            c.dot(48, 48, 13, RUST);
            c.dot(47, 45, 10, CORAL);
            for i in -12..=12 {
                c.r(45 + i * i / 22, 48 + i, 2, 1, PAPER);
            }
            c.r(36, 47, 24, 2, PAPER);
            c.dot(41, 42, 2, WHITE);
        }
        Books => {
            for (j, col) in [RUST, TEAL, WOOD].into_iter().enumerate() {
                let x = 29 + (j as i32 % 2) * 3;
                let y = 35 + j as i32 * 9;
                c.frame(x, y, 35, 9, NIGHT, col);
                c.r(x + 4, y + 2, 29, 5, PAPER);
                c.r(x + 9, y + 5, 23, 1, RULE);
            }
        }
        Radio => {
            c.frame(27, 34, 42, 28, NIGHT, WOOD);
            c.frame(29, 36, 38, 24, BROWN, 0xc17a41);
            c.dot(40, 48, 10, NIGHT);
            c.dot(40, 48, 8, SLATE);
            c.dot(40, 48, 4, INK);
            c.frame(51, 39, 14, 7, INK, GOLD);
            c.r(58, 40, 1, 5, RUST);
            for x in [54, 62] {
                c.dot(x, 53, 4, NIGHT);
                c.dot(x, 53, 2, SILVER);
            }
        }
        Phone => {
            c.frame(35, 26, 26, 44, NIGHT, SLATE);
            c.frame(37, 27, 22, 42, STEEL, INK);
            c.frame(38, 33, 20, 29, NIGHT, TEAL);
            c.r(44, 29, 8, 1, SILVER);
            c.r(46, 64, 5, 3, MINT);
            c.text(41, 36, "03", MINT);
            for (dx, dy) in [(0, 0), (2, 2), (4, 4), (6, 6), (8, 7)] {
                c.r(41 + dx, 47 + dy, 4, 3, WHITE);
            }
            c.r(41, 45, 5, 4, WHITE);
            c.r(50, 52, 4, 5, WHITE);
            c.r(53, 34, 3, 2, GOLD);
        }
        Mug => {
            c.ring(56, 48, 7, NIGHT);
            c.ring(56, 48, 6, PAPER);
            c.ring(56, 48, 5, WOOD);
            c.frame(34, 36, 21, 24, NIGHT, RUST);
            c.oval(44, 59, 10, 3, NIGHT);
            c.oval(44, 57, 9, 3, CORAL);
            c.r(35, 38, 16, 19, CORAL);
            c.r(37, 39, 2, 15, 0xffac75);
            c.oval(44, 36, 11, 4, NIGHT);
            c.oval(44, 36, 10, 3, PAPER);
            c.oval(44, 36, 8, 2, BROWN);
            c.cross(45, 48, 2, WHITE);
        }
        Lamp => {
            c.oval(48, 77, 19, 4, NIGHT);
            c.oval(48, 75, 18, 4, SLATE);
            c.oval(48, 74, 14, 2, STEEL);
            for i in -2i32..=2 {
                c.line(48 + i, 73, 61 + i, 45, NIGHT);
                c.line(61 + i, 45, 45 + i, 22, NIGHT);
            }
            c.line(48, 73, 61, 45, SILVER);
            c.line(61, 45, 45, 22, SILVER);
            for (a, b) in [(48, 72), (61, 45), (45, 22)] {
                c.dot(a, b, 5, NIGHT);
                c.dot(a, b, 3, GOLD);
                c.r(a - 2, b, 5, 1, WOOD);
            }
            for i in 0..15 {
                c.r(37 - i * 2 / 3, 21 + i, 16 + i * 4 / 3, 1, NIGHT);
                c.r(39 - i * 2 / 3, 22 + i, 12 + i * 4 / 3, 1, TEAL);
                c.r(40 - i * 2 / 3, 22 + i, 3, 1, SEA);
            }
            c.oval(45, 36, 19, 5, NIGHT);
            c.oval(45, 36, 17, 3, GOLD);
            c.oval(45, 36, 10, 2, WHITE);
        }
        File => {
            c.frame(20, 29, 29, 15, BROWN, GOLD);
            c.frame(20, 33, 55, 34, BROWN, 0xca8535);
            c.frame(23, 32, 49, 31, WOOD, PAPER);
            c.r(26, 35, 42, 12, WHITE);
            c.cross(34, 41, 2, RUST);
            c.text(43, 38, "Akte", INK);
            c.frame(20, 48, 56, 19, BROWN, GOLD);
            c.r(21, 49, 54, 2, WHITE);
            c.frame(34, 54, 29, 9, WOOD, PAPER);
            c.r(39, 58, 18, 1, INK);
            c.r(65, 30, 4, 9, SLATE);
            c.r(66, 31, 2, 6, SILVER);
        }
        Kit | Case => {
            let case = kind == Case;
            let w = if case { 18 } else { 27 };
            let top = if case { 28 } else { 31 };
            c.frame(38, top, 20, 10, NIGHT, STEEL);
            c.r(41, top + 3, 14, 6, INK);
            c.frame(
                x - w,
                top + 6,
                w * 2,
                36 - (top - 28),
                NIGHT,
                if case { WOOD } else { TEAL },
            );
            c.r(
                x - w + 2,
                top + 8,
                w * 2 - 4,
                2,
                if case { GOLD } else { MINT },
            );
            c.r(x - w + 1, top + 16, w * 2 - 2, 2, NIGHT);
            for dx in [-w + 5, w - 9] {
                c.frame(x + dx, top + 12, 6, 10, NIGHT, GOLD);
            }
            if case {
                c.cross(48, 54, 2, GOLD);
            } else {
                for i in 0..4 {
                    c.line(41 + i, 60, 54 + i, 47, WHITE);
                }
                c.dot(55, 46, 5, WHITE);
                c.dot(58, 43, 4, TEAL);
                c.dot(43, 58, 3, WHITE);
                c.dot(43, 58, 1, INK);
            }
        }
        Badge => {
            c.frame(30, 34, 36, 28, NIGHT, STEEL);
            c.r(32, 36, 32, 24, WHITE);
            c.r(32, 36, 32, 5, SEA);
            c.frame(42, 33, 12, 5, INK, SILVER);
            c.r(34, 43, 11, 14, STEEL);
            c.dot(39, 48, 4, 0xffbc8c);
            c.r(35, 44, 9, 3, WOOD);
            c.r(35, 53, 9, 4, TEAL);
            c.text(47, 45, "Mia", INK);
            c.r(47, 54, 13, 1, SLATE);
        }
        Globe => {
            c.oval(48, 69, 15, 3, NIGHT);
            c.r(46, 56, 5, 13, WOOD);
            c.ring(48, 44, 20, GOLD);
            c.dot(48, 44, 18, NIGHT);
            c.dot(48, 44, 16, 0x43789b);
            c.dot(46, 42, 14, 0x6199ae);
            for (a, b, w, h) in [
                (41, 36, 6, 5),
                (48, 42, 5, 6),
                (49, 49, 4, 7),
                (57, 37, 5, 4),
                (37, 46, 3, 3),
            ] {
                c.oval(a, b, w, h, 0x80b37e);
            }
            c.line(36, 59, 60, 29, RULE);
            c.r(39, 33, 5, 2, LIGHT);
        }
        PenCup => {
            for (sx, ex, h, col) in [
                (40, 42, 30, CORAL),
                (47, 47, 25, GOLD),
                (55, 52, 30, MINT),
                (59, 54, 22, STEEL),
            ] {
                for i in 0..3 {
                    c.line(sx + i, 60 - h, ex + i, 55, if i == 0 { NIGHT } else { col });
                }
            }
            c.frame(36, 46, 24, 21, NIGHT, SLATE);
            c.r(38, 47, 20, 3, SILVER);
            for i in 0..5 {
                c.r(39 + i * 4, 52, 1, 11, STEEL);
            }
        }
        Clock => {
            c.frame(36, 57, 24, 8, NIGHT, WOOD);
            c.r(41, 59, 14, 6, 0xc96b42);
            for a in [38, 58] {
                c.dot(a, 37, 6, NIGHT);
                c.dot(a, 37, 5, CORAL);
            }
            c.dot(x, y, 15, NIGHT);
            c.dot(x, y, 13, RUST);
            c.dot(x, y, 11, PAPER);
            c.line(x, y, 41, 45, INK);
            c.line(x, y, 49, 40, INK);
            c.dot(x, y, 2, RUST);
        }
        Plant => {
            for (a, b) in [
                (32, 39),
                (62, 37),
                (51, 31),
                (42, 35),
                (36, 48),
                (60, 46),
                (47, 42),
            ] {
                c.line(48, 59, a, b, INK);
                c.oval(a, b, 6, 9, INK);
                c.oval(a, b, 5, 8, if a % 2 == 0 { TEAL } else { SEA });
                c.line(a - 1, b - 5, a, b + 6, 0x84b774);
            }
            c.frame(36, 55, 24, 19, NIGHT, WOOD);
            c.r(38, 58, 14, 13, 0xc26742);
            c.frame(33, 52, 30, 7, NIGHT, 0xdf8555);
            c.r(35, 53, 23, 1, PAPER);
        }
        Terminal | Monitor => {
            let pc = kind == Terminal;
            let w = if pc { 34 } else { 32 };
            let top = if pc { 20 } else { 23 };
            c.frame(28, 60, 40, 48 - top, NIGHT, STEEL);
            c.frame(23, 86 - top, 50, 10, NIGHT, SLATE);
            c.frame(
                48 - w,
                top,
                w * 2,
                46,
                NIGHT,
                if pc { RULE } else { SILVER },
            );
            c.r(50 - w, top + 2, w * 2 - 4, 2, WHITE);
            c.frame(52 - w, top + 5, w * 2 - 12, 32, SLATE, 0x103036);
            if pc {
                c.text(25, 31, "Klinik", MINT);
                c.r(25, 42, 37, 1, TEAL);
                c.text(25, 46, "> Büro", GOLD);
            } else {
                for j in 0..44 {
                    let dy = [0, 0, 1, -1, 0, 2, 2, -3, -9, 4, 2, 0, 0, -1, -2, 0]
                        .get(j % 25)
                        .copied()
                        .unwrap_or(0);
                    c.r(24 + j as i32, 43 + dy, 1, 3, MINT);
                }
                c.text(55, 30, "72", GOLD);
            }
            c.r(70, top + 39, 7, 3, TEAL);
            c.r(23, top + 40, 30, 1, STEEL);
        }
        Keyboard => {
            c.frame(22, 41, 52, 14, NIGHT, SILVER);
            for i in 0..9 {
                for j in 0..2 {
                    c.r(25 + i * 5, 43 + j * 4, 4, 3, SLATE);
                }
            }
            c.r(37, 52, 20, 1, INK);
        }
        Scanner | Press => {
            c.dot(x, y, 17, NIGHT);
            c.dot(x, y, 15, if kind == Scanner { GOLD } else { STEEL });
            c.dot(x, y, 12, SLATE);
            c.dot(x, y - 1, 10, INK);
            if kind == Scanner {
                c.ring(x, y - 1, 8, MINT);
                c.cross(x, y - 1, 1, LIGHT);
            } else {
                c.dot(x, y - 1, 8, CORAL);
                c.r(44, 42, 7, 2, WHITE);
            }
        }
        Forceps => {
            for dy in [-1, 1] {
                for i in -2i32..=2 {
                    let color = if i.abs() == 2 { NIGHT } else { LIGHT };
                    c.line(24, 48 + dy * 4 + i, 48, 48 + i, color);
                    c.line(48, 48 + i, 76, 48 + dy * 5 + i, color);
                }
                c.dot(24, 48 + dy * 4, 5, INK);
                c.dot(24, 48 + dy * 4, 4, GOLD);
                c.dot(24, 48 + dy * 4, 2, SLATE);
            }
            c.dot(48, 48, 4, INK);
            c.dot(48, 48, 2, STEEL);
        }
        Splint => {
            c.frame(16, 40, 64, 16, NIGHT, STEEL);
            c.r(18, 42, 60, 2, WHITE);
            for a in [24, 72] {
                c.dot(a, y, 6, GOLD);
                c.dot(a, y, 4, SLATE);
            }
            for a in (32..67).step_by(5) {
                c.r(a, 45, 2, 7, SILVER);
            }
        }
        Dressing => {
            c.frame(28, 35, 40, 26, NIGHT, RULE);
            c.r(30, 36, 36, 20, WHITE);
            c.r(30, 37, 36, 4, CORAL);
            c.r(33, 45, 30, 9, GOLD);
            c.r(42, 44, 12, 11, PAPER);
            c.cross(x, 49, 1, RUST);
        }
        Flask | Tube => {
            let w = if kind == Flask { 11 } else { 7 };
            c.frame(48 - w, 38, w * 2, 28, INK, SILVER);
            c.r(
                49 - w,
                49,
                w * 2 - 2,
                15,
                if kind == Flask { SEA } else { CORAL },
            );
            c.frame(43, 30, 10, 11, INK, SILVER);
            c.r(41, 28, 14, 6, INK);
            c.r(42, 29, 12, 3, if kind == Flask { GOLD } else { CORAL });
            c.r(50 - w, 40, 2, 22, WHITE);
            c.cross(x, 54, 1, WHITE);
        }
        Tank => {
            c.frame(43, 9, 10, 19, INK, STEEL);
            c.frame(39, 10, 18, 6, NIGHT, GOLD);
            c.oval(48, 32, 16, 12, NIGHT);
            c.oval(48, 32, 14, 10, SILVER);
            c.frame(32, 31, 32, 56, NIGHT, TEAL);
            c.r(34, 32, 28, 12, SILVER);
            c.r(37, 32, 3, 50, LIGHT);
            c.r(41, 52, 20, 13, LIGHT);
            c.text(45, 55, "02", INK);
            c.r(34, 78, 28, 5, SLATE);
        }
    }
}
pub fn draw(c: &mut Canvas, scene: &Scene, p: Vec2, custom: Option<&str>) {
    let hover = scene.held().or_else(|| scene.hover(p));
    let mut lifted = None;
    let mut info = None;
    for (i, kind, at, angle) in scene.objects() {
        let ground = surfaces(scene.room)
            .iter()
            .filter(|&&(l, r, y)| at.x >= l as f32 && at.x <= r as f32 && at.y < y as f32)
            .map(|&(_, _, y)| y)
            .min()
            .unwrap_or(348);
        let w = kind.half().x as i32;
        let lift = ((ground as f32 - at.y - kind.half().y).max(0.) / 9.).min(14.) as i32;
        c.oval(
            at.x as i32 + lift / 2,
            ground,
            (w - lift).max(5),
            if lift > 5 { 2 } else { 3 },
            if scene.room == Room::Study {
                BROWN
            } else {
                SLATE
            },
        );
        let velocity = scene.velocity(i);
        if velocity.length() > 275. {
            let axis = velocity.normalize();
            let speed = (velocity.length() / 31.).min(32.);
            for j in -1..=1 {
                let origin =
                    at - axis * (kind.half().min_element() + 5.) + axis.perp() * j as f32 * 6.;
                let end = origin - axis * if j == 0 { speed } else { speed * 0.52 };
                c.line(
                    origin.x as i32,
                    origin.y as i32,
                    end.x as i32,
                    end.y as i32,
                    if j == 0 { WHITE } else { SILVER },
                );
            }
        }
        if scene.held() == Some(i) {
            lifted = Some((kind, at, angle));
        } else {
            paint(c, kind, at, angle);
            // Local decoration stays on the moving, rotating object.
            let local = |v: Vec2| at + Vec2::from_angle(angle).rotate(v);
            if kind == Clock {
                let tip =
                    local(Vec2::from_angle(scene.time.floor() * std::f32::consts::TAU / 60.) * 9.);
                c.line(at.x as i32, at.y as i32, tip.x as i32, tip.y as i32, RUST);
            } else if kind == Mug && angle.cos() > 0.93 && velocity.length() < 18. {
                let rim = local(vec2(-3., -14.));
                for j in 0..3 {
                    let age = (scene.time * 0.7 + j as f32 / 3.).fract();
                    let u = rim.x + (age * 7. + j as f32).sin() * 3.;
                    let v = rim.y - age * 14.;
                    c.r(
                        u as i32,
                        v as i32,
                        1,
                        3,
                        if age < 0.6 { WHITE } else { SILVER },
                    );
                }
            } else if kind == Phone && (scene.time * 2.7).cos() > 0.45 {
                let led = local(vec2(6., -13.));
                c.dot(led.x as i32, led.y as i32, 1, WHITE);
            } else if kind == Lamp && !scene.glow {
                for i in -16..=16 {
                    for j in -3..=3 {
                        if i * i + 24 * j * j < 320 {
                            let pos = local(vec2((i - 3) as f32, (j - 12) as f32));
                            c.r(pos.x as i32, pos.y as i32, 2, 2, SLATE);
                        }
                    }
                }
            }
        }
        if Some(i) == hover {
            info = Some((kind, at));
        }
    }
    for (at, angle, color, size) in scene.debris() {
        let d = Vec2::from_angle(angle) * size as f32;
        for i in [-1, 0, 1] {
            c.line(
                (at.x - d.x) as i32,
                (at.y - d.y) as i32 + i,
                (at.x + d.x) as i32,
                (at.y + d.y) as i32 + i,
                if i == 1 { NIGHT } else { color },
            );
        }
    }
    if let Some((kind, at, angle)) = lifted {
        paint(c, kind, at, angle);
    }
    if let Some((loc, time)) = scene.impact {
        let age = scene.time - time;
        if age < 0.24 {
            if age < 0.11 {
                c.ring(
                    loc.x as i32,
                    loc.y as i32,
                    4 + (age * 215.) as i32,
                    if age < 0.055 { WHITE } else { GOLD },
                );
            }
            for j in 0..11 {
                let axis = Vec2::from_angle(0.57 * j as f32);
                let a = loc + axis * (age * 126. + 6.);
                let b = a + axis * (10. - age * 34.);
                c.line(
                    a.x as i32,
                    a.y as i32,
                    b.x as i32,
                    b.y as i32,
                    if j % 2 == 0 { WHITE } else { GOLD },
                );
            }
        }
    }
    if let Some((kind, at)) = info {
        let label = if let Some(text) = custom {
            text.to_owned()
        } else if scene.dragging() {
            format!("{}  /  Loslassen", kind.label())
        } else if kind.action() == "Anheben" {
            format!("{}  /  Ziehen", kind.label())
        } else {
            format!("{}  /  {}", kind.label(), kind.action())
        };
        tag(c, at - vec2(0., kind.half().y + 14.), &label, MINT);
    }
}
pub fn tag(c: &mut Canvas, p: Vec2, label: &str, col: Ink) {
    let w = width(label) + 12;
    let x = (p.x as i32).clamp(w / 2 + 3, 637 - w / 2);
    let y = (p.y as i32).clamp(10, 334);
    c.frame(x - w / 2, y - 7, w, 15, NIGHT, col);
    c.center(x, y - 3, label, INK, 1);
    for i in 0..5 {
        c.r(x - 4 + i, y + 8 + i, 9 - 2 * i, 1, NIGHT);
    }
}
