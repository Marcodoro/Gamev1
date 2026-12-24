//! Fixed-step mechanics in metres. Only pose, control targets and impact speeds cross this boundary.
use bevy::math::{Mat3, Quat, Vec2, Vec3, Vec3Swizzles};
use bevy_rapier3d::rapier::prelude::*;

use super::tools::{Tool, ToolId};
use crate::table::DT;

// Centre of the flat support under the drape (Cube.028), not the hanging cloth bounds.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Surface {
    pub top: Vec3,
    pub half: Vec2,
    pub yaw: f32,
}

pub(super) use super::layout::{PREP,TRAY};
use super::layout::{self,OBSTACLES};
pub(super) const LIFT: f32 = 0.105;

impl Surface {
    pub fn contains(self, point: Vec3) -> bool {
        let local = Quat::from_rotation_y(-self.yaw) * (point - self.top);
        local.xz().abs().cmple(self.half).all()
    }

    fn clamp(self, point: Vec3, half: Vec3, yaw: f32) -> Vec3 {
        let rotation = Quat::from_rotation_y(self.yaw);
        let mut local = rotation.inverse() * (point - self.top);
        let size = (Mat3::from_rotation_y(yaw - self.yaw).abs() * half).xz();
        let limit = (self.half - size - Vec2::splat(0.014)).max(Vec2::ZERO);
        local.x = local.x.clamp(-limit.x, limit.x);
        local.z = local.z.clamp(-limit.y, limit.y);
        self.top + rotation * local
    }

    pub fn rails(self) -> [(Vec3, Vec3); 4] {
        let Vec2 { x, y: z } = self.half;
        let edge = |dx, dz, hx, hz| (
            self.top + Quat::from_rotation_y(self.yaw) * Vec3::new(dx, 0.009, dz),
            Vec3::new(hx, 0.011, hz),
        );
        [
            edge(-x + 0.005, 0., 0.005, z),
            edge(x - 0.005, 0., 0.005, z),
            edge(0., -z + 0.005, x - 0.01, 0.005),
            edge(0., z - 0.005, x - 0.01, 0.005),
        ]
    }
}

// Four marked dock positions and four spare positions on the cloth.
pub(super) fn slot(i: usize) -> Vec3 {
    let x = [-0.078, 0.078, 0.229, 0.375][(i / 4) * 2 + i % 2];
    let z = if i % 4 < 2 { -0.10 } else { 0.10 };
    Vec3::new(TRAY.top.x + x, if i < 4 { TRAY.top.y } else { PREP.top.y }, TRAY.top.z + z)
}

// The probe and the worn spare share the two nearest return bays.
pub(super) fn exam_slot(i: usize) -> Vec3 { slot(i%4) }

fn fixed(world: &mut PhysicsWorld, at: Vec3, half: Vec3, yaw: f32) -> ColliderHandle {
    world.insert_collider(
        ColliderBuilder::cuboid(half.x, half.y, half.z)
            .translation(at).rotation(Vec3::Y * yaw)
            .friction(1.65).restitution(0.02),
        None,
    )
}

fn install(world: &mut PhysicsWorld, surface: Surface) -> [ColliderHandle; 5] {
    let top = fixed(world, surface.top - Vec3::Y * 0.025,
        Vec3::new(surface.half.x, 0.025, surface.half.y), surface.yaw);
    let [a, b, c, d] = surface.rails().map(|(p, h)| fixed(world, p, h, surface.yaw));
    [top, a, b, c, d]
}

struct Item {
    tool: Tool,
    issued: bool,
    body: RigidBodyHandle,
    collider: ColliderHandle,
    patient: bool,
    stowed: bool,
    returning: bool,
    fall_speed: f32,
}

struct Grip {
    index: usize,
    velocity: Vec3,
    yaw: f32,
    start: Option<Vec3>,
}

pub(super) struct FloorProp {
    pub spawn: Vec3,
    radius: f32,
    height: f32,
    mass: f32,
    drag: f32,
    spin_drag: f32,
}

pub(super) const FLOOR_PROPS: &[FloorProp] = &[FloorProp {
    spawn: layout::STOOL,
    radius: 0.327, height: 0.68, mass: 5., drag: 5.8, spin_drag: 4.8,
}];

struct Caster {
    body: RigidBodyHandle,
    collider: ColliderHandle,
}

impl FloorProp {
    fn install(&self, world: &mut PhysicsWorld) -> Caster {
        // The root stays at wheel level. The caster constraint removes tilt and suspension bounce.
        let (body, collider) = world.insert(
            RigidBodyBuilder::dynamic().translation(self.spawn)
                .enabled_translations(true, false, true).enabled_rotations(false, true, false)
                .linear_damping(self.drag).angular_damping(self.spin_drag)
                .soft_ccd_prediction(0.06).ccd_enabled(true),
            ColliderBuilder::cylinder(self.height * 0.5, self.radius)
                .translation(Vec3::Y * (self.height * 0.5)).mass(self.mass)
                .friction(0.18).restitution(0.065),
        );
        Caster { body, collider }
    }
}

struct FloorDrag {
    index: usize,
    offset: Vec3,
    target: Vec3,
}

fn pedestal(world: &mut PhysicsWorld, surface: Surface, op: bool) -> ColliderHandle {
    let (offset, half) = if op {
        let scale = surface.half.x / layout::PAD_HALF.x;
        (layout::PLINTH * scale, layout::PLINTH_HALF * scale)
    } else {
        let scale = surface.half.x / 1.1255;
        (Vec3::new(-0.14 * scale, 0., 0.), Vec3::new(0.27 * scale, 0.22, 0.27 * scale))
    };
    let at = surface.top.with_y(half.y) + Quat::from_rotation_y(surface.yaw) * offset;
    fixed(world, at, half, surface.yaw)
}

pub(super) struct Bench {
    world: PhysicsWorld,
    pan: Option<super::collection::Pan>,
    docked_blade: Option<RigidBodyHandle>,
    pub blade_pending: bool,
    recoil:Vec2,
    casters: Vec<Caster>,
    floor_drag: Option<FloorDrag>,
    pedestal: ColliderHandle,
    caster_cd: f32,
    pub caster_sound: Option<(bool, f32)>,
    pub hard_bump: Option<(ToolId, ToolId)>,
    items: Vec<Item>,
    display_stock: bool,
    patient: Surface,
    pub prep_offset: Vec3,
    pads: [ColliderHandle; 5],
    support: Vec<(Vec3, Vec3, ColliderHandle)>,
    grip: Option<Grip>,
    remaining: f32,
    cooldown: f32,
}

impl Bench {
    pub fn new(patient: Surface) -> Self {
        Self::layout(patient, Vec3::ZERO, OBSTACLES)
    }

    pub fn layout(patient: Surface, prep_offset: Vec3, obstacles: &[(f32, f32, f32, f32)]) -> Self {
        let mut world = PhysicsWorld { gravity: -Vec3::Y * 9.81, ..Default::default() };
        world.integration_parameters.dt = DT;
        world.integration_parameters.max_ccd_substeps = 3;
        if prep_offset==Vec3::ZERO {
            use layout::{BACK, FRONT, LEFT, RIGHT};
            let center = Vec3::new((LEFT+RIGHT)*0.5,-0.05,(BACK+FRONT)*0.5);
            fixed(&mut world,center,Vec3::new((RIGHT-LEFT)*0.5,0.05,(FRONT-BACK)*0.5),0.);
        }
        install(&mut world, Surface { top: PREP.top + prep_offset, ..PREP });
        if prep_offset == Vec3::ZERO {
            // Drawer contents settle in the extended runner frame. The cabinet slide
            // translates that whole frame, never a collider through a sleeping tool.
            install(&mut world, super::tools::Drawer::extended());
        }
        let pads = install(&mut world, patient);
        for &(x,z,hx,hz) in obstacles {
            fixed(&mut world, Vec3::new(x,0.12,z), Vec3::new(hx,0.12,hz), 0.);
        }
        let pedestal = pedestal(&mut world, patient, prep_offset==Vec3::ZERO);
        let casters = FLOOR_PROPS.iter().map(|prop| prop.install(&mut world)).collect();
        let h = (TRAY.top.y - PREP.top.y) * 0.5;
        fixed(&mut world, TRAY.top + prep_offset - Vec3::Y*h, Vec3::new(TRAY.half.x,h,TRAY.half.y),0.);
        let pan = (prep_offset == Vec3::ZERO).then(|| super::collection::Pan::new(&mut world));
        let docked_blade = pan.as_ref().map(|_| {
            for sign in [-1., 1.] {
                fixed(
                    &mut world,
                    TRAY.top + Vec3::new(sign * 0.148, 0.006, 0.),
                    Vec3::new(0.003, 0.006, 0.21),
                    0.,
                );
                fixed(
                    &mut world,
                    TRAY.top + Vec3::new(0., 0.006, sign * 0.207),
                    Vec3::new(0.145, 0.006, 0.003),
                    0.,
                );
            }
            let h = super::tools::BLADE.docked_half();
            world
                .insert(
                    RigidBodyBuilder::dynamic()
                        .enabled(false)
                        .enabled_rotations(false, true, false)
                        .linear_damping(3.)
                        .angular_damping(7.)
                        .ccd_enabled(true),
                    ColliderBuilder::cuboid(h.x, h.y, h.z).mass(0.12).friction(1.45).restitution(0.11),
                )
                .0
        });
        Self {
            world,
            pan,
            docked_blade,
            blade_pending: false,
            recoil: Vec2::ZERO,
            display_stock: false,
            items: Vec::with_capacity(super::tools::CATALOG.len()),
            patient,
            prep_offset,
            pads,
            grip: None,
            remaining: 0.,
            cooldown: 0.,
            casters,
            floor_drag: None,
            pedestal,
            caster_cd: 0.,
            caster_sound: None,
            hard_bump: None,
            support: Vec::new(),
        }
    }

    // The automatic scalpel uses its tip as the model pivot. Only its
    // parked counterpart participates in the tray contact world.
    pub fn blade(&mut self, parked: bool) -> Option<(Vec3, Quat)> {
        let handle = self.docked_blade?;
        let body = &mut self.world.bodies[handle];
        let blade = super::tools::BLADE;
        let delta = Vec3::Z * blade.docked_half().z;
        if body.is_enabled() != parked {
            body.set_enabled(parked);
            if parked {
                body.set_translation(TRAY.top + blade.offset + delta + Vec3::Y * 0.008, true);
                body.set_rotation(Quat::IDENTITY, true);
                body.set_linvel(Vec3::ZERO, true);
                body.set_angvel(Vec3::ZERO, true);
            }
        }
        let q = *body.rotation();
        parked.then_some((
            body.translation() - q * delta,
            q * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
        ))
    }
    pub fn prepare_pan(&mut self, object: super::procedure::Object) {
        self.recoil = Vec2::ZERO;
        self.blade(false);
        if let Some(pan) = &mut self.pan {
            pan.prepare(&mut self.world, object);
        }
    }
    pub fn dish(&self) -> Option<Vec3> {
        Some(self.pan.as_ref()?.pos(&self.world))
    }
    pub fn nudge(&mut self, direction: Vec2) {
        if let Some(pan) = &self.pan {
            pan.poke(&mut self.world, direction);
        }
    }
    pub fn collect(&mut self, i: usize, at: bevy::prelude::Transform) {
        if let Some(pan) = &mut self.pan {
            pan.collect(i, at);
        }
        self.recoil.y = 0.28;
    }
    pub fn sample(&self, i: usize) -> Option<bevy::prelude::Transform> {
        self.pan.as_ref()?.sample(&self.world, i)
    }
    pub fn reaction(&self) -> f32 {
        self.recoil.x
    }
    fn dock(&self, i: usize) -> Vec3 {
        if self.prep_offset==Vec3::ZERO { slot(i) } else { exam_slot(i) }
    }

    pub fn outstanding(&self) -> impl Iterator<Item = ToolId> + '_ {
        self.items
            .iter()
            .filter(|item| !item.stowed && (item.patient || self.held() == Some(item.tool.id)))
            .map(|item| item.tool.id)
            .chain(self.blade_pending.then_some(ToolId::Scalpel))
    }

    // Stowed stock is disabled. A used tool tossed into the drawer stays dynamic.
    fn in_drawer(&self, item: &Item) -> bool {
        item.stowed && self.world.bodies[item.body].is_enabled()
    }

    pub fn eligible_return(&self, id: ToolId) -> bool {
        if id == ToolId::Scalpel {
            return self.blade_pending;
        }
        self.items.iter().any(|i| i.tool.id == id && (i.patient || i.returning)) && !self.drawer_occupied(id)
    }

    pub fn drawer_occupied(&self, id: ToolId) -> bool {
        self.items.iter().any(|i| self.in_drawer(i) && i.tool.id.drawer_slot() == id.drawer_slot())
    }

    // Only unissued stock and clean, stowed replacements use a source hitbox.
    // A dirty instrument must not leave an invisible pickup on the sterile tray.
    pub fn at_source(&self, id: ToolId) -> bool {
        self.items.iter().find(|i| i.tool.id == id)
            .is_none_or(|i| i.stowed && !self.in_drawer(i))
    }

    pub fn drawer_pose(&self, id: ToolId) -> Option<(Vec3, Quat)> {
        let item = self.items.iter().find(|i| i.tool.id == id && self.in_drawer(i))?;
        let body = &self.world.bodies[item.body];
        Some((body.translation(), *body.rotation()))
    }

    pub fn toss(&mut self, id: ToolId) {
        debug_assert!(self.eligible_return(id));
        if self.held() == Some(id) {
            self.grip = None;
        } else {
            self.release();
        }
        let (handle, bay, height) = if id == ToolId::Scalpel {
            // Reserve the same clear middle channel as on the sterile tray.
            let Some(handle) = self.docked_blade else { return };
            self.blade_pending = false;
            (handle, Vec3::ZERO, super::tools::BLADE.docked_half().y)
        } else {
            let Some(item) = self.items.iter_mut().find(|i| i.tool.id == id) else { return };
            item.patient = false;
            item.returning = false;
            item.stowed = true;
            item.fall_speed = 0.;
            (item.body, slot(id.drawer_slot()) - TRAY.top, item.tool.half.y)
        };
        let body = &mut self.world.bodies[handle];
        let home = super::tools::Drawer::extended().top + bay;
        body.set_enabled(true);
        body.set_rotation(Quat::IDENTITY, true);
        body.set_translation(home + Vec3::Y * (height + 0.019), true);
        body.set_linvel(Vec3::new(-0.066, -0.26, 0.038), true);
        body.set_angvel(Vec3::Y * 0.68, true);
    }

    // Explicit recovery action. Return one tool to its indexed bay, even if it fell behind a rail.
    pub fn put_back(&mut self, id: ToolId) {
        debug_assert!(self.held().is_none());
        if id==ToolId::Scalpel {
            self.blade_pending=false;
            self.blade(false);
            return;
        }
        let home = self.dock(id.dock())+self.prep_offset+id.def().offset;
        let Some(item) = self.items.iter_mut().find(|i| i.tool.id==id) else { return };
        let body = &mut self.world.bodies[item.body];
        item.stowed = id.tier()==super::tools::ToolTier::Cheap;
        body.set_enabled(!item.stowed);
        body.set_translation(home + Vec3::Y*(item.tool.half.y+0.006),true);
        body.set_rotation(Quat::IDENTITY,true);
        body.set_linvel(Vec3::ZERO,true);
        body.set_angvel(Vec3::ZERO,true);
        item.patient = false;
        item.fall_speed = 0.;
    }

    pub fn prep(&self) -> Surface {
        Surface { top: PREP.top + self.prep_offset, ..PREP }
    }

    pub fn floor_pose(&self, index: usize) -> (Vec3, Quat) {
        let body = &self.world.bodies[self.casters[index].body];
        (body.translation(), *body.rotation())
    }

    pub fn dragging_floor(&self) -> bool { self.floor_drag.is_some() }

    pub fn drop_floor(&mut self) {
        self.floor_drag = None;
    }

    pub fn reset_floor(&mut self) {
        self.drop_floor();
        for (caster, prop) in self.casters.iter().zip(FLOOR_PROPS) {
            let b = &mut self.world.bodies[caster.body];
            b.set_translation(prop.spawn, true);
            b.set_rotation(Quat::IDENTITY, true);
            b.sleep();
        }
        self.caster_sound = None;
    }

    pub fn floor_pointer(&mut self, ray: bevy::shape::Ray3d, click: bool) -> bool {
        use bevy::shape::{Aabb3d, RayCast3d};
        if ray.direction.y >= -0.001 { return self.dragging_floor(); }
        let floor = ray.get_point(-ray.origin.y / ray.direction.y);
        if let Some(drag) = &mut self.floor_drag {
            drag.target = floor + drag.offset;
            return true;
        }
        let cast = RayCast3d::from_ray(ray, 30.);
        let hit = FLOOR_PROPS.iter().enumerate().filter_map(|(i, prop)| {
            let (pos, _) = self.floor_pose(i);
            let half = Vec3::new(prop.radius, prop.height * 0.5, prop.radius);
            let bounds = Aabb3d::new(pos + Vec3::Y * half.y, half);
            cast.aabb_intersection_at(&bounds).map(|d| (i, pos, d))
        }).min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((index, pos, _)) = hit else { return false };
        if click {
            self.floor_drag = Some(FloorDrag { index, offset: pos - floor, target: pos });
        }
        true
    }

    fn pull_floor(&mut self) {
        let Some(grab) = &self.floor_drag else { return };
        let b = &mut self.world.bodies[self.casters[grab.index].body];
        let goal = grab.target.clamp(Vec3::new(-2.,0.,-1.42), Vec3::new(2.,0.,1.22));
        let desired = ((goal - b.translation()) * 14.).clamp_length_max(2.5);
        let velocity = b.linvel().lerp(desired, DT * 30.);
        let spin = (velocity.x * 1.1 + grab.offset.cross(velocity).y * 0.5).clamp(-3.,3.);
        b.set_linvel(velocity, true);
        b.set_angvel(b.angvel().lerp(Vec3::Y * spin, DT * 15.), true);
    }

    fn settle_floor(&mut self) {
        self.caster_cd = (self.caster_cd - DT).max(0.);
        for caster in &self.casters {
            let body = &mut self.world.bodies[caster.body];
            if body.is_sleeping() { continue; }
            let speed = body.linvel().length();
            if self.caster_cd <= 0. {
                let hit = self.world.narrow_phase.contact_pairs_with(caster.collider)
                    .map(|pair| pair.total_impulse_magnitude() / body.mass()).fold(0., f32::max);
                if hit > 0.45 || speed > 0.34 {
                    self.caster_sound = Some((hit > 0.45, hit.max(speed)));
                    self.caster_cd = 0.17;
                }
            }
            if self.floor_drag.is_none() && speed < 0.025 && body.angvel().length() < 0.06 {
                body.sleep();
            }
        }
    }

    pub fn support_patient(&mut self, surface: Surface, parts: [(Vec3, Vec3); 6]) {
        self.fit_patient(surface);
        for (_, _, handle) in self.support.drain(..) { self.world.remove_collider(handle); }
        let rotation = Quat::from_rotation_y(surface.yaw);
        for (center, half) in parts {
            // Include the matte cover once, when this patient's supports are built.
            let cover = if self.prep_offset==Vec3::ZERO { Vec3::Y*0.008 } else { Vec3::ZERO };
            let handle = fixed(&mut self.world, surface.top + rotation * (center+cover), half+cover, surface.yaw);
            self.support.push((center, half, handle));
        }
    }

    // The patient plan always publishes torso, head, arms, then legs in table space.
    fn clear_head(&self, point: Vec3, half: Vec3, yaw: f32) -> Vec3 {
        let Some((head,h,_)) = self.support.get(1) else { return point };
        let q = Quat::from_rotation_y(self.patient.yaw);
        let mut p = q.inverse()*(point-self.patient.top);
        let pad = (Mat3::from_rotation_y(yaw-self.patient.yaw).abs()*half).xz()+Vec2::splat(0.018);
        if (p.z-head.z).abs()<h.z+pad.y {
            p.x = p.x.max(head.x+h.x+pad.x);
        }
        self.patient.top+q*p
    }

    fn above_patient(&self, p: Vec3, half: Vec3, landing: bool) -> f32 {
        let local = Quat::from_rotation_y(-self.patient.yaw) * (p - self.patient.top);
        // A held tool follows the surface under its centre. On release the
        // whole footprint has to clear any higher adjacent support.
        let margin = if landing { half.xz() } else { Vec2::ZERO };
        let height = self.support.iter().filter(|(center, h, _)|
            (local - *center).xz().abs().cmple(h.xz() + margin).all())
            .map(|(center, h, _)| center.y + h.y).fold(0., f32::max);
        self.patient.top.y + height + half.y + 0.015
    }

    pub fn clear_patient(&mut self) {
        self.release();
        self.blade_pending = false;
        self.blade(false);
        if self.items.iter().any(|i| i.patient || self.in_drawer(i)) {
            self.restock();
        }
    }

    // Only at a room boundary. Both issued and sealed tools occupy physical bays.
    pub fn restock(&mut self) {
        for item in &mut self.items {
            let body = &mut self.world.bodies[item.body];
            if item.stowed && body.is_enabled() {
                item.stowed = item.tool.id.tier()==super::tools::ToolTier::Cheap;
                body.set_enabled(!item.stowed);
            }
            let p = (if self.prep_offset==Vec3::ZERO { slot(item.tool.id.dock()) } else { exam_slot(item.tool.id.dock()) }) + self.prep_offset + item.tool.id.def().offset + Vec3::Y*(item.tool.half.y+0.003);
            body.set_translation(p,true);
            body.set_rotation(Quat::IDENTITY,true);
            body.set_linvel(Vec3::ZERO,true);
            body.set_angvel(Vec3::ZERO,true);
            item.patient = false;
            item.fall_speed = 0.;
        }
    }

    pub fn fit_patient(&mut self, surface: Surface) {
        if self.patient == surface { return; }
        for handle in self.pads {
            self.world.remove_collider(handle);
        }
        self.pads = install(&mut self.world, surface);
        self.world.remove_collider(self.pedestal);
        self.pedestal = pedestal(&mut self.world, surface, self.prep_offset==Vec3::ZERO);
        let delta = Quat::from_rotation_y(surface.yaw - self.patient.yaw);
        for item in self.items.iter().filter(|item| item.patient) {
            let body = &mut self.world.bodies[item.body];
            let p = surface.top + delta * (body.translation() - self.patient.top);
            body.set_translation(p, true);
            body.set_rotation(delta * *body.rotation(), true);
        }
        self.patient = surface;
    }

    pub fn poses(&self) -> impl Iterator<Item = (Tool, Vec3, Quat, bool)> + '_ {
        self.items.iter().filter(|item| !item.stowed).map(|item| {
            let body = &self.world.bodies[item.body];
            (item.tool, body.translation(), *body.rotation(), item.patient)
        })
    }

    pub fn has(&self, id: ToolId) -> bool {
        self.items.iter().any(|item| item.issued && item.tool.id == id)
    }

    pub fn stowed(&self, id: ToolId) -> bool {
        self.items.iter().any(|i| i.tool.id==id && i.stowed)
    }

    pub fn free(&self, i: usize) -> bool {
        self.poses().all(|(tool, p, q, patient)| {
            if patient || self.held() == Some(tool.id) { return true; }
            let extents = (Mat3::from_quat(q).abs() * tool.half).xz();
            (p - self.prep_offset - self.dock(i)).xz().abs().cmpge(extents + Vec2::new(0.054, 0.088)).any()
        })
    }

    // Sterile stock has mass and can be bumped before issue. Issuance
    // changes ownership in place, never bypassing the purchase check.
    pub fn stock(&mut self, tool: Tool) {
        self.display_stock = true;
        if self.items.iter().any(|item| item.tool.id == tool.id) {
            return;
        }
        self.insert_tool(tool, tool.id.dock(), false);
    }

    pub fn spawn(&mut self, tool: Tool, i: usize) {
        if let Some(item) = self.items.iter_mut().find(|it| it.tool.id == tool.id) {
            item.tool = tool;
            item.issued = true;
            return;
        }
        self.insert_tool(tool, i, true);
    }

    fn insert_tool(&mut self, tool: Tool, i: usize, issued: bool) {
        let h = tool.half;
        // Only a new delivery drops into the bay. Sealed tools start resting.
        let gap = if issued { 0.033 } else { 0.001 };
        let (body, collider) = self.world.insert(
            RigidBodyBuilder::dynamic()
                .translation(self.dock(i) + self.prep_offset + tool.id.def().offset + Vec3::Y * (h.y + gap))
                .enabled_rotations(false, true, false)
                .linear_damping(2.4)
                .angular_damping(9.)
                .ccd_enabled(true),
            ColliderBuilder::cuboid(h.x, h.y, h.z)
                .mass(0.24)
                .friction(tool.handling.friction)
                .restitution(0.115),
        );
        // Let Rapier sleep the entire contact island together. Forcing a
        // single instrument asleep during simultaneous contacts can bypass
        // the next support solve when a parked body joins the island.
        self.world.bodies[body].activation_mut().time_until_sleep = 0.16;
        self.items.push(Item {
            tool,
            issued,
            body,
            collider,
            patient: false,
            stowed: false,
            returning: false,
            fall_speed: 0.,
        });
    }

    pub fn remove(&mut self, id: ToolId) {
        // Inventory reconciliation happens only between visits, with empty hands.
        if let Some(i) = self.items.iter().position(|item| item.tool.id == id) {
            if self.display_stock && self.items[i].tool.tier == super::tools::ToolTier::Proper {
                self.items[i].issued = false;
                self.put_back(id);
                return;
            }
            self.world.remove_body(self.items.remove(i).body);
        }
    }

    pub fn held(&self) -> Option<ToolId> {
        self.grip.as_ref().map(|g| self.items[g.index].tool.id)
    }

    pub fn in_hand(&self) -> Option<(Tool, Vec3, f32)> {
        let grip = self.grip.as_ref()?;
        let item = &self.items[grip.index];
        let body = &self.world.bodies[item.body];
        let tip = if item.patient { *body.rotation()*item.tool.tip() } else { Vec3::ZERO };
        Some((item.tool, body.translation()+tip, grip.velocity.xz().length()))
    }

    pub fn grab(&mut self, id: ToolId) {
        let Some(index) = self.items.iter().position(|item| item.tool.id == id) else { return };
        self.items[index].stowed = false;
        let body = &mut self.world.bodies[self.items[index].body];
        let q = body.rotation();
        let yaw = 2. * q.y.atan2(q.w);
        // Keep the tool out of the solver while lifted, including during transfers.
        body.set_enabled(false);
        self.grip = Some(Grip { index, velocity: Vec3::ZERO, yaw, start: None });
    }

    pub fn lift_from_drawer(&mut self, local: Vec3) {
        let Some(grip) = &self.grip else { return };
        let body = self.items[grip.index].body;
        let p = Vec3::new(local.x, PREP.top.y+LIFT, local.z) + self.prep_offset;
        self.world.bodies[body].set_translation(p, true);
    }

    pub fn transfer(&mut self) {
        if let Some(grip) = &mut self.grip {
            let item = &mut self.items[grip.index];
            item.returning = item.patient;
            item.patient = !item.patient;
            grip.start = Some(self.world.bodies[item.body].translation());
            grip.velocity = Vec3::ZERO;
        }
    }

    pub fn carry(&mut self, t: f32) {
        let Some(grip) = &self.grip else { return };
        let Some(start) = grip.start else { return };
        let item = &self.items[grip.index];
        let mut dest = if item.patient { self.patient.top } else { self.prep().top } + Vec3::Y * LIFT;
        if item.patient { dest.y = dest.y.max(self.above_patient(dest, item.tool.half, true)); }
        let p = start.lerp(dest, t) + Vec3::Y * (0.32 * t * (1. - t));
        self.world.bodies[item.body].set_translation(p, true);
        if t >= 1. { self.grip.as_mut().unwrap().start = None; }
    }

    // A tool dropped across the window would hide the next socket. Leave it
    // on the foot end of this table until the player actually returns it.
    pub fn release_clear_of(&mut self, site: Vec3) {
        if let Some(g)=&mut self.grip {
            let item=&self.items[g.index];
            let body=&mut self.world.bodies[item.body];
            let q=Quat::from_rotation_y(self.patient.yaw);
            let d=q.inverse()*(body.translation()-site);
            if item.patient && d.x.abs()<0.22 && d.z.abs()<0.16 {
                let i=item.tool.id.dock();
                let bay=Vec3::new(0.44+0.13*(i%4) as f32,0.25,if i<4 {0.17} else {-0.17});
                body.set_translation(self.patient.top+q*bay,true);
                g.velocity=Vec3::ZERO;
                g.yaw=self.patient.yaw;
            }
        }
        self.release();
    }

    pub fn release(&mut self) {
        self.carry(1.);
        let Some(grip) = self.grip.take() else { return };
        let item = &self.items[grip.index];
        if item.returning {
            let id = item.tool.id;
            self.items[grip.index].returning = false;
            self.put_back(id);
            return;
        }
        let mut p = self.world.bodies[item.body].translation();
        let mut v = grip.velocity.xz().clamp_length_max(0.48);
        let local = p - self.prep_offset;
        let dock = self.prep_offset==Vec3::ZERO && !item.patient && v.length() < 0.32 && TRAY.contains(local);
        let mut yaw = grip.yaw;
        // Once the drawer closes, a dropped tool needs a real support.
        if !item.patient && !PREP.contains(local) {
            let home = item.tool.id.dock();
            let free = std::iter::once(home).chain(4..8).find(|&i| self.free(i)).unwrap_or(home);
            p = self.dock(free) + self.prep_offset + item.tool.id.def().offset + Vec3::Y*LIFT;
            yaw = 0.;
            v = Vec2::ZERO;
        } else if dock {
            let nearest = (0..4).min_by(|&a, &b| {
                slot(a).distance_squared(local).total_cmp(&slot(b).distance_squared(local))
            }).unwrap();
            let target = slot(nearest) + self.prep_offset + item.tool.id.def().offset;
            let close = (target - p).xz().length() < 0.095 * item.tool.handling.forgiveness;
            if close && self.items.iter().enumerate().all(|(i, other)| {
                i == grip.index || (self.world.bodies[other.body].translation() - target)
                    .xz().length() > 0.132
            }) {
                p.x = target.x;
                p.z = target.z;
                yaw = 0.;
                v = Vec2::ZERO;
            }
        }
        // Keep a fast release inside the rim even if it would otherwise fly
        // over the lip before touching down. Preserve the tangential velocity.
        let surface = if item.patient { self.patient } else { self.prep() };
        p = surface.clamp(p, item.tool.half, yaw);
        if item.patient && !self.support.is_empty() {
            p = self.clear_head(p,item.tool.half,yaw);
            let rotated = Mat3::from_rotation_y(yaw-surface.yaw).abs()*item.tool.half;
            p.y = p.y.max(self.above_patient(p,rotated,true));
            let end = p+Vec3::new(v.x,0.,v.y)*0.25;
            if self.clear_head(end,item.tool.half,yaw).distance_squared(end)>1e-8 { v=Vec2::ZERO; }
        }
        let landing = p + Vec3::new(v.x, 0., v.y) * 0.17;
        v = (surface.clamp(landing, item.tool.half, yaw) - p).xz() / 0.17;
        let body = &mut self.world.bodies[item.body];
        body.set_enabled(true);
        body.set_translation(p, true);
        body.set_rotation(Quat::from_rotation_y(yaw), true);
        body.set_linvel(Vec3::new(v.x, 0., v.y).clamp_length_max(0.48), true);
        body.set_angvel(Vec3::ZERO, true);
        body.wake_up(true);
    }

    fn follow(&mut self, target: Option<Vec3>, turn: f32) {
        let hover = self.grip.as_ref().and_then(|g| {
            let item = &self.items[g.index];
            (item.patient && !self.support.is_empty()).then(|| {
                let point = target.unwrap_or(self.world.bodies[item.body].translation());
                if self.prep_offset==Vec3::ZERO && target.is_some() {point.y} else {self.above_patient(point, item.tool.half, false)}
            })
        });
        let prep = self.prep();
        let Some(grip) = &mut self.grip else { return };
        if grip.start.is_some() { return; }
        let item = &self.items[grip.index];
        let body = &self.world.bodies[item.body];
        let mut surface = if item.patient { self.patient } else { prep };
        // A lifted drawer tool can track the cursor over the open drawer.
        if !item.patient && (item.returning || item.tool.tier == super::tools::ToolTier::Cheap) {
            let extra = super::tools::travel() * 0.5;
            surface.top.x -= extra;
            surface.half.x += extra;
        }
        if hover.is_some() { surface.half.y = surface.half.y.max(0.45) + item.tool.tip().length(); }
        let p = body.translation();
        grip.yaw += turn * DT * 2.5;
        let mut aim = target.unwrap_or(p);
        if item.patient && target.is_some() {
            aim -= Quat::from_rotation_y(grip.yaw)*item.tool.tip();
        }
        aim.y = hover.unwrap_or(surface.top.y + LIFT);
        let goal = surface.clamp(aim, item.tool.half, grip.yaw);
        let stiffness = 46. - 80. * item.tool.handling.wobble;
        grip.velocity += ((goal - p) * stiffness.powi(2) - grip.velocity * (2. * stiffness)) * DT;
        let mut next = surface.clamp(p + (grip.velocity * DT).clamp_length_max(0.025), item.tool.half, grip.yaw);
        let wobble = item.tool.handling.wobble * grip.velocity.x.clamp(-1., 1.);
        let rotation = Quat::from_rotation_y(grip.yaw + wobble);
        if !item.patient {
            // Project the lifted tool onto the drape. Resolve only closing motion,
            // leaving the solver in charge of the loose neighbour and the rim.
            let h = item.tool.half;
            let footprint = Cuboid::new(Vec3::new(h.x, 0.18, h.z));
            let mut pose = *body.position();
            pose.rotation = rotation;
            for other in &self.items {
                if other.patient || other.stowed || other.body == item.body { continue; }
                pose.translation = next;
                let b = &mut self.world.bodies[other.body];
                let shape = self.world.colliders[other.collider].shape();
                let Ok(Some(hit)) = bevy_rapier3d::rapier::parry::query::contact(
                    &pose, &footprint, b.position(), shape, 0.,
                ) else { continue };
                let n = hit.normal1;
                let approach = (next - p).dot(n);
                if approach <= 0. { continue; }
                next -= n * (-hit.dist).min(approach);
                let speed = (0.7 * approach / DT).clamp(0.24, 0.68);
                if approach / DT > 1.4 && b.linvel().dot(n) < 0.1 {
                    self.hard_bump = Some((item.tool.id, other.tool.id));
                }
                let impulse = (speed - b.linvel().dot(n)).max(0.) * b.mass();
                b.apply_impulse(n * impulse, true);
            }
        }
        if item.patient {
            let yaw = grip.yaw+wobble;
            next = self.clear_head(next,item.tool.half,yaw);
            let footprint = Mat3::from_rotation_y(yaw-self.patient.yaw).abs()*item.tool.half;
            if self.prep_offset==Vec3::ZERO && target.is_some() {
                // In the work field the held instrument follows the curved socket,
                // independent of adjacent raised parts under the far end of its grip.
                next.y=aim.y.max(self.patient.top.y+item.tool.half.y);
            } else {
                next.y=next.y.max(self.above_patient(next,footprint,true)+0.014);
            }
        }
        let body = &mut self.world.bodies[item.body];
        body.set_rotation(rotation, true);
        body.set_translation(next, true);
    }

    pub fn advance(&mut self, dt: f32, target: Option<Vec3>, turn: f32) -> Option<(ToolId, f32)> {
        self.caster_sound = None;
        self.hard_bump = None;
        if self.grip.is_none()
            && self.floor_drag.is_none()
            && self
                .docked_blade
                .is_none_or(|h| !self.world.bodies[h].is_enabled() || self.world.bodies[h].is_sleeping())
            && self.recoil == Vec2::ZERO
            && self.pan.as_ref().is_none_or(|p| p.sleeping(&self.world))
            && self.casters.iter().all(|c| self.world.bodies[c.body].is_sleeping())
            && self.items.iter().all(|i| !self.world.bodies[i.body].is_enabled() || self.world.bodies[i.body].is_sleeping())
        {
            self.cooldown = (self.cooldown - dt).max(0.);
            self.caster_cd = (self.caster_cd - dt).max(0.);
            return None;
        }
        self.remaining += dt.min(0.1);
        let mut impact = None;
        while self.remaining >= DT {
            self.remaining -= DT;
            self.cooldown = (self.cooldown - DT).max(0.);
            if let Some(pan) = &mut self.pan {
                pan.step(&mut self.world, DT);
            }
            let Vec2 { x, y } = self.recoil;
            self.recoil.y -= (900. * x + 41. * y) * DT;
            self.recoil.x = (x + self.recoil.y * DT).clamp(-0.002, 0.005);
            if self.recoil.abs().cmplt(Vec2::new(0.00004, 0.0008)).all() {
                self.recoil = Vec2::ZERO;
            }
            self.follow(target, turn);
            self.pull_floor();
            for item in &mut self.items {
                item.fall_speed = -self.world.bodies[item.body].linvel().y;
            }
            self.world.step();
            self.settle_floor();
            for item in &self.items {
                let body = &mut self.world.bodies[item.body];
                if !body.is_enabled() || body.is_sleeping() {
                    continue;
                }
                let supported = self
                    .world
                    .narrow_phase
                    .contact_pairs_with(item.collider)
                    .any(|pair| pair.total_impulse().y.abs() > 0.0001);
                if !supported {
                    continue;
                }
                if item.fall_speed > 0.38 && self.cooldown <= 0. {
                    if item.patient {
                        self.recoil.y = (item.fall_speed * 0.17).min(0.26);
                    }
                    if item.issued {
                        impact = Some((item.tool.id, item.fall_speed));
                    }
                    self.cooldown = 0.12;
                }
                let mut v = body.linvel();
                let brake = 1. - DT * 16. * item.tool.handling.friction;
                v.x *= brake;
                v.z *= brake;
                if v.xz().length_squared() < 0.00001 {
                    v.x = 0.;
                    v.z = 0.;
                }
                body.set_linvel(v, false);
            }
        }
        impact
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::Career;

    #[test]
    fn full_tray_settles_without_losing_a_bay() {
        let c = Career::new(false);
        for dt in [1. / 35., 1. / 60., 1. / 90., 1. / 120.] {
            let mut bench = Bench::new(super::super::scene::TablePlacement::default().surface());
            for id in super::super::tools::CATALOG {
                if id.tier() == super::super::tools::ToolTier::Proper {
                    bench.stock(id.quote(&c));
                }
            }
            bench.advance(dt, None, 0.);
            bench.blade(true);
            for _ in 0..180 {
                bench.advance(dt, None, 0.);
            }
            assert_eq!(bench.poses().count(), 4);
            let tool = ToolId::Strip.quote(&c);
            bench.spawn(tool, tool.id.dock());
            bench.grab(tool.id);
            for _ in 0..48 {
                bench.advance(dt, Some(slot(tool.id.dock())), 0.);
            }
            bench.release();
            for _ in 0..90 {
                bench.advance(dt, None, 0.);
            }
            assert!(bench.items.iter().all(|i| bench.world.bodies[i.body].is_sleeping()));
            for (tool, p, _, _) in bench.poses() {
                let d = p - slot(tool.id.dock());
                assert!(
                    d.xz().length() < 0.01 && (d.y - tool.half.y).abs() < 0.0025,
                    "{:?} at {p:?}, offset {d:?}, dt {dt}",
                    tool.id
                );
            }
        }
    }

    #[test]
    fn stock_reuses_the_settled_body_and_keeps_issuance_separate() {
        let mut bench = Bench::new(super::super::scene::TablePlacement::default().surface());
        let tool = ToolId::Forceps.quote(&Career::new(false));
        bench.stock(tool);
        let id = bench.items[0].body;
        bench.blade(true);
        for _ in 0..180 {
            bench.advance(DT, None, 0.);
        }
        let blade = bench.blade(true).unwrap().0;
        assert!(
            TRAY.contains(blade)
                && (blade.y - TRAY.top.y - super::super::tools::BLADE.docked_half().y).abs() < 0.003
        );
        let pos = bench.world.bodies[id].translation();
        assert!(TRAY.contains(pos) && (pos.y - TRAY.top.y - tool.half.y).abs() < 0.003);
        assert!(!bench.has(tool.id));
        bench.spawn(tool, tool.id.dock());
        assert_eq!(bench.items.len(), 1);
        assert!(bench.has(tool.id) && bench.items[0].body == id);
        bench.remove(tool.id);
        assert!(!bench.has(tool.id));
        assert!(bench.blade(false).is_none());
    }

    #[test]
    fn head_is_clear_even_after_a_fast_release() {
        let surface = Surface { top: Vec3::Y, half: Vec2::new(1.1,0.30),yaw:0. };
        let mut bench = Bench::new(surface);
        let mut parts = [(Vec3::ZERO,Vec3::splat(0.05));6];
        parts[1] = (Vec3::new(-0.45,0.12,0.),Vec3::splat(0.12));
        bench.support_patient(surface,parts);
        let tool=ToolId::Forceps.quote(&Career::new(false));
        bench.spawn(tool,0);
        bench.grab(tool.id);
        bench.transfer();
        bench.carry(1.);
        for _ in 0..80 { bench.advance(DT,Some(surface.top+parts[1].0),0.); }
        assert!(bench.poses().next().unwrap().1.x >= -0.29);
        bench.release();
        for _ in 0..60 { bench.advance(DT,None,0.); }
        assert!(bench.poses().next().unwrap().1.x >= -0.29);
    }

    #[test]
    fn count_tracks_patient_and_stowed_drawer_tool() {
        let surface = Surface { top: Vec3::Y, half: Vec2::new(1.1,0.30),yaw:0. };
        let mut bench = Bench::new(surface);
        for id in [ToolId::Forceps, ToolId::Pliers] {
            bench.spawn(id.quote(&Career::new(false)),id.dock());
            bench.grab(id);
            bench.transfer();
            bench.release();
            assert_eq!(bench.outstanding().next(),Some(id));
            bench.put_back(id);
            assert!(bench.outstanding().next().is_none());
            assert_eq!(bench.stowed(id),id==ToolId::Pliers);
            assert!(bench.has(id));
            bench.grab(id);
            bench.transfer();
            bench.transfer();
            bench.release();
            assert_eq!(bench.outstanding().count(),0);
            assert_eq!(bench.stowed(id),id==ToolId::Pliers);
        }
    }

    #[test]
    fn caster_rolls_upright_hits_the_wall_and_stops() {
        let surface = Surface { top: Vec3::Y, half: Vec2::new(1.1, 0.30), yaw: 0. };
        let mut bench = Bench::new(surface);
        let prop = &FLOOR_PROPS[0];
        let handle = bench.casters[0].body;
        let body = &mut bench.world.bodies[handle];
        body.apply_impulse(Vec3::X * (20. * prop.mass), true);
        body.set_angvel(Vec3::Y * 2., true);
        let mut farthest = prop.spawn.x;
        for _ in 0..360 {
            bench.advance(DT, None, 0.);
            let (p, q) = bench.floor_pose(0);
            assert!(p.y.abs() < 0.001 && (q * Vec3::Y).distance(Vec3::Y) < 0.001);
            assert!(p.x+prop.radius <= layout::RIGHT+0.01 && p.x-prop.radius>=layout::LEFT-0.01
                && p.z - prop.radius >= layout::BACK-0.01 && p.z + prop.radius <= layout::FRONT+0.01,
                "wall overrun at {p:?}, speed {:?}", bench.world.bodies[handle].linvel());
            farthest = farthest.max(p.x);
        }
        assert!(farthest > layout::RIGHT-prop.radius-0.035);
        let body = &bench.world.bodies[handle];
        assert!(body.is_sleeping() && body.linvel() == Vec3::ZERO && body.angvel() == Vec3::ZERO);
        bench.reset_floor();
        assert_eq!(bench.floor_pose(0), (prop.spawn, Quat::IDENTITY));
    }

    #[test]
    fn release_brakes_on_contact_and_carry_docks_without_jitter() {
        let surface = Surface { top: Vec3::Y, half: Vec2::new(1.1, 0.30), yaw: 0. };
        let mut bench = Bench::new(surface);
        let tool = ToolId::Pad.quote(&Career::new(false));
        bench.spawn(tool, 4);
        let handle = bench.items[0].body;
        let start = slot(4) + Vec3::Y * LIFT;
        let body = &mut bench.world.bodies[handle];
        body.set_translation(start, true);
        body.set_linvel(Vec3::new(0.39, 0., 0.), true);
        let mut sounds = 0;
        for _ in 0..48 {
            sounds += usize::from(bench.advance(DT, None, 0.).is_some());
        }
        let body = &bench.world.bodies[handle];
        assert!((body.translation().y - PREP.top.y - tool.half.y).abs() < 0.003);
        assert!(body.translation().x - start.x < 0.075);
        assert!(body.is_sleeping());
        assert_eq!(sounds, 1);
        bench.grab(tool.id);
        for _ in 0..72 {
            bench.advance(DT, Some(slot(1) + Vec3::X * 0.02), 0.);
        }
        bench.release();
        for _ in 0..48 { bench.advance(DT, None, 0.); }
        assert!(bench.world.bodies[handle].translation().distance(slot(1) + Vec3::Y * tool.half.y) < 0.004);
        bench.grab(tool.id);
        bench.transfer();
        bench.carry(1.);
        bench.release();
        for _ in 0..48 { bench.advance(DT, None, 0.); }
        assert!(bench.world.bodies[handle].translation().distance(surface.top + Vec3::Y * tool.half.y) < 0.004);
    }
}
