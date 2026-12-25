//! Walking simulation uses Rapier's borrowed-shape KCC. No instrument queries
//! or scene transforms are inputs to this module.
use super::clinic_world::{ClinicSpace, WALKER};
use bevy::prelude::*;
use bevy_rapier3d::{
    prelude::{Collider, KinematicCharacterController, KinematicCharacterControllerOutput},
    rapier::{control, parry::query::ShapeCastOptions, prelude::QueryFilter},
};

pub(super) struct MovementTuning {
    pub radius: f32,
    pub standing: f32,
    pub crouched: f32,
    pub gap: f32,
    pub eye: f32,
    pub low_eye: f32,
    pub eye_rate: f32,
    pub walk: f32,
    pub sprint: f32,
    pub waddle: f32,
    pub accel: f32,
    pub brake: f32,
    pub gravity: f32,
    pub hop: f32,
    pub coyote: f32,
    pub buffer: f32,
    pub fov: f32,
    pub boost: f32,
    pub bank: f32,
    pub lens_rate: f32,
    pub stride_per_m: f32,
    pub bob: Vec2,
    pub spring: f32,
    pub dip: f32,
    pub pitch: f32,
    pub sensitivity: f32,
    pub near: f32,
    pub ground_pressure: f32,
    pub snap: f32,
}

pub(super) const TUNE: MovementTuning = MovementTuning {
    radius: 0.35,
    standing: 1.80,
    crouched: 1.20,
    gap: 0.012,
    eye: 1.65,
    low_eye: 1.05,
    eye_rate: 17.,
    walk: 4.25,
    sprint: 6.,
    waddle: 2.1,
    accel: 18.,
    brake: 26.,
    gravity: 9.81,
    hop: 0.24,
    coyote: 0.10,
    buffer: 0.10,
    fov: 70f32.to_radians(),
    boost: 4f32.to_radians(),
    bank: 1.4f32.to_radians(),
    lens_rate: 12.,
    stride_per_m: 3.45,
    bob: Vec2::new(0.014, 0.011),
    spring: 20.,
    dip: 0.033,
    pitch: 78f32.to_radians(),
    sensitivity: 0.0024,
    near: 0.06,
    ground_pressure: 0.20,
    snap: 0.08,
};

#[derive(Default, Copy, Clone)]
pub(super) struct Drive {
    pub axis: Vec2,
    pub brisk: bool,
    pub crouch: bool,
    pub hop: bool,
}

#[derive(Default)]
pub(super) struct TurnStep {
    pub active: bool,
    pub phase: f32,
    pub weight: f32,
    pub feet: [f32; 2],
}

// SCALABILITY (Future Physics Carry & Co-Op): replicate physical pose, travel,
// stance and gait from this component. Mouse, lens and UI stay on the client.
#[derive(Component)]
pub(super) struct PlayerMovementState {
    // The walker transform owns view yaw. Feet + cargo proxy share this heading.
    pub(super) body_yaw: f32,
    pub(super) turn: TurnStep,
    pub height: f32,
    pub eye: f32,
    pub crouch: f32,
    pub stride: f32,
    pub pace: f32,
    pub airborne: f32,
    pub velocity: Vec3,
    pub grounded: bool,
    pub(super) planar: Vec2,
    pub(super) fall: f32,
    pub(super) grace: f32,
    pub(super) buffer: f32,
}
impl Default for PlayerMovementState {
    fn default() -> Self {
        Self {
            body_yaw: 0.,
            turn: default(),
            height: TUNE.standing,
            eye: TUNE.eye,
            crouch: 0.,
            stride: 0.,
            pace: 0.,
            airborne: 0.,
            velocity: Vec3::ZERO,
            grounded: false,
            planar: Vec2::ZERO,
            fall: 0.,
            grace: 0.,
            buffer: 0.,
        }
    }
}

fn response(rate: f32, dt: f32) -> f32 {
    -(-rate * dt).exp_m1()
}

impl PlayerMovementState {
    pub(super) fn radians_per_metre(&self) -> f32 {
        TUNE.stride_per_m * (1. + 0.34 * self.crouch)
    }

    fn advance_stride(&mut self, travel: f32) {
        if self.pace > 0. {
            self.stride =
                (self.stride + travel * self.radians_per_metre()).rem_euclid(std::f32::consts::TAU);
        }
    }

    pub fn pause(&mut self) {
        self.turn = default();
        self.planar = Vec2::ZERO;
        self.velocity = Vec3::ZERO;
        self.pace = 0.;
        self.buffer = 0.;
    }
    fn speed(&self, brisk: bool) -> f32 {
        if self.height < TUNE.standing {
            TUNE.waddle
        } else if brisk {
            TUNE.sprint
        } else {
            TUNE.walk
        }
    }
    // Analytic displacement as well as end velocity. Using the end velocity
    // for the whole interval would move farther at low frame rates.
    fn horizontal(&mut self, wish: Vec2, dt: f32) -> Vec2 {
        let rate = if wish == Vec2::ZERO {
            TUNE.brake
        } else {
            TUNE.accel
        };
        let change = (wish - self.planar) * response(rate, dt);
        self.planar += change;
        if self.planar.length_squared() < 1e-6 {
            self.planar = Vec2::ZERO;
        }
        wish * dt - change / rate
    }
    fn launch(&mut self) {
        if self.buffer <= 0. || !(self.grounded || self.grace > 0.) {
            return;
        }
        self.fall = (2. * TUNE.gravity * TUNE.hop).sqrt();
        self.buffer = 0.;
        self.grace = 0.;
        self.grounded = false;
    }
}

pub(super) fn capsule(height: f32) -> Collider {
    Collider::capsule_y(height * 0.5 - TUNE.radius, TUNE.radius)
}

// The two shared shapes are allocated once. Swapping the ECS and physics
// handles on an edge keeps the collision representation in lockstep.
pub(super) struct Stances {
    pub(super) standing: Collider,
    crouched: Collider,
}
impl Default for Stances {
    fn default() -> Self {
        Self {
            standing: capsule(TUNE.standing),
            crouched: capsule(TUNE.crouched),
        }
    }
}

pub(super) struct Motor<'a> {
    pub space: &'a mut ClinicSpace,
    pub shapes: &'a Stances,
    pub shape: &'a mut Collider,
    pub kcc: &'a KinematicCharacterController,
    pub out: &'a mut KinematicCharacterControllerOutput,
}
fn filter() -> QueryFilter<'static> {
    QueryFilter::only_fixed().groups(WALKER)
}
impl Motor<'_> {
    fn stance(&mut self, state: &mut PlayerMovementState, low: bool) {
        let (h, next) = if low {
            (TUNE.crouched, &self.shapes.crouched)
        } else {
            (TUNE.standing, &self.shapes.standing)
        };
        let rise = h - state.height;
        if rise == 0. {
            return;
        }
        let id = self.space.player;
        let world = &mut self.space.world;
        let body = &world.bodies[id];
        // Sweeping the current capsule through the entire added height covers
        // both shoulders. A ray through the centre would miss the shelf lip.
        if rise > 0.
            && world
                .query_pipeline_with_filter(filter())
                .cast_shape(
                    body.position(),
                    Vec3::Y,
                    &*self.shape.raw,
                    ShapeCastOptions::with_max_time_of_impact(rise + TUNE.gap),
                )
                .is_some()
        {
            return;
        }
        let center = body.translation() + Vec3::Y * (0.5 * rise);
        self.shape.clone_from(next);
        world.colliders[self.space.capsule].set_shape(next.raw.clone());
        world.bodies[id].set_translation(center, true);
        world.bodies[id].set_next_kinematic_translation(center);
        world.step();
        state.height = h;
    }
    // Update owns input edges. Substep long frames so the 100 ms buffer is
    // evaluated at contact, and integrate each ballistic arc in seconds.
    pub fn advance(
        &mut self,
        state: &mut PlayerMovementState,
        input: Drive,
        yaw: Quat,
        dt: f32,
    ) -> f32 {
        if input.hop {
            state.buffer = TUNE.buffer;
        }
        if dt <= 0. {
            return 0.;
        }
        self.stance(state, input.crouch);
        let mut time = dt.min(0.1);
        let total = time;
        let direction = (yaw * vec3(input.axis.x, 0., input.axis.y))
            .xz()
            .normalize_or_zero();
        let wish = direction * state.speed(input.brisk);
        let mut impact = 0f32;
        let mut actual = Vec3::ZERO;
        let mut desired = Vec3::ZERO;
        while time > 1e-6 {
            let step = time.min(1. / 60.);
            time -= step;
            let flat = state.horizontal(wish, step);
            let was_grounded = state.grounded;
            state.launch();
            state.grace = (state.grace - step).max(0.);
            state.buffer = (state.buffer - step).max(0.);
            // Even while braking, issue a real downward sweep. With no Y
            // input, the last few micrometres of travel enter Rapier 0.36's
            // idle depenetration path. A capsule/half-space contact there
            // can incorrectly eject the walker by a quarter of its height.
            let floor_height = state.height * 0.5 + TUNE.gap;
            let vertical = if state.grounded {
                -TUNE.ground_pressure * step
            } else {
                let dy = (state.fall - 0.5 * TUNE.gravity * step) * step;
                state.fall = (state.fall - TUNE.gravity * step).max(-12.);
                dy
            };
            let d = vec3(flat.x, vertical, flat.y);
            let w = &mut self.space.world;
            let id = self.space.player;
            let k = self.kcc;
            let solver = control::KinematicCharacterController {
                up: k.up,
                offset: k.offset,
                slide: k.slide,
                autostep: k.autostep,
                max_slope_climb_angle: k.max_slope_climb_angle,
                min_slope_slide_angle: k.min_slope_slide_angle,
                snap_to_ground: if state.grounded {
                    k.snap_to_ground
                } else {
                    None
                },
                normal_nudge_factor: k.normal_nudge_factor,
            };
            let body = &w.bodies[id];
            let motion = solver.move_shape(
                step,
                &w.query_pipeline_with_filter(filter()),
                &*self.shape.raw,
                body.position(),
                d,
                |_| {},
            );
            let mut delta = motion.translation;
            // A short first tick, a remainder or the hop apex can still be
            // below Rapier's cast epsilon. No elevator or step in this world
            // can supply upward travel beyond the requested ballistic arc.
            if delta.y > vertical.max(0.) + 0.0002 {
                delta.y = 0.;
            }
            // All walkable thresholds share a single plane. Reject upward
            // contact nudges here only. A real hop clears grounded at launch.
            if state.grounded && (body.translation().y - floor_height).abs() < 0.0002 {
                delta.y = floor_height - body.translation().y;
            }
            let next = body.translation() + delta;
            w.bodies[id].set_next_kinematic_translation(next);
            w.integration_parameters.dt = step;
            w.step();
            desired += d;
            actual += delta;
            // Rapier predicts floor contact up to 5 cm early. Consume a
            // buffered press only once the downward sweep physically lands.
            state.grounded = vertical <= 0.
                && ((next.y - floor_height).abs() < 0.0002
                    || (motion.grounded && delta.y > vertical + 1e-5));
            if state.grounded {
                if !was_grounded {
                    impact = impact.max(-state.fall);
                }
                state.grace = TUNE.coyote;
                state.fall = 0.;
                state.launch();
            } else if vertical > 0. && delta.y + 0.0005 < vertical {
                state.fall = 0.;
            }
        }
        self.out.grounded = state.grounded;
        self.out.desired_translation = desired;
        self.out.effective_translation = actual;
        state.velocity = actual / total;
        let travel = actual.xz().length();
        state.pace = if state.grounded && travel > 0.00001 {
            (travel / (TUNE.walk * total)).min(TUNE.sprint / TUNE.walk)
        } else {
            0.
        };
        let target = if state.height < TUNE.standing { 1. } else { 0. };
        state.crouch += (target - state.crouch) * response(TUNE.eye_rate, total);
        if (state.crouch - target).abs() < 0.0001 {
            state.crouch = target;
        }
        state.eye = TUNE.eye.lerp(TUNE.low_eye, state.crouch);
        state.advance_stride(travel);
        let tuck = if state.grounded { 0. } else { 1. };
        state.airborne += (tuck - state.airborne) * response(TUNE.eye_rate, total);
        if state.airborne < 0.0001 {
            state.airborne = 0.;
        }
        impact
    }
}

#[cfg(test)]
#[test]
fn stride_tracks_measured_distance_at_any_frame_rate_and_stops_when_blocked() {
    for crouch in [0., 1.] {
        let run = |hz: usize| {
            let mut state = PlayerMovementState {
                crouch,
                pace: 0.7,
                ..default()
            };
            for _ in 0..hz {
                state.advance_stride(1. / hz as f32);
            }
            assert!((state.stride - state.radians_per_metre()).abs() < 1e-5);
            let planted = state.stride;
            state.advance_stride(0.);
            state.pause();
            state.advance_stride(0.5);
            assert_eq!(state.stride, planted);
            planted
        };
        assert!((run(60) - run(120)).abs() < 1e-5);
    }
}

// Only local presentation. This is intentionally not part of replicated motion.
#[derive(Default)]
pub(super) struct CameraMotion {
    pub bob: Vec2,
    pub roll: f32,
    pub boost: f32,
    pub dip: f32,
    spring_speed: f32,
}
impl CameraMotion {
    pub fn update(
        &mut self,
        state: &PlayerMovementState,
        yaw: Quat,
        brisk: bool,
        impact: f32,
        dt: f32,
    ) {
        let speed = state.velocity.xz().length();
        let stride = state.stride;
        self.bob = vec2(stride.sin(), (2. * stride).sin()) * TUNE.bob * state.pace;
        let side = (yaw.inverse() * state.velocity).x;
        let bank = -TUNE.bank * (side / TUNE.walk).clamp(-1., 1.);
        let boost = if brisk && state.height == TUNE.standing {
            TUNE.boost * ((speed - TUNE.walk) / (TUNE.sprint - TUNE.walk)).clamp(0., 1.)
        } else {
            0.
        };
        let a = response(TUNE.lens_rate, dt);
        self.roll += (bank - self.roll) * a;
        self.boost += (boost - self.boost) * a;
        if self.roll.abs() < 1e-5 {
            self.roll = 0.;
        }
        if self.boost.abs() < 1e-5 {
            self.boost = 0.;
        }
        // Exact critically damped spring, peak displacement at 1 / omega.
        if impact > 0.45 {
            self.spring_speed =
                -TUNE.dip * std::f32::consts::E * TUNE.spring * (impact / 2.1).min(1.);
        }
        let v = self.spring_speed + TUNE.spring * self.dip;
        let decay = (-TUNE.spring * dt).exp();
        self.dip = (self.dip + v * dt) * decay;
        self.spring_speed = (self.spring_speed - v * TUNE.spring * dt) * decay;
        if self.dip.abs() < 1e-5 && self.spring_speed.abs() < 1e-4 {
            self.dip = 0.;
            self.spring_speed = 0.;
        }
    }
}
