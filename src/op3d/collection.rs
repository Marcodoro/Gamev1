//! Small, bounded collection pan on the free rear strip of Cube.028.
//! The same walls supply both the bevelled mesh and the Rapier colliders.
use super::physics::PREP;
use bevy::prelude::*;
use bevy_rapier3d::rapier::prelude::{ColliderBuilder, PhysicsWorld, RigidBodyBuilder, RigidBodyHandle};

const HOME: Vec3 = Vec3::new(PREP.top.x + 0.151, PREP.top.y + 0.004, PREP.top.z - 0.218);
const HALF: Vec3 = Vec3::new(0.094, 0.004, 0.054);
const TRAVEL: f32 = 0.86;
const WALLS: [(Vec3, Vec3); 4] = [
    (Vec3::new(-0.09, 0.011, 0.), Vec3::new(0.004, 0.013, 0.054)),
    (Vec3::new(0.09, 0.011, 0.), Vec3::new(0.004, 0.013, 0.054)),
    (Vec3::new(0., 0.011, -0.05), Vec3::new(0.086, 0.013, 0.004)),
    (Vec3::new(0., 0.011, 0.05), Vec3::new(0.086, 0.013, 0.004)),
];

#[derive(Component)]
pub(super) struct Dish;

pub(super) fn spawn(commands: &mut Commands, parent: Entity, kit: &super::fx::Kit) {
    let root = commands
        .spawn((
            Dish,
            ChildOf(parent),
            super::patient::Motion,
            Visibility::Inherited,
            Transform::from_translation(HOME),
        ))
        .id();
    for (pos, half) in [(Vec3::ZERO, HALF)].into_iter().chain(WALLS) {
        commands.spawn((
            ChildOf(root),
            Mesh3d(kit.rounded.clone()),
            MeshMaterial3d(kit.rail.clone()),
            Transform::from_translation(pos).with_scale(half * 2.),
            bevy::light::NotShadowCaster,
        ));
    }
}

pub(super) fn sync(work: Res<super::Workspace>, mut dish: Single<&mut Transform, With<Dish>>) {
    if let Some(at) = work.bench.dish()
        && at != dish.translation
    {
        dish.translation = at;
    }
}

struct Sample {
    body: RigidBodyHandle,
    // Carry the piece to the pan with the collision body parked, like a held tool.
    from: Option<Transform>,
    elapsed: f32,
}

pub(super) struct Pan {
    dish: RigidBodyHandle,
    pieces: [Sample; 2],
}

impl Pan {
    pub fn new(world: &mut PhysicsWorld) -> Self {
        let (dish, _) = world.insert(
            RigidBodyBuilder::dynamic()
                .translation(HOME)
                .lock_rotations()
                .linear_damping(5.)
                .ccd_enabled(true),
            ColliderBuilder::cuboid(HALF.x, HALF.y, HALF.z).mass(0.25).friction(0.32),
        );
        for (pos, h) in WALLS {
            world.insert_collider(
                ColliderBuilder::cuboid(h.x, h.y, h.z).translation(pos).mass(0.01),
                Some(dish),
            );
        }
        let pieces = std::array::from_fn(|_| {
            let (body, _) = world.insert(
                RigidBodyBuilder::dynamic()
                    .enabled(false)
                    .angular_damping(5.)
                    .linear_damping(0.6)
                    .ccd_enabled(true),
                ColliderBuilder::cuboid(0.02, 0.005, 0.005).mass(0.026).friction(1.1).restitution(0.13),
            );
            Sample { body, from: None, elapsed: 0. }
        });
        Self { dish, pieces }
    }
    pub fn prepare(&mut self, world: &mut PhysicsWorld, obj: super::procedure::Object) {
        let pan = &mut world.bodies[self.dish];
        pan.set_translation(HOME, true);
        pan.set_linvel(Vec3::ZERO, true);
        for (i, p) in self.pieces.iter_mut().enumerate() {
            p.from = None;
            p.elapsed = 0.;
            let body = &mut world.bodies[p.body];
            body.set_enabled(false);
            let half = obj.prop(i == 1).half * obj.piece_scale(i == 1);
            world.colliders[body.colliders()[0]].set_shape(
                bevy_rapier3d::rapier::prelude::SharedShape::cuboid(half.x, half.y.max(0.001), half.z),
            );
        }
    }
    pub fn collect(&mut self, index: usize, at: Transform) {
        self.pieces[index].from = Some(at);
        self.pieces[index].elapsed = 0.;
    }
    pub fn pos(&self, world: &PhysicsWorld) -> Vec3 {
        world.bodies[self.dish].translation()
    }
    pub fn poke(&self, world: &mut PhysicsWorld, direction: Vec2) {
        let v = direction.normalize_or(Vec2::X);
        world.bodies[self.dish].apply_impulse(vec3(v.x, 0., v.y * 0.42) * 0.084, true);
    }
    fn target(&self, world: &PhysicsWorld, i: usize) -> Vec3 {
        self.pos(world) + vec3(if i == 0 { -0.033 } else { 0.033 }, 0.049, 0.)
    }
    pub fn sample(&self, world: &PhysicsWorld, i: usize) -> Option<Transform> {
        let part = &self.pieces[i];
        let mut pose = part.from?;
        let body = &world.bodies[part.body];
        let t = (part.elapsed / TRAVEL).clamp(0., 1.);
        let u = t * t * (3. - 2. * t);
        pose.scale.y = pose.scale.y.lerp(pose.scale.x, u);
        if body.is_enabled() {
            pose.translation = body.translation();
            pose.rotation = *body.rotation();
        } else {
            pose.translation =
                pose.translation.lerp(self.target(world, i), u) + Vec3::Y * (0.39 * 4. * t * (1. - t));
            pose.rotation = pose.rotation.slerp(Quat::IDENTITY, u);
        }
        Some(pose)
    }
    pub fn sleeping(&self, world: &PhysicsWorld) -> bool {
        world.bodies[self.dish].is_sleeping()
            && self
                .pieces
                .iter()
                .all(|s| s.from.is_none() || s.elapsed >= TRAVEL && world.bodies[s.body].is_sleeping())
    }
    pub fn step(&mut self, world: &mut PhysicsWorld, dt: f32) {
        // Limit travel to the clear strip behind the marked return bays.
        let dish = &mut world.bodies[self.dish];
        let at = dish.translation();
        let limit = vec3(0.049, 0.015, 0.010);
        let clamped = at.clamp(HOME - limit, HOME + limit);
        if clamped != at {
            dish.set_translation(clamped, true);
            dish.set_linvel(Vec3::ZERO, true);
        }
        for i in 0..self.pieces.len() {
            let at = self.target(world, i);
            let p = &mut self.pieces[i];
            if p.from.is_none() || p.elapsed >= TRAVEL {
                continue;
            }
            p.elapsed += dt;
            if p.elapsed >= TRAVEL {
                let b = &mut world.bodies[p.body];
                b.set_enabled(true);
                b.set_translation(at, true);
                b.set_rotation(Quat::IDENTITY, true);
                b.set_linvel(vec3(0.008, -0.11, 0.02), true);
                b.set_angvel(vec3(1.4, 1.1, -0.4), true);
            }
        }
    }
}

#[test]
fn free_piece_lands_in_the_physical_dish_and_resets() {
    use super::{cases::Case, physics::Bench, scene::TablePlacement};
    let mut bench = Bench::new(TablePlacement::default().surface());
    let object = Case::first(7).plan.object;
    bench.prepare_pan(object);
    for i in 0..2 {
        let start = Transform::from_xyz(0., 1.4, 0.).with_scale(Vec3::splat(object.piece_scale(i == 1)));
        bench.collect(i, start);
        assert_eq!(bench.sample(i).unwrap(), start);
        for _ in 0..200 {
            bench.advance(1. / 120., None, 0.);
        }
    }
    let old = bench.dish().unwrap();
    bench.nudge(Vec2::X);
    for _ in 0..180 {
        bench.advance(1. / 120., None, 0.);
    }
    let pan = bench.dish().unwrap();
    assert!(pan.x > old.x && PREP.contains(pan));
    for i in 0..2 {
        let p = bench.sample(i).unwrap().translation - pan;
        assert!(p.y >= 0.002 && p.y < 0.03 && p.x.abs() < HALF.x && p.z.abs() < HALF.z, "{p:?}");
    }
    bench.prepare_pan(object);
    assert!(bench.sample(0).is_none());
}
