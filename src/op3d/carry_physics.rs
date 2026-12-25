//! Fixed-step cargo solver. Never advances on a KCC resize, inventory
//! rebuild or OP substep. Building extents are shared with the walk mesh.
use super::super::clinic_world::{Bounds, ClinicPropAnchor, area};
use super::{HALF, doors, motion::nearest, world};
use crate::economy::{OwnedUpgrades, UPGRADES};
use bevy::math::Vec3;
use bevy::prelude::Transform;
use bevy_rapier3d::rapier::{parry::query::ShapeCastOptions, prelude::*};

pub(super) const DT: f32 = 1. / 90.;
pub(super) const BOARD_TOPS: [f32; 3] = [0.40, 1.10, 1.94];
// Covers the fastest crouch/hop + upward throw. Extend the roof blockers
// as well as the yard perimeter so every parcel remains retrievable.
const THROW_BOUNDS: f32 = 12.;
const SKIN: f32 = 0.008;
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
                b.max.y = THROW_BOUNDS;
                b
            }))
        {
            solid(&mut w, b);
        }
        let yard = world::YARD;
        solid(&mut w, yard);
        for b in [
            area(-9.36, 7.17, 3.0, 9.32, 3., THROW_BOUNDS),
            area(2.65, 7.17, 9.32, 12.68, 3., THROW_BOUNDS),
            area(-9.36, -2.60, -3.046, 3., 3., THROW_BOUNDS),
            area(
                -2.60,
                2.81,
                -3.046,
                3.,
                super::super::layout::CEILING,
                THROW_BOUNDS,
            ),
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

    pub fn pose(&self, h: RigidBodyHandle) -> Transform {
        let b = self.body(h);
        Transform::from_translation(b.translation()).with_rotation(*b.rotation())
    }

    pub fn release(&mut self, h: RigidBodyHandle, velocity: Vec3, spin: Vec3) {
        let b = &mut self.world.bodies[h];
        b.set_body_type(RigidBodyType::Dynamic, true);
        b.set_linvel(velocity, true);
        b.set_angvel(spin, true);
        b.wake_up(true);
        self.dirty = true;
    }

    // Only commit a checked pose. Match current and next so a fast mouse
    // flick never becomes a giant inferred contact velocity on the next tick.
    pub fn lock(&mut self, h: RigidBodyHandle, pose: Transform) {
        let b = &mut self.world.bodies[h];
        let mut next = Pose::from_translation(pose.translation);
        next.rotation = nearest(*b.rotation(), pose.rotation);
        // Rapier ignores velocity writes on position-based kinematics.
        if b.is_dynamic() {
            b.set_linvel(Vec3::ZERO, true);
            b.set_angvel(Vec3::ZERO, true);
            b.set_body_type(RigidBodyType::KinematicPositionBased, true);
        }
        b.set_position(next, true);
        b.set_next_kinematic_position(next);
        self.dirty = true;
    }

    // Distance along a straight segment, in metres. Only the walker and the
    // carried parcel are absent. Closed door leaves, boards and piles count.
    fn clearance(&self, h: RigidBodyHandle, start: Vec3, end: Transform) -> Option<f32> {
        self.cast(h, start, end, QueryFilter::default())
    }

    fn cast(
        &self,
        h: RigidBodyHandle,
        start: Vec3,
        end: Transform,
        filter: QueryFilter<'_>,
    ) -> Option<f32> {
        let filter = filter.groups(PROP_GROUPS).exclude_rigid_body(h);
        let query = self.world.query_pipeline_with_filter(filter);
        let shape = Cuboid::new(HALF);
        let mut pose = Pose::from_translation(start);
        pose.rotation = end.rotation;
        let delta = end.translation - start;
        let len = delta.length();
        if query.intersect_shape(pose, &shape).next().is_some() {
            return None;
        }
        if len <= 1e-6 {
            return Some(len);
        }
        let options = ShapeCastOptions::with_max_time_of_impact(len);
        let hit = query.cast_shape(&pose, delta / len, &shape, options);
        Some(hit.map_or(len, |(_, contact)| (contact.time_of_impact - SKIN).max(0.)))
    }

    pub fn clear(&self, h: RigidBodyHandle, at: Transform) -> bool {
        self.clearance(h, at.translation, at).is_some()
    }

    // Test the reachable arm volume in the current orientation, independent
    // of the previous yaw. Retract immediately and ease only the extension.
    pub fn tuck(
        &self,
        h: RigidBodyHandle,
        chest: Vec3,
        mut goal: Transform,
        extension: &mut f32,
        dt: f32,
    ) -> Option<Transform> {
        let delta = goal.translation - chest;
        // Group 2 can stand inside a pile. In that case the arm sweep
        // starts in cargo. Still test every wall, then validate the final
        // pose against all neighbours before committing it.
        let distance = self
            .clearance(h, chest, goal)
            .or_else(|| self.cast(h, chest, goal, QueryFilter::only_fixed()))?;
        let limit = (distance / delta.length().max(1e-6)).min(1.);
        *extension = limit.min(1. - (1. - *extension) * (-28. * dt).exp());
        if *extension > 0.999 && limit >= 1. {
            *extension = 1.;
        }
        goal.translation = chest + delta * *extension;
        // A tight corner leaves less horizontal room than a full glove.
        // Lower the package below the sightline only if that sweep is free.
        if *extension < 0.55 {
            let lower = goal.translation - Vec3::Y * (0.55 - *extension) * 0.27;
            let down = self.clearance(h, goal.translation, goal.with_translation(lower))?;
            goal.translation.y -= down;
        }
        if self.clear(h, goal) {
            return Some(goal);
        }
        // Try above the obstructing pile, within the same wall limit.
        for rise in [0.12, 0.24, 0.36] {
            let up = Vec3::Y * rise;
            let raised = goal.with_translation(goal.translation + up);
            if self.segment_clear(h, chest + up, raised) {
                return Some(raised);
            }
        }
        None
    }

    pub fn segment_clear(&self, h: RigidBodyHandle, from: Vec3, end: Transform) -> bool {
        self.clearance(h, from, end)
            .is_some_and(|d| d + 1e-5 >= from.distance(end.translation))
            && self.clear(h, end)
    }

    // A sleeping pile can start a millimetre in contact with its support.
    // Permit separating motion there, while retaining the end-volume test.
    pub fn pull_clear(&self, h: RigidBodyHandle, next: Transform) -> bool {
        let from = self.pose(h);
        // Rotating first may give the grasp a narrower profile near a wall.
        if self.segment_clear(h, from.translation, next) {
            return true;
        }
        if !self.clear(h, next) {
            return false;
        }
        let delta = next.translation - from.translation;
        let filter = QueryFilter::default()
            .groups(PROP_GROUPS)
            .exclude_rigid_body(h);
        let query = self.world.query_pipeline_with_filter(filter);
        let mut options = ShapeCastOptions::with_max_time_of_impact(1.);
        options.stop_at_penetration = false;
        let mut origin = Pose::from_translation(from.translation);
        origin.rotation = from.rotation;
        query
            .cast_shape(&origin, delta, &Cuboid::new(HALF), options)
            .is_none()
    }
}
