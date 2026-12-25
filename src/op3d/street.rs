//! One visitor outside the front door. Simulation advances on shift time.
//! No patient slot, operating-room input or surgical invoice is involved.
use super::{
    CHARCOAL, Clinic, Mode, Workspace,
    carry::{CarryState, StreetOffer},
    clinic_architecture::{Batch, CLAY, OAK, OCHRE, OLIVE, TAPE, TRIM},
    clinic_fps::LocalView,
    clinic_hub::ClinicState,
    clinic_world::{REACH, area},
};
use bevy::{light::NotShadowCaster, prelude::*};
use std::fmt::Write;

pub(super) const PRICE: i32 = 30;
const WAIT: f32 = 50.;
const WALK: f32 = 6.4;
const CORNER: Vec3 = Vec3::new(-10.40, 0., 8.10);
const WALL: Vec3 = Vec3::new(-4.14, 0., 9.665);

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Phase {
    #[default]
    Away,
    Arriving,
    Leaning,
    Leaving,
}

#[derive(Resource, Default)]
pub(super) struct StreetVisit {
    shift: Option<(u64, u32, i32)>,
    seed: u32,
    phase: Phase,
    elapsed: f32,
    interval: f32,
    paid: bool,
}

impl StreetVisit {
    fn start_shift(&mut self, key: (u64, u32, i32)) {
        if self.shift != Some(key) {
            *self = Self {
                shift: Some(key),
                seed: key.1 ^ (key.2 as u32).wrapping_mul(0x9e3779b9),
                ..default()
            };
            self.schedule();
        }
    }

    fn schedule(&mut self) {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.interval = 100. + 40. * (self.seed >> 8) as f32 / 16_777_216.;
    }

    fn targeted_bounds(&self, ray: Ray3d) -> bool {
        // Front face only. Don't offer a transaction through the waiting-room wall.
        ray.origin.z > 9.36
            && area(WALL.x - 0.37, WALL.x + 0.37, 9.37, 10., 0.04, 1.85)
                .hit(&RayCast3d::from_ray(ray, REACH))
                .is_some()
    }

    pub(super) fn targeted(&self, ray: Ray3d) -> bool {
        self.phase == Phase::Leaning && self.targeted_bounds(ray)
    }

    // One edge out of Leaning owns payment. Held E, repeats and late presses
    // can't consume a second item. Arrival times are measured start to start.
    fn advance(&mut self, dt: f32, sell: impl FnOnce() -> bool) {
        self.interval -= dt;
        self.elapsed += dt;
        let next = match self.phase {
            Phase::Away if self.interval <= 0. => {
                self.schedule();
                self.paid = false;
                Phase::Arriving
            }
            Phase::Arriving if self.elapsed >= WALK => Phase::Leaning,
            Phase::Leaning => {
                self.paid = sell();
                if self.paid || self.elapsed >= WAIT {
                    Phase::Leaving
                } else {
                    return;
                }
            }
            Phase::Leaving if self.elapsed >= WALK => Phase::Away,
            _ => return,
        };
        self.phase = next;
        self.elapsed = 0.;
    }

    fn say(&self) -> Option<&'static str> {
        if self.phase != Phase::Leaving || self.elapsed >= 3.3 {
            return None;
        }
        Some(if self.paid {
            "Pleasure, doc. Keep it quiet."
        } else {
            "Waste of time..."
        })
    }

    fn pose(&self) -> (Vec3, f32, f32) {
        let departing = self.phase == Phase::Leaving;
        let progress = if self.phase == Phase::Leaning {
            1.
        } else if departing {
            1. - self.elapsed / WALK
        } else {
            self.elapsed / WALK
        };
        let u = progress.clamp(0., 1.);
        let position = route(u);
        let direction = (route((u + 0.02).min(1.)) - route((u - 0.02).max(0.)))
            * if departing { -1. } else { 1. };
        let shuffle = (1. - u).min(0.075) / 0.075;
        let walk = shuffle * shuffle * (3. - 2. * shuffle);
        let yaw = direction.x.atan2(direction.z) * walk;
        (position, yaw, walk)
    }
}

// Turn the corner behind the west wall, stay off the step and delivery pad.
fn route(u: f32) -> Vec3 {
    let a = vec3(-10.40, 0., 10.33);
    let b = vec3(-4.36, 0., 10.33);
    if u < 0.25 {
        CORNER.lerp(a, u * 4.)
    } else if u < 0.88 {
        a.lerp(b, (u - 0.25) / 0.63)
    } else {
        b.lerp(WALL, (u - 0.88) / 0.12)
    }
}

pub(super) fn prompt(s: &mut String, offer: StreetOffer) {
    match offer {
        StreetOffer::Vial => {
            let _ = write!(s, "[E] SELL MEDICATION (+${PRICE} CASH)");
        }
        StreetOffer::Crate => s.push_str("SET DOWN AN OPEN CRATE  /  [F] TAKE ONE VIAL FIRST"),
        StreetOffer::Empty => s.push_str("NO MEDS TO SELL"),
    }
}

#[derive(Component)]
pub(super) enum Part {
    Coat,
    Head,
    Leg(f32),
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let finish = materials.add(StandardMaterial {
        perceptual_roughness: super::style::MATTE,
        ..default()
    });
    let ink = Color::srgb_u8(43, 46, 48);
    let fabric = Color::srgb_u8(89, 99, 81);
    for part in [Part::Coat, Part::Head, Part::Leg(-1.), Part::Leg(1.)] {
        let mut m = Batch::default();
        match part {
            Part::Leg(side) => {
                m.pipe(Vec3::ZERO, vec3(0., -0.39, 0.055), 0.108, TRIM);
                m.pipe(vec3(0., -0.385, 0.055), vec3(0., -0.762, 0.), 0.088, TRIM);
                m.pad(vec3(0., -0.79, 0.06), vec3(0.189, 0.116, 0.29), 0.052, ink);
                m.pad(vec3(0., -0.855, 0.06), vec3(0.194, 0.030, 0.30), 0.055, OAK);
                m.block(
                    vec3(0.096 * side, -0.79, 0.085),
                    vec3(0.008, 0.031, 0.095),
                    TAPE,
                );
            }
            Part::Coat => {
                m.pad(vec3(0., 0.26, 0.), vec3(0.53, 0.61, 0.34), 0.073, fabric);
                m.pad(vec3(0., -0.06, 0.), vec3(0.50, 0.071, 0.33), 0.048, ink);
                m.pad(
                    vec3(0., 0.545, 0.012),
                    vec3(0.595, 0.155, 0.355),
                    0.071,
                    OLIVE,
                );
                m.pad(
                    vec3(0., 0.634, -0.039),
                    vec3(0.408, 0.134, 0.352),
                    0.071,
                    ink,
                );
                m.pad(
                    vec3(0., 0.096, 0.167),
                    vec3(0.366, 0.16, 0.092),
                    0.037,
                    OLIVE,
                );
                m.block(vec3(0., 0.36, 0.176), vec3(0.018, 0.351, 0.012), ink);
                for side in [-1., 1.] {
                    let elbow = vec3(0.34 * side, 0.204, 0.);
                    m.pipe(vec3(0.25 * side, 0.564, 0.), elbow, 0.102, fabric);
                    m.pipe(elbow, vec3(0.173 * side, 0.101, 0.18), 0.089, fabric);
                    m.pipe(
                        vec3(0.197 * side, 0.12, 0.17),
                        vec3(0.151 * side, 0.095, 0.192),
                        0.087,
                        ink,
                    );
                    m.pipe(
                        vec3(0.09 * side, 0.59, 0.188),
                        vec3(0.062 * side, 0.385, 0.201),
                        0.009,
                        TAPE,
                    );
                }
                m.block(vec3(0.17, 0.47, 0.181), vec3(0.083, 0.038, 0.013), OCHRE);
            }
            Part::Head => {
                m.pad(Vec3::ZERO, vec3(0.375, 0.33, 0.344), 0.106, fabric);
                m.pad(
                    vec3(0., -0.036, 0.090),
                    vec3(0.266, 0.26, 0.245),
                    0.068,
                    Color::srgb_u8(170, 126, 97),
                );
                m.pad(
                    vec3(0., 0.118, 0.059),
                    vec3(0.326, 0.147, 0.34),
                    0.086,
                    CLAY,
                );
                m.pad(
                    vec3(0., 0.066, 0.065),
                    vec3(0.352, 0.073, 0.374),
                    0.086,
                    ink,
                );
                m.pad(
                    vec3(0., -0.049, 0.213),
                    vec3(0.062, 0.073, 0.055),
                    0.02,
                    OAK,
                );
                m.pad(
                    vec3(0., -0.146, 0.087),
                    vec3(0.34, 0.102, 0.29),
                    0.048,
                    TRIM,
                );
            }
        }
        commands.spawn((
            ChildOf(parent),
            part,
            m.finish(meshes),
            MeshMaterial3d(finish.clone()),
            NotShadowCaster,
            Transform::default(),
            Visibility::Hidden,
        ));
    }
}

pub(super) fn tick(
    mut visit: ResMut<StreetVisit>,
    mode: Res<Mode>,
    time: Res<Time>,
    mut hub: ResMut<ClinicState>,
    mut work: ResMut<Workspace>,
    mut clinic: ResMut<Clinic>,
    mut view: ResMut<LocalView>,
    mut hand: ResMut<CarryState>,
    mut actor: Query<(&Part, &mut Transform, &mut Visibility)>,
) {
    let request = view.take_sale_request();
    let career = work.career(&clinic.game);
    visit.start_shift((mode.generation, career.seed, career.day));
    let active = mode.playing() && !hub.day_complete() && work.test_cash.is_none();
    if active && view.workday_active() {
        let before = visit.phase;
        visit.advance(time.delta_secs(), || {
            request && hub.street_sale(&mut work, &mut clinic.game, &mut hand)
        });
        if before == Phase::Arriving && visit.phase == Phase::Leaning && view.show_body() {
            hub.report("Someone is waiting outside.");
        }
    }
    let visible = active && visit.phase != Phase::Away;
    if !visible {
        for (_, _, mut v) in &mut actor {
            v.set_if_neq(Visibility::Hidden);
        }
        return;
    }
    let (position, yaw, walk) = visit.pose();
    let face = Quat::from_rotation_y(yaw);
    let t = visit.elapsed;
    let stride = (t * 8.).sin() * walk;
    let bounce = 0.024 * stride.abs() + 0.005 * (t * 2.7).sin();
    let hips = position + Vec3::Y * (0.87 + bounce);
    let slouch = 1. - walk;
    let coat = Quat::from_rotation_x(0.045 * walk - 0.17 * slouch);
    for (part, mut pose, mut v) in &mut actor {
        v.set_if_neq(Visibility::Inherited);
        let (p, r) = match *part {
            Part::Leg(side) => (
                vec3(0.128 * side, -bounce + 0.061 * (side * stride).max(0.), 0.),
                Quat::from_rotation_x(stride * side * 0.399),
            ),
            Part::Coat => (Vec3::ZERO, coat),
            Part::Head => (
                coat * vec3(0., 0.763, 0.092),
                Quat::from_euler(
                    EulerRot::YXZ,
                    slouch * 0.36 * (t * 1.65).sin(),
                    0.215 + stride * 0.05,
                    0.,
                ),
            ),
        };
        pose.set_if_neq(Transform::from_translation(hips + face * p).with_rotation(face * r));
    }
}

#[derive(Component)]
pub(super) struct Remark;

pub(super) fn hud(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        ChildOf(parent),
        Remark,
        bevy::ui::FocusPolicy::Pass,
        Text::new(String::with_capacity(60)),
        TextColor(Color::srgb_u8(232, 230, 220)),
        TextFont::from_font_size(FontSize::Px(16.)),
        BackgroundColor(CHARCOAL),
        GlobalZIndex(22),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(12.), px(7.)),
            ..default()
        },
    ));
}

pub(super) fn remark(
    visit: Res<StreetVisit>,
    view: Res<LocalView>,
    window: Single<&Window>,
    camera: Single<(&Transform, &Projection), With<Camera3d>>,
    mut bubble: Single<(&mut Node, &mut Text, &ComputedNode), With<Remark>>,
) {
    let (node, label, size) = &mut *bubble;
    let (pose, lens) = *camera;
    let show = || {
        let text = visit.say()?;
        let Projection::Perspective(lens) = lens else {
            return None;
        };
        if !view.show_body() || pose.translation.z < 9.36 {
            return None;
        }
        let local = pose.rotation.inverse() * (visit.pose().0 + 1.995 * Vec3::Y - pose.translation);
        if local.z >= -0.05 {
            return None;
        }
        let half = window.size() * (0.5 / super::ui::scale(window.size()));
        let scale = half.y / ((-local.z) * (lens.fov * 0.5).tan());
        let center = half + scale * vec2(local.x, -local.y);
        if center.x < 0. || center.x > 2. * half.x || center.y > half.y * 2. {
            return None;
        }
        Some((text, center, half))
    };
    if let Some((line, p, half)) = show() {
        if label.0 != line {
            label.0.clear();
            label.0.push_str(line);
        }
        let w = size.size().x * size.inverse_scale_factor();
        node.display = Display::Flex;
        node.left = px((p.x - w * 0.5).clamp(0., (half.x * 2. - w).max(0.)));
        node.top = px((p.y - 36.).max(8.));
    } else if node.display != Display::None {
        node.display = Display::None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shift_and_timeout_obey_one_visitor_and_no_replays() {
        let mut v = StreetVisit::default();
        for day in 1..16 {
            v.start_shift((0, 35, day));
            assert!((100.0..=140.).contains(&v.interval));
            v.advance(v.interval, || unreachable!());
            assert_eq!(v.phase, Phase::Arriving);
            v.advance(WALK, || unreachable!());
            assert_eq!(v.phase, Phase::Leaning);
            v.advance(49.9, || false);
            assert!(v.say().is_none());
            let paid = day % 2 == 0;
            v.advance(0.11, || paid);
            assert_eq!(v.phase, Phase::Leaving);
            assert_eq!(v.say().unwrap().contains("Pleasure"), paid);
            v.advance(WALK, || unreachable!());
            assert_eq!(v.phase, Phase::Away);
            assert!(v.interval > 0.);
        }
    }

    #[test]
    fn visitor_distinguishes_exterior_from_wall_and_avoids_entrance() {
        let mut v = StreetVisit::default();
        let outside = Ray3d::new(WALL + Vec3::Y + Vec3::Z, Dir3::NEG_Z);
        assert!(!v.targeted(outside));
        v.phase = Phase::Leaning;
        assert!(v.targeted(outside));
        assert!(!v.targeted(Ray3d::new(WALL + Vec3::Y - Vec3::Z, Dir3::Z)));
        assert!(!v.targeted(Ray3d::new(WALL + Vec3::Y + Vec3::Z * 4., Dir3::NEG_Z)));
        for i in 0..=100 {
            let p = route(i as f32 / 100.);
            assert!(p.x < -3.95 && (p.x < -9.75 || p.z > 9.6));
        }
    }
}
