use bevy::prelude::*;

use crate::{career::Career, stock::{Lot, Supply, NIGHT_RISK}};
use super::{AMBER, CHARCOAL, TEAL, Room3d, exam::{self, DiagToolId}, physics};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToolId {
    Strip, Glue, Clamp, Pliers, Film, ShadyFilm, Cryo, Ice,
    Diagnostic(DiagToolId),
}
use ToolId::*;

pub(super) const CATALOG: [ToolId; 8] = [Strip, Glue, Clamp, Pliers, Film, ShadyFilm, Cryo, Ice];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ToolTier { Proper, Cheap, Shady }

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

    pub fn name(self) -> &'static str {
        match self {
            Strip => "MED-STRIP",
            Glue => "BARGAIN GLUE",
            Clamp => "STEEL CLAMP",
            Pliers => "SHOP PLIERS",
            Film => "ECHO-FILM",
            ShadyFilm => "SHADY FILM",
            Cryo => "CRYO PACK",
            Ice => "ICE BAG",
            Diagnostic(id) => id.spec().name,
        }
    }

    pub fn from_lot(lot: Lot) -> Self {
        match (lot.kind, lot.shady) {
            (Supply::Film, false) => Film,
            (Supply::Film, true) => ShadyFilm,
            (Supply::Frost, false) => Cryo,
            (Supply::Frost, true) => Ice,
        }
    }

    pub fn tier(self) -> ToolTier {
        match self {
            Strip | Clamp | Film | Cryo => ToolTier::Proper,
            Glue | Pliers | Ice => ToolTier::Cheap,
            ShadyFilm => ToolTier::Shady,
            Diagnostic(id) => id.spec().tier,
        }
    }

    fn half(self) -> Vec3 {
        match self {
            Diagnostic(id) => id.spec().half,
            Glue => Vec3::new(0.032, 0.030, 0.077),
            Clamp | Pliers => Vec3::new(0.040, 0.010, 0.086),
            Cryo => Vec3::new(0.052, 0.014, 0.078),
            Ice => Vec3::new(0.052, 0.026, 0.078),
            _ => Vec3::new(0.049, 0.008, 0.075),
        }
    }

    pub fn index(self) -> usize {
        match self {
            Diagnostic(id) => id as usize,
            _ => CATALOG.iter().position(|&id| id == self).unwrap(),
        }
    }

    // Each tool has a unique return position. Keep the four sterile sources clear.
    pub fn dock(self) -> usize {
        let i = self.index();
        i/2 + (i%2)*4
    }

    pub fn quote(self, c: &Career) -> Tool {
        let (lot, cost) = match self {
            Diagnostic(id) => (None, id.spec().cost),
            Strip => (None, 18),
            Glue => (None, 4),
            Clamp => (None, 32),
            Pliers => (None, 9),
            Film | ShadyFilm | Cryo | Ice => {
                let kind = if matches!(self, Film | ShadyFilm) { Supply::Film } else { Supply::Frost };
                let (lot, price) = c.offer_pack(kind, matches!(self, ShadyFilm | Ice));
                (Some(lot), price)
            }
        };
        let tier = self.tier();
        let (risk_weight, friction, wobble, forgiveness) = match tier {
            ToolTier::Proper => (1, 1.8, 0., 1.),
            ToolTier::Cheap => (2, if self == Ice { 0.65 } else { 1.1 }, 0.055, 0.80),
            ToolTier::Shady => (3, 0.95, 0.075, 0.68),
        };
        let half = self.half();
        Tool { id: self, tier, cost, risk_weight, lot, half,
            handling: Handling { friction, wobble, forgiveness } }
    }
}

// The same tip coordinate drives pointer placement, contact and visual tilt.
// Incision reserves a scalpel grip without adding a product to the catalog.
#[derive(Clone, Copy)]
pub(super) enum ToolCategory {
    Pad, Jaw, Probe, Tap,
    #[allow(dead_code)]
    Incision,
}

impl Tool {
    pub fn tip(self) -> Vec3 {
        use DiagToolId::*;
        let category = match self.id {
            Clamp | Pliers => ToolCategory::Jaw,
            Diagnostic(Digital | Tube | Ir) => ToolCategory::Probe,
            Diagnostic(Hammer | Mallet) => ToolCategory::Tap,
            _ => ToolCategory::Pad,
        };
        Vec3::NEG_Z * match category {
            ToolCategory::Jaw => 0.073,
            ToolCategory::Probe => 0.041,
            ToolCategory::Tap => 0.059,
            ToolCategory::Incision => self.half.z - 0.004,
            ToolCategory::Pad => self.half.z * 0.62,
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
    if room == Room3d::Exam { Diagnostic(exam::TOOLS[i].id) } else { CATALOG[i] }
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

    // The top inserts and drawer slots share the same two-by-two spacing.
    pub fn source(&self, id: ToolId) -> Option<Vec3> {
        let index = id.index();
        let mut p = physics::slot(index/2);
        if index%2!=0 {
            if self.slide==0. { return None; }
            p += self.position()-physics::TRAY.top;
        }
        Some(p + Vec3::Y*(id.half().y+0.003))
    }

    pub fn pick(&self, ray: Ray3d, room: Room3d, bench: &physics::Bench) -> Option<ToolId> {
        (0..8).filter_map(|i| {
            let id = catalog(room,i);
            if bench.has(id) || (i%2!=0 && (!self.open || self.slide < 0.98)) { return None; }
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
    let yellow = matte(Color::srgb_u8(206, 170, 87));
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

        for i in 0..CATALOG.len() {
            let id = catalog(kind, i);
            let root = commands.spawn((ChildOf(room), Model(id), Transform::default(), Visibility::Hidden)).id();
            // Dimensions and offsets on the modelling bench are millimetres, relative to the body centre.
            let mut piece = |shape, mat, pos: [f32; 3], size: [f32; 3], yaw| {
                let roll = if id == Glue && shape == &cylinder && mat != &amber {
                    Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
                } else { Quat::IDENTITY };
                let detail = part(commands, root, shape, mat, Vec3::from_array(pos) * 0.001,
                    Vec3::from_array(size) * 0.001, Quat::from_rotation_y(yaw) * roll);
                commands.entity(detail).insert(bevy::light::NotShadowCaster);
            };
            match id {
                Diagnostic(diag) => {
                    use DiagToolId::*;
                    let accent = if diag.spec().tier == ToolTier::Proper { &teal } else { &amber };
                    match diag {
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
                Strip => {
                    piece(&cube, &white, [0.,0.,0.], [98.,16.,150.], 0.);
                    piece(&cube, &teal, [0.,8.,-10.], [99.,3.,79.], 0.);
                    for size in [[40.,2.,12.], [12.,2.,40.]] {
                        piece(&cube, &white, [0.,10.,-10.], size, 0.);
                    }
                    piece(&cube, &steel, [0.,8.,57.], [89.,2.,7.], 0.);
                }
                Glue => {
                    piece(&cylinder, &yellow, [0.,0.,16.], [62.,116.,62.], 0.);
                    piece(&cylinder, &tape, [0.,0.,20.], [65.,45.,65.], 0.08);
                    piece(&cylinder, &white, [0.,0.,-48.], [36.,22.,36.], 0.);
                    piece(&cylinder, &red, [3.,0.,-65.], [39.,25.,39.], -0.19);
                    piece(&cube, &dark, [0.,32.,15.], [29.,2.,6.], -0.1);
                }
                Clamp | Pliers => {
                    let proper = id == Clamp;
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
                Film | ShadyFilm => {
                    let worn = id == ShadyFilm;
                    piece(&cube, if worn { &rust } else { &frost }, [0.,0.,0.], [98.,16.,150.], 0.);
                    piece(&cube, &dark, [0.,8.,8.], [84.,3.,112.], 0.);
                    for side in [-1.,1.] {
                        piece(&cube, &white, [side * 10.,10.,6.], [8.,2.,73.], -0.27);
                    }
                    if worn {
                        piece(&cube, &tape, [0.,12.,16.], [100.,3.,14.], 0.56);
                        piece(&cube, &liner, [-19.,11.,-36.], [54.,2.,6.], -0.63);
                    }
                }
                Cryo => {
                    piece(&cube, &frost, [0.,-4.,0.], [104.,18.,156.], 0.);
                    for x in [-31.,0.,31.] {
                        piece(&cube, &slate, [x,6.,0.], [28.,16.,130.], 0.);
                    }
                    for yaw in [0.,1.047,-1.047] {
                        piece(&cube, &white, [0.,15.,0.], [9.,2.,59.], yaw);
                    }
                }
                Ice => {
                    piece(&cube, &steel, [0.,-9.,5.], [96.,32.,126.], 0.);
                    for (x,z,a) in [(-20.,-32.,0.3),(19.,-23.,-0.18),(-19.,19.,-0.2),(20.,37.,0.23)] {
                        piece(&cylinder, &frost, [x,6.,z], [56.,39.,54.], a);
                    }
                    piece(&cube, &white, [0.,-3.,-64.], [60.,28.,26.], 0.12);
                    piece(&cube, &tape, [0.,0.,-54.], [64.,32.,12.], -0.14);
                }
            }
            let tag = match id {
                Glue => [0.,33.,33.],
                Pliers => [22.,12.,44.],
                ShadyFilm => [31.,11.,-60.],
                Ice => [20.,27.,37.],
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
