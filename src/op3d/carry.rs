//! Local hand ownership, bounded parcel pool and visual mirrors.
//! The cargo world advances independently of the KCC and instrument worlds.
use super::{
    Mode, OpCamera,
    clinic_fps::{FirstPersonController, LocalView},
    clinic_hub::ClinicState,
    clinic_world::{self as world, ClinicPropAnchor, InteractableKind},
    dev,
    hospital_doors::{self as doors, HospitalDoors},
};
use crate::economy::OwnedUpgrades;
use bevy::prelude::*;
use bevy_rapier3d::{
    prelude::{CollisionGroups, RigidBody},
    rapier::prelude::{RigidBodyHandle, RigidBodyType},
};
use std::fmt::Write;

#[path = "carry_art.rs"]
mod art;
#[path = "carry_physics.rs"]
mod physics;
use physics::CargoWorld;
#[cfg(test)]
#[path = "carry_tests.rs"]
mod tests;

const BATCH: u32 = 4;
const PER_KIND: usize = 8;
const CAP: usize = 2 * PER_KIND + 1;
const SLOTS: usize = 6;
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
#[derive(Component, Clone, Copy)]
pub(super) struct SupplyCrateData {
    sku: Supply,
    doses: u32,
}

// SCALABILITY (Future Physics Clutter): the hand only sees this component.
// A bin, carton or mop needs no SKU, inventory code or special input path.
#[derive(Component, Clone, Copy)]
pub(super) struct CarryableProp {
    item_label: &'static str,
    upright_torque: f32,
    carry_distance: f32,
    can_rack_on_shelf: bool,
    throw_impulse: f32,
}
impl CarryableProp {
    fn new(data: Option<SupplyCrateData>) -> Self {
        let supply = data.map(|s| s.sku);
        let item_label = match supply {
            Some(Supply::Sed) => "SED-X CRATE",
            Some(Supply::Coag) => "COAG-V CRATE",
            None => "EMPTY CARTON",
        };
        Self {
            item_label,
            upright_torque: if supply.is_some() { 10. } else { 6. },
            carry_distance: 0.23,
            can_rack_on_shelf: supply.is_some(),
            throw_impulse: if supply.is_some() { 8.4 } else { 3.4 },
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ShelfSlot {
    seat: Vec3,
    occupied_by: Option<Entity>,
}
impl ShelfSlot {
    fn new(index: usize) -> Self {
        let x = world::SECRET_RACK.min.x + 0.4 + 0.8 * (index % 3) as f32;
        let y = physics::BOARD_TOPS[index / 3] + HALF.y + 0.004;
        Self {
            seat: vec3(x, y, world::SECRET_RACK.center().z),
            occupied_by: None,
        }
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
    body: RigidBodyHandle,
}

#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub(super) enum Prompt {
    #[default]
    None,
    Grab(&'static str, Option<u32>),
    Holding {
        rack: bool,
    },
    Seating,
    Obstructed,
}
impl Prompt {
    // When carrying through a door, retain its E label beside the hand controls.
    pub fn write(self, s: &mut String, hit: Option<InteractableKind>) -> bool {
        match self {
            Self::None => return false,
            Self::Grab(label, count) => {
                let _ = write!(s, "[F] GRAB {label}");
                if let Some(n) = count {
                    let _ = write!(s, " ({n}/{BATCH})");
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
                s.push_str("CLEAR BACK WALL TO INSTALL RACKS");
            }
            Self::Seating => s.push_str("RACKING    [F] DROP"),
        }
        true
    }
}

#[derive(Resource)]
pub(super) struct CarryState {
    sim: CargoWorld,
    items: [Parcel; CAP],
    slots: [ShelfSlot; SLOTS],
    held: Option<usize>,
    pull_in: f32,
    aim: Option<usize>,
    insertion: Option<(usize, f32)>,
    pub grip: Vec3,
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
    pub fn carrying(&self) -> bool {
        self.held.is_some()
    }
    pub fn rack_targeted(&self) -> bool {
        self.carrying() && (self.aim.is_some() || self.insertion.is_some())
    }

    fn reset(&mut self, generation: u64) {
        self.generation = generation;
        self.preview = None;
        self.purchase = false;
        self.installed = false;
        self.pending = false;
        self.clock = 0.;
        self.slots = std::array::from_fn(ShelfSlot::new);
        self.release();
        for p in &self.items {
            self.sim.disable(p.body);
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
            self.items.iter().all(|p| {
                let b = self.sim.body(p.body);
                !b.is_enabled()
                    || (b.translation() - *at)
                        .abs()
                        .cmpgt(
                            HALF + Mat3::from_quat(*b.rotation()).abs() * HALF + Vec3::splat(0.04),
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
        if let Some(index) = self.held.take() {
            self.sim.let_go(self.items[index].body);
        }
        self.aim = None;
        self.insertion = None;
        self.prompt = Prompt::None;
    }

    fn take(&mut self, index: usize) {
        let p = self.items[index];
        for slot in &mut self.slots {
            if slot.occupied_by == Some(p.entity) {
                slot.occupied_by = None;
                self.sim.unseat(p.body);
            }
        }
        // A ray hits the near face. Allow the centre a brief pull-in from
        // full reach, then arm normal stretch release as soon as it arrives.
        self.pull_in = 0.20;
        self.held = Some(index);
        self.aim = None;
        self.insertion = None;
    }

    fn shelves(&mut self, want: bool, player: Vec3) {
        // Never materialise an upright inside the doctor or a loose pile.
        self.pending = false;
        if want == self.installed {
            return;
        }
        if !want {
            for slot in &mut self.slots {
                slot.occupied_by = None;
            }
            for item in self.items {
                if self.sim.body(item.body).body_type() == RigidBodyType::KinematicPositionBased {
                    self.sim.unseat(item.body);
                }
            }
        } else {
            let b = world::SECRET_RACK;
            let closest = |p: Vec3| p.xz().distance(p.xz().clamp(b.min.xz(), b.max.xz()));
            if closest(player) < super::clinic_fps::RADIUS + 0.02
                || self.items.iter().any(|item| {
                    let body = self.sim.body(item.body);
                    let pos = body.translation();
                    body.is_enabled()
                        && world::is_inside_secret_room(pos)
                        && closest(pos) < HALF.length() + 0.02
                        && pos.y < b.max.y + HALF.length()
                })
            {
                self.pending = true;
                return;
            }
        }
        self.installed = want;
        self.insertion = None;
        self.aim = None;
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
            if self.items.iter().any(|p| {
                let b = self.sim.body(p.body);
                let pos = b.translation();
                b.is_enabled()
                    && pos.distance(pos.clamp(bounds.min, bounds.max)) < HALF.length() + 0.08
            }) {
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
        let data = sku.map(|sku| SupplyCrateData { sku, doses: BATCH });
        let prop = CarryableProp::new(data);
        let mut entity = commands.spawn((
            ChildOf(parent),
            Name::new(prop.item_label),
            prop,
            models[k].clone(),
            MeshMaterial3d(finish.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            RigidBody::Dynamic,
            CollisionGroups::from(physics::PROP_GROUPS),
        ));
        if let Some(data) = data {
            entity.insert(data);
        }
        let body = sim.parcel(i, if sku.is_some() { 1.4 } else { 0.44 });
        Parcel {
            entity: entity.id(),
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
        sim,
        items,
        slots,
        held: None,
        pull_in: 0.,
        aim: None,
        insertion: None,
        clock: 0.,
        generation: 0,
        preview: None,
        installed: false,
        pending: false,
        purchase: false,
        grip: Vec3::ZERO,
        prompt: default(),
    };
    state.reset(0);
    commands.insert_resource(state);
}

// Purchases persist in Career. F9 only changes an overlay on that ownership.
// A session spans patient changes, day rollover and parked dev procedures.
pub(super) fn prepare(
    mut state: ResMut<CarryState>,
    mode: Res<Mode>,
    view: Res<LocalView>,
    mut panel: ResMut<dev::Panel>,
    mut hub: ResMut<ClinicState>,
    player: Single<&Transform, With<FirstPersonController>>,
) {
    let hand = &mut *state;
    if mode.generation != hand.generation {
        hand.reset(mode.generation);
    }
    if !view.show_body() || !mode.playing() || panel.blocking() {
        hand.release();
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
        hub.report("CLEAR BACK WALL TO INSTALL RACKS");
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
            s.occupied_by.is_none() && d.x < 0.357 && d.y < 0.27
        })
    }

    fn steer(&mut self, prop: CarryableProp, eye: Vec3, dir: Vec3, yaw: Quat) {
        let i = self.held.unwrap();
        let body = self.items[i].body;
        // The socket follows the posed glove in this frame, including the
        // player's stance. Keep the centre below the reticle when looking down.
        let grip = self.grip + yaw * vec3(-0.20, 0.015 + dir.y * 0.25, -prop.carry_distance);
        let stretch = self.sim.body(body).translation().distance(grip);
        if stretch <= MAX_STRETCH {
            self.pull_in = 0.;
        } else if self.pull_in > 0. && stretch < world::REACH + HALF.length() {
            self.pull_in -= physics::DT;
        } else {
            self.release();
            return;
        }
        let (target, rotation) = if let Some((j, timeout)) = self.insertion {
            let slot = self.slots[j];
            if timeout <= 0.
                || eye.distance(slot.mouth()) > world::REACH
                || !self.installed
                || slot.occupied_by.is_some()
            {
                self.insertion = None;
                return;
            }
            if self.sim.seat(body, slot) {
                self.slots[j].occupied_by = Some(self.items[i].entity);
                self.held = None;
                self.insertion = None;
                self.aim = None;
                return;
            }
            self.insertion = Some((j, timeout - physics::DT));
            (slot.mouth() + vec3(0., 0.04, -0.28), Quat::IDENTITY)
        } else {
            (grip, yaw)
        };
        self.sim.guide(body, prop, target, rotation);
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
    camera: Single<&Transform, (With<Camera3d>, With<OpCamera>, Without<CarryableProp>)>,
    mut props: Query<(
        &CarryableProp,
        Option<&SupplyCrateData>,
        &mut Transform,
        &mut Visibility,
        &mut RigidBody,
    )>,
    mut cues: Query<(&SlotCue, &mut Visibility), Without<CarryableProp>>,
    rig: Res<super::Rig>,
) {
    let h = &mut *state;
    let roam = view.show_body() && mode.playing();
    h.sim.sync(&doors, equipment(hub.owned(), Some(h)));
    let eye = camera.translation;
    let dir = *camera.forward();
    let yaw = Quat::from_rotation_y((-dir.x).atan2(-dir.z));
    if roam {
        if keys.just_pressed(KeyCode::KeyF) {
            if h.held.is_some() {
                h.release();
            } else if let (Some(i), _) = h.sim.pick(eye, dir, None) {
                h.take(i);
            }
        } else if let Some(i) = h.held {
            let item = h.items[i];
            if mouse.just_pressed(MouseButton::Right) {
                h.sim
                    .toss(item.body, *props.get(item.entity).unwrap().0, dir);
                h.held = None;
                h.release();
            } else if keys.just_pressed(KeyCode::KeyE)
                && let Some(j) = h.aim
            {
                h.insertion = Some((j, 1.3));
            }
        }
    } else if h.carrying() {
        h.release();
    }
    h.clock = (h.clock + time.delta_secs()).min(0.1);
    while h.clock >= physics::DT {
        if let Some(i) = h.held {
            let prop = *props.get(h.items[i].entity).unwrap().0;
            h.steer(prop, eye, dir, yaw);
        }
        h.sim.step();
        h.clock -= physics::DT;
    }
    h.aim = None;
    h.prompt = Prompt::None;
    if roam {
        if let Some(i) = h.held {
            let item = h.items[i];
            if props.get(item.entity).unwrap().0.can_rack_on_shelf {
                let (_, limit) = h.sim.pick(eye, dir, Some(item.body));
                h.aim = h.slot_under_ray(eye, dir, limit);
            }
            h.prompt = if h.insertion.is_some() {
                Prompt::Seating
            } else {
                Prompt::Holding {
                    rack: h.aim.is_some(),
                }
            };
        } else if let (Some(i), _) = h.sim.pick(eye, dir, None) {
            let (spec, data, ..) = props.get(h.items[i].entity).unwrap();
            h.prompt = Prompt::Grab(spec.item_label, data.map(|c| c.doses));
        } else if h.pending && world::is_inside_secret_room(eye) {
            h.prompt = Prompt::Obstructed;
        }
    }
    for (cue, mut vis) in &mut cues {
        vis.set_if_neq(if roam && h.aim == Some(cue.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for item in h.items {
        let b = h.sim.body(item.body);
        let (_, _, mut pose, mut vis, mut kind) = props.get_mut(item.entity).unwrap();
        // Station instruments have independent picking and camera framing.
        vis.set_if_neq(if b.is_enabled() && rig.room == super::Room3d::ClinicHub {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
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
