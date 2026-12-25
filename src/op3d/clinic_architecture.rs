//! Startup-only architectural batches. The same solid bounds feed Rapier and
//! the joinery. All details are baked into flat vertex-coloured geometry.
use super::{
    clinic_world::{self as world, ClinicPropAnchor},
    geometry::Surface,
    style,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

const PUTTY: Color = Color::srgb_u8(165, 151, 138);
const TILE: Color = Color::srgb_u8(130, 126, 120);
const TRIM: Color = Color::srgb_u8(63, 66, 65);
const ENAMEL: Color = Color::srgb_u8(132, 148, 142);
const OLIVE: Color = Color::srgb_u8(101, 107, 91);
const TEAL: Color = Color::srgb_u8(42, 105, 91);
const OCHRE: Color = Color::srgb_u8(180, 131, 64);
const OAK: Color = Color::srgb_u8(118, 87, 68);
const TAPE: Color = Color::srgb_u8(201, 176, 136);
const GLASS: Color = Color::srgb_u8(112, 139, 145);
const CART: Color = Color::srgb_u8(124, 130, 132);
const LINEN: Color = Color::srgb_u8(212, 204, 182);
const CLAY: Color = Color::srgb_u8(138, 68, 59);
use style::{CHARCOAL, COTTON, DRAPE, SLATE, STEEL};

#[derive(Default)]
struct Batch {
    surface: Surface,
    origin: Vec3,
    rotation: Quat,
}

impl Batch {
    fn place(&mut self, origin: Vec3, rotation: Quat, f: impl FnOnce(&mut Self)) {
        let prev = (self.origin, self.rotation);
        self.origin += self.rotation * origin;
        self.rotation *= rotation;
        f(self);
        (self.origin, self.rotation) = prev;
    }

    fn quad(&mut self, corners: [Vec3; 4], color: Color) {
        let [a, b, c, d] = corners.map(|p| self.origin + self.rotation * p);
        let rgb = color.to_linear();
        let tint = [rgb.red, rgb.green, rgb.blue, rgb.alpha];
        self.surface.patch(1, 1, |u, v| {
            (a.lerp(b, u).lerp(d.lerp(c, u), v), vec2(u, v), tint)
        });
    }

    fn block(&mut self, p: Vec3, size: Vec3, c: Color) {
        let half = size * 0.5;
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| v * half);
        for (u, v, w) in [(x, y, z), (y, z, x), (z, x, y)] {
            for sign in [-1., 1.] {
                let mid = p + w * sign;
                let u = u * sign;
                self.quad([mid - u - v, mid + u - v, mid + u + v, mid - u + v], c);
            }
        }
    }

    // One-step clipped corners on worktops, padding and steel cases.
    fn pad(&mut self, p: Vec3, size: Vec3, bevel: f32, c: Color) {
        let h = size * 0.5;
        let (x, z) = (h.x, h.z);
        let b = bevel.min(x.min(z) * 0.85);
        let ring = [
            (-x + b, -z),
            (x - b, -z),
            (x, -z + b),
            (x, z - b),
            (x - b, z),
            (-x + b, z),
            (-x, z - b),
            (-x, -z + b),
        ]
        .map(|(x, z)| vec3(x, 0., z));
        self.prism(p - Vec3::Y * h.y, p + Vec3::Y * h.y, ring, c);
    }

    fn prism(&mut self, a: Vec3, b: Vec3, ring: [Vec3; 8], c: Color) {
        let mut u = ring[7];
        for v in ring {
            self.quad([a + u, b + u, b + v, a + v], c);
            self.quad([a, a + u, a + v, a], c);
            self.quad([b, b + v, b + u, b], c);
            u = v;
        }
    }

    fn pipe(&mut self, a: Vec3, b: Vec3, r: f32, c: Color) {
        let rot = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
        self.prism(
            a,
            b,
            std::array::from_fn(|i| {
                let (s, k) = (i as f32 * PI / 4.).sin_cos();
                rot * vec3(k * r, 0., s * r)
            }),
            c,
        );
    }

    // Tiny painted stencils on the front plane of an existing solid sign.
    fn stencil(&mut self, at: Vec3, s: f32, word: &str, color: Color) {
        let x = at.x - (word.len() * 4 - 1) as f32 * s * 0.5;
        for (i, ch) in word.bytes().enumerate() {
            let rows = match ch {
                b'C' => [7, 4, 4, 4, 7],
                b'L' => [4, 4, 4, 4, 7],
                b'I' => [7, 2, 2, 2, 7],
                b'N' => [5, 7, 7, 7, 5],
                b'R' => [6, 5, 6, 5, 5],
                b'E' => [7, 4, 6, 4, 7],
                b'T' => [7, 2, 2, 2, 2],
                b'D' => [6, 5, 5, 5, 6],
                b'U' => [5, 5, 5, 5, 7],
                b'O' => [7, 5, 5, 5, 7],
                b'P' => [7, 5, 7, 4, 4],
                _ => continue,
            };
            for (j, row) in rows.into_iter().enumerate() {
                for k in 0..3 {
                    if row & (4 >> k) == 0 {
                        continue;
                    }
                    let o = vec3(
                        x + (i * 4 + k) as f32 * s,
                        at.y + (1.5 - j as f32) * s,
                        at.z,
                    );
                    self.quad(
                        [o, o + Vec3::X * s, o + vec3(s, s, 0.), o + Vec3::Y * s],
                        color,
                    );
                }
            }
        }
    }

    fn shell(&mut self) {
        // Narrow grout and an inset threshold sit level with the walking plane.
        self.block(vec3(0., -0.065, 0.), vec3(8.5, 0.12, 6.5), TRIM);
        for row in -6..=6 {
            for col in -8..=8 {
                let x = col as f32 * 0.5;
                let z = row as f32 * 0.5;
                let c = match (row, col) {
                    (0, _) => SLATE,
                    (r, n) if r < 0 => {
                        if (n + r) % 2 == 0 {
                            CART
                        } else {
                            Color::srgb_u8(115, 125, 125)
                        }
                    }
                    (r, n) => {
                        if (n - r) % 3 == 0 {
                            Color::srgb_u8(124, 121, 113)
                        } else {
                            TILE
                        }
                    }
                };
                self.block(vec3(x, -0.004, z), vec3(0.496, 0.008, 0.496), c);
            }
        }
        self.block(
            vec3(0., 0.001, 0.205),
            vec3(world::JAMB * 2., 0.002, 0.055),
            OCHRE,
        );
        self.block(vec3(0., 3.06, 0.), vec3(8.5, 0.12, 6.5), CART);
        for side in [-1., 1.] {
            self.block(vec3(side * 4.31, 1.5, 0.), vec3(0.12, 3., 6.5), PUTTY);
            self.block(vec3(0., 1.5, side * 3.31), vec3(8.5, 3., 0.12), PUTTY);
            self.block(vec3(side * 2.645, 1.5, 0.08), vec3(3.21, 3., 0.16), PUTTY);
            self.block(
                vec3(side * (world::JAMB + 0.04), 1.175, 0.08),
                vec3(0.08, 2.35, 0.24),
                SLATE,
            );
            self.block(
                vec3(side * 1.002, 0.154, 0.08),
                vec3(0.079, 0.308, 0.249),
                TRIM,
            );
            for (y, h, z, c) in [
                (0.51, 1.02, 0.022, OLIVE),
                (0.073, 0.146, 0.039, TRIM),
                (1.04, 0.075, 0.037, SLATE),
            ] {
                self.block(vec3(side * (4.25 - z * 0.5), y, 0.), vec3(z, h, 6.5), c);
                self.block(vec3(0., y, side * (3.25 - z * 0.5)), vec3(8.41, h, z), c);
                for face in [-1., 1.] {
                    self.block(
                        vec3(side * 2.62, y, 0.08 + face * (0.16 + z) * 0.5),
                        vec3(3.15, h, z),
                        c,
                    );
                }
            }
            // High frosted street windows and steel ventilation louvres.
            for bay in [-1., 1.] {
                self.place(
                    vec3(side * 4.25, 1.965, if bay < 0. { -1.32 } else { 1.60 }),
                    Quat::from_rotation_y(-side * FRAC_PI_2),
                    |m| {
                        m.block(Vec3::Z * 0.035, vec3(2.45, 0.84, 0.07), SLATE);
                        for i in [-1., 0., 1.] {
                            m.block(
                                vec3(0.78 * i, 0., 0.079),
                                vec3(0.74, 0.704, 0.018),
                                if bay > 0. { GLASS } else { TRIM },
                            );
                            if bay < 0. {
                                for n in -3..=3 {
                                    m.block(
                                        vec3(0.78 * i, 0.092 * n as f32, 0.101),
                                        vec3(0.731, 0.035, 0.026),
                                        CART,
                                    );
                                }
                            } else {
                                m.block(
                                    vec3(0.78 * i, 0.10, 0.10),
                                    vec3(0.765, 0.037, 0.036),
                                    CART,
                                );
                            }
                        }
                        m.block(vec3(0., -0.427, 0.075), vec3(2.52, 0.066, 0.15), TRIM);
                    },
                );
            }
        }
        self.block(vec3(0., 2.715, 0.08), vec3(2.08, 0.57, 0.16), PUTTY);
        self.block(vec3(0., 2.39, 0.08), vec3(2.08, 0.08, 0.24), SLATE);
        self.block(vec3(0., 2.585, 0.182), vec3(0.68, 0.28, 0.044), TEAL);
        self.stencil(vec3(0., 2.585, 0.206), 0.035, "OP", LINEN);
        for x in [-0.222, 0.222] {
            self.block(vec3(x, 2.585, 0.206), vec3(0.07, 0.07, 0.004), OCHRE);
        }
        for z in [-2.64, -1.30, 1.32, 2.75] {
            self.block(vec3(0., 2.95, z), vec3(8.5, 0.1, 0.132), TRIM);
            self.block(vec3(0., 2.89, z), vec3(8.5, 0.03, 0.17), CART);
        }
        for x in [-3.61, -3.39, 3.54] {
            for (a, b) in [(-3.25, 0.), (0.16, 3.25)] {
                self.pipe(vec3(x, 2.771, a), vec3(x, 2.771, b), 0.068, SLATE);
            }
            for z in [-2.64, -1.30, 1.32, 2.75] {
                self.block(vec3(x, 2.832, z), vec3(0.075, 0.111, 0.063), CART);
                self.pipe(
                    vec3(x, 2.771, z - 0.05),
                    vec3(x, 2.771, z + 0.05),
                    0.08,
                    OCHRE,
                );
            }
        }
        for x in [-2.06, 2.06] {
            for z in [-1.3, 1.32] {
                self.block(vec3(x, 2.84, z), vec3(1.42, 0.07, 0.265), SLATE);
                self.block(vec3(x, 2.79, z), vec3(1.31, 0.03, 0.19), LINEN);
            }
        }
    }
    fn reception(&mut self) {
        self.place(Vec3::Z * 3.25, Quat::from_rotation_y(PI), |m| {
            // Frosted double street door, kick plates and a visibly barred latch.
            m.block(vec3(0., 1.16, 0.057), vec3(2.07, 2.32, 0.114), SLATE);
            for s in [-1., 1.] {
                m.block(
                    vec3(0.48 * s, 1.121, 0.122),
                    vec3(0.936, 2.222, 0.016),
                    TEAL,
                );
                m.block(
                    vec3(0.48 * s, 1.475, 0.142),
                    vec3(0.781, 1.305, 0.024),
                    TRIM,
                );
                m.block(
                    vec3(0.48 * s, 1.475, 0.16),
                    vec3(0.715, 1.239, 0.012),
                    GLASS,
                );
                m.block(vec3(0.48 * s, 0.196, 0.137), vec3(0.861, 0.28, 0.014), CART);
                m.block(
                    vec3(0.48 * s, 1.901, 0.179),
                    vec3(0.746, 0.04, 0.026),
                    SLATE,
                );
                m.block(
                    vec3(0.34 * s, 0.723, 0.158),
                    vec3(0.11, 0.166, 0.056),
                    STEEL,
                );
            }
            m.pipe(
                vec3(-0.44, 0.723, 0.208),
                vec3(0.44, 0.723, 0.208),
                0.036,
                TRIM,
            );
            m.block(vec3(0.083, 0.674, 0.239), vec3(0.132, 0.129, 0.071), OCHRE);
            m.block(vec3(-0.48, 1.482, 0.177), vec3(0.774, 0.234, 0.022), COTTON);
            m.stencil(vec3(-0.48, 1.482, 0.19), 0.026, "CLINIC", SLATE);
            m.block(vec3(0., 0.004, 0.69), vec3(1.81, 0.008, 0.92), TRIM);
            for i in -5..=5 {
                m.block(
                    vec3(0., 0.009, 0.69 + 0.073 * i as f32),
                    vec3(1.72, 0.002, 0.048),
                    if i % 3 == 0 { OLIVE } else { OAK },
                );
            }
            // Patch over the removed office window and two stencilled cross tiles.
            m.block(vec3(-2.844, 1.72, 0.04), vec3(1.79, 1.05, 0.08), TRIM);
            m.block(vec3(-2.844, 1.72, 0.095), vec3(1.66, 0.934, 0.03), OLIVE);
            m.cross(vec3(-2.844, 1.72, 0.115), 0.604, COTTON);
            m.block(vec3(2.63, 1.673, 0.034), vec3(1.72, 0.78, 0.068), OAK);
            m.block(vec3(2.63, 1.673, 0.08), vec3(1.627, 0.689, 0.024), OLIVE);
            for (x, y, a) in [
                (2.17, 1.645, 0.04),
                (2.59, 1.72, -0.06),
                (3.043, 1.638, 0.088),
            ] {
                m.notice(vec3(x, y, 0.092), a);
            }
        });

        let bench = world::BENCH;
        let z = bench.center().z;
        let span = bench.size().x;
        self.block(
            vec3(bench.center().x, 0.294, z),
            vec3(span - 0.072, 0.072, 0.406),
            TRIM,
        );
        for x in [-3.99, -2.712, -1.401] {
            self.block(vec3(x, 0.13, z), vec3(0.08, 0.26, 0.25), CART);
            self.pad(vec3(x, 0.025, z), vec3(0.145, 0.05, 0.588), 0.029, SLATE);
        }
        for seat in world::SEATS {
            let x = seat.x;
            self.pad(
                vec3(x, bench.max.y - 0.054, 0.562),
                vec3(0.975, 0.108, 0.555),
                0.059,
                TEAL,
            );
            self.pad(
                vec3(x, 0.335, 0.561),
                vec3(0.98, 0.016, 0.558),
                0.061,
                SLATE,
            );
            self.block(vec3(x, 0.318, 0.355), vec3(0.107, 0.072, 0.272), CART);
            self.block(vec3(x, 0.547, 0.238), vec3(0.952, 0.466, 0.073), TEAL);
            self.block(vec3(x, 0.803, 0.238), vec3(0.963, 0.046, 0.078), SLATE);
        }
        for (x, y, a) in [(-3.525, 1.979, 0.045), (-3.112, 2.013, -0.092)] {
            self.notice(vec3(x, y, 0.16), a);
        }
        // A stopped analogue clock. Its hands never quite agree.
        self.place(vec3(-1.75, 2.014, 0.16), Quat::IDENTITY, |m| {
            m.pipe(Vec3::ZERO, Vec3::Z * 0.076, 0.32, SLATE);
            m.pipe(Vec3::Z * 0.076, Vec3::Z * 0.088, 0.278, COTTON);
            for n in 0..12 {
                m.place(Vec3::ZERO, Quat::from_rotation_z(n as f32 * PI / 6.), |k| {
                    k.block(vec3(0., 0.215, 0.092), vec3(0.016, 0.052, 0.008), TRIM)
                });
            }
            m.pipe(Vec3::Z * 0.101, vec3(-0.14, 0.005, 0.101), 0.015, CHARCOAL);
            m.pipe(Vec3::Z * 0.108, vec3(0.084, 0.17, 0.108), 0.012, CLAY);
        });

        let desk = world::COUNTER;
        self.place(
            vec3(desk.center().x, 0., desk.center().z),
            Quat::from_rotation_y(PI),
            |m| {
                let size = desk.size();
                m.worktop(size, OAK);
                for x in [-0.689, 0., 0.689] {
                    m.block(vec3(x, 0.492, 0.305), vec3(0.632, 0.648, 0.02), OLIVE);
                    m.block(vec3(x, 0.492, 0.318), vec3(0.58, 0.588, 0.004), OAK);
                }
                m.cross(vec3(0., 0.492, 0.325), 0.349, COTTON);
                for x in [-0.98, -0.21] {
                    m.block(vec3(x, 1.16, 0.19), vec3(0.039, 0.32, 0.039), TRIM);
                }
                m.block(vec3(-0.595, 1.323, 0.19), vec3(0.815, 0.042, 0.09), TRIM);
                m.block(vec3(-0.595, 1.185, 0.19), vec3(0.731, 0.235, 0.024), GLASS);
                m.clipboard(vec3(0.22, 1., 0.04), -0.198);
                m.clipboard(vec3(0.699, 1., -0.029), 0.104);
            },
        );
        let bin = world::BIN;
        let p = bin.center().with_y(0.);
        self.pipe(p, p + Vec3::Y * 0.59, 0.193, SLATE);
        self.pipe(p + Vec3::Y * 0.54, p + Vec3::Y * 0.593, 0.211, CART);
        self.pipe(p + Vec3::Y * 0.593, p + Vec3::Y * 0.597, 0.173, CHARCOAL);
        self.pad(
            p + vec3(-0.051, 0.5985, 0.008),
            vec3(0.128, 0.003, 0.114),
            0.03,
            COTTON,
        );
    }

    fn cross(&mut self, p: Vec3, span: f32, color: Color) {
        self.block(p, vec3(span, 0.32 * span, 0.01), color);
        for s in [-1., 1.] {
            self.block(
                p + Vec3::Y * (s * 0.33 * span),
                vec3(0.32 * span, 0.34 * span, 0.01),
                color,
            );
        }
    }

    fn notice(&mut self, p: Vec3, a: f32) {
        self.place(p, Quat::from_rotation_z(a), |m| {
            m.block(Vec3::Z * 0.004, vec3(0.31, 0.398, 0.008), COTTON);
            m.block(vec3(0., 0.12, 0.01), vec3(0.258, 0.037, 0.004), SLATE);
            for n in 0..4 {
                m.block(
                    vec3(0., 0.038 - 0.05 * n as f32, 0.01),
                    vec3(0.218, 0.012, 0.004),
                    CART,
                );
            }
            m.block(vec3(0.019, 0.185, 0.015), vec3(0.038, 0.024, 0.014), CLAY);
        });
    }

    fn clipboard(&mut self, p: Vec3, a: f32) {
        self.place(p, Quat::from_rotation_y(a), |m| {
            m.pad(Vec3::Y * 0.01, vec3(0.328, 0.02, 0.435), 0.024, TRIM);
            m.block(Vec3::Y * 0.023, vec3(0.275, 0.006, 0.374), LINEN);
            m.block(vec3(0., 0.033, -0.18), vec3(0.153, 0.014, 0.053), STEEL);
            for n in 0..5 {
                m.block(
                    vec3(-0.018, 0.027, -0.105 + 0.052 * n as f32),
                    vec3(0.18, 0.002, 0.013),
                    CART,
                );
            }
            m.block(vec3(0.074, 0.028, 0.14), vec3(0.083, 0.004, 0.046), CLAY);
        });
    }

    fn worktop(&mut self, size: Vec3, finish: Color) {
        let s = size - vec3(0.084, 0., 0.10);
        self.block(Vec3::Y * 0.075, vec3(s.x - 0.11, 0.15, s.z - 0.065), TRIM);
        self.block(Vec3::Y * 0.515, vec3(s.x, 0.801, s.z), finish);
        self.pad(
            Vec3::Y * 0.922,
            vec3(size.x - 0.026, 0.055, size.z - 0.03),
            0.033,
            SLATE,
        );
        self.pad(Vec3::Y * 0.9725, vec3(size.x, 0.055, size.z), 0.049, TAPE);
    }

    fn ledger(&mut self) {
        let rack = world::SHELF;
        let p = rack.center().with_y(0.);
        self.block(
            p - Vec3::Z * 0.214 + Vec3::Y * 1.023,
            vec3(0.899, 2.046, 0.042),
            SLATE,
        );
        for s in [-1., 1.] {
            self.block(p + vec3(0.44 * s, 1.04, 0.), vec3(0.056, 2.078, 0.45), CART);
        }
        for y in [0.082, 0.514, 0.91, 1.30, 1.68, 2.08] {
            self.block(p + Vec3::Y * (y - 0.025), vec3(0.856, 0.05, 0.46), ENAMEL);
            self.block(
                p + vec3(-0.25, y - 0.025, 0.232),
                vec3(0.202, 0.032, 0.004),
                TAPE,
            );
        }
        for (a, y) in [
            (-0.18, 0.082),
            (0.18, 0.082),
            (-0.084, 0.514),
            (0.145, 0.91),
        ] {
            self.boxed(p + vec3(a, y, 0.017), 0.343, 0.261);
        }

        let desk = world::DESK;
        self.place(desk.center().with_y(0.), Quat::IDENTITY, |m| {
            m.worktop(desk.size(), SLATE);
            for x in [-0.344, 0.344] {
                for i in 0..3 {
                    m.drawer(
                        vec3(x, 0.249 + i as f32 * 0.257, 0.30),
                        0.663,
                        0.226,
                        ENAMEL,
                    );
                }
            }
            m.clipboard(vec3(-0.16, 1., 0.01), 0.113);
            for n in 0..3 {
                let p = vec3(0.40, 1.0305 + 0.061 * n as f32, -0.053);
                m.place(p, Quat::from_rotation_y(n as f32 * 0.086), |b| {
                    b.block(
                        Vec3::ZERO,
                        vec3(0.28, 0.061, 0.398),
                        if n == 2 { CLAY } else { TEAL },
                    );
                    b.block(vec3(0., 0., 0.199), vec3(0.252, 0.042, 0.004), COTTON);
                });
            }
        });
        self.block(vec3(2.87, 1.753, 0.179), vec3(1.343, 0.815, 0.038), SLATE);
        self.block(vec3(2.87, 1.753, 0.201), vec3(1.248, 0.719, 0.022), OAK);
        self.notice(vec3(2.45, 1.769, 0.212), 0.072);
        self.block(vec3(3.045, 1.807, 0.218), vec3(0.753, 0.401, 0.012), COTTON);
        self.stencil(vec3(3.045, 1.807, 0.226), 0.021, "RENT DUE", CLAY);
        self.block(vec3(3.045, 1.691, 0.227), vec3(0.627, 0.016, 0.006), CLAY);
        for x in [2.713, 3.376] {
            self.block(vec3(x, 1.985, 0.229), vec3(0.039, 0.035, 0.01), OCHRE);
        }
    }

    fn boxed(&mut self, base: Vec3, w: f32, h: f32) {
        self.pad(base + Vec3::Y * (h * 0.5), vec3(w, h, 0.317), 0.013, OAK);
        self.block(
            base + vec3(0., h * 0.5, 0.),
            vec3(0.069, h - 0.001, 0.322),
            TAPE,
        );
        self.block(
            base + vec3(-0.061, h * 0.54, 0.163),
            vec3(0.131, h * 0.62, 0.006),
            COTTON,
        );
        self.block(
            base + vec3(-0.061, h * 0.54, 0.167),
            vec3(0.098, 0.021, 0.002),
            TRIM,
        );
    }

    fn drawer(&mut self, p: Vec3, w: f32, h: f32, c: Color) {
        self.block(p, vec3(w, h, 0.028), c);
        self.block(p + Vec3::Z * 0.024, vec3(w * 0.39, 0.036, 0.023), TRIM);
        self.block(p + Vec3::Z * 0.04, vec3(w * 0.336, 0.024, 0.009), STEEL);
    }
    fn bay(&mut self) {
        let t = world::TABLE;
        self.place(t.center().with_y(0.), Quat::IDENTITY, |m| {
            // Match the OP plinth offset, head cushion and split foot pads.
            let p = super::layout::PLINTH.with_y(0.);
            m.pad(p + Vec3::Y * 0.041, vec3(1.235, 0.082, 0.786), 0.143, TRIM);
            m.pad(p + Vec3::Y * 0.105, vec3(1.159, 0.062, 0.741), 0.123, CART);
            m.pad(p + Vec3::Y * 0.39, vec3(0.546, 0.53, 0.544), 0.075, ENAMEL);
            for y in [0.199, 0.561, 0.65] {
                m.pad(p + Vec3::Y * y, vec3(0.581, 0.038, 0.574), 0.072, SLATE);
            }
            m.pad(Vec3::Y * 0.711, vec3(2.257, 0.119, 0.644), 0.066, STEEL);
            for side in [-1., 1.] {
                let z = 0.376 * side;
                for x in [-0.747, 0.562] {
                    m.block(
                        vec3(x, 0.714, 0.353 * side),
                        vec3(0.085, 0.088, 0.158),
                        TRIM,
                    );
                }
                m.pipe(vec3(-0.84, 0.723, z), vec3(0.85, 0.723, z), 0.029, CART);
            }
            m.pad(
                vec3(-0.94, 0.828, 0.),
                vec3(0.428, 0.124, 0.63),
                0.072,
                CHARCOAL,
            );
            m.pad(
                vec3(-0.245, 0.829, 0.),
                vec3(0.939, 0.126, 0.683),
                0.041,
                SLATE,
            );
            for s in [-1., 1.] {
                m.pad(
                    vec3(0.682, 0.826, 0.165 * s),
                    vec3(0.891, 0.12, 0.311),
                    0.048,
                    CHARCOAL,
                );
            }
            m.pad(
                vec3(-0.312, 0.901, 0.),
                vec3(0.671, 0.018, 0.765),
                0.025,
                DRAPE,
            );
            for side in [-1., 1.] {
                let mut top = vec3(-0.646, 0.91, side * 0.36);
                let mut hem = vec3(-0.646, 0.52, side * 0.472);
                for i in 1..=8 {
                    let x = -0.646 + i as f32 * 0.0835;
                    let edge = vec3(x, 0.91, side * (if i == 8 { 0.36 } else { 0.38 }));
                    let end = vec3(
                        x,
                        0.534 + 0.018 * (i as f32 * 2.7).sin(),
                        side * (if i % 2 == 0 { 0.484 } else { 0.466 }),
                    );
                    let points = if side > 0. {
                        [hem, end, edge, top]
                    } else {
                        [end, hem, top, edge]
                    };
                    m.quad(
                        points,
                        if i % 2 == 0 {
                            DRAPE
                        } else {
                            Color::srgb_u8(40, 76, 88)
                        },
                    );
                    m.quad([points[3], points[2], points[1], points[0]], SLATE);
                    top = edge;
                    hem = end;
                }
            }
        });

        let cart = world::CART;
        self.place(cart.center().with_y(0.), Quat::IDENTITY, |m| {
            for x in [-0.295, 0.295] {
                for z in [-0.30, 0.30] {
                    m.pipe(
                        vec3(x - 0.032, 0.065, z),
                        vec3(x + 0.032, 0.065, z),
                        0.065,
                        TRIM,
                    );
                    m.pipe(
                        vec3(x - 0.035, 0.065, z),
                        vec3(x + 0.035, 0.065, z),
                        0.029,
                        STEEL,
                    );
                    m.pipe(vec3(x, 0.11, z), vec3(x, 0.854, z), 0.022, CART);
                }
            }
            for y in [0.225, 0.568, 0.842] {
                m.pad(Vec3::Y * y, vec3(0.714, 0.046, 0.73), 0.05, STEEL);
                m.pad(
                    Vec3::Y * (y + 0.027),
                    vec3(0.668, 0.008, 0.683),
                    0.041,
                    CART,
                );
            }
            m.drawer(vec3(0., 0.719, 0.32), 0.663, 0.16, SLATE);
            m.block(vec3(0., 0.709, -0.015), vec3(0.659, 0.22, 0.646), TRIM);
            for n in -1..=1 {
                let x = 0.143 * n as f32;
                m.pipe(vec3(x, 0.32, -0.143), vec3(x, 0.32, 0.153), 0.064, COTTON);
                m.pipe(vec3(x, 0.32, 0.154), vec3(x, 0.32, 0.165), 0.028, TRIM);
            }
            for x in [-0.316, 0.316] {
                m.block(vec3(x, 0.891, -0.001), vec3(0.022, 0.038, 0.63), STEEL);
            }
            m.pad(
                vec3(-0.09, 0.889, 0.049),
                vec3(0.358, 0.032, 0.24),
                0.049,
                COTTON,
            );
            m.pad(
                vec3(-0.09, 0.906, 0.049),
                vec3(0.293, 0.004, 0.161),
                0.033,
                SLATE,
            );
        });

        let cabinet = world::CABINET;
        self.place(cabinet.center().with_y(0.), Quat::IDENTITY, |m| {
            m.block(Vec3::Y * 0.062, vec3(1.45, 0.124, 0.49), TRIM);
            m.pad(Vec3::Y * 1.117, vec3(1.656, 2.008, 0.49), 0.022, ENAMEL);
            m.pad(Vec3::Y * 2.096, vec3(1.688, 0.068, 0.569), 0.028, TRIM);
            for x in [-0.398, 0.398] {
                m.block(vec3(x, 1.492, 0.256), vec3(0.763, 1.056, 0.026), SLATE);
                m.block(vec3(x, 1.492, 0.273), vec3(0.672, 0.948, 0.012), GLASS);
                for i in 0..3 {
                    m.drawer(vec3(x, 0.273 + 0.276 * i as f32, 0.251), 0.765, 0.248, CART);
                }
                m.block(
                    vec3(x * 0.18, 1.36, 0.285),
                    vec3(0.041, 0.301, 0.031),
                    COTTON,
                );
            }
        });

        // Mounted viewer and a simplified rib study behind the glass.
        self.place(vec3(0., 1.63, -3.25), Quat::IDENTITY, |m| {
            m.block(Vec3::Z * 0.049, vec3(1.33, 0.923, 0.098), TRIM);
            m.block(Vec3::Z * 0.114, vec3(1.265, 0.847, 0.032), CART);
            m.block(Vec3::Z * 0.138, vec3(1.153, 0.732, 0.016), STEEL);
            m.block(Vec3::Z * 0.15, vec3(0.621, 0.699, 0.008), SLATE);
            for x in [-0.199, 0.199] {
                m.block(vec3(x, 0.354, 0.161), vec3(0.125, 0.057, 0.024), TRIM);
            }
            m.block(vec3(0., 0.009, 0.156), vec3(0.042, 0.558, 0.004), GLASS);
            for side in [-1., 1.] {
                for n in 0..7 {
                    let y = 0.244 - 0.061 * n as f32;
                    let w = side * (0.167 + 0.023 * (3. - (3. - n as f32).abs()));
                    m.pipe(
                        vec3(0.02 * side, y, 0.162),
                        vec3(w, y - 0.04, 0.162),
                        0.009,
                        STEEL,
                    );
                    m.pipe(
                        vec3(w, y - 0.04, 0.162),
                        vec3(w * 1.067, y - 0.092, 0.162),
                        0.009,
                        GLASS,
                    );
                }
            }
        });
        // Enamel service trunk with keyed sockets beside the viewer. Keep it
        // above the work surface and behind the operating cart.
        for side in [-1., 1.] {
            let x = 1.315 * side;
            self.block(vec3(x, 1.367, -3.216), vec3(1.057, 0.235, 0.068), TRIM);
            self.block(vec3(x, 1.367, -3.173), vec3(1.002, 0.186, 0.018), ENAMEL);
            for (i, c) in [OCHRE, LINEN, CLAY].into_iter().enumerate() {
                let s = x + side * (i as f32 * 0.185 - 0.347);
                self.pipe(vec3(s, 1.372, -3.164), vec3(s, 1.372, -3.14), 0.065, c);
                self.pipe(
                    vec3(s, 1.372, -3.14),
                    vec3(s, 1.372, -3.134),
                    0.031,
                    CHARCOAL,
                );
            }
            for i in [-1., 1.] {
                let s = x + side * (0.288 + 0.079 * i);
                self.block(vec3(s, 1.367, -3.153), vec3(0.103, 0.129, 0.022), SLATE);
                self.block(vec3(s, 1.367, -3.133), vec3(0.061, 0.088, 0.018), COTTON);
            }
            let run = x + side * 0.401;
            self.pipe(vec3(run, 1.484, -3.223), vec3(run, 3., -3.223), 0.021, CART);
            for y in [1.579, 2.351, 2.899] {
                self.block(vec3(run, y, -3.22), vec3(0.092, 0.028, 0.06), SLATE);
            }
        }
        // Hard services on both sides of the arch, with a folded privacy screen.
        for x in [-2.793, 2.793] {
            self.block(vec3(x, 1.674, -0.046), vec3(1.294, 0.763, 0.092), SLATE);
            for n in -2..=2 {
                self.block(
                    vec3(x + n as f32 * 0.229, 1.673, -0.109),
                    vec3(0.202, 0.671, 0.034),
                    ENAMEL,
                );
                self.block(
                    vec3(x + n as f32 * 0.229, 1.52, -0.13),
                    vec3(0.124, 0.032, 0.012),
                    TRIM,
                );
            }
            self.block(vec3(x, 1.097, -0.039), vec3(2.514, 0.067, 0.078), CART);
        }
        self.pipe(
            vec3(-4.25, 2.461, -3.122),
            vec3(-2.516, 2.461, -3.122),
            0.03,
            STEEL,
        );
        self.block(vec3(-2.55, 2.461, -3.183), vec3(0.089, 0.078, 0.134), TRIM);
        for i in 0..7 {
            let x = -4.045 + 0.195 * i as f32;
            self.pipe(vec3(x, 2.461, -3.122), vec3(x, 2.319, -3.122), 0.017, TRIM);
            self.block(vec3(x, 1.343, -3.122), vec3(0.195, 2., 0.102), DRAPE);
            self.pipe(vec3(x, 0.338, -3.084), vec3(x, 2.343, -3.084), 0.083, TEAL);
        }
    }

    fn upgrade(&mut self, anchor: ClinicPropAnchor) {
        use ClinicPropAnchor::*;
        match anchor {
            Thread => {
                let base = world::THREAD.center().with_y(world::THREAD.min.y);
                for x in [-0.184, 0.184] {
                    for i in 0..2 {
                        let p = base + vec3(x, 0.158 * i as f32, 0.);
                        self.boxed(p, 0.346, 0.158);
                        self.block(
                            p + vec3(0.076, 0.08, 0.163),
                            vec3(0.081, 0.103, 0.005),
                            TEAL,
                        );
                        self.cross(p + vec3(0.076, 0.08, 0.17), 0.062, COTTON);
                    }
                }
            }
            Cooler => self.place(world::COOLER.center().with_y(0.), Quat::IDENTITY, |m| {
                m.pad(Vec3::Y * 0.036, vec3(0.49, 0.072, 0.63), 0.06, SLATE);
                m.pad(Vec3::Y * 0.318, vec3(0.54, 0.51, 0.685), 0.054, DRAPE);
                m.pad(Vec3::Y * 0.58, vec3(0.544, 0.038, 0.699), 0.039, TRIM);
                m.pad(Vec3::Y * 0.644, vec3(0.557, 0.109, 0.714), 0.047, COTTON);
                for x in [-0.179, 0.179] {
                    m.block(vec3(x, 0.534, 0.346), vec3(0.058, 0.171, 0.033), STEEL);
                }
                m.cross(vec3(0., 0.297, 0.347), 0.207, COTTON);
            }),
            Lamp => self.place(world::LAMP.center().with_y(0.), Quat::IDENTITY, |m| {
                let a = vec3(-0.664, 2.777, -0.264);
                let b = vec3(-0.395, 2.545, 0.146);
                let c = vec3(0., 2.403, -0.02);
                m.pipe(a.with_y(3.), a.with_y(2.927), 0.142, SLATE);
                m.pipe(a, a.with_y(2.93), 0.056, STEEL);
                for (u, v) in [(a, b), (b, c)] {
                    m.pipe(u, v, 0.052, CART);
                    m.pipe(u - Vec3::Z * 0.063, u + Vec3::Z * 0.063, 0.088, COTTON);
                }
                m.pipe(c, c.with_y(2.266), 0.061, STEEL);
                m.pipe(c.with_y(2.331), c.with_y(2.265), 0.185, TRIM);
                m.pipe(c.with_y(2.265), c.with_y(2.151), 0.352, ENAMEL);
                m.pipe(c.with_y(2.151), c.with_y(2.141), 0.308, SLATE);
                for i in 0..6 {
                    let axis = Vec2::from_angle(i as f32 * PI / 3.) * 0.194;
                    let p = vec3(axis.x, 2.141, axis.y + c.z);
                    m.pipe(p, p.with_y(2.12), 0.086, LINEN);
                }
            }),
            Shredder => self.place(world::SHREDDER.center().with_y(0.), Quat::IDENTITY, |m| {
                m.pad(Vec3::Y * 0.045, vec3(0.473, 0.09, 0.497), 0.032, TRIM);
                m.pad(Vec3::Y * 0.361, vec3(0.519, 0.617, 0.536), 0.046, SLATE);
                m.block(vec3(0., 0.325, 0.273), vec3(0.404, 0.408, 0.014), CHARCOAL);
                for i in -4..=4 {
                    let x = i as f32 * 0.039;
                    m.place(
                        vec3(x, 0.215 + 0.02 * (i % 2) as f32, 0.283),
                        Quat::from_rotation_z(0.175 * i as f32),
                        |b| b.block(Vec3::ZERO, vec3(0.016, 0.14, 0.006), COTTON),
                    );
                }
                m.pad(Vec3::Y * 0.746, vec3(0.551, 0.17, 0.568), 0.042, CART);
                m.block(vec3(0., 0.834, -0.05), vec3(0.434, 0.006, 0.062), CHARCOAL);
                m.block(vec3(0.136, 0.756, 0.291), vec3(0.099, 0.04, 0.019), OCHRE);
            }),
        }
    }
}

pub(super) fn build(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let finish = materials.add(StandardMaterial {
        perceptual_roughness: style::MATTE,
        metallic: 0.,
        ..default()
    });
    let mut spawn = |batch: Batch, upgrade: Option<ClinicPropAnchor>| {
        let mut entity = commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(batch.surface.finish())),
            MeshMaterial3d(finish.clone()),
            Transform::IDENTITY,
        ));
        if let Some(anchor) = upgrade {
            entity.insert((Visibility::Hidden, anchor, super::patient::Motion));
        }
    };
    let mut shell = Batch::default();
    shell.shell();
    shell.reception();
    spawn(shell, None);
    let mut bay = Batch::default();
    bay.bay();
    bay.ledger();
    spawn(bay, None);
    for spec in crate::economy::UPGRADES {
        let anchor = spec.prop;
        let mut batch = Batch::default();
        batch.upgrade(anchor);
        spawn(batch, Some(anchor));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fitted_props_stay_inside_their_world_envelopes() {
        for spec in crate::economy::UPGRADES {
            let mut geometry = Batch::default();
            geometry.upgrade(spec.prop);
            let mesh = geometry.surface.finish();
            let vertices = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let bounds = match spec.prop {
                ClinicPropAnchor::Lamp => world::LAMP,
                ClinicPropAnchor::Thread => world::THREAD,
                ClinicPropAnchor::Shredder => world::SHREDDER,
                ClinicPropAnchor::Cooler => world::COOLER,
            };
            let mut mounted = false;
            for &xyz in vertices {
                let v = Vec3::from(xyz);
                assert!(
                    v.cmpge(bounds.min - Vec3::splat(1e-5)).all()
                        && v.cmple(bounds.max + Vec3::splat(1e-5)).all(),
                    "{} exceeds its reserved volume at {v}",
                    spec.id
                );
                let support = if spec.prop == ClinicPropAnchor::Lamp {
                    bounds.max.y
                } else {
                    bounds.min.y
                };
                mounted |= (v.y - support).abs() < 1e-5;
            }
            assert!(mounted, "{} must touch its support", spec.id);
        }
    }
}
