//! Local hand ownership, bounded parcel pool and visual mirrors.
//! The cargo world advances independently of the KCC and instrument worlds.
use super::{
    Mode,
    clinic_fps::{FirstPersonController, LocalView, PlayerMovementState},
    clinic_hub::ClinicState,
    clinic_world::{self as world, ClinicPropAnchor, InteractableKind},
    desk_props::{DeskItem, DeskProp, ITEMS as DESK_ITEMS},
    dev,
    hospital_doors::{self as doors, HospitalDoors},
};
use crate::economy::OwnedUpgrades;
use bevy::prelude::*;
use bevy_rapier3d::{
    prelude::{CollisionGroups, RigidBody},
    rapier::prelude::RigidBodyHandle,
};
use std::fmt::Write;

#[path = "carry_art.rs"]
mod art;
#[path = "carry_physics.rs"]
mod physics;
pub(super) use physics::BOARD_TOPS;
use physics::CargoWorld;
#[path = "carry_motion.rs"]
mod motion;
pub(super) use motion::CarryVisuals;
use motion::{GripFrame, mix, smooth};
#[cfg(test)]
#[path = "carry_tests.rs"]
mod tests;

#[path = "carry_controls.rs"]
mod controls;
#[path = "carry_install.rs"]
mod install;
const STEP_CLEAR: &str = "STEP FORWARD FROM BACK WALL TO INSTALL RACK";
#[path = "carry_stock.rs"]
mod stock;
use stock::*;
pub(super) use stock::{CradlePad, Flap, MedicamentProp, present};

// Typed notifications are downstream of accepted actions. Receivers never
// own inventory, drive the solver, or replay a transfer.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub(super) enum CarryJuiceEvent {
    Flaps(Entity, bool),
    Gather(Entity, usize),
    Scoop(Entity, usize),
    Stock(usize),
    Pour(usize),
    Spill(Entity, usize),
    ReleaseHands(Entity, Release),
}
const PER_KIND: usize = 8;
// Preserve the two stock ranges and the last carton slot. Desk props share
// grip and collision code, never SKU storage or delivery slots.
const CAP: usize = BOXES + DESK_ITEMS.len() + 1;

fn desk_item(index: usize) -> Option<&'static DeskItem> {
    DESK_ITEMS.get(index.checked_sub(BOXES)?)
}

pub(super) const BAY_COLUMNS: usize = 3;
const SLOTS: usize = BAY_COLUMNS * (BOARD_TOPS.len() - 1);
const HALF: Vec3 = Vec3::new(0.236, 0.158, 0.185);
const MAX_STRETCH: f32 = 2.2;
const CARTON_SPAWN: Vec3 = Vec3::new(3.42, 0.20, 10.43);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum DevAction {
    SpawnSed,
    SpawnCoag,
    ToggleShelves,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Supply {
    Sed,
    Coag,
}

// Ergonomics are independent of inventory. New grips can share the same
// ownership and collision rules and supply their own local contact frames.
#[derive(Clone, Copy)]
enum GripStyle {
    TwoHandedCrate,
    HandCradle,
}

#[derive(Clone, Copy)]
struct CarryProfile {
    grip_style: GripStyle,
    hold_local_offset: Vec3,
    left_hand_local: Transform,
    right_hand_local: Transform,
    pickup_duration: f32,
    mass_feel: f32,
    sway_scale: f32,
    toss_speed: f32,
    toss_up_boost: f32,
    toss_spin: Vec3,
}

impl CarryProfile {
    fn cradle() -> Self {
        let grip = |side: f32| {
            Transform::from_xyz(side * 0.184, -0.047, 0.042).with_rotation(
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 + 0.38)
                    * Quat::from_rotation_y(side * 0.45),
            )
        };
        Self {
            grip_style: GripStyle::HandCradle,
            hold_local_offset: vec3(0., -0.375, -0.595),
            left_hand_local: grip(-1.),
            right_hand_local: grip(1.),
            pickup_duration: 0.1,
            mass_feel: 0.76,
            sway_scale: 0.82,
            toss_speed: 5.7,
            toss_up_boost: 1.55,
            toss_spin: Vec3::ZERO,
        }
    }
    fn package(carton: bool) -> Self {
        let grip = |side: f32| {
            let (y, z) = if carton {
                (-0.05, 0.07)
            } else {
                (0.024, 0.090)
            };
            Transform::from_xyz(side * HALF.x, y, z)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 + 0.32))
        };
        Self {
            grip_style: GripStyle::TwoHandedCrate,
            hold_local_offset: vec3(0., -0.420, -0.682),
            left_hand_local: grip(-1.),
            right_hand_local: grip(1.),
            pickup_duration: if carton { 0.125 } else { 0.140 },
            mass_feel: if carton { 0.78 } else { 1. },
            sway_scale: if carton { 0.75 } else { 1. },
            toss_speed: if carton { 7.3 } else { 6. },
            toss_up_boost: 1.55,
            toss_spin: vec3(-2.1, 0.64, 0.4),
        }
    }
}

#[derive(Component, Clone, Copy)]
pub(super) struct CarryableProp {
    item_label: &'static str,
    can_rack_on_shelf: bool,
    half: Vec3,
    profile: CarryProfile,
}
impl CarryableProp {
    fn desk(item: &DeskItem) -> Self {
        let half = item.half;
        let grip = |side: f32| {
            Transform::from_xyz(side * half.x.max(0.055), -half.y * 0.18, half.z * 0.28)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 + 0.32))
        };
        let weight = item.mass.clamp(0.25, 2.);
        Self {
            item_label: item.label,
            can_rack_on_shelf: false,
            half,
            profile: CarryProfile {
                hold_local_offset: vec3(0., -0.31 - half.y * 0.65, -0.50 - half.z),
                left_hand_local: grip(-1.),
                right_hand_local: grip(1.),
                mass_feel: 0.70 + 0.24 * weight,
                toss_speed: 7.7 - 0.85 * weight,
                toss_spin: vec3(-4.2, 1.15, 2.4) / (0.8 + weight * 0.5),
                ..CarryProfile::package(true)
            },
        }
    }

    fn new(data: Option<SupplyCrateData>) -> Self {
        Self {
            item_label: match data.map(|s| s.sku) {
                Some(Supply::Sed) => "SED-X CRATE",
                Some(Supply::Coag) => "COAG-V CRATE",
                None => "EMPTY CARTON",
            },
            can_rack_on_shelf: data.is_some(),
            half: HALF,
            profile: CarryProfile::package(data.is_none()),
        }
    }
}

const RACK_TIME: f32 = 0.16;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Release {
    Drop,
    Toss,
}

impl Release {
    fn duration(self) -> f32 {
        match self {
            Self::Drop => 0.08,
            Self::Toss => 0.07,
        }
    }
    fn launch(self, p: CarryProfile, frame: GripFrame) -> (Vec3, Vec3) {
        match self {
            Self::Drop => ((frame.velocity * 0.23).clamp_length_max(1.35), Vec3::ZERO),
            Self::Toss => (
                frame.velocity + frame.forward * p.toss_speed + Vec3::Y * p.toss_up_boost,
                frame.root.rotation * p.toss_spin,
            ),
        }
    }
}

// One authoritative state per pooled parcel. Its ECS mirror exposes the
// transition for observers. A future host can map holder entities to peers.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(super) enum PropCarryState {
    FreeDynamic,
    PickupPull {
        holder: Entity,
        elapsed: f32,
        duration: f32,
        start_world_pos: Vec3,
        start_world_rot: Quat,
        from_shelf: bool,
    },
    Held {
        holder: Entity,
    },
    Releasing {
        holder: Entity,
        kind: Release,
        elapsed: f32,
    },
    RackSlide {
        holder: Entity,
        target_rack: ClinicPropAnchor,
        slot: usize,
        elapsed: f32,
        start: Transform,
    },
    Racked {
        rack: ClinicPropAnchor,
        slot: usize,
    },
}

impl PropCarryState {
    fn holder(self) -> Option<Entity> {
        match self {
            Self::PickupPull { holder, .. }
            | Self::Held { holder }
            | Self::Releasing { holder, .. }
            | Self::RackSlide { holder, .. } => Some(holder),
            Self::Racked { .. } | Self::FreeDynamic => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ShelfSlot {
    seat: Vec3,
    occupied_by: Option<Entity>,
    loose: Grid,
}
impl ShelfSlot {
    fn new(index: usize) -> Self {
        let width = world::SECRET_RACK.size().x / BAY_COLUMNS as f32;
        let x = world::SECRET_RACK.min.x + width * ((index % BAY_COLUMNS) as f32 + 0.5);
        let y = BOARD_TOPS[index / BAY_COLUMNS] + HALF.y + 0.004;
        Self {
            seat: vec3(x, y, world::SECRET_RACK.center().z),
            occupied_by: None,
            loose: default(),
        }
    }
    fn entry(self) -> Transform {
        self.parked()
            .with_translation(self.mouth() + vec3(0., 0.04, -0.28))
    }
    fn parked(self) -> Transform {
        // The label faces the aisle (-Z). A straight approach is +Z.
        Transform::from_translation(self.seat)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
    }
    fn mouth(self) -> Vec3 {
        self.seat.with_z(world::SECRET_RACK.min.z - 0.025)
    }
}
#[derive(Component)]
pub(super) struct SlotCue(usize);

#[derive(Copy, Clone)]
struct Parcel {
    entity: Entity,
    prop: CarryableProp,
    body: RigidBodyHandle,
    state: PropCarryState,
}

#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub(super) enum Prompt {
    #[default]
    None,
    Grab(&'static str, Option<usize>),
    PickUp(&'static str),
    Pluck(&'static str),
    Inventory(controls::Readout),
    Warning(&'static str),
    HoldDrop(usize, usize),
    Holding {
        rack: bool,
    },
    Seating,
    Push,
    Obstructed,
}
impl Prompt {
    // When carrying through a door, retain its E label beside the hand controls.
    pub fn write(self, s: &mut String, hit: Option<InteractableKind>) -> bool {
        match self {
            Self::None => return false,
            Self::Pluck(sku) => {
                let _ = write!(s, "[F] TAKE {sku}");
            }
            Self::Inventory(data) => return data.write(s, hit),
            Self::Warning(reason) => s.push_str(reason),
            Self::HoldDrop(n, step) => {
                let _ = write!(s, "[HOLD F] DROP STACK ({n}/{COUNT})  [");
                for j in 0..10 {
                    s.push(if j < step { '#' } else { '-' });
                }
                s.push(']');
            }
            Self::PickUp(label) => {
                let _ = write!(s, "[F] PICK UP {label}");
            }
            Self::Grab(label, count) => {
                let _ = write!(s, "[F] GRAB {label}");
                if let Some(n) = count {
                    let _ = write!(s, " ({n}/{COUNT})");
                }
            }
            Self::Holding { rack } => {
                s.push_str("[F] DROP    [RMB] TOSS");
                if rack {
                    s.push_str("    [E] RACK ON SHELF");
                } else if hit.is_some() {
                    s.push_str("    ");
                    return false;
                }
            }
            Self::Obstructed => {
                if hit.is_some() {
                    return false;
                }
                s.push_str(STEP_CLEAR);
            }
            Self::Push => return false,
            Self::Seating => s.push_str("RACKING    [F] DROP"),
        }
        true
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StreetOffer {
    Vial,
    Crate,
    Empty,
}

#[derive(Resource)]
pub(super) struct CarryState {
    sim: CargoWorld,
    items: [Parcel; CAP],
    slots: [ShelfSlot; SLOTS],
    packages: [SupplyCrateData; BOXES],
    units: Box<[Unit]>,
    cradle: HandCradle,
    controls: controls::Controls,
    stock_cue: Option<usize>,
    held: Option<usize>,
    extension: f32,
    queued_toss: bool,
    aim: Option<usize>,
    pub prompt: Prompt,
    clock: f32,
    generation: u64,
    preview: Option<bool>,
    installed: bool,
    pending: bool,
    purchase: bool,
}

pub(super) fn equipment(owned: OwnedUpgrades, hand: Option<&CarryState>) -> OwnedUpgrades {
    hand.map_or(owned, |h| {
        owned.with_prop(ClinicPropAnchor::SecretShelves, h.installed)
    })
}

impl CarryState {
    pub fn street_offer(&self) -> StreetOffer {
        if self.cradle.holder.is_some() && self.cradle.contents.first().is_some() {
            StreetOffer::Vial
        } else if self.held.is_some_and(|i| i < BOXES) {
            StreetOffer::Crate
        } else {
            StreetOffer::Empty
        }
    }
    pub fn chair_base(&self) -> Vec3 {
        self.sim.chair_base()
    }
    pub fn carrying(&self) -> bool {
        self.held.is_some() || self.cradle.holder.is_some()
    }
    pub fn rack_targeted(&self) -> bool {
        self.controls.use_e
            || self.held.is_some_and(|i| {
                self.aim.is_some()
                    || matches!(self.items[i].state, PropCarryState::RackSlide { .. })
            })
    }

    fn reset(&mut self, generation: u64) {
        self.sim.reset_chair();
        self.generation = generation;
        self.preview = None;
        self.purchase = false;
        self.installed = false;
        self.pending = false;
        self.clock = 0.;
        self.slots = std::array::from_fn(ShelfSlot::new);
        self.init_units();
        self.release();
        for p in &mut self.items {
            p.state = PropCarryState::FreeDynamic;
            self.sim.disable(p.body);
        }
        for (i, item) in DESK_ITEMS.iter().enumerate() {
            self.sim
                .place_asleep(self.items[BOXES + i].body, item.center);
        }
        for (i, p) in [
            (0, delivery(0)),
            (PER_KIND, delivery(1)),
            (CAP - 1, CARTON_SPAWN),
        ] {
            self.sim.place(self.items[i].body, p);
        }
    }

    fn spawn_outside(&mut self, sku: Supply) -> bool {
        let start = match sku {
            Supply::Sed => 0,
            Supply::Coag => PER_KIND,
        };
        let Some(parcel) = self.items[start..start + PER_KIND]
            .iter()
            .find(|p| !self.sim.body(p.body).is_enabled())
        else {
            return false;
        };
        // Six columns of boxes. Keep enough space even after another F9
        // press in the same paused view, before the next broad-phase update.
        let Some(at) = (0..18).map(delivery).find(|at| {
            !self.loose_near(*at - HALF, *at + HALF)
                && self.items.iter().all(|p| {
                    let b = self.sim.body(p.body);
                    !b.is_enabled()
                        || (b.translation() - *at)
                            .abs()
                            .cmpgt(
                                HALF + Mat3::from_quat(*b.rotation()).abs() * p.prop.half
                                    + Vec3::splat(0.04),
                            )
                            .any()
                })
        }) else {
            return false;
        };
        self.sim.place(parcel.body, at);
        true
    }

    fn release(&mut self) {
        self.controls = default();
        self.stock_cue = None;
        if self.cradle.holder.is_some() {
            self.release_hands(Vec3::ZERO);
        }
        self.detach(Vec3::ZERO, Vec3::ZERO);
    }

    fn detach(&mut self, velocity: Vec3, spin: Vec3) {
        if let Some(i) = self.held.take() {
            self.sim.release(self.items[i].body, velocity, spin);
            self.items[i].state = PropCarryState::FreeDynamic;
        }
        self.aim = None;
        self.prompt = Prompt::None;
    }

    fn take(&mut self, index: usize, holder: Entity, profile: CarryProfile) {
        let p = self.items[index];
        let from_shelf = match p.state {
            PropCarryState::Racked { slot, .. } => {
                self.slots[slot].occupied_by = None;
                true
            }
            PropCarryState::FreeDynamic => false,
            _ => return,
        };
        let start = self.sim.pose(p.body);
        self.sim.lock(p.body, start);
        self.items[index].state = PropCarryState::PickupPull {
            holder,
            elapsed: 0.,
            duration: profile.pickup_duration,
            start_world_pos: start.translation,
            start_world_rot: start.rotation,
            from_shelf,
        };
        self.queued_toss = false;
        self.extension = 1.;
        self.held = Some(index);
        self.aim = None;
    }

    fn shelves(&mut self, want: bool, player: Vec3) {
        // Never materialise an upright inside the doctor or a loose pile.
        self.pending = false;
        if want == self.installed {
            return;
        }
        if !want {
            self.clear_bays();
            for slot in &mut self.slots {
                slot.occupied_by = None;
            }
            for item in &mut self.items {
                if matches!(item.state, PropCarryState::Racked { .. }) {
                    self.sim.release(item.body, Vec3::ZERO, Vec3::ZERO);
                    item.state = PropCarryState::FreeDynamic;
                }
            }
        } else {
            if !self.make_room_for_rack(player) {
                self.pending = true;
                return;
            }
        }
        self.installed = want;
        self.aim = None;
    }

    // Only tidy misplaced office clutter on the day sheet. Keep live piles,
    // cargo in doorways and occupied worktops under the ordinary safety guard.
    fn tidy_desk_thresholds(&mut self) {
        for (n, item) in DESK_ITEMS.iter().enumerate() {
            let parcel = self.items[BOXES + n];
            if parcel.state != PropCarryState::FreeDynamic {
                continue;
            }
            let pos = self.sim.body(parcel.body).translation();
            let at_door = doors::PORTALS.iter().any(|door| {
                let b = door.opening();
                pos.distance(pos.clamp(b.min, b.max)) < item.half.length() + 0.08
            });
            if at_door
                && self
                    .sim
                    .clear(parcel.body, Transform::from_translation(item.center))
            {
                self.sim.place_asleep(parcel.body, item.center);
            }
        }
    }

    pub fn reset_clear_doors(&self, doors: &mut HospitalDoors) {
        // Persistent cargo can straddle a doorway when a shift ends.
        for door in &mut doors.0 {
            door.open = false;
        }
        self.guard_doors(doors);
        for door in &mut doors.0 {
            if !door.open {
                *door = default();
            }
        }
    }

    pub fn guard_doors(&self, doors: &mut HospitalDoors) {
        for (i, portal) in doors::PORTALS.iter().enumerate() {
            if doors.0[i].open || doors.amount(i) == 0. {
                continue;
            }
            let bounds = portal.opening();
            if self.loose_near(bounds.min, bounds.max)
                || self.items.iter().any(|p| {
                    let b = self.sim.body(p.body);
                    let pos = b.translation();
                    b.is_enabled()
                        && pos.distance(pos.clamp(bounds.min, bounds.max))
                            < p.prop.half.length() + 0.08
                })
            {
                doors.0[i].open = true;
            }
        }
    }
}

fn delivery(i: usize) -> Vec3 {
    vec3(
        -0.80 + 0.65 * (i % 3) as f32,
        0.22 + 0.45 * (i / 6) as f32,
        10.38 + 0.54 * ((i / 3) % 2) as f32,
    )
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
) {
    let finish = mats.add(StandardMaterial {
        perceptual_roughness: super::style::MATTE,
        ..default()
    });
    let models =
        [Some(Supply::Sed), Some(Supply::Coag), None].map(|s| art::package(s).finish(meshes));
    let flaps = [Supply::Sed, Supply::Coag]
        .map(|sku| std::array::from_fn::<_, 4, _>(|j| art::flap(j, sku).finish(meshes)));
    commands.spawn((
        ChildOf(parent),
        CradlePad,
        art::cradle().finish(meshes),
        MeshMaterial3d(finish.clone()),
        Transform::IDENTITY,
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
    ));
    let mut sim = CargoWorld::new();
    let items = std::array::from_fn(|i| {
        let k = if i < PER_KIND {
            0
        } else if i < 2 * PER_KIND {
            1
        } else {
            2
        };
        let sku = [Some(Supply::Sed), Some(Supply::Coag), None][k];
        let data = sku.map(|_| SupplyCrateData::full(i));
        let desk = desk_item(i);
        let prop = desk.map_or_else(|| CarryableProp::new(data), CarryableProp::desk);
        let mut entity = commands.spawn((
            ChildOf(parent),
            Name::new(prop.item_label),
            prop,
            PropCarryState::FreeDynamic,
            Transform::IDENTITY,
            Visibility::Hidden,
            RigidBody::Dynamic,
            CollisionGroups::from(physics::PROP_GROUPS),
        ));
        if desk.is_some() {
            // GLB children are attached once by the office model loader.
            entity.insert(DeskProp(i - BOXES));
        } else {
            entity.insert((models[k].clone(), MeshMaterial3d(finish.clone())));
        }
        if let Some(data) = data {
            entity.insert(data);
            entity.with_children(|root| {
                for (j, mesh) in flaps[k].iter().enumerate() {
                    root.spawn((
                        Flap(i, j),
                        mesh.clone(),
                        MeshMaterial3d(finish.clone()),
                        art::hinge(j, 0.),
                        bevy::light::NotShadowCaster,
                    ));
                }
            });
        }
        let body = sim.parcel(i, if sku.is_some() { 1.4 } else { 0.44 });
        Parcel {
            entity: entity.id(),
            prop,
            state: PropCarryState::FreeDynamic,
            body,
        }
    });
    let slots = std::array::from_fn(ShelfSlot::new);
    let marker = art::frame().finish(meshes);
    for (i, slot) in slots.iter().enumerate() {
        commands.spawn((
            ChildOf(parent),
            SlotCue(i),
            marker.clone(),
            MeshMaterial3d(finish.clone()),
            Transform::from_translation(slot.mouth()),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
    }
    let mut state = CarryState {
        units: spawn_units(commands, parent, meshes, &finish, &mut sim),
        packages: std::array::from_fn(SupplyCrateData::full),
        controls: default(),
        stock_cue: None,
        cradle: default(),
        sim,
        items,
        slots,
        held: None,
        extension: 1.,
        queued_toss: false,
        aim: None,
        clock: 0.,
        generation: 0,
        preview: None,
        installed: false,
        pending: false,
        purchase: false,
        prompt: default(),
    };
    state.reset(0);
    commands.insert_resource(state);
    commands.insert_resource(CarryVisuals::default());
}

// Purchases persist in Career. F9 only changes an overlay on that ownership.
// A session spans patient changes, day rollover and parked dev procedures.
pub(super) fn prepare(
    mut state: ResMut<CarryState>,
    mut visuals: ResMut<CarryVisuals>,
    mode: Res<Mode>,
    view: Res<LocalView>,
    mut panel: ResMut<dev::Panel>,
    mut hub: ResMut<ClinicState>,
    player: Single<&Transform, With<FirstPersonController>>,
) {
    let hand = &mut *state;
    if mode.generation != hand.generation {
        hand.reset(mode.generation);
        *visuals = default();
    }
    if !view.show_body() || !mode.playing() || panel.blocking() {
        hand.release();
        *visuals = default();
    }
    if hub.day_complete() {
        hand.tidy_desk_thresholds();
    }
    let bought = ClinicPropAnchor::SecretShelves.owned(hub.owned());
    if hand.purchase != bought {
        hand.purchase = bought;
        hand.preview = None;
    }
    if panel.carry_request.is_some() {
        match panel.carry_request.take() {
            Some(DevAction::ToggleShelves) => hand.preview = Some(!hand.preview.unwrap_or(bought)),
            Some(action) => {
                if !hand.spawn_outside(if action == DevAction::SpawnSed {
                    Supply::Sed
                } else {
                    Supply::Coag
                }) {
                    hub.report("DELIVERY FULL");
                }
            }
            None => {}
        }
    }
    let pending = hand.pending;
    hand.shelves(hand.preview.unwrap_or(bought), player.translation);
    if !pending && hand.pending {
        hub.report(STEP_CLEAR);
    }
    if pending && hand.installed {
        hub.report("STORAGE RACKS FITTED");
    }
}

impl CarryState {
    fn slot_under_ray(&self, eye: Vec3, dir: Vec3, limit: f32) -> Option<usize> {
        if !self.installed || dir.z < 0.05 {
            return None;
        }
        let mouth = self.slots[0].mouth();
        let depth = (mouth.z - eye.z) / dir.z;
        if !(0.0..=limit).contains(&depth) {
            return None;
        }
        let p = eye + dir * depth;
        self.slots.iter().position(|s| {
            let d = (p - s.mouth()).abs();
            d.x < 0.357 && d.y < 0.27
        })
    }

    // The rack mouth is approached outside the lip. Always lift the load
    // out of the bay before rotating it to face the holder.
    fn rack_path(&self, h: RigidBodyHandle, slot: ShelfSlot) -> bool {
        let entry = slot.entry();
        self.sim.segment_clear(h, entry.translation, slot.parked())
    }

    fn request(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
        holder: Entity,
    ) {
        use PropCarryState::*;
        let i = self.held.unwrap();
        let item = self.items[i];
        if item.state.holder() != Some(holder) {
            self.release();
            return;
        }
        let drop = keys.just_pressed(KeyCode::KeyF);
        if matches!(item.state, Releasing { .. }) {
            return;
        }
        if !drop
            && mouse.just_pressed(MouseButton::Right)
            && matches!(item.state, PickupPull { .. })
        {
            self.queued_toss = true;
            return;
        }
        if drop
            || (matches!(item.state, Held { .. })
                && (self.queued_toss || mouse.just_pressed(MouseButton::Right)))
        {
            if !matches!(item.state, Held { .. }) {
                // Don't pull a distant or partly seated load back through a shelf.
                self.release();
                return;
            }
            self.items[i].state = Releasing {
                holder,
                kind: if drop { Release::Drop } else { Release::Toss },
                elapsed: 0.,
            };
        } else if keys.just_pressed(KeyCode::KeyE)
            && matches!(item.state, Held { .. })
            && let Some(slot) = self.aim
        {
            self.items[i].state = RackSlide {
                holder,
                target_rack: ClinicPropAnchor::SecretShelves,
                slot,
                elapsed: 0.,
                start: self.sim.pose(item.body),
            };
        }
    }

    fn advance(
        &mut self,
        profile: CarryProfile,
        frame: GripFrame,
        goal: Transform,
        dt: f32,
        visuals: &mut CarryVisuals,
    ) {
        use PropCarryState::*;
        let i = self.held.unwrap();
        let item = self.items[i];
        let h = item.body;
        let old = self.sim.pose(h);
        let mut weight = 1.;
        let mut desired = goal;
        let chest = frame.root.translation + Vec3::Y * profile.hold_local_offset.y;
        let mut launch = None;
        if let Releasing { kind, elapsed, .. } = item.state {
            let t = ((elapsed + dt) / kind.duration()).min(1.);
            let push = match kind {
                Release::Drop => vec3(0., -0.085, -0.05) * smooth(t),
                Release::Toss => {
                    vec3(0., 0.035, -0.156) * smooth(t)
                        + vec3(0., -0.02, 0.06) * (std::f32::consts::PI * t).sin()
                }
            };
            desired.translation += frame.root.rotation * push;
            if t >= 1. {
                launch = Some(kind.launch(profile, frame));
            }
        }
        // Never allow a camera teleport to whisk cargo across the building.
        if !matches!(item.state, PickupPull { .. } | RackSlide { .. })
            && old.translation.distance(goal.translation) > MAX_STRETCH
        {
            self.release();
            return;
        }
        let tucked = self.sim.tuck(h, chest, desired, &mut self.extension, dt);
        let mut pose = tucked.unwrap_or(old);
        let next = match item.state {
            PickupPull {
                holder,
                elapsed,
                duration,
                start_world_pos,
                start_world_rot,
                from_shelf,
            } => {
                let elapsed = elapsed + dt;
                let t = (elapsed / duration).min(1.);
                let start =
                    Transform::from_translation(start_world_pos).with_rotation(start_world_rot);
                let mut candidate;
                if from_shelf && t < 0.38 {
                    let u = smooth(t / 0.38);
                    candidate = start;
                    candidate.translation += vec3(0., 0.044 * smooth(u * 3.), -0.47 * u);
                } else {
                    let (origin, u) = if from_shelf {
                        (
                            start.with_translation(start.translation + vec3(0., 0.044, -0.47)),
                            (t - 0.38) / 0.62,
                        )
                    } else {
                        (start, t)
                    };
                    let ease = 1. - (1. - u).powi(3);
                    // Ease the remaining angle from the last accepted pose.
                    // Re-selecting a hemisphere relative to the original
                    // pickup each frame would reverse mid-arc at +/- PI.
                    let interval = if from_shelf {
                        duration * 0.62
                    } else {
                        duration
                    };
                    let prior = (u - dt / interval).max(0.);
                    let fraction = 1. - ((1. - u) / (1. - prior).max(1e-6)).powi(3);
                    candidate = mix(old, pose, fraction);
                    candidate.translation = origin.translation.lerp(pose.translation, ease);
                    candidate.translation.y += 0.095 * 4. * ease * (1. - ease);
                }
                if self.sim.pull_clear(h, candidate) {
                    pose = candidate;
                } else {
                    // A long pickup may pass the edge of a table. Lift away
                    // from the support before trying to come across it.
                    let lift = old.with_translation(old.translation + Vec3::Y * 0.055);
                    pose = if !from_shelf && t < 1. && self.sim.pull_clear(h, lift) {
                        lift
                    } else {
                        old
                    };
                }
                weight = smooth(t * 1.65)
                    * (1. - smooth((pose.translation.distance(chest) - 0.84) / 0.45));
                if t >= 1.
                    && tucked
                        .is_some_and(|target| pose.translation.distance(target.translation) < 0.003)
                {
                    weight = 1.;
                    Held { holder }
                } else if elapsed >= duration + 0.12 {
                    self.release();
                    return;
                } else {
                    PickupPull {
                        holder,
                        elapsed,
                        duration,
                        start_world_pos,
                        start_world_rot,
                        from_shelf,
                    }
                }
            }
            Held { holder } => Held { holder },
            Releasing {
                holder,
                kind,
                elapsed,
            } => Releasing {
                holder,
                kind,
                elapsed: elapsed + dt,
            },
            RackSlide {
                holder,
                target_rack,
                slot,
                elapsed,
                start,
            } => {
                let bay = self.slots[slot];
                let elapsed = elapsed + dt;
                let t = (elapsed / RACK_TIME).min(1.);
                let entry = bay.entry();
                let candidate = if t < 0.45 {
                    mix(start, entry, smooth(t / 0.45))
                } else {
                    let mut at = entry;
                    at.translation.z = entry
                        .translation
                        .z
                        .lerp(bay.seat.z, smooth((t - 0.45) / 0.47));
                    at.translation.y = entry
                        .translation
                        .y
                        .lerp(bay.seat.y, smooth((t - 0.78) / 0.22));
                    at
                };
                if !self.installed
                    || bay.occupied_by.is_some()
                    || bay.loose.first().is_some()
                    || frame.root.translation.distance(bay.mouth()) > world::REACH
                    || !self.rack_path(h, bay)
                    || !self.sim.segment_clear(h, old.translation, candidate)
                {
                    Held { holder }
                } else {
                    pose = candidate;
                    weight = 1. - smooth(t / 0.60);
                    if t >= 1. {
                        pose = bay.parked();
                        self.slots[slot].occupied_by = Some(item.entity);
                        self.held = None;
                        Racked {
                            rack: target_rack,
                            slot,
                        }
                    } else {
                        RackSlide {
                            holder,
                            target_rack,
                            slot,
                            elapsed,
                            start,
                        }
                    }
                }
            }
            FreeDynamic | Racked { .. } => unreachable!("Only holder states have a grip"),
        };
        self.sim.lock(h, pose);
        self.items[i].state = next;
        visuals.lock(frame.root, pose, profile, weight);
        if let Some((velocity, spin)) = launch {
            self.detach(velocity, spin);
        }
    }
}
#[expect(
    clippy::too_many_arguments,
    clippy::type_complexity,
    reason = "Disjoint Bevy visual mirrors and local controls"
)]
pub(super) fn simulate(
    mut state: ResMut<CarryState>,
    time: Res<Time>,
    view: Res<LocalView>,
    mode: Res<Mode>,
    doors: Res<HospitalDoors>,
    hub: Res<ClinicState>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    player: Single<
        (
            Entity,
            &FirstPersonController,
            &PlayerMovementState,
            &Transform,
        ),
        Without<CarryableProp>,
    >,
    mut visuals: ResMut<CarryVisuals>,
    mut props: Query<(
        &CarryableProp,
        Option<&mut SupplyCrateData>,
        &mut Transform,
        &mut Visibility,
        &mut RigidBody,
        &mut PropCarryState,
        &mut CollisionGroups,
    )>,
    mut cues: Query<(&SlotCue, &mut Visibility), Without<CarryableProp>>,
    rig: Res<super::Rig>,
    mut events: MessageWriter<CarryJuiceEvent>,
) {
    let h = &mut *state;
    let roam = view.show_body() && mode.playing();
    h.sim.occupy(view.chair_tuck());
    h.sim.sync(&doors, equipment(hub.owned(), Some(h)));
    let (holder, walker, state, root) = *player;
    let aim = walker.roam_pose;
    let eye = aim.translation;
    let dir = *aim.forward();
    let dt = time.delta_secs().min(0.10);
    // Dynamic cargo advances at 90 Hz. Apply the current frame's swept grip
    // even on render frames with zero ticks, before posing the sleeves.
    let foot = root.translation - Vec3::Y * (0.5 * state.height + super::movement::TUNE.gap);
    h.sim
        .set_doctor(roam, foot, state.body_yaw, state.velocity, dt);
    h.animate_stock(dt);
    h.clock = (h.clock + dt).min(0.1);
    while h.clock >= physics::DT {
        h.physics_step(&mut events);
        h.clock -= physics::DT;
    }
    if roam {
        let frame = visuals.sample(aim, state, dt);
        let cradle_goal = visuals.rest(frame, state, CarryProfile::cradle());
        h.interact(
            &keys,
            &mouse,
            holder,
            aim,
            frame,
            cradle_goal,
            dt,
            &mut events,
        );
        if let Some(i) = h.held {
            let profile = props.get(h.items[i].entity).unwrap().0.profile;
            let rest = visuals.rest(frame, state, profile);
            let open = h.packages.get(i).map_or(0., |c| smooth(c.lid.amount()));
            let goal = motion::working_pose(rest, frame, open, h.controls.recoil, false);
            h.advance(profile, frame, goal, dt, &mut visuals);
        } else if h.cradle.holder.is_some() {
            h.cradle.grip = (h.cradle.grip + dt / 0.1).min(1.);
            visuals.lock(
                frame.root,
                h.cradle.pose,
                CarryProfile::cradle(),
                smooth(h.cradle.grip),
            );
        } else {
            visuals.relax(frame.root, dt);
        }
        h.update_prompt(eye, dir);
    } else if h.carrying() {
        h.release();
    }
    for (cue, mut vis) in &mut cues {
        vis.set_if_neq(
            if roam && (h.aim == Some(cue.0) || h.stock_cue == Some(cue.0)) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        );
    }
    for (i, item) in h.items.iter().enumerate() {
        let b = h.sim.body(item.body);
        let (_, data, mut pose, mut vis, mut kind, mut phase, mut groups) =
            props.get_mut(item.entity).unwrap();
        if let Some(mut data) = data {
            data.set_if_neq(h.packages[i]);
        }
        phase.set_if_neq(item.state);
        groups.set_if_neq(CollisionGroups::from(physics::groups(b.is_dynamic())));
        // Station instruments have independent picking and camera framing.
        // Keep the office visible through glass without bringing thrown
        // objects into fixed clinical sightlines north of the partition.
        let desk_visible =
            desk_item(i).is_some() && b.translation().z >= super::office_assets::ORIGIN.z;
        vis.set_if_neq(
            if b.is_enabled() && (rig.room == super::Room3d::ClinicHub || desk_visible) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        );
        if b.is_enabled() {
            pose.set_if_neq(
                Transform::from_translation(b.translation()).with_rotation(*b.rotation()),
            );
            kind.set_if_neq(if b.is_dynamic() {
                RigidBody::Dynamic
            } else {
                RigidBody::KinematicPositionBased
            });
        }
    }
}
