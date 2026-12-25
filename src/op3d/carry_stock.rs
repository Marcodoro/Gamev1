//! Physical inventory. Every item has a permanent identity. The destination
//! owns it at dispatch, even if its presentation is still mid-arc.
use super::*;

pub(super) const COUNT: usize = 10;
pub(super) const BOXES: usize = 2 * PER_KIND;
pub(super) const UNITS: usize = BOXES * COUNT;
pub(super) const VIAL_HALF: Vec3 = Vec3::new(0.031, 0.070, 0.031);
const IMPACT_SPEED: f32 = 3.2;
const FLAP_TIME: f32 = 0.18;
const FLIGHT: f32 = 0.115;
const BOUNCE: f32 = 0.09;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(super) enum CrateLidState {
    #[default]
    Closed,
    Opening {
        t: f32,
    },
    Open,
    Closing {
        t: f32,
    },
}

impl CrateLidState {
    pub fn toggle(&mut self) {
        use CrateLidState::*;
        *self = match *self {
            Closed => Opening { t: 0. },
            Opening { t } => Closing { t: 1. - t },
            Open => Closing { t: 0. },
            Closing { t } => Opening { t: 1. - t },
        };
    }

    pub fn tick(&mut self, dt: f32) {
        use CrateLidState::*;
        let advance = dt / FLAP_TIME;
        *self = match *self {
            Opening { t } if t + advance >= 1. => Open,
            Closing { t } if t + advance >= 1. => Closed,
            Opening { t } => Opening { t: t + advance },
            Closing { t } => Closing { t: t + advance },
            rest => rest,
        };
    }

    pub fn amount(self) -> f32 {
        match self {
            Self::Closed => 0.,
            Self::Opening { t } => t,
            Self::Open => 1.,
            Self::Closing { t } => 1. - t,
        }
    }

    pub fn angle(self) -> f32 {
        let t = self.amount();
        let degrees = if t < 0.72 {
            125. * smooth(t / 0.72)
        } else {
            125. - 13. * smooth((t - 0.72) / 0.28)
        };
        degrees.to_radians()
    }
}

impl Supply {
    pub(super) fn of(id: usize) -> Self {
        if id < PER_KIND * COUNT {
            Self::Sed
        } else {
            Self::Coag
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Sed => "SED-X",
            Self::Coag => "COAG-V",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(super) struct Grid(pub [Option<u8>; COUNT]);

impl Grid {
    pub fn count(self) -> usize {
        self.0.iter().flatten().count()
    }
    pub fn first(self) -> Option<usize> {
        self.0.into_iter().flatten().next().map(usize::from)
    }
    pub fn sku(self) -> Option<Supply> {
        self.first().map(Supply::of)
    }
    pub fn free(self) -> Option<usize> {
        self.0.iter().position(Option::is_none)
    }
}

#[derive(Component, Clone, Copy, PartialEq)]
pub(in crate::op3d) struct SupplyCrateData {
    pub(super) sku: Supply,
    pub(super) max_count: usize,
    pub(super) contents: Grid,
    pub(super) lid: CrateLidState,
}

impl SupplyCrateData {
    pub(super) fn full(i: usize) -> Self {
        Self {
            sku: Supply::of(i * COUNT),
            max_count: COUNT,
            contents: Grid(std::array::from_fn(|j| Some((i * COUNT + j) as u8))),
            lid: CrateLidState::Closed,
        }
    }
    pub(super) fn open(self) -> bool {
        self.lid == CrateLidState::Open
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    Box(usize),
    Bay(usize),
    Hands,
    Loose,
    Sold,
}

#[derive(Clone, Copy, Default)]
pub(super) struct HandCradle {
    pub holder: Option<Entity>,
    pub pose: Transform,
    pub contents: Grid,
    pub grip: f32,
}

#[derive(Component)]
pub(in crate::op3d) struct MedicamentProp(usize);
#[derive(Component)]
pub(in crate::op3d) struct CradlePad;
#[derive(Component)]
pub(in crate::op3d) struct Flap(pub(super) usize, pub(super) usize);

#[derive(Clone, Copy)]
struct FlightArc {
    start: Transform,
    orientation: Quat,
    elapsed: f32,
    duration: f32,
}
impl FlightArc {
    fn sample(self, end: Transform) -> Transform {
        let t = (self.elapsed / self.duration).min(1.);
        let mut pose = Transform::from_translation(
            self.start
                .translation
                .lerp(end.translation, 1. - (1. - t).powi(3)),
        )
        .with_rotation(self.orientation);
        pose.translation.y += 4. * 0.115 * t * (1. - t);
        pose
    }
}
#[derive(Clone, Copy)]
struct SettleBounce(f32);

impl SettleBounce {
    fn apply(self, mut pose: Transform) -> Transform {
        let t = (self.0 / BOUNCE).min(1.);
        let wave = (1. - t).powi(2) * (t * std::f32::consts::TAU).cos();
        pose.scale += vec3(0.12, -0.14, 0.12) * wave;
        pose.translation.y += VIAL_HALF.y * (pose.scale.y - 1.);
        pose
    }
}

#[derive(Clone, Copy)]
pub(super) struct Unit {
    pub body: RigidBodyHandle,
    pub place: Place,
    pub cell: usize,
    flight: Option<FlightArc>,
    bounce: Option<SettleBounce>,
}

impl Unit {
    fn new(body: RigidBodyHandle, id: usize) -> Self {
        Self {
            body,
            place: Place::Box(id / COUNT),
            cell: id % COUNT,
            flight: None,
            bounce: None,
        }
    }
    fn tick(&mut self, dt: f32, destination: Quat) {
        if let Some(arc) = &mut self.flight {
            // Moving hands can cross the yaw seam mid-flight. Ease from the
            // last accepted orientation so the chosen arc never reverses.
            let step = (dt / (arc.duration - arc.elapsed).max(1e-6)).min(1.);
            arc.orientation = arc
                .orientation
                .slerp(
                    motion::nearest(arc.orientation, destination),
                    1. - (1. - step).powi(3),
                )
                .normalize();
            arc.elapsed += dt;
            if arc.elapsed >= arc.duration {
                self.bounce = Some(SettleBounce(arc.elapsed - arc.duration));
                self.flight = None;
            }
        } else if let Some(bounce) = &mut self.bounce {
            bounce.0 += dt;
            if bounce.0 >= BOUNCE {
                self.bounce = None;
            }
        }
    }
}

pub(super) fn spawn_units(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    finish: &Handle<StandardMaterial>,
    sim: &mut CargoWorld,
) -> Box<[Unit]> {
    let vials = [Supply::Sed, Supply::Coag].map(|kind| art::vial(kind).finish(meshes));
    (0..UNITS)
        .map(|id| {
            let block = Supply::of(id) == Supply::Coag;
            commands.spawn((
                ChildOf(parent),
                MedicamentProp(id),
                vials[usize::from(block)].clone(),
                MeshMaterial3d(finish.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
                RigidBody::KinematicPositionBased,
                CollisionGroups::from(physics::PROP_GROUPS),
                bevy::light::NotShadowCaster,
            ));
            Unit::new(sim.vial(id, block), id)
        })
        .collect()
}

// The nearest row is filled first, left to right from the player's side.
pub(super) fn cell_offset(cell: usize) -> Vec3 {
    vec3(
        (cell % 5) as f32 * 0.08 - 0.16,
        0.060,
        if cell < 5 { 0.072 } else { -0.072 },
    )
}

impl ShelfSlot {
    pub(super) fn vial_pose(self, cell: usize) -> Transform {
        let p = cell_offset(cell);
        self.parked() * Transform::from_xyz(p.x * 1.35, VIAL_HALF.y - HALF.y, p.z * 1.55)
    }
}

impl CarryState {
    // Retire one pooled identity, including any in-flight visual. New Game
    // restores all IDs through init_units. The caller owns payment.
    pub fn take_street_unit(&mut self) -> bool {
        if self.street_offer() != StreetOffer::Vial {
            return false;
        }
        let Some(id) = self.cradle.contents.first() else {
            return false;
        };
        self.vacate(id);
        let unit = &mut self.units[id];
        unit.place = Place::Sold;
        unit.flight = None;
        unit.bounce = None;
        self.sim.disable(unit.body);
        self.controls = default();
        self.stock_cue = None;
        if self.cradle.contents.first().is_none() {
            self.cradle = default();
        }
        true
    }

    pub(super) fn init_units(&mut self) {
        self.packages = std::array::from_fn(SupplyCrateData::full);
        self.cradle = default();
        self.controls = default();
        for (i, u) in self.units.iter_mut().enumerate() {
            self.sim.disable(u.body);
            *u = Unit::new(u.body, i);
        }
    }

    pub(super) fn pose_at(&self, place: Place, cell: usize) -> Transform {
        match place {
            Place::Box(i) => {
                self.sim.pose(self.items[i].body) * Transform::from_translation(cell_offset(cell))
            }
            Place::Bay(j) => self.slots[j].vial_pose(cell),
            Place::Hands => {
                self.cradle.pose * Transform::from_translation(cell_offset(cell).with_y(0.))
            }
            Place::Loose | Place::Sold => unreachable!("item has no slot"),
        }
    }
    fn unit_pose(&self, u: Unit) -> Transform {
        if u.place == Place::Loose {
            return self.sim.pose(u.body);
        }
        let end = self.pose_at(u.place, u.cell);
        if let Some(arc) = u.flight {
            return arc.sample(end);
        }
        u.bounce.map_or(end, |bounce| bounce.apply(end))
    }
    pub(super) fn grid(&self, place: Place) -> &Grid {
        match place {
            Place::Box(i) => &self.packages[i].contents,
            Place::Bay(j) => &self.slots[j].loose,
            Place::Hands => &self.cradle.contents,
            Place::Loose | Place::Sold => unreachable!(),
        }
    }
    fn grid_mut(&mut self, place: Place) -> &mut Grid {
        match place {
            Place::Box(i) => &mut self.packages[i].contents,
            Place::Bay(j) => &mut self.slots[j].loose,
            Place::Hands => &mut self.cradle.contents,
            Place::Loose | Place::Sold => unreachable!(),
        }
    }
    fn vacate(&mut self, id: usize) {
        let u = self.units[id];
        if u.place != Place::Loose {
            self.grid_mut(u.place).0[u.cell] = None;
        }
    }
    pub(super) fn transfer(&mut self, id: usize, to: Place) -> bool {
        let u = self.units[id];
        if to == u.place || u.place == Place::Sold || matches!(to, Place::Loose | Place::Sold) {
            return false;
        }
        let sku = Supply::of(id);
        let grid = *self.grid(to);
        let Some(cell) = grid.free() else {
            return false;
        };
        if grid.sku().is_some_and(|s| s != sku) {
            return false;
        }
        match to {
            Place::Box(i) if self.packages[i].sku != sku || !self.packages[i].open() => {
                return false;
            }
            Place::Bay(j) if !self.can_stock(j, cell, id) => return false,
            _ => {}
        }
        let start = self.unit_pose(u);
        self.vacate(id);
        self.grid_mut(to).0[cell] = Some(id as u8);
        debug_assert!(self.grid(to).count() <= COUNT);
        if let Place::Bay(j) = to {
            self.sim
                .seat_vial(u.body, self.slots[j].vial_pose(cell).translation);
        } else if self.sim.body(u.body).is_enabled() {
            self.sim.disable(u.body);
        }
        self.units[id] = Unit {
            place: to,
            cell,
            flight: Some(FlightArc {
                start,
                orientation: start.rotation,
                elapsed: 0.,
                duration: if to == Place::Hands { 0.10 } else { FLIGHT },
            }),
            bounce: None,
            ..u
        };
        true
    }

    pub(super) fn can_stock(&self, j: usize, cell: usize, id: usize) -> bool {
        let slot = self.slots[j];
        let at = slot.vial_pose(cell).translation;
        self.installed
            && slot.occupied_by.is_none()
            && self.sim.vial_clear(self.units[id].body, at, at)
    }
    pub(super) fn animate_stock(&mut self, dt: f32) {
        for c in &mut self.packages {
            c.lid.tick(dt);
        }
        for id in 0..self.units.len() {
            let u = &self.units[id];
            if u.flight.is_some() {
                let to = self.pose_at(u.place, u.cell);
                self.units[id].tick(dt, to.rotation);
            } else if u.bounce.is_some() {
                self.units[id].tick(dt, Quat::IDENTITY);
            }
        }
        self.controls.tick(dt);
    }

    pub(super) fn clear_bays(&mut self) {
        for id in 0..UNITS {
            let u = self.units[id];
            if let Place::Bay(_) = u.place {
                self.vacate(id);
                self.units[id] = Unit {
                    place: Place::Loose,
                    flight: None,
                    bounce: None,
                    ..u
                };
                self.sim.release(u.body, Vec3::ZERO, Vec3::ZERO);
            }
        }
    }

    pub(super) fn loose_near(&self, min: Vec3, max: Vec3) -> bool {
        self.units.iter().any(|u| {
            if u.place != Place::Loose {
                return false;
            }
            let p = self.sim.body(u.body).translation();
            p.distance(p.clamp(min, max)) < VIAL_HALF.length() + 0.02
        })
    }

    // Reject sites behind a wall, even when the box hits a corner upside down.
    // The usual case uses the ten lanes above the mouth. The small concentric
    // search is only for a blocked outlet or a crowded pile.
    fn outlet(&self, id: usize, origin: Vec3, desired: Vec3) -> Option<Vec3> {
        let h = self.units[id].body;
        let ok = |p| self.sim.vial_clear(h, p, p) && self.sim.approach_clear(origin, p);
        if ok(desired) {
            return Some(desired);
        }
        for layer in [0., 0.17, -0.17, 0.34, -0.34, 0.51, -0.51] {
            for radius in [0.09, 0.18, 0.27, 0.36, 0.45, 0.54, 0.63] {
                for step in 0..12 {
                    let phi = ((step + id) % 12) as f32 * std::f32::consts::TAU / 12.;
                    let (x, z) = phi.sin_cos();
                    let p = origin + vec3(radius * x, layer, radius * z);
                    if ok(p) {
                        return Some(p);
                    }
                }
            }
        }
        None
    }

    fn loose(&mut self, id: usize, at: Vec3, v: Vec3) {
        let u = self.units[id];
        let k = id as f32;
        self.vacate(id);
        self.units[id] = Unit {
            place: Place::Loose,
            flight: None,
            bounce: None,
            ..u
        };
        self.sim
            .launch_vial(u.body, at, v, vec3(3.6 * k.cos(), 1.7, 4.5 * k.sin()));
    }

    pub(super) fn pour(&mut self, id: usize, frame: GripFrame) -> bool {
        let u = self.units[id];
        let (origin, want) = match u.place {
            Place::Box(i) => {
                let t = self.sim.pose(self.items[i].body);
                (
                    t.translation,
                    t.transform_point(vec3(cell_offset(u.cell).x, 0.28, -0.105)),
                )
            }
            Place::Hands => {
                let t = self.cradle.pose;
                (t.translation, t.transform_point(vec3(0., 0.055, -0.19)))
            }
            _ => return false,
        };
        let Some(p) = self.outlet(id, origin, want) else {
            return false;
        };
        let aim = frame.forward.with_y(frame.forward.y.max(-0.2));
        self.loose(id, p, frame.velocity * 0.2 + aim * 2.15 + Vec3::Y * 0.78);
        true
    }

    pub(super) fn release_hands(&mut self, launch: Vec3) {
        let t = self.cradle.pose;
        for id in self
            .cradle
            .contents
            .0
            .into_iter()
            .flatten()
            .map(usize::from)
        {
            let p = cell_offset(self.units[id].cell).with_y(0.);
            let want = t.transform_point(p);
            if let Some(at) = self.outlet(id, t.translation, want) {
                let scatter = t.rotation * p * if launch.length() > 2. { 2.1 } else { 0.6 };
                self.loose(id, at, launch + scatter);
            }
        }
        // If a pile entirely encloses the cradle, keep ownership until the
        // next safe solve rather than deleting an item or spawning in a wall.
        if self.cradle.contents.first().is_none() {
            self.cradle = default();
        }
    }

    fn spill(&mut self, i: usize) -> usize {
        let h = self.items[i].body;
        let t = self.sim.pose(h);
        let inherited = self.sim.body(h).linvel().clamp_length_max(2.) * 0.45;
        let up = t.rotation * Vec3::Y;
        let mut count = 0;
        for id in self.packages[i]
            .contents
            .0
            .into_iter()
            .flatten()
            .map(usize::from)
        {
            let p = cell_offset(self.units[id].cell).with_y(0.);
            let want = t.transform_point(p.with_y(0.264));
            if let Some(at) = self.outlet(id, t.translation, want) {
                let v = inherited + up * 1.35 + Vec3::Y * 0.62 + t.rotation * p * 5.8;
                self.loose(id, at, v);
                count += 1;
            }
        }
        debug_assert!(count <= COUNT && self.cradle.contents.count() <= COUNT);
        count
    }

    pub(super) fn physics_step(&mut self, events: &mut MessageWriter<CarryJuiceEvent>) {
        // Sample immediately around each solver step. A fast fly-by, a slow
        // scrape, or an impact while closed cannot trigger a delayed spill.
        let mut incoming = [false; BOXES];
        for (i, fast) in incoming.iter_mut().enumerate() {
            let c = self.packages[i];
            if !c.open() || c.contents.first().is_none() {
                continue;
            }
            let b = self.sim.body(self.items[i].body);
            if b.is_enabled()
                && b.is_dynamic()
                && b.linvel().length_squared() >= IMPACT_SPEED * IMPACT_SPEED
                && !self.sim.impact(self.items[i].body)
            {
                *fast = true;
            }
        }
        self.sim.step();
        for (i, fast) in incoming.into_iter().enumerate() {
            if !fast {
                continue;
            }
            let body = self.items[i].body;
            if self.sim.impact(body) {
                let n = self.spill(i);
                if n > 0 {
                    events.write(CarryJuiceEvent::Spill(self.items[i].entity, n));
                }
            }
        }
    }
}

#[expect(clippy::type_complexity, reason = "Disjoint flap and item mirrors")]
pub(in crate::op3d) fn present(
    hand: Res<CarryState>,
    rig: Res<super::super::Rig>,
    mut pad: Single<
        (&mut Transform, &mut Visibility),
        (With<CradlePad>, Without<Flap>, Without<MedicamentProp>),
    >,
    mut flaps: Query<(&Flap, &mut Transform)>,
    mut items: Query<
        (
            &MedicamentProp,
            &mut Transform,
            &mut Visibility,
            &mut RigidBody,
            &mut CollisionGroups,
        ),
        Without<Flap>,
    >,
) {
    let inside = rig.room == super::super::Room3d::ClinicHub;
    let in_hands = inside && hand.cradle.holder.is_some();
    pad.1.set_if_neq(if in_hands {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if in_hands {
        pad.0.set_if_neq(hand.cradle.pose);
    }
    for (Flap(i, j), mut local) in &mut flaps {
        local.set_if_neq(art::hinge(*j, hand.packages[*i].lid.angle()));
    }
    for (MedicamentProp(id), mut pose, mut vis, mut body, mut groups) in &mut items {
        let unit = hand.units[*id];
        let visible = inside
            && match unit.place {
                Place::Sold => false,
                Place::Box(i) => {
                    hand.sim.body(hand.items[i].body).is_enabled()
                        && (hand.packages[i].lid != CrateLidState::Closed || unit.flight.is_some())
                }
                _ => true,
            };
        vis.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        groups.set_if_neq(CollisionGroups::from(physics::groups(
            unit.place == Place::Loose,
        )));
        body.set_if_neq(if unit.place == Place::Loose {
            RigidBody::Dynamic
        } else {
            RigidBody::KinematicPositionBased
        });
        if visible {
            pose.set_if_neq(hand.unit_pose(unit));
        }
    }
}
