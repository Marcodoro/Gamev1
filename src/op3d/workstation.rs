//! Office chair pose and desk lens. The clinic owns input capture and the one world camera.
use super::movement::TUNE;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub(super) const CHAIR: Vec3 = Vec3::new(5.48, 0., 5.28);
pub(super) const SEAT: Vec3 = Vec3::new(5.66, 0., 5.28);
pub(super) const MONITOR: Vec3 = Vec3::new(6.527, 1.056, 4.357);
pub(super) const BLOTTER: Vec3 = Vec3::new(6.58, 0.82, 5.32);
pub(super) const PRINTER: Vec3 = Vec3::new(6.08, 0.90, 6.27);

#[derive(Component, Clone, Copy)]
pub(super) enum ChairPart {
    Base,
    Seat,
}

const SIT_SECONDS: f32 = 0.22;
const FOCUS_SECONDS: f32 = 0.16;
const LIMIT: f32 = 65_f32.to_radians();
const LEAN: f32 = 1.6_f32.to_radians();
const SPRING_RATE: f32 = 32.;

// Facing east (+X), the doctor's left is north (-Z). Lean over the writing pad,
// then shift the shoulder back to bring the printer and its outbox into view.
const VIEWS: [(Vec3, Vec3, f32); 3] = [
    (MONITOR, Vec3::new(0.13, 1.10, -0.12), 39.),
    (BLOTTER, Vec3::new(0.26, 1.15, 0.01), 43.),
    (PRINTER, Vec3::new(-0.06, 1.10, 0.15), 44.),
];

fn bearing(v: Vec3) -> f32 {
    (-v.z).atan2(v.x)
}

fn angle(i: usize) -> f32 {
    let (target, eye, _) = VIEWS[i];
    bearing(target - (SEAT + eye))
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn shortest(a: Quat, b: Quat, t: f32) -> Quat {
    a.slerp(if a.dot(b) < 0. { -b } else { b }, t)
}

#[derive(Default, Clone, Copy)]
enum SeatedState {
    #[default]
    Standing,
    Entering {
        t: f32,
    },
    Seated,
    Exiting {
        t: f32,
        start: f32,
        pose: Transform,
        fov: f32,
    },
}

#[derive(Clone, Copy)]
struct FocusStep {
    to: usize,
    yaw: f32,
    trim: f32,
    t: f32,
}

#[derive(Default, Clone, Copy)]
pub(super) struct DeskRig {
    phase: SeatedState,
    from: Transform,
    fov: f32,
    destination: Option<(Transform, f32)>,
    yaw: f32,
    target: f32,
    speed: f32,
    trim: f32,
    lean: f32,
    snap: Option<FocusStep>,
}

impl DeskRig {
    pub fn active(&self) -> bool {
        !matches!(self.phase, SeatedState::Standing)
    }

    pub fn enter(&mut self, from: Transform, fov: f32) {
        *self = Self {
            phase: SeatedState::Entering { t: 0. },
            from,
            fov,
            yaw: angle(0),
            target: angle(0),
            ..default()
        };
    }

    pub fn return_to(&mut self, pose: Transform, fov: f32) {
        self.destination = Some((pose, fov));
    }

    pub fn exit(&mut self) {
        // Reverse a partial sit without jumping to the tucked pose.
        let t = match self.phase {
            SeatedState::Entering { t } => t,
            SeatedState::Seated => 1.,
            _ => return,
        };
        let (pose, fov) = self.present();
        self.phase = SeatedState::Exiting {
            t,
            start: t,
            pose,
            fov,
        };
    }

    pub fn tuck(&self) -> f32 {
        match self.phase {
            SeatedState::Entering { t } | SeatedState::Exiting { t, .. } => ease(t),
            SeatedState::Seated => 1.,
            SeatedState::Standing => 0.,
        }
    }

    pub fn swivel(&self) -> Quat {
        let t = self.tuck();
        Quat::from_rotation_y(self.yaw * t) * Quat::from_rotation_x(-self.lean * t)
    }

    pub fn focus(&self) -> usize {
        if let Some(step) = self.snap {
            return step.to;
        }
        let (left, weight) = self.zone();
        left + usize::from(weight >= 0.5)
    }

    // One angular coordinate drives the mechanical swivel and the continuous
    // lens blend. Crossing a zone boundary by hand never snaps the view.
    fn zone(&self) -> (usize, f32) {
        let i = usize::from(self.yaw < angle(1));
        (i, ease((self.yaw - angle(i)) / (angle(i + 1) - angle(i))))
    }

    fn pan(&mut self, dt: f32, delta: Vec2, keys: &ButtonInput<KeyCode>) {
        let old = self.yaw;
        let axis = i32::from(keys.pressed(KeyCode::KeyA)) - i32::from(keys.pressed(KeyCode::KeyD));
        let select = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
            .iter()
            .position(|key| keys.just_pressed(*key))
            .or_else(|| {
                let n = VIEWS.len();
                if keys.just_pressed(KeyCode::KeyQ) {
                    Some((self.focus() + n - 1) % n)
                } else if keys.just_pressed(KeyCode::KeyE) {
                    Some((self.focus() + 1) % n)
                } else {
                    None
                }
            });
        if let Some(to) = select {
            self.snap = Some(FocusStep {
                to,
                yaw: old,
                trim: self.trim,
                t: 0.,
            });
            self.speed = 0.;
        } else if axis != 0 || delta != Vec2::ZERO {
            self.snap = None;
        }

        if let Some(step) = &mut self.snap {
            step.t += dt / FOCUS_SECONDS;
            let t = ease(step.t);
            let goal = angle(step.to);
            let yaw = shortest(
                Quat::from_rotation_y(step.yaw),
                Quat::from_rotation_y(goal),
                t,
            );
            self.yaw = bearing(yaw * Vec3::X);
            self.trim = step.trim * (1. - t);
            if step.t >= 1. {
                self.yaw = goal;
                self.snap = None;
            }
            self.target = self.yaw;
        } else {
            let turn = axis as f32 * 175_f32.to_radians() * dt - delta.x * TUNE.sensitivity;
            self.target = (self.target + turn).clamp(-LIMIT, LIMIT);
            self.trim = (self.trim - delta.y * TUNE.sensitivity).clamp(-0.35, 0.35);
            // Closed form of a critically damped torsion spring. Both angles
            // are bounded to the same 130-degree arc, so no wrap is possible.
            let x = old - self.target;
            let c = self.speed + SPRING_RATE * x;
            let decay = (-SPRING_RATE * dt).exp();
            self.yaw = (self.target + (x + c * dt) * decay).clamp(-LIMIT, LIMIT);
            self.speed = (self.speed - SPRING_RATE * c * dt) * decay;
            if self.yaw.abs() >= LIMIT {
                self.speed = 0.;
            }
        }
        let roll = ((self.yaw - old) / dt.max(0.001) * 0.008).clamp(-LEAN, LEAN);
        self.lean += (roll - self.lean) * (1. - (-24. * dt).exp());
    }

    pub fn tick(&mut self, dt: f32, delta: Vec2, keys: &ButtonInput<KeyCode>) -> (Transform, f32) {
        let dt = dt.max(0.);
        match &mut self.phase {
            SeatedState::Standing => return (self.from, self.fov),
            SeatedState::Entering { t } => {
                *t += dt / SIT_SECONDS;
                if *t >= 1. {
                    self.phase = SeatedState::Seated;
                }
            }
            SeatedState::Seated => self.pan(dt, delta, keys),
            SeatedState::Exiting { t, .. } => {
                *t -= dt / SIT_SECONDS;
                if *t <= 0. {
                    self.phase = SeatedState::Standing;
                    if let Some((pose, fov)) = self.destination.take() {
                        self.from = pose;
                        self.fov = fov;
                    }
                    return (self.from, self.fov);
                }
            }
        }
        self.present()
    }

    fn present(&self) -> (Transform, f32) {
        if let SeatedState::Exiting {
            t,
            start,
            pose,
            fov,
        } = self.phase
        {
            // No elapsed time means an exact pose handoff. Even a zero-weight
            // slerp can renormalize the captured quaternion by one ULP.
            if t == start {
                return (pose, fov);
            }
            let (to, lens) = self.destination.unwrap_or((self.from, self.fov));
            let amount = ease(1. - t / start);
            return (
                Transform::from_translation(pose.translation.lerp(to.translation, amount))
                    .with_rotation(shortest(pose.rotation, to.rotation, amount)),
                fov + (lens - fov) * amount,
            );
        }
        let (left, weight) = self.zone();
        let (a, ea, fa) = VIEWS[left];
        let (b, eb, fb) = VIEWS[left + 1];
        let pitch = |d: Vec3| d.y.atan2(d.x.hypot(d.z));
        let pa = pitch(a - (SEAT + ea));
        let pb = pitch(b - (SEAT + eb));
        let eye = SEAT + ea.lerp(eb, weight);
        let rotation = Quat::from_rotation_y(self.yaw - FRAC_PI_2)
            * Quat::from_rotation_x(pa + (pb - pa) * weight + self.trim)
            * Quat::from_rotation_z(self.lean);
        let fov = (fa + (fb - fa) * weight).to_radians();
        let t = self.tuck();
        let mut pose = self.from;
        pose.translation = self.from.translation.lerp(eye, t);
        pose.rotation = shortest(self.from.rotation, rotation, t);
        (pose, self.fov + (fov - self.fov) * t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(key: KeyCode) -> ButtonInput<KeyCode> {
        let mut keys = ButtonInput::default();
        keys.press(key);
        keys
    }

    #[test]
    fn chair_entry_reverses_and_restores_exact_standing_lens() {
        let mut rig = DeskRig::default();
        let from = Transform::from_xyz(4.6, 1.65, 5.2).looking_at(CHAIR, Vec3::Y);
        for duration in [SIT_SECONDS * 0.5, SIT_SECONDS] {
            rig.enter(from, 1.23);
            let start = rig.tick(duration, Vec2::ZERO, &press(KeyCode::KeyE));
            assert_eq!(rig.focus(), 0);
            assert_eq!(rig.tuck(), duration / SIT_SECONDS);
            assert!(rig.active());
            rig.exit();
            assert_eq!(rig.tick(0., Vec2::ZERO, &default()), start);
            assert_eq!(rig.tick(SIT_SECONDS, Vec2::ZERO, &default()), (from, 1.23));
            assert!(!rig.active());
            assert_eq!(rig.swivel(), Quat::IDENTITY);
        }
    }

    #[test]
    fn early_stand_uses_clear_exit_without_changing_entry_pose() {
        let mut rig = DeskRig::default();
        rig.enter(Transform::from_xyz(5.5, 1.05, 5.3), 1.);
        let mid = rig.tick(0.1, Vec2::ZERO, &default());
        let clear = Transform::from_xyz(4.65, 1.65, 5.28);
        rig.return_to(clear, 1.2);
        rig.exit();
        let (pose, fov) = rig.tick(0., Vec2::ZERO, &default());
        assert_eq!((pose.translation, fov), (mid.0.translation, mid.1));
        assert_eq!(rig.tick(SIT_SECONDS, Vec2::ZERO, &default()), (clear, 1.2));
    }

    #[test]
    fn exit_follows_one_arc_with_no_approach_overshoot() {
        let mut rig = DeskRig::default();
        rig.enter(Transform::from_xyz(3.12, 1.65, 5.1), TUNE.fov);
        let seated = rig.tick(SIT_SECONDS, Vec2::ZERO, &default()).0;
        let standing = Transform::from_xyz(4.52, 1.65, 5.32);
        rig.return_to(standing, TUNE.fov);
        rig.exit();
        let mid = rig.tick(SIT_SECONDS * 0.5, Vec2::ZERO, &default()).0;
        assert!(
            mid.translation
                .abs_diff_eq(seated.translation.lerp(standing.translation, 0.5), 1e-5)
        );
    }

    #[test]
    fn desk_swivel_has_physical_stops_and_shortest_arc() {
        let mut rig = DeskRig::default();
        rig.enter(default(), 1.);
        rig.tick(SIT_SECONDS, Vec2::ZERO, &default());
        for sign in [-1., 1.] {
            rig.tick(0.01, Vec2::X * sign * 5000., &default());
            for _ in 0..60 {
                rig.tick(1. / 120., Vec2::ZERO, &default());
                assert!(rig.yaw.abs() <= LIMIT && rig.lean.abs() <= LEAN);
            }
            assert!((rig.yaw + sign * LIMIT).abs() < 0.001);
        }
        let a = Quat::from_rotation_y(179_f32.to_radians());
        let b = Quat::from_rotation_y(-179_f32.to_radians());
        assert!((shortest(a, b, 0.5) * Vec3::X + Vec3::X).length() < 0.001);
    }

    #[test]
    fn desk_focal_shortcuts_cycle_and_frame_all_three_targets() {
        let mut rig = DeskRig::default();
        rig.enter(default(), 1.);
        rig.tick(SIT_SECONDS, Vec2::ZERO, &default());
        for (key, i) in [
            (KeyCode::KeyQ, 2),
            (KeyCode::KeyE, 0),
            (KeyCode::Digit2, 1),
            (KeyCode::Digit3, 2),
            (KeyCode::Digit1, 0),
        ] {
            let initial = rig.yaw;
            rig.tick(FOCUS_SECONDS * 0.5, Vec2::ZERO, &press(key));
            assert!((rig.yaw - (initial + angle(i)) * 0.5).abs() < 0.001);
            let (pose, _) = rig.tick(FOCUS_SECONDS * 0.5, Vec2::ZERO, &default());
            assert_eq!(rig.focus(), i);
            assert!(rig.yaw.abs() <= LIMIT);
            let direction = (VIEWS[i].0 - pose.translation).normalize();
            assert!(direction.dot(pose.rotation * Vec3::NEG_Z) > 0.9999);
        }
    }
}
