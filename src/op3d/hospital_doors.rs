//! Paired telescopic hospital doors. Each pair nests in a 0.50 m wall pocket.
use super::{
    clinic_architecture::Batch,
    clinic_fps::RADIUS,
    clinic_world::{Bounds, WINDOWS},
};
use bevy::prelude::*;

pub(super) const COUNT: usize = 4;
pub(super) const PANELS: usize = 4;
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
    let trim = Color::srgb_u8(63, 66, 65);
    let enamel = Color::srgb_u8(123, 143, 136);
    let mut b = Batch::default();
    b.block(Vec3::ZERO, vec3(0.478, 2.29, 0.034), trim);
    for s in [-1., 1.] {
        b.block(vec3(0., 0., s * 0.018), vec3(0.45, 2.25, 0.003), enamel);
        b.block(
            vec3(0., -0.108, s * 0.020),
            vec3(0.477, 0.117, 0.003),
            super::TEAL,
        );
        b.block(
            vec3(0., -0.978, s * 0.020),
            vec3(0.448, 0.281, 0.004),
            Color::srgb_u8(97, 107, 105),
        );
        b.block(vec3(0., 0.465, s * 0.020), vec3(0.338, 0.574, 0.004), trim);
        b.block(
            vec3(0., 0.465, s * 0.023),
            vec3(0.293, 0.521, 0.002),
            Color::srgb_u8(83, 104, 108),
        );
        b.block(
            vec3(0., 0.665, s * 0.025),
            vec3(0.293, 0.018, 0.002),
            enamel,
        );
    }
    let leaf = b.finish(meshes);
    for (i, d) in PORTALS.iter().enumerate() {
        for j in 0..PANELS {
            commands.spawn((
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
            ));
        }
    }
    let glass = mats.add(StandardMaterial {
        base_color: Color::srgba(0.41, 0.53, 0.52, 0.115),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.96,
        ..default()
    });
    for b in WINDOWS {
        commands.spawn((
            ChildOf(parent),
            Mesh3d(meshes.add(Cuboid::from_size(b.size()))),
            MeshMaterial3d(glass.clone()),
            Transform::from_translation(b.center()),
            bevy::light::NotShadowCaster,
        ));
    }
}
