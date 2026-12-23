use bevy::prelude::*;

use crate::{career::Career, stock::{Lot, Supply, NIGHT_RISK}};
use super::{AMBER, CHARCOAL, TEAL, Room3d, exam::{self, DiagToolId}, physics};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToolId {
    Swab, Wipe, Forceps, Pliers, Strip, Tape, Dressing, Pad,
    Compress, Saline, PrepSwab, DressingPad, Wrap, Sling,
    Diagnostic(DiagToolId),
}
use ToolId::*;

pub(super) const CATALOG: [ToolId; 8] = [Swab, Wipe, Forceps, Pliers, Strip, Tape, Dressing, Pad];
pub(super) const SUPPLIES: [ToolId;6] = [Compress, Saline, PrepSwab, DressingPad, Wrap, Sling];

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
        if matches!(self, Diagnostic(_)) || SUPPLIES.contains(&self) { Room3d::Exam } else { Room3d::Op }
    }

    pub fn name(self) -> &'static str {
        match self {
            Swab | PrepSwab => "ANTISEPTIC SWAB", Wipe => "BUDGET WIPE",
            Forceps => "FORCEPS", Pliers => "LOOSE PLIERS",
            Strip => "CLOSURE STRIPS", Tape => "WEAK TAPE",
            Dressing => "STERILE DRESSING", Pad => "OFF-BRAND PAD",
            Compress => "COLD COMPRESS", Saline => "STERILE SALINE",
            DressingPad => "DRESSING PAD", Wrap => "SPLINT WRAP", Sling => "SLING",
            Diagnostic(id) => id.spec().name,
        }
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
            Wipe | Pliers | Tape | Pad => ToolTier::Cheap,
            _ => ToolTier::Proper,
        }
    }

    pub fn reliability(self) -> ToolReliability {
        RELIABILITY.iter().find(|row| row.0==self).map_or_else(||
            if self.tier()==ToolTier::Cheap { WORN } else { PROPER }, |row| row.1)
    }

    fn half(self) -> Vec3 {
        match self {
            Diagnostic(id) => id.spec().half * EXAM_SCALE,
            Forceps | Pliers => Vec3::new(0.040,0.010,0.086),
            Swab => Vec3::new(0.022,0.012,0.075),
            Tape => Vec3::new(0.047,0.015,0.047),
            Saline | Wrap => Vec3::new(0.034,0.022,0.048),
            _ if self.room()==Room3d::Exam => Vec3::new(0.037,0.012,0.055),
            _ => Vec3::new(0.049,0.008,0.075),
        }
    }

    pub fn dock(self) -> usize {
        match self {
            Diagnostic(id) => (id as usize)/2 + (id as usize%2)*11,
            _ if self.room()==Room3d::Exam => 5+SUPPLIES.iter().position(|t| *t==self).unwrap(),
            _ => {
                let i = CATALOG.iter().position(|&id| id==self).unwrap();
                i/2 + (i%2)*4
            }
        }
    }

    pub fn quote(self, c: &Career) -> Tool {
        let (lot, cost) = match self {
            Diagnostic(id) => (None,id.spec().cost),
            Strip => (None,18), Tape => (None,4),
            Forceps => (None,32), Pliers => (None,9),
            Swab | Wipe | Dressing | Pad => {
                let kind = if matches!(self,Swab|Wipe) { Supply::Film } else { Supply::Frost };
                let (lot,price) = c.offer_pack(kind,self.tier()==ToolTier::Cheap);
                (Some(lot),price)
            }
            _ => (None,5),
        };
        let tier = self.tier();
        let (risk_weight,friction,wobble,forgiveness) = match tier {
            ToolTier::Proper => (1,1.8,0.,1.),
            ToolTier::Cheap => (2,1.1,0.055,0.80),
        };
        let half = self.half();
        Tool { id: self, tier, cost, risk_weight, lot, half,
            handling: Handling { friction, wobble, forgiveness } }
    }
}

// The same tip coordinate drives pointer placement, contact and visual tilt.
const EXAM_SCALE: f32 = 0.72;

impl Tool {
    pub fn tip(self) -> Vec3 {
        use DiagToolId::*;
        Vec3::NEG_Z * match self.id {
            Forceps | Pliers => 0.073,
            Diagnostic(Digital | Tube | Ir | Probe | WornProbe) => 0.041*EXAM_SCALE,
            Diagnostic(Hammer | Mallet) => 0.059*EXAM_SCALE,
            Swab => 0.060, PrepSwab => 0.044,
            _ => self.half.z * 0.62,
        }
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
        Ok(slot)
    }
}

#[derive(Component)]
pub(super) struct Model(pub ToolId);

#[derive(Component)]
pub(super) struct DrawerModel(pub Room3d);

pub(super) fn catalog(room: Room3d, i: usize) -> ToolId {
    if room != Room3d::Exam { CATALOG[i] }
    else if i < exam::TOOLS.len() { Diagnostic(exam::TOOLS[i].id) }
    else { SUPPLIES[i-exam::TOOLS.len()] }
}

fn count(room: Room3d) -> usize {
    if room==Room3d::Exam { exam::TOOLS.len()+SUPPLIES.len() } else { CATALOG.len() }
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

    pub fn handle(&self, ray: Ray3d) -> bool {
        static BOUNDS: std::sync::LazyLock<Aabb3d> = std::sync::LazyLock::new(|| Aabb3d::new(HANDLE,HANDLE_HALF));
        let local = Ray3d::new(ray.origin-self.position(),ray.direction);
        RayCast3d::from_ray(local,5.).aabb_intersection_at(&BOUNDS).is_some()
    }

    pub fn source(&self, id: ToolId) -> Option<Vec3> {
        let cheap = id.tier() == ToolTier::Cheap;
        let mut p = if cheap && id.room()==Room3d::Exam {
            let i = id.dock()-11;
            physics::TRAY.top + vec3((i%2) as f32*0.124-0.062,0.,(i/2) as f32*0.136-0.136)
        } else if id.room()==Room3d::Exam { physics::exam_slot(id.dock()) }
        else { physics::slot(id.dock()%4) };
        if cheap {
            if self.slide==0. { return None; }
            p += self.position()-physics::TRAY.top;
        }
        Some(p + Vec3::Y*(id.half().y+0.003))
    }

    pub fn pick(&self, ray: Ray3d, room: Room3d, bench: &physics::Bench) -> Option<ToolId> {
        (0..count(room)).filter_map(|i| {
            let id = catalog(room,i);
            if (bench.has(id) && !bench.stowed(id)) || (id.tier()==ToolTier::Cheap && (!self.open || self.slide < 0.98)) { return None; }
            let p = self.source(id)?;
            let bounds = Aabb3d::new(p, id.half()+Vec3::splat(0.007));
            RayCast3d::from_ray(ray,5.).aabb_intersection_at(&bounds).map(|d| (id,d))
        }).min_by(|a,b| a.1.total_cmp(&b.1)).map(|(id,_)| id)
    }
}

pub(super) fn furnish(
    commands: &mut Commands, rooms: &super::Rooms, cube: Handle<Mesh>,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>,
) {
    use physics::{PREP, TRAY};
    let cylinder = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(10));
    let ring = meshes.add(Torus::new(0.265, 0.5).mesh().major_resolution(12).minor_resolution(6));
    let cabinet = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(115,132,137), perceptual_roughness: 0.78, ..default()
    });
    let steel = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(172,181,184), metallic: 0.26, perceptual_roughness: 0.40, ..default()
    });
    let mut matte = |base_color| materials.add(StandardMaterial {
        base_color, perceptual_roughness: 0.89, ..default()
    });
    let liner = matte(Color::srgb_u8(54, 68, 71));
    let dark = matte(CHARCOAL);
    let white = matte(Color::srgb_u8(223, 229, 213));
    let teal = matte(TEAL);
    let tape = matte(Color::srgb_u8(178, 153, 113));
    let rust = matte(Color::srgb_u8(139, 90, 67));
    let red = matte(Color::srgb_u8(121, 57, 48));
    let slate = matte(Color::srgb_u8(79, 125, 155));
    let frost = matte(Color::srgb_u8(164, 196, 199));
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
        part(commands,rack,&cube,&dark,top-Vec3::Y*(floor-0.04),vec3(w-0.06,0.08,d-0.05),Quat::IDENTITY);
        let housing = part(commands,rack,&cube,&cabinet,bay-Vec3::Y*(height*0.5),vec3(w,height,d),Quat::IDENTITY);
        commands.entity(housing).insert(highlight);
        part(commands,rack,&cube,&cabinet,top-Vec3::Y*0.014,vec3(w+0.012,0.028,d+0.012),Quat::IDENTITY);
        part(commands,rack,&cube,&liner,top+vec3(0.15,-0.087,0.),vec3(w-0.30,0.122,d),Quat::IDENTITY);
        for side in [-1.,1.] {
            let z = DRAWER_OFFSET.z+side*0.252;
            part(commands,rack,&cube,&cabinet,top+vec3(-0.172,-0.088,z),vec3(0.34,0.124,0.03),Quat::IDENTITY);
            part(commands,rack,&cube,&dark,top+vec3(-0.16,-0.101,z-side*0.016),vec3(0.364,0.038,0.012),Quat::IDENTITY);
        }
        for i in 0..3 {
            let front = bay+vec3(0.,-height*(i as f32+0.5)/3.,CABINET_HALF.y);
            part(commands,rack,&cube,&liner,front,vec3(w-0.054,height/3.-0.022,0.012),Quat::IDENTITY);
            part(commands,rack,&cube,&steel,front+vec3(0.,0.018,0.018),vec3(0.20,0.024,0.028),Quat::IDENTITY);
        }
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
            let root = commands.spawn((ChildOf(room), Model(id), Transform::default(), Visibility::Hidden)).id();
            // Dimensions and offsets on the modelling bench are millimetres, relative to the body centre.
            let mut piece = |shape, mat, pos: [f32; 3], size: [f32; 3], yaw| {
                let unit = if kind == Room3d::Exam { EXAM_SCALE } else { 1. } * 0.001;
                let detail = part(commands, root, shape, mat, Vec3::from_array(pos) * unit,
                    Vec3::from_array(size) * unit, Quat::from_rotation_y(yaw));
                commands.entity(detail).insert(bevy::light::NotShadowCaster);
            };
            match id {
                Diagnostic(diag) => {
                    use DiagToolId::*;
                    let accent = if diag.spec().tier == ToolTier::Proper { &teal } else { &amber };
                    match diag {
                        Probe | WornProbe => {
                            piece(&cube,&white,[0.,0.,12.],[45.,34.,119.],0.);
                            piece(&cube,&liner,[0.,0.,-50.],[86.,33.,36.],0.);
                            piece(&cube,accent,[0.,17.,-4.],[37.,3.,46.],0.);
                        }
                        Ir | Analog => {
                            let h = diag.spec().half.y * 1000.;
                            piece(&cube, &white, [0.,0.,0.], [42.,h*2.,148.], 0.);
                            if diag == Ir {
                                piece(&cube, &dark, [0.,0.,-37.], [74.,h*2.,76.], 0.);
                                piece(&cube, accent, [0.,h,-34.], [50.,3.,41.], 0.);
                                piece(&cylinder, &steel, [0.,h,24.], [19.,4.,19.], 0.);
                            } else {
                                piece(&cube, accent, [-8.,h,5.], [8.,2.,105.], 0.);
                                for z in -3..=3 {
                                    piece(&cube, &dark, [7.,h,z as f32*16.], [12.,2.,4.], 0.);
                                }
                            }
                        }
                        Digital | Tube => {
                            piece(&cylinder, &steel, [0.,0.,-43.], [72.,25.,72.], 0.);
                            piece(&cylinder, accent, [0.,12.,-43.], [49.,5.,49.], 0.);
                            piece(&cube, &dark, [0.,0.,7.], [14.,13.,53.], 0.);
                            if diag == Digital {
                                piece(&cube, &white, [0.,0.,50.], [54.,28.,58.], 0.);
                                piece(&cube, &dark, [0.,14.,50.], [36.,3.,29.], 0.);
                            } else {
                                for side in [-1.,1.] {
                                    piece(&cube, &steel, [side*14.,0.,48.], [9.,11.,62.], side*0.49);
                                    piece(&cylinder, &dark, [side*28.,0.,73.], [21.,18.,18.], 0.);
                                }
                            }
                        }
                        Auto | Dial => {
                            piece(&cube, &liner, [0.,-9.,0.], [94.,26.,141.], 0.);
                            piece(&cube, accent, [0.,5.,43.], [95.,4.,20.], 0.);
                            if diag == Auto {
                                piece(&cube, &white, [0.,11.,-19.], [86.,23.,86.], 0.);
                                piece(&cube, &dark, [0.,23.,-19.], [60.,3.,46.], 0.);
                            } else {
                                piece(&cylinder, &steel, [0.,12.,-18.], [77.,19.,77.], 0.);
                                piece(&cylinder, &white, [0.,22.,-18.], [62.,2.,62.], 0.);
                                piece(&cube, &dark, [-6.,24.,-24.], [5.,2.,35.], 0.65);
                            }
                        }
                        Hammer | Mallet => {
                            piece(&cube, &steel, [0.,0.,17.], [15.,15.,130.], 0.);
                            piece(&cube, accent, [0.,0.,52.], [24.,22.,61.], 0.);
                            let head = if diag == Hammer { &dark } else { &tape };
                            piece(&cube, head, [0.,0.,-59.], [98.,37.,43.], 0.);
                            piece(&cube, accent, [0.,0.,-59.], [19.,40.,45.], 0.);
                        }
                    }
                }
                Swab | PrepSwab => {
                    piece(&cube,&steel,[0.,0.,14.],[14.,11.,120.],0.);
                    piece(&cube,&white,[0.,0.,-51.],[39.,22.,46.],0.);
                }
                Tape | Wrap => {
                    piece(&ring,&tape,[0.,0.,0.],[93.,110.,93.],0.);
                    piece(&cube,&white,[22.,0.,18.],[42.,26.,12.],-0.6);
                }
                Saline => {
                    piece(&cube,&frost,[0.,0.,8.],[57.,53.,99.],0.);
                    piece(&cube,&teal,[0.,0.,-52.],[28.,30.,26.],0.);
                    piece(&cube,&white,[0.,27.,8.],[54.,2.,52.],0.);
                }
                Strip | Dressing | Pad | Wipe | DressingPad | Sling => {
                    let trim = if id.tier()==ToolTier::Cheap { &tape } else { &teal };
                    piece(&cube,if id==Sling { &slate } else { &white },[0.,0.,0.],[94.,14.,146.],0.);
                    if id==Strip {
                        for x in [-30.,0.,30.] { piece(&cube,trim,[x,8.,0.],[14.,3.,115.],0.); }
                    } else if id==Wipe {
                        piece(&cube,&tape,[0.,8.,0.],[94.,3.,27.],0.);
                    } else {
                        piece(&cube,trim,[0.,8.,-45.],[94.,3.,15.],0.);
                        piece(&cube,trim,[0.,8.,45.],[94.,3.,15.],0.);
                    }
                }
                Forceps | Pliers => {
                    let proper = id == Forceps;
                    let metal = if proper { &steel } else { &rust };
                    for side in [-1.,1.] {
                        piece(&cube, metal, [0.,0.,-17.], [13.,14.,74.], side * 0.38);
                        piece(&cube, metal, [side * 12.,0.,-64.], [14.,13.,42.], -side * 0.14);
                        if proper {
                            piece(&cube, metal, [side * 17.,0.,26.], [10.,13.,30.], side * 0.2);
                            piece(&ring, metal, [side * 20.,0.,58.], [38.,48.,55.], side * 0.08);
                        } else {
                            piece(&cube, &red, [side * 22.,0.,46.], [23.,20.,76.], side * 0.24);
                            piece(&cube, &tape, [side * 24.,1.,55.], [24.,21.,13.], side * 0.24);
                        }
                    }
                    piece(&cylinder, &liner, [0.,0.,-17.], [29.,18.,29.], 0.);
                    piece(&cylinder, &white, [0.,9.,-17.], [13.,3.,13.], 0.);
                }
                Compress => {
                    piece(&cube, &frost, [0.,-4.,0.], [104.,18.,156.], 0.);
                    for x in [-31.,0.,31.] {
                        piece(&cube, &slate, [x,6.,0.], [28.,16.,130.], 0.);
                    }
                    for yaw in [0.,1.047,-1.047] {
                        piece(&cube, &white, [0.,15.,0.], [9.,2.,59.], yaw);
                    }
                }
            }
            let tag = match id {
                Tape => [31.,14.,0.],
                Pliers => [22.,12.,44.],
                Wipe | Pad => [31.,10.,-60.],
                _ => continue,
            };
            piece(&cylinder, &amber, tag, [19.,3.,19.], 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catches_vary_by_pass_and_repeat_for_seed() {
        for pair in CATALOG.chunks_exact(2) {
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
