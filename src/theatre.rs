use crate::{
    coach::{self, Gesture},
    pixel::*,
    table::*,
};
use bevy::math::{Vec2, vec2};

fn coords(p: Vec2) -> (i32, i32) {
    (p.x.round() as i32, p.y.round() as i32)
}
fn stroke(c: &mut Canvas, from: Vec2, to: Vec2, w: i32, col: Ink) {
    let n = from.distance(to).ceil().max(1.) as i32;
    for i in 0..=n {
        let (x, y) = coords(from.lerp(to, i as f32 / n as f32));
        c.dot(x, y, w, col);
    }
}
fn bracket(c: &mut Canvas, p: Vec2, r: i32, col: Ink) {
    let (x, y) = coords(p);
    for a in [-1, 1] {
        for b in [-1, 1] {
            c.line(x + a * r, y + b * r, x + a * (r - 5), y + b * r, col);
            c.line(x + a * r, y + b * r, x + a * r, y + b * (r - 5), col);
        }
    }
}

pub fn theatre(c: &mut Canvas, b: &Table, mouse: Vec2, t: f32) {
    c.frame(5, 44, 412, 264, NIGHT, SLATE);
    c.frame(7, 45, 408, 258, STEEL, SILVER);
    c.frame(11, 50, 399, 248, SLATE, INK);
    c.r(16, 55, 390, 238, 0x2c7977);
    for i in 0..32 {
        let x = 22 + (i * 91) % 370;
        let y = 61 + (i * 47) % 220;
        c.line(x, y, x + 8, y - 2, 0x337f7d);
        c.r(x + 3, y + 1, 2, 1, 0x226968);
    }
    for x in [9, 412] {
        for y in [48, 174, 299] {
            c.dot(x, y, 2, INK);
            c.r(x - 1, y, 3, 1, STEEL);
        }
    }
    c.dash(23, 61, 372, SEA);
    c.dash(23, 285, 372, SEA);
    c.r(148, 39, 127, 11, STEEL);
    c.r(150, 40, 123, 6, LIGHT);
    c.r(169, 41, 85, 2, SILVER);
    // Draped arm, cuff, banding and finger seams.
    let shadow = 0x185155;
    c.oval(214, 198, 181, 32, shadow);
    c.r(16, 137, 81, 91, shadow);
    for (a, z, r, col) in [
        (0, 0, 41, INK),
        (0, -1, 39, 0xad5944),
        (0, -6, 32, 0xda825b),
        (0, -10, 25, 0xffb779),
    ] {
        stroke(
            c,
            vec2((79 + a) as f32, (183 + z) as f32),
            vec2(307., (171 + z) as f32),
            r,
            col,
        );
    }
    for i in 0..4 {
        let y = 147 + i * 15;
        let end = vec2([370., 382., 378., 361.][i as usize], y as f32 - 3.);
        let start = vec2(314., y as f32);
        stroke(c, start, end, 9, INK);
        stroke(c, start, end, 7, 0xda825b);
        stroke(c, start - Vec2::Y * 2., end - Vec2::Y * 2., 5, 0xffb779);
        c.r(353, y - 6, 1, 5, 0xb96443);
    }
    c.oval(313, 170, 28, 34, 0xda825b);
    c.oval(314, 164, 29, 28, 0xffb779);
    stroke(c, vec2(303., 151.), vec2(328., 132.), 10, INK);
    stroke(c, vec2(302., 153.), vec2(328., 132.), 8, 0xffb779);
    c.r(16, 132, 67, 92, INK);
    c.r(16, 134, 65, 87, 0x487da0);
    c.r(16, 138, 63, 54, 0x6da6b6);
    for x in [24, 42, 60] {
        c.line(x, 136, x + 5, 219, 0x345c7d);
        c.line(x + 3, 136, x + 8, 219, 0x96c1c2);
    }
    c.frame(73, 134, 17, 89, INK, 0xb9dbcf);
    c.r(75, 197, 13, 22, STEEL);
    c.frame(98, 143, 20, 78, WOOD, PAPER);
    c.r(99, 197, 18, 22, RULE);
    c.r(100, 160, 16, 24, WHITE);
    for i in [0, 3, 5, 9, 12] {
        c.r(101 + i, 165, 1, 14, INK);
    }
    c.cross(108, 153, 2, RUST);

    if !matches!(b.task, Task::Press | Task::Cool | Task::Inject | Task::Xray) {
        for p in STOPS {
            let (x, y) = coords(p);
            c.oval(x + 3, y + 5, 13, 10, shadow);
            c.dot(x, y, 11, NIGHT);
            c.dot(x, y, 9, RUST);
            c.dot(x, y - 2, 8, CORAL);
            c.r(x - 1, y - 7, 3, 7, WHITE);
            c.r(x - 1, y + 2, 3, 2, WHITE);
        }
    }
    let pulse = (t * 4.).sin().round() as i32;
    let p = b.pos();
    let (x, y) = coords(p);
    let hint = coach::current(b);
    let hover = b.held() || b.can_grab(mouse);
    let accent = if hover { WHITE } else { GOLD };
    match b.task {
        Task::Inject => crate::instruments::syringe(c, b, t),
        Task::Cool => crate::instruments::cool(c, b, t),
        Task::Xray => crate::instruments::xray(c, b, t),
        Task::Patch => {
            // Dispenser with a second backing sheet and the same shape as the loose strip.
            c.frame(44, 225, 78, 48, NIGHT, SLATE);
            c.frame(47, 228, 72, 42, SILVER, INK);
            c.dash(50, 232, 66, STEEL);
            c.frame(55, 237, 56, 25, STEEL, 0x476c77);
            for (i, &site) in b.targets.iter().enumerate() {
                let (u, v) = coords(site);
                if b.completed[i] {
                    patch(c, u, v, true);
                    check(c, u, v - 19);
                } else {
                    c.oval(u, v, 10, 7, 0xbb5c46);
                    c.oval(u, v, 5, 4, 0x793f38);
                    c.ring(u, v, 14, WOOD);
                    c.ring(u, v, 13, GOLD);
                    c.cross(u, v, 1, WHITE);
                    bracket(c, site, 17 + pulse, INK);
                }
            }
            if b.broken {
                return;
            }
            patch(c, x, y, false);
            if b.patch_ready() {
                let (u, v) = coords(b.targets[b.goal()]);
                bracket(c, b.targets[b.goal()], 17, MINT);
                check(c, u, v - 20);
            }
        }
        Task::Probe => {
            for (i, &target) in b.targets.iter().enumerate() {
                let (u, v) = coords(target);
                let current = i == b.count();
                let col = if b.completed[i] {
                    MINT
                } else if current {
                    GOLD
                } else {
                    RULE
                };
                c.dot(u, v, 17, WOOD);
                c.dot(u, v, 15, if current { RUST } else { 0x9c5e40 });
                c.ring(u, v, 14, col);
                c.center(
                    u,
                    v - 3,
                    if b.completed[i] {
                        "+"
                    } else if i == 0 {
                        "1"
                    } else {
                        "2"
                    },
                    col,
                    1,
                );
                if current {
                    bracket(c, target, 19 + pulse, INK);
                    c.frame(u - 7, v - 35, 15, 14, INK, GOLD);
                    c.center(u, v - 31, if i == 0 { "1" } else { "2" }, INK, 1);
                }
            }
            for i in 0..2 {
                if b.completed[i] {
                    let (u, v) = coords(b.targets[i]);
                    check(c, u, v - 22);
                }
            }
            if b.broken {
                return;
            }
            // Coiled lead and nickel probe.
            let mut last = vec2(18., 70.);
            for i in 1..=24 {
                let k = i as f32 / 24.;
                let next =
                    vec2(18., 70.).lerp(p, k) + vec2(-21., 42.) * (k * std::f32::consts::PI).sin();
                stroke(c, last, next, 2, NIGHT);
                stroke(c, last, next, 1, STEEL);
                last = next;
            }
            c.dot(x + 3, y + 4, 16, SLATE);
            c.dot(x, y, 16, NIGHT);
            c.dot(x, y, 14, accent);
            c.dot(x, y, 12, STEEL);
            c.dot(x, y - 1, 10, INK);
            c.ring(x, y - 1, 8, MINT);
            c.cross(x, y - 1, 1, LIGHT);
            if b.progress > 0. {
                c.bar(x - 15, y - 23, 30, b.progress, MINT, NIGHT);
            }
        }
        Task::Extract => {
            c.frame(296, 60, 98, 63, NIGHT, STEEL);
            c.frame(
                298,
                62,
                94,
                58,
                if b.in_bin() { MINT } else { LIGHT },
                if b.attached.is_some() { GOLD } else { SILVER },
            );
            c.frame(301, 65, 88, 52, SLATE, 0x43616b);
            c.dash(306, 81, 77, SILVER);
            c.center(
                345,
                70,
                if b.in_bin() { "Jetzt lösen" } else { "Ablage" },
                if b.in_bin() { MINT } else { WHITE },
                1,
            );
            for (i, &target) in b.targets.iter().enumerate() {
                let (u, v) = coords(target);
                c.oval(u, v, 12, 9, 0xc8694c);
                c.oval(u, v, 8, 6, 0x873c36);
                let loc = if b.completed[i] {
                    vec2(325. + i as f32 * 36., 99.)
                } else {
                    b.piece(i)
                };
                let (a, d) = coords(loc);
                let can = b.attached == Some(i) || b.near() == Some(i);
                if !b.completed[i] {
                    bracket(c, loc, 11 + pulse, if can { MINT } else { INK });
                }
                c.line(a - 6, d + 5, a + 1, d - 8, NIGHT);
                for j in 0..13 {
                    c.r(a + 2 - j / 2, d - 7 + j, 1 + j * 2 / 3, 1, NIGHT);
                    if j >= 2 {
                        c.r(a + 3 - j / 2, d - 7 + j, j * 2 / 3 - 1, 1, 0x83dcde);
                    }
                }
                c.line(a + 2, d - 6, a - 2, d + 4, WHITE);
                c.r(a - 4, d + 6, 10, 1, INK);
                if b.completed[i] {
                    check(c, a + 12, d - 2);
                } else if !can {
                    c.r(a - 1, d - 8, 3, 2, WHITE);
                    c.r(a, d - 9, 1, 4, WHITE);
                }
            }
            if b.broken {
                return;
            }
            let axis = Vec2::from_angle(b.rot());
            let side = axis.perp();
            stroke(
                c,
                p - axis * 31. + vec2(3., 4.),
                p + axis * 24. + vec2(3., 4.),
                6,
                SLATE,
            );
            for sign in [-1., 1.] {
                let back = p - axis * 32. + side * sign * 6.;
                let front =
                    p + axis * 35. + side * sign * if b.attached.is_some() { 3. } else { 7. };
                stroke(c, back, p, 3, NIGHT);
                stroke(c, p, front, 2, NIGHT);
                stroke(c, back, p, 2, accent);
                stroke(c, p, front, 1, LIGHT);
                let (a, d) = coords(back);
                c.dot(a, d, 6, NIGHT);
                c.dot(a, d, 5, accent);
                c.dot(a, d, 3, SLATE);
            }
            c.dot(x, y, 6, INK);
            c.dot(x, y, 4, SILVER);
            c.r(x - 2, y, 5, 1, SLATE);
            let (u, v) = coords(b.tip());
            let active = b.near().is_some() || b.attached.is_some();
            c.ring(u, v, if active { 10 } else { 6 }, NIGHT);
            c.ring(
                u,
                v,
                if active { 9 } else { 5 },
                if active { MINT } else { GOLD },
            );
            if b.pick_up > 0. {
                arc(c, b.tip(), 12, b.pick_up, MINT);
            }
        }
        Task::Align | Task::Press => {
            let axis = Vec2::from_angle(b.angle);
            stroke(c, CENTER - axis * 46., CENTER + axis * 46., 13, WOOD);
            stroke(
                c,
                CENTER - axis * 45.,
                CENTER + axis * 45.,
                11,
                if b.aligned() || b.task == Task::Press {
                    TEAL
                } else {
                    0x884434
                },
            );
            for i in -4..=4 {
                let u = CENTER + axis * (i as f32 * 10.);
                stroke(c, u - axis * 2., u + axis * 2., 1, PAPER);
            }
            for &target in &b.targets {
                let (a, d) = coords(target);
                c.ring(a, d, 7, GOLD);
                bracket(c, target, 12, WHITE);
            }
            if b.task == Task::Align {
                c.cross(CENTER.x as i32, CENTER.y as i32, 2, WHITE);
                if b.broken {
                    return;
                }
                let axis = Vec2::from_angle(b.rot());
                let ends = axis * 35.;
                stroke(
                    c,
                    p - ends + vec2(3., 4.),
                    p + ends + vec2(3., 4.),
                    10,
                    SLATE,
                );
                stroke(c, p - ends, p + ends, 10, INK);
                stroke(
                    c,
                    p - ends,
                    p + ends,
                    8,
                    if b.aligned() { MINT } else { accent },
                );
                stroke(c, p - ends * 0.68, p + ends * 0.68, 6, STEEL);
                for i in -3..=3 {
                    let u = p + axis * (i as f32 * 6.);
                    stroke(c, u - axis.perp() * 4., u + axis.perp() * 4., 1, SILVER);
                }
                for u in [p - ends, p + ends] {
                    let (a, d) = coords(u);
                    c.dot(a, d, 6, NIGHT);
                    c.dot(a, d, 4, SILVER);
                    c.dot(a, d, 3, SLATE);
                }
                if b.pos().distance(CENTER) < 18. {
                    for point in [CENTER - axis * 34., CENTER + axis * 34.] {
                        let (u, v) = coords(point);
                        if b.aligned() {
                            c.ring(u, v, 10, MINT);
                        }
                    }
                }
                if b.progress > 0. {
                    c.bar(x - 18, y - 19, 36, b.progress, MINT, NIGHT);
                }
            } else {
                stroke(c, CENTER - axis * 36., CENTER + axis * 36., 9, INK);
                stroke(c, CENTER - axis * 36., CENTER + axis * 36., 7, SILVER);
                for i in 0..2 {
                    let (u, v) = coords(b.targets[i]);
                    if b.completed[i] {
                        c.dot(u, v, 9, INK);
                        c.dot(u, v, 7, MINT);
                        check(c, u, v);
                    } else {
                        let (_, d) = coords(b.piece(i));
                        c.ring(u, d - 35, 13, if b.above_pin(i) { MINT } else { SILVER });
                        for j in 0..3 {
                            let k = d - 26 + j * 8;
                            c.r(u - 14, k, 1, 5, SLATE);
                            c.r(u + 14, k, 1, 5, SLATE);
                        }
                        c.frame(u - 7, d, 15, (v - d + 8).max(1), INK, STEEL);
                        c.frame(u - 10, d - 6, 21, 13, NIGHT, GOLD);
                        c.r(u - 8, d - 4, 17, 2, WHITE);
                        c.r(u - 1, d - 29 + pulse, 3, 12, NIGHT);
                        for j in 0..6 {
                            c.r(u - 5 + j, d - 20 + j + pulse, 11 - j * 2, 1, NIGHT);
                        }
                    }
                }
                if b.broken {
                    return;
                }
                c.dot(x + 3, y + 4, 14, SLATE);
                c.dot(x, y, 14, NIGHT);
                c.dot(x, y, 12, accent);
                c.dot(x, y, 9, STEEL);
                c.dot(x, y - 2, 8, INK);
                c.dot(x, y - 2, 6, CORAL);
                c.r(x - 3, y - 6, 6, 2, PAPER);
            }
        }
    }
    if b.held() {
        let origin = b.tip();
        let delta = hint.aim - origin;
        let guide = delta.normalize_or_zero();
        if b.guides && delta.length() > 42. && !b.in_bin() {
            let mut distance = 22. + (t * 22.) % 11.;
            while distance < delta.length() - 16. {
                let (u, v) = coords(origin + guide * distance);
                c.dot(u, v, 2, INK);
                c.dot(u, v, 1, GOLD);
                distance += 11.;
            }
        }
        if b.progress > 0. && b.task != Task::Xray {
            arc(c, b.tip(), 22, b.progress, MINT);
        }
    }
    if let Some((at, time)) = b.flash {
        let age = b.elapsed - time;
        if age < 0.7 {
            let (u, v) = coords(at);
            for i in 0..8 {
                let a = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
                let from = at + a * (13. + age * 23.);
                stroke(c, from, from + a * (5. - age * 6.), 1, MINT);
            }
            check(c, u, v - 17 - (age * 10.) as i32);
        }
    }
    if !b.held() {
        let r = if matches!(b.task, Task::Align | Task::Extract) {
            17
        } else {
            21
        };
        bracket(c, p, r + pulse, if b.missed > 0. { CORAL } else { accent });
    }
    // Callout follows the handle until grabbed. Afterwards the tip stays unobstructed.
    if !b.held()
        || matches!(
            hint.gesture,
            Gesture::Open
                | Gesture::Release
                | Gesture::Pinch
                | Gesture::Clockwise
                | Gesture::Counter
        )
    {
        let label = if b.held() && b.task == Task::Inject {
            if b.wait_release {
                "Taste lösen"
            } else {
                "Leertaste halten"
            }
        } else if !b.held() && b.missed > 0. {
            "Gelb greifen"
        } else {
            hint.label()
        };
        let loc = if !b.held() { p } else { b.tip() };
        let w = width(label) + 14;
        let cx = (loc.x as i32).clamp(20 + w / 2, 399 - w / 2);
        let below = loc.y < 107.;
        let dy = if !b.held() { 26 } else { 34 };
        let cy = loc.y as i32 + if below { dy + pulse } else { -dy - pulse - 14 };
        let col = if hint.gesture == Gesture::Release || hint.gesture == Gesture::Open {
            MINT
        } else {
            GOLD
        };
        if !b.held() {
            let from = if below { cy - 4 } else { cy + 17 };
            let dest = (loc.y as i32) + if below { 18 } else { -18 };
            c.line(cx, from, loc.x as i32, dest, col);
        }
        c.frame(cx - w / 2, cy, w, 14, NIGHT, col);
        c.center(cx, cy + 4, label, INK, 1);
        for i in 0..5 {
            c.r(
                cx - 4 + i,
                if below { cy - i - 1 } else { cy + 14 + i },
                9 - i * 2,
                1,
                col,
            );
        }
    }
    // A real-time force gauge is built into the lower edge of the table.
    c.text(
        21,
        312,
        match b.task {
            Task::Press => "Druck",
            Task::Inject => "Serum",
            Task::Xray => "Bild",
            Task::Cool => "Kälte",
            _ => "Last",
        },
        SILVER,
    );
    c.bar(
        61,
        313,
        107,
        match b.task {
            Task::Inject if b.completed[0] => 1. - b.progress,
            Task::Inject | Task::Xray => b.progress,
            Task::Cool if b.needs_ice => b.progress,
            Task::Cool => 1. - b.progress,
            _ => b.load,
        },
        if matches!(b.task, Task::Press | Task::Inject | Task::Xray | Task::Cool) {
            MINT
        } else if b.load > 0.76 {
            CORAL
        } else {
            GOLD
        },
        NIGHT,
    );
    let success = b.flash.is_some_and(|(_, time)| b.elapsed - time < 1.4);
    let message = if b.cooldown > 0. {
        "Zu viel Kraft!"
    } else if success && !matches!(b.task, Task::Inject | Task::Cool) {
        match b.task {
            Task::Probe => "Messung gespeichert",
            Task::Patch => "Pflaster sitzt",
            Task::Press => "Stift eingerastet",
            Task::Inject => "Spritze gefüllt",
            Task::Cool => "Stelle gekühlt",
            Task::Xray => "Bild entwickelt",
            Task::Extract => "Splitter abgelegt",
            Task::Align => "Schiene sitzt",
        }
    } else if b.held() {
        hint.action
    } else {
        "Links greifen"
    };
    c.right(
        397,
        312,
        message,
        if b.cooldown > 0. {
            CORAL
        } else if success {
            MINT
        } else {
            WHITE
        },
    );
}
fn patch(c: &mut Canvas, x: i32, y: i32, stuck: bool) {
    for (dy, r, col) in [
        (3, 10, if stuck { WOOD } else { SLATE }),
        (0, 10, NIGHT),
        (0, 9, 0xc97948),
        (-1, 8, 0xffcb82),
    ] {
        c.r(x - 15, y - r + dy, 30, 2 * r + 1, col);
        for dx in [-15, 15] {
            c.dot(x + dx, y + dy, r, col);
        }
    }
    for dx in [-18, -14, -10, 10, 14, 18] {
        for dy in [-4, 0, 4] {
            c.r(x + dx, y + dy - 1, 2, 2, 0xa65a40);
        }
    }
    c.frame(x - 7, y - 8, 15, 16, WOOD, WHITE);
    c.cross(x, y, 1, if stuck { TEAL } else { RUST });
}
fn check(c: &mut Canvas, x: i32, y: i32) {
    c.dot(x, y, 8, NIGHT);
    c.dot(x, y, 7, MINT);
    for dy in [-1, 0] {
        c.line(x - 4, y + dy, x - 1, y + 3 + dy, INK);
        c.line(x - 1, y + 3 + dy, x + 4, y - 3 + dy, INK);
    }
}
fn arc(c: &mut Canvas, p: Vec2, r: i32, amount: f32, color: Ink) {
    for i in 0..(96. * amount) as i32 {
        let a = i as f32 * std::f32::consts::TAU / 96.;
        let (x, y) = coords(p + vec2(a.sin(), -a.cos()) * r as f32);
        c.dot(x, y, 1, color);
    }
}
