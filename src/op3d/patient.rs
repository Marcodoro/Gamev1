//! Replayable measurements in table space. X runs head to shoes, Y points up.
use bevy::prelude::*;
use super::physics::Surface;
use super::patients::{self, CharacterAppearanceSpec, HeadAccessory, Posture};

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

// Dimensions are independent axes, never independent left and right rolls.
#[derive(Clone, Copy)]
struct BodyArchetype {
    weight: u32,
    name: &'static str,
    head: f32,
    shoulders: f32,
    depth: f32,
    arm: f32,
    legs: f32,
    neck: f32,
    hands: f32,
    shoes: f32,
    hips: f32,
    tilt: f32,
    slouch: f32,
    pear: bool,
    brows: f32,
    hair: Option<usize>,
    glasses: bool,
}
const BASE: BodyArchetype = BodyArchetype {
    weight: 20,
    name: "STANDARD",
    head: 1.,
    shoulders: 1.,
    depth: 1.,
    arm: 1.,
    legs: 1.,
    neck: 0.052,
    hands: 1.,
    shoes: 1.,
    hips: 1.,
    tilt: 0.,
    slouch: 0.05,
    pear: false,
    brows: 0.,
    hair: None,
    glasses: false,
};
const BODIES: &[BodyArchetype] = &[
    BASE,
    BodyArchetype {
        weight: 15,
        name: "FRIDGE",
        head: 0.70,
        shoulders: 1.26,
        depth: 1.19,
        arm: 1.15,
        legs: 0.81,
        neck: 0.04,
        hands: 1.09,
        brows: 0.23,
        hair: Some(1),
        ..BASE
    },
    BodyArchetype {
        weight: 17,
        name: "BEANPOLE",
        head: 0.88,
        shoulders: 0.79,
        depth: 0.79,
        arm: 0.85,
        legs: 1.34,
        neck: 0.094,
        hands: 1.32,
        hips: 0.86,
        tilt: 0.11,
        slouch: 0.19,
        brows: -0.19,
        ..BASE
    },
    BodyArchetype {
        weight: 14,
        name: "PEAR",
        head: 1.25,
        shoulders: 1.06,
        depth: 1.07,
        arm: 1.,
        legs: 0.79,
        hips: 1.16,
        shoes: 1.24,
        pear: true,
        brows: -0.23,
        ..BASE
    },
    BodyArchetype {
        weight: 10,
        name: "BOOKKEEPER",
        head: 1.11,
        arm: 0.89,
        shoulders: 0.9,
        slouch: 0.26,
        tilt: -0.08,
        glasses: true,
        brows: 0.19,
        ..BASE
    },
    BodyArchetype {
        weight: 9,
        name: "POWERLIFTER",
        head: 0.88,
        shoulders: 1.09,
        depth: 1.15,
        arm: 1.39,
        hands: 1.16,
        legs: 0.9,
        neck: 0.04,
        hair: Some(0),
        ..BASE
    },
    BodyArchetype {
        weight: 8,
        name: "BOBBLE HEAD",
        head: 1.47,
        shoulders: 0.90,
        arm: 0.89,
        legs: 0.95,
        tilt: -0.12,
        neck: 0.062,
        brows: -0.25,
        ..BASE
    },
    BodyArchetype {
        weight: 7,
        name: "LONG LEGS",
        legs: 1.42,
        shoulders: 0.96,
        shoes: 1.2,
        neck: 0.043,
        slouch: 0.14,
        ..BASE
    },
];
const SKIN_TONES: &[u32] = &[0xdcb799, 0xae8265, 0x805941, 0xe7c7ad, 0x644539, 0xc99572, 0xb17351, 0x8e5842, 0xe9b38e, 0x523a30];
const HAIR_COLORS: &[u32] = &[0x362e2b, 0x594637, 0x988470, 0x844c32, 0x272429, 0xb9b5a9, 0x604037, 0xd1b795, 0x56352a];

type HairStyle = (u32, &'static str, fn(&mut Model, Entity, Vec3));
const HAIR_STYLES: &[HairStyle] = &[
    (17, "BALD", bald), (24, "SHORT", short), (22, "SIDE PART", side_part),
    (16, "FLAT TOP", flat_top), (21, "QUIFF", quiff),
];



#[derive(Clone, PartialEq, Debug)]
pub(super) struct PatientAppearance {
    seed: u64,
    pub quirk: &'static str,
    pub head_scale: Vec3,
    pub neck_len: f32,
    pub torso_scale: Vec3,
    pub left_arm_scale: Vec3,
    pub right_arm_scale: Vec3,
    pub leg_scale: Vec3,
    pub pear:bool,
    hand:f32,shoe:f32,hips:f32,tilt:f32,slouch:f32,brows:f32,
    skin: u32,
    site_shift: f32,
    site_yaw: f32,
    hair_color: u32,
    wardrobe: CharacterAppearanceSpec,
    hair: usize,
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
    BODIES[Dice(seed).weighted(BODIES, |row| row.weight)].name
}

#[cfg(test)]
pub(super) fn generate_appearance(seed: u64) -> PatientAppearance {
    appearance_for(seed, patients::seeded(seed).appearance)
}

pub(super) fn appearance_for(seed:u64, wardrobe:CharacterAppearanceSpec) -> PatientAppearance {
    let mut rng = Dice(seed);
    let body = BODIES[rng.weighted(BODIES, |row| row.weight)];
    body.resolve(rng,wardrobe)
}
impl BodyArchetype {
    fn resolve(self, mut rng: Dice, wardrobe: CharacterAppearanceSpec) -> PatientAppearance {
        let Self { name: quirk, head, shoulders: width, arm, legs, neck, .. } = self;
        let hair = self.hair.unwrap_or_else(|| rng.weighted(HAIR_STYLES, |row| row.0));
        // Keep the seeded body and socket stream stable after retiring the two
        // random accessory rolls. Only the scheduled wardrobe supplies a prop.
        if !self.glasses { rng.next(); }
        rng.next();
        let arms = rng.scale(arm.sqrt(), arm, arm, MIN_ARM, MAX_ARM);
        let appearance_summary = format!("{quirk} / {:?}", wardrobe.head_accessory);
        // Fit shoulders before Plan::new computes sleeves, drape and sockets.
        let (breadth, depth, slouch, turn) = match wardrobe.posture {
            Posture::Neutral => (1.,1.,self.slouch,self.tilt),
            Posture::BroadSlump => (1.17,0.96,-0.19,-0.075),
            Posture::RigidUpright => (1.035,1.07,0.053,0.),
            Posture::NervousLean => (0.945,1.02,-0.225,0.155),
            Posture::HeavySlouch => (0.97,0.93,-0.328,-0.11),
        };
        PatientAppearance {
            seed: rng.0,
            quirk,
            hair,
            pear: self.pear,
            hand: rng.vary(self.hands),
            shoe: rng.vary(self.shoes),
            hips: self.hips,
            tilt: turn + self.tilt * 0.26,
            slouch: slouch + self.slouch * 0.15,
            brows: self.brows,
            appearance_summary,
            persistent_marks: Vec::new(),
            site_shift: ((rng.next() % 17) as f32 - 8.) * 0.001,
            site_yaw: ((rng.next() % 17) as f32 - 8.) * 0.008,
            skin: rng.color(SKIN_TONES),
            hair_color: rng.color(HAIR_COLORS),
            wardrobe: { rng.next(); wardrobe }, // Former gown roll.
            head_scale: rng.scale(head, head, head, MIN_HEAD, MAX_HEAD),
            neck_len: (rng.vary(neck)+0.014).clamp(MIN_NECK, MAX_NECK),
            torso_scale: rng.scale(1., self.depth * depth, width * breadth, MIN_TORSO, MAX_TORSO),
            left_arm_scale: arms,
            right_arm_scale: arms,
            leg_scale: rng.scale(legs, self.hips.sqrt(), self.hips, MIN_LEG, MAX_LEG),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BodyRegion {
    Forearm,
    Shoulder,
    Torso,
}
pub(super) use BodyRegion as TreatmentZone;

struct SocketDef {
    zone: BodyRegion,
    along: f32,
    rise: f32,
}
const REGIONS: [SocketDef; 3] = [
    SocketDef { zone: BodyRegion::Forearm, along: 0.31, rise: 0. },
    SocketDef { zone: BodyRegion::Shoulder, along: -0.57, rise: 0.001 },
    SocketDef { zone: BodyRegion::Torso, along: 0.11, rise: 0. },
];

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

fn shoe_size(leg: Vec3, scale: f32) -> Vec3 {
    vec3(0.061 * scale, leg.y + 0.026 * scale, leg.z * 1.03)
}

impl Plan {
    fn new(a: &PatientAppearance) -> Self {
        let mut half = vec3(0.285, 0.111, 0.143) * a.torso_scale;
        // Width is shared by the sleeve, bolster and site. Leave space for
        // the cuff even on the narrowest thigh/shoulder combination.
        let arm_width = (0.039 * a.left_arm_scale.z).min(0.044 * a.leg_scale.z).min(half.z * 0.33);
        half.z = half.z.min(super::layout::PAD_HALF.y - 2. * arm_width - 0.007);
        let torso = Part { center: PATIENT_TABLE_OFFSET + Vec3::Y * half.y, half };
        let mut h = vec3(0.135, 0.121, 0.122) * a.head_scale;
        let crown = match a.wardrobe.head_accessory {
            HeadAccessory::Beanie => 2.78,
            HeadAccessory::WorkCap => 2.72,
            _ => 2.32,
        };
        h.x = h.x.min((super::layout::PAD_HALF.x + PATIENT_TABLE_OFFSET.x - half.x - a.neck_len) / crown);
        let head = Part { half: h, center: PATIENT_TABLE_OFFSET + vec3(-half.x - a.neck_len - h.x, h.y, 0.) };
        let arms = [(a.left_arm_scale, 1.), (a.right_arm_scale, -1.)].map(|(scale, side)| {
            let r = vec3(0.279 * scale.x, (0.046 * scale.y).min(0.052 * a.leg_scale.y), arm_width);
            // Support small arms on the side bolster, clear of the breathing cover.
            let surface = half.y * 2. - 0.012;
            Part {
                half: r,
                center: PATIENT_TABLE_OFFSET
                    + vec3(-half.x + r.x, (surface - r.y).max(r.y), side * (half.z + r.z - 0.012)),
            }
        });
        let legs = [-1., 1.].map(|side| {
            let mut r = vec3(0.392, 0.072, 0.061) * a.leg_scale;
            r.x = r.x.min((super::layout::PAD_HALF.x - PATIENT_TABLE_OFFSET.x - half.x - 0.106) * 0.5);
            Part {
                half: r,
                center: PATIENT_TABLE_OFFSET + vec3(half.x + r.x - 0.012, r.y, side * (r.z + 0.012)),
            }
        });
        Self { torso, head, arms, legs }
    }

    fn sockets(
        &self,
        torso: Entity,
        arms: [Entity; 2],
        legs: [Entity; 2],
        surface: Surface,
        appearance: &PatientAppearance,
    ) -> PatientSockets {
        let arm = self.arms[0];
        let socket = |zone, pivot, part: Part, fraction: f32, lift: f32| {
            // Put the opening on the crown of the faceted limb.
            let inset = (part.half.z - 0.032).clamp(0.,0.005);
            let local_offset =
                vec3(part.half.x * fraction + appearance.site_shift, part.half.y + lift, inset);
            let world_pos = surface.top + Quat::from_rotation_y(surface.yaw) * (part.center + local_offset);
            Socket {
                zone,
                pivot,
                local_offset,
                table_pos: part.center + local_offset,
                world_pos,
                yaw: appearance.site_yaw,
                half: part.half,
                frame: Quat::from_rotation_y(surface.yaw + appearance.site_yaw),
                radius: (part.half.z * 1.2).clamp(0.06, 0.105),
            }
        };
        use TreatmentZone::*;
        let face = |pivot, part: Part| Face { pivot, half: part.half, center: part.center };
        PatientSockets {
            sites: REGIONS.map(|d| {
                let (pivot, part) = match d.zone {
                    Torso => (torso, self.torso),
                    Forearm | Shoulder => (arms[0], arm),
                };
                socket(d.zone, pivot, part, d.along, d.rise)
            }),
            pear: appearance.pear,
            torso: face(torso, self.torso),
            arms: std::array::from_fn(|i| face(arms[i], self.arms[i])),
            legs: std::array::from_fn(|i| face(legs[i], self.legs[i])),
            shoe_half: shoe_size(self.legs[0].half,appearance.shoe),
            skin: appearance.skin,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Face {
    pub center: Vec3,
    pub pivot: Entity,
    pub half: Vec3,
}

#[derive(Clone, Debug)]
pub(super) struct Socket {
    pub zone: TreatmentZone,
    pub pivot: Entity,
    pub local_offset: Vec3,
    pub table_pos: Vec3,
    pub world_pos: Vec3,
    pub half:Vec3,
    pub frame:Quat,
    pub radius: f32,
    pub yaw: f32,
}

#[derive(Component, Clone, Debug)]
pub(super) struct PatientSockets {
    sites: [Socket; REGIONS.len()],
    pub pear:bool,
    pub torso: Face,
    pub arms: [Face;2],
    pub legs: [Face;2],
    pub shoe_half: Vec3,
    pub skin: u32,
}
impl PatientSockets {
    pub fn iter(&self) -> impl Iterator<Item=&Socket> { self.sites.iter() }
    pub fn get(&self, zone: TreatmentZone) -> &Socket {
        &self.sites[zone as usize]
    }
}

// One finite palette and primitive set for both rooms, including rerolls.
#[derive(Resource)]
pub(super) struct Kit {
    pub cube: Handle<Mesh>,
    pub forms: super::mannequin::Forms,
    round: Handle<Mesh>,
    dome: Handle<Mesh>,
    pupil: Handle<Mesh>,
    colors: std::collections::HashMap<u32, Handle<StandardMaterial>>,
}

impl Kit {
    pub fn new(
        cache: &mut super::style::MeshCache,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let colors = SKIN_TONES
            .iter()
            .chain(HAIR_COLORS)
            .chain(patients::PATIENTS.iter().flat_map(|p| [&p.appearance.primary_color,&p.appearance.accent_color]))
            .chain(&[0x17191c, 0xe7ecea, 0x354752])
            .map(|&rgb| {
                let base_color = if rgb == 0xe7ecea {
                    super::lighting::CLOTH
                } else {
                    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
                };
                (rgb, cache.matte(base_color, materials))
            })
            .collect();
        Self {
            cube: meshes.add(Cuboid::default()),
            dome: cache.get(super::style::MeshId::Drop,meshes),
            pupil: cache.get(super::style::MeshId::Hex,meshes),
            round: cache.get(super::style::MeshId::Bevel, meshes),
            forms: super::mannequin::Forms::new(cache, meshes),
            colors,
        }
    }

    pub fn gown(&self, a: &PatientAppearance) -> Handle<StandardMaterial> {
        self.colors[&a.wardrobe.primary_color].clone()
    }
    pub fn ink(&self) -> Handle<StandardMaterial> {
        self.colors[&0x17191c].clone()
    }
    pub fn linen(&self) -> Handle<StandardMaterial> {
        self.colors[&0xe7ecea].clone()
    }
}

// All pivots are rigid. Only leaf geometry receives a scale.
struct Model<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    forms: super::mannequin::Forms,
    cube: Handle<Mesh>,
    round: Handle<Mesh>,
    dome: Handle<Mesh>,
    pupil: Handle<Mesh>,
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    gown: Handle<StandardMaterial>,
    accent: Handle<StandardMaterial>,
    ink: Handle<StandardMaterial>,
    linen: Handle<StandardMaterial>,
}

impl<'a, 'w, 's> Model<'a, 'w, 's> {
    fn new(commands: &'a mut Commands<'w, 's>, kit: &Kit, a: &PatientAppearance) -> Self {
        Self {
            commands,
            forms: kit.forms.clone(),
            cube: kit.cube.clone(),
            round: kit.round.clone(),
            dome: kit.dome.clone(),
            pupil: kit.pupil.clone(),
            skin: kit.colors[&a.skin].clone(),
            hair: kit.colors[&a.hair_color].clone(),
            gown: kit.gown(a),
            accent: kit.colors[&a.wardrobe.accent_color].clone(),
            linen: kit.linen(),
            ink: kit.ink(),
        }
    }
    fn joint(&mut self, parent: Entity, p: Vec3, name: &'static str) -> Entity {
        self.commands
            .spawn((
                ChildOf(parent),
                Name::new(name),
                Transform::from_translation(p),
                Visibility::Inherited,
            ))
            .id()
    }
    fn form(
        &mut self,
        parent: Entity,
        mesh: Handle<Mesh>,
        p: Vec3,
        half: Vec3,
        material: Handle<StandardMaterial>,
    ) {
        self.commands.spawn((
            ChildOf(parent),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(p).with_scale(half),
        ));
    }
    fn piece(
        &mut self,
        parent: Entity,
        p: Vec3,
        size: Vec3,
        mat: Handle<StandardMaterial>,
        round: bool,
        roll: f32,
    ) {
        let mesh = if round { &self.round } else { &self.cube };
        let mut piece = self.commands.spawn((
            ChildOf(parent),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_translation(p).with_scale(size).with_rotation(Quat::from_rotation_y(roll)),
        ));
        // The enclosing body already casts the silhouette for trims, eyes and wristbands.
        if size.min_element() < 0.028 {
            piece.insert(bevy::light::NotShadowCaster);
        }
    }
    fn hair(&mut self, parent: Entity, h: Vec3, p: Vec3, size: Vec3, roll: f32) {
        self.piece(parent, h * p, h * size, self.hair.clone(), true, roll);
    }
}

fn bald(_: &mut Model, _: Entity, _: Vec3) {}
fn short(m: &mut Model, parent: Entity, h: Vec3) {
    m.form(
        parent,
        m.forms.hair.clone(),
        h * vec3(-0.80, 0.038, 0.),
        h * vec3(0.34, 0.989, 1.015),
        m.hair.clone(),
    );
}
fn side_part(m: &mut Model, parent: Entity, h: Vec3) {
    short(m, parent, h);
    m.hair(parent, h, vec3(-0.49, 0.993, -0.23), vec3(0.4, 0.19, 1.22), -0.10);
    m.hair(parent, h, vec3(-0.54, 0.968, 0.65), vec3(0.25, 0.16, 0.39), 0.05);
}
fn flat_top(m: &mut Model, parent: Entity, h: Vec3) {
    m.form(
        parent,
        m.forms.hair.clone(),
        h * vec3(-0.87, 0.09, 0.),
        h * vec3(0.38, 1.04, 1.015),
        m.hair.clone(),
    );
    m.hair(parent, h, vec3(-0.64, 1.055, 0.), vec3(0.40, 0.20, 1.63), 0.);
}
fn quiff(m: &mut Model, parent: Entity, h: Vec3) {
    short(m, parent, h);
    m.hair(parent, h, vec3(-0.60, 1.04, 0.), vec3(0.44, 0.34, 1.36), 0.11);
}

const BREATHS_MIN: f32 = 12.;
const BREATHS_MAX: f32 = 16.;
const CHEST_RISE: f32 = 0.007;
#[derive(Component)]
pub(super) struct Motion;

#[derive(Component)]
pub(super) struct Reaction {
    room: super::Room3d,
    rest: Vec3,
    weight: f32,
}

#[derive(Component)]
pub(super) struct Breath {
    elapsed: f32,
    room: super::Room3d,
}

// Positive X runs down the face. Keep the two shutters on the same clock in
// all poses. A negative time is the pause before the next closing stroke.
#[derive(Component)]
pub(super) struct BlinkController {
    room: super::Room3d,
    clock: Blink,
    idle: patients::IdleSpec,
    phase: f32,
    rest: Quat,
    half: Vec3,
    eyes: [[Entity; 3]; 2],
}

struct Blink {
    rng: Dice,
    time: f32,
    double: bool,
    glance: f32,
}

impl Blink {
    fn new(seed: u64) -> Self {
        let mut clock = Self { rng: Dice(seed ^ 0x31b54fa2), time: 0., double: false, glance: 0. };
        clock.pause();
        clock
    }
    fn pause(&mut self) {
        self.time = -2.2 - (self.rng.next() % 3301) as f32 * 0.001;
        self.double = self.rng.next() % 6 == 0;
    }
    fn step(&mut self, dt: f32) -> f32 {
        self.time += dt;
        if self.time >= 0.26 {
            if self.double {
                self.double = false;
                self.time = -0.116;
            } else {
                self.pause();
            }
        }
        let t = self.time;
        if (0.08..0.14).contains(&t) && t - dt < 0.08 {
            self.glance = ((self.rng.next() % 5) as f32 - 2.) * 0.023;
        }
        let u = (t / 0.08).min((0.26 - t) / 0.12).clamp(0., 1.);
        u * u * (3. - 2. * u)
    }
}

// Move only the face pivot. The surgical sockets, cover and reaction
// translation are independent. Sample on the same clock as the monitors.
fn head_rotation(head: &BlinkController, seconds: f32) -> Quat {
    let motion = head.idle;
    if motion.period_ms == 0 {return head.rest;}
    let wave = std::f32::consts::TAU * seconds * 1000. / motion.period_ms as f32 + head.phase;
    let (nod, tilt) = wave.sin_cos();
    let scale = if head.room == super::Room3d::ClinicHub { 0.001 } else { 0.00042 };
    head.rest * Quat::from_rotation_z(nod * scale * motion.nod_mrad as f32)
        * Quat::from_rotation_y(tilt * scale * motion.tilt_mrad as f32)
}

pub(super) fn blink(
    time: Res<Time>,
    rig: Res<super::Rig>,
    mut heads: Query<(Entity,&mut BlinkController)>,
    mut last: Local<Option<(super::Room3d,u32)>>,
    mut parts: Query<&mut Transform, With<Motion>>,
) {
    let sample = Some((rig.room,super::displays::tick(&time)));
    let refresh = *last != sample;
    *last = sample;
    for (entity,mut head) in &mut heads {
        if rig.room != head.room {
            continue;
        }
        if refresh && head.idle.period_ms != 0 && let Ok(mut pose) = parts.get_mut(entity) {
            let rotation = head_rotation(&head,time.elapsed_secs());
            if pose.rotation != rotation { pose.rotation = rotation; }
        }
        let closing = head.clock.step(time.delta_secs());
        let h = head.half;
        for (i, [upper, lower, pupil]) in head.eyes.iter().copied().enumerate() {
            let Ok([mut top, mut bottom, mut gaze]) = parts.get_many_mut([upper, lower, pupil]) else {
                continue;
            };
            let a = 0.047 + 0.221 * closing;
            let b = 0.036 + 0.046 * closing;
            for (p, width, x) in [(&mut top, a, -0.252 + a * 0.5), (&mut bottom, b, 0.092 - b * 0.5)] {
                if p.scale.x != width * h.x {
                    p.scale.x = width * h.x;
                    p.translation.x = x * h.x;
                }
            }
            let z = h.z * ([-0.36, 0.36][i] + head.clock.glance);
            if gaze.translation.z != z {
                gaze.translation.z = z;
            }
        }
    }
}

pub(super) fn breathing_rate(severity: i32) -> f32 {
    BREATHS_MIN + (BREATHS_MAX - BREATHS_MIN) * (severity.clamp(1, 5) - 1) as f32 / 4.
}

fn motion(seconds: f32, seed: u64, severity: i32) -> f32 {
    let mut dice = Dice(seed ^ 0x31b5_4fa2);
    let phase = (dice.next() % 1000) as f32 * 0.001;
    let rate = breathing_rate(severity);
    let angle = std::f32::consts::TAU * (seconds * rate / 60. + phase);
    CHEST_RISE * (0.5 - 0.5 * angle.cos())
}

// Only move visual children. Contact geometry and the camera anchor stay stationary.
pub(super) fn animate(
    time: Res<Time>,
    rig: Res<super::Rig>,
    work: Res<super::Workspace>,
    mut chests: Query<(&mut Breath, &mut Transform)>,
    mut parts: Query<(&Reaction, &mut Transform), Without<Breath>>,
    mut sample: Local<Option<(super::Room3d, u64, u32)>>,
) {
    if !matches!(rig.station, super::Station::Overview | super::Station::Patient)
        || rig.room == super::Room3d::Office
    {
        return;
    }
    let Some((mut clock, mut chest)) = chests.iter_mut().find(|(b, _)| b.room == rig.room) else { return };
    let impulse = work.bench(rig.room).reaction();
    for (part, mut pose) in &mut parts {
        if part.room != rig.room {
            continue;
        }
        let y = part.rest.y + part.weight * impulse;
        if pose.translation.y != y {
            pose.translation.y = y;
        }
    }
    let r = &work.case.record;
    clock.elapsed += time.delta_secs();
    let rise = motion(clock.elapsed, r.seed, r.chart.severity);
    // Coalesce sub-pixel breathing with live waveform frames. Blinks have their own short envelope.
    let key = (rig.room, r.seed, super::displays::tick(&time));
    if *sample != Some(key) || impulse != 0. {
        *sample = Some(key);
        let y = (rise * 1000.).round() * 0.001 + impulse * 0.45;
        if chest.translation.y != y {
            chest.translation.y = y;
        }
    }
}

fn face(m: &mut Model, parent: Entity, h: Vec3, a: &PatientAppearance, room: super::Room3d) {
    m.form(parent, m.forms.head.clone(), Vec3::ZERO, h, m.skin.clone());
    m.form(
        parent,
        m.forms.nose.clone(),
        h * vec3(0.159, 1.012, 0.),
        h * vec3(0.186, 0.205, 0.123),
        m.skin.clone(),
    );
    m.piece(
        parent,
        h * vec3(0.465, 1.029, 0.),
        h * vec3(0.061, 0.10, 0.413),
        m.ink.clone(),
        true,
        a.brows * 0.33,
    );
    let eyes = [-1., 1.].map(|side| {
        m.piece(
            parent,
            h * vec3(0.08, 0.02, side * 0.966),
            h * vec3(0.45, 0.36, 0.30),
            m.skin.clone(),
            true,
            0.,
        );
        m.piece(
            parent,
            h * vec3(-0.345, 1.065, side * 0.36),
            h * vec3(0.088, 0.118, 0.46),
            m.ink.clone(),
            true,
            a.brows * side,
        );
        let z = side * 0.36;
        // Dark octagonal frame, cream dome, pupil cap and two bevelled shutters.
        m.form(
            parent,
            m.forms.joint.clone(),
            h * vec3(-0.08, 0.991, z),
            h * vec3(0.179, 0.066, 0.213),
            m.ink.clone(),
        );
        m.form(
            parent,
            m.dome.clone(),
            h * vec3(-0.08, 1.022, z),
            h * vec3(0.18, 0.121, 0.222),
            m.linen.clone(),
        );
        let mut add = |mesh: Handle<Mesh>, mat: Handle<StandardMaterial>, p: Vec3, size: Vec3| {
            m.commands
                .spawn((
                    ChildOf(parent),
                    Motion,
                    bevy::light::NotShadowCaster,
                    Mesh3d(mesh),
                    MeshMaterial3d(mat),
                    Transform::from_translation(h * p).with_scale(h * size),
                ))
                .id()
        };
        [
            add(m.round.clone(), m.skin.clone(), vec3(-0.228, 1.168, z), vec3(0.047, 0.076, 0.396)),
            add(m.round.clone(), m.skin.clone(), vec3(0.074, 1.166, z), vec3(0.036, 0.076, 0.396)),
            add(m.pupil.clone(), m.ink.clone(), vec3(-0.077, 1.126, z), vec3(0.142, 0.06, 0.151)),
        ]
    });
    m.commands.entity(parent).insert((Motion, BlinkController {
        room, clock: Blink::new(a.seed), half: h, eyes, idle: a.wardrobe.idle,
        rest: Quat::from_rotation_y(a.tilt), phase: (a.seed & 255) as f32 * 0.0245,
    }));
    let signature = a.wardrobe.head_accessory;
    // Local -X is the crown and +Y points out of the face in both rigs.
    // Replace the hair mass under a hat. Glasses keep both shutters clear.
    if !matches!(signature, HeadAccessory::WorkCap | HeadAccessory::Beanie) {
        let hair = m.joint(parent, Vec3::ZERO, "HairSlot");
        if signature == HeadAccessory::HeadBandage { short(m,hair,h); }
        else { (HAIR_STYLES[a.hair].2)(m, hair, h); }
    }
    let slot = m.joint(parent, Vec3::ZERO, "AccessorySlot");
    let primary = m.gown.clone();
    let trim = m.accent.clone();
    match signature {
        HeadAccessory::WorkCap => {
            m.commands.entity(slot).insert(Transform::from_rotation(Quat::from_rotation_y(-0.115)));
            m.form(slot, m.forms.hair.clone(), h * vec3(-0.997,0.07,0.), h * vec3(0.52,1.05,1.11), primary);
            m.form(slot, m.forms.cuff.clone(), h * vec3(-0.59,0.04,0.), h * vec3(0.109,1.074,1.13), trim.clone());
            m.piece(slot, h * vec3(-0.565,1.32,0.),h * vec3(0.14,1.06,1.83),trim,true,0.);
        }
        HeadAccessory::Beanie => {
            m.form(slot, m.forms.joint.clone(), h * vec3(-1.08,0.08,-0.08),h * vec3(0.56,1.062,1.11),primary);
            m.form(slot, m.forms.cuff.clone(), h * vec3(-0.65,0.05,0.),h * vec3(0.205,1.094,1.15),trim);
            m.piece(slot,h * vec3(-0.657,1.107,0.32), h * vec3(0.228,0.046,0.215),m.ink.clone(),true,0.);
        }
        HeadAccessory::HeadBandage => {
            m.form(slot,m.forms.cuff.clone(),h * vec3(-0.69,0.032,0.),h * vec3(0.237,1.088,1.105),m.linen.clone());
            m.piece(slot,h * vec3(-0.711,1.12,-0.36),h * vec3(0.435,0.148,0.84),m.linen.clone(),true,-0.22);
            m.piece(slot,h * vec3(-0.71,1.20,-0.36),h * vec3(0.17,0.045,0.475),trim,true,-0.22);
            m.piece(slot,h * vec3(-0.58,0.24,-1.03),h * vec3(0.45,0.52,0.32),m.linen.clone(),true,0.31);
        }
        HeadAccessory::ThickGlasses => {
            for side in [-1.,1.] {
                let z = side*0.405;
                for edge in [-1.,1.] {
                    m.piece(slot,h * vec3(-0.08+edge*0.259,1.233,z), h * vec3(0.118,0.129,0.808),m.ink.clone(),false,0.);
                    m.piece(slot,h * vec3(-0.08,1.233,z+edge*0.344), h * vec3(0.52,0.13,0.117),m.ink.clone(),false,0.);
                }
                // A short end piece and temple connect the frames to the ears.
                m.piece(slot,h * vec3(-0.18,1.217,side*0.841),h * vec3(0.10,0.096,0.423),m.ink.clone(),true,0.);
                m.piece(slot,h * vec3(-0.18,0.69,side*1.014),h * vec3(0.095,1.14,0.093),trim.clone(),true,0.);
            }
            m.piece(slot,h * vec3(-0.12,1.222,0.),h * vec3(0.112,0.124,0.21),m.ink.clone(),true,0.);
        }
        HeadAccessory::HighCollar | HeadAccessory::None => {}
    }
}

// Fit to the neck inside the shoulder line. The hub's larger sculpt uses
// the same collar pattern. Never parent clothes to a moving treatment pivot.
fn fit_collar(m:&mut Model, parent:Entity, a:&PatientAppearance, neck:Vec3, size:Vec3) {
    if a.wardrobe.head_accessory != HeadAccessory::HighCollar { return; }
    m.form(parent,m.forms.cuff.clone(),neck,size,m.gown.clone());
    for side in [-1.,1.] {
        m.piece(parent,neck+size*vec3(0.165,0.97,0.55*side),
            size*vec3(2.45,0.42,0.83),m.gown.clone(),false,side*0.35);
    }
    m.piece(parent,neck+size*vec3(0.65,1.024,0.),size*vec3(0.95,0.36,0.66),m.accent.clone(),true,0.);
}

// The waiting chair has the same body profile as the table. Bend at the hip
// and knee, then solve the shin between the seat and the top of the shoe.
pub const BENCH_TOP: f32 = 0.54;
struct SeatedPose {
    hip: Vec3,
    knee: Vec3,
    sole: Vec3,
    thigh: f32,
    shoe: Vec3,
}
impl SeatedPose {
    fn new(a: &PatientAppearance) -> Self {
        let thigh = 0.111 * a.hips;
        let hip = vec3(0., BENCH_TOP + thigh, -0.05);
        let knee = hip + Vec3::Z * (0.49 + 0.091 * (a.leg_scale.x - 1.));
        let shoe = vec3(0.214 * a.shoe, 0.091 * a.shoe, 0.119 * a.hips);
        Self { hip, knee, sole: vec3(0., shoe.y, knee.z + shoe.x * 0.39), thigh, shoe }
    }
}
#[path = "patient_waiting.rs"]
mod waiting;
pub(super) use waiting::animate_waiting;

pub fn seated(
    commands: &mut Commands,
    parent: Entity,
    kit: &Kit,
    a: &PatientAppearance,
    seat: usize,
) -> Entity {
    use waiting::Part;
    let pose = SeatedPose::new(a);
    let mut m = Model::new(commands, kit, a);
    let vertical = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2)
        * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let front = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
    let chest = vec3(0.375 * a.torso_scale.x, 0.183 * a.torso_scale.y, 0.257 * a.torso_scale.z);
    let tilt = Quat::from_rotation_x(-a.slouch);
    let root = waiting::joint(
        m.commands, parent, seat, Part::Shoulders,
        Transform::from_translation(pose.hip).with_rotation(tilt * vertical),
    );
    let shirt = m
        .commands
        .spawn((
            ChildOf(root),
            Mesh3d(kit.forms.chest(a.pear)),
            MeshMaterial3d(m.gown.clone()),
            Transform::from_translation(Vec3::NEG_X * (chest.x - 0.058)).with_scale(chest),
        ))
        .id();
    let size = a.head_scale * vec3(0.255, 0.197, 0.208);
    let neck = 0.10 + a.neck_len * 1.1;
    let collar = -2. * chest.x + 0.058;
    m.form(root, kit.forms.joint.clone(), Vec3::X * collar, vec3(neck, 0.087, 0.09), m.skin.clone());
    fit_collar(&mut m, root, a, vec3(collar - 0.24*neck,0.,0.),vec3(neck*0.42,0.128,0.149));
    let glance = waiting::joint(
        m.commands, root, seat, Part::Glance,
        Transform::from_xyz(collar - size.x - neck * 0.50, 0., 0.),
    );
    let head = m.commands.spawn((
        ChildOf(glance),
        Visibility::Inherited,
        Transform::from_rotation(Quat::from_rotation_y(a.tilt)),
    )).id();
    face(&mut m, head, size, a, super::Room3d::ClinicHub);
    let leg_mat = kit.colors[&0x354752].clone();
    for side in [-1., 1.] {
        let arm = (0.073 * a.left_arm_scale.y).min(pose.thigh*0.78);
        let width = (chest.z + arm * 0.67).min(0.399 - arm * 0.37);
        m.form(
            root,
            kit.forms.sleeve.clone(),
            vec3(collar + 0.30, 0., side * width),
            vec3(0.267, arm, arm),
            m.gown.clone(),
        );
        m.form(root,kit.forms.cuff.clone(),vec3(collar+0.52,0.,side*width),
            vec3(0.029,arm*1.042,arm*1.042),m.accent.clone());
        let x = Vec3::X * (side * width);
        let wrist = waiting::joint(
            m.commands, root, seat, Part::Wrist(side),
            Transform::from_translation(vertical.inverse() * vec3(x.x, 0.163, 0.))
                .with_rotation((tilt * vertical).inverse()),
        );
        if side < 0. && a.wardrobe.wristwatch {
            let at = Vec3::Z * 0.238;
            m.commands.spawn((
                ChildOf(wrist),
                Mesh3d(kit.forms.cuff.clone()),
                MeshMaterial3d(m.ink.clone()),
                Transform::from_translation(at)
                    .with_rotation(front)
                    .with_scale(vec3(0.026, arm * 0.94, arm * 0.96)),
                bevy::light::NotShadowCaster,
            ));
            m.piece(wrist, at + Vec3::Y * (arm * 0.94), vec3(0.058, 0.016, 0.052),
                m.linen.clone(), false, 0.);
        }
        let leg = waiting::joint(
            m.commands, parent, seat, Part::Leg(side),
            Transform::from_translation(pose.hip + Vec3::X * (side * 0.145 * a.hips)),
        );
        let mut limb = |parent, mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, at, scale, rot| {
            m.commands.spawn((
                ChildOf(parent),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(at).with_scale(scale).with_rotation(rot),
            ));
        };
        limb(
            wrist,
            &kit.forms.arm,
            &m.skin,
            Vec3::Z * 0.131,
            vec3(0.166, arm * 0.83, arm * 0.84),
            front,
        );
        limb(
            wrist,
            &kit.forms.hand,
            &m.skin,
            Vec3::Z * 0.33,
            vec3(0.093, arm * 0.67, arm * 0.79)*a.hand.min(1.19),
            front,
        );
        limb(
            wrist,
            &kit.forms.hand,
            &m.skin,
            vec3(-side * arm * 0.78, arm * 0.36, 0.331),
            vec3(0.052 * a.hand, 0.023, 0.024),
            front,
        );
        limb(
            leg,
            &kit.forms.joint,
            &leg_mat,
            (pose.knee - pose.hip) * 0.5,
            vec3((pose.knee.z - pose.hip.z) * 0.5 + 0.089, pose.thigh, pose.thigh),
            front,
        );
        let heel = pose.sole.y;
        let length = pose.knee.y - heel;
        limb(
            leg,
            &kit.forms.joint,
            &leg_mat,
            pose.knee - pose.hip - Vec3::Y * (0.5 * length),
            vec3(0.5 * length, 0.094, pose.thigh * 0.87),
            vertical,
        );
        limb(leg, &kit.forms.shoe, &m.ink, pose.sole - pose.hip, pose.shoe, front);
    }
    shirt
}

#[derive(Component)]
pub(super) struct PatientRoot(pub super::Room3d);

pub(super) fn spawn_patient_rig(
    commands: &mut Commands,
    parent: Entity,
    kit: &Kit,
    surface: Surface,
    a: &PatientAppearance,
    bench: &mut super::physics::Bench,
    room: super::Room3d,
) -> PatientSockets {
    let plan = Plan::new(a);
    let root = commands
        .spawn((
            PatientRoot(room),
            ChildOf(parent),
            Visibility::Inherited,
            Transform::from_translation(surface.top).with_rotation(Quat::from_rotation_y(surface.yaw)),
        ))
        .id();
    let mut m = Model::new(commands, kit, a);
    let t = plan.torso;
    let torso = m.joint(root, t.center, "TorsoPivot");
    let chest = m.joint(torso, Vec3::ZERO, "BreathPivot");
    m.commands.entity(chest).insert((Motion, Breath { elapsed: 0., room }));
    // The Exam shirt folds over the patient's matching abdominal site. The OP
    // gown and rigid treatment sockets remain independent of that visual layer.
    let base = if room == super::Room3d::Exam { m.skin.clone() } else { m.gown.clone() };
    m.form(chest, kit.forms.chest(a.pear), Vec3::ZERO, t.half, base);
    let neck = vec3(-t.half.x - a.neck_len * 0.5, plan.head.half.y.min(t.half.y) - t.half.y, 0.);
    m.form(
        torso,
        kit.forms.joint.clone(),
        neck,
        vec3(a.neck_len * 0.5 + 0.048, 0.044, 0.046),
        m.skin.clone(),
    );
    fit_collar(&mut m,torso,a,neck,vec3(a.neck_len*0.5+0.009,0.065,0.078));
    let head = m.joint(torso, plan.head.center - t.center, "HeadPivot");
    m.commands
        .entity(head)
        .insert(Reaction { room, rest: plan.head.center - t.center, weight: 1. });
    m.commands.entity(head).insert(
        Transform::from_translation(plan.head.center - t.center).with_rotation(Quat::from_rotation_y(a.tilt)),
    );
    face(&mut m, head, plan.head.half, a, room);
    let arms = [(plan.arms[0], "LeftArmPivot"), (plan.arms[1], "RightArmPivot")].map(|(arm, name)| {
        let h = arm.half;
        let pivot = m.joint(torso, arm.center - t.center, name);
        // Keep the working socket rigid. Only the free arm receives the impulse.
        if arm.center.z < 0. {
            m.commands
                .entity(pivot)
                .insert((Motion, Reaction { room, rest: arm.center - t.center, weight: 0.64 }));
        }
        let rise = arm.center.y - h.y;
        if rise > 0.001 {
            m.form(
                pivot,
                kit.forms.joint.clone(),
                vec3(0., -h.y - rise * 0.5, 0.),
                vec3(h.x, rise * 0.5 + 0.001, h.z),
                m.ink.clone(),
            );
        }
        m.form(pivot, kit.forms.arm.clone(), Vec3::ZERO, h, m.skin.clone());
        {
            m.form(
                pivot,
                kit.forms.sleeve.clone(),
                vec3(-h.x * 0.63, 0., 0.),
                vec3(h.x * 0.405, h.y + 0.002, h.z + 0.003),
                m.gown.clone(),
            );
        }
        m.form(
            pivot,
            kit.forms.cuff.clone(),
            h * vec3(0.83, -0.16, 0.),
            vec3(0.012, h.y * 0.88, h.z * 0.91),
            m.accent.clone(),
        );
        m.form(
            pivot,
            kit.forms.hand.clone(),
            h * vec3(1.114, -0.214, 0.),
            vec3(0.056, h.y * 0.552, h.z * 0.81) * a.hand.min(1.22),
            m.skin.clone(),
        );
        let side = arm.center.z.signum();
        m.piece(
            pivot,
            h * vec3(1.089, -0.15, -side * 0.73 * a.hand.min(1.22)),
            vec3(0.042, h.y * 0.51, h.z * 0.51) * a.hand.min(1.22),
            m.skin.clone(),
            true,
            -side * 0.28,
        );
        pivot
    });
    let legs = [(plan.legs[0], "LeftLegPivot"), (plan.legs[1], "RightLegPivot")].map(|(leg, name)| {
        let mut origin = torso;
        let mut center = leg.center - t.center;
        if room == super::Room3d::Exam && name == "RightLegPivot" {
            let hip = center - Vec3::X * leg.half.x;
            origin = m.joint(torso, hip, "ReflexPivot");
            m.commands.entity(origin).insert(super::exam::Leg);
            center -= hip;
        }
        let pivot = m.joint(origin, center, name);
        m.form(pivot, kit.forms.leg.clone(), Vec3::ZERO, leg.half, m.gown.clone());
        {
            let size = shoe_size(leg.half,a.shoe);
            let shoe = vec3(leg.half.x, size.y - leg.half.y, 0.);
            m.form(
                pivot,
                kit.forms.cuff.clone(),
                vec3(leg.half.x * 0.80, -0.29 * leg.half.y, 0.),
                vec3(0.02, leg.half.y * 0.72, leg.half.z * 0.78),
                m.linen.clone(),
            );
            m.form(pivot, kit.forms.shoe.clone(), shoe, size, m.ink.clone());
            m.piece(
                pivot,
                shoe + Vec3::X * size.x,
                vec3(0.021, size.y * 1.82, size.z * 1.91),
                m.linen.clone(),
                true,
                0.,
            );
        }
        pivot
    });
    bench.support_patient(
        surface,
        [t, plan.head, plan.arms[0], plan.arms[1], plan.legs[0], plan.legs[1]]
            .map(|part| (part.center, part.half)),
    );
    let sockets = plan.sockets(chest, arms, legs, surface, a);
    m.commands.entity(root).insert(sockets.clone());
    sockets
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn breath_and_blink_stay_bounded() {
        for seed in 0..64 {
            let mut eye = Blink::new(seed);
            let mut same = Blink::new(seed);
            assert!((-5.501..=-2.2).contains(&eye.time));
            for step in 0..1800 {
                let t = step as f32 * 0.01;
                assert!((0.0..=CHEST_RISE).contains(&motion(t, seed, 1 + (seed % 5) as i32)));
                let blink = eye.step(0.01);
                assert_eq!(blink, same.step(0.01));
                assert!((0.0..=1.).contains(&blink) && eye.glance.is_finite());
            }
            eye.time = 0.;
            for (dt, expected) in [(0., 0.), (0.04, 0.5), (0.04, 1.), (0.06, 1.), (0.06, 0.5), (0.061, 0.)] {
                assert!((eye.step(dt) - expected).abs() < 0.001);
            }
        }
    }

    #[test]
    fn custom_build_has_mirrored_sockets_and_grounded_seated_pose() {
        for body in BODIES
            .iter()
            .chain([BodyArchetype { name: "TEST", arm: 1.55, shoulders: 1.3, shoes: 1.3, ..BASE }].iter())
        {
            let a = body.resolve(Dice(31),patients::seeded(31).appearance);
            let chair = SeatedPose::new(&a);
            assert!((chair.hip.y - chair.thigh - BENCH_TOP).abs() < 0.00001);
            assert_eq!(chair.sole.y - chair.shoe.y, 0.);
            let plan = Plan::new(&a);
            assert_eq!(plan.arms[0].half, plan.arms[1].half);
            assert!(plan.arms[0].center.z + plan.arms[0].half.z <= super::super::layout::PAD_HALF.y);
        }
    }

    #[test]
    fn scheduled_wardrobes_share_matte_materials_and_leave_all_sites_clear() {
        use HeadAccessory::*;
        use Posture::*;
        let mut world=World::new();
        let root=world.spawn_empty().id();
        let mut materials=Assets::default();
        let kit=Kit::new(&mut Default::default(),&mut Assets::default(),&mut materials);
        let table=super::super::scene::TablePlacement::default().surface();
        let mut bench=super::super::physics::Bench::new(table);
        let looks=[(BroadSlump,WorkCap),(RigidUpright,HighCollar),(HeavySlouch,Beanie),
            (RigidUpright,ThickGlasses),(NervousLean,HeadBandage),(HeavySlouch,ThickGlasses)];
        assert_eq!(looks.len(),patients::PATIENTS.len());
        for (profile,expected) in patients::PATIENTS.iter().zip(looks) {
            let spec=profile.appearance;
            assert_eq!((spec.posture,spec.head_accessory),expected);
            assert_ne!(spec.primary_color,spec.accent_color);
            for rgb in [spec.primary_color,spec.accent_color] {
                let mat=materials.get(&kit.colors[&rgb]).unwrap();
                assert!((0.78..=0.96).contains(&mat.perceptual_roughness));
                assert_eq!(mat.metallic,0.);
                assert!(rgb.to_be_bytes()[1..].iter().all(|c| (32..=208).contains(c)));
            }
            for seed in 0..128 {
                let a=appearance_for(seed,spec);
                let body=Plan::new(&a);
                let sockets=body.sockets(Entity::PLACEHOLDER,[Entity::PLACEHOLDER;2],[Entity::PLACEHOLDER;2],table,&a);
                use super::super::garment::{EXPOSED, panel_pose};
                let lift = EXPOSED * EXPOSED * (3. - 2. * EXPOSED);
                let half = sockets.torso.half;
                let top = panel_pose(half, lift);
                let hem = top.translation.x + (half.x + 0.002) * top.scale.x;
                assert!(hem + 0.02 < sockets.get(TreatmentZone::Torso).local_offset.x);
                for site in sockets.sites {
                    let head_end=body.head.center.x + body.head.half.x + body.head.half.z*a.tilt.sin().abs();
                    let neck_end=body.torso.center.x-body.torso.half.x+0.03;
                    assert!(head_end.max(neck_end)<site.table_pos.x-0.05,"{} {seed}",profile.id);
                }
            }
            let a=appearance_for(38,spec);
            let shirt=seated(&mut world.commands(),root,&kit,&a,0);
            for room in [super::super::Room3d::Exam,super::super::Room3d::Op] {
                let sockets=spawn_patient_rig(&mut world.commands(),root,&kit,table,&a,&mut bench,room);
                world.flush();
                let chest = sockets.torso.pivot;
                assert!(world.get::<Breath>(chest).is_some());
                let surface = world.get::<Children>(chest).unwrap()[0];
                let expected = if room == super::super::Room3d::Exam {
                    kit.colors[&sockets.skin].clone()
                } else {
                    kit.gown(&a)
                };
                assert_eq!(world.get::<MeshMaterial3d<StandardMaterial>>(surface).unwrap().0, expected);
            }
            world.flush();
            assert_eq!(world.get::<MeshMaterial3d<StandardMaterial>>(shirt).unwrap().0,kit.gown(&a));
            for line in [profile.dialogue.report_reaction_clean,profile.dialogue.report_reaction_shortcut,
                profile.dialogue.report_reaction_complication] {
                assert!(line.len()<=54 && line.bytes().all(|c|c.is_ascii_uppercase() || b" .,?'!".contains(&c)));
            }
        }
        assert_eq!(world.query::<&BlinkController>().iter(&world).count(),patients::PATIENTS.len()*3);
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
        assert_eq!(quirks.len(), BODIES.len());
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
        let kit = Kit::new(&mut Default::default(),&mut Assets::default(), &mut Assets::default());
        let mut bench = super::super::physics::Bench::new(table);
        for index in 0..BODIES.len() {
            let seed = (0..4096).find(|&s| Dice(s).weighted(BODIES, |row| row.weight) == index).unwrap();
            let a = generate_appearance(seed);
            let plan = Plan::new(&a);
            for room in [super::super::Room3d::Exam, super::super::Room3d::Op] {
                let sockets = spawn_patient_rig(&mut world.commands(), parent, &kit, table, &a, &mut bench, room);
                world.flush();
                for (i, face) in sockets.arms.iter().enumerate() {
                    let part = plan.arms[i];
                    assert!(face.half.is_finite() && face.half.min_element()>0.);
                    assert!(part.center.z.abs()-face.half.z < plan.torso.half.z);
                    assert!(part.center.z.abs()+face.half.z <= table.half.y);
                    assert_eq!(plan.arms[0].half,plan.arms[1].half);
                    assert_eq!(plan.arms[0].center.z,-plan.arms[1].center.z);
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
            for arm in plan.arms {
                assert!(arm.half.z < plan.torso.half.z * 0.36);
                assert!(arm.half.z + 0.006 < plan.legs[0].half.z);
                assert!(arm.half.y < plan.legs[0].half.y);
            }
            assert!(plan.legs[0].center.z.abs() > plan.legs[0].half.z);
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
    fn drape_overhangs_both_sides_and_foot_for_every_socket() {
        let table = super::super::scene::TablePlacement::default().surface();
        for seed in 0..48 {
            let a = generate_appearance(seed);
            let p = Plan::new(&a);
            let sockets =
                p.sockets(Entity::PLACEHOLDER, [Entity::PLACEHOLDER; 2], [Entity::PLACEHOLDER; 2], table, &a);
            for site in sockets.iter() {
                let sheet = super::super::geometry::surgical_drape(&sockets, site);
                let verts = sheet.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
                let mut skirt = [false; 3];
                let mut hem = [f32::INFINITY, f32::NEG_INFINITY];
                let mut pins = [false; 2];
                for v in verts {
                    let q = site.table_pos
                        + Vec3::Y * super::super::fx::FIELD_HEIGHT
                        + Quat::from_rotation_y(site.yaw) * Vec3::from(*v);
                    assert!(q.is_finite());
                    if v[0].abs() < 0.00001 && (v[2].abs() - 0.038).abs() < 0.00001 {
                        assert!((v[1] + 0.009).abs() < 0.0001);
                        pins[usize::from(v[2] > 0.)] = true;
                    }
                    if q.y < -0.14 {
                        hem[0] = hem[0].min(q.y);
                        hem[1] = hem[1].max(q.y);
                        skirt[0] |= q.z < -table.half.y;
                        skirt[1] |= q.z > table.half.y;
                        skirt[2] |= q.x > table.half.x;
                    }
                }
                assert_eq!(skirt, [true; 3]);
                assert_eq!(pins, [true; 2]);
                assert!(hem[1] - hem[0] > 0.01, "hem lost its folds");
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
