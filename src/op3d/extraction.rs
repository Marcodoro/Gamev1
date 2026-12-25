//! Socket-relative Rapier pocket. Local +X is the outward pull axis,
//! +Y is the lift. The table keeps ownership of the carried instrument.
use super::{
    cases::CaseAnatomySpec,
    procedure::{Contact, Object, Shape},
};
use bevy::math::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use bevy_rapier3d::rapier::prelude::*;

const DT: f32 = 1. / 120.;
const GRIP_STIFFNESS: f32 = 240.;
const GRIP_DAMPING: f32 = 3.8;
const MAX_FORCE: f32 = 7.;
const TIP_SPEED: f32 = 0.46;
const JAW_RADIUS: f32 = 0.002;
const RIM_HEIGHT: f32 = 0.009;
const WALL_SPEED: f32 = 0.25;

// SCALABILITY: register each new prop's grasp allowance, kilograms, spring
// in N/m, release heights and snag sensitivity beside its mesh in PROPS.
// The same joint works for a bullet, glass shard or shrapnel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ExtractionSpec {
    pub mass: f32,
    pub grasp: f32,
    pub resistance: f32,
    pub unseat: f32,
    pub clear: f32,
    pub snag_speed: f32,
}
impl ExtractionSpec {
    pub const fn new(mass: f32, grasp: f32, resistance: f32, snag_speed: f32) -> Self {
        Self {
            mass,
            grasp,
            resistance,
            unseat: 0.012,
            clear: 0.024,
            snag_speed,
        }
    }
}

struct Clamp {
    joint: ImpulseJointHandle,
    start: Vec2,
    anchor: Vec3,
}

pub(super) struct Pocket {
    world: PhysicsWorld,
    piece: RigidBodyHandle,
    tip: RigidBodyHandle,
    spec: ExtractionSpec,
    axis: Vec2,
    origin: Vec2,
    clamp: Option<Clamp>,
    time: f32,
    snagged: bool,
    free: bool,
    rim: f32,
    shape: Shape,
    scale: f32,
}

#[derive(Default)]
pub(super) struct Pull {
    pub fraction: f32,
    pub trauma: Option<f32>,
}

impl Pocket {
    pub fn new(obj: Object, second: bool, anatomy: &CaseAnatomySpec) -> Box<Self> {
        let def = obj.prop(second);
        let mut spec = def.extraction;
        spec.resistance *= 1. + obj.tightness * 0.25;
        let mut world = PhysicsWorld {
            gravity: Vec3::NEG_Y * 9.81,
            ..Default::default()
        };
        world.integration_parameters.dt = DT;
        world.integration_parameters.normalized_allowed_linear_error = 0.00005;
        world.integration_parameters.normalized_prediction_distance = 0.0004;
        let half = def.half
            * def
                .pose(
                    anatomy.anchor.profile.reveal.progressive(),
                    obj.piece_scale(second),
                )
                .scale;
        let rim = (anatomy.anchor.profile.half.y - half.z).max(0.003);
        let (piece, _) = world.insert(
            RigidBodyBuilder::dynamic()
                .ccd_enabled(true)
                .lock_rotations()
                .linear_damping(3.),
            ColliderBuilder::cuboid(half.x, half.y, half.z)
                .mass(spec.mass)
                .friction(0.18),
        );
        let (tip, _) = world.insert(
            RigidBodyBuilder::kinematic_position_based(),
            ColliderBuilder::ball(JAW_RADIUS).solver_groups(InteractionGroups::none()),
        );
        // The pocket floor and lips act on the specimen. Jaw pressure is
        // handled solely by the limited, damped impulse joint.
        world.insert_collider(
            ColliderBuilder::cuboid(0.5, 0.01, 0.5)
                .translation(vec3(0., -half.y - 0.01, 0.))
                .friction(0.08),
            None,
        );
        for side in [-1., 1.] {
            world.insert_collider(
                ColliderBuilder::cuboid(0.15, RIM_HEIGHT, 0.005)
                    .translation(vec3(0., -half.y, side * (half.z + rim + 0.005)))
                    .friction(0.25),
                None,
            );
        }
        let axis = obj.direction(second);
        let origin = obj.origin(second) + Vec2::from_angle(-obj.angle).rotate(def.seat.xz());
        let mut p = Box::new(Self {
            world,
            piece,
            tip,
            spec,
            axis,
            origin,
            clamp: None,
            time: 0.,
            snagged: false,
            free: false,
            rim,
            shape: obj.piece_shape(second),
            scale: obj.piece_scale(second),
        });
        // Reserve joint and solver storage at admission.
        p.latch(Vec2::ZERO);
        p.world.step();
        p.release();
        p.world.bodies[p.piece].set_translation(Vec3::ZERO, true);
        p.world.bodies[p.piece].set_linvel(Vec3::ZERO, true);
        p
    }

    fn from_local(&self, p: Vec3) -> Vec3 {
        let at = self.axis.rotate(p.xz());
        vec3(at.x, p.y, at.y)
    }
    pub fn displacement(&self) -> Vec3 {
        self.from_local(self.world.bodies[self.piece].translation())
    }
    pub fn held(&self) -> bool {
        self.clamp.is_some()
    }
    pub fn grip_point(&self) -> Option<Vec3> {
        self.clamp.as_ref()?;
        Some(self.from_local(self.world.bodies[self.tip].translation()))
    }

    fn latch(&mut self, point: Vec2) {
        let position = self.world.bodies[self.piece].translation();
        let delta = point - position.xz();
        let anchor = vec3(point.x, position.y, point.y);
        self.world.bodies[self.tip].set_translation(anchor, true);
        let mut joint = GenericJointBuilder::new(JointAxesMask::empty())
            .contacts_enabled(false)
            .local_anchor2(vec3(delta.x, 0., delta.y));
        for axis in [JointAxis::LinX, JointAxis::LinY, JointAxis::LinZ] {
            joint = joint
                .motor_model(axis, MotorModel::ForceBased)
                .motor_position(axis, 0., GRIP_STIFFNESS, GRIP_DAMPING)
                .motor_max_force(axis, MAX_FORCE);
        }
        let joint = self.world.insert_impulse_joint(self.tip, self.piece, joint);
        self.clamp = Some(Clamp {
            joint,
            start: point,
            anchor,
        });
        self.snagged = false;
    }

    pub fn release(&mut self) {
        if let Some(grip) = self.clamp.take() {
            self.world.remove_impulse_joint(grip.joint);
        }
    }

    pub fn advance(&mut self, dt: f32, hand: Option<Contact>, a: &CaseAnatomySpec) -> Pull {
        let pos = self.world.bodies[self.piece].translation();
        let mut event = Pull::default();
        let mut goal = Vec3::ZERO;
        if let Some(held) = hand.filter(|h| h.pinch) {
            let at = vec2(self.axis.x, -self.axis.y).rotate(held.point - self.origin);
            if !self.held()
                && self
                    .shape
                    .def()
                    .hit(at - pos.xz(), self.scale, self.spec.grasp)
            {
                self.latch(at);
            }
            if let Some(clamp) = &self.clamp {
                let delta = at - clamp.start;
                // The two-dimensional drag raises the wrist as it moves out of
                // the pocket. Only the kinematic hand receives this target.
                let outward = delta.x.max(0.);
                let up = (-delta.y).max(0.);
                goal =
                    clamp.anchor + vec3(delta.x * 0.68, outward * 0.65 + up * 0.78, delta.y * 0.52);
                let lateral = goal.z - clamp.anchor.z;
                let local = a.anchor.plane(held.point);
                let vessel = held.speed > self.spec.snag_speed
                    && a.hazards.iter().any(|h| {
                        let d = local - h.center.xz();
                        vec2((d.x.abs() - h.half_length).max(0.), d.y).length()
                            <= h.radius + JAW_RADIUS
                    });
                let wall =
                    held.speed > WALL_SPEED && lateral.abs() > self.rim && pos.y < RIM_HEIGHT;
                if !self.snagged && (vessel || wall) {
                    self.snagged = true;
                    event.trauma = Some(lateral);
                }
            }
        } else {
            self.release();
        }
        self.time += dt.clamp(0., 0.1);
        while self.time >= DT {
            self.time -= DT;
            if self.held() {
                let tip = &mut self.world.bodies[self.tip];
                let p = tip.translation();
                tip.set_next_kinematic_translation(p + (goal - p).clamp_length_max(TIP_SPEED * DT));
            }
            let piece = &mut self.world.bodies[self.piece];
            let p = piece.translation();
            if self.free && p.y < self.spec.unseat * 0.5 {
                self.free = false;
            }
            if p.y >= self.spec.unseat {
                self.free = true;
            }
            // Elastic shear and viscous drag cease once the plug unseats.
            // A released piece falls under gravity and is centred by tissue.
            if !self.free || self.clamp.is_none() {
                let k = self.spec.resistance;
                let damping = 1.6 * (self.spec.mass * k).sqrt();
                let mut force = -k * p - damping * piece.linvel();
                if self.free {
                    force.y = 0.;
                }
                piece.apply_impulse(force.clamp_length_max(MAX_FORCE) * DT, true);
            }
            self.world.step();
            if self.held() && self.world.bodies[self.piece].translation().y >= self.spec.clear {
                self.release();
                event.fraction = 1.;
                return event;
            }
        }
        event.fraction =
            (self.world.bodies[self.piece].translation().y / self.spec.clear).clamp(0., 0.99);
        event
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::op3d::{
        cases::{Case, REGISTRY},
        tools::ToolId,
    };

    #[test]
    fn only_a_pinched_nearby_tip_joins_the_ccd_body_and_early_release_reseats_it() {
        let def = REGISTRY
            .iter()
            .find(|d| !d.site().profile.hazards.is_empty())
            .unwrap();
        let case = Case::from_def(15, def, def.site().regions[0]);
        let a = &case.plan.spec.anatomy;
        for shape in [Shape::Pin, Shape::Ring, Shape::Shard, Shape::Bolt] {
            let obj = Object {
                shape,
                ..case.plan.object
            };
            let mut p = Pocket::new(obj, false, a);
            assert!(
                p.world.bodies[p.piece].is_dynamic() && p.world.bodies[p.piece].is_ccd_enabled()
            );
            let contact = |x, pinch| {
                Some(Contact {
                    id: ToolId::Forceps,
                    point: obj.offset + obj.direction(false) * x,
                    speed: 0.11,
                    pinch,
                })
            };
            p.advance(DT, contact(0., false), a);
            p.advance(DT, contact(0.08, true), a);
            assert!(p.world.impulse_joints.is_empty());
            p.advance(DT, contact(0., true), a);
            assert!(p.held());
            assert_eq!(p.world.impulse_joints.len(), 1);
            for _ in 0..16 {
                p.advance(DT, contact(0.022, true), a);
            }
            let lifted = p.displacement().y;
            assert!(
                lifted > 0.004 && lifted < p.spec.clear,
                "{shape:?} {lifted}"
            );
            p.advance(DT, contact(0.022, false), a);
            assert!(p.world.impulse_joints.is_empty());
            for _ in 0..90 {
                assert!(p.advance(DT, None, a).fraction < 1.);
            }
            assert!(
                p.displacement().length() < 0.002,
                "{shape:?} {:?}",
                p.displacement()
            );
            p.advance(DT, contact(0., true), a);
            let mut cleared = false;
            for _ in 0..70 {
                if p.advance(DT, contact(0.069, true), a).fraction == 1. {
                    cleared = true;
                    break;
                }
            }
            assert!(cleared && !p.held(), "{shape:?}");
        }
    }
}
