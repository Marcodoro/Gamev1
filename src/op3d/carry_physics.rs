//! Fixed-step cargo solver. Never advances on a KCC resize, inventory
//! rebuild or OP substep. Building extents are shared with the walk mesh.
use super::super::clinic_world::{Bounds, ClinicPropAnchor, area};
use super::{CarryableProp, HALF, ShelfSlot, doors, world};
use crate::economy::{OwnedUpgrades, UPGRADES};
use bevy::math::{Quat, Vec3, vec3};
use bevy_rapier3d::rapier::{parry::query::ShapeCastOptions, prelude::*};

pub(super) const DT: f32 = 1. / 90.;
pub(super) const BOARD_TOPS: [f32; 3] = [0.40, 1.10, 1.94];
const MAX_SPEED: f32 = 8.5;
const MAX_TURN: f32 = 7.;
const BUILDING: InteractionGroups =
    InteractionGroups::new(Group::GROUP_1, Group::GROUP_3, InteractionTestMode::And);
pub(super) const PROP_GROUPS: InteractionGroups = InteractionGroups::new(
    Group::GROUP_3,
    Group::GROUP_1.union(Group::GROUP_3),
    InteractionTestMode::And,
);

pub(super) struct CargoWorld {
    world: PhysicsWorld,
    leaves: [[ColliderHandle; doors::PANELS]; doors::COUNT],
    fittings: Vec<(ClinicPropAnchor, ColliderHandle)>,
    owned: OwnedUpgrades,
    dirty: bool,
}

fn solid(w: &mut PhysicsWorld, b: Bounds) -> ColliderHandle {
    let h = b.size() * 0.5;
    w.insert_collider(
        ColliderBuilder::cuboid(h.x, h.y, h.z)
            .translation(b.center())
            .collision_groups(BUILDING)
            .friction(0.78),
        None,
    )
}

impl CargoWorld {
    pub fn new() -> Self {
        let mut w = PhysicsWorld {
            gravity: Vec3::NEG_Y * 9.81,
            ..Default::default()
        };
        for b in world::walls()
            .chain(world::fixtures(Default::default()))
            .chain(world::FENCE.map(|mut b| {
                // Contain lofted parcels above the visible hedge, even at corners.
                b.max.y = 5.;
                b
            }))
        {
            solid(&mut w, b);
        }
        let yard = world::YARD;
        solid(&mut w, yard);
        for b in [
            area(-9.36, 7.17, 3.0, 9.32, 3., 3.12),
            area(2.65, 7.17, 9.32, 12.68, 3., 3.12),
            area(-9.36, -2.60, -3.046, 3., 3., 3.12),
            area(-2.60, 2.81, -3.046, 3., super::super::layout::CEILING, 3.12),
            // Desk equipment above the two worktops.
            area(6.23, 6.45, 4.78, 5.42, 0.8, 1.46),
        ] {
            solid(&mut w, b);
        }
        let leaves = doors::PORTALS.map(|d| {
            let mut lintel = d.opening();
            lintel.min.y = lintel.max.y;
            lintel.max.y = 3.;
            solid(&mut w, lintel);
            std::array::from_fn(|i| solid(&mut w, d.panel(i, 0.)))
        });
        let mut fittings = Vec::new();
        for upgrade in UPGRADES {
            let kind = upgrade.prop;
            let mut part = |b| {
                let h = solid(&mut w, b);
                w.colliders[h].set_enabled(false);
                fittings.push((kind, h));
            };
            let b = kind.bounds();
            if kind == ClinicPropAnchor::SecretShelves {
                // Only the KCC sees the solid walk envelope. Dynamic boxes
                // have real clearance between individual supports and shelves.
                for y in BOARD_TOPS {
                    part(area(b.min.x, b.max.x, b.min.z, b.max.z, y - 0.06, y));
                }
                for x in [b.min.x, b.max.x - 0.05] {
                    for z in [b.min.z, b.max.z - 0.05] {
                        part(area(x, x + 0.05, z, z + 0.05, 0., b.max.y));
                    }
                }
            } else {
                part(b);
            }
        }
        w.integration_parameters.dt = DT;
        w.integration_parameters.max_ccd_substeps = 3;
        Self {
            world: w,
            leaves,
            fittings,
            owned: Default::default(),
            dirty: true,
        }
    }

    pub fn parcel(&mut self, index: usize, mass: f32) -> RigidBodyHandle {
        self.world
            .insert(
                RigidBodyBuilder::dynamic()
                    .enabled(false)
                    .ccd_enabled(true)
                    .linear_damping(0.16)
                    .angular_damping(0.64)
                    .soft_ccd_prediction(0.025),
                ColliderBuilder::cuboid(HALF.x, HALF.y, HALF.z)
                    .mass(mass)
                    .friction(0.76)
                    .restitution(0.13)
                    .collision_groups(PROP_GROUPS)
                    .user_data(index as u128 + 1),
            )
            .0
    }

    pub fn sync(&mut self, doors: &doors::HospitalDoors, owned: OwnedUpgrades) {
        if self.owned != owned {
            for &(kind, h) in &self.fittings {
                self.world.colliders[h].set_enabled(kind.owned(owned));
            }
            self.owned = owned;
            self.dirty = true;
        }
        for (i, d) in doors::PORTALS.iter().enumerate() {
            let a = doors.amount(i);
            for (j, h) in self.leaves[i].iter().enumerate() {
                let at = d.panel(j, a).center();
                let c = &mut self.world.colliders[*h];
                if c.translation() != at {
                    c.set_translation(at);
                    self.dirty = true;
                }
            }
        }
    }

    pub fn step(&mut self) {
        if self.dirty
            || !self
                .world
                .bodies
                .iter()
                .all(|(_, b)| !b.is_enabled() || !b.is_dynamic() || b.is_sleeping())
        {
            self.world.step();
            self.dirty = false;
        }
    }

    pub fn body(&self, h: RigidBodyHandle) -> &RigidBody {
        &self.world.bodies[h]
    }

    pub fn disable(&mut self, h: RigidBodyHandle) {
        self.world.bodies[h].set_enabled(false);
        self.dirty = true;
    }

    pub fn place(&mut self, h: RigidBodyHandle, at: Vec3) {
        let b = &mut self.world.bodies[h];
        b.set_enabled(true);
        b.set_body_type(RigidBodyType::Dynamic, true);
        b.set_position(Pose::from_translation(at), true);
        b.set_linvel(Vec3::ZERO, true);
        b.set_angvel(Vec3::ZERO, true);
        self.dirty = true;
    }

    // One closest-hit query against the bounded world. Static blockers have
    // user_data 0, so a wall or closed door always wins over a hidden crate.
    pub fn pick(
        &self,
        eye: Vec3,
        dir: Vec3,
        ignore: Option<RigidBodyHandle>,
    ) -> (Option<usize>, f32) {
        let reach = world::REACH;
        let mut filter = QueryFilter::default().groups(PROP_GROUPS);
        filter.exclude_rigid_body = ignore;
        let ray = Ray::new(eye, dir);
        if let Some((id, d)) = self
            .world
            .query_pipeline_with_filter(filter)
            .cast_ray(&ray, reach, true)
        {
            return (
                (self.world.colliders[id].user_data as usize).checked_sub(1),
                d,
            );
        }
        (None, reach)
    }

    pub fn let_go(&mut self, h: RigidBodyHandle) {
        let b = &mut self.world.bodies[h];
        // Releasing the controls cannot inherit a full spring correction.
        b.set_linvel(b.linvel().clamp_length_max(1.25), true);
        b.set_angvel(b.angvel().clamp_length_max(2.), true);
    }

    pub fn toss(&mut self, h: RigidBodyHandle, prop: CarryableProp, forward: Vec3) {
        let b = &mut self.world.bodies[h];
        let flat = forward.with_y(0.).normalize_or_zero();
        let lift = (0.24 + forward.y * 0.68).clamp(-0.34, 0.46);
        b.set_linvel(b.linvel().clamp_length_max(0.85), true);
        b.apply_impulse(
            (flat + Vec3::Y * lift).normalize() * prop.throw_impulse,
            true,
        );
        b.set_angvel(Vec3::Y * 1.35 + Vec3::Y.cross(flat) * 3.8, true);
    }

    pub fn unseat(&mut self, h: RigidBodyHandle) {
        let b = &mut self.world.bodies[h];
        b.set_body_type(RigidBodyType::Dynamic, true);
        b.set_linvel(vec3(0., 0.24, -0.75), true);
        b.set_angvel(Vec3::ZERO, true);
        self.dirty = true;
    }

    pub fn guide(&mut self, h: RigidBodyHandle, prop: CarryableProp, target: Vec3, face: Quat) {
        let b = &mut self.world.bodies[h];
        let error = target - b.translation();
        let v = (error * 13. + Vec3::Y * 9.81 * DT).clamp_length_max(MAX_SPEED);
        let turn = (face * b.rotation().inverse()).to_scaled_axis() * prop.upright_torque;
        b.set_linvel(b.linvel().lerp(v, 0.36).clamp_length_max(MAX_SPEED), true);
        b.set_angvel(b.angvel().lerp(turn, 0.30).clamp_length_max(MAX_TURN), true);
    }

    // Only the final rack detent can fix the pose. Sweep from the current
    // body centre, so a moving neighbour can still deny the insertion.
    pub fn seat(&mut self, h: RigidBodyHandle, slot: ShelfSlot) -> bool {
        let body = &self.world.bodies[h];
        let entry = slot.mouth() + vec3(0., 0.04, -0.28);
        if body.translation().distance(entry) > 0.065
            || body.rotation().angle_between(Quat::IDENTITY) > 0.13
        {
            return false;
        }
        let filter = QueryFilter::default()
            .groups(PROP_GROUPS)
            .exclude_rigid_body(h);
        let query = self.world.query_pipeline_with_filter(filter);
        let shape = Cuboid::new(HALF);
        let start = Pose::from_translation(body.translation());
        let end = Pose::from_translation(slot.seat);
        if query.intersect_shape(start, &shape).next().is_some()
            || query.intersect_shape(end, &shape).next().is_some()
            || query
                .cast_shape(
                    &start,
                    slot.seat - body.translation(),
                    &shape,
                    ShapeCastOptions::with_max_time_of_impact(1.),
                )
                .is_some()
        {
            return false;
        }
        let b = &mut self.world.bodies[h];
        b.set_linvel(Vec3::ZERO, true);
        b.set_angvel(Vec3::ZERO, true);
        b.set_body_type(RigidBodyType::KinematicPositionBased, true);
        // Match both poses to avoid a one-step pseudo-velocity kicking a pile.
        b.set_position(end, true);
        b.set_next_kinematic_position(end);
        self.dirty = true;
        true
    }
}
