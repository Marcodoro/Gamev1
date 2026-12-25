//! Metres in the walking clinic. Render envelopes and Rapier obstacles share these extents.
use super::{
    clinic_hub::{ClinicState, Target},
    patient,
};
pub(super) use crate::economy::ClinicPropAnchor;
use crate::economy::{OwnedUpgrades, UPGRADES};
use bevy::prelude::*;
use bevy_rapier3d::{
    prelude::{Collider, RigidBody},
    rapier::prelude::{ColliderBuilder, PhysicsWorld, RigidBodyBuilder, RigidBodyHandle},
};

#[derive(Clone, Copy, Debug)]
pub(super) struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}
impl Bounds {
    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
    pub fn size(self) -> Vec3 {
        self.max - self.min
    }
    pub(super) fn hit(self, ray: &RayCast3d) -> Option<f32> {
        ray.aabb_intersection_at(&Aabb3d::new(self.center(), self.size() * 0.5))
    }
}
pub(super) const fn area(x: f32, x1: f32, z: f32, z1: f32, y: f32, y1: f32) -> Bounds {
    Bounds {
        min: Vec3::new(x, y, z),
        max: Vec3::new(x1, y1, z1),
    }
}
pub(super) const SPAWN: Vec3 = Vec3::new(-1.05, 0., 8.26);
pub(super) const EXAM: Vec3 = Vec3::new(-5.80, 0., -1.136);
pub(super) const SEATS: [Vec2; 3] = [
    Vec2::new(-2.74, 4.10),
    Vec2::new(-2.74, 5.12),
    Vec2::new(-2.74, 6.14),
];
pub(super) const PATIENT_SCALE: f32 = 0.80;
pub(super) const BENCH: Bounds = area(
    -3.16,
    -2.45,
    3.58,
    6.67,
    0.,
    patient::BENCH_TOP * PATIENT_SCALE,
);
pub(super) const COUNTER: Bounds = area(-9.16, -8.46, 3.74, 5.94, 0., 1.);
pub(super) const BIN: Bounds = area(-9.12, -8.63, 5.98, 6.43, 0., 0.60);
pub(super) const SHELF: Bounds = area(-8.88, -7.94, 8.65, 9.12, 0., 2.08);
pub(super) const DESK: Bounds = area(-7.92, -6.44, 8.42, 9.12, 0., 1.);
pub(super) const THREAD: Bounds = area(-8.80, -8.02, 8.705, 9.065, 1.68, 2.01);
pub(super) const COOLER: Bounds = area(1.94, 2.50, -1.95, -1.22, 0., 0.72);
pub(super) const LAMP: Bounds = area(-1.94, -0.98, -0.74, 0.12, 1.96, super::layout::CEILING);
pub(super) const SHREDDER: Bounds = area(-6.40, -5.84, 8.48, 9.10, 0., 0.84);
pub(super) const PC: Vec3 = super::workstation::MONITOR;
pub(super) const OBSERVATION: Bounds = area(2.725, 2.735, 3.60, 6.14, 0.84, 2.14);
pub(super) const OP_OBSERVATION: Bounds = area(1.58, 2.50, 3.075, 3.085, 0.84, 2.15);
pub(super) const WINDOWS: [Bounds; 6] = [
    OBSERVATION,
    area(7.085, 7.095, 6.48, 8.54, 1.2, 2.28),
    area(-8.8, -5., 9.235, 9.245, 1.2, 2.28),
    area(-0.8, 1.95, 9.235, 9.245, 1.2, 2.28),
    area(-9.285, -9.275, 6.46, 8.48, 1.2, 2.28),
    OP_OBSERVATION,
];
// SCALABILITY (Stage 3B): visitor and inventory sockets stay independent of patient selection.
pub(super) const WALKIN_ANCHOR: Vec3 = Vec3::new(-7.64, 0., 4.78);
pub(super) const STOCK_SHELF_ANCHOR: Vec3 = Vec3::new(-8.41, 1.30, 8.885);
pub(super) const YARD: Bounds = area(-14., 12., -7.5, 14.5, -0.12, 0.);
pub(super) const FENCE: [Bounds; 4] = [
    area(-14.16, -14., -7.50, 14.50, 0., 2.),
    area(12., 12.16, -7.50, 14.50, 0., 2.),
    area(-14., 12., -7.66, -7.5, 0., 2.),
    area(-14., 12., 14.50, 14.66, 0., 2.),
];
// Glass is transparent to sight but stays solid to the capsule and the use ray.
const WALLS: [Bounds; 14] = [
    area(-9.36, 2.65, -3.046, -2.886, 0., 3.),
    area(-9.36, -9., -2.886, 3., 0., 3.),
    area(-9.36, -9.2, 3., 9.16, 0., 3.),
    area(2.65, 2.81, -3.046, 3., 0., 3.),
    area(-2.60, -2.4162, -2.886, 3., 0., 3.),
    area(-9.20, -6.76, 3., 3.16, 0., 3.),
    area(-4.84, -0.96, 3., 3.16, 0., 3.),
    area(0.96, 2.65, 3., 3.16, 0., 3.),
    area(-9.36, -3.56, 9.16, 9.32, 0., 3.),
    area(-1.64, 2.65, 9.16, 9.32, 0., 3.),
    area(2.65, 2.81, 3., 6.69, 0., 3.),
    area(2.65, 2.81, 8.61, 9.32, 0., 3.),
    area(2.81, 7.17, 3., 3.16, 0., 3.),
    area(7.01, 7.17, 3.16, 9.32, 0., 3.),
];
pub(super) const STORAGE: Bounds = area(2.81, 7.01, 9.32, 12.52, 0., 3.);
pub(super) const SECRET_RACK: Bounds = area(3.71, 6.11, 11.90, 12.46, 0., 1.94);

// SCALABILITY (Step 2 Stock-Pricing & Concealment): sample each crate's
// physical centre for future inventory and visibility rules, on or off racks.
pub(super) fn is_inside_secret_room(pos: Vec3) -> bool {
    pos.cmpge(STORAGE.min).all() && pos.cmple(STORAGE.max).all()
}

fn storage_walls() -> [Bounds; 5] {
    let d = doors::PORTALS[doors::STORAGE].opening();
    let s = STORAGE;
    [
        area(s.min.x, d.min.x, d.min.z, d.max.z, 0., 3.),
        area(d.max.x, s.max.x, d.min.z, d.max.z, 0., 3.),
        area(2.65, s.min.x, s.min.z, s.max.z, 0., 3.),
        area(s.max.x, 7.17, s.min.z, s.max.z, 0., 3.),
        area(2.65, 7.17, s.max.z, 12.68, 0., 3.),
    ]
}
const RACK: [Bounds; 5] = [
    area(-8.88, -7.94, 8.65, 9.12, 0., 1.68),
    area(-8.88, -8.82, 8.65, 9.12, 1.68, 2.03),
    area(-8., -7.94, 8.65, 9.12, 1.68, 2.03),
    area(-8.82, -8., 9.075, 9.12, 1.68, 2.03),
    area(-8.88, -7.94, 8.65, 9.12, 2.03, 2.08),
];
// Three measured returns leave an open knee bay for the moving chair.
const WORKTOPS: [Bounds; 3] = [
    area(3.555, 5.41, 3.322, 3.90, 0., 0.80),
    area(4.86, 5.41, 3.90, 5.633, 0., 0.80),
    area(2.974, 3.555, 3.335, 5.730, 0., 0.80),
];
const MONITOR_BOX: Bounds = area(5.03, 5.344, 3.523, 3.894, 0.80, 1.205);
const VISITORS: [Bounds; 2] = [
    area(5.531, 6.191, 4.804, 5.368, 0., 0.923),
    area(5.687, 6.30, 4.023, 4.521, 0., 0.923),
];
pub(super) const LINEN_BOX: Bounds = area(-2.37, -1.65, 0.75, 1.33, 0., 0.46);
const FURNITURE: [Bounds; 14] = [
    area(BENCH.min.x, -2.02, BENCH.min.z, BENCH.max.z, 0., 1.9),
    COUNTER,
    BIN,
    DESK,
    MONITOR_BOX,
    area(3.021, 3.48, 4.248, 4.59, 0.80, 1.008), // printer
    area(3.086, 3.393, 3.626, 3.953, 0.80, 1.08), // brewing station
    area(3.046, 3.46, 5.095, 5.362, 0.80, 0.97), // outbox
    area(5.039, 5.294, 5.124, 5.37, 0.80, 1.115), // tablet
    LINEN_BOX,
    area(-1.62, -0.94, 0.74, 1.34, 0., 0.94),  // OP prep
    area(1.15, 2.26, -0.87, -0.123, 0., 1.65), // monitor cart
    area(0.51, 1.12, -2.75, -2.14, 0., 1.88),
    area(-4.54, -3.78, -1.966, -0.726, 0., 1.68), // Exam clipboard and vitals
];
fn tables() -> [Bounds; 2] {
    let a = super::layout::PAD_HALF;
    let b = super::exam::TABLE;
    [
        area(-a.x, a.x, -0.38, 0.38, 0., super::layout::PAD_TOP),
        area(
            EXAM.x - b.half.x,
            EXAM.x + b.half.x,
            EXAM.z - b.half.y,
            EXAM.z + b.half.y,
            0.,
            b.top.y,
        ),
    ]
}
fn exam_tray() -> Bounds {
    let p = EXAM + super::exam::TRAY_TOP;
    area(p.x - 0.34, p.x + 0.34, p.z - 0.30, p.z + 0.30, 0., p.y)
}
pub(super) fn walls() -> impl Iterator<Item = Bounds> {
    WALLS.into_iter().chain(storage_walls())
}
pub(super) fn fixtures(owned: OwnedUpgrades) -> impl Iterator<Item = Bounds> {
    FURNITURE
        .into_iter()
        .chain(WORKTOPS)
        .chain(VISITORS)
        .chain(RACK)
        .chain(tables())
        .chain([exam_tray()])
        .chain(
            UPGRADES
                .iter()
                .filter(move |u| owned.has(u))
                .map(|u| u.prop.bounds()),
        )
}
impl ClinicPropAnchor {
    pub(super) fn bounds(self) -> Bounds {
        match self {
            Self::Thread => THREAD,
            Self::Cooler => COOLER,
            Self::Lamp => LAMP,
            Self::Shredder => SHREDDER,
            Self::SecretShelves => SECRET_RACK,
        }
    }
    pub(super) fn owned(self, owned: OwnedUpgrades) -> bool {
        UPGRADES.iter().any(|u| u.prop == self && owned.has(u))
    }
}

// SCALABILITY (Future Physics Carry & Co-Op): Interaction layers 1 (building)
// and 2 (walker) are reciprocal. Reserve group 3 for future cart contact. Push
// by a bounded impulse outside KCC slide resolution. Held items ignore their
// carrier. Station picking is analytic and uses separate instrument worlds.
use super::hospital_doors::{self as doors, HospitalDoors};
use bevy_rapier3d::rapier::prelude::{
    ColliderHandle, Group, InteractionGroups, InteractionTestMode,
};
pub(super) const WALKER: InteractionGroups =
    InteractionGroups::new(Group::GROUP_2, Group::GROUP_1, InteractionTestMode::And);
const BUILDING: InteractionGroups =
    InteractionGroups::new(Group::GROUP_1, Group::GROUP_2, InteractionTestMode::And);
pub(super) struct ClinicSpace {
    pub world: PhysicsWorld,
    pub player: RigidBodyHandle,
    pub owned: OwnedUpgrades,
    pub capsule: ColliderHandle,
    shutters: [[ColliderHandle; doors::PANELS]; doors::COUNT],
    stools: [ColliderHandle; 2],
}
impl ClinicSpace {
    pub fn build(
        owned: OwnedUpgrades,
        position: Vec3,
        kind: RigidBody,
        capsule: &Collider,
    ) -> Self {
        let mut world = PhysicsWorld::default();
        let mut insert = |b: Bounds| {
            let h = b.size() * 0.5;
            world.insert_collider(
                ColliderBuilder::cuboid(h.x, h.y, h.z)
                    .translation(b.center())
                    .collision_groups(BUILDING),
                None,
            )
        };
        // One exact horizontal support plane through the whole fenced yard.
        // Tangential capsule casts against a very large cuboid accumulate
        // small spurious contact normals at speed. A half-space has one normal.
        let floor = bevy_rapier3d::rapier::parry::shape::SharedShape::halfspace(Vec3::Y);
        // Keep the fence as the four finite lateral bounds.
        for b in walls().chain(FENCE).chain(fixtures(owned)) {
            insert(b);
        }
        insert(area(2.81, 7.01, 3.16, 9.16, 3., 3.12));
        // Keep the low hop out of the utility ceiling, too.
        insert(area(2.81, 7.01, 9.32, 12.52, 3., 3.12));
        let shutters = doors::PORTALS.map(|d| std::array::from_fn(|i| insert(d.panel(i, 0.))));
        world.insert_collider(ColliderBuilder::new(floor).collision_groups(BUILDING), None);
        let stools = [Vec3::ZERO, EXAM].map(|offset| {
            let p = offset + super::layout::STOOL;
            world.insert_collider(
                ColliderBuilder::cylinder(0.34, 0.327)
                    .translation(p + Vec3::Y * 0.34)
                    .collision_groups(BUILDING),
                None,
            )
        });
        let (player, capsule) = world.insert(
            RigidBodyBuilder::new(kind.into()).translation(position),
            ColliderBuilder::new(capsule.raw.clone()).collision_groups(WALKER),
        );
        world.step();
        Self {
            world,
            player,
            capsule,
            owned,
            shutters,
            stools,
        }
    }
    pub fn clear_return(&self, work: &mut super::Workspace, foot: Vec3) {
        for (i, room) in [super::Room3d::Op, super::Room3d::Exam]
            .into_iter()
            .enumerate()
        {
            let previous = self.world.colliders[self.stools[i]].translation();
            work.bench_mut(room)
                .clear_walker(foot - room.offset(), previous - room.offset());
        }
    }
    pub fn sync(&mut self, doors: &HospitalDoors, work: &super::Workspace) {
        let mut dirty = false;
        let mut move_to = |id: ColliderHandle, p: Vec3| {
            let collider = &mut self.world.colliders[id];
            if collider.translation() != p {
                collider.set_translation(p);
                dirty = true;
            }
        };
        for (i, d) in doors::PORTALS.iter().enumerate() {
            for (j, h) in self.shutters[i].iter().enumerate() {
                move_to(*h, d.panel(j, doors.amount(i)).center());
            }
        }
        for (i, room) in [super::Room3d::Op, super::Room3d::Exam]
            .into_iter()
            .enumerate()
        {
            let p = work.bench(room).floor_pose(0).0;
            move_to(self.stools[i], room.offset() + p.with_y(0.34));
        }
        if dirty {
            self.world.step();
        }
    }
}
#[derive(Component)]
pub(super) struct WaitingSeat(usize, Option<(u64, &'static str)>);
pub(super) fn spawn(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    super::clinic_architecture::build(commands, root, meshes, materials);
    doors::spawn(commands, root, meshes, materials);
    for (i, p) in SEATS.iter().enumerate() {
        commands.spawn((
            ChildOf(root),
            WaitingSeat(i, None),
            Visibility::Inherited,
            Transform::from_xyz(p.x, 0., p.y)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(PATIENT_SCALE)),
        ));
    }
    for (name, p) in [
        ("walkin_anchor", WALKIN_ANCHOR),
        ("stock_shelf_anchor", STOCK_SHELF_ANCHOR),
    ] {
        commands.spawn((
            Name::new(name),
            ChildOf(root),
            Transform::from_translation(p),
        ));
    }
}

pub(super) fn sync_props(
    hub: Res<ClinicState>,
    mut props: Query<(&ClinicPropAnchor, &mut Visibility)>,
    mut last: Local<Option<OwnedUpgrades>>,
    carry: Option<Res<super::carry::CarryState>>,
) {
    let owned = super::carry::equipment(hub.owned(), carry.as_deref());
    if *last != Some(owned) {
        for (prop, mut v) in &mut props {
            v.set_if_neq(if prop.owned(owned) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        *last = Some(owned);
    }
}

pub(super) fn refresh(
    mut commands: Commands,
    hub: Res<ClinicState>,
    kit: Res<patient::Kit>,
    mut seats: Query<(Entity, &mut WaitingSeat)>,
) {
    for (entity, mut seat) in &mut seats {
        let visitor = hub.seated(seat.0);
        let key = visitor.map(|(seed, person)| (seed, person.id));
        if seat.1 == key {
            continue;
        }
        seat.1 = key;
        commands.entity(entity).despawn_children();
        if let Some((seed, person)) = visitor {
            let appearance = patient::appearance_for(seed, person.appearance);
            patient::seated(&mut commands, entity, &kit, &appearance, seat.0);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InteractableKind {
    ExamineOrOperatePatient(Target),
    ClinicLedger,
    SupplyShelf,
    OfficePc,
    SitAtDesk,
    StreetBuyer,
    Door(usize, bool),
}
pub(super) const REACH: f32 = 2.8;
#[cfg(test)]
#[path = "clinic_connectivity_tests.rs"]
mod tests;
fn seat_volume(i: usize) -> Bounds {
    let p = SEATS[i];
    area(
        p.x - 0.32,
        p.x + 0.64,
        p.y - 0.44,
        p.y + 0.44,
        BENCH.max.y,
        1.96,
    )
}
pub(super) fn pick(
    ray: Ray3d,
    hub: &ClinicState,
    doors: &HospitalDoors,
) -> Option<InteractableKind> {
    use InteractableKind::*;
    let cast = RayCast3d::from_ray(ray, REACH);
    let mut limit = walls().filter_map(|b| b.hit(&cast)).fold(REACH, f32::min);
    let mut result = None;
    let mut consider = |b: Bounds, k| {
        if let Some(d) = b.hit(&cast)
            && d < limit
        {
            limit = d;
            result = Some(k);
        }
    };
    for (i, d) in doors::PORTALS.iter().enumerate() {
        consider(d.opening(), Door(i, doors.0[i].open));
    }
    for i in 0..SEATS.len() {
        if hub.seated(i).is_some() {
            consider(seat_volume(i), ExamineOrOperatePatient(Target::Seat(i)));
        }
    }
    for (mut b, t) in tables().into_iter().zip([Target::Op, Target::Exam]) {
        b.max.y += 0.53;
        consider(b, ExamineOrOperatePatient(t));
    }
    consider(
        area(DESK.min.x, DESK.max.x, DESK.min.z, DESK.max.z, 0.38, 1.78),
        ClinicLedger,
    );
    consider(SHELF, SupplyShelf);
    consider(MONITOR_BOX, OfficePc);
    result
}

// The kneehole is approached from the south. A ray over a return must
// never offer a shortcut through the desk, even from a high jump.
pub(super) fn chair_target(ray: Ray3d, base: Vec3) -> bool {
    if !(2.81..7.01).contains(&ray.origin.x) || !(WORKTOPS[0].max.z..9.16).contains(&ray.origin.z) {
        return false;
    }
    // A diagonal approach from the south aisle is valid if the segment to
    // the seat clears both desktop corners in plan view.
    let from = ray.origin.with_y(0.45);
    let delta = base.with_y(0.45) - from;
    if let Ok(dir) = Dir3::new(delta) {
        let path = RayCast3d::from_ray(Ray3d::new(from, dir), delta.length());
        if WORKTOPS
            .iter()
            .chain(&VISITORS)
            .any(|b| b.hit(&path).is_some())
        {
            return false;
        }
    }
    Bounds {
        min: base - vec3(0.28, 0., 0.28),
        max: base + vec3(0.28, 0.55, 0.28),
    }
    .hit(&RayCast3d::from_ray(ray, REACH))
    .is_some()
}
