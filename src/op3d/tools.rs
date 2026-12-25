use bevy::prelude::*;

use crate::{career::Career, stock::{Lot, Supply, NIGHT_RISK}};
use super::{AMBER, CHARCOAL, TEAL, Room3d, exam::{self, DiagToolId}, physics};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToolId {
    Swab, Wipe, Forceps, Pliers, Strip, Tape, Dressing, Pad,
    Diagnostic(DiagToolId), Scalpel, CheapScalpel,
}
use ToolId::*;

use super::{
    procedure::Action,
    style::{self, MeshId, MeshSource},
};
#[derive(Clone, Copy, PartialEq, Eq)]
enum Design {
    Swab,
    Glass,
    Pack,
    Forceps,
    Holder,
    Roll,
    Probe,
    Blade,
}

#[derive(Clone, Copy)]
pub(super) struct ToolDef {
    id: ToolId,
    label: &'static str,
    pub source: MeshSource,
    design: Design,
    dock: usize,
    half: Vec3,
    pub grip: Vec3,
    tip: Vec3,
    pub pitch: f32,
    pub clearance: f32,
    action: Option<Action>,
    pub offset: Vec3,
}
impl ToolDef {

    fn bounds(&self, at: Vec3) -> Aabb3d {
        Aabb3d::new(at, self.half + Vec3::splat(0.007))
    }
    pub fn allows(&self, step: Action) -> bool {
        self.action == Some(step)
    }
}
const fn instrument(
    id: ToolId,
    label: &'static str,
    design: Design,
    dock: usize,
    half: Vec3,
    tip: f32,
    action: Action,
) -> ToolDef {
    ToolDef {
        id,
        label,
        design,
        dock,
        half,
        source: MeshSource::Procedural(MeshId::Bevel),
        offset: Vec3::ZERO,
        tip: Vec3::new(0., 0., -tip),
        grip: Vec3::new(0., 0.028, 0.062),
        pitch: -0.26,
        clearance: half.y,
        action: Some(action),
    }
}
const PACK: Vec3 = Vec3::new(0.049, 0.008, 0.075);
const CLAMP: Vec3 = Vec3::new(0.040, 0.010, 0.086);
const DEFINITIONS: [ToolDef; 8] = [
    ToolDef {
        source: MeshSource::Procedural(MeshId::Hex),
        ..instrument(
            Swab,
            "ANTISEPTIC SWAB",
            Design::Swab,
            0,
            Vec3::new(0.022, 0.012, 0.075),
            0.054,
            Action::Clean,
        )
    },
    ToolDef {
        grip: Vec3::new(0.026,0.023,0.012),
        pitch: 0.,
        ..instrument(Wipe, "OFFICE VODKA", Design::Glass, 4, Vec3::new(0.033,0.022,0.039),0.018,Action::Clean)
    },
    instrument(Forceps, "FORCEPS", Design::Forceps, 1, CLAMP, 0.083, Action::Extract),
    instrument(Pliers, "LOOSE PLIERS", Design::Forceps, 5, CLAMP, 0.083, Action::Extract),
    instrument(Strip, "SUTURE KIT", Design::Holder, 2, CLAMP, 0.083, Action::Seal),
    ToolDef {
        source: MeshSource::Procedural(MeshId::Loop),
        ..instrument(
            Tape,
            "BUDGET KIT",
            Design::Roll,
            6,
            Vec3::new(0.047, 0.015, 0.047),
            0.029,
            Action::Seal,
        )
    },
    instrument(Dressing, "STERILE DRESSING", Design::Pack, 3, PACK, 0.0465, Action::Seal),
    instrument(Pad, "OFF-BRAND PAD", Design::Pack, 7, PACK, 0.0465, Action::Seal),
];
// The two blades share the clear centre channel, outside the eight kit bays.
// Local +Z runs from the tip to the butt of each docked instrument.
const BLADE_HALF: Vec3 = Vec3::new(0.008, 0.0105, 0.087);
pub const BLADE: ToolDef = ToolDef {
    source: MeshSource::Procedural(MeshId::Blade),
    offset: Vec3::new(0.012, 0., 0.),
    pitch: 0.34,
    grip: Vec3::new(0., 0., 0.042),
    clearance: 0.00055,
    ..instrument(Scalpel, "PROPER SCALPEL", Design::Blade, DEFINITIONS.len(), BLADE_HALF, BLADE_HALF.z, Action::Access)
};
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToolVisualStyle { Rusty, CleanSurgical }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ToolCategory { Scalpel }

// SCALABILITY: register an instrument once. The inventory handle links its
// bay, cost, physical envelope and both model instances. A new category
// supplies a contact handler, while more blades use the same sweep.
#[derive(Clone, Copy)]
pub(super) struct ToolSpec {
    pub id: &'static str,
    pub tool: ToolId,
    pub display_name: &'static str,
    pub category: ToolCategory,
    pub use_cost: i32,
    pub cut_speed: f32,
    pub cut_width: f32,
    pub cut_depth: f32,
    pub off_line_trauma_mult: f32,
    pub visual_style: ToolVisualStyle,
    pub edge_loss: f32,
    pub dock_x: f32,
    pub tier: ToolTier,
}

pub(super) const CHEAP: ToolSpec = ToolSpec {
    id: "cheap_rusty_scalpel", tool: CheapScalpel, display_name: "RUSTY SCALPEL",
    category: ToolCategory::Scalpel, use_cost: 0, cut_speed: 1.65,
    cut_depth: 0.0048, cut_width: 0.0062, off_line_trauma_mult: 1.65,
    visual_style: ToolVisualStyle::Rusty, edge_loss: 8., dock_x: -0.012, tier: ToolTier::Cheap,
};
pub(super) const PRECISION: ToolSpec = ToolSpec {
    id: "proper_scalpel", tool: Scalpel, display_name: "PROPER SCALPEL",
    category: ToolCategory::Scalpel, use_cost: 35, cut_speed: 0.94,
    cut_depth: 0.0014, cut_width: 0.0024, off_line_trauma_mult: 0.8,
    visual_style: ToolVisualStyle::CleanSurgical, edge_loss: 0., dock_x: 0.012, tier: ToolTier::Proper,
};
pub(super) const SCALPELS: &[ToolSpec] = &[PRECISION, CHEAP];
pub(super) const CATALOG: [ToolId; DEFINITIONS.len()] = {
    let mut list = [Swab; DEFINITIONS.len()];
    let mut i = 0;
    while i < list.len() {
        list[i] = DEFINITIONS[i].id;
        i += 1;
    }
    list
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToolTier { Proper, Cheap }

#[derive(Clone, Copy)]
pub(super) struct ToolReliability {
    pub catch_chance: f32,
    pub slip_drift: f32,
    pub speed_mult: f32,
    pub stress_mult: f32,
}

const PROPER: ToolReliability = ToolReliability {
    catch_chance: 1., slip_drift: 0., speed_mult: 1., stress_mult: 1.,
};
const WORN: ToolReliability = ToolReliability {
    catch_chance: 0.73, slip_drift: 0.006, speed_mult: 0.74, stress_mult: 1.45,
};
const RELIABILITY: &[(ToolId,ToolReliability)] = &[
    (Wipe, ToolReliability { catch_chance: 0.76, ..WORN }),
    (Pliers, ToolReliability { catch_chance: 0.62, slip_drift: 0.009, stress_mult: 1.9, ..WORN }),
    (Tape, ToolReliability { catch_chance: 0.66, speed_mult: 0.62, ..WORN }),
    (Pad, ToolReliability { catch_chance: 0.80, slip_drift: 0.004, ..WORN }),
];

impl ToolReliability {
    pub fn catches(self, seed: u64, step: u8, pass: u32) -> bool {
        let mut rng = super::patient::Dice(seed ^ (u64::from(step)<<40)
            ^ u64::from(pass).wrapping_mul(0x9e3779b97f4a7c15));
        (rng.next()%10000) < (self.catch_chance*10000.) as u32
    }
}

#[derive(Clone, Copy)]
pub(super) struct Handling {
    pub friction: f32,
    pub wobble: f32,
    pub forgiveness: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Tool {
    pub id: ToolId,
    pub tier: ToolTier,
    pub cost: i32,
    pub risk_weight: u8,
    pub handling: Handling,
    pub half: Vec3,
    pub lot: Option<Lot>,
}

impl ToolId {
    pub fn room(self) -> Room3d {
        if matches!(self, Diagnostic(_)) { Room3d::Exam } else { Room3d::Op }
    }

    pub fn def(self) -> ToolDef {
        match self {
            Scalpel | CheapScalpel => {
                let spec = self.scalpel().unwrap();
                ToolDef {
                    id: self, label: spec.display_name,
                    dock: BLADE.dock + SCALPELS.iter().position(|row| row.id == spec.id).unwrap(),
                    offset: Vec3::new(spec.dock_x, 0., 0.), ..BLADE
                }
            }
            Diagnostic(id) => ToolDef {
                action: None,
                ..instrument(
                    self,
                    id.spec().name,
                    Design::Probe,
                    id as usize,
                    id.spec().half * EXAM_SCALE,
                    0.050 * EXAM_SCALE,
                    Action::Verify,
                )
            },
            _ => DEFINITIONS[CATALOG.iter().position(|&id| id == self).unwrap()],
        }
    }
    pub fn scalpel(self) -> Option<ToolSpec> {
        SCALPELS.iter().copied().find(|s| s.tool == self && s.category == ToolCategory::Scalpel)
    }

    pub fn name(self) -> &'static str {
        self.def().label
    }

    pub fn from_lot(lot: Lot) -> Self {
        match (lot.kind,lot.shady) {
            (Supply::Film,false) => Swab, (Supply::Film,true) => Wipe,
            (Supply::Frost,false) => Dressing, (Supply::Frost,true) => Pad,
        }
    }

    pub fn tier(self) -> ToolTier {
        match self {
            Diagnostic(id) => id.spec().tier,
            Scalpel | CheapScalpel => self.scalpel().unwrap().tier,
            Wipe | Pliers | Tape | Pad => ToolTier::Cheap,
            _ => ToolTier::Proper,
        }
    }

    pub fn reliability(self) -> ToolReliability {
        RELIABILITY.iter().find(|row| row.0==self).map_or_else(||
            if self.tier()==ToolTier::Cheap { WORN } else { PROPER }, |row| row.1)
    }

    fn half(self)->Vec3{self.def().half}
    pub fn dock(self)->usize{self.def().dock}
    pub fn drawer_slot(self) -> usize {
        if self.scalpel().is_some() { self.dock() } else { self.dock() % (CATALOG.len()/2) }
    }

    pub fn quote(self, c: &Career) -> Tool {
        let (lot, cost) = match self {
            Diagnostic(id) => (None,id.spec().cost),
            Scalpel | CheapScalpel => (None,0), // The incision pays, never the pickup.
            Strip => (None,18), Tape => (None,4),
            Forceps => (None,32), Pliers => (None,9),
            Swab | Wipe | Dressing | Pad => {
                let kind = if matches!(self,Swab|Wipe) { Supply::Film } else { Supply::Frost };
                let (lot,price) = c.offer_pack(kind,self.tier()==ToolTier::Cheap);
                (Some(lot),price)
            }
        };
        let tier = self.tier();
        let (risk_weight,friction,wobble,forgiveness) = match tier {
            ToolTier::Proper => (1,1.8,0.,1.),
            ToolTier::Cheap => (2,1.1,0.055,0.80),
        };
        let wobble = if self.scalpel().is_some() { 0. } else { wobble };
        let half = self.half();
        Tool { id: self, tier, cost, risk_weight, lot, half,
            handling: Handling { friction, wobble, forgiveness } }
    }
}

// The same tip coordinate drives pointer placement, contact and visual tilt.
pub(super) const SWAB_RADIUS: f32 = 0.021;
const EXAM_SCALE: f32 = 0.72;

impl Tool {
    pub fn tip(self) -> Vec3 {
        self.id.def().tip
    }

    #[cfg(test)]
    pub fn risk(self) -> &'static str {
        match self.risk_weight {
            1 => "RISK: LOW",
            2 => "RISK: MED",
            _ => "RISK: HIGH",
        }
    }

    pub fn blocked(self, c: &Career) -> Option<&'static str> {
        if self.cost > c.cash {
            return Some("LOW CASH");
        }
        let lot = self.lot?;
        c.order_block(self.cost, lot.shady).map(|_| {
            if lot.shady && c.embargo { "EMBARGO" }
            else if c.stock.count() >= c.capacity() { "STOCK FULL" }
            else { "SUSPICION LIMIT" }
        })
    }

    pub fn buy(self, c: &mut Career) -> Result<Option<usize>, &'static str> {
        if let Some(reason) = self.blocked(c) {
            return Err(reason);
        }
        let mut slot = None;
        if let Some(lot) = self.lot {
            let i = c.stock.slots.iter().position(Option::is_none).ok_or("STOCK FULL")?;
            c.stock.slots[i] = Some(lot);
            if lot.shady {
                c.add_heat(NIGHT_RISK);
            }
            slot = Some(i);
        }
        c.spend(self.cost);
        c.stock.spent += self.cost;
        if c.survival.active {
            c.survival.ledger.tools += self.cost;
            c.daily.daily_cash_delta -= self.cost;
        }
        Ok(slot)
    }
}

#[derive(Component)]
pub(super) struct Model(pub ToolId);

#[derive(Component)]
pub(super) struct DrawerModel(pub Room3d);

#[derive(Component)]
pub(super) struct ReturnBay(pub ToolId, pub bool);

#[derive(Component)]
pub(super) struct Residue(ToolId);

pub(super) fn return_bays(work: Res<super::Workspace>,rig: Res<super::Rig>,
    mut bays: Query<(&ReturnBay,&mut Visibility)>,
    mut marks: Query<(&Residue,&mut Visibility),Without<ReturnBay>>) {
    let notes = work.case.plan.summary.shortcuts;
    for (mark,mut vis) in &mut marks {
        vis.set_if_neq(if notes.dirty(mark.0) {Visibility::Inherited} else {Visibility::Hidden});
    }
    let count = rig.room==Room3d::Op && work.case.plan.current().kind==super::procedure::Action::Count;
    for (bay,mut vis) in &mut bays {
        let out = work.bench.outstanding().any(|id| id==bay.0);
        let show = count && !notes.dirty(bay.0) && if bay.1 { !out && work.case.plan.summary.used.contains(&bay.0) } else { out };
        vis.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
    }
}

pub(super) fn catalog(room: Room3d, i: usize) -> ToolId {
    if room != Room3d::Exam { CATALOG[i] }
    else { Diagnostic(exam::TOOLS[i].id) }
}

fn count(room: Room3d) -> usize {
    if room==Room3d::Exam { exam::TOOLS.len() } else { CATALOG.len() }
}

// Model follows the same Bench body used for picking, carrying and returns.
// One tip-local model for tray, hand and cutting close-up.
pub(super) fn blade_model(commands: &mut Commands, parent: Entity, kit: &super::fx::Kit, style: ToolVisualStyle) {
    let edge = match style {
        ToolVisualStyle::Rusty => &kit.worn,
        ToolVisualStyle::CleanSurgical => &kit.rail,
    };
    commands.spawn((ChildOf(parent), Mesh3d(kit.blade.clone()), MeshMaterial3d(edge.clone()),
        Transform::IDENTITY, bevy::light::NotShadowCaster));
    let mut piece = |x: f32, y: f32, size: Vec3, roll: f32, mat: &Handle<StandardMaterial>| {
        commands.spawn((
            ChildOf(parent), Mesh3d(kit.rounded.clone()), MeshMaterial3d(mat.clone()),
            Transform::from_xyz(x,y,0.).with_rotation(Quat::from_rotation_z(roll)).with_scale(size),
            bevy::light::NotShadowCaster,
        ));
    };
    match style {
        ToolVisualStyle::Rusty => {
            piece(0.010, -0.0004, vec3(0.005,0.004,0.002), -0.15, &kit.residue);
            piece(0.016, 0.0003, vec3(0.004,0.0048,0.0023), 0.07, &kit.residue);
            piece(0.054, 0., vec3(0.055,0.0092,0.0066), -0.016, &kit.residue);
            for (x, roll) in [(0.036, -0.16), (0.044, 0.08), (0.072, -0.1)] {
                piece(x, 0., vec3(0.0056,0.010,0.0071), roll, &kit.worn);
            }
        }
        ToolVisualStyle::CleanSurgical => {
            piece(0.055, 0., vec3(0.065,0.0085,0.006), 0., &kit.sterile);
            piece(0.026, 0., vec3(0.004,0.0089,0.0065), 0., &kit.nylon);
            piece(0.079, 0., vec3(0.003,0.009,0.0065), 0., &kit.rail);
        }
    }
}

pub(super) fn scalpel(commands: &mut Commands, parent: Entity, kit: &super::fx::Kit) {
    for spec in SCALPELS {
        let root = commands.spawn((
            ChildOf(parent), Model(spec.tool), super::patient::Motion,
            Transform::default(), Visibility::Hidden,
        )).id();
        let tip = commands.spawn((
            ChildOf(root), Visibility::Inherited,
            Transform::from_translation(BLADE.tip)
                .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(1.9)),
        )).id();
        blade_model(commands, tip, kit, spec.visual_style);
    }
}
// Local to PREP.top. The rear lip must remain inside the cabinet at full travel.
const CABINET_OFFSET: Vec3 = Vec3::new(0.,-0.150,0.);
const CABINET_HALF: Vec2 = Vec2::new(0.342,0.304);
const DRAWER_OFFSET: Vec3 = Vec3::new(-0.190,-0.112,0.036);
const DRAWER_SIZE: Vec3 = Vec3::new(0.322,0.112,0.462);
const RAIL_SPAN: f32 = 0.412;
const MIN_ENGAGEMENT: f32 = 0.020;
pub(super) const DRAWER_OPEN_DISTANCE: f32 = 0.292;
const DRAWER_SPEED: f32 = 3.8;

pub(super) fn travel() -> f32 {
    let edge = CABINET_OFFSET.x - CABINET_HALF.x;
    DRAWER_OPEN_DISTANCE.clamp(0.,DRAWER_OFFSET.x+DRAWER_SIZE.x*0.5-edge-MIN_ENGAGEMENT)
}

const HANDLE: Vec3 = Vec3::new(-0.208,0.056,0.);
const HANDLE_HALF: Vec3 = Vec3::new(0.054,0.058,0.190);

#[derive(Default)]
pub(super) struct Drawer {
    pub open: bool,
    slide: f32,
}

impl Drawer {
    pub fn close(&mut self) { self.open = false; }

    pub fn tick(&mut self, dt: f32) {
        let travel = dt*DRAWER_SPEED;
        self.slide = (self.slide + if self.open { travel } else { -travel }).clamp(0.,1.);
    }

    pub fn position(&self) -> Vec3 {
        let t = self.slide*self.slide*(3.-2.*self.slide);
        physics::PREP.top + DRAWER_OFFSET - Vec3::X*(travel()*t)
    }

    pub fn extended() -> physics::Surface {
        physics::Surface {
            top: physics::PREP.top + DRAWER_OFFSET - Vec3::X * travel(),
            half: DRAWER_SIZE.xz() * 0.5,
            yaw: 0.,
        }
    }

    pub fn offset(&self) -> Option<Vec3> {
        (self.slide > 0.).then(|| self.position() - Self::extended().top)
    }

    pub fn catches(&self, cursor: Vec3) -> bool {
        self.open && self.slide > 0.9 && Self::extended().contains(cursor) && !physics::PREP.contains(cursor)
    }

    pub fn handle(&self, ray: Ray3d) -> bool {
        static BOUNDS: std::sync::LazyLock<Aabb3d> = std::sync::LazyLock::new(|| Aabb3d::new(HANDLE,HANDLE_HALF));
        let local = Ray3d::new(ray.origin-self.position(),ray.direction);
        RayCast3d::from_ray(local,5.).aabb_intersection_at(&BOUNDS).is_some()
    }

    pub fn source(&self, id: ToolId) -> Option<Vec3> {
        if id.scalpel().is_some() { return None; }
        let cheap = id.tier() == ToolTier::Cheap;
        let mut p = if cheap && id.room()==Room3d::Exam {
            physics::TRAY.top
        } else if id.room()==Room3d::Exam { physics::exam_slot(id.dock()) }
        else { physics::slot(id.drawer_slot()) };
        if cheap {
            if self.slide==0. { return None; }
            p += self.position()-physics::TRAY.top;
        }
        Some(p + Vec3::Y*(id.half().y+0.001)+id.def().offset)
    }

    pub fn pick(&self, ray: Ray3d, room: Room3d, bench: &physics::Bench) -> Option<ToolId> {
        (0..count(room))
            .filter_map(|i| {
                let id = catalog(room, i);
                if !bench.at_source(id)
                    || (id.tier() == ToolTier::Cheap && (!self.open || self.slide < 0.98 || bench.drawer_occupied(id)))
                {
                    return None;
                }
                let p = self.source(id)?;
                let bounds = id.def().bounds(p);
                RayCast3d::from_ray(ray, 5.).aabb_intersection_at(&bounds).map(|d| (id, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }
}

pub(super) fn furnish(
    commands: &mut Commands, rooms: &super::Rooms, cache:&mut style::MeshCache, kit:&super::fx::Kit,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>,
) {
    use physics::{PREP, TRAY};
    let cylinder=cache.get(MeshId::Hex,meshes);
    let ring=cache.get(MeshId::Loop,meshes);
    let cabinet = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(115,132,137), perceptual_roughness: 0.78, ..default()
    });
    let cube=kit.rounded.clone();
    let steel=kit.rail.clone();
    let mut matte=|color|cache.matte(color,materials);
    let liner = matte(style::SLATE);
    let dark = matte(CHARCOAL);
    let white = matte(super::lighting::CLOTH);
    let teal = matte(TEAL);
    let tape = matte(Color::srgb_u8(178, 153, 113));
    let rust = kit.residue.clone();
    let red = matte(Color::srgb_u8(121, 57, 48));
    let amber = matte(AMBER);

    for kind in [Room3d::Exam, Room3d::Op] {
        let room = rooms.get(kind).root;
        let station = if kind==Room3d::Exam { super::Station::Tray } else { super::Station::PrepTable };
        let highlight = super::scene::Highlight::new(station,&cabinet,materials);
        let part = |c: &mut Commands, parent, mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, pos, size, rot| {
            let mut item = c.spawn((ChildOf(parent), Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()),
                Transform::from_translation(pos).with_scale(size).with_rotation(rot)));
            if size.min_element()<0.018 { item.insert(bevy::light::NotShadowCaster); }
            item.id()
        };
        let rack = if kind == Room3d::Exam {
            commands.spawn((ChildOf(room), Visibility::Inherited,
                Transform::from_translation(exam::TRAY_TOP - PREP.top))).id()
        } else { room };
        let top = PREP.top;
        let floor = if kind==Room3d::Exam { exam::TRAY_TOP.y } else { top.y };
        let bay = top + CABINET_OFFSET;
        let w = CABINET_HALF.x * 2.;
        let d = CABINET_HALF.y * 2.;
        // A solid plinth sits on the floor. The two cheeks leave an open slot above it.
        let height = floor + CABINET_OFFSET.y - 0.08;
        if kind==Room3d::Exam {
            part(commands,rack,&cube,&dark,top-Vec3::Y*(floor-0.04),vec3(w-0.06,0.08,d-0.05),Quat::IDENTITY);
            part(commands,rack,&cube,&cabinet,bay-Vec3::Y*(height*0.5),vec3(w,height,d),Quat::IDENTITY);
        } else {
            // The four imported legs meet the underside of the drawer housing.
            part(commands,rack,&cube,&steel,bay-Vec3::Y*0.008,vec3(w,0.016,d),Quat::IDENTITY);
            part(commands,rack,&cube,&liner,top-Vec3::Y*(floor-0.22),vec3(w-0.01,0.026,d-0.01),Quat::IDENTITY);
        }
        let housing=part(commands,rack,&cube,&cabinet,top-Vec3::Y*0.014,vec3(w+0.012,0.028,d+0.012),Quat::IDENTITY);
        commands.entity(housing).insert(highlight);
        part(commands,rack,&cube,&liner,top+vec3(0.15,-0.087,0.),vec3(w-0.30,0.122,d),Quat::IDENTITY);
        for side in [-1.,1.] {
            let z = DRAWER_OFFSET.z+side*0.252;
            part(commands,rack,&cube,&cabinet,top+vec3(-0.172,-0.088,z),vec3(0.34,0.124,0.03),Quat::IDENTITY);
            part(commands,rack,&cube,&dark,top+vec3(-0.16,-0.101,z-side*0.016),vec3(0.364,0.038,0.012),Quat::IDENTITY);
        }
        if kind==Room3d::Exam { for i in 0..3 {
            let front = bay+vec3(0.,-height*(i as f32+0.5)/3.,CABINET_HALF.y);
            part(commands,rack,&cube,&liner,front,vec3(w-0.054,height/3.-0.022,0.012),Quat::IDENTITY);
            part(commands,rack,&cube,&steel,front+vec3(0.,0.018,0.018),vec3(0.20,0.024,0.028),Quat::IDENTITY);
        }}
        for (center, half) in PREP.rails() {
            part(commands, rack, &cube, &liner, center, half * 2., Quat::IDENTITY);
        }
        let t = TRAY.top;
        part(commands,rack,&cube,&steel,t-Vec3::Y*0.006,vec3(0.302,0.012,0.420),Quat::IDENTITY);
        part(commands,rack,&cube,&teal,t,vec3(0.288,0.002,0.406),Quat::IDENTITY);
        for side in [-1.,1.] {
            part(commands,rack,&cube,&steel,t+vec3(side*0.148,0.006,0.),vec3(0.006,0.012,0.42),Quat::IDENTITY);
            part(commands,rack,&cube,&steel,t+vec3(0.,0.006,side*0.207),vec3(0.29,0.012,0.006),Quat::IDENTITY);
        }
        for size in [vec3(0.286,0.004,0.006),vec3(0.006,0.004,0.4)] {
            part(commands,rack,&cube,&steel,t,size,Quat::IDENTITY);
        }
        let drawer = commands.spawn((ChildOf(rack), DrawerModel(kind), Visibility::Inherited,
            Transform::from_translation(PREP.top+DRAWER_OFFSET))).id();
        part(commands,drawer,&cube,&liner,vec3(0.,-0.007,0.),vec3(DRAWER_SIZE.x,0.014,DRAWER_SIZE.z),Quat::IDENTITY);
        part(commands,drawer,&cube,&steel,vec3(-0.164,0.042,0.),vec3(0.022,DRAWER_SIZE.y,DRAWER_SIZE.z+0.028),Quat::IDENTITY);
        for side in [-1.,1.] {
            let side_z = side*(DRAWER_SIZE.z*0.5-0.005);
            part(commands,drawer,&cube,&steel,vec3(0.,0.018,side_z),vec3(DRAWER_SIZE.x,0.052,0.01),Quat::IDENTITY);
            part(commands,drawer,&cube,&steel,vec3((RAIL_SPAN-DRAWER_SIZE.x)*0.5,0.012,side_z+side*0.009),
                vec3(RAIL_SPAN,0.020,0.012),Quat::IDENTITY);
            part(commands,drawer,&cube,&dark,vec3(-0.19,0.054,side*0.115),vec3(0.04,0.028,0.025),Quat::IDENTITY);
        }
        part(commands,drawer,&cube,&steel,HANDLE,vec3(0.036,0.038,0.27),Quat::IDENTITY);
        part(commands,drawer,&cube,&teal,HANDLE+Vec3::Y*0.020,vec3(0.028,0.003,0.16),Quat::IDENTITY);
        part(commands,drawer,&cube,&steel,vec3(0.155,0.014,0.),vec3(0.01,0.038,0.444),Quat::IDENTITY);

        for i in 0..count(kind) {
            let id = catalog(kind, i);
            if kind==Room3d::Op {
                // Both rows are indexed by dock, including the four drawer return bays.
                let at = physics::slot(id.dock())+id.def().offset+Vec3::Y*0.004;
                for filled in [false,true] {
                    let marker = commands.spawn((ReturnBay(id,filled),ChildOf(rack),Visibility::Hidden,
                        Transform::from_translation(at))).id();
                    let ink = if filled { &white } else { &amber };
                    let n = if filled { 1 } else { 4 };
                    for side in [-1.,1.] {
                        for i in 0..n {
                            let t = (i as f32+0.5)/n as f32-0.5;
                            let len = if filled {1.} else {0.15};
                            part(commands,marker,&cube,ink,vec3(side*0.056,0.,0.17*t),
                                vec3(0.006,0.002,0.17*len),Quat::IDENTITY);
                            part(commands,marker,&cube,ink,vec3(0.112*t,0.,side*0.085),
                                vec3(0.112*len,0.002,0.006),Quat::IDENTITY);
                        }
                    }
                }
            }
            let root = commands.spawn((ChildOf(room), Model(id), Transform::default(), Visibility::Hidden)).id();
            if kind==Room3d::Op {
                let half = id.half();
                let stain = part(commands,root,&cube,&rust,
                    vec3(0.,half.y,-0.75*half.z),vec3(half.x*0.68,0.002,half.z*0.28),Quat::IDENTITY);
                commands.entity(stain).insert((Residue(id),Visibility::Hidden));
            }
            let def = id.def();
            let jaws = (def.design == Design::Forceps).then(|| [-1.,1.].map(|side| {
                commands.spawn((ChildOf(root),Jaw(id,side),super::patient::Motion,Transform::from_translation(HINGE),Visibility::Inherited)).id()
            }));
            // Dimensions and offsets on the modelling bench are millimetres, relative to the body centre.
            let mut piece = |shape, mat, pos: [f32; 3], size: [f32; 3], yaw| {
                let unit = if kind == Room3d::Exam { EXAM_SCALE } else { 1. } * 0.001;
                let (parent,origin) = if let Some(joints) = jaws && pos[0]!=0. {
                    // Cross the handles at the pin, so finger rings close with the tips.
                    let jaw = (pos[0]>0.) ^ (pos[2]>0.);
                    (joints[usize::from(jaw)],HINGE)
                } else { (root, Vec3::ZERO) };
                let detail = part(commands, parent, shape, mat, Vec3::from_array(pos) * unit - origin,
                    Vec3::from_array(size) * unit, Quat::from_rotation_y(yaw));
                commands.entity(detail).insert(bevy::light::NotShadowCaster);
            };
            let shape = cache.resolve(def.source, meshes);
            if let MeshSource::Gltf(_) = def.source {
                part(commands, root, &shape, &steel, Vec3::ZERO, Vec3::ONE, Quat::IDENTITY);
                continue;
            }
            let proper = id.tier() == ToolTier::Proper;
            let trim = if proper { &teal } else { &tape };
            match def.design {
                Design::Probe => {
                    piece(&shape, &white, [0., 0., 12.], [45., 34., 119.], 0.);
                    piece(&shape, &liner, [0., 0., -50.], [86., 33., 36.], 0.);
                    piece(&shape, if proper { &teal } else { &amber }, [0., 17., -4.], [37., 3., 46.], 0.);
                }
                Design::Swab => {
                    piece(&cube, &steel, [0., 0., 14.], [12., 11., 120.], 0.);
                    piece(&cube, &teal, [0., 0., 53.], [14., 13., 31.], 0.);
                    piece(&shape, &white, [0., 0., -51.], [40., 23., 46.], 0.);
                }
                Design::Roll => {
                    piece(&shape, &tape, [0., 0., 0.], [93., 110., 93.], 0.);
                    piece(&cube, &white, [22., 0., 18.], [42., 26., 12.], -0.6);
                }
                Design::Glass => {
                    // Frosted office tumbler and improvised pad share one upright body.
                    piece(&cylinder, &liner, [0.,-2.,5.], [62.,34.,62.], 0.);
                    piece(&cylinder, &white, [0.,16.,5.], [65.,7.,65.], 0.);
                    piece(&cylinder, &teal, [0.,20.,5.], [55.,3.,55.], 0.);
                    piece(&shape, &tape, [0.,-19.,-13.], [53.,6.,52.], 0.);
                }
                Design::Pack => {
                    piece(&shape, &white, [0., 0., 0.], [94., 14., 146.], 0.);
                    for z in [-44., 44.] {
                        piece(&shape, trim, [0., 8., z], [94., 3., 15.], 0.);
                    }
                }
                Design::Holder | Design::Forceps => {
                    let metal = if proper { &steel } else { &rust };
                    let holder = def.design == Design::Holder;
                    for side in [-1., 1.] {
                        piece(&shape, metal, [side * 6., 0., -34.], [11., 14., 53.], -side * 0.19);
                        piece(&shape, metal, [side * 6., 0., -69.], [8., 11., 30.], side * 0.315);
                        piece(&shape, metal, [side * 12., 0., 14.], [11., 13., 61.], side * 0.32);
                        if proper {
                            piece(
                                &ring,
                                if holder { &white } else { metal },
                                [side * 20., 0., 58.],
                                [38., 52., 53.],
                                side * 0.08,
                            );
                        } else {
                            piece(&shape, &red, [side * 22., 0., 46.], [23., 20., 76.], side * 0.24);
                            piece(&shape, &tape, [side * 24., 1., 55.], [24., 21., 13.], side * 0.24);
                        }
                    }
                    piece(&cylinder, &liner, [0., 0., -11.], [26., 18., 26.], 0.);
                    piece(&cylinder, &white, [0., 9., -11.], [12., 3., 12.], 0.);
                    if holder {
                        piece(&shape, trim, [0., 0., 19.], [32., 8., 11.], 0.);
                    }
                }
                Design::Blade => unreachable!("access tool is issued from its separate dock"),
            }
            let tag = match id {
                Tape => [31.,14.,0.],
                Pliers => [22.,12.,44.],
                Wipe => [0.,22.,5.],
                Pad => [31.,10.,-60.],
                _ => continue,
            };
            piece(&cylinder, &amber, tag, [19.,3.,19.], 0.);
        }
    }
}

const HINGE: Vec3 = Vec3::new(0.,0.,-0.011);
#[derive(Component)]
pub(super) struct Jaw(ToolId,f32);

pub(super) fn hinge(work:Res<super::Workspace>, mouse:Res<ButtonInput<MouseButton>>,
    time:Res<Time>,mut jaws:Query<(&Jaw,&mut Transform)>) {
    let held = work.bench.held();
    let t = 1.-(-36.*time.delta_secs()).exp();
    for (&Jaw(id,side),mut pivot) in &mut jaws {
        let clamped = held == Some(id) && mouse.pressed(MouseButton::Right);
        let target = Quat::from_rotation_y(if clamped {side*0.017} else {-side*0.135});
        if pivot.rotation != target {
            pivot.rotation = if pivot.rotation.dot(target).abs()>0.999999 {target}
                else {pivot.rotation.slerp(target,t)};
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_instrument_uses_its_own_geometry_and_action() {
        let custom = ToolDef {
            label: "TEST",
            half: vec3(0.015, 0.01, 0.032),
            offset: Vec3::Z * 0.03,
            action: Some(Action::Seal),
            ..Swab.def()
        };
        let at = physics::slot(custom.dock) + custom.offset;
        let hit = |x| {
            RayCast3d::from_ray(Ray3d::new(at + vec3(x, 1., 0.), Dir3::NEG_Y), 2.)
                .aabb_intersection_at(&custom.bounds(at))
                .is_some()
        };
        assert!(hit(0.) && !hit(0.026));
        assert!(custom.allows(Action::Seal) && !custom.allows(Action::Clean));
    }

    #[test]
    fn lean_catalog_has_only_four_pairs_and_two_probes() {
        assert_eq!(count(Room3d::Op),8);
        assert_eq!(count(Room3d::Exam),2);
        for i in 0..2 {
            assert_eq!(catalog(Room3d::Exam,i).dock(),i);
            assert_eq!(catalog(Room3d::Exam,i).tier(),[ToolTier::Proper,ToolTier::Cheap][i]);
        }
    }

    #[test]
    fn catches_vary_by_pass_and_repeat_for_seed() {
        for pair in CATALOG.as_chunks::<2>().0 {
            let proper = pair[0].reliability();
            let cheap = pair[1].reliability();
            let mut successes = 0;
            for pass in 0..100 {
                assert!(proper.catches(81,2,pass));
                let caught = cheap.catches(81,2,pass);
                assert_eq!(caught,cheap.catches(81,2,pass));
                successes += i32::from(caught);
            }
            assert!((35..95).contains(&successes));
            assert!(cheap.slip_drift>0. && cheap.stress_mult>1. && cheap.speed_mult<1.);
        }
    }

    #[test]
    fn drawer_never_leaves_the_runners() {
        let mut drawer = Drawer { open: true, ..default() };
        for _ in 0..32 {
            drawer.tick(0.012);
            let front = drawer.position().x - physics::PREP.top.x - DRAWER_SIZE.x*0.5;
            let edge = CABINET_OFFSET.x-CABINET_HALF.x;
            assert!(front+DRAWER_SIZE.x-edge >= MIN_ENGAGEMENT-0.0001);
            assert!(front+RAIL_SPAN > edge);
        }
        assert_eq!(drawer.slide,1.);
    }
}
