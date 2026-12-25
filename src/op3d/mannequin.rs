//! +X runs from head to feet. The cross sections have a planar crest, four
//! chamfers and a flat underside. All attachments remain children of rigid pivots.
use super::{
    geometry::Surface,
    style::{self, MeshCache, MeshId},
};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum Form {
    Head,
    Hair,
    Nose,
    Torso,
    Pear,
    ExamGown,
    Arm,
    Leg,
    Hand,
    Joint,
    Sleeve,
    Cuff,
    Shoe,
}
type Ring = [f32; 4]; // lengthwise coordinate, height, breadth, vertical offset
const HEAD: &[Ring] = &[
    [-1., 0.70, 0.68, 0.],
    [-0.78, 0.958, 0.95, -0.032],
    [-0.43, 1., 1., 0.],
    [0.35, 1., 0.974, 0.],
    [0.76, 0.84, 0.85, 0.09],
    [1., 0.51, 0.61, 0.14],
];
const TORSO: &[Ring] = &[
    [-1., 0.70, 0.77, -0.06],
    [-0.81, 0.97, 1.10, -0.03],
    [-0.54, 1., 1.07, 0.],
    [0.21, 1., 0.895, 0.],
    [0.49, 0.915, 0.875, -0.085],
    [0.84, 0.89, 0.98, -0.11],
    [1., 0.79, 0.93, -0.19],
];
// The Exam top gathers toward the neck. A level crest through the hem
// clears the high point of both body shapes even when scaled lengthwise.
const EXAM_GOWN: &[Ring] = &[
    [-1., 0.79, 0.80, 0.],
    [-0.81, 1., 1.10, 0.],
    [-0.55, 1., 1.08, 0.],
    [0.35, 1., 1.00, 0.],
    [0.86, 1., 1.12, 0.],
    [1., 1., 1.11, 0.],
];
const ARM: &[Ring] = &[
    [-1., 0.72, 0.84, 0.],
    [-0.81, 1., 1.09, 0.],
    [-0.42, 1., 1.02, 0.],
    [-0.08, 0.90, 0.88, -0.07],
    [0.09, 1., 1., 0.],
    [0.52, 1., 0.98, 0.],
    [0.79, 0.73, 0.76, -0.14],
    [1., 0.68, 0.69, -0.19],
];
const LEG: &[Ring] = &[
    [-1., 0.88, 0.9, -0.09],
    [-0.81, 1., 1., 0.],
    [-0.23, 0.86, 0.90, -0.14],
    [0.05, 0.79, 0.79, -0.21],
    [0.28, 0.91, 0.92, -0.09],
    [0.86, 0.65, 0.68, -0.35],
    [1., 0.63, 0.68, -0.37],
];
const JOINT: &[Ring] =
    &[[-1., 0.7, 0.72, 0.], [-0.81, 1., 1., 0.], [0.81, 1., 1., 0.], [1., 0.7, 0.72, 0.]];
const SLEEVE: &[Ring] = &[
    [-1., 0.65, 0.78, 0.],
    [-0.86, 1., 1.04, 0.],
    [0.64, 1., 1., 0.],
    [0.83, 0.93, 0.94, -0.016],
    [0.86, 1., 1., 0.],
    [1., 1., 1., 0.],
];
const SECTION: [[f32; 2]; 8] = [
    [1., -0.60],
    [1., 0.60],
    [0.54, 1.],
    [-0.53, 1.],
    [-1., 0.62],
    [-1., -0.62],
    [-0.53, -1.],
    [0.54, -1.],
];

impl Form {
    fn profile(self) -> &'static [Ring] {
        use Form::*;
        match self {
            Head => HEAD,
            Arm => ARM,
            Leg => LEG,
            Torso | Pear => TORSO,
            ExamGown => EXAM_GOWN,
            Joint => JOINT,
            Sleeve => SLEEVE,
            Cuff => &[[-1., 0.95, 0.95, 0.], [-0.82, 1., 1., 0.], [0.82, 1., 1., 0.], [1., 0.95, 0.95, 0.]],
            Hand => &[
                [-1., 0.76, 0.72, 0.],
                [-0.61, 1., 1., 0.],
                [0.51, 0.9, 0.92, -0.10],
                [1., 0.64, 0.72, -0.24],
            ],
            Nose => &[[-1., 0.13, 0.41, 0.], [0.55, 0.68, 1., 0.28], [1., 0.32, 0.81, -0.03]],
            Hair => {
                &[[-1., 0.77, 0.88, 0.], [-0.65, 1., 1., 0.], [0.6, 1., 1., 0.], [1., 0.93, 0.97, -0.04]]
            }
            Shoe => &[
                [-1., 0.74, 0.84, -0.17],
                [-0.61, 0.88, 0.94, -0.12],
                [0.36, 1., 1., 0.],
                [0.86, 1., 1., 0.],
                [1., 0.9, 0.92, -0.035],
            ],
        }
    }

    // Top of the same faceted cross-section used by the renderer. The surgical
    // drape samples this once at admission, never by ray-walking the triangles.
    pub fn support(self, center: Vec3, half: Vec3, point: Vec2) -> f32 {
        let local = point - center.xz();
        let x = (local.x / half.x).clamp(-1., 1.);
        let rings = self.profile();
        let j = rings.partition_point(|r| r[0] < x).clamp(1, rings.len() - 1);
        let (a, b) = (Vec4::from(rings[j - 1]), Vec4::from(rings[j]));
        let r = a.lerp(b, (x - a.x) / (b.x - a.x));
        let width = half.z * r.z * if self == Self::Pear { 1. + x * 0.19 } else { 1. };
        let z = (local.y.abs() / width).min(1.);
        let crest = 1. - (z - SECTION[1][1]).max(0.) * (1. - SECTION[2][0]) / (1. - SECTION[1][1]);
        let outside = (local.abs() - vec2(half.x, width)).max(Vec2::ZERO);
        center.y + half.y * (r.w + r.y * crest) - outside.length() * 1.45
    }

    pub fn mesh(self) -> Mesh {
        use Form::*;
        let profile=self.profile();
        let mut m = Surface::default();
        let n = profile.len() + 1;
        m.patch(style::SIDES, n as u32, |u, v| {
            let j = (v * n as f32).round() as usize;
            let [x, h, mut w, rise] = profile[j.saturating_sub(1).min(n - 2)];
            if self == Pear {
                w *= 1. + x * 0.19;
            }
            let [mut y, z] = SECTION[(u * style::SIDES as f32).round() as usize % SECTION.len()];
            let z = if j == 0 || j == n {
                y = 0.;
                0.
            } else {
                z
            };
            let shade = if j == 0 || j == n { 0.87 } else { 0.95 + 0.05 * y };
            (vec3(x, h * y + rise, w * z), vec2(u, v), [shade, shade, shade, 1.])
        });
        m.finish()
    }
}

#[derive(Clone)]
pub(super) struct Forms {
    pub head: Handle<Mesh>,
    pub torso: Handle<Mesh>,
    pub exam_gown: Handle<Mesh>,
    pub arm: Handle<Mesh>,
    pub leg: Handle<Mesh>,
    pub hand: Handle<Mesh>,
    pub joint: Handle<Mesh>,
    pub sleeve: Handle<Mesh>,
    pub cuff: Handle<Mesh>,
    pub hair: Handle<Mesh>,
    pub nose: Handle<Mesh>,
    pub shoe: Handle<Mesh>,
    pear: Handle<Mesh>,
}
impl Forms {
    pub fn new(cache: &mut MeshCache, meshes: &mut Assets<Mesh>) -> Self {
        use Form::*;
        let mut part = |f| cache.get(MeshId::Body(f), meshes);
        Self {
            head: part(Head),
            torso: part(Torso),
            exam_gown: part(ExamGown),
            arm: part(Arm),
            leg: part(Leg),
            hand: part(Hand),
            joint: part(Joint),
            sleeve: part(Sleeve),
            cuff: part(Cuff),
            hair: part(Hair),
            nose: part(Nose),
            shoe: part(Shoe),
            pear: part(Pear),
        }
    }
    pub fn chest(&self, pear: bool) -> Handle<Mesh> {
        if pear { &self.pear } else { &self.torso }.clone()
    }
}

#[test]
fn flat_parts_have_supported_crests_and_no_collapsed_faces() {
    use Form::*;
    for part in [Head, Hair, Nose, Torso, Pear, ExamGown, Arm, Leg, Hand, Joint, Sleeve, Cuff, Shoe] {
        let mesh = part.mesh();
        let p = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        let n = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().as_float3().unwrap();
        assert!(p.iter().all(|v| v[1] >= -1.00001 && Vec3::from(*v).is_finite()));
        assert!(
            n.chunks_exact(3).all(|t| t[0] == t[1] && t[1] == t[2] && Vec3::from(t[0]).is_normalized())
        );
    }
}
