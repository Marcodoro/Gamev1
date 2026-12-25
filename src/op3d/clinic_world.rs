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
    fn hit(self, ray: &RayCast3d) -> Option<f32> {
        ray.aabb_intersection_at(&Aabb3d::new(self.center(), self.size() * 0.5))
    }
}
const fn area(x: f32, x1: f32, z: f32, z1: f32, y: f32, y1: f32) -> Bounds {
    Bounds {
        min: Vec3::new(x, y, z),
        max: Vec3::new(x1, y1, z1),
    }
}
pub(super) const SPAWN: Vec3 = Vec3::new(0., 0., 2.68);
pub(super) const RETURN: Vec3 = Vec3::new(0., 0., -1.10);
pub(super) const JAMB: f32 = 0.96;
pub(super) const SEATS: [Vec2; 3] = [
    Vec2::new(-1.65, 0.62),
    Vec2::new(-2.67, 0.62),
    Vec2::new(-3.69, 0.62),
];
pub(super) const PATIENT_SCALE: f32 = 0.80;
pub(super) const BENCH: Bounds = area(
    -4.24,
    -1.15,
    0.20,
    0.91,
    0.,
    patient::BENCH_TOP * PATIENT_SCALE,
);
pub(super) const COUNTER: Bounds = area(-3.72, -1.52, 2.54, 3.20, 0., 1.);
pub(super) const BIN: Bounds = area(-4.21, -3.76, 2.60, 3.09, 0., 0.60);
pub(super) const SHELF: Bounds = area(1.16, 2.10, 0.20, 0.67, 0., 2.08);
pub(super) const DESK: Bounds = area(2.12, 3.60, 0.20, 0.90, 0., 1.);
pub(super) const TABLE: Bounds = area(-1.20, 1.20, -3.18, -2.20, 0., 0.91);
pub(super) const CART: Bounds = area(-1.96, -1.24, -3.20, -2.43, 0., 0.91);
pub(super) const CABINET: Bounds = area(2.50, 4.19, -3.20, -2.59, 0., 2.13);
pub(super) const THREAD: Bounds = area(1.24, 2.02, 0.255, 0.615, 1.68, 2.01);
pub(super) const COOLER: Bounds = area(-2.56, -2., -3.18, -2.45, 0., 0.72);
pub(super) const LAMP: Bounds = area(-0.85, 0.85, -3.10, -2.24, 2.12, 3.);
pub(super) const SHREDDER: Bounds = area(3.64, 4.20, 0.22, 0.84, 0., 0.84);

// SCALABILITY (Stage 3B): the walkin_anchor accepts a visitor or disguised
// UndercoverOfficer. stock_shelf_anchor is the clear stock inventory shelf.
pub(super) const WALKIN_ANCHOR: Vec3 = Vec3::new(-2.52, 0., 1.90);
pub(super) const STOCK_SHELF_ANCHOR: Vec3 = Vec3::new(1.63, 1.30, 0.435);
const PARTITION: [Bounds; 3] = [
    area(-4.25, -JAMB, 0., 0.16, 0., 3.),
    area(JAMB, 4.25, 0., 0.16, 0., 3.),
    area(-JAMB, JAMB, 0., 0.16, 2.35, 3.),
];
const SHELL: [Bounds; 6] = [
    area(-4.25, 4.25, -3.25, 3.25, -0.12, 0.),
    area(-4.25, 4.25, -3.25, 3.25, 3., 3.12),
    area(-4.37, -4.25, -3.25, 3.25, 0., 3.),
    area(4.25, 4.37, -3.25, 3.25, 0., 3.),
    area(-4.25, 4.25, -3.37, -3.25, 0., 3.),
    area(-4.25, 4.25, 3.25, 3.37, 0., 3.),
];
// Keep the upper cubby open. The purchased cartons are their own solid.
const RACK: [Bounds; 5] = [
    area(1.16, 2.10, 0.20, 0.67, 0., 1.68),
    area(1.16, 1.22, 0.20, 0.67, 1.68, 2.03),
    area(2.04, 2.10, 0.20, 0.67, 1.68, 2.03),
    area(1.22, 2.04, 0.20, 0.245, 1.68, 2.03),
    area(1.16, 2.10, 0.20, 0.67, 2.03, 2.08),
];
const FURNITURE: [Bounds; 7] = [
    // Guard the row continuously along knees and toes.
    area(BENCH.min.x, BENCH.max.x, BENCH.min.z, 1.32, 0., 1.90),
    COUNTER,
    BIN,
    DESK,
    TABLE,
    CART,
    CABINET,
];
impl ClinicPropAnchor {
    fn bounds(self) -> Bounds {
        match self {
            Self::Thread => THREAD,
            Self::Cooler => COOLER,
            Self::Lamp => LAMP,
            Self::Shredder => SHREDDER,
        }
    }
    pub(super) fn owned(self, owned: OwnedUpgrades) -> bool {
        UPGRADES.iter().any(|u| u.prop == self && owned.has(u))
    }
}

// As in the surgical field, a dedicated metre-scale world prevents collision
// with any hidden station. Rebuild only on ownership changes, never per walk.
pub(super) struct ClinicSpace {
    pub world: PhysicsWorld,
    pub player: RigidBodyHandle,
    pub owned: OwnedUpgrades,
}
impl ClinicSpace {
    pub fn build(
        owned: OwnedUpgrades,
        position: Vec3,
        kind: RigidBody,
        capsule: &Collider,
    ) -> Self {
        let mut world = PhysicsWorld::default();
        for b in SHELL
            .into_iter()
            .chain(PARTITION)
            .chain(FURNITURE)
            .chain(RACK)
            .chain(
                UPGRADES
                    .iter()
                    .filter(|u| owned.has(u))
                    .map(|u| u.prop.bounds()),
            )
        {
            let h = b.size() * 0.5;
            let solid = Collider::cuboid(h.x, h.y, h.z);
            world.insert_collider(
                ColliderBuilder::new(solid.raw).translation(b.center()),
                None,
            );
        }
        let player = world
            .insert(
                RigidBodyBuilder::new(kind.into()).translation(position),
                ColliderBuilder::new(capsule.raw.clone()),
            )
            .0;
        world.step();
        Self {
            world,
            player,
            owned,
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
    for (i, p) in SEATS.iter().enumerate() {
        commands.spawn((
            ChildOf(root),
            WaitingSeat(i, None),
            Visibility::Inherited,
            Transform::from_xyz(p.x, 0., p.y).with_scale(Vec3::splat(PATIENT_SCALE)),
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
) {
    let owned = hub.owned();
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
            patient::seated(&mut commands, entity, &kit, &appearance);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InteractableKind {
    ExamineOrOperatePatient(Target),
    ClinicLedger,
    SupplyShelf,
    LockedEntrance,
}
pub(super) const REACH: f32 = 2.8;
fn seat_volume(i: usize) -> Bounds {
    let p = SEATS[i];
    area(
        p.x - 0.44,
        p.x + 0.44,
        p.y - 0.32,
        p.y + 0.64,
        BENCH.max.y,
        1.96,
    )
}

// Fixed bank of reach-limited volumes. The partition occludes even when
// the opposite station would otherwise fit inside the reach sphere.
pub(super) fn pick(ray: Ray3d, hub: &ClinicState) -> Option<InteractableKind> {
    use InteractableKind::*;
    let cast = RayCast3d::from_ray(ray, REACH);
    let mut limit = PARTITION
        .into_iter()
        .filter_map(|b| b.hit(&cast))
        .fold(REACH, f32::min);
    let mut result = None;
    let mut consider = |b: Bounds, k| {
        if let Some(d) = b.hit(&cast)
            && d < limit
        {
            limit = d;
            result = Some(k);
        }
    };
    for i in 0..SEATS.len() {
        if hub.seated(i).is_some() {
            consider(seat_volume(i), ExamineOrOperatePatient(Target::Seat(i)));
        }
    }
    consider(
        area(
            TABLE.min.x,
            TABLE.max.x,
            TABLE.min.z,
            TABLE.max.z,
            0.30,
            1.43,
        ),
        ExamineOrOperatePatient(Target::Next),
    );
    consider(
        area(DESK.min.x, DESK.max.x, DESK.min.z, DESK.max.z, 0.38, 1.78),
        ClinicLedger,
    );
    consider(SHELF, SupplyShelf);
    consider(area(-0.95, 0.95, 3.16, 3.25, 0., 2.26), LockedEntrance);
    result
}

#[cfg(test)]
mod tests {
    use super::super::clinic_fps::RADIUS;
    use super::*;
    fn distance(p: Vec2, b: Bounds) -> f32 {
        p.distance(p.clamp(b.min.xz(), b.max.xz()))
    }
    fn overlaps(a: Bounds, b: Bounds) -> bool {
        (a.max.min(b.max) - a.min.max(b.min)).min_element() > 0.0001
    }
    #[test]
    fn footprints_and_anchors_are_separate_and_the_aisle_is_clear() {
        let fixtures = [
            BENCH, COUNTER, BIN, DESK, TABLE, CART, CABINET, COOLER, LAMP, SHREDDER, THREAD,
        ];
        for (i, &b) in fixtures.iter().enumerate() {
            assert!(b.min.x > -4.25 && b.max.x < 4.25 && b.min.z > -3.25 && b.max.z < 3.25);
            for &wall in SHELL.iter().chain(&PARTITION).chain(&RACK) {
                assert!(!overlaps(b, wall));
            }
            for &other in &fixtures[..i] {
                assert!(!overlaps(b, other), "{b:?} vs {other:?}");
            }
            assert!(distance(SPAWN.xz(), b) > RADIUS);
            assert!(distance(WALKIN_ANCHOR.xz(), b) > RADIUS);
            for i in 0..SEATS.len() {
                assert!(!overlaps(b, seat_volume(i)));
            }
        }
        for (i, seat) in SEATS.iter().enumerate() {
            assert!(seat.x > BENCH.min.x && seat.x < BENCH.max.x);
            for j in 0..i {
                assert!(!overlaps(seat_volume(i), seat_volume(j)));
            }
        }
        assert!((1.6..=2.).contains(&(JAMB * 2.)));
        assert!(COUNTER.min.z - FURNITURE[0].max.z >= 1.2);
        assert!(CABINET.min.x - TABLE.max.x >= 1.2);
        assert!(COOLER.min.x + 4.25 >= 1.2);
        assert!(SPAWN.z < 3.25 - RADIUS && SPAWN.z > RADIUS);
        // Direct path to the ledger, then to the arch centre and table.
        let route = [SPAWN.xz(), vec2(2.64, 1.94), vec2(0., 1.62), RETURN.xz()];
        for leg in route.windows(2) {
            for i in 0..=60 {
                let p = leg[0].lerp(leg[1], i as f32 / 60.);
                for b in FURNITURE
                    .into_iter()
                    .chain(RACK)
                    .chain(PARTITION)
                    .chain([COOLER, SHREDDER])
                {
                    if b.min.y < 1.8 {
                        assert!(distance(p, b) >= RADIUS * 2.5, "{p:?} vs {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn visible_interactions_respect_distance_and_the_partition() {
        let mut game = crate::game::Game::new(None);
        let mut work = super::super::Workspace::default();
        work.enter(&game);
        let mut hub = ClinicState::default();
        hub.arrive(&mut work, &mut game);
        let aim = |eye: Vec3, to: Vec3| pick(Ray3d::new(eye, Dir3::new(to - eye).unwrap()), &hub);
        use InteractableKind::*;
        let start = SPAWN + Vec3::Y * 1.65;
        assert_eq!(
            aim(start, seat_volume(0).center()),
            Some(ExamineOrOperatePatient(Target::Seat(0)))
        );
        assert_eq!(aim(vec3(2.7, 1.65, 2.), DESK.center()), Some(ClinicLedger));
        assert_eq!(
            aim(vec3(1.63, 1.65, 1.96), STOCK_SHELF_ANCHOR),
            Some(SupplyShelf)
        );
        assert_eq!(aim(vec3(1.63, 1.65, -0.75), STOCK_SHELF_ANCHOR), None);
        assert_eq!(aim(start, TABLE.center()), None);
        assert_eq!(
            aim(RETURN + Vec3::Y * 1.65, TABLE.center()),
            Some(ExamineOrOperatePatient(Target::Next))
        );
    }

    #[test]
    fn props_follow_ownership_and_reset_with_a_fresh_clinic() {
        let mut c = crate::career::Career::new(false);
        c.begin_survival();
        c.cash = 1000;
        c.cases = crate::career::PATIENTS_PER_DAY as i32;
        c.close_clinic_day();
        let mut app = App::new();
        app.init_resource::<ClinicState>()
            .add_systems(Update, sync_props);
        let root = app.world_mut().spawn_empty().id();
        super::super::clinic_architecture::build(
            &mut app.world_mut().commands(),
            root,
            &mut default(),
            &mut default(),
        );
        app.world_mut().flush();
        let mut props = app.world_mut().query::<(&ClinicPropAnchor, &Visibility)>();
        assert_eq!(props.iter(app.world()).count(), UPGRADES.len());
        let mut check = |hub: ClinicState, count: usize| {
            app.insert_resource(hub);
            app.update();
            let mut shown = 0;
            for (p, v) in props.iter(app.world()) {
                let visible = UPGRADES[..count].iter().any(|u| u.prop == *p);
                assert_eq!(
                    *v,
                    if visible {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    }
                );
                shown += usize::from(visible);
            }
            assert_eq!(shown, count);
        };
        check(default(), 0);
        let mut game = crate::game::Game::new(None);
        let mut work = super::super::Workspace::default();
        for (i, u) in UPGRADES.iter().enumerate() {
            assert!(c.buy_upgrade(u.id));
            game.c = c.clone();
            work.preview = None;
            let mut hub = ClinicState::default();
            hub.arrive(&mut work, &mut game);
            check(hub, i + 1);
        }
        check(default(), 0);
    }
}
