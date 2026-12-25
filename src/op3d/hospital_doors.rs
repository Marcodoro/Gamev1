//! Paired telescopic hospital doors. Each pair nests in a 0.50 m wall pocket.
use super::{
    clinic_architecture::Batch,
    clinic_fps::RADIUS,
    clinic_world::{Bounds, WINDOWS},
};
use bevy::prelude::*;

pub(super) const COUNT: usize = 5;
pub(super) const PANELS: usize = 4;
// The innermost leaf runs on the Reception-facing track.
pub(super) const STREET: usize = 3;
pub(super) const STORAGE: usize = 4;
pub(super) const POSTED_LEAF: usize = 0;
pub(super) const HALF: f32 = 0.96;
const HEIGHT: f32 = 2.30;
const SECONDS: f32 = 0.54;
#[derive(Clone, Copy)]
pub(super) struct Portal {
    pub center: Vec3,
    pub along_z: bool,
    pub name: &'static str,
}
pub(super) const PORTALS: [Portal; COUNT] = [
    Portal {
        center: Vec3::new(0., 0., 3.08),
        along_z: false,
        name: "OP",
    },
    Portal {
        center: Vec3::new(-5.80, 0., 3.08),
        along_z: false,
        name: "DIAGNOSE",
    },
    Portal {
        center: Vec3::new(2.73, 0., 7.65),
        along_z: true,
        name: "OFFICE",
    },
    Portal {
        center: Vec3::new(-2.60, 0., 9.24),
        along_z: false,
        name: "OUTSIDE",
    },
    Portal {
        center: Vec3::new(4.91, 0., 9.24),
        along_z: false,
        name: "STAFF ONLY",
    },
];
impl Portal {
    fn dimensions(self, along: f32, depth: f32) -> Vec3 {
        if self.along_z {
            vec3(depth, HEIGHT, along)
        } else {
            vec3(along, HEIGHT, depth)
        }
    }
    pub fn opening(self) -> Bounds {
        let h = self.dimensions(HALF * 2., 0.16) * 0.5;
        let c = self.center.with_y(HEIGHT * 0.5);
        Bounds {
            min: c - h,
            max: c + h,
        }
    }
    pub fn panel(self, i: usize, amount: f32) -> Bounds {
        let sign = if i < PANELS / 2 { -1. } else { 1. };
        let outside = i % 2 == 1;
        let start = HALF * if outside { 0.75 } else { 0.25 };
        let x = sign * start.lerp(HALF * 1.25 + 0.009, amount);
        let z = if outside { 0.031 } else { -0.031 };
        let c = self.center
            + if self.along_z {
                vec3(z, HEIGHT * 0.5, x)
            } else {
                vec3(x, HEIGHT * 0.5, z)
            };
        let h = self.dimensions(HALF * 0.5, 0.048) * 0.5;
        Bounds {
            min: c - h,
            max: c + h,
        }
    }
    fn occupied(self, player: Vec3) -> bool {
        let b = self.opening();
        player
            .xz()
            .distance_squared(player.xz().clamp(b.min.xz(), b.max.xz()))
            < (RADIUS + 0.065).powi(2)
    }
}
#[derive(Default, Clone, Copy)]
pub(super) struct HospitalDoor {
    pub open: bool,
    travel: f32,
}
#[derive(Resource, Default)]
pub(super) struct HospitalDoors(pub [HospitalDoor; COUNT]);
impl HospitalDoors {
    pub fn amount(&self, i: usize) -> f32 {
        let t = self.0[i].travel;
        t * t * (3. - 2. * t)
    }
    pub fn toggle(&mut self, i: usize, p: Vec3) {
        if !self.0[i].open || !PORTALS[i].occupied(p) {
            self.0[i].open = !self.0[i].open;
        }
    }
    pub fn tick(&mut self, dt: f32, p: Vec3) {
        for (d, portal) in self.0.iter_mut().zip(PORTALS) {
            if !d.open && d.travel > 0. && portal.occupied(p) {
                d.open = true;
            }
            d.travel = (d.travel + if d.open { dt / SECONDS } else { -dt / SECONDS }).clamp(0., 1.);
        }
    }
}

#[derive(Component)]
pub(super) struct Panel(usize, usize);
pub(super) fn animate(doors: Res<HospitalDoors>, mut panels: Query<(&Panel, &mut Transform)>) {
    if !doors.is_changed() {
        return;
    }
    for (Panel(i, j), mut t) in &mut panels {
        let p = PORTALS[*i].panel(*j, doors.amount(*i)).center();
        if t.translation != p {
            t.translation = p;
        }
    }
}
// One continuous painted skin per face. Every band is butt-jointed, including
// the lite and kick plate. The two telescoping skins stay 20 mm apart.
fn door_leaf() -> Batch {
    let mut b = Batch::default();
    let trim = Color::srgb_u8(63, 66, 65);
    let enamel = Color::srgb_u8(123, 143, 136);
    let lite = Color::srgb_u8(83, 104, 108);
    let kick = Color::srgb_u8(97, 107, 105);
    let half = vec3(0.239, 1.145, 0.021);
    for s in [-1., 1.] {
        let p = Vec3::X * half.x;
        let q = Vec3::Y * half.y;
        let r = Vec3::Z * half.z;
        let x = p * s;
        let y = q * s;
        b.quad([x - y - r, x + y - r, x + y + r, x - y + r], trim);
        b.quad([y - x - r, y - x + r, y + x + r, y + x - r], trim);
        // From bottom up, the middle width changes at each painted edge.
        let mut bottom = -half.y;
        for (top, width, border, inner) in [
            (-1.125, half.x, trim, trim),
            (-0.838, 0.225, trim, kick),
            (-0.167, 0.225, trim, enamel),
            (-0.05, half.x, trim, super::TEAL),
            (0.178, 0.225, trim, enamel),
            (0.204, 0.169, enamel, trim),
            (0.656, 0.147, trim, lite),
            (0.674, 0.147, trim, enamel),
            (0.725, 0.147, trim, lite),
            (0.752, 0.169, enamel, trim),
            (1.125, 0.225, trim, enamel),
            (half.y, half.x, trim, trim),
        ] {
            let outer = if width < 0.225 { 0.225 } else { half.x };
            for (lo, hi, c) in [
                (-half.x, -outer, trim),
                (-outer, -width, border),
                (-width, width, inner),
                (width, outer, border),
                (outer, half.x, trim),
            ] {
                if hi <= lo {
                    continue;
                }
                let at = |u, v| vec3(u * s, v, s * half.z);
                b.quad(
                    [at(lo, bottom), at(hi, bottom), at(hi, top), at(lo, top)],
                    c,
                );
            }
            bottom = top;
        }
    }
    b
}

// Keep the collision thickness in WINDOWS. Each visible opening owns exactly
// one transparent surface, with no second pane or transparent edge faces.
fn glazing(bounds: Bounds) -> Mesh {
    let size = bounds.size();
    let width = if size.x > size.z {
        Vec3::X * size.x
    } else {
        Vec3::Z * size.z
    };
    let (u, v) = (width * 0.5, Vec3::Y * size.y * 0.5);
    let mut quad = Batch::default();
    quad.quad([-u - v, u - v, u + v, -u + v], Color::WHITE);
    quad.into_mesh()
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    let paint = mats.add(StandardMaterial {
        perceptual_roughness: 0.94,
        ..default()
    });
    let leaf = door_leaf().finish(meshes);
    for (i, d) in PORTALS.iter().enumerate() {
        for j in 0..PANELS {
            let entity = commands
                .spawn((
                    ChildOf(parent),
                    Panel(i, j),
                    leaf.clone(),
                    MeshMaterial3d(paint.clone()),
                    Transform::from_translation(d.panel(j, 0.).center()).with_rotation(
                        Quat::from_rotation_y(if d.along_z {
                            std::f32::consts::FRAC_PI_2
                        } else {
                            0.
                        }),
                    ),
                ))
                .id();
            if i == STREET && j == POSTED_LEAF {
                super::clinic_decay::post_demand(commands, entity, meshes, paint.clone());
            }
        }
    }
    let glass = mats.add(StandardMaterial {
        base_color: Color::srgba(0.41, 0.53, 0.52, 0.115),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        double_sided: true,
        perceptual_roughness: 0.96,
        ..default()
    });
    for b in WINDOWS {
        commands.spawn((
            ChildOf(parent),
            Mesh3d(meshes.add(glazing(b))),
            MeshMaterial3d(glass.clone()),
            Transform::from_translation(b.center()),
            bevy::light::NotShadowCaster,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_sheet_per_aperture() {
        for b in WINDOWS {
            let mesh = glazing(b);
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let thin = if b.size().x > b.size().z { 2 } else { 0 };
            assert!(positions.iter().all(|p| p[thin].abs() < 1e-6));
            let area: f32 = positions
                .chunks_exact(3)
                .map(|p| {
                    let [a, b, c] = [p[0], p[1], p[2]].map(Vec3::from);
                    (b - a).cross(c - a).length() * 0.5
                })
                .sum();
            assert!((area - b.size().x.max(b.size().z) * b.size().y).abs() < 1e-5);
        }
    }

    #[test]
    fn telescoping_skins_cover_once_and_stay_separated() {
        let leaf = door_leaf();
        leaf.assert_separated();
        let mesh = leaf.into_mesh();
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let d = positions.iter().map(|p| p[2].abs()).fold(0., f32::max);
        for portal in PORTALS {
            let centers = portal.panel(1, 1.).center() - portal.panel(0, 1.).center();
            assert!(centers.length() - 2. * d >= 0.015);
            assert!(0.08 - centers.length() * 0.5 - d >= 0.015);
        }
    }
}
