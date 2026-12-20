//! One record drives both instruments, the marks on the dummy and the current task.
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use super::{Room3d, Rooms, Workspace, camera::{Rig, Station}, patient::{self, PatientRoot,
    PatientSockets, TreatmentZone}, scene::TablePlacement, tools::{Tool, ToolId, ToolTier}, ui};
use TreatmentZone::*;
use ToolId::*;

const MARK_LIFT: f32 = 0.008;
const PATH: f32 = 0.085;
const BLIP_TRAVEL: f32 = 0.018;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action { Align, Seal, Scan, Cool }
use Action::*;

struct Task {
    zone: TreatmentZone,
    pair: [ToolId; 2],
    tag: &'static str,
    request: &'static str,
    instruction: &'static str,
}
const TASKS: [Task; 4] = [
    Task { zone: Forearm, pair: [Clamp, Pliers], tag: "ALIGN: L-ARM",
        request: "ALIGN   /   STEEL CLAMP OR SHOP PLIERS", instruction: "DRAG BAR TO OUTLINE" },
    Task { zone: Torso, pair: [Strip, Glue], tag: "SEAM: TORSO",
        request: "SEAL   /   MED-STRIP OR BARGAIN GLUE", instruction: "TRACE SEAM   /   LEFT TO RIGHT" },
    Task { zone: Forearm, pair: [Film, ShadyFilm], tag: "SCAN: L-ARM",
        request: "SCAN   /   ECHO-FILM OR SHADY FILM", instruction: "SWEEP WITH BLIP   /   LEFT TO RIGHT" },
    Task { zone: Shoulder, pair: [Cryo, Ice], tag: "HEAT: SHOULDER",
        request: "COOL   /   CRYO PACK OR ICE BAG", instruction: "HOLD ON HOTSPOT" },
];

struct Protocol {
    name: &'static str,
    steps: &'static [Action],
}
const CASES: &[Protocol] = &[
    Protocol { name: "LOOSE HINGE", steps: &[Align] },
    Protocol { name: "SPLIT WARRANTY", steps: &[Seal] },
    Protocol { name: "ECHO CHAMBER", steps: &[Scan, Align] },
    Protocol { name: "RUNNING HOT", steps: &[Cool, Seal] },
];

pub(super) struct CaseRecord {
    pub seed: u64,
    pub appearance_summary: String,
    pub case_kind: &'static str,
    pub tools_used: Vec<(ToolId, ToolTier)>,
    pub shortcuts_taken: u8,
    pub steps_done: u8,
    pub steps_total: u8,
    pub execution_score: f32,
}

pub(super) struct Case {
    pub record: CaseRecord,
    protocol: usize,
    pub rebuild: bool,
    progress: f32,
    elapsed: f32,
    quality: f32,
    contact_time: f32,
    touching: bool,
    click_cd: f32,
}

impl Case {
    pub fn first(seed: u64) -> Self {
        Self::new(seed, (seed ^ (seed >> 32)) as usize % CASES.len())
    }

    pub fn new(seed: u64, protocol: usize) -> Self {
        let plan = &CASES[protocol];
        Self {
            record: CaseRecord {
                seed, appearance_summary: String::new(), case_kind: plan.name,
                steps_total: plan.steps.len() as u8, tools_used: Vec::new(), shortcuts_taken: 0,
                steps_done: 0, execution_score: 0.,
            },
            protocol, rebuild: true, progress: 0., elapsed: 0., quality: 0.,
            contact_time: 0., touching: false, click_cd: 0.,
        }
    }

    pub fn done(&self) -> bool { self.record.steps_done == self.record.steps_total }

    fn action(&self) -> Action {
        CASES[self.protocol].steps[self.record.steps_done.min(self.record.steps_total - 1) as usize]
    }

    fn task(&self) -> &'static Task { &TASKS[self.action() as usize] }

    pub fn hint(&self, held: Option<ToolId>) -> &'static str {
        if self.done() { return if held.is_some() { "COMPLETE   /   T TO PREP" } else { "COMPLETE" }; }
        let task = self.task();
        if held.is_some_and(|id| task.pair.contains(&id)) { task.instruction } else { task.request }
    }

    pub fn zone(&self) -> TreatmentZone { self.task().zone }

    fn target(&self, held: Option<ToolId>) -> f32 {
        match self.action() {
            Align => PATH * (self.progress - 1.),
            Seal => PATH * (2. * self.progress - 1.),
            Scan => PATH * (2. * self.progress - 1.) + BLIP_TRAVEL
                * (self.elapsed * 4.).sin() * if held == Some(ShadyFilm) { 1.6 } else { 1. },
            Cool => 0.,
        }
    }

    pub fn steer(&self, id: ToolId, point: Vec3, goal: Vec3, right: Vec3) -> Vec3 {
        if self.done() || !self.task().pair.contains(&id) { return goal; }
        match id {
            Glue if self.touching => point.lerp(goal, 0.47),
            Ice => goal + (goal - point).clamp_length_max(0.035) * 0.50,
            Pliers if self.touching => goal - right * (0.008 + 0.006 * (self.elapsed * 19.).sin()),
            ShadyFilm => goal + right * (0.012 * (self.elapsed * 5.).sin()),
            _ => goal,
        }
    }

    // Only physical contact at the locked station counts. A transfer across a
    // target, a parked tool and a cursor passing over it are all inert.
    pub fn tick(&mut self, dt: f32, held: Option<(Tool, Vec3, f32)>, sockets: &PatientSockets,
        yaw: f32, effects: &mut Vec<(u16, f32)>) -> bool {
        if self.done() { return false; }
        self.elapsed += dt;
        self.click_cd = (self.click_cd - dt).max(0.);
        let Some((tool, position, speed)) = held.filter(|(tool, _, _)| self.task().pair.contains(&tool.id))
            else { self.touching = false; return false };
        let socket = sockets.get(self.zone());
        let delta = Quat::from_rotation_y(-yaw) * (position - socket.world_pos);
        let target = self.target(Some(tool.id));
        let radius = socket.radius * if tool.id == Pliers { 0.72 } else { 1. };
        let error = vec2(delta.x - target, delta.z).length() / radius;
        let tracking = self.touching && matches!(self.action(), Align | Seal)
            && delta.x.abs() <= PATH + radius && delta.z.abs() < radius;
        let contact = (tracking || (error <= 1. && (self.progress > 0. || self.action() == Cool
            || delta.x < -0.035))) && delta.y.abs() < 0.125;
        if contact && !self.touching && self.click_cd == 0. && speed > 0.075 {
            effects.push((1013, (speed * 0.21).clamp(0.10, 0.30)));
            self.click_cd = 0.25;
        }
        self.touching = contact;
        if !contact {
            if tool.id == Pliers { self.progress = (self.progress - dt * 0.22).max(0.); }
            return false;
        }
        let old = self.progress;
        let sweep = ((delta.x + PATH) / (2. * PATH)).clamp(0., 1.);
        let next = match self.action() {
            Align => ((delta.x + PATH) / PATH).clamp(0., 1.).min(old + dt * 3.5),
            Seal => sweep.min(old + dt * 2.8),
            Scan => (sweep + 0.13).min(old + dt * if tool.id == ShadyFilm { 1.75 } else { 1.05 }),
            Cool => old + dt * if speed < 0.32 { 0.82 } else { 0.18 },
        };
        self.progress = old.max(next).min(1.);
        self.quality += dt * (1. - 0.65 * error.min(1.) - 0.25 * speed.min(1.));
        self.contact_time += dt;
        if self.progress < 0.99 { return false; }
        let record = &mut self.record;
        record.tools_used.push((tool.id, tool.tier));
        record.shortcuts_taken += u8::from(tool.tier != ToolTier::Proper);
        let score = 100. * self.quality / self.contact_time.max(0.001);
        record.execution_score = (record.execution_score * record.steps_done as f32 + score)
            / (record.steps_done + 1) as f32;
        record.steps_done += 1;
        self.progress = 0.;
        self.contact_time = 0.;
        self.quality = 0.;
        self.touching = false;
        effects.push((1016, 0.42));
        true
    }
}

pub(super) fn prepare(
    mut commands: Commands, rooms: Res<Rooms>, rig: Res<Rig>, mut work: ResMut<Workspace>,
    mut images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>,
    table: Res<TablePlacement>, old: Query<Entity, With<PatientRoot>>,
    window: Single<&Window>, mouse: Res<ButtonInput<MouseButton>>,
    #[cfg(debug_assertions)] keys: Res<ButtonInput<KeyCode>>,
) {
    if rig.room != Room3d::Op { return; }
    let next = window.focused && mouse.just_pressed(MouseButton::Left)
        && ui::button_at(window.cursor_position(), &rig, work.case.done()) == Some(ui::Button::Next);
    #[cfg(debug_assertions)]
    let next = next || (window.focused && keys.just_pressed(KeyCode::KeyN));
    if next {
        let seed = work.case.record.seed.wrapping_add(0x9e3779b97f4a7c15);
        let index = (work.case.protocol + 1) % CASES.len();
        work.bench.clear_patient();
        work.case = Case::new(seed, index);
        work.order = None;
        work.notice.1 = 0.;
    }
    if !work.case.rebuild && !table.is_changed() { return; }
    for entity in &old { commands.entity(entity).despawn(); }
    let seed = work.case.record.seed;
    let a = patient::generate_appearance(seed);
    let sockets = patient::spawn_patient_rig(&mut commands, rooms.get(Room3d::Op).root,
        &mut meshes, &mut materials, table.surface(), &a, &mut work.bench);
    #[cfg(debug_assertions)]
    if next {
        println!("{seed} | {} | {} | head {:?}, neck {:.3}, torso {:?}, L {:?}, R {:?}, legs {:?} | {:?}",
            a.quirk, a.appearance_summary, a.head_scale, a.neck_len, a.torso_scale,
            a.left_arm_scale, a.right_arm_scale, a.leg_scale, sockets);
    }
    for socket in sockets.iter() {
        let extent = vec2(0.268, 0.136);
        let transform = Transform::from_translation(socket.local_offset + Vec3::Y * MARK_LIFT)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
        screen(&mut commands, socket.pivot, Display::Mark(socket.zone), transform, extent,
            &mut meshes, &mut materials, &mut images);
    }
    work.case.record.appearance_summary = a.appearance_summary;
    work.case.rebuild = false;
}

// All instruments, including the projected work mark, share one 64x48 canvas.
type Ink = [u8; 4];
const WHITE: Ink = [242,244,238,255];
const TEAL: Ink = [42,105,91,255];
const PALE: Ink = [144,219,192,255];
const HOT: Ink = [201,139,50,255];
const BLACK: Ink = [0,0,0,255];
const DIM: Ink = [51,65,66,255];

struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        for row in y.max(0)..(y+h).min(48) {
            for col in x.max(0)..(x+w).min(64) {
                let i = (row * 64 + col) as usize * 4;
                self.0[i..i+4].copy_from_slice(&ink);
            }
        }
    }

    fn line(&mut self, a: (i32,i32), b: (i32,i32), ink: Ink) {
        let (dx, dy) = (b.0-a.0, b.1-a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n { self.rect(a.0+dx*i/n, a.1+dy*i/n, 2, 2, ink); }
    }

    fn text(&mut self, word: &str, y: i32, ink: Ink) {
        let start = 32 - word.len() as i32 * 2;
        for (i,c) in word.bytes().enumerate() {
            let glyph = match c {
                b'A'=>[2,5,7,5,5], b'C'=>[7,4,4,4,7], b'D'=>[6,5,5,5,6],
                b'E'=>[7,4,6,4,7], b'G'=>[7,4,5,5,7], b'H'=>[5,5,7,5,5],
                b'I'=>[7,2,2,2,7], b'K'=>[5,5,6,5,5], b'L'=>[4,4,4,4,7],
                b'M'=>[5,7,7,5,5], b'N'=>[5,7,7,7,5], b'O'=>[7,5,5,5,7],
                b'P'=>[6,5,6,4,4], b'R'=>[6,5,6,5,5], b'S'=>[7,4,7,1,7],
                b'T'=>[7,2,2,2,2], b'U'=>[5,5,5,5,7], b'X'=>[5,5,2,5,5],
                b'Y'=>[5,5,2,2,2], b'-'=>[0,0,7,0,0], b':'=>[0,2,0,2,0],
                _=>[0;5],
            };
            for (row,bits) in glyph.iter().enumerate() {
                for col in 0..3 {
                    if bits & (4 >> col) != 0 { self.rect(start+i as i32*4+col,y+row as i32,1,1,ink); }
                }
            }
        }
    }

    fn xray(&mut self, case: &Case) {
        self.rect(0,0,64,48, BLACK);
        self.rect(0,0,64,9,[78,85,85,255]);
        self.text(if case.done() { "CLEAR" } else { case.task().tag }, 2, WHITE);
        match case.action() {
            Align | Scan => {
                let raised = if case.action() == Align && !case.done() { 6 } else { 0 };
                for dy in [0,5] {
                    self.line((6,34+dy),(27,26+dy),WHITE);
                    self.line((32,25+dy-raised),(48,21+dy),WHITE);
                    self.rect(25,25+dy,4,4,WHITE);
                    self.rect(31,24+dy-raised,4,4,WHITE);
                }
                for i in 0..4 { self.line((48,20+i*2),(54+i*2,14+i*3),WHITE); }
                if case.action() == Scan {
                    for x in [20,39] { self.rect(x,15,2,23,WHITE); }
                    self.rect(28,21,3,3,WHITE);
                }
            }
            Seal => {
                for side in [-1,1] {
                    for i in 0..4 {
                        self.line((32+5*side,16+i*6),(32+17*side,18+i*6),WHITE);
                        self.line((32+17*side,18+i*6),(32+21*side,22+i*6),WHITE);
                        self.rect(31,15+i*7,3,4,WHITE);
                    }
                }
            }
            Cool => {
                self.line((9,17),(33,23),WHITE);
                self.line((40,27),(52,41),WHITE);
                for i in 0..8 {
                    let (y,x) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    self.rect(36+(x*10.) as i32,24+(y*10.) as i32,2,2,WHITE);
                }
                self.rect(34,22,6,6,WHITE);
            }
        }
    }

    fn monitor(&mut self, case: &Case, stamp: Stamp, signal: bool) {
        self.rect(0,0,64,48,[9,21,22,255]);
        let heat = case.action() == Cool && !case.done();
        let ink = if heat { HOT } else { PALE };
        self.text(if case.done() { "CLEAR" } else if signal { case.task().tag } else { "STATUS" },3,ink);
        let fill = if heat { 52 - stamp.fill } else { stamp.fill };
        self.rect(6,33,52,4,DIM);
        self.rect(6,33,fill,4,ink);
        for i in 0..case.record.steps_total as i32 {
            self.rect(6+i*10,40,7,3,if i < case.record.steps_done as i32 { WHITE } else { DIM });
        }
        if signal {
            self.rect(6,21,52,1,TEAL);
            let x = 32 + stamp.offset;
            let peak = if heat { 4 + fill / 8 } else { 9 };
            self.line((x-5,21),(x,21-peak),ink);
            self.line((x,21-peak),(x+3,26),ink);
            self.line((x+3,26),(x+6,21),ink);
        } else {
            for i in 0..10 {
                self.rect(6+i*5,14,4,12,if i*5 < fill { ink } else { DIM });
            }
        }
    }

    fn mark(&mut self, case: &Case, stamp: Stamp, zone: TreatmentZone) {
        self.0.fill(0);
        let steps = CASES[case.protocol].steps;
        let active = !case.done() && zone == case.zone();
        if !active {
            for (&step, &(id,_)) in steps.iter().zip(&case.record.tools_used) {
                if TASKS[step as usize].zone != zone { continue; }
                match id {
                    Strip => {
                        self.rect(9,16,46,16,TEAL);
                        self.rect(12,23,40,2,PALE);
                    }
                    Glue => for i in 0..7 {
                        self.rect(9+i*7,19+(i*5)%7,5+i%2,7,[232,219,187,255]);
                    },
                    _ => {
                        self.rect(21,19,23,10,TEAL);
                        self.line((27,23),(31,26),WHITE);
                        self.line((31,26),(38,19),WHITE);
                    }
                }
            }
            return;
        }
        let x = 32 + stamp.offset;
        match case.action() {
            Align => {
                for edge in [27,36] { self.rect(edge,11,2,26,WHITE); }
                self.rect(27,11,11,2,WHITE);
                self.rect(27,35,11,2,WHITE);
                self.rect(x-3,13,7,22,TEAL);
                self.rect(x-1,13,3,22,PALE);
            }
            Seal | Scan => {
                for i in 0..9 { self.rect(11+i*5,22,3,4,WHITE); }
                self.rect(10,21,stamp.fill*44/52,6,TEAL);
                self.rect(x-3,15,7,18,PALE);
                self.rect(x-1,17,3,14,BLACK);
            }
            Cool => {
                let r = 11 + stamp.phase;
                self.rect(32-r,24-r,2*r,2*r,HOT);
                self.rect(35-r,27-r,2*r-6,2*r-6,DIM);
                self.rect(30,17,4,14,HOT);
                self.rect(26,22,12,4,HOT);
            }
        }
        self.rect(6,40,52,4,DIM);
        self.rect(6,40,stamp.fill,4,PALE);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Display { Xray, Signal, Status, Mark(TreatmentZone) }

#[derive(PartialEq, Eq, Clone, Copy)]
struct Stamp {
    seed: u64,
    step: u8,
    fill: i32,
    offset: i32,
    phase: i32,
}

#[derive(Component)]
pub(super) struct Screen {
    display: Display,
    image: Handle<Image>,
    last: Option<Stamp>,
}

pub(super) fn screen(
    commands: &mut Commands, parent: Entity, display: Display, transform: Transform, size: Vec2,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>,
) {
    let mut image = Image::new_fill(
        Extent3d { width: 64, height: 48, depth_or_array_layers: 1 }, TextureDimension::D2,
        &[0,0,0,0], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    let image = images.add(image);
    let mark = matches!(display, Display::Mark(_));
    let mut node = commands.spawn((ChildOf(parent), Screen { display, image: image.clone(), last: None },
        Mesh3d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(image), unlit: true,
            alpha_mode: if mark { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque },
            ..default()
        })), transform, bevy::light::NotShadowCaster));
    if matches!(display, Display::Signal | Display::Status) {
        node.insert(Name::new("Monitor"));
    }
}

pub(super) fn refresh(work: Res<Workspace>, rig: Res<Rig>,
    mut screens: Query<&mut Screen>, mut images: ResMut<Assets<Image>>) {
    if rig.room != Room3d::Op { return; }
    let case = &work.case;
    let live = matches!(rig.station, Station::Patient | Station::Monitor) && rig.locked() && !case.done();
    let mut stamp = Stamp {
        seed: case.record.seed, step: case.record.steps_done,
        fill: if case.done() { 52 } else { (case.progress*52.).round() as i32 },
        offset: (case.target(work.bench.held()) * 240.).round() as i32,
        phase: if live && case.action() == Cool { (case.elapsed * 5.).sin().mul_add(3.,3.) as i32 } else { 0 },
    };
    if !live && case.action() == Scan { stamp.offset = (case.progress * 40. - 20.) as i32; }
    if case.done() { stamp.offset = 0; }
    for mut screen in &mut screens {
        let mut frame = stamp;
        if matches!(screen.display, Display::Xray)
            || matches!(screen.display, Display::Mark(z) if z != case.zone()) {
            frame.fill = 0;
            frame.offset = 0;
            frame.phase = 0;
        }
        if screen.last == Some(frame) { continue; }
        let Some(mut image) = images.get_mut(&screen.image) else { continue };
        let mut canvas = Canvas(image.data.as_mut().unwrap());
        match screen.display {
            Display::Xray => canvas.xray(case),
            Display::Signal => canvas.monitor(case, frame, true),
            Display::Status => canvas.monitor(case, frame, false),
            Display::Mark(zone) => canvas.mark(case, frame, zone),
        }
        screen.last = Some(frame);
    }
}
