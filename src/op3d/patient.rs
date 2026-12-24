//! Replayable measurements in table space. X runs head to shoes, Y points up.
use bevy::prelude::*;
use super::physics::Surface;

pub(super) const PATIENT_TABLE_OFFSET: Vec3 = Vec3::new(-0.235, 0., 0.);
const MIN_HEAD: f32 = 0.60;
const MAX_HEAD: f32 = 1.85;
const MIN_NECK: f32 = 0.035;
const MAX_NECK: f32 = 0.095;
const MIN_TORSO: f32 = 0.76;
const MAX_TORSO: f32 = 1.48;
const MIN_ARM: f32 = 0.70;
const MAX_ARM: f32 = 1.85;
const MIN_LEG: f32 = 0.72;
const MAX_LEG: f32 = 1.60;

// Weight, description, head, torso girth, left/right arm girth, leg length, neck.
// The last four rows account for the most exaggerated 20% of admissions.
const BODY_QUIRKS: &[(u32, &str, [f32; 6])] = &[
    (25, "STANDARD",     [1., 1., 1., 1., 1., 0.05]),
    (12, "BOBBLE HEAD",  [1.38, 1., 1., 1., 1., 0.06]),
    (10, "BIG ARMS",     [1., 1., 1.41, 1.41, 1., 0.05]),
    (10, "BARREL TORSO", [1., 1.42, 1., 1., 0.91, 0.05]),
    (11, "LANKY",        [0.91, 0.79, 0.76, 0.76, 1.28, 0.09]),
    (12, "BIG L-ARM",    [1., 1., 1.48, 0.81, 1., 0.06]),
    (5, "TINY HEAD",     [0.65, 1.24, 1., 1., 1., 0.064]),
    (5, "LONG LEGS",     [1., 1., 1., 1., 1.48, 0.05]),
    (5, "BOBBLE HEAD",   [1.73, 0.86, 1., 1., 0.98, 0.07]),
    (5, "BIG ARMS",      [0.89, 1., 1.72, 1.72, 0.96, 0.05]),
];
const SKIN_TONES: &[u32] = &[0xdcb799, 0xae8265, 0x805941, 0xe7c7ad, 0x644539, 0xc99572, 0xb17351, 0x8e5842, 0xe9b38e, 0x523a30];
const HAIR_COLORS: &[u32] = &[0x362e2b, 0x594637, 0x988470, 0x844c32, 0x272429, 0xb9b5a9, 0x604037, 0xd1b795, 0x56352a];
const GOWN_COLORS: &[u32] = &[0x668984, 0x708798, 0x809482, 0x827d92, 0x839d9c, 0x617890, 0x879497, 0x577d77];
type HairStyle = (u32, &'static str, fn(&mut Model, Entity, Vec3));
const HAIR_STYLES: &[HairStyle] = &[
    (17, "BALD", bald), (24, "SHORT", short), (22, "SIDE PART", side_part),
    (16, "BUN", bun), (21, "MESSY", messy),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum AccessoryKind { Glasses, EarStuds }
const ACCESSORIES: &[(u32, AccessoryKind)] = &[(32, AccessoryKind::Glasses), (22, AccessoryKind::EarStuds)];

#[derive(Clone, PartialEq, Debug)]
pub(super) struct PatientAppearance {
    pub quirk: &'static str,
    pub head_scale: Vec3,
    pub neck_len: f32,
    pub torso_scale: Vec3,
    pub left_arm_scale: Vec3,
    pub right_arm_scale: Vec3,
    pub leg_scale: Vec3,
    skin: u32,
    site_shift: f32,
    site_yaw: f32,
    hair_color: u32,
    gown: u32,
    hair: usize,
    accessories: Vec<AccessoryKind>,
    pub appearance_summary: String,
    pub persistent_marks: Vec<super::fx::SurfaceMark>,
}

pub(super) struct Dice(pub u64);
impl Dice {
    pub fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    fn weighted<T>(&mut self, table: &[T], weight: fn(&T) -> u32) -> usize {
        let mut ticket = self.next() % table.iter().map(weight).sum::<u32>();
        table.iter().position(|row| {
            if ticket < weight(row) { return true; }
            ticket -= weight(row);
            false
        }).unwrap()
    }
    fn color(&mut self, palette: &[u32]) -> u32 { palette[self.next() as usize % palette.len()] }
    fn vary(&mut self, value: f32) -> f32 { value * (0.92 + (self.next() % 161) as f32 * 0.001) }
    fn scale(&mut self, x: f32, y: f32, z: f32, min: f32, max: f32) -> Vec3 {
        vec3(self.vary(x), self.vary(y), self.vary(z)).clamp(Vec3::splat(min), Vec3::splat(max))
    }
}

pub(super) fn quirk(seed: u64) -> &'static str {
    BODY_QUIRKS[Dice(seed).weighted(BODY_QUIRKS, |row| row.0)].1
}

pub(super) fn generate_appearance(seed: u64) -> PatientAppearance {
    let mut rng = Dice(seed);
    let (_, quirk, [head, width, left, right, legs, neck]) =
        BODY_QUIRKS[rng.weighted(BODY_QUIRKS, |row| row.0)];
    let hair = rng.weighted(HAIR_STYLES, |row| row.0);
    let accessories: Vec<_> = ACCESSORIES.iter().filter_map(|&(chance, kind)|
        (rng.next() % 100 < chance).then_some(kind)).collect();
    let mut appearance_summary = format!("{quirk} / {}", HAIR_STYLES[hair].1);
    for kind in &accessories {
        appearance_summary.push_str(match kind { AccessoryKind::Glasses => " / GLASSES",
            AccessoryKind::EarStuds => " / STUDS" });
    }
    PatientAppearance {
        quirk, hair, accessories, appearance_summary, persistent_marks: Vec::new(),
        site_shift: ((rng.next()%17) as f32-8.)*0.001,
        site_yaw: ((rng.next()%17) as f32-8.)*0.008,
        skin: rng.color(SKIN_TONES), hair_color: rng.color(HAIR_COLORS), gown: rng.color(GOWN_COLORS),
        head_scale: rng.scale(head, head, head, MIN_HEAD, MAX_HEAD),
        neck_len: rng.vary(neck).clamp(MIN_NECK, MAX_NECK),
        torso_scale: rng.scale(1., width, width, MIN_TORSO, MAX_TORSO),
        left_arm_scale: rng.scale(left.sqrt(), left, left, MIN_ARM, MAX_ARM),
        right_arm_scale: rng.scale(right.sqrt(), right, right, MIN_ARM, MAX_ARM),
        leg_scale: rng.scale(legs, width.sqrt(), 1., MIN_LEG, MAX_LEG),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TreatmentZone { Forearm, Shoulder, Torso }

#[derive(Clone, Copy)]
struct Part {
    center: Vec3,
    half: Vec3,
}

struct Plan {
    torso: Part,
    head: Part,
    arms: [Part; 2],
    legs: [Part; 2],
}

impl Plan {
    fn new(a: &PatientAppearance) -> Self {
        let mut half = vec3(0.285, 0.117, 0.155) * a.torso_scale;
        // Keep both forearm crests over the pad, even on the widest rolled builds.
        let reach=(0.055*a.left_arm_scale.z.max(a.right_arm_scale.z)).max(0.064);
        half.z=half.z.min(super::layout::PAD_HALF.y-reach-0.018);
        let torso = Part { center: PATIENT_TABLE_OFFSET + Vec3::Y * half.y, half };
        let mut h = vec3(0.135, 0.121, 0.122) * a.head_scale;
        h.x=h.x.min((super::layout::PAD_HALF.x+PATIENT_TABLE_OFFSET.x-half.x-a.neck_len)/2.15);
        let head = Part { half: h, center: PATIENT_TABLE_OFFSET
            + vec3(-half.x - a.neck_len - h.x, h.y, 0.) };
        let arms = [(a.left_arm_scale, 1.), (a.right_arm_scale, -1.)].map(|(scale, side)| {
            let r = vec3(0.285, 0.058, 0.055) * scale;
            // Support small arms on the side bolster, clear of the breathing cover.
            let surface = (half.y*2. - 0.026).min(r.y*2.+0.080);
            Part { half: r, center: PATIENT_TABLE_OFFSET
                + vec3(-half.x + r.x, (surface-r.y).max(r.y), side*(half.z+r.z+0.012)) }
        });
        let legs = [-1., 1.].map(|side| {
            let mut r = vec3(0.406, 0.072, 0.064) * a.leg_scale;
            r.x=r.x.min((super::layout::PAD_HALF.x-PATIENT_TABLE_OFFSET.x-half.x-0.085)*0.5);
            Part { half: r, center: PATIENT_TABLE_OFFSET
                + vec3(half.x + r.x - 0.012, r.y, side * (r.z + 0.007)) }
        });
        Self { torso, head, arms, legs }
    }

    fn sockets(&self, torso: Entity, arms: [Entity;2], legs: [Entity;2], surface: Surface,
        appearance: &PatientAppearance) -> PatientSockets {
        let arm = self.arms[0];
        let socket = |zone, pivot, part: Part, fraction: f32, lift: f32| {
            // Let the folded rim clear the taller chest panel on narrow arms.
            let inset=if zone==TreatmentZone::Torso {0.}else{(0.064-part.half.z).clamp(0.,0.025)};
            let local_offset = vec3(part.half.x*fraction + appearance.site_shift, part.half.y + lift, inset);
            let world_pos = surface.top + Quat::from_rotation_y(surface.yaw) * (part.center + local_offset);
            Socket { zone, pivot, local_offset, world_pos, yaw: appearance.site_yaw,
                radius: (part.half.z * 1.2).clamp(0.06, 0.105) }
        };
        use TreatmentZone::*;
        let face = |pivot,part: Part| Face { pivot, half: part.half };
        PatientSockets {
            sites: [
                socket(Forearm, arms[0], arm, 0.32, 0.),
                socket(Shoulder, arms[0], arm, -0.51, 0.001),
                socket(Torso, torso, self.torso, 0.14, 0.),
            ],
            torso: face(torso,self.torso),
            arms: std::array::from_fn(|i| face(arms[i],self.arms[i])),
            legs: std::array::from_fn(|i| face(legs[i],self.legs[i])),
            skin: appearance.skin,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Face {
    pub pivot: Entity,
    pub half: Vec3,
}

#[derive(Clone, Debug)]
pub(super) struct Socket {
    pub zone: TreatmentZone,
    pub pivot: Entity,
    pub local_offset: Vec3,
    pub world_pos: Vec3,
    pub radius: f32,
    pub yaw: f32,
}

#[derive(Component, Clone, Debug)]
pub(super) struct PatientSockets {
    sites: [Socket; 3],
    pub torso: Face,
    pub arms: [Face;2],
    pub legs: [Face;2],
    pub skin: u32,
}
impl PatientSockets {
    pub fn iter(&self) -> impl Iterator<Item=&Socket> { self.sites.iter() }
    pub fn get(&self, zone: TreatmentZone) -> &Socket {
        self.sites.iter().find(|s| s.zone == zone).unwrap()
    }
}

// One finite palette and primitive set for both rooms, including rerolls.
#[derive(Resource)]
pub(super) struct Kit {
    pub cube: Handle<Mesh>,
    pub forms: super::mannequin::Forms,
    round: Handle<Mesh>,
    colors: std::collections::HashMap<u32, Handle<StandardMaterial>>,
}

impl Kit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let colors = SKIN_TONES.iter().chain(HAIR_COLORS).chain(GOWN_COLORS)
            .chain(&[0x17191c, 0xa2a7a4, 0xe7ecea]).map(|&rgb| {
                let base_color = if rgb==0xe7ecea { super::lighting::CLOTH } else {
                    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
                };
                (rgb, materials.add(StandardMaterial { base_color, perceptual_roughness: 0.95, ..default() }))
            }).collect();
        Self {
            cube: meshes.add(Cuboid::default()),
            round: meshes.add(Sphere::new(0.5).mesh().uv(16,10)),
            forms:super::mannequin::Forms::new(meshes),
            colors,
        }
    }

    pub fn gown(&self,a:&PatientAppearance) -> Handle<StandardMaterial> { self.colors[&a.gown].clone() }
    pub fn ink(&self) -> Handle<StandardMaterial> { self.colors[&0x17191c].clone() }
    pub fn linen(&self) -> Handle<StandardMaterial> { self.colors[&0xe7ecea].clone() }
}

// All pivots are rigid. Only leaf geometry receives a scale.
struct Model<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    forms: super::mannequin::Forms,
    cube: Handle<Mesh>,
    round: Handle<Mesh>,
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    gown: Handle<StandardMaterial>,
    ink: Handle<StandardMaterial>,
    linen: Handle<StandardMaterial>,
}

impl Model<'_, '_, '_> {
    fn joint(&mut self, parent: Entity, p: Vec3, name: &'static str) -> Entity {
        self.commands.spawn((ChildOf(parent), Name::new(name), Transform::from_translation(p),
            Visibility::Inherited)).id()
    }
    fn form(&mut self,parent:Entity,mesh:Handle<Mesh>,p:Vec3,half:Vec3,material:Handle<StandardMaterial>) {
        self.commands.spawn((ChildOf(parent),Mesh3d(mesh),MeshMaterial3d(material),
            Transform::from_translation(p).with_scale(half)));
    }
    fn piece(&mut self, parent: Entity, p: Vec3, size: Vec3, mat: Handle<StandardMaterial>,
        round: bool, roll: f32) {
        let mesh = if round { &self.round } else { &self.cube };
        let mut piece = self.commands.spawn((ChildOf(parent), Mesh3d(mesh.clone()), MeshMaterial3d(mat),
            Transform::from_translation(p).with_scale(size).with_rotation(Quat::from_rotation_y(roll))));
        // The enclosing body already casts the silhouette for trims, eyes and wristbands.
        if size.min_element() < 0.028 { piece.insert(bevy::light::NotShadowCaster); }
    }
    fn hair(&mut self, parent: Entity, h: Vec3, p: Vec3, size: Vec3, roll: f32) {
        self.piece(parent, h * p, h * size, self.hair.clone(), true, roll);
    }
}

fn bald(_: &mut Model, _: Entity, _: Vec3) {}
fn short(m: &mut Model, parent: Entity, h: Vec3) {
    m.hair(parent, h, vec3(-0.74, 0.06, 0.), vec3(0.65, 1.18, 1.68), 0.);
}
fn side_part(m: &mut Model, parent: Entity, h: Vec3) {
    short(m, parent, h);
    m.hair(parent, h, vec3(-0.57, 0.67, -0.21), vec3(0.58, 0.39, 1.37), -0.24);
    m.hair(parent, h, vec3(-0.69, 0.58, 0.63), vec3(0.44, 0.37, 0.49), 0.17);
}
fn bun(m: &mut Model, parent: Entity, h: Vec3) {
    short(m, parent, h);
    m.piece(parent, h * vec3(-1.18, 0.18, 0.), h * 1.10, m.hair.clone(), true, 0.);
    m.hair(parent, h, vec3(-1., 0.16, 0.), vec3(0.16, 0.86, 0.88), 0.);
}
fn messy(m: &mut Model, parent: Entity, h: Vec3) {
    short(m, parent, h);
    for (i, roll) in [-0.38, 0.12, -0.24, 0.49, -0.12].into_iter().enumerate() {
        m.hair(parent, h, vec3(-0.82, 0.52, i as f32 * 0.36 - 0.72),
            vec3(0.89 + roll * 0.5, 0.43, 0.39), roll);
    }
}

const BREATHS_MIN: f32 = 12.;
const BREATHS_MAX: f32 = 16.;
const CHEST_RISE: f32 = 0.007;
const BLINK_MIN: f32 = 3.;
const BLINK_MAX: f32 = 6.;
const BLINK_LENGTH: f32 = 0.14;

#[derive(Component)]
pub(super) struct Motion;

#[derive(Component)]
pub(super) struct Breath {
    elapsed: f32,
    room: super::Room3d,
}

#[derive(Component)]
pub(super) struct Lid {
    room: super::Room3d,
    width: f32,
}

pub(super) fn breathing_rate(severity:i32) -> f32 {
    BREATHS_MIN + (BREATHS_MAX-BREATHS_MIN)*(severity.clamp(1,5)-1) as f32/4.
}

fn motion(seconds: f32, seed: u64, severity: i32) -> (f32,f32) {
    let mut dice = Dice(seed ^ 0x31b5_4fa2);
    let phase = (dice.next()%1000) as f32 * 0.001;
    let rate = breathing_rate(severity);
    let angle = std::f32::consts::TAU*(seconds*rate/60. + phase);
    let rise = CHEST_RISE * (0.5-0.5*angle.cos());
    let period = BLINK_MIN + (BLINK_MAX-BLINK_MIN)*(dice.next()%1001) as f32*0.001;
    let t = (seconds + phase*period) % period / BLINK_LENGTH;
    (rise,(t.min(1.-t)*3.5).clamp(0.,1.))
}

fn eyelids(room: super::Room3d, blink: f32) -> f32 {
    if room == super::Room3d::Exam { blink } else { 1. }
}

// Only move visual children. Contact geometry and the camera anchor stay stationary.
pub(super) fn animate(time: Res<Time>, rig: Res<super::Rig>, work: Res<super::Workspace>,
    mut chests: Query<(&mut Breath,&mut Transform)>,
    mut lids: Query<(&Lid,&mut Transform,&mut Visibility),Without<Breath>>,
    mut sample: Local<Option<(super::Room3d,u64,u32)>>) {
    if !matches!(rig.station,super::Station::Overview|super::Station::Patient) || rig.room==super::Room3d::Office {
        return;
    }
    let Some((mut clock,mut chest)) = chests.iter_mut().find(|(b,_)| b.room==rig.room) else { return };
    let r = &work.case.record;
    clock.elapsed += time.delta_secs();
    let (rise,closed) = motion(clock.elapsed,r.seed,r.chart.severity);
    let closed = eyelids(rig.room,closed);
    // Coalesce sub-pixel breathing with live waveform frames. Blinks have their own short envelope.
    let key = (rig.room,r.seed,super::displays::tick(&time));
    if *sample != Some(key) {
        *sample = Some(key);
        let y = (rise*1000.).round()*0.001;
        if chest.translation.y != y { chest.translation.y = y; }
    }
    for (lid,mut pose,mut visible) in &mut lids {
        if lid.room != rig.room { continue; }
        visible.set_if_neq(if closed>0. { Visibility::Inherited } else { Visibility::Hidden });
        if closed>0. && pose.scale.x != lid.width*closed {
            pose.scale.x = lid.width*closed;
            pose.translation.x = -lid.width*0.84 - lid.width*(1.-closed)*0.5;
        }
    }
}

fn face(m: &mut Model, parent: Entity, h: Vec3, a: &PatientAppearance, room: super::Room3d) {
    m.form(parent,m.forms.head.clone(),Vec3::ZERO,h,m.skin.clone());
    for side in [-1., 1.] {
        m.piece(parent, h * vec3(0.08, 0., side * 0.96), h * vec3(0.45,0.36,0.30), m.skin.clone(), true, 0.);
        let width=h.x*0.095;
        // A single small eye with a sliding lid. No separate face plates.
        m.piece(parent,h*vec3(-0.08,0.957,side*0.34),h*vec3(0.105,0.04,0.117),m.ink.clone(),true,0.);
        m.commands.spawn((ChildOf(parent), Motion, Lid{room,width},Visibility::Hidden,
            bevy::light::NotShadowCaster,Mesh3d(m.round.clone()),MeshMaterial3d(m.skin.clone()),
            Transform::from_translation(h*vec3(-0.08,0.966,side*0.34)).with_scale(vec3(width,h.y*0.055,h.z*0.15))));
    }
    let hair = m.joint(parent, Vec3::ZERO, "HairSlot");
    (HAIR_STYLES[a.hair].2)(m, hair, h);
    let slot = m.joint(parent, Vec3::ZERO, "AccessorySlot");
    for accessory in &a.accessories {
        match accessory {
            AccessoryKind::EarStuds => for side in [-1.,1.] {
                m.piece(slot,h * vec3(0.18,0.12,side*1.025),Vec3::splat(0.014),m.linen.clone(),true,0.);
            },
            AccessoryKind::Glasses => {
                for side in [-1., 1.] {
                    for edge in [-1., 1.] {
                        let z = side * 0.36;
                        m.piece(slot, h * vec3(-0.08+edge*0.20,1.015,z),
                            h * vec3(0.043,0.042,0.63), m.ink.clone(), false, 0.);
                        m.piece(slot, h * vec3(-0.08,1.015,z+edge*0.28),
                            h * vec3(0.42,0.042,0.043), m.ink.clone(), false, 0.);
                    }
                }
                m.piece(slot, h * vec3(-0.08,1.015,0.), h * vec3(0.07,0.07,0.18), m.ink.clone(), false, 0.);
            }
        }
    }
}

#[derive(Component)]
pub(super) struct PatientRoot(pub super::Room3d);

pub(super) fn spawn_patient_rig(
    commands: &mut Commands, parent: Entity, kit: &Kit, surface: Surface, a: &PatientAppearance,
    bench: &mut super::physics::Bench, room: super::Room3d,
) -> PatientSockets {
    let plan = Plan::new(a);
    let root = commands.spawn((PatientRoot(room), ChildOf(parent), Visibility::Inherited,
        Transform::from_translation(surface.top).with_rotation(Quat::from_rotation_y(surface.yaw)))).id();
    let mut m = Model {
        commands, forms:kit.forms.clone(), cube: kit.cube.clone(), round: kit.round.clone(),
        skin: kit.colors[&a.skin].clone(), hair: kit.colors[&a.hair_color].clone(),
        gown: kit.colors[&a.gown].clone(), linen: kit.linen(), ink: kit.colors[&0x17191c].clone(),
    };
    let t = plan.torso;
    let torso = m.joint(root, t.center, "TorsoPivot");
    let chest = m.joint(torso,Vec3::ZERO,"BreathPivot");
    m.commands.entity(chest).insert((Motion,Breath { elapsed: 0., room }));
    let base=if room==super::Room3d::Exam {kit.colors[&0xa2a7a4].clone()} else {m.gown.clone()};
    m.form(chest,kit.forms.torso.clone(),Vec3::ZERO,t.half,base);
    let neck=vec3(-t.half.x-a.neck_len*0.5,plan.head.half.y.min(t.half.y)-t.half.y,0.);
    m.form(torso,kit.forms.joint.clone(),neck,vec3(a.neck_len*0.5+0.065,0.054,0.064),m.skin.clone());
    let head = m.joint(torso, plan.head.center - t.center, "HeadPivot");
    face(&mut m, head, plan.head.half, a, room);
    let arms = [(plan.arms[0], "LeftArmPivot"), (plan.arms[1], "RightArmPivot")].map(|(arm, name)| {
        let h = arm.half;
        let pivot = m.joint(torso, arm.center - t.center, name);
        let rise = arm.center.y - h.y;
        if rise > 0.001 {
            m.form(pivot,kit.forms.joint.clone(),vec3(0.,-h.y-rise*0.5,0.),
                vec3(h.x,rise*0.5+0.001,h.z),m.ink.clone());
        }
        m.form(pivot,kit.forms.arm.clone(),Vec3::ZERO,h,m.skin.clone());
        if room==super::Room3d::Exam {
            m.form(pivot,kit.forms.sleeve.clone(),vec3(-h.x*0.63,0.,0.),
                vec3(h.x*0.405,h.y+0.003,h.z+0.006),m.gown.clone());
        }
        m.form(pivot,kit.forms.cuff.clone(),h*vec3(0.83,-0.16,0.),vec3(0.012,h.y*0.88,h.z*0.91),m.linen.clone());
        m.form(pivot,kit.forms.hand.clone(),h*vec3(1.08,-0.24,0.),
            vec3(0.078,h.y*0.73,h.z*0.86),m.skin.clone());
        m.piece(pivot,h*vec3(1.06,0.04,-arm.center.z.signum()*0.57),vec3(0.066,h.y*0.55,h.z*0.76),m.skin.clone(),true,-0.26);
        pivot
    });
    let legs = [(plan.legs[0],"LeftLegPivot"),(plan.legs[1],"RightLegPivot")].map(|(leg,name)| {
        let mut origin = torso;
        let mut center = leg.center - t.center;
        if room == super::Room3d::Exam && name == "RightLegPivot" {
            let hip = center - Vec3::X * leg.half.x;
            origin = m.joint(torso, hip, "ReflexPivot");
            m.commands.entity(origin).insert(super::exam::Leg);
            center -= hip;
        }
        let pivot = m.joint(origin, center, name);
        m.form(pivot,kit.forms.leg.clone(),Vec3::ZERO,leg.half,m.gown.clone());
        if room==super::Room3d::Exam {
        let shoe=vec3(leg.half.x,0.017,0.);
        m.form(pivot,kit.forms.joint.clone(),shoe,vec3(0.060,leg.half.y+0.017,leg.half.z*0.91),m.linen.clone());
        m.piece(pivot,shoe+Vec3::X*0.051,vec3(0.031,0.16,leg.half.z*1.65),m.ink.clone(),true,0.);
        }
        pivot
    });
    bench.support_patient(surface, [t, plan.head, plan.arms[0], plan.arms[1], plan.legs[0], plan.legs[1]]
        .map(|part| (part.center, part.half)));
    let sockets = plan.sockets(chest, arms, legs, surface, a);
    m.commands.entity(root).insert(sockets.clone());
    sockets
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breath_and_blink_stay_bounded() {
        for seed in 0..16 {
            let mut last = None;
            let mut shut = 0;
            let mut count = 0;
            for step in 0..1800 {
                let t = step as f32*0.01;
                let (y,blink) = motion(t,seed,1+(seed%5) as i32);
                assert!((0.0..=CHEST_RISE).contains(&y) && (0.0..=1.).contains(&blink));
                assert_eq!(eyelids(super::super::Room3d::Op,blink),1.);
                assert_eq!(eyelids(super::super::Room3d::Exam,blink),blink);
                if blink>0. {
                    if shut==0 {
                        if let Some(prev) = last { assert!((299..=601).contains(&(step-prev))); }
                        last = Some(step);
                        count+=1;
                    }
                    shut+=1;
                } else if shut>0 {
                    if count>1 { assert!((12..=16).contains(&shut)); }
                    shut=0;
                }
            }
            assert!(count>=3);
        }
    }

    #[test]
    fn repeatable_but_varied() {
        let mut quirks = std::collections::BTreeSet::new();
        let mut styles = std::collections::BTreeSet::new();
        for seed in 0..512 {
            let a = generate_appearance(seed);
            assert_eq!(a, generate_appearance(seed));
            quirks.insert(a.quirk);
            styles.insert(a.hair);
        }
        assert_eq!(quirks.len(), 8);
        assert_eq!(styles.len(), HAIR_STYLES.len());
    }

    #[test]
    fn dimensions_stay_in_bounds() {
        for seed in 0..2048 {
            let a = generate_appearance(seed);
            assert!((MIN_NECK..=MAX_NECK).contains(&a.neck_len));
            for (v, min, max) in [
                (a.head_scale, MIN_HEAD, MAX_HEAD), (a.torso_scale, MIN_TORSO, MAX_TORSO),
                (a.left_arm_scale, MIN_ARM, MAX_ARM), (a.right_arm_scale, MIN_ARM, MAX_ARM),
                (a.leg_scale, MIN_LEG, MAX_LEG),
            ] {
                assert!(v.is_finite() && v.min_element() >= min && v.max_element() <= max);
            }
        }
    }

    #[test]
    fn both_arms_have_visible_geometry_and_rigid_sockets_for_every_build() {
        let table = super::super::scene::TablePlacement::default().surface();
        let mut world = World::new();
        let parent = world.spawn_empty().id();
        let kit = Kit::new(&mut Assets::default(), &mut Assets::default());
        let mut bench = super::super::physics::Bench::new(table);
        for index in 0..BODY_QUIRKS.len() {
            let seed = (0..4096).find(|&s| Dice(s).weighted(BODY_QUIRKS, |row| row.0) == index).unwrap();
            let a = generate_appearance(seed);
            let plan = Plan::new(&a);
            for room in [super::super::Room3d::Exam, super::super::Room3d::Op] {
                let sockets = spawn_patient_rig(&mut world.commands(), parent, &kit, table, &a, &mut bench, room);
                world.flush();
                for (i, face) in sockets.arms.iter().enumerate() {
                    let part = plan.arms[i];
                    assert!(face.half.is_finite() && face.half.min_element()>0.);
                    assert!(part.center.z.abs()-face.half.z > plan.torso.half.z);
                    assert!(part.center.y >= face.half.y);
                    let pivot = world.entity(face.pivot);
                    assert_eq!(pivot.get::<Name>().unwrap().as_str(),["LeftArmPivot","RightArmPivot"][i]);
                    assert_eq!(pivot.get::<Visibility>(),Some(&Visibility::Inherited));
                    assert_eq!(pivot.get::<Transform>().unwrap().scale, Vec3::ONE);
                    let children = pivot.get::<Children>().unwrap();
                    assert!(children.len() >= 4);
                    for child in children.iter() {
                        let entity = world.entity(child);
                        let scale = entity.get::<Transform>().unwrap().scale;
                        assert!(entity.contains::<Mesh3d>() && scale.is_finite() && scale.min_element()>0.);
                    }
                }
                assert_ne!(sockets.arms[0].pivot,sockets.arms[1].pivot);
                for zone in [TreatmentZone::Shoulder,TreatmentZone::Forearm] {
                    assert_eq!(sockets.get(zone).pivot,sockets.arms[0].pivot);
                }
            }
        }
    }

    #[test]
    fn rounded_builds_fit_the_exported_pad_and_keep_probe_hits() {
        let surface=super::super::scene::TablePlacement::default().surface();
        for seed in 0..512 {
            let a=generate_appearance(seed);
            let plan=Plan::new(&a);
            assert!(plan.head.center.x-plan.head.half.x >= -surface.half.x);
            for leg in plan.legs {
                assert!(leg.center.x+leg.half.x+0.078<=surface.half.x);
                assert!((leg.center.y-leg.half.y).abs()<0.0001);
            }
            for part in [plan.torso,plan.head] {
                assert!((part.center.y-part.half.y).abs()<0.0001);
            }
            let sockets=plan.sockets(Entity::PLACEHOLDER,[Entity::PLACEHOLDER;2],[Entity::PLACEHOLDER;2],surface,&a);
            for s in sockets.iter() {
                let ray=Ray3d::new(s.world_pos+Vec3::Y*0.4,Dir3::NEG_Y);
                let pt=super::super::plane(ray,s.world_pos.y).unwrap();
                assert!(pt.distance(s.world_pos)<s.radius);
                assert!((pt.z-surface.top.z).abs()<surface.half.y);
            }
        }
    }

    #[test]
    fn sockets_follow_the_top_faces() {
        let table = super::super::scene::TablePlacement::default().surface();
        for seed in 0..512 {
            let a = generate_appearance(seed);
            let p = Plan::new(&a);
            let sockets = p.sockets(Entity::PLACEHOLDER, [Entity::PLACEHOLDER;2], [Entity::PLACEHOLDER;2], table, &a);
            for s in sockets.sites {
                let part = if s.zone == TreatmentZone::Torso { p.torso } else { p.arms[0] };
                let top = table.top.y + part.center.y + part.half.y;
                assert!(s.world_pos.y > table.top.y && (s.world_pos.y - top).abs() < 0.007);
                assert!(s.radius.is_finite() && s.radius > 0.);
            }
        }
    }
}
