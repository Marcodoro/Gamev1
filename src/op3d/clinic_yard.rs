//! Exterior set. Only flat ground inside the fence, with the street scenery
//! beyond it so every playable patch of lawn stays clear for the capsule.
use super::*;

const MOSS: Color = Color::srgb_u8(115, 128, 88);
const SAGE: Color = Color::srgb_u8(121, 133, 95);
const LEAVES: Color = Color::srgb_u8(84, 105, 78);

pub(super) fn build(m: &mut Batch) {
    facade(m);
    grounds(m);
    let extent = world::YARD;
    let mid = extent.center().with_y(0.);
    for (p, angle, width) in [
        (mid.with_z(extent.min.z), PI, extent.size().x),
        (mid.with_z(extent.max.z), 0., extent.size().x),
        (mid.with_x(extent.min.x), -FRAC_PI_2, extent.size().z),
        (mid.with_x(extent.max.x), FRAC_PI_2, extent.size().z),
    ] {
        m.place(p, Quat::from_rotation_y(angle), |m| fence(m, width));
    }
    street(m);
}

fn facade(m: &mut Batch) {
    // Office finish meets this cornice exactly at x=2.65 on the front.
    for (p, angle, lo, hi) in [
        (Vec3::Z * 9.32, 0., -9.36, 2.65),
        (Vec3::X * (-9.36), -FRAC_PI_2, -3.046, 9.32),
        (Vec3::Z * (-3.046), PI, -2.81, 9.36),
        (Vec3::X * 2.81, FRAC_PI_2, -3., 3.046),
    ] {
        m.place(p, Quat::from_rotation_y(angle), |m| {
            for (y, rise, depth, c) in [(3.055, 0.14, 0.065, TRIM), (2.973, 0.024, 0.023, TAPE)] {
                m.block(
                    vec3((lo + hi) * 0.5, y, depth * 0.5),
                    vec3(hi - lo, rise, depth),
                    c,
                );
            }
            if angle == 0. {
                foundation(m, lo, -3.56 - JAMB_WIDTH);
                foundation(m, -1.64 + JAMB_WIDTH, hi);
            } else {
                foundation(m, lo, hi);
                let x = lo + 0.25;
                m.pipe(vec3(x, 0., 0.068), vec3(x, 3.012, 0.068), 0.054, SLATE);
                for y in [0.27, 1.66, 2.88] {
                    m.block(vec3(x, y, 0.069), vec3(0.143, 0.042, 0.138), STEEL);
                }
                // Vents and cable ducts break up the windowless service walls.
                for side in [lo + 1.48, if angle < 0. { 4.68 } else { hi - 1.42 }] {
                    m.block(vec3(side, 2.16, 0.037), vec3(1.05, 0.51, 0.074), TRIM);
                    for i in 0..5 {
                        m.block(
                            vec3(side, 1.992 + i as f32 * 0.084, 0.083),
                            vec3(0.963, 0.046, 0.039),
                            CART,
                        );
                    }
                }
            }
        });
    }
    for (x, z) in [(-7.65, -1.32), (1.51, -1.58), (-6.14, 8.19)] {
        let p = vec3(x, 3.12, z);
        m.pad(p + Vec3::Y * 0.055, vec3(1.08, 0.11, 0.757), 0.082, TRIM);
        m.pad(p + Vec3::Y * 0.353, vec3(0.975, 0.49, 0.672), 0.058, CART);
        m.pad(p + Vec3::Y * 0.631, vec3(1.015, 0.066, 0.715), 0.056, SLATE);
        for i in 0..4 {
            m.block(
                p + vec3(0., 0.201 + i as f32 * 0.092, 0.34),
                vec3(0.739, 0.04, 0.019),
                TRIM,
            );
        }
    }
    // Shallow storm hood over the front entrance.
    m.block(vec3(-2.6, 2.905, 9.777), vec3(2.723, 0.096, 0.914), TEAL);
    m.block(vec3(-2.6, 2.877, 10.227), vec3(2.712, 0.136, 0.044), TRIM);
    for x in [-3.764, -1.436] {
        m.pipe(vec3(x, 2.437, 9.32), vec3(x, 2.876, 10.048), 0.032, STEEL);
    }
}

fn foundation(m: &mut Batch, lo: f32, hi: f32) {
    for (y, rise, depth, c) in [
        (0.45, 0.66, 0.020, OLIVE),
        (0.06, 0.12, 0.036, TRIM),
        (0.80, 0.04, 0.039, TRIM),
    ] {
        m.block(
            vec3((lo + hi) * 0.5, y, depth * 0.5),
            vec3(hi - lo, rise, depth),
            c,
        );
    }
}

fn grounds(m: &mut Batch) {
    let b = world::YARD;
    // Keep lawn geometry outside the actual building footprint. All walking
    // faces end at y=0, including the concrete apron and the entrance kerb.
    for (lo, hi, n, f) in [
        (b.min.x, b.max.x, b.min.z, -3.046),
        (b.min.x, -9.36, -3.046, 9.32),
        (2.81, b.max.x, -3.046, 3.),
        (7.17, b.max.x, 3., b.max.z),
        (2.65, 7.17, 12.68, b.max.z),
        (b.min.x, -3.89, 9.32, b.max.z),
        // Leave the actual delivery rectangle out of the lawn.
        (-1.31, -1.20, 9.32, b.max.z),
        (-1.20, 0.90, 9.32, 9.62),
        (-1.20, 0.90, 11.32, b.max.z),
        (0.90, 2.65, 9.32, b.max.z),
    ] {
        let width = (hi - lo) / 6.;
        let depth = (f - n) / 4.;
        // Break up the lawn into irregular facets, preserving straight seams at
        // the edges of the apron and the building.
        let corner = |i: i32, j: i32| {
            let hash = (i * 41 + j * 59 + i * j * 11) % 23;
            let jitter = hash as f32 / 46. - 0.25;
            let dx = if i == 0 || i == 6 { 0. } else { jitter };
            let dz = if j == 0 || j == 4 { 0. } else { -jitter };
            vec3(
                lo + width * (i as f32 + dx),
                0.,
                n + depth * (j as f32 + dz),
            )
        };
        for i in 0..6 {
            for j in 0..4 {
                let p = corner(i, j);
                let q = corner(i + 1, j + 1);
                let c = if (i * 3 + j) % 5 < 2 { MOSS } else { SAGE };
                m.quad([p, corner(i, j + 1), q, p], c);
                m.quad(
                    [p, q, corner(i + 1, j), p],
                    if (i + j * 7) % 3 == 0 { SAGE } else { MOSS },
                );
            }
        }
    }
    delivery_mat(m);
    m.block(vec3(-2.60, -0.07, 11.91), vec3(2.38, 0.10, 5.18), TRIM);
    m.tiles(-3.79, -1.41, 9.32, b.max.z, 3, 6, PUTTY);
    for x in [-3.84, -1.36] {
        m.block(vec3(x, -0.018, 11.91), vec3(0.10, 0.036, 5.18), TILE);
    }
    // The mat's ribs are alternating strips, not decals over a second top face.
    for i in 0..17 {
        let c = if i % 2 == 0 { CHARCOAL } else { TRIM };
        m.block(
            vec3(-2.6, 0.01, 9.48 + i as f32 * 0.05),
            vec3(1.816, 0.020, 0.05),
            c,
        );
    }
}

// +X on the print reads to the right as the player comes out of Reception.
// All ink is inlay. The pad, lettering, bands and lawn each own their area on Y=0.
fn delivery_mat(m: &mut Batch) {
    m.place(
        vec3(-0.15, 0., 10.47),
        Quat::from_rotation_y(PI) * Quat::from_rotation_x(-FRAC_PI_2),
        |m| {
            let rect = |m: &mut Batch, x0: f32, x1: f32, y0: f32, y1: f32, c| {
                m.quad(
                    [
                        vec3(x0, y0, 0.),
                        vec3(x1, y0, 0.),
                        vec3(x1, y1, 0.),
                        vec3(x0, y1, 0.),
                    ],
                    c,
                );
            };
            // Painted loading zone with a broken amber perimeter.
            for i in 0..15 {
                let lo = -1.05 + 0.14 * i as f32;
                let col = if i % 2 == 0 { OCHRE } else { TRIM };
                rect(m, lo, lo + 0.14, -0.85, -0.78, col);
                rect(m, lo, lo + 0.14, 0.78, 0.85, col);
            }
            rect(m, -1.05, -0.98, -0.78, 0.78, TRIM);
            rect(m, 0.98, 1.05, -0.78, 0.78, TRIM);
            rect(m, -0.98, 0.98, -0.35, 0.78, SLATE);
            let pitch = 0.046;
            let half = 0.5 * (4 * "DELIVERY".len() - 1) as f32 * pitch;
            let y = -0.565;
            rect(m, -0.98, 0.98, -0.78, y - 2.5 * pitch, TRIM);
            rect(m, -0.98, 0.98, y + 2.5 * pitch, -0.35, TRIM);
            rect(m, -0.98, -half, y - 2.5 * pitch, y + 2.5 * pitch, TRIM);
            rect(m, half, 0.98, y - 2.5 * pitch, y + 2.5 * pitch, TRIM);
            m.lettering(Vec3::Y * y, pitch, "DELIVERY", LINEN, Some(TRIM));
        },
    );
}

#[test]
fn mat_is_one_flush_surface_with_no_overlay() {
    let mut m = Batch::default();
    delivery_mat(&mut m);
    m.assert_separated();
    let mut area = 0.;
    for [a, b, c, d] in m.faces {
        for p in [a, b, c, d] {
            assert!(
                p.y.abs() < 1e-5
                    && (-1.201..0.901).contains(&p.x)
                    && (9.619..11.321).contains(&p.z)
            );
        }
        area += (b - a).cross(d - a).y;
    }
    assert!((area - 2.1 * 1.7).abs() < 0.0001);
}

fn fence(m: &mut Batch, width: f32) {
    let count = (width / 2.) as i32;
    m.block(vec3(0., 0.1715, 0.08), vec3(width, 0.343, 0.16), TILE);
    m.block(vec3(0., 0.374, 0.08), vec3(width, 0.062, 0.157), TRIM);
    for y in [0.526, 1.875] {
        m.block(vec3(0., y, 0.079), vec3(width, 0.084, 0.085), OLIVE);
    }
    for i in 0..count {
        let x = 2. * i as f32 - width * 0.5;
        m.block(
            vec3(x + 0.08, 1.1765, 0.08),
            vec3(0.125, 1.543, 0.125),
            SLATE,
        );
        m.pad(
            vec3(x + 0.08, 1.974, 0.08),
            vec3(0.156, 0.052, 0.156),
            0.032,
            STEEL,
        );
        for j in 1..8 {
            let at = x + 0.08 + j as f32 * 0.25;
            m.block(vec3(at, 1.143, 0.08), vec3(0.033, 1.476, 0.035), TRIM);
        }
    }
}

#[test]
fn fence_cap_meets_the_plinth_without_overlapping_it() {
    let mut batch = Batch::default();
    fence(&mut batch, 4.);
    batch.assert_separated();
}

fn street(m: &mut Batch) {
    // Quiet side street with a dashed centreline and overgrown verges.
    m.block(vec3(-1., -0.216, 3.5), vec3(90., 0.316, 80.), OLIVE);
    m.block(vec3(-1., -0.029, 18.16), vec3(60., 0.058, 7.), SLATE);
    for i in -10..10 {
        m.block(
            vec3(i as f32 * 3., 0.009, 18.16),
            vec3(1.408, 0.018, 0.088),
            LINEN,
        );
    }
    for side in [14.93, 21.39] {
        m.block(vec3(-1., 0.026, side), vec3(60., 0.052, 0.512), TILE);
    }
    for (x, z, scale) in [
        (-16., 7., 1.16),
        (-15.9, -4., 0.95),
        (-9.45, -9.44, 1.21),
        (4.72, -9.62, 1.05),
        (14.6, 0.89, 1.17),
        (14.51, 11.43, 0.88),
        (-10.43, 22.72, 1.19),
        (-0.28, 23.12, 1.36),
        (9.45, 22.92, 0.94),
    ] {
        tree(m, vec3(x, -0.058, z), scale);
    }
    for (p, yaw) in [
        (vec3(0., 0., 27.), PI),
        (vec3(0., 0., -17.), 0.),
        (vec3(-24., 0., 4.), FRAC_PI_2),
        (vec3(23., 0., 4.), -FRAC_PI_2),
    ] {
        m.place(p, Quat::from_rotation_y(yaw), |m| {
            for (n, h) in [5.4, 8.75, 6.1, 10.6, 5.8, 7.3, 9.11]
                .into_iter()
                .enumerate()
            {
                let x = (n as f32 - 3.) * 6.28;
                let c = [TILE, OLIVE, CART, OAK][n % 4];
                m.block(vec3(x, h * 0.5 - 0.05, 0.), vec3(6.26, h, 5.72), c);
                m.block(vec3(x, h, 0.), vec3(6.273, 0.186, 5.908), TRIM);
                m.block(
                    vec3(x + 1.81, h + 0.537, -1.032),
                    vec3(0.78, 1.074, 0.89),
                    c,
                );
                for dx in [-1.76, 0., 1.76] {
                    for dy in [1.71, 3.81] {
                        m.block(vec3(x + dx, h - dy, 2.872), vec3(1.079, 1.23, 0.024), TRIM);
                    }
                }
            }
        });
    }
}

// Irregular faceted crowns: two broken rings with a slightly off-centre tip.
fn tree(m: &mut Batch, p: Vec3, scale: f32) {
    m.pipe(p, p + Vec3::Y * 2.94 * scale, 0.172 * scale, OAK);
    for (offset, rad, color) in [
        (vec3(-0.571, 2.623, 0.), 1.194, OLIVE),
        (vec3(0.616, 2.746, 0.11), 1.27, LEAVES),
        (vec3(0.02, 3.798, 0.), 1.12, MOSS),
    ] {
        let center = p + offset * scale;
        let r = rad * scale;
        let ring = |i: usize| {
            let v = Vec2::from_angle(i as f32 * PI * 0.25);
            let d = vec3(v.x, 0., v.y) * if i % 3 == 0 { 1.05 } else { 0.93 };
            [
                center + (d - Vec3::Y * 0.349) * r,
                center + (d * 0.824 + Vec3::Y * 0.548) * r,
            ]
        };
        let tip = center + vec3(-0.17, 1.06, 0.07) * r;
        let base = center - Vec3::Y * 0.77 * r;
        for i in 0..8 {
            let [a, b] = ring(i);
            let [c, d] = ring((i + 1) % 8);
            m.quad([a, b, d, c], color);
            m.quad([base, a, c, base], color);
            m.quad([tip, d, b, tip], color);
        }
    }
}
