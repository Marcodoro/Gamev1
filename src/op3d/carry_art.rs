//! Shared startup meshes. Only the four scored folds pivot on a package.
use super::super::clinic_architecture::{Batch, CLAY, LINEN, OAK, TAPE, TRIM};
use super::{HALF, Supply};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

const KRAFT: Color = Color::srgb_u8(166, 135, 98);
const CHALK: Color = Color::srgb_u8(236, 226, 202);
const SAGE: Color = Color::srgb_u8(75, 135, 137);
const RUST: Color = Color::srgb_u8(180, 95, 55);
const RIM: f32 = 0.132;

fn print(sku: Supply) -> (Color, &'static str) {
    match sku {
        Supply::Sed => (SAGE, "SED-X"),
        Supply::Coag => (RUST, "COAG-V"),
    }
}

pub(super) fn package(kind: Option<Supply>) -> Batch {
    let mut m = Batch::default();
    let w = 2. * HALF.x;
    let d = 2. * HALF.z;
    if let Some(sku) = kind {
        let (band, label) = print(sku);
        m.pad(vec3(0., -0.140, 0.), vec3(0.448, 0.036, 0.346), 0.016, OAK);
        // A dark pulp insert makes each vacancy readable even at 360p.
        m.block(vec3(0., -0.066, 0.), vec3(0.392, 0.112, 0.280), TRIM);
        m.block(vec3(0., 0.013, 0.), vec3(0.392, 0.046, 0.018), TAPE);
        for x in [-0.12, -0.04, 0.04, 0.12] {
            for z in [-0.0745, 0.0745] {
                m.block(vec3(x, 0.013, z), vec3(0.009, 0.046, 0.131), KRAFT);
            }
        }
        for angle in [0., PI] {
            m.place(Vec3::ZERO, Quat::from_rotation_y(angle), |m| {
                // Split the actual wall into print regions. No shell under
                // the colour course, so the interior is hollow on all sides.
                for (low, high, finish) in [
                    (-0.122, -0.064, KRAFT),
                    (-0.064, 0.054, band),
                    (0.054, RIM, TAPE),
                ] {
                    let y = (low + high) * 0.5;
                    m.block(vec3(0., y, 0.150), vec3(0.392, high - low, 0.020), finish);
                    m.block(vec3(0.206, y, 0.), vec3(0.020, high - low, 0.320), finish);
                }
                m.stencil(vec3(0., -0.005, 0.178), 0.014, label, CHALK);
                m.pad(
                    vec3(0.226, 0.024, 0.),
                    vec3(0.020, 0.063, 0.196),
                    0.008,
                    TRIM,
                );
                for x in [-0.15, 0.15] {
                    m.block(vec3(x, 0.093, 0.170), vec3(0.041, 0.078, 0.020), OAK);
                }
            });
        }
    } else {
        m.pad(-Vec3::Y * 0.011, vec3(w, 0.294, d - 0.086), 0.014, OAK);
        for x in [-0.187, 0.187] {
            m.block(vec3(x, 0.147, 0.), vec3(0.044, 0.022, d), TAPE);
            for z in [-0.1635, 0.1635] {
                m.block(vec3(x, 0., z), vec3(0.044, 0.272, 0.043), TAPE);
            }
        }
        m.block(Vec3::Y * 0.147, vec3(0.081, 0.022, d), TAPE);
        for angle in [0., PI] {
            m.place(Vec3::ZERO, Quat::from_rotation_y(angle), |m| {
                m.block(vec3(0., 0.088, 0.1635), vec3(0.081, 0.096, 0.043), TAPE);
                m.block(vec3(-0.027, -0.062, 0.153), vec3(0.27, 0.118, 0.022), LINEN);
                m.stencil(vec3(-0.027, -0.062, 0.185), 0.011, "EMPTY", TRIM);
            });
        }
    }
    m
}

// Each leaf lies along local -Z, pivoting from its scored outer edge.
// Shorten the doctor-facing leaf so the front five caps stay in view.
pub(super) fn hinge(index: usize, angle: f32) -> Transform {
    let (x, z, yaw) = match index {
        0 => (0., 0.160, 0.),
        1 => (0., -0.160, PI),
        2 => (-0.216, 0.018, -FRAC_PI_2),
        3 => (0.216, 0.018, FRAC_PI_2),
        _ => unreachable!("four package folds"),
    };
    Transform::from_xyz(x, RIM + 0.005, z)
        .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(angle))
}

pub(super) fn flap(index: usize, sku: Supply) -> Batch {
    let mut m = Batch::default();
    let (band, label) = print(sku);
    // The seams are physical cuts, with no overlapping lid panels.
    match index {
        0 => m.pad(
            vec3(0., 0., -0.024),
            vec3(0.432, 0.010, 0.048),
            0.008,
            KRAFT,
        ),
        1 => {
            m.pad(vec3(0., 0., -0.042), vec3(0.432, 0.010, 0.084), 0.010, band);
            m.place(
                vec3(0., 0.020, -0.042),
                Quat::from_rotation_y(PI) * Quat::from_rotation_x(-FRAC_PI_2),
                |m| m.stencil(Vec3::ZERO, 0.012, label, CHALK),
            );
        }
        _ => {
            // Interrupted tape seal, painted directly into the panels.
            for (near, far, finish) in [
                (0., 0.018, OAK),
                (0.018, 0.176, KRAFT),
                (0.176, 0.214, TAPE),
            ] {
                m.block(
                    vec3(0., 0., -0.5 * (near + far)),
                    vec3(0.184, 0.010, far - near),
                    finish,
                );
            }
        }
    }
    m
}

// A folded waxed liner joins the two glove contacts. It is part of the
// hand pose, with no free body or independent inventory.
pub(super) fn cradle() -> Batch {
    let mut m = Batch::default();
    m.pad(
        vec3(0., -0.077, 0.),
        vec3(0.403, 0.014, 0.236),
        0.015,
        LINEN,
    );
    for side in [-1., 1.] {
        m.pad(
            vec3(0., -0.054, side * 0.113),
            vec3(0.398, 0.032, 0.010),
            0.004,
            TAPE,
        );
        m.block(
            vec3(side * 0.197, -0.047, 0.),
            vec3(0.010, 0.046, 0.211),
            SAGE,
        );
    }
    m.block(vec3(0., -0.058, 0.), vec3(0.382, 0.024, 0.009), KRAFT);
    m
}

// Flat eight-sided glass with a stepped neck versus a squared cartridge.
// All bands share butt joints. Both origins sit halfway up a 140 mm body.
pub(super) fn vial(sku: Supply) -> Batch {
    let mut m = Batch::default();
    match sku {
        Supply::Sed => {
            for (base, top, radius, finish) in [
                (-0.070, -0.049, 0.031, SAGE),
                (-0.049, -0.011, 0.031, CHALK),
                (-0.011, 0.020, 0.031, SAGE),
                (0.020, 0.034, 0.018, LINEN),
                (0.034, 0.048, 0.027, SAGE),
                (0.048, 0.054, 0.027, CHALK),
                (0.054, 0.067, 0.023, TRIM),
                (0.067, 0.070, 0.012, Color::srgb_u8(153, 195, 186)),
            ] {
                m.pipe(Vec3::Y * base, Vec3::Y * top, radius, finish);
            }
        }
        Supply::Coag => {
            for (base, top, width, depth, finish) in [
                (-0.070, -0.054, 0.062, 0.062, CLAY),
                (-0.054, -0.038, 0.062, 0.062, LINEN),
                (-0.038, 0.030, 0.062, 0.062, RUST),
                (0.030, 0.043, 0.042, 0.034, TRIM),
                (0.043, 0.066, 0.056, 0.048, CLAY),
                (0.066, 0.070, 0.040, 0.021, Color::srgb_u8(224, 167, 94)),
            ] {
                m.pad(
                    Vec3::Y * (0.5 * (base + top)),
                    vec3(width, top - base, depth),
                    0.006,
                    finish,
                );
            }
        }
    }
    m
}

// Bracket the lip of the selected bay with a pair of painted bars.
pub(super) fn frame() -> Batch {
    let mut m = Batch::default();
    let ink = Color::srgb_u8(195, 204, 147);
    for side in [-1., 1.] {
        m.block(
            vec3(side * 0.238, -0.192, 0.),
            vec3(0.222, 0.040, 0.009),
            ink,
        );
    }
    m
}

#[test]
fn vials_and_folding_lids_fit_their_envelopes() {
    let check = |design: Batch, pose: Transform, limits: Vec3| {
        let mesh = design.into_mesh();
        let vertices = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        for &v in vertices {
            let p = pose.transform_point(Vec3::from_array(v));
            assert!(
                p.abs().cmple(limits + Vec3::splat(1e-5)).all(),
                "{p:?} outside {limits:?}"
            );
        }
    };
    // Outer bay has a 50 mm upright. Allow room for the open lid
    // throughout the spring excursion, including its upright peak.
    let bay = vec3(0.40 - 0.05, 0.64 - HALF.y - 0.004, 0.28);
    for sku in [Supply::Sed, Supply::Coag] {
        check(vial(sku), Transform::IDENTITY, super::VIAL_HALF);
        for i in 0..4 {
            check(flap(i, sku), hinge(i, 0.), HALF);
            for degrees in [90_f32, 112., 125.] {
                check(flap(i, sku), hinge(i, degrees.to_radians()), bay);
            }
        }
    }
}
