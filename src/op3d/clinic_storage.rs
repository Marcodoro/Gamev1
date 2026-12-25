//! Office extension, in the same world frame as the yard and operation rooms.
//! The north partition and sliding door belong to the Office.
use super::*;
use crate::op3d::carry::{BAY_COLUMNS, BOARD_TOPS};

const NORTH: f32 = world::STORAGE.min.z;
const SOUTH: f32 = world::STORAGE.max.z;
const X: f32 = (world::STORAGE.min.x + world::STORAGE.max.x) * 0.5;
const Z: f32 = (NORTH + SOUTH) * 0.5;

pub(super) fn build(m: &mut Batch) {
    m.block(vec3(X, -0.07, 11.), vec3(4.52, 0.10, 3.36), TRIM);
    m.block(vec3(X, 3.06, 11.), vec3(4.52, 0.12, 3.36), TILE);
    floor(m);
    let ash = Color::srgb_u8(115, 119, 111);
    m.place(Vec3::Z * 12.60, Quat::IDENTITY, |m| {
        m.wall(2.65, 7.17);
        m.rail(2.81, 7.01, -0.08, 3., ash, [Through, Through]);
        masonry(m, 2.81, 7.01, -0.08);
        exterior(m, 2.65, 7.17, 0.08, false);
    });
    for (x, inner) in [(2.73, -0.08), (7.09, 0.08)] {
        m.place(Vec3::X * x, Quat::from_rotation_y(-FRAC_PI_2), |m| {
            m.wall(NORTH, SOUTH);
            m.rail(NORTH, SOUTH, inner, 3., ash, [Return, Return]);
            masonry(m, NORTH, SOUTH - 0.024, inner);
            exterior(m, NORTH, 12.68, -inner, inner < 0.);
        });
    }
    // Downpipe moved from the Office's former exterior wall.
    let pipe = vec3(6.77, 0., 12.748);
    m.pipe(pipe, pipe.with_y(3.012), 0.054, SLATE);
    for y in [0.27, 1.66, 2.88] {
        m.block(pipe.with_y(y), vec3(0.143, 0.042, 0.138), STEEL);
    }
    services(m);
}

fn exterior(m: &mut Batch, lo: f32, hi: f32, face: f32, reception_corner: bool) {
    for (base, top, depth, color) in [
        (0., 0.12, 0.036, TRIM),
        (0.12, 0.78, 0.020, OLIVE),
        (0.78, 0.82, 0.039, TRIM),
        (2.961, 2.985, 0.023, TAPE),
        (2.985, 3.125, 0.065, TRIM),
    ] {
        let at = if reception_corner { lo + depth } else { lo };
        m.facing(at, hi, base, top, face, depth, color);
    }
}

// Staggered split blocks sit proud of the wall, leaving its face as mortar.
fn masonry(m: &mut Batch, lo: f32, hi: f32, face: f32) {
    let shades = [
        Color::srgb_u8(133, 131, 125),
        Color::srgb_u8(138, 138, 130),
        Color::srgb_u8(141, 140, 132),
    ];
    for course in 0..7 {
        let bottom = 1.14 + course as f32 * 0.25;
        let mut start = lo - 0.3 * (course % 2) as f32;
        let mut index = course;
        while start < hi {
            let (left, right) = (start.max(lo), (start + 0.60).min(hi));
            if right - left > 0.04 {
                m.facing(
                    left + 0.006,
                    right - 0.006,
                    bottom,
                    bottom + 0.238,
                    face,
                    0.024,
                    shades[index % shades.len()],
                );
            }
            start += 0.60;
            index += 1;
        }
    }
}

// Pour each slab as a triangle fan. Its irregular central patch is part of
// the concrete itself. No decals share the walking surface.
fn floor(m: &mut Batch) {
    let h = vec3(0.70, 0., 0.80);
    for i in 0..3 {
        for j in 0..2 {
            let center = vec3(3.51 + 1.4 * i as f32, 0., 10.12 + 1.6 * j as f32);
            let tint = if (i + j) % 2 == 0 {
                TILE
            } else {
                Color::srgb_u8(123, 120, 115)
            };
            let dark = if (i, j) == (0, 0) || (i, j) == (2, 1) {
                OLIVE
            } else {
                tint
            };
            let x = Vec3::X * (h.x - 0.003);
            let z = Vec3::Z * (h.z - 0.003);
            let edge = [-x - z, -x, -x + z, z, x + z, x, x - z, -z];
            let pivot = center + vec3(0.31 * (-1. + i as f32), 0., 0.33 - j as f32 * 0.54);
            let ring = [0.35, 0.18, 0.48, 0.25, 0.26, 0.19, 0.15, 0.39];
            let inner = |n: usize| pivot.lerp(center + edge[n], ring[n]);
            for k in 0..edge.len() {
                let next = (k + 1) % edge.len();
                let (p, q) = (inner(k), inner(next));
                m.quad([center + edge[k], center + edge[next], q, p], tint);
                m.quad([pivot, p, q, pivot], dark);
            }
        }
    }
}

fn services(m: &mut Batch) {
    // Leave the central aisle and the back-wall slot mouths completely clear.
    for (x, color) in [(3.034, CART), (3.227, OAK)] {
        m.pipe(
            vec3(x, 2.708, NORTH),
            vec3(x, 2.708, SOUTH - 0.024),
            0.055,
            color,
        );
        for z in [9.73, 11.06, 12.14] {
            m.pipe(
                vec3(x, 2.708, z - 0.037),
                vec3(x, 2.708, z + 0.037),
                0.077,
                STEEL,
            );
        }
    }
    for z in [9.73, 11.06, 12.14] {
        m.block(vec3(3.13, 2.611, z), vec3(0.46, 0.04, 0.063), TRIM);
        m.block(vec3(3.13, 2.815, z), vec3(0.032, 0.370, 0.043), TRIM);
    }
    m.pad(vec3(X, 2.956, Z), vec3(1.38, 0.088, 0.39), 0.055, SLATE);
    for offset in [-0.078, 0.078] {
        m.pad(
            vec3(X, 2.892, Z + offset),
            vec3(1.23, 0.04, 0.122),
            0.028,
            style::COTTON,
        );
    }
    for x in [X - 0.463, X + 0.463] {
        m.block(vec3(x, 2.857, Z), vec3(0.034, 0.030, 0.35), STEEL);
    }
}

pub(super) fn light(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        ChildOf(parent),
        PointLight {
            color: Color::srgb_u8(185, 211, 228),
            intensity: 12000.,
            range: 3.52,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(X, 2.70, Z),
    ));
}

pub(super) fn shelves(m: &mut Batch) {
    let rack = world::SECRET_RACK;
    const POST: f32 = 0.05;
    let (a, b) = (rack.min, rack.max);
    let mut foot = a.y;
    for top in BOARD_TOPS {
        let seat = top - 0.06;
        // The posts terminate flush at every board, preserving the full spans.
        for x in [a.x + POST * 0.5, b.x - POST * 0.5] {
            for z in [a.z + POST * 0.5, b.z - POST * 0.5] {
                m.block(
                    vec3(x, (foot + seat) * 0.5, z),
                    vec3(POST, seat - foot, POST),
                    SLATE,
                );
            }
        }
        let width = rack.size().x;
        let back = a.z + 0.038;
        m.block(
            vec3(rack.center().x, top - 0.03, (back + b.z) * 0.5),
            vec3(width, 0.06, b.z - back),
            OLIVE,
        );
        for (dy, rise, c) in [(0.011, 0.022, OCHRE), (0.041, 0.038, CART)] {
            // Solid enamel breaks mark the three mouths even before aiming.
            // Each insert owns its part of the lip, with no overlaid paint.
            let bay = width / BAY_COLUMNS as f32;
            for column in 0..BAY_COLUMNS {
                let x = a.x + bay * (column as f32 + 0.5);
                for (offset, span, finish) in [
                    (-0.5 * bay + 0.02, 0.04, TRIM),
                    (0., bay - 0.08, c),
                    (0.5 * bay - 0.02, 0.04, TRIM),
                ] {
                    m.block(
                        vec3(x + offset, seat + dy, (a.z + back) * 0.5),
                        vec3(span, rise, back - a.z),
                        finish,
                    );
                }
            }
        }
        foot = top;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rack_boards_support_the_six_slots_without_blocking_them() {
        let mut m = Batch::default();
        shelves(&mut m);
        m.assert_separated();
        for x in [4.11, 4.91, 5.71] {
            for y in [0.40, 1.10] {
                let mut hits = 0;
                let half = vec3(0.236, 0.158, 0.185);
                let center = vec3(x, y + half.y, 12.18);
                for face in &m.faces {
                    let lo = face
                        .iter()
                        .copied()
                        .fold(Vec3::splat(f32::INFINITY), Vec3::min);
                    let hi = face
                        .iter()
                        .copied()
                        .fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
                    assert!(lo.z >= 11.875 + 0.025 - 1e-5);
                    let in_slot = (hi - center + half).min(center + half - lo);
                    assert!(in_slot.min_element() <= 1e-5, "blocked slot {center}");
                    if x > lo.x
                        && x < hi.x
                        && 12.18 > lo.z
                        && 12.18 < hi.z
                        && (lo.y - y).abs() < 1e-5
                        && (hi.y - y).abs() < 1e-5
                    {
                        hits += 1;
                    }
                }
                assert_eq!(hits, 1, "slot {x} at height {y}");
            }
        }
    }

    #[test]
    fn both_storage_modes_fit_between_boards_and_uprights() {
        let rack = world::SECRET_RACK;
        assert_eq!(BOARD_TOPS.last(), Some(&rack.max.y));
        assert_eq!((BOARD_TOPS.len() - 1) * BAY_COLUMNS, 6);
        for courses in BOARD_TOPS.windows(2) {
            let space = courses[1] - 0.06 - courses[0];
            for load in [0.52, 0.14] {
                assert!(space > load);
            }
        }
        let usable_half_width = rack.size().x / (2. * BAY_COLUMNS as f32) - 0.05;
        assert!(usable_half_width > 0.344);
        assert!(usable_half_width > 0.216 + 0.031);
    }
    #[test]
    fn floor_has_one_walking_level_and_fills_the_annex() {
        let mut m = Batch::default();
        floor(&mut m);
        let mut area = 0.;
        for [a, b, c, d] in m.faces {
            for p in [a, b, c, d] {
                assert!(p.y.abs() < 1e-5 && world::is_inside_secret_room(p));
            }
            area += ((b - a).cross(d - a) + (c - b).cross(d - b)).y * 0.5;
        }
        assert!((area - 6. * 1.394 * 1.594).abs() < 0.001);
    }
}
