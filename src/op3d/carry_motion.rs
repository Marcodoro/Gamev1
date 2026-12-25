//! Local, bounded motion layered on the current walker pose. No world-space
//! follower, input polling or ownership here. One solve feeds both palms.
use super::{CarryProfile, GripStyle, PlayerMovementState};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

pub(super) fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

pub(super) fn nearest(from: Quat, to: Quat) -> Quat {
    if from.dot(to) < 0. { -to } else { to }
}

pub(super) fn mix(a: Transform, b: Transform, t: f32) -> Transform {
    Transform::from_translation(a.translation.lerp(b.translation, t)).with_rotation(
        a.rotation
            .slerp(nearest(a.rotation, b.rotation), t)
            .normalize(),
    )
}

// The box, hinge roots and both hand contacts share this swept pose.
pub(super) fn working_pose(
    mut pose: Transform,
    frame: GripFrame,
    open: f32,
    recoil: f32,
    cradle: bool,
) -> Transform {
    let kick = (recoil / 0.08).clamp(0., 1.).powi(2);
    // Lift both rows clear of the HUD at level gaze. Looking down, move
    // the load beside the sightline so loose items stay visible at the dot.
    let down = (-frame.pitch).max(0.);
    let floor = smooth((down - 0.44) / 0.42);
    let work = if cradle { 1. } else { open };
    let lift = 0.034 - 0.103 * smooth(down / 0.43);
    pose.translation += frame.root.rotation
        * (vec3(
            0.36 * floor,
            lift,
            -0.02 + 0.245 * smooth((down - 0.18) / 0.72),
        ) * work
            + Vec3::Y * 0.006 * kick);
    pose.rotation *=
        Quat::from_rotation_x(12_f32.to_radians() * open + 1.5_f32.to_radians() * kick);
    pose
}

pub(super) fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Default)]
struct CarryProceduralMotion {
    look: Option<Vec2>,
    spring: Vec3,
    speed: Vec3,
    breathing: f32,
    airborne: bool,
    landing: f32,
}

#[derive(Default, Resource)]
pub(in crate::op3d) struct CarryVisuals {
    pub(in crate::op3d) hands: Option<[Transform; 2]>,
    pub(in crate::op3d) weight: f32,
    motion: CarryProceduralMotion,
    last_frame: Option<Transform>,
    return_time: f32,
    release_weight: f32,
}

#[derive(Clone, Copy)]
pub(super) struct GripFrame {
    pub root: Transform,
    pub forward: Vec3,
    pub velocity: Vec3,
    pitch: f32,
}

impl CarryVisuals {
    pub(super) fn sample(
        &mut self,
        aim: Transform,
        state: &PlayerMovementState,
        dt: f32,
    ) -> GripFrame {
        let forward = *aim.forward();
        let yaw = (-forward.x).atan2(-forward.z);
        let pitch = forward.y.clamp(-1., 1.).asin();
        let root =
            Transform::from_translation(aim.translation).with_rotation(Quat::from_rotation_y(yaw));
        let m = &mut self.motion;
        let look = vec2(yaw, pitch);
        let old = m.look.replace(look).unwrap_or(look);
        let rate = vec2(wrap(yaw - old.x), pitch - old.y) / dt.max(0.001);
        let strafe = (root.rotation.inverse() * state.velocity).x;
        let target = vec3(rate.x / 7., -rate.y / 5., -strafe / 5.).clamp_length_max(1.);
        // Exact critically damped response for a constant target over dt.
        let omega = 34.;
        let error = m.spring - target;
        let v = m.speed + omega * error;
        let decay = (-omega * dt).exp();
        m.spring = target + (error + v * dt) * decay;
        m.speed = (m.speed - omega * v * dt) * decay;
        m.breathing = (m.breathing + 2.65 * dt).rem_euclid(TAU);
        if state.grounded && m.airborne {
            m.landing = 0.18;
        }
        m.airborne = !state.grounded;
        m.landing = (m.landing - dt).max(0.);
        GripFrame {
            root,
            forward,
            velocity: state.velocity,
            pitch,
        }
    }

    pub(super) fn rest(
        &self,
        frame: GripFrame,
        state: &PlayerMovementState,
        p: CarryProfile,
    ) -> Transform {
        let m = &self.motion;
        let inertia = m.spring * p.sway_scale;
        let gait = state.pace * (1. - state.airborne);
        let t = 1. - m.landing / 0.18;
        // A short compression and longer return, exactly zero at both ends.
        let dip = (6.75 * t * (1. - t).powi(2) * p.mass_feel).min(1.05);
        let sway = vec3(
            0.028 * inertia.x + 0.019 * inertia.z + 0.009 * gait * state.stride.sin(),
            0.021 * inertia.y
                + 0.009 * gait * (2. * state.stride).sin()
                + 0.0025 * m.breathing.sin(),
            0.,
        )
        .clamp_length_max(0.035);
        let mut offset = p.hold_local_offset + sway;
        offset.y += frame.pitch.sin() * 0.32 - 0.042 * dip;
        let angles = vec3(
            0.055 * inertia.y - 0.06 * dip,
            0.045 * inertia.x,
            0.048 * inertia.x - 0.055 * inertia.z,
        )
        .clamp_length_max(0.080);
        frame.root
            * Transform::from_translation(offset).with_rotation(Quat::from_scaled_axis(angles))
    }

    pub(super) fn lock(&mut self, root: Transform, pose: Transform, p: CarryProfile, weight: f32) {
        self.hands = Some(match p.grip_style {
            GripStyle::TwoHandedCrate | GripStyle::HandCradle => {
                [pose * p.left_hand_local, pose * p.right_hand_local]
            }
        });
        self.weight = weight;
        self.last_frame = Some(root);
        self.return_time = 0.;
        self.release_weight = weight;
    }

    pub(super) fn relax(&mut self, root: Transform, dt: f32) {
        let (Some(hands), Some(old)) = (self.hands, self.last_frame) else {
            return;
        };
        self.return_time += dt;
        self.weight = self.release_weight * (1. - smooth(self.return_time / 0.115));
        if self.weight <= 0. {
            self.hands = None;
            self.last_frame = None;
        } else {
            // Recover in shoulder space, even if the player turns on release.
            self.hands = Some(hands.map(|hand| {
                root * Transform::from_translation(
                    old.rotation.inverse() * (hand.translation - old.translation),
                )
                .with_rotation(old.rotation.inverse() * hand.rotation)
            }));
            self.last_frame = Some(root);
        }
    }
}
