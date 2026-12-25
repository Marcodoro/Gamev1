//! The latch, printed stripes, grab recess and parcel tape are baked at
//! startup. One shared mesh per design, one draw surface per visible parcel.
use super::super::clinic_architecture::{Batch, LINEN, OAK, TAPE, TRIM};
use super::{HALF, Supply};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) fn package(kind: Option<Supply>) -> Batch {
    let mut m = Batch::default();
    let w = 2. * HALF.x;
    let d = 2. * HALF.z;
    if let Some(sku) = kind {
        let (band, label) = match sku {
            Supply::Sed => (Color::srgb_u8(89, 143, 147), "SED-X"),
            Supply::Coag => (Color::srgb_u8(184, 103, 63), "COAG-V"),
        };
        m.pad(vec3(0., -0.134, 0.), vec3(w, 0.048, d), 0.025, TRIM);
        m.pad(
            vec3(0., -0.006, 0.),
            vec3(w - 0.048, 0.208, d - 0.088),
            0.022,
            LINEN,
        );
        m.pad(
            vec3(0., 0.108, 0.),
            vec3(w - 0.016, 0.020, d - 0.016),
            0.023,
            TRIM,
        );
        m.pad(vec3(0., 0.128, 0.), vec3(w, 0.020, d), 0.022, band);
        for angle in [0., PI] {
            m.place(Vec3::ZERO, Quat::from_rotation_y(angle), |m| {
                m.block(vec3(0., -0.006, 0.1525), vec3(0.388, 0.124, 0.023), band);
                m.stencil(
                    vec3(0., -0.006, 0.185),
                    0.014,
                    label,
                    Color::srgb_u8(242, 235, 214),
                );
                for x in [-0.133, 0.133] {
                    m.block(vec3(x, 0.081, 0.163), vec3(0.047, 0.034, 0.044), TRIM);
                }
            });
        }
        for sign in [-1., 1.] {
            m.block(
                vec3(sign * 0.224, 0.024, 0.),
                vec3(0.024, 0.063, 0.196),
                TRIM,
            );
        }
        m.place(Vec3::Y * 0.138, Quat::from_rotation_x(-FRAC_PI_2), |m| {
            m.stencil(Vec3::Z * 0.020, 0.012, label, Color::srgb_u8(242, 235, 214));
            for x in [-0.18, 0.18] {
                m.block(vec3(x, 0., 0.010), vec3(0.025, 0.279, 0.020), TRIM);
            }
        });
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
