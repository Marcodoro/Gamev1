//! Reception-only additive motion. The existing face still owns blinking and nods.
use super::Motion;
use crate::op3d::{
    Rig, Room3d,
    clinic_waiting::WaitingRoom,
    clinic_world::SEATS,
    patients::{WaitingGesture, WaitingSpec},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
pub(super) enum Part {
    Shoulders,
    Glance,
    Wrist(f32),
    Leg(f32),
}

#[derive(Component)]
pub(in crate::op3d) struct WaitingJoint {
    seat: usize,
    part: Part,
    rest: Transform,
}

pub(super) fn joint(
    commands: &mut Commands,
    parent: Entity,
    seat: usize,
    part: Part,
    rest: Transform,
) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            Visibility::Inherited,
            rest,
            Motion,
            WaitingJoint { seat, part, rest },
        ))
        .id()
}

// A smooth rise, hold and return. The narrow release of Doze gives a little start.
fn beat(phase: f32, start: f32, peak: f32, release: f32, end: f32) -> f32 {
    let t = ((phase - start) / (peak - start))
        .min((end - phase) / (end - release))
        .clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Default, Debug, Clone, Copy)]
struct Pose {
    breath: f32,
    lean: f32,
    shift: f32,
    yaw: f32,
    pitch: f32,
    roll: f32,
    tap: f32,
    wrist: f32,
}

impl Pose {
    fn sample(spec: WaitingSpec, seat: usize, seconds: f32) -> Self {
        use WaitingGesture::*;
        let t = seconds + seat as f32 * 1.47;
        let restless = 0.50 + 0.50 * (seconds / 85.).clamp(0., 1.);
        let cycle = t / spec.glance_period;
        let phase = cycle.fract();
        let glance = if spec.gesture == DoubleTake {
            beat(phase, 0.03, 0.075, 0.21, 0.29) + beat(phase, 0.30, 0.36, 0.45, 0.53)
        } else {
            beat(phase, 0.02, 0.14, 0.30, 0.47)
        };
        // Alternate between the desk, entrance and the window, in seat-local axes.
        let direction = [0.56, -0.69, 0.24][(cycle as usize + seat) % 3];
        let fidget = restless * beat(phase, 0.46, 0.59, 0.84, 0.98);
        let tap = fidget * (0.5 - 0.5 * (TAU * spec.tap_hz * t).cos());
        let mut pose = Self {
            breath: (TAU * t * 0.233).sin() * 0.006,
            yaw: direction * glance,
            pitch: -0.11 * glance,
            tap: 0.028 * tap,
            ..default()
        };
        match spec.gesture {
            NeckStretch => {
                pose.lean = 0.109 * fidget;
                pose.roll = 0.22 * fidget;
                pose.pitch -= 0.26 * fidget;
            }
            CheckWatch => {
                pose.wrist = 0.94 * fidget;
                pose.pitch += 0.43 * fidget;
                pose.yaw += 0.23 * fidget;
                pose.tap = 0.065 * tap * tap;
            }
            KneeBounce => {
                pose.shift = 0.052 * fidget;
                pose.tap = 0.09 * tap;
            }
            DoubleTake => {
                pose.yaw *= 1.20;
                pose.pitch -= 0.08 * glance;
            }
            Fidget => {
                pose.lean = 0.05 * fidget;
                pose.shift = 0.036 * fidget * (t * 6.).sin();
                pose.wrist = 0.23 * tap;
                pose.tap = 0.06 * tap;
            }
            Doze => {
                let nod = restless
                    * (beat(phase, 0.44, 0.82, 0.88, 0.914)
                        - 0.35 * beat(phase, 0.90, 0.93, 0.94, 1.));
                pose.pitch += 0.41 * nod;
                pose.lean = 0.115 * nod;
            }
        }
        pose
    }

    fn apply(self, joint: &WaitingJoint) -> Transform {
        let mut transform = joint.rest;
        match joint.part {
            Part::Shoulders => {
                transform.translation.y += self.breath;
                transform.rotation = Quat::from_rotation_z(self.shift)
                    * Quat::from_rotation_x(self.lean - self.breath)
                    * transform.rotation;
            }
            // The mannequin lies along X with its face toward +Y before seating.
            Part::Glance => {
                transform.rotation = Quat::from_rotation_x(self.yaw)
                    * Quat::from_rotation_z(-self.pitch)
                    * Quat::from_rotation_y(self.roll);
            }
            Part::Wrist(side) => {
                if side < 0. {
                    transform.rotation *= Quat::from_rotation_y(0.65 * self.wrist)
                        * Quat::from_rotation_x(-self.wrist);
                }
            }
            Part::Leg(side) => {
                let tapping_side = if joint.seat % 2 == 0 { 1. } else { -1. };
                if side == tapping_side {
                    transform.rotation = Quat::from_rotation_x(-self.tap);
                }
            }
        }
        transform
    }
}

pub(in crate::op3d) fn animate_waiting(
    rig: Res<Rig>,
    room: Res<WaitingRoom>,
    mut joints: Query<(&WaitingJoint, &mut Transform)>,
) {
    if rig.room != Room3d::ClinicHub {
        return;
    }
    let poses: [Option<Pose>; SEATS.len()] = std::array::from_fn(|seat| {
        // Preserve reusable idle frames while speech timing stays continuous.
        let seconds = (room.seconds(seat) * 24.).floor() / 24.;
        room.profile(seat)
            .map(|p| Pose::sample(p.waiting, seat, seconds))
    });
    for (joint, mut transform) in &mut joints {
        if let Some(pose) = poses[joint.seat] {
            transform.set_if_neq(pose.apply(joint));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::op3d::patients::PATIENTS;

    #[test]
    fn seated_gestures_are_staggered_bounded_and_grow_with_wait() {
        for (i, p) in PATIENTS.iter().enumerate() {
            assert!(
                PATIENTS[..i]
                    .iter()
                    .all(|other| other.waiting.gesture != p.waiting.gesture)
            );
            for line in p.dialogue.waiting_lines {
                assert!(!line.is_empty() && line.len() <= 46 && line.is_ascii());
                assert_eq!(line, line.to_ascii_uppercase());
            }
            let sample = |t| Pose::sample(p.waiting, 0, t);
            assert_ne!(sample(0.).breath, Pose::sample(p.waiting, 1, 0.).breath);
            let peak_tap = |start: f32| {
                (0..600)
                    .map(|j| {
                        let pose = sample(start + j as f32 / 60.);
                        assert!(pose.yaw.abs() < 0.90 && pose.lean.abs() < 0.12);
                        assert!((0.0..=0.091).contains(&pose.tap));
                        pose.tap
                    })
                    .fold(0.0, f32::max)
            };
            assert!(peak_tap(90.) > peak_tap(0.));
        }
    }
}
