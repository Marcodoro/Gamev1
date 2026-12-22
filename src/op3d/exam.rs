//! Exam fixtures, diagnostic responses and the editable referral.
use bevy::prelude::*;
use super::{
    Room3d, camera::Station, chart::Decisions,
    cases::CaseRecord, displays::{self, Display},
    patient::{PatientSockets, TreatmentZone::{self, *}},
    physics::{self, Bench, Surface}, rooms::Room, scene::{Highlight, PropModel},
    tools::{self, Tool, ToolId, ToolTier::{self, Cheap, Proper}},
};

const EXAM_OFFSET: Vec3 = Vec3::ZERO;
const EXAM_SCALE: f32 = 1.;
const EXAM_ROT_Y: f32 = 0.;
const TABLE: Surface = Surface {
    top: Vec3::new(0., 0.97, 0.), half: Vec2::new(1.20, 0.38), yaw: 0.,
};
pub(super) const TRAY_TOP: Vec3 = Vec3::new(-1.66, 1.04, -1.32);
const MONITOR: Vec3 = Vec3::new(1.64, 1.39, -0.54);
const CLIPBOARD: Vec3 = Vec3::new(1.64, 0.98, 0.13);
const DOORS: [(Station, f32); 2] = [(Station::Office, -0.68), (Station::OpDoor, 0.68)];
const BACK_Z: f32 = -1.75;
const LAMP: Vec3 = Vec3::new(-0.15, 2.74, 1.15);
const LAMP_TARGET: Vec3 = Vec3::new(0., 0.92, -0.46);
const LAMP_COLOR: Color = Color::srgb_u8(255, 249, 236);
const LAMP_INTENSITY: f32 = 96_000.;
const BOUNCE_LM: f32 = 4_800.;
const BOUNCE_POS: Vec3 = Vec3::new(0.52, 1.88, -0.88);
const PAD: Color = Color::srgb_u8(55, 62, 69);
const OVERVIEW: Vec3 = Vec3::new(0., 3.65, 6.46);
const TRAY_EYE: Vec3 = Vec3::new(0., 1.24, 0.43);
const TRAY_FOV: f32 = 38.;
const CLIPBOARD_EYE: Vec3 = Vec3::new(0., 1.20, 0.);
const CLIPBOARD_FOV: f32 = 33.;
const PATIENT_EYE: Vec3 = Vec3::new(0., 1.60, 0.55);
const MONITOR_DISTANCE: f32 = 1.24;
const MONITOR_FOV: f32 = 27.20074; // 216 rows at 270p, 288 at 360p.
const OBSTACLES: &[(f32, f32, f32, f32)] = &[
    (0., BACK_Z, 3.25, 0.07), (0., 1.56, 3.25, 0.06),
    (-3.22, 0., 0.06, 1.8), (3.22, 0., 0.06, 1.8),
    (TRAY_TOP.x, TRAY_TOP.z, 0.35, 0.32), (CLIPBOARD.x, -0.21, 0.38, 0.62),
];

pub(super) fn bench() -> Bench {
    Bench::layout(TABLE, TRAY_TOP - physics::PREP.top, OBSTACLES)
}

pub(super) fn view(station: Station) -> (Vec3, Vec3, f32) {
    match station {
        Station::Tray => (TRAY_TOP + TRAY_EYE - Vec3::X*0.20, TRAY_TOP - Vec3::X*0.20, TRAY_FOV),
        Station::Patient => (TABLE.top + PATIENT_EYE, TABLE.top + Vec3::Y * 0.14, 54.5),
        Station::Monitor => (MONITOR + Vec3::Z * MONITOR_DISTANCE, MONITOR, MONITOR_FOV),
        Station::Clipboard => (CLIPBOARD + CLIPBOARD_EYE, CLIPBOARD, CLIPBOARD_FOV),
        _ => (OVERVIEW, Vec3::Y * 1.00, 25.),
    }
}

pub(super) fn stations() -> [(Station, Aabb3d); 6] {
    let [office, op] = DOORS.map(|(station, x)| {
        (station, Aabb3d::new(vec3(x, 1.07, BACK_Z + 0.10), vec3(0.47, 1.07, 0.10)))
    });
    [
        office, op,
        (Station::Tray, Aabb3d::new(TRAY_TOP, vec3(0.38, 0.30, 0.34))),
        (Station::Patient, Aabb3d::new(TABLE.top, vec3(TABLE.half.x, 0.31, TABLE.half.y))),
        (Station::Monitor, Aabb3d::new(MONITOR, vec3(0.37, 0.29, 0.12))),
        (Station::Clipboard, Aabb3d::new(CLIPBOARD, vec3(0.38, 0.11, 0.32))),
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DiagToolId { Ir, Analog, Digital, Tube, Auto, Dial, Hammer, Mallet }
use DiagToolId::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Check { Temp, Sound, Pressure, Reflex }
use Check::*;

pub(super) struct Spec {
    pub id: DiagToolId,
    pub name: &'static str,
    pub tier: ToolTier,
    pub cost: i32,
    pub half: Vec3,
    pub check: Check,
}

const fn spec(id: DiagToolId, name: &'static str, tier: ToolTier, cost: i32, check: Check,
    x: f32, y: f32, z: f32) -> Spec {
    Spec { id, name, tier, cost, check, half: Vec3::new(x, y, z) }
}

pub(super) const TOOLS: [Spec; 8] = [
    spec(Ir,      "THERMOMETER",    Proper, 24, Temp,     0.037, 0.021, 0.075),
    spec(Analog,  "ANALOG STRIP",  Cheap,   3, Temp,     0.021, 0.005, 0.075),
    spec(Digital, "DIGI-SCOPE",    Proper, 28, Sound,    0.036, 0.015, 0.080),
    spec(Tube,    "ACOUSTIC TUBE", Cheap,   5, Sound,    0.039, 0.015, 0.083),
    spec(Auto,    "AUTO-CUFF",     Proper, 22, Pressure, 0.048, 0.024, 0.071),
    spec(Dial,    "MANUAL DIAL",   Cheap,   4, Pressure, 0.048, 0.024, 0.071),
    spec(Hammer,  "RUBBER HAMMER", Proper, 16, Reflex,   0.049, 0.020, 0.083),
    spec(Mallet,  "PLASTIC MALLET",Cheap,   2, Reflex,   0.049, 0.020, 0.083),
];

impl DiagToolId {
    pub fn spec(self) -> &'static Spec { &TOOLS[self as usize] }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind { Align, Seam, Scan, Heat }
use Kind::*;
pub(super) const KINDS: [Kind; 4] = [Align, Seam, Scan, Heat];
pub(super) const ZONES: [TreatmentZone; 3] = [Forearm, Shoulder, Torso];

impl Kind {
    pub fn label(self) -> &'static str { ["ALIGN", "SEAL", "SCAN", "COOL"][self as usize] }
}

impl TreatmentZone {
    pub fn label(self) -> &'static str { ["LEFT ARM", "SHOULDER", "CHEST"][self as usize] }
}

// Normalized temperature, sound, pressure and reflex signals. The largest
// departure from the reference band identifies the faulty mechanism.
struct Clue(Kind, TreatmentZone, [i32; 4]);
const NORMAL: [i32; 4] = [40, 40, 40, 40];
const DIAGNOSTIC_CLUES: [Clue; 12] = [
    Clue(Align, Forearm,  [46, 54, 51, 91]),
    Clue(Align, Shoulder, [48, 57, 53, 88]),
    Clue(Align, Torso,    [49, 56, 50, 86]),
    Clue(Seam,  Forearm,  [51, 58,  8, 48]),
    Clue(Seam,  Shoulder, [53, 56,  6, 49]),
    Clue(Seam,  Torso,    [54, 60,  4, 50]),
    Clue(Scan,  Forearm,  [58, 94, 55, 53]),
    Clue(Scan,  Shoulder, [57, 91, 56, 55]),
    Clue(Scan,  Torso,    [56, 89, 57, 54]),
    Clue(Heat,  Forearm,  [89, 63, 61, 58]),
    Clue(Heat,  Shoulder, [92, 65, 63, 59]),
    Clue(Heat,  Torso,    [95, 64, 62, 57]),
];

pub(super) fn truth(seed: u64) -> (Kind, TreatmentZone) {
    // Independent of the default direct-entry OP practice rotation.
    let mut dice = super::patient::Dice(seed ^ 0x7d39_8ecc_2375_6d10);
    let index = dice.next() ^ dice.next().rotate_left(11);
    let clue = &DIAGNOSTIC_CLUES[index as usize % DIAGNOSTIC_CLUES.len()];
    (clue.0, clue.1)
}

#[derive(Default, Clone, Copy)]
struct Noise {
    phase: u32,
    moving: bool,
    loud: bool,
    drift: i32,
    steady: f32,
    offset: i32,
    amplitude: i32,
    lock_time: f32,
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub(super) struct Reading {
    pub id: DiagToolId,
    pub zone: TreatmentZone,
    pub value: i32,
    pub flag: &'static str,
}

fn sample(truth: (Kind, TreatmentZone), zone: TreatmentZone, id: DiagToolId,
    quirk: &str, noise: Noise) -> Reading {
    let channel = id.spec().check as usize;
    let signal = DIAGNOSTIC_CLUES.iter().find(|row| (row.0, row.1) == truth && row.1 == zone)
        .map_or(NORMAL, |row| row.2)[channel];
    let signal = signal + noise.offset;
    let jitter = ((noise.phase.wrapping_mul(7919).rotate_left(7) % 23) as i32 - 11)
        * (8 + noise.amplitude) / 8;
    let skew = match quirk {
        "BIG ARMS" | "BIG L-ARM" => 28,
        "LANKY" => -26,
        _ => 0,
    };
    let (value, flag) = match id {
        Analog => {
            let gain = (noise.steady / (1.3 + noise.lock_time)).min(1.);
            let lag = ((signal - 31) as f32 * gain).round() as i32;
            (31 + lag + if noise.moving { 2*jitter } else { jitter/4 },
                if noise.moving { "DRIFT" } else if gain < 1. { "WAIT" } else { "STRIP" })
        }
        Tube if noise.loud || noise.moving => (49 + 3*jitter, "NOISE"),
        Tube => (signal * 3 / 4 + jitter, "TUBE"),
        Ir | Digital | Auto if noise.steady < noise.lock_time => (signal + jitter/3, "WAIT"),
        Auto if skew != 0 => (signal, "BAD FIT"),
        Dial => (signal + skew + noise.drift + jitter/3, if noise.drift != 0 { "DRIFT" } else { "DIAL" }),
        Mallet if quirk == "LONG LEGS" => (88 + jitter, "KICK"),
        Mallet => (signal / 2 + jitter, "TAP"),
        _ => (signal, "LOCKED"),
    };
    Reading { id, zone, value: value.clamp(1, 99), flag }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Vitals {
    pub chart: [[Option<Reading>; 3]; 4],
    pub last: Option<Reading>,
}

impl Vitals {
    fn log(&mut self, reading: Reading) {
        let check = reading.id.spec().check;
        self.chart[check as usize][reading.zone as usize] = Some(reading);
        self.last = Some(reading);
    }

}

#[derive(Component)]
pub(super) struct Leg;

pub(super) struct Exam {
    pub kind: Kind,
    pub zone: TreatmentZone,
    pub submitted: bool,
    pub asked: [bool; 3],
    pub decisions: Decisions,
    pub quirk: &'static str,
    pub vitals: Vitals,
    used: Vec<(DiagToolId, ToolTier)>,
    contact: Option<(DiagToolId, TreatmentZone)>,
    steady: f32,
    interval: f32,
    phase: u32,
    noise_time: f32,
    tap_cd: f32,
    kick: f32,
    age: f32,
}

impl Exam {
    pub fn new(seed: u64) -> Self {
        Self {
            kind: Align, zone: Forearm, submitted: false, quirk: "", vitals: Vitals::default(),
            asked: [false;3], decisions: Decisions::default(),
            used: Vec::new(), contact: None, steady: 0., interval: 0., phase: seed as u32,
            noise_time: 0., tap_cd: 0., kick: 0., age: 1.,
        }
    }

    pub fn record(&self, record: &mut CaseRecord) {
        record.decisions = self.decisions;
        record.decisions.over_60_joint &= record.chart.age >= 60;
        record.diagnosed_kind = self.kind;
        record.diagnosed_zone = self.zone;
        record.diagnosis_correct = (self.kind, self.zone) == (record.true_kind, record.true_zone);
        record.exam_tools_used.clone_from(&self.used);
        record.exam_skipped = self.used.is_empty();
    }

    pub fn tick(&mut self, dt: f32, held: Option<(Tool, Vec3, f32)>, sockets: &PatientSockets,
        record: &CaseRecord, drift: i32, loud: bool, effects: &mut Vec<(u16, f32)>) -> &'static str {
        self.noise_time = if loud { 3. } else { (self.noise_time - dt).max(0.) };
        self.tap_cd = (self.tap_cd - dt).max(0.);
        self.age += dt;
        let contact = held.and_then(|(tool, p, speed)| {
            let ToolId::Diagnostic(id) = tool.id else { return None };
            sockets.iter().find(|socket| {
                let d = p - socket.world_pos;
                d.xz().length() <= socket.radius && (d.y - tool.half.y).abs() < 0.06
            }).map(|s| (id, s.zone, speed))
        });
        let Some((id, zone, speed)) = contact else {
            self.contact = None;
            return held.map_or("", |(tool, ..)| tool.id.name());
        };
        let entering = self.contact != Some((id, zone));
        let moving = speed > 0.15;
        if entering {
            self.contact = Some((id, zone));
            self.interval = 0.;
            self.steady = 0.;
            let entry = (id, id.spec().tier);
            if !self.used.contains(&entry) { self.used.push(entry); }
        }
        self.steady = if moving { (self.steady - dt*2.).max(0.) } else { self.steady + dt };
        self.interval -= dt;
        let tap = id.spec().check == Reflex;
        if self.interval <= 0. && (entering || !tap) {
            self.interval = 0.1;
            self.phase = self.phase.wrapping_add(1);
            let chart = record.chart;
            let fit = i32::from(matches!(self.quirk, "LANKY" | "BIG ARMS" | "BIG L-ARM"));
            let channel = id.spec().check as u32 * 3 + zone as u32;
            let roll = record.seed.rotate_right(channel*5) as u32;
            let severity = if zone == record.true_zone { chart.severity-3 } else { 0 };
            let noise = Noise {
                phase: self.phase, moving, loud: self.noise_time > 0., drift, steady: self.steady,
                offset: (roll%7) as i32-3 + severity,
                amplitude: chart.jitter + 2*fit + chart.severity,
                lock_time: 0.12 + ((roll>>8)%20) as f32*0.01
                    + (chart.age/20 + fit + chart.severity) as f32*0.035,
            };
            let r = sample((record.true_kind, record.true_zone), zone, id, self.quirk, noise);
            self.vitals.log(r);
            if entering && self.tap_cd == 0. {
                if speed > 0.075 {
                    effects.push((if tap { 1015 } else { 1013 }, (speed*0.17).clamp(0.08,0.28)));
                }
                self.tap_cd = 0.24;
                self.age = 0.;
                self.kick = if tap { r.value as f32 * if id == Mallet { 0.004 } else { 0.0025 } }
                    else { 0.018 };
            }
        }
        zone.label()
    }

    pub fn swing(&self) -> Quat {
        if self.age >= 0.8 { return Quat::IDENTITY; }
        let t = self.age;
        Quat::from_rotation_z(self.kick * (19.*t).sin().abs() * (-5.*t).exp())
    }
}

// Cast against each socket's own top plane. This keeps the near arm
// reachable beside a tall torso without assuming a fixed mannequin size.
pub(super) fn aim(ray: Ray3d, sockets: &PatientSockets, tool: Tool) -> Option<Vec3> {
    sockets.iter().filter_map(|s| {
        let p = super::plane(ray, s.world_pos.y + tool.half.y + 0.015)?;
        Some((p, (p - s.world_pos).xz().length_squared()))
    }).min_by(|a,b| a.1.total_cmp(&b.1)).map(|(p,_)| p)
}

pub(super) fn patient(commands: &mut Commands, parent: Entity, kit: &super::patient::Kit,
    appearance: &super::patient::PatientAppearance, bench: &mut Bench) {
    let sockets = super::patient::spawn_patient_rig(commands, parent, kit,
        TABLE, appearance, bench, Room3d::Exam);
    for s in sockets.iter() {
        commands.spawn((ChildOf(s.pivot), Mesh3d(kit.ring.clone()), MeshMaterial3d(kit.linen()),
            Transform::from_translation(s.local_offset + Vec3::Y * 0.006)));
    }
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer, room: &Room,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Handle<Image> {
    let root = room.root;
    let cube = meshes.add(Cuboid::default());
    let cylinder = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(12));
    let mut matte = |base_color| materials.add(StandardMaterial {
        base_color, perceptual_roughness: 0.94, ..default()
    });
    let wall = matte(Color::srgb_u8(165,151,138));
    let floor = matte(Color::srgb_u8(130,126,120));
    let steel = matte(Color::srgb_u8(124,130,132));
    let trim = matte(Color::srgb_u8(63,66,65));
    let pad = matte(PAD);
    let paper = matte(Color::srgb_u8(222,217,197));
    let block = |c: &mut Commands, p, size, mat: &Handle<StandardMaterial>| {
        c.spawn((ChildOf(root), Mesh3d(cube.clone()), MeshMaterial3d(mat.clone()),
            Transform::from_translation(p).with_scale(size))).id()
    };
    // A replacement architectural shell keeps the interactive fixtures and anchors.
    if std::path::Path::new("assets/models/exam.glb").is_file() {
        commands.spawn((ChildOf(root),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("models/exam.glb"))),
            Transform::from_translation(EXAM_OFFSET).with_scale(Vec3::splat(EXAM_SCALE))
                .with_rotation(Quat::from_rotation_y(EXAM_ROT_Y))));
    } else {
        block(commands, vec3(0.,-0.05,2.), vec3(6.6,0.10,7.6), &floor);
        block(commands, vec3(0.,1.5,BACK_Z-0.05), vec3(6.6,3.,0.10), &wall);
        block(commands, vec3(0.,0.06,BACK_Z+0.02), vec3(6.6,0.12,0.04), &trim);
        block(commands, vec3(0.,0.89,BACK_Z+0.01), vec3(6.6,0.06,0.03), &steel);
        for x in [-3.25,3.25] {
            block(commands, vec3(x,1.5,2.), vec3(0.10,3.,7.6), &wall);
        }
    }
    for (station, x) in DOORS {
        let p = vec3(x,1.07,BACK_Z+0.06);
        block(commands, p, vec3(0.96,2.14,0.10), &trim);
        let slab = block(commands, p + vec3(0.,-0.03,0.068), vec3(0.87,2.08,0.04), &steel);
        commands.entity(slab).insert(Highlight::new(station, &steel, materials));
        block(commands, p + vec3(-0.28,-0.10,0.11), vec3(0.18,0.04,0.06), &pad);
        displays::sign(commands, root, station.label(), p + vec3(0.,0.64,0.092), 0.74, meshes, materials, images);
    }
    // Pedestal, steel rail and segmented pad.
    let base = TABLE.top - Vec3::Y * TABLE.top.y;
    block(commands, base + vec3(-0.15,0.08,0.), vec3(0.57,0.16,0.57), &trim);
    block(commands, base + vec3(-0.15,0.47,0.), vec3(0.34,0.74,0.34), &steel);
    block(commands, TABLE.top - Vec3::Y*0.14, vec3(2.36,0.08,0.72), &steel);
    for x in [-0.8,0.,0.8] {
        let part = block(commands, TABLE.top + vec3(x,-0.05,0.), vec3(0.784,0.10,0.76), &pad);
        commands.entity(part).insert(Highlight::new(Station::Patient, &pad, materials));
    }
    let cabinet = block(commands, TRAY_TOP - Vec3::Y*0.22, vec3(0.71,0.44,0.65), &steel);
    commands.entity(cabinet).insert(Highlight::new(Station::Tray, &steel, materials));
    for y in [-0.12,-0.32] {
        block(commands, TRAY_TOP + vec3(0.,y,0.33), vec3(0.61,0.15,0.02), &trim);
        block(commands, TRAY_TOP + vec3(0.,y,0.35), vec3(0.20,0.03,0.03), &steel);
    }
    block(commands, TRAY_TOP + vec3(0.,-0.10,-0.37), vec3(0.60,0.32,0.12), &trim);
    tools::furnish(commands, root, Room3d::Exam, meshes, materials);

    block(commands, CLIPBOARD + vec3(0.,-0.08,-0.34), vec3(0.76,0.08,1.24), &steel);
    block(commands, CLIPBOARD + vec3(0.,-0.55,-0.34), vec3(0.67,0.86,1.14), &trim);
    block(commands, CLIPBOARD - Vec3::Y*0.02, vec3(0.48,0.04,0.52), &pad);
    let sheet = block(commands, CLIPBOARD, vec3(0.42,0.01,0.46), &paper);
    commands.entity(sheet).insert(Highlight::new(Station::Clipboard, &paper, materials));
    block(commands, CLIPBOARD + vec3(0.,0.012,-0.21), vec3(0.16,0.02,0.07), &steel);
    for z in [-0.10,-0.03,0.04,0.11] {
        block(commands, CLIPBOARD + vec3(0.,0.006,z), vec3(0.32,0.002,0.015), &steel);
    }
    block(commands, MONITOR + vec3(0.,-0.31,-0.07), vec3(0.13,0.31,0.13), &steel);
    let bezel = block(commands, MONITOR - Vec3::Z*0.07, vec3(0.72,0.55,0.13), &trim);
    commands.entity(bezel).insert(Highlight::new(Station::Monitor, &trim, materials));
    displays::screen(commands, root, Display::Vitals, Transform::from_translation(MONITOR),
        vec2(0.64,0.48), meshes, materials, images);

    let stool = commands.spawn((ChildOf(root), Transform::default(), Visibility::Inherited,
        PropModel(0, Room3d::Exam))).id();
    for (y, d, h, mat) in [(0.62,0.53,0.12,&pad),(0.32,0.09,0.51,&steel),(0.51,0.16,0.10,&trim)] {
        commands.spawn((ChildOf(stool), Mesh3d(cylinder.clone()), MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.,y,0.).with_scale(vec3(d,h,d))));
    }
    for i in 0..5 {
        let q = Quat::from_rotation_y(i as f32 * std::f32::consts::TAU/5.);
        for (p, size, mat) in [(vec3(0.14,0.11,0.),vec3(0.28,0.05,0.05),&steel),
            (vec3(0.27,0.05,0.),vec3(0.09,0.10,0.07),&pad)] {
            commands.spawn((ChildOf(stool), Mesh3d(cube.clone()), MeshMaterial3d(mat.clone()),
                Transform::from_translation(q*p).with_rotation(q).with_scale(size)));
        }
    }
    super::rooms::bounce(commands, room.lights, BOUNCE_POS, BOUNCE_LM);
    commands.spawn((ChildOf(room.lights), SpotLight {
        color: LAMP_COLOR, intensity: LAMP_INTENSITY, range: 6., shadow_maps_enabled: true,
        inner_angle: 0.42, outer_angle: 1.16, ..default()
    }, Transform::from_translation(LAMP).looking_at(LAMP_TARGET, Dir3::Y)));
    // The patient HUD remains full detail even while the wall monitor is distant.
    displays::hud(commands, root, images)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{camera, cases::Case, scene::TablePlacement, Mode, OpCamera, Workspace};

    #[test]
    fn signals_are_repeatable_local_and_sensitive_to_cheap_hardware() {
        for (i, tool) in TOOLS.iter().enumerate() {
            assert_eq!(tool.id as usize, i);
        }
        for Clue(kind, zone, expected) in DIAGNOSTIC_CLUES {
            let read = |id, at| sample((kind, zone), at, id, "STANDARD", Noise::default()).value;
            for (i, id) in [Ir, Digital, Auto, Hammer].into_iter().enumerate() {
                assert_eq!(read(id, zone), expected[i]);
                assert_ne!(read(id, zone), NORMAL[i]);
                assert_eq!(read(id, ZONES[(zone as usize + 1) % 3]), NORMAL[i]);
            }
        }
        let read = |id, quirk| sample((Heat, Forearm), Forearm, id, quirk, Noise::default());
        for body in ["BIG ARMS", "BIG L-ARM", "LANKY"] {
            assert_eq!(read(Auto, body).value, read(Auto, "STANDARD").value);
            assert_eq!(read(Auto, body).flag, "BAD FIT");
            assert!((read(Dial, body).value - read(Dial, "STANDARD").value).abs() >= 26);
        }
        assert!(read(Mallet, "LONG LEGS").value > read(Hammer, "LONG LEGS").value);
        assert!(read(Mallet, "STANDARD").value < read(Hammer, "STANDARD").value);
        assert!(read(Analog, "STANDARD").value < read(Ir, "STANDARD").value);
        let shifted = Noise { drift: 13, ..default() };
        let dial = || sample((Heat, Forearm), Forearm, Dial, "STANDARD", shifted);
        assert_eq!(dial(), dial());
        assert_eq!(dial().value, read(Dial, "STANDARD").value + 13);
        let loud = Noise { loud: true, ..default() };
        assert_eq!(sample((Heat, Forearm), Forearm, Tube, "STANDARD", loud).flag, "NOISE");
    }

    #[test]
    fn referral_preserves_identity_and_uses_even_an_untested_wrong_choice() {
        let seed = 0x1289_8942_7532_1857;
        let mut case = Case::first(seed);
        let summary = super::super::patient::generate_appearance(seed).appearance_summary;
        case.record.appearance_summary = summary.clone();
        let hidden = (case.record.true_kind, case.record.true_zone);
        for kind in KINDS {
            for zone in ZONES {
                case.exam.kind = kind;
                case.exam.zone = zone;
                case.submit();
                let r = &case.record;
                assert_eq!((r.seed, &r.appearance_summary), (seed, &summary));
                assert_eq!((r.true_kind, r.true_zone), hidden);
                assert_eq!((r.diagnosed_kind, r.diagnosed_zone), (kind, zone));
                assert_eq!(r.diagnosis_correct, (kind, zone) == hidden);
                assert!(r.exam_skipped && r.exam_tools_used.is_empty());
                assert_eq!(case.zone(), zone);
                assert!(case.hint(None).starts_with(["ALIGN","SEAL","SCAN","COOL"][kind as usize]));
            }
        }
        case.exam.used = vec![(Ir, Proper), (Dial, Cheap)];
        (case.exam.kind, case.exam.zone) = hidden;
        case.submit();
        assert_eq!(case.record.exam_tools_used, case.exam.used);
        assert!(case.record.diagnosis_correct && !case.record.exam_skipped);
    }

    #[test]
    fn doors_reach_both_rooms_and_escape_only_closes_the_station() {
        let table = TablePlacement::default();
        let mut rig = camera::Rig::default();
        let mut work = Workspace::default();
        for (door, room) in [(Station::Office, Room3d::Office), (Station::ExamDoor, Room3d::Exam),
            (Station::Office, Room3d::Office), (Station::ExamDoor, Room3d::Exam),
            (Station::OpDoor, Room3d::Op), (Station::ExamDoor, Room3d::Exam)] {
            work.through_door(&mut rig, door);
            assert_eq!((rig.room, rig.station), (room, Station::Overview));
        }
        assert!(work.case.exam.submitted && work.case.record.exam_skipped);
        for (station, bounds) in stations() {
            let center: Vec3 = ((bounds.min + bounds.max) * 0.5).into();
            let ray = Ray3d::new(OVERVIEW, Dir3::new(center - OVERVIEW).unwrap());
            assert_eq!(rig.room.pick(ray, &table), Some(station));
        }
        rig.go(Station::Clipboard, &table);
        let mut app = App::new();
        app.insert_resource(work).insert_resource(rig).insert_resource(table)
            .init_resource::<Mode>().init_resource::<Time>().init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>().add_systems(Update, camera::navigate);
        app.world_mut().spawn(Window { focused: true, ..default() });
        app.world_mut().spawn((Camera3d::default(), OpCamera, camera::overview(vec2(1280.,720.))));
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        app.update();
        let rig = app.world().resource::<camera::Rig>();
        assert_eq!((rig.room, rig.station), (Room3d::Exam, Station::Overview));
    }
}
