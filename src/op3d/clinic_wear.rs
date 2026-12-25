//! One baked mesh per independently repairable site. No wear mesh owns a light,
//! collision shape, picking target or camera. Coordinates are in the clinic frame.
use super::super::clinic_architecture::{CART, ENAMEL, GLASS, PUTTY, TILE};
use super::{
    Batch, CLAY, Detail, LINEN, OAK, OCHRE, OLIVE, Patch, REPAIRS, TAPE, TRIM, style, world,
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Zone {
    Reception,
    Office,
    Exam,
    Yard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Repair {
    Reglaze,
    Replaster,
    Retile,
    Roof,
    Electric,
    Drain,
    Masonry,
    Cleanup,
}

// SCALABILITY: a renovation changes this component's repaired bit by stable id.
// The zone and trade group jobs, while each site retains its own mesh/visibility.
// Never use a registry index as a save key.
#[derive(Component, Clone, Copy)]
pub(in super::super) struct DecayElement {
    pub(super) id: &'static str,
    zone: Zone,
    repair_tag: Repair,
    origin: Vec3,
    yaw: f32,
    style: fn(&mut Batch),
    pub(super) repaired: bool,
}

impl DecayElement {
    // Keep the live tube separate from the baked housing. Both inherit the
    // same repair site, so replacing the ceiling removes the lamp too.
    pub(super) fn live_tube(self) -> Option<Batch> {
        if self.repair_tag != Repair::Electric {
            return None;
        }
        let mut tube = Batch::default();
        tube.place(self.origin, Quat::from_rotation_y(self.yaw), |m| {
            m.place(DROP, Quat::from_rotation_z(TILT), |m| {
                m.pipe(
                    vec3(-0.552, -0.071, -0.061),
                    vec3(0.552, -0.071, -0.061),
                    0.03,
                    LINEN,
                );
            });
        });
        Some(tube)
    }

    pub(super) fn build(self, m: &mut Batch) {
        m.place(self.origin, Quat::from_rotation_y(self.yaw), self.style);
    }

    pub(super) fn layer(self) -> Detail {
        match self.repair_tag {
            Repair::Reglaze => Detail::Wear,
            _ => Detail::Structure,
        }
    }

    pub(super) fn name(self) -> Name {
        Name::new(format!("{:?}/{}", self.zone, self.id))
    }
}

pub(super) fn registry() -> impl Iterator<Item = DecayElement> {
    use Repair::*;
    use Zone::*;
    let site = |id, zone, repair_tag, origin, yaw, style: fn(&mut Batch)| DecayElement {
        id,
        zone,
        repair_tag,
        origin,
        yaw,
        style,
        repaired: false,
    };
    [
        site("entry_glass", Reception, Reglaze, Vec3::ZERO, 0., |m| {
            glass(m, REPAIRS[0])
        }),
        site("west_glass", Reception, Reglaze, Vec3::ZERO, 0., |m| {
            glass(m, REPAIRS[1])
        }),
        site(
            "counter_leak",
            Reception,
            Roof,
            world::BIN.center().with_y(0.),
            0.,
            leak,
        ),
        site(
            "waiting_fluorescent",
            Reception,
            Electric,
            vec3(-1.43, 3., 5.22),
            0.,
            broken_light,
        ),
        site(
            "waiting_lino",
            Reception,
            Retile,
            vec3(-0.74, 0., 6.8),
            -0.25,
            scuffs,
        ),
        site(
            "registration_spill",
            Reception,
            Cleanup,
            vec3(-7.21, 0., 5.86),
            0.38,
            tide_mark,
        ),
        site(
            "exit_litter",
            Reception,
            Cleanup,
            vec3(2.04, 0., 8.86),
            -0.09,
            litter,
        ),
        site(
            "bin_litter",
            Reception,
            Cleanup,
            vec3(-8.88, 0., 7.04),
            FRAC_PI_2,
            litter,
        ),
        site(
            "exam_bulletin",
            Reception,
            Masonry,
            vec3(-7.89, 1.80, 3.16),
            0.,
            bulletin,
        ),
        site(
            "queue_plaster",
            Reception,
            Replaster,
            vec3(-3.48, 0., 3.16),
            0.,
            |m| plaster(m, 0.64), // tuck below the reception air return
        ),
        site(
            "filing_wall",
            Office,
            Replaster,
            vec3(3.55, 0., 3.16),
            0.,
            |m| plaster(m, 1.),
        ),
        site(
            "chair_marks",
            Office,
            Retile,
            vec3(5.17, 0., 6.81),
            1.05,
            scuffs,
        ),
        site(
            "office_spill",
            Office,
            Cleanup,
            vec3(6.21, 0., 7.96),
            -1.14,
            tide_mark,
        ),
        site(
            "office_roof",
            Office,
            Roof,
            vec3(6.21, 2.954, 7.96),
            -1.14,
            tide_mark,
        ),
        site(
            "exam_lath",
            Exam,
            Roof,
            vec3(-7.77, 3., 1.42),
            FRAC_PI_2,
            missing_tile,
        ),
        site(
            "exam_damp",
            Exam,
            Replaster,
            vec3(-9., 0., -0.68),
            FRAC_PI_2,
            |m| plaster(m, 1.),
        ),
        site(
            "exam_wheels",
            Exam,
            Retile,
            vec3(-3.84, 0., 1.83),
            0.32,
            scuffs,
        ),
        site(
            "exam_render",
            Yard,
            Replaster,
            vec3(-9.36, 0., -0.29),
            -FRAC_PI_2,
            rain_marks,
        ),
        site(
            "exposed_brick",
            Yard,
            Masonry,
            vec3(-4.17, 0.93, 9.351),
            0.,
            |m| {
                // Missing render between the rain pipe and the jamb. Keep the
                // uneven edge above the plinth and outside the leaf pocket.
                for row in 0..10 {
                    for col in 0..3 {
                        if (row == 0 && col == 2) || (row > 7 && col == 0) || (row == 9 && col == 2)
                        {
                            continue;
                        }
                        let x =
                            (col as f32 - 1.) * 0.252 + if row % 2 == 0 { -0.057 } else { 0.057 };
                        let brick = if (row + col) % 3 == 0 { OAK } else { CLAY };
                        m.block(
                            vec3(x, row as f32 * 0.118, 0.),
                            vec3(0.242, 0.107, 0.014),
                            brick,
                        );
                    }
                }
            },
        ),
        site(
            "storm_pipe",
            Yard,
            Drain,
            vec3(-4.75, 0., 9.32),
            0.,
            downspout,
        ),
        site(
            "entry_kerb",
            Yard,
            Masonry,
            vec3(-3.84, 0., 10.83),
            0.,
            chipped_kerb,
        ),
    ]
    .into_iter()
}

// A continuous strip with joined corners, even for an abrupt fracture.
fn strip(m: &mut Batch, points: &[Vec3], half_width: Vec3, color: Color) {
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        m.quad(
            [
                a - half_width,
                a + half_width,
                b + half_width,
                b - half_width,
            ],
            color,
        );
    }
}

fn glass(m: &mut Batch, pane: Patch) {
    // The old outer nailed plank and split stay seated against the same jambs.
    pane.build(m);
    let half = pane.pane.size().max_element() * 0.5;
    m.place(pane.pane.center(), Quat::from_rotation_y(pane.yaw), |m| {
        // Broken inner edges. Alternating thick chalk cut faces and dull glass
        // make the outline read against both grass and the lit interior.
        for sign in [-1., 1.] {
            let at = |x: f32, y: f32| vec3(sign * (half - x), sign * (0.54 - y), -0.032);
            for (i, (x, tip, dx)) in [
                (0., 0.27, 0.11),
                (0.19, 0.12, 0.08),
                (0.38, 0.35, 0.02),
                (0.57, 0.11, 0.16),
            ]
            .into_iter()
            .enumerate()
            {
                let a = at(x, 0.);
                let b = at(x + 0.19, 0.);
                let c = at(x + dx, tip);
                let d = a.lerp(b, 0.80);
                m.quad([a, d, c, a], if i % 2 == 0 { GLASS } else { ENAMEL });
                m.quad([d, b, c, d], LINEN);
            }
        }
        let x = -pane.split;
        for sign in [-1., 1.] {
            let p = |dx: f32, y| vec3(x + sign * dx, y, -0.068 - sign * 0.013);
            strip(
                m,
                &[p(-0.29, -0.31), p(0.31, 0.273)],
                vec3(0.035, -sign * 0.026, 0.),
                TAPE,
            );
        }
    });
}

// Flaked finish and an irregular folded-back corner above a split skirting
// board. Local Z is the wall normal. Dado, rail and cove retain their material.
fn plaster(m: &mut Batch, height: f32) {
    let v = |x, y: f32| vec3(x, 1.30 + height * (y - 1.30), 0.024);
    m.quad(
        [v(-0.52, 2.88), v(0.44, 2.88), v(0.31, 2.49), v(-0.47, 2.35)],
        OAK,
    );
    m.quad(
        [v(-0.47, 2.35), v(0.31, 2.49), v(0.08, 2.18), v(-0.08, 2.21)],
        OLIVE,
    );
    m.quad(
        [
            v(-0.47, 2.35),
            v(-0.08, 2.21),
            v(-0.27, 1.58),
            v(-0.41, 1.92),
        ],
        OAK,
    );
    m.quad(
        [
            v(-0.41, 1.92),
            v(-0.27, 1.58),
            v(-0.51, 1.68).with_z(0.102),
            v(-0.41, 1.92),
        ],
        LINEN,
    );
    strip(
        m,
        &[v(0.08, 2.18), v(0.19, 1.91), v(0.125, 1.78), v(0.35, 1.34)],
        Vec3::X * 0.014,
        TRIM,
    );
    let b = |x, y| vec3(x, y, 0.059);
    m.quad(
        [
            b(-0.53, 0.124),
            b(-0.16, 0.032),
            b(0.33, 0.11),
            b(0.33, 0.124),
        ],
        OAK,
    );
    m.quad(
        [
            b(-0.16, 0.032),
            b(0.33, 0.11),
            vec3(0.31, 0.023, 0.126),
            b(-0.16, 0.032),
        ],
        TAPE,
    );
    let p = |x, y| vec3(x, y, 0.044);
    m.quad(
        [p(-0.34, 0.14), p(-0.24, 0.56), p(0.06, 0.35), p(0.29, 0.14)],
        OLIVE,
    );
    m.quad(
        [
            p(-0.24, 0.56),
            p(0.06, 0.35),
            vec3(-0.01, 0.23, 0.118),
            p(-0.24, 0.56),
        ],
        PUTTY,
    );
}

fn scuffs(m: &mut Batch) {
    let p = |x, z| vec3(x, 0.022, z);
    strip(
        m,
        &[
            p(-0.52, -0.39),
            p(-0.26, -0.07),
            p(-0.33, 0.068),
            p(0.1, 0.23),
            p(0.27, 0.41),
        ],
        Vec3::X * 0.016,
        TRIM,
    );
    m.quad(
        [
            p(-0.26, -0.10),
            p(-0.19, -0.17),
            p(-0.085, -0.096),
            p(-0.26, -0.10),
        ],
        OLIVE,
    );
    for x in [0.18, 0.28] {
        strip(
            m,
            &[p(x, -0.41), p(x + 0.12, -0.18), p(x + 0.34, -0.04)],
            Vec3::X * 0.024,
            OLIVE,
        );
    }
}

// Dark drying rim with a paler centre. Shared edges rather than overlaid decals.
fn tide_mark(m: &mut Batch) {
    let rim = [
        (-0.53, -0.08),
        (-0.37, -0.35),
        (0.03, -0.29),
        (0.28, -0.34),
        (0.57, 0.02),
        (0.27, 0.13),
        (0.18, 0.36),
        (-0.31, 0.21),
    ];
    let p = |(x, z): (f32, f32), scale: f32| vec3(x * scale, 0.022, z * scale);
    for (i, a) in rim.into_iter().enumerate() {
        let b = rim[(i + 1) % rim.len()];
        let (u, v) = (p(a, 0.82), p(b, 0.82));
        m.quad([p(a, 1.), p(b, 1.), v, u], OLIVE);
        m.quad([u, v, p(a, 0.), u], PUTTY);
    }
    for z in [0.36, 0.43] {
        strip(
            m,
            &[
                p((-0.29, z + 0.10), 1.),
                p((-0.14, z), 1.),
                p((-0.03, z + 0.03), 1.),
            ],
            Vec3::Z * 0.017,
            TRIM,
        );
    }
}

fn litter(m: &mut Batch) {
    // A crushed carton, two creased leaflets and a torn strip of packing tape.
    m.place(vec3(-0.19, 0., 0.015), Quat::from_rotation_y(-0.17), |m| {
        m.block(Vec3::Y * 0.025, vec3(0.32, 0.05, 0.20), OAK);
        for side in [-1., 1.] {
            let p = |x: f32, y, z| vec3(side * x, y, z);
            m.quad(
                [
                    p(0.16, 0.05, -0.1),
                    p(0.16, 0.05, 0.1),
                    p(0.018, 0.119, 0.1),
                    p(0.018, 0.073, -0.1),
                ],
                if side < 0. { TAPE } else { OCHRE },
            );
        }
    });
    for (x, z, a) in [(0.113, -0.06, 0.46), (0.314, 0.014, -0.13)] {
        m.place(vec3(x, 0., z), Quat::from_rotation_y(a), |m| {
            let p = |x, z| vec3(x, 0.022, z);
            m.quad(
                [
                    p(-0.063, -0.08),
                    p(0.063, -0.08),
                    p(0.063, 0.017),
                    p(-0.063, 0.017),
                ],
                LINEN,
            );
            m.quad(
                [
                    p(-0.063, 0.017),
                    p(0.063, 0.017),
                    vec3(0.063, 0.053, 0.072),
                    vec3(-0.063, 0.053, 0.072),
                ],
                PUTTY,
            );
        });
    }
    strip(
        m,
        &[
            vec3(-0.04, 0.022, 0.13),
            vec3(0.041, 0.047, 0.085),
            vec3(0.122, 0.022, 0.109),
        ],
        Vec3::Z * 0.015,
        TAPE,
    );
}

fn bulletin(m: &mut Batch) {
    m.place(Vec3::ZERO, Quat::from_rotation_z(-0.112), |m| {
        m.block(Vec3::Z * 0.021, vec3(1.11, 0.621, 0.042), TRIM);
        m.block(Vec3::Z * 0.055, vec3(1.044, 0.548, 0.026), OAK);
        m.stencil(vec3(0., 0.186, 0.09), 0.019, "STAFF ROTA", LINEN);
        for (x, angle, title, tint) in [(-0.242, 0.09, "MON", OLIVE), (0.241, -0.055, "TUE", CLAY)]
        {
            m.place(vec3(x, -0.074, 0.068), Quat::from_rotation_z(angle), |m| {
                super::paper(m, 0.387, 0.292, title, 0.015, tint);
            });
        }
    });
}

// The pail itself uses Reception's existing solid. Repairing the leak clears
// this brown tide mark on the ceiling and the pool inside the pail together.
fn leak(m: &mut Batch) {
    let v = |x, z| vec3(x, 2.976, z);
    m.quad(
        [
            v(-0.27, -0.36),
            v(0.39, -0.18),
            v(0.61, 0.2),
            v(-0.27, 0.53),
        ],
        OAK,
    );
    m.quad(
        [
            v(-0.27, -0.36),
            v(0.11, -0.58),
            v(0.39, -0.18),
            v(-0.27, -0.36),
        ],
        OLIVE,
    );
    m.quad(
        [v(0.61, 0.2), v(0.24, 0.61), v(-0.27, 0.53), v(0.61, 0.2)],
        OLIVE,
    );
    m.pad(vec3(0., 2.94, 0.), vec3(0.28, 0.024, 0.34), 0.079, TRIM);
    m.pipe(Vec3::Y * 2.928, Vec3::Y * 2.826, 0.034, CLAY);
    m.pipe(Vec3::Y * 0.494, Vec3::Y * 0.498, 0.153, GLASS);
    m.quad(
        [
            vec3(0.02, 0.52, -0.08),
            vec3(0.11, 0.52, -0.02),
            vec3(0.1, 0.52, 0.02),
            vec3(0.02, 0.52, -0.08),
        ],
        LINEN,
    );
}

// Negative ceiling space is modelled against a dark backing. All hardware
// hangs above the hop envelope. No light, emissive animation or shadow pass.
fn missing_tile(m: &mut Batch) {
    m.block(
        vec3(0., -0.017, 0.),
        vec3(1.37, 0.034, 0.81),
        style::CHARCOAL,
    );
    for x in [-0.62, 0.08, 0.62] {
        m.block(vec3(x, -0.072, 0.), vec3(0.061, 0.076, 0.81), OAK);
    }
    for (z, r, c) in [(-0.13, 0.045, OLIVE), (0.07, 0.029, OCHRE)] {
        m.pipe(vec3(-0.604, -0.16, z), vec3(0.604, -0.16, z), r, c);
    }
    for z in [-0.43, 0.43] {
        m.block(vec3(0., -0.064, z), vec3(1.37, 0.128, 0.05), CART);
    }
    // A tile has come loose at one end. Let the backing show through.
    m.place(
        vec3(-0.622, -0.227, 0.),
        Quat::from_rotation_z(-0.29),
        |m| {
            m.block(vec3(0.286, 0., 0.), vec3(0.572, 0.04, 0.793), PUTTY);
            m.block(vec3(0.053, -0.038, 0.), vec3(0.106, 0.036, 0.793), TRIM);
            let v = |x, z| vec3(x, -0.044, z);
            m.quad(
                [
                    v(0.22, -0.37),
                    v(0.43, -0.29),
                    v(0.53, 0.10),
                    v(0.24, -0.06),
                ],
                OLIVE,
            );
        },
    );
    for x in [-0.622, 0.622] {
        m.block(vec3(x, -0.158, 0.), vec3(0.036, 0.096, 0.761), TRIM);
    }
}

const DROP: Vec3 = Vec3::new(0., -0.384, 0.43);
const TILT: f32 = 0.14;

fn broken_light(m: &mut Batch) {
    missing_tile(m);
    // Two unequal hanger rods and one dead tube leave a skewed silhouette.
    let drop = DROP;
    let tilt = Quat::from_rotation_z(TILT);
    for x in [-0.50, 0.50] {
        let p = drop + tilt * vec3(x, 0.041, 0.);
        m.pipe(p, p.with_y(-0.128), 0.015, TRIM);
    }
    m.place(drop, tilt, |m| {
        m.pad(Vec3::ZERO, vec3(1.247, 0.082, 0.267), 0.036, TRIM);
        m.pipe(
            vec3(-0.552, -0.071, 0.061),
            vec3(0.552, -0.071, 0.061),
            0.03,
            OLIVE,
        );
        for x in [-0.577, 0.577] {
            m.block(vec3(x, -0.077, 0.), vec3(0.05, 0.072, 0.234), CART);
        }
    });
}

fn rain_marks(m: &mut Batch) {
    let v = |x: f32, y| vec3(x * 0.68, y, 0.024);
    for (x, w, bottom) in [
        (-0.61, 0.26, 1.71),
        (-0.31, 0.37, 0.92),
        (0.06, 0.18, 1.41),
        (0.27, 0.34, 2.1),
    ] {
        m.quad(
            [
                v(x, 2.96),
                v(x + w, 2.96),
                v(x + w * 0.62, bottom),
                v(x + w * 0.23, bottom + 0.29),
            ],
            OLIVE,
        );
    }
}

fn downspout(m: &mut Batch) {
    rain_marks(m);
    let run = [
        vec3(-0.17, 3.04, 0.122),
        vec3(0., 2.68, 0.122),
        vec3(0., 1.16, 0.122),
        vec3(-0.23, 0.68, 0.18),
        vec3(-0.23, 0.26, 0.18),
        vec3(-0.36, 0.131, 0.325),
    ];
    for pair in run.windows(2) {
        m.pipe(pair[0], pair[1], 0.057, CART);
    }
    for y in [1.32, 2.48] {
        m.block(vec3(0., y, 0.102), vec3(0.185, 0.054, 0.204), TRIM);
    }
    // Torn open mouth below a kinked run.
    let end = run[5];
    let dir = (end - run[4]).normalize();
    m.pipe(end, end + dir * 0.028, 0.078, OAK);
    m.pipe(end + dir * 0.028, end + dir * 0.049, 0.052, TRIM);
}

fn chipped_kerb(m: &mut Batch) {
    let p = |x, z| vec3(x, 0.022, z);
    strip(
        m,
        &[
            p(-0.05, -0.19),
            p(0.11, -0.02),
            p(0.18, -0.09),
            p(0.52, 0.148),
        ],
        Vec3::Z * 0.017,
        TRIM,
    );
    strip(
        m,
        &[p(-0.05, 0.33), p(0.11, 0.19), p(0.23, 0.22)],
        Vec3::Z * 0.023,
        OLIVE,
    );
    for (x, z, a, w, h, c) in [
        (-0.23, -0.24, 0.3, 0.235, 0.079, TILE),
        (-0.16, 0.13, 0.46, 0.135, 0.062, PUTTY),
        (-0.49, -0.39, 0.94, 0.128, 0.049, TRIM),
        (-0.37, 0.05, -0.38, 0.103, 0.043, TILE),
    ] {
        m.place(vec3(x, h * 0.5, z), Quat::from_rotation_y(a), |m| {
            m.pad(Vec3::ZERO, vec3(w, h, w * 0.62), 0.029, c);
        });
    }
}
