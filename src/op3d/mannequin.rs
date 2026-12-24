//! Reusable longitudinal sections in rigid patient sockets. X runs head to toe.
//! A section specifies axial position, height radius, width radius and centre rise.
use super::geometry::Surface;
use bevy::prelude::*;
use std::f32::consts::TAU;

type Ring = [f32; 4];
const HEAD: &[Ring] = &[
    [-1., 0.015, 0.015, 0.],
    [-0.93, 0.40, 0.39, 0.],
    [-0.77, 0.72, 0.75, 0.],
    [-0.48, 0.935, 0.962, -0.01],
    [-0.16, 1., 1., 0.],
    [0.12, 0.963, 0.966, 0.028],
    [0.42, 0.84, 0.87, 0.075],
    [0.68, 0.68, 0.72, 0.113],
    [0.86, 0.49, 0.549, 0.13],
    [0.98, 0.23, 0.28, 0.16],
    [1., 0.014, 0.014, 0.16],
];
const TORSO: &[Ring] = &[
    [-1., 0.17, 0.35, 0.],
    [-0.954, 0.56, 0.74, 0.],
    [-0.849, 0.865, 1.04, 0.],
    [-0.69, 0.974, 1.1, 0.],
    [-0.42, 1., 1.037, 0.],
    [-0.17, 1., 0.947, 0.],
    [0.18, 1., 0.86, 0.],
    [0.42, 0.935, 0.82, -0.034],
    [0.70, 0.95, 0.94, -0.045],
    [0.85, 0.89, 0.98, -0.107],
    [1., 0.70, 0.83, -0.20],
    [1.04, 0.02, 0.66, -0.25],
];
const ARM: &[Ring] = &[
    [-1., 0.025, 0.03, 0.],
    [-0.94, 0.714, 0.71, 0.],
    [-0.84, 0.972, 1.032, 0.],
    [-0.68, 1., 1.09, 0.],
    [-0.45, 1., 1.026, 0.],
    [-0.14, 0.93, 0.90, -0.04],
    [0., 0.899, 0.85, -0.04],
    [0.18, 0.975, 0.964, 0.],
    [0.36, 1., 1., 0.],
    [0.55, 0.945, 0.91, -0.032],
    [0.82, 0.738, 0.717, -0.156],
    [1., 0.624, 0.695, -0.21],
    [1.04, 0.02, 0.04, -0.23],
];
const LEG: &[Ring] = &[
    [-1., 0.72, 0.74, 0.],
    [-0.92, 1., 1.07, 0.],
    [-0.77, 1., 1.1, 0.],
    [-0.47, 0.94, 1., -0.05],
    [-0.14, 0.834, 0.86, -0.10],
    [0.066, 0.86, 0.83, -0.13],
    [0.28, 0.9, 0.896, -0.10],
    [0.66, 0.739, 0.70, -0.245],
    [0.90, 0.56, 0.601, -0.367],
    [1., 0.55, 0.525, -0.37],
    [1.04, 0.025, 0.04, -0.37],
];
const JOINT: &[Ring] = &[
    [-1., 0.01, 0.01, 0.],
    [-0.96, 0.65, 0.66, 0.],
    [-0.8, 0.983, 0.96, 0.],
    [-0.5, 1., 1., 0.],
    [0.36, 0.861, 0.9, 0.],
    [0.82, 0.78, 0.81, 0.],
    [0.96, 0.6, 0.61, 0.],
    [1., 0.01, 0.01, 0.],
];
const HAND: &[Ring] = &[
    [-1., 0.02, 0.02, 0.],
    [-0.85, 0.77, 0.73, 0.],
    [-0.51, 0.97, 0.97, 0.],
    [-0.16, 1., 1., 0.],
    [0.28, 0.88, 0.93, -0.075],
    [0.63, 0.715, 0.8, -0.147],
    [0.87, 0.51, 0.59, -0.21],
    [0.975, 0.26, 0.263, -0.27],
    [1., 0.01, 0.01, -0.27],
];
const CUFF: &[Ring] = &[
    [-1., 0.7, 0.72, 0.],
    [-0.98, 0.96, 0.96, 0.],
    [-0.90, 1., 1., 0.],
    [0.90, 1., 1., 0.],
    [0.98, 0.96, 0.96, 0.],
    [1., 0.7, 0.72, 0.],
];
const SLEEVE: &[Ring] = &[
    [-1., 0.02, 0.02, 0.],
    [-0.92, 0.68, 0.75, 0.],
    [-0.74, 0.96, 0.98, 0.],
    [-0.39, 1., 1.06, 0.],
    [0.33, 1., 1., 0.],
    [0.89, 0.976, 0.93, 0.],
    [0.975, 1., 0.95, 0.],
    [1., 0.94, 0.92, 0.],
];
const COVER: &[Ring] = &[
    [-1., 0.79, 0.81, 0.],
    [-0.965, 0.96, 0.95, 0.],
    [-0.84, 1., 1., 0.],
    [-0.4, 0.98, 1., -0.011],
    [0.19, 0.954, 0.97, -0.025],
    [0.62, 0.849, 0.924, -0.12],
    [0.77, 0.91, 0.92, -0.05],
    [0.87, 1.187, 0.92, 0.228],
    [0.95, 1.205, 0.92, 0.218],
    [1., 0.86, 0.875, 0.125],
    [1.012, 0.02, 0.7, 0.125],
];

fn loft(profile: &[Ring], power: f32, fold: f32) -> Mesh {
    wrapped(profile, power, fold, 0.)
}

fn wrapped(profile: &[Ring], power: f32, fold: f32, valley_depth: f32) -> Mesh {
    let mut m = Surface::default();
    m.patch(20, profile.len() as u32 - 1, |u, v| {
        let k = v * (profile.len() - 1) as f32;
        let i = (k as usize).min(profile.len() - 2);
        let ring = Vec4::from(profile[i]).lerp(profile[i + 1].into(), k - i as f32);
        let a = TAU * u;
        let yz = Vec2::from_angle(a);
        let section = yz / (yz.x.abs().powf(power) + yz.y.abs().powf(power)).powf(1. / power);
        let wrinkle = (a * 7. + v * 3.).sin() * (a * 2. - v * 4.).cos() * fold;
        let mut p = section * ring.yz() * (1. + wrinkle);
        // Longitudinal fold between the two leg crests under the surgical drape.
        let valley = (-p.y.powi(2) * 12.).exp() * p.x.max(0.);
        p.x -= valley * valley_depth * (0.46 + 0.54 * v);
        p.x = (p.x + ring.w).max(-1.);
        let ao = 1. - 0.37 * (-p.x).max(0.).powi(2) + wrinkle * 1.65;
        (vec3(ring.x, p.x, p.y), vec2(u, v), [ao, ao, ao, 1.])
    });
    m.finish()
}

#[derive(Clone)]
pub(super) struct Forms {
    pub head: Handle<Mesh>,
    pub torso: Handle<Mesh>,
    pub arm: Handle<Mesh>,
    pub leg: Handle<Mesh>,
    pub hand: Handle<Mesh>,
    pub joint: Handle<Mesh>,
    pub sleeve: Handle<Mesh>,
    pub cuff: Handle<Mesh>,
    pub cover: Handle<Mesh>,
    pub shirt: Handle<Mesh>,
}
impl Forms {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        Self {
            head: meshes.add(loft(HEAD, 2.18, 0.)),
            torso: meshes.add(loft(TORSO, 2.46, 0.)),
            arm: meshes.add(loft(ARM, 2.24, 0.)),
            leg: meshes.add(loft(LEG, 2.12, 0.012)),
            hand: meshes.add(loft(HAND, 2.25, 0.)),
            joint: meshes.add(loft(JOINT, 2.14, 0.)),
            sleeve: meshes.add(loft(SLEEVE, 2.23, 0.017)),
            cuff: meshes.add(loft(CUFF, 2.25, 0.)),
            cover: meshes.add(wrapped(COVER, 3.45, 0.027, 0.26)),
            shirt: meshes.add(loft(TORSO, 2.42, 0.022)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounded_sections_have_outward_normals_and_a_supported_crown() {
        for p in [HEAD, TORSO, ARM, LEG, HAND, JOINT, SLEEVE, COVER, CUFF] {
            let mesh = loft(p, 2.2, 0.);
            let pos = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let n = mesh
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .unwrap()
                .as_float3()
                .unwrap();
            assert!(
                pos.iter()
                    .all(|v| v[1] >= -1. && Vec3::from(*v).is_finite())
            );
            let mid = (p.len() / 2) * 21;
            assert!(n[mid][1] > 0.75 && n[mid + 5][2] > 0.75);
        }
    }
}
