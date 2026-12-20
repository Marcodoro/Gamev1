//! Loose contents of a room. Rapier uses +Y down, at 32 pixels per metre.
//! Shelves support resting objects. A held item is lifted in front of the shelf,
//! and still hits the walls. In the OP it also clears the neighbouring tools.
use crate::table::{DT, Hand};
use bevy::math::{Vec2, vec2};
use bevy_rapier3d::rapier::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Study,
    Lobby,
    Op,
    Storage,
    Station,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Phone,
    Mug,
    Plant,
    Lamp,
    File,
    Kit,
    Badge,
    Globe,
    PenCup,
    Clock,
    Terminal,
    Keyboard,
    Case,
    Scanner,
    Forceps,
    Splint,
    Press,
    Dressing,
    Flask,
    Tank,
    Monitor,
    Tube,
    Syringe,
    Xray,
    Ice,
    Ball,
    Radio,
    Books,
}
use Kind::*;

#[derive(Clone, Copy)]
pub enum Material {
    Glass,
    Metal,
    Wood,
    Plastic,
    Paper,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Syringe => "Spritze",
            Xray => "Röntgen",
            Ice => "Kühlpack",
            Ball => "Ball",
            Radio => "Radio",
            Books => "Fachbücher",
            Phone => "Handy",
            Mug => "Tasse",
            Plant => "Topfpflanze",
            Lamp => "Tischlampe",
            File => "Patientenakte",
            Kit => "Werkzeugkoffer",
            Badge => "Dienstausweis",
            Globe => "Globus",
            PenCup => "Stiftebecher",
            Clock => "Wecker",
            Terminal => "Rechner",
            Keyboard => "Tastatur",
            Case => "Koffer",
            Scanner => "Sonde",
            Forceps => "Pinzette",
            Splint => "Schiene",
            Press => "Presse",
            Dressing => "Pflasterbox",
            Flask => "Glasflasche",
            Tank => "Gasflasche",
            Monitor => "EKG",
            Tube => "Probenröhrchen",
        }
    }
    pub fn action(self) -> &'static str {
        match self {
            Syringe | Ice => "Behandeln",
            Xray => "Untersuchen",
            Radio => "Jingle",
            Books => "Üben",
            Phone => "Anruf",
            Kit => "Lager",
            Badge => "Personal",
            File => "Fall aufnehmen",
            Terminal | Keyboard => "Verwaltung",
            Scanner => "Untersuchen",
            Monitor => "Diagnose",
            Lamp => "Licht",
            Clock => "Klingeln",
            _ => "Anheben",
        }
    }
    pub fn material(self) -> Material {
        match self {
            Mug | Flask | Tube | Plant => Material::Glass,
            Kit | Press | Tank | Forceps | Lamp | Xray => Material::Metal,
            Case | Globe | PenCup => Material::Wood,
            File | Dressing | Books => Material::Paper,
            _ => Material::Plastic,
        }
    }
    pub fn half(self) -> Vec2 {
        let (x, y) = match self {
            Syringe => (26, 7),
            Xray => (22, 17),
            Ice => (18, 12),
            Ball => (14, 14),
            Radio => (21, 14),
            Books => (19, 13),
            Phone => (13, 22),
            Mug => (14, 14),
            Plant => (21, 26),
            Lamp => (22, 33),
            File => (28, 19),
            Kit => (27, 17),
            Badge => (18, 14),
            Globe => (20, 24),
            PenCup => (12, 19),
            Clock => (16, 17),
            Terminal => (34, 28),
            Keyboard => (26, 7),
            Case => (18, 20),
            Scanner => (17, 17),
            Forceps => (29, 8),
            Splint => (32, 8),
            Press => (16, 17),
            Dressing => (20, 13),
            Flask => (11, 18),
            Tank => (16, 39),
            Monitor => (32, 25),
            Tube => (7, 20),
        };
        vec2(x as f32, y as f32)
    }
    pub fn mass(self) -> f32 {
        match self {
            Terminal | Monitor | Tank => 2.4,
            Lamp | Kit | Case | Plant | Globe => 1.35,
            Press | Clock | PenCup | Splint => 0.82,
            File | Dressing | Badge | Tube | Ball | Syringe => 0.26,
            _ => 0.52,
        }
    }
    pub fn units(self) -> i32 {
        match self {
            Dressing => 1,
            Ice => 2,
            Press => 3,
            Case => 4,
            Kit => 5,
            _ => 0,
        }
    }
    fn mass_in(self, room: Room) -> f32 {
        if room == Room::Station && self.units() > 0 {
            self.units() as f32 * 0.4
        } else {
            self.mass()
        }
    }
    // Grip, bounce and air drag are separate. A heavy instrument keeps its
    // momentum in flight but still brakes on the felt and wooden worktops.
fn handling(self, station: bool) -> (f32, f32, f32, f32) {
        if self == Ball && !station {
            return (0.81, 0.89, 0.31, 1.25);
        }
        if self == Ice {
            return (0.72, 0.04, 0.65, 2.6);
        }
        match self.material() {
            Material::Glass => (1.45, 0.05, 0.65, 3.2),
            Material::Metal => (1.50, 0.03, 0.55, 2.9),
            Material::Wood => (1.70, 0.04, 0.75, 3.4),
            Material::Plastic => (1.60, 0.04, 0.80, 3.6),
            Material::Paper => (1.85, 0.01, 1.35, 5.0),
        }
    }
    fn limit(self) -> f32 {
        match self.material() {
            Material::Glass => 305.,
            Material::Plastic => 413.,
            Material::Metal => 545.,
            Material::Wood => 446.,
            Material::Paper => 535.,
        }
    }
    pub fn sound(self, hard: bool) -> u16 {
        let start = if hard { 1100 } else { 1000 };
        start + self.material() as u16
    }
}

// X left, X right, height of the bearing surface.
pub fn surfaces(room: Room) -> &'static [(i32, i32, i32)] {
    match room {
        Room::Storage => &[(26, 310, 143), (26, 310, 242), (355, 555, 277)],
        Room::Station => &[(0, 640, 238)],
        Room::Study => &[
            (38, 603, 250),
            (27, 190, 115),
            (468, 608, 118),
            (100, 181, 183),
            (542, 615, 173),
            (453, 534, 228),
        ],
        Room::Lobby => &[(150, 441, 255), (451, 608, 209)],
        Room::Op => &[
            (15, 190, 253),
            (440, 634, 251),
            (202, 437, 221),
            (424, 636, 121),
            (421, 636, 189),
        ],
    }
}
const STUDY: &[(Kind, i32, i32)] = &[
    (Plant, 58, 115),
    (Globe, 122, 115),
    (Clock, 169, 115),
    (Kit, 516, 118),
    (Badge, 575, 118),
    (Radio, 578, 173),
    (Lamp, 70, 250),
    (PenCup, 141, 183),
    (Mug, 208, 250),
    (File, 292, 250),
    (Phone, 382, 250),
    (Terminal, 493, 228),
    (Keyboard, 570, 250),
];
const OP: &[(Kind, i32, i32)] = &[
    (Syringe, 455, 189),
    (Xray, 528, 189),
    (Ice, 602, 189),
    (Tank, 41, 253),
    (Scanner, 99, 253),
    (Flask, 153, 253),
    (Dressing, 466, 251),
    (Forceps, 535, 251),
    (Press, 606, 251),
    (Monitor, 463, 121),
    (Tube, 531, 121),
    (Splint, 595, 121),
];
const LOBBY: &[(Kind, i32, i32)] = &[
    (Terminal, 198, 255),
    (Keyboard, 263, 255),
    (File, 324, 255),
    (Mug, 375, 255),
    (Lamp, 417, 255),
    (Ball, 106, 348),
    (Books, 531, 209),
    (Case, 478, 209),
    (Plant, 583, 209),
    (Plant, 48, 348),
];

const SCALE: f32 = 32.;
fn v(p: Vec2) -> Vector {
    Vector::new(p.x / SCALE, p.y / SCALE, 0.)
}
fn xy(v: Vector) -> Vec2 {
    vec2(v.x, v.y) * SCALE
}
fn rot(b: &RigidBody) -> f32 {
    let q = b.rotation();
    2. * q.z.atan2(q.w)
}
fn layers(held: bool, room: Room) -> InteractionGroups {
    // Lift an OP instrument above its neighbours. Released props still
    // collide with one another, the shelves and the room boundaries.
    if matches!(room, Room::Op | Room::Storage) {
        let mask = if held {
            Group::ALL & !(Group::GROUP_2 | Group::GROUP_3)
        } else {
            Group::ALL
        };
        return InteractionGroups::default()
            .with_memberships(Group::GROUP_3)
            .with_filter(mask);
    }
    InteractionGroups::default().with_filter(if held {
        Group::ALL & !Group::GROUP_2
    } else {
        Group::ALL
    })
}
fn body(pos: Vec2) -> RigidBodyBuilder {
    RigidBodyBuilder::dynamic()
        .translation(v(pos))
        .enabled_translations(true, true, false)
        .enabled_rotations(false, false, true)
        .linear_damping(0.35)
        .angular_damping(1.7)
        .ccd_enabled(true)
}

struct Item {
    kind: Kind,
    id: RigidBodyHandle,
    collider: ColliderHandle,
    broken: bool,
    free: f32,
    speed: f32,
    hit_cd: f32,
}
struct Fragment {
    id: RigidBodyHandle,
    pub color: u32,
    pub size: i32,
    life: f32,
}
struct Grab {
    index: usize,
    local: Vec2,
    origin: Vec2,
    previous: Vec2,
    velocity: Vec2,
    angle: f32,
    moved: bool,
    age: f32,
}
#[derive(Default)]
pub struct Response {
    pub use_item: Option<Kind>,
    pub broken: Option<Kind>,
    pub breaks: i32,
    pub sound: u16,
    pub volume: Option<f32>,
    pub sent_to_patient: bool,
    pub invalid: bool,
}

pub const ARM: Vec2 = Vec2::new(319., 195.);
pub struct Scene {
    #[cfg(debug_assertions)]
    pub debug_free: bool,
    #[cfg(debug_assertions)]
    pub debug_telemetry: bool,
    pub room: Room,
    world: PhysicsWorld,
    items: Vec<Item>,
    shards: Vec<Fragment>,
    grip: Option<Grab>,
    pub glow: bool,
    pub time: f32,
    pub impact: Option<(Vec2, f32)>,
    pub hint_time: f32,
    remaining: f32,
    pending: Option<Vec2>,
    previous: Option<Vec2>,
    sound_cd: f32,
}
impl Scene {
    #[cfg(test)]
    pub fn new(room: Room) -> Self {
        Self::decorated(room, 0)
    }
    pub fn decorated(room: Room, seed: u32) -> Self {
        let objects = match room {
            Room::Study => STUDY,
            Room::Op => OP,
            Room::Lobby => LOBBY,
            Room::Storage | Room::Station => unreachable!("use the actual inventory"),
        };
        Self::build(room, seed, objects)
    }
    pub fn storage(objects: &[(Kind, i32, i32)]) -> Self {
        Self::build(Room::Storage, 0, objects)
    }
    pub fn station(objects: &[(Kind, i32, i32)]) -> Self {
        Self::build(Room::Station, 0, objects)
    }
    fn build(room: Room, seed: u32, objects: &[(Kind, i32, i32)]) -> Self {
        let station = room == Room::Station;
        let mut world = PhysicsWorld {
            gravity: Vector::Y * 23.,
            ..Default::default()
        };
        world.integration_parameters.dt = DT;
        world.integration_parameters.max_ccd_substeps = 3;
for (x, y, w, h) in [
            (-7., 180., 8., 200.),
            (647., 180., 8., 200.),
            (320., if station { 77. } else { -7. }, 330., 8.),
            (320., 358., 330., 10.),
        ] {
            let floor = y > 300.;
            world.insert_collider(
                ColliderBuilder::cuboid(w / SCALE, h / SCALE, 2.)
                    .translation(v(vec2(x, y)))
                    .friction(if floor { 1.85 } else { 1.25 })
                    .restitution(if floor { 0.0 } else { 0.12 }),
                None,
            );
        }
        for &(l, r, y) in surfaces(room) {
            // The station is a solid counter, even when carrying an item.
            let groups = if station {
                InteractionGroups::default()
            } else {
                InteractionGroups::default().with_memberships(Group::GROUP_2)
            };
            world.insert_collider(
                ColliderBuilder::cuboid((r - l) as f32 / 64., 0.105, 1.)
                    .translation(v(vec2((l + r) as f32 * 0.5, y as f32 + 3.36)))
                    .friction(match room {
                        Room::Study if y == 250 => 1.9,
                        Room::Study => 1.6,
                        Room::Station => 1.8,
                        Room::Op => 1.5,
                        _ => 1.6,
                    })
                    .restitution(0.0)
                    .collision_groups(groups),
                None,
            );
        }
        let mut items = Vec::new();
        for &(kind, x, y) in objects {
            // Only swap pairs whose full footprints fit each other's shelf slots.
            let x = match (room, x) {
                (Room::Study, 208 | 382) if seed & 1 != 0 => 590 - x,
                (Room::Study, 58 | 122) if seed & 2 != 0 => 180 - x,
                (Room::Op, 99 | 153) if seed & 4 != 0 => 252 - x,
                (Room::Op, 466 | 606) if seed & 8 != 0 => 1072 - x,
                (Room::Study, 516 | 575) if seed & 32 != 0 => 1091 - x,
                (Room::Op, 455 | 602) if seed & 64 != 0 => 1057 - x,
                (Room::Lobby, 48 | 106) if seed & 128 != 0 => 154 - x,
                (Room::Lobby, 478 | 583) if seed & 16 != 0 => 1061 - x,
                _ => x,
            };
            let size = kind.half();
            let start = vec2(x as f32, y as f32 - size.y - 0.1);
            let shape = if kind == Ball {
                ColliderBuilder::ball(size.x / SCALE)
            } else {
                ColliderBuilder::round_cuboid(
                    (size.x - 2.) / SCALE,
                    (size.y - 2.) / SCALE,
                    0.22,
                    2. / SCALE,
                )
            };
            let (grip, bounce, drag, spin) = kind.handling(station);
            let (id, collider) = world.insert(
                body(start).linear_damping(drag).angular_damping(spin),
                shape
                    .mass(kind.mass_in(room))
                    .collision_groups(layers(false, room))
                    .friction(grip)
                    .restitution(bounce),
            );
            items.push(Item {
                kind,
                id,
                collider,
                broken: false,
                free: 0.,
                speed: 0.,
                hit_cd: 0.,
            });
        }
        Self {
            #[cfg(debug_assertions)]
            debug_free: false,
            #[cfg(debug_assertions)]
            debug_telemetry: false,
            room,
            world,
            items,
            shards: vec![],
            grip: None,
            glow: true,
            time: 0.,
            impact: None,
            hint_time: 8.,
            remaining: 0.,
            pending: None,
            previous: None,
            sound_cd: 0.,
        }
    }
    pub fn objects(&self) -> impl Iterator<Item = (usize, Kind, Vec2, f32)> + '_ {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, o)| !o.broken)
            .map(|(i, o)| {
                let b = &self.world.bodies[o.id];
                (i, o.kind, xy(b.translation()), rot(b))
            })
    }
    fn aimed_at_arm(position: Vec2, velocity: Vec2) -> bool {
        position.distance(ARM) < 39. && velocity.length() < 275.
    }
    pub fn in_place(&self, expected: Kind, allow_xray: bool) -> bool {
        self.grip.as_ref().is_some_and(|h| {
            h.moved
                && (self.items[h.index].kind == expected
                    || (allow_xray && self.items[h.index].kind == Xray))
                && self
                    .pos(self.items[h.index].kind)
                    .is_some_and(|at| Self::aimed_at_arm(at, h.velocity))
        })
    }
    pub fn velocity(&self, index: usize) -> Vec2 {
        xy(self.world.bodies[self.items[index].id].linvel())
    }
    pub fn debris(&self) -> impl Iterator<Item = (Vec2, f32, u32, i32)> + '_ {
        self.shards.iter().map(|s| {
            let b = &self.world.bodies[s.id];
            (xy(b.translation()), rot(b), s.color, s.size)
        })
    }
    pub fn pos(&self, kind: Kind) -> Option<Vec2> {
        self.objects().find(|it| it.1 == kind).map(|it| it.2)
    }
    pub fn damaged(&self) -> bool {
        self.items.iter().any(|o| o.broken)
    }
    pub fn held(&self) -> Option<usize> {
        self.grip.as_ref().map(|h| h.index)
    }
    pub fn dragging(&self) -> bool {
        self.grip.as_ref().is_some_and(|h| h.moved)
    }
    pub fn hover(&self, p: Vec2) -> Option<usize> {
        self.objects()
            .filter(|(_, kind, at, angle)| {
                let d = Vec2::from_angle(-*angle).rotate(p - *at).abs();
                d.cmple(kind.half() + Vec2::splat(3.)).all()
            })
            .last()
            .map(|it| it.0)
    }
    pub fn turn(&mut self, angle: f32) {
        if let Some(h) = &mut self.grip {
            h.angle += angle;
            h.moved = true;
        }
    }
    pub fn cancel(&mut self) {
        self.pending = None;
        self.previous = None;
        if let Some(h) = self.grip.take() {
            let o = &self.items[h.index];
            self.world.colliders[o.collider].set_collision_groups(layers(false, self.room));
            self.world.bodies[o.id].set_linvel(Vector::ZERO, true);
        }
    }
    fn hand(&mut self, h: Hand, out: &mut Response) {
        #[cfg(debug_assertions)]
        if self.debug_free {
            if h.clicked && self.grip.is_none() {
                if let Some(index) = self.hover(h.cursor) {
                    let b = &self.world.bodies[self.items[index].id];
                    self.grip = Some(Grab {
                        index, local: h.cursor - xy(b.translation()), origin: h.cursor,
                        previous: h.cursor, velocity: Vec2::ZERO, angle: rot(b),
                        moved: true, age: 0.,
                    });
                }
            }
            if let Some(grab) = &self.grip {
                let it = &self.items[grab.index];
                let b = &mut self.world.bodies[it.id];
                if h.cursor.x >= 0. && h.cursor.y >= 0. {
                    b.set_translation(v(h.cursor - grab.local), true);
                }
                b.set_linvel(Vector::ZERO, true);
                b.set_angvel(Vector::ZERO, true);
                if !h.down {
                    let pos = xy(b.translation());
                    println!("PROP [{:?}] ({:?}, {}, {})  // center=({}, {}) rot={}",
                        self.room, it.kind, pos.x, pos.y + it.kind.half().y, pos.x, pos.y, rot(b));
                    self.grip = None;
                }
            }
            return;
        }
        let mouse = h.cursor.clamp(vec2(1., 1.), vec2(638., 347.));
        if h.clicked && self.grip.is_none() {
            if let Some(index) = self.hover(mouse) {
                let o = &self.items[index];
                let b = &self.world.bodies[o.id];
                let angle = rot(b);
                let local = Vec2::from_angle(-angle).rotate(mouse - xy(b.translation()));
                self.grip = Some(Grab {
                    index,
                    origin: mouse,
                    previous: mouse,
                    local,
                    velocity: Vec2::ZERO,
                    angle,
                    moved: self.room == Room::Station,
                    age: 0.,
                });
                out.sound = 490;
            } else {
                out.invalid = true;
            }
        }
        let Some(grab) = self.grip.as_mut() else {
            return;
        };
        let it = &mut self.items[grab.index];
        let b = &mut self.world.bodies[it.id];
        let mass = it.kind.mass_in(self.room);
        grab.age += DT;
        if h.down {
            let distance = mouse - grab.origin;
            if !grab.moved && (distance.length() > 3. || h.turn != 0. || grab.age > 0.23) {
                grab.moved = true;
            }
            grab.velocity = grab
                .velocity
                .lerp(((mouse - grab.previous) / DT).clamp_length_max(1600.), 0.22);
            grab.previous = mouse;
            if grab.moved {
                self.world.colliders[it.collider].set_collision_groups(layers(true, self.room));
                grab.angle += h.turn * DT * 3.1;
                let angle = rot(b);
                let offset = Vec2::from_angle(angle).rotate(grab.local);
                let target = v(mouse - offset);
                let k = 970. / mass.sqrt();
                let accel = (target - b.translation()) * k
                    - b.linvel() * (1.89 * k.sqrt())
                    - self.world.gravity;
                b.apply_impulse(accel.clamp_length_max(640.) * mass * DT, true);
                let error = grab.angle - angle;
                let torque = error.sin().atan2(error.cos()) * 158. - b.angvel().z * 21.;
                let inertia = mass * it.kind.half().length_squared() / (3. * SCALE * SCALE);
                b.apply_torque_impulse(Vector::Z * (torque * inertia * DT), true);
            }
            return;
        }
        let g = self.grip.take().unwrap();
        self.world.colliders[it.collider].set_collision_groups(layers(false, self.room));
        if !g.moved {
            out.use_item = Some(it.kind);
            return;
        }
        let location = xy(b.translation());
        if self.room == Room::Op && Self::aimed_at_arm(location, g.velocity) {
            out.sent_to_patient = true;
            out.use_item = Some(it.kind);
        }
        let mut velocity = xy(b.linvel()).lerp(g.velocity, 0.68);
        velocity = velocity.clamp_length_max(if self.room == Room::Station {
            350.
        } else {
            1050. / mass.powf(0.18)
        });
        if velocity.length() > 190. {
            it.free = 1.6;
            it.hit_cd = 0.;
            out.volume = Some((velocity.length() / 720.).clamp(0.35, 1.15));
            let spin = (g.local.perp_dot(velocity) / 680.).clamp(-12., 12.);
            b.set_angvel(Vector::Z * (spin + velocity.x / 190.), true);
            out.sound = 1040;
        } else {
            // A careful placement releases residual spring tension. A real throw
            // keeps both its linear and its off-centre angular momentum.
            let roll = (velocity.length() / 190.).clamp(0.08, 1.);
            velocity.x *= roll;
            b.set_angvel(b.angvel() * roll, true);
            // If lowered inside a thin support, set it down on the upper surface.
            let a = rot(b);
            let half = it.kind.half();
            let height = half.x * a.sin().abs() + half.y * a.cos().abs();
            for &(l, r, y) in surfaces(self.room) {
                if location.x >= l as f32
                    && location.x <= r as f32
                    && (location.y - y as f32).abs() < height + 2.
                {
                    b.set_translation(v(vec2(location.x, y as f32 - height - 0.1)), true);
                    // Snapping onto the support skips the landing impulse. Apply
                    // grip here too, without braking airborne releases or throws.
                    velocity = Vec2::ZERO;
                    b.set_angvel(Vector::ZERO, true);
                    break;
                }
            }
        }
        #[cfg(debug_assertions)]
        {
            let final_pos = xy(b.translation());
            let bottom_y = final_pos.y + it.kind.half().y;
            println!(
                "[{:?}] {:?} -> center: ({:.0}, {:.0}) | bottom_y: {:.0} | rot: {:.2}",
                self.room,
                it.kind,
                final_pos.x,
                final_pos.y,
                bottom_y,
                rot(b)
            );
        }
        b.set_linvel(v(velocity), true);
    }
    // The operation close-up and the wide view share one set of instruments.
    pub fn break_tool(&mut self, kind: Kind) {
        if let Some(i) = self.items.iter().position(|o| o.kind == kind && !o.broken) {
            self.shatter(i, &mut Response::default());
        }
    }

    fn shatter(&mut self, i: usize, out: &mut Response) {
        let item = &mut self.items[i];
        let kind = item.kind;
        let b = &mut self.world.bodies[item.id];
        let center = xy(b.translation());
        let velocity = b.linvel() * 0.26;
        b.set_enabled(false);
        item.broken = true;
        if self.held() == Some(i) {
            self.grip = None;
        }
        let palette = match kind.material() {
            Material::Glass => [0xc5ebed, 0x71b4c3, 0xfff9df],
            Material::Metal => [0x73949d, 0x263e49, 0xd1e4dc],
            Material::Plastic => [0x192f3c, 0x7dc7ba, 0xf4cb81],
            Material::Wood => [0xb97340, 0x623733, 0xe9aa67],
            Material::Paper => [0xffefc9, 0xc49b64, 0xd55c42],
        };
        for j in 0..7 {
            let size = 2 + j % 3;
            let axis = Vec2::from_angle(j as f32 * 2.39 + i as f32);
            let start = (center + axis * (8. + j as f32)).clamp(Vec2::splat(6.), vec2(633., 341.));
            let (id, _) = self.world.insert(
                body(start)
                    .linvel(v(axis * (80. + (j * 31 % 100) as f32) - vec2(0., 104.)) + velocity)
                    .angvel(Vector::Z * (j as f32 - 3.) * 6.)
                    .ccd_enabled(false),
                ColliderBuilder::cuboid(size as f32 / SCALE, 0.05, 0.1)
                    .mass(0.025)
                    .friction(1.1)
                    .restitution(if matches!(kind.material(), Material::Glass) {
                        0.41
                    } else {
                        0.23
                    }),
            );
            self.shards.push(Fragment {
                id,
                color: palette[j as usize % 3],
                size,
                life: 2.5 + j as f32 * 0.10,
            });
        }
        self.impact = Some((center, self.time));
        out.broken = Some(kind);
        out.breaks += 1;
        out.sound = kind.sound(true);
        out.volume = Some(1.0);
    }
    pub fn update(&mut self, dt: f32, hand: Hand) -> Response {
        let mut out = Response::default();
        self.remaining += dt.min(0.1);
        if hand.clicked {
            self.pending = Some(hand.cursor);
        }
        while self.remaining >= DT {
            self.remaining -= DT;
            self.time += DT;
            self.hint_time = (self.hint_time - DT).max(0.);
            self.sound_cd = (self.sound_cd - DT).max(0.);
            let mut input = hand;
            input.clicked = false;
            if let Some(p) = self.pending.take() {
                input.clicked = true;
                input.cursor = p;
            } else if hand.down
                && let Some(old) = self.previous
            {
                input.cursor = old.lerp(hand.cursor, 1. / (1. + (self.remaining / DT).floor()));
            }
            self.previous = hand.down.then_some(input.cursor);
            self.hand(input, &mut out);
            #[cfg(debug_assertions)]
            if self.debug_free { continue; }
            for it in &mut self.items {
                if it.broken {
                    continue;
                }
                let b = &self.world.bodies[it.id];
                it.speed = b.linvel().length() * SCALE;
                it.hit_cd = (it.hit_cd - DT).max(0.);
                it.free = (it.free - DT).max(0.);
            }
            self.world.step();
            let held = self.held();
            let mut breaks = vec![];
            for (i, it) in self.items.iter_mut().enumerate() {
                if it.broken || it.hit_cd > 0. {
                    continue;
                }
                let impulse = self
                    .world
                    .contact_pairs_with(it.collider)
                    .map(|pair| pair.total_impulse_magnitude())
                    .fold(0., f32::max);
                let hit = impulse * SCALE / it.kind.mass_in(self.room);
                #[cfg(debug_assertions)]
                if self.debug_telemetry && hit > 100. {
                    println!("HIT {:?} speed={:.0} impulse={:.0}/limit={:.0}", it.kind, it.speed, hit, it.kind.limit());
                }
                if hit < 52. {
                    continue;
                }
                it.hit_cd = 0.075;
                // Require a genuine collision impulse. Velocity alone never causes damage.
                if !matches!(self.room, Room::Station | Room::Storage)
                    && held != Some(i)
                    && hit > it.kind.limit()
                    && (it.free > 0. || it.speed > 280. || hit > it.kind.limit() * 1.25)
                {
                    breaks.push(i);
                } else if self.sound_cd <= 0. && out.sound == 0 {
                    out.sound = it.kind.sound(false);
                    out.volume =
                        Some(((hit / 320.) * it.kind.mass_in(self.room).sqrt()).clamp(0.17, 1.15));
                    self.sound_cd = 0.09;
                }
            }
            for i in breaks {
                self.shatter(i, &mut out);
            }
            for (i, it) in self.items.iter().enumerate() {
                if it.broken || held == Some(i) {
                    continue;
                }
                let impulse = self
                    .world
                    .contact_pairs_with(it.collider)
                    .map(|pair| pair.total_impulse_magnitude())
                    .fold(0., f32::max);
                if impulse <= 0. {
                    continue;
                }
                let b = &mut self.world.bodies[it.id];
                let vel = b.linvel();
                if vel.y.abs() * SCALE > 70.
                    || (vel.x.abs() < 0.001 && b.angvel().z.abs() < 0.001)
                {
                    continue;
                }
                let (brake, spin_brake) = if it.kind == Ball && self.room != Room::Station {
                    (0.9, 1.0)
                } else if it.kind == Ice && self.room != Room::Station {
                    (3.2, 5.0)
                } else {
                    match it.kind.material() {
                        Material::Paper => (11.5, 13.0),
                        Material::Wood | Material::Plastic => (8.5, 10.0),
                        Material::Glass | Material::Metal => (6.8, 8.5),
                    }
                };
                let mut next_vx = vel.x * (-brake * DT).exp();
                let mut next_wz = b.angvel().z * (-spin_brake * DT).exp();
                if next_vx.abs() * SCALE < 8. && vel.y.abs() * SCALE < 12. {
                    next_vx = 0.;
                }
                if next_wz.abs() < 0.08 {
                    next_wz = 0.;
                }
                b.set_linvel(Vector::new(next_vx, vel.y, 0.), false);
                b.set_angvel(Vector::Z * next_wz, false);
            }
            for s in &mut self.shards {
                s.life -= DT;
            }
            self.shards.retain(|s| {
                if s.life <= 0. {
                    self.world.remove_body(s.id);
                    false
                } else {
                    true
                }
            });
        }
        if matches!(out.use_item, Some(Lamp)) {
            self.glow = !self.glow;
        }
        out
    }
}
