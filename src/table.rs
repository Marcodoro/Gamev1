//! The theatre is a 3D Rapier world seen along Z. One world unit = 32 art pixels.
//! Instruments slide in a plane above the fragments, but share the rails and stops.
use crate::room::Kind;
use bevy::math::{Vec2, vec2};
use bevy_rapier3d::rapier::prelude::*;

pub const DT: f32 = 1. / 120.;
const SCALE: f32 = 32.;
pub const LO: Vec2 = Vec2::new(16., 55.);
pub const HI: Vec2 = Vec2::new(405., 292.);
pub const TRAY: Vec2 = Vec2::new(344., 91.);
pub const STOPS: [Vec2; 2] = [Vec2::new(140., 116.), Vec2::new(266., 231.)];
pub const CENTER: Vec2 = Vec2::new(211., 174.);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Task {
    Probe,
    Seal,
    Extract,
    Patch,
    Align,
    Press,
    Inject,
    Xray,
    Cool,
}

impl Task {
    pub fn kind(self) -> Kind {
        match self {
            Self::Inject => Kind::Syringe,
            Self::Xray => Kind::Xray,
            Self::Cool => Kind::Ice,
            Self::Extract => Kind::Forceps,
            Self::Align => Kind::Splint,
            Self::Probe => Kind::Scanner,
            Self::Press => Kind::Press,
            Self::Patch => Kind::Dressing,
            Self::Seal => Kind::Forceps,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Hand {
    pub cursor: Vec2,
    pub down: bool,
    pub clicked: bool,
    pub pinch: bool,
    pub turn: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Event {
    #[default]
    None,
    Hit,
    Good,
    Done,
    Slip,
    Caught,
    Dropped,
    OffTarget,
    Broken,
    MissedGrip,
    WrongPort,
    Pump,
    Recharged,
    Sweep,
}

#[derive(Clone, Copy)]
struct Part {
    body: RigidBodyHandle,
    collider: ColliderHandle,
}

pub struct Table {
    world: PhysicsWorld,
    tool: Part,
    pieces: Vec<Part>,
    stops: Vec<ColliderHandle>,
    pub stop_sites: [Vec2; 2],
    pub center: Vec2,
    pub priority: Option<usize>,
    pub heavy: Option<usize>,
    pub chute: bool,
    pub feeding: Option<usize>,
    pub quick_probe: bool,
    pub demonstrate: bool,
    pub echo: Option<Vec2>,
    pub double_pack: bool,
    pub impact: Option<(Vec2, f32, f32)>,
    pub released: Option<usize>,
    grip: Option<Vec2>,
    desired_angle: f32,
    pub task: Task,
    pub needs_ice: bool,
    pub wait_release: bool,
    pub glass: bool,
    pub shadow: bool,
    pub stitches: usize,
    pub hooked: bool,
    pub scan_offset: i32,
    pub guides: bool,
    pressed: bool,
    pub home: Vec2,
    pub hard: bool,
    pub calibrated: bool,
    pub angle: f32,
    pub targets: [Vec2; 2],
    pub completed: [bool; 2],
    pub attached: Option<usize>,
    pub loose: [bool; 2],
    pub progress: f32,
    pub load: f32,
    pub cooldown: f32,
    pub elapsed: f32,
    pub started: bool,
    pub broken: bool,
    pub breaking_time: f32,
    flying: f32,
    pointer: Vec2,
    flick: Vec2,
    pub auto_grip: bool,
    pub flash: Option<(Vec2, f32)>,
    pub pick_up: f32,
    pub missed: f32,
    pub speed: f32,
    pub previous: Vec2,
}

fn v(p: Vec2) -> Vector {
    Vector::new(p.x / SCALE, p.y / SCALE, 0.)
}
fn xy(p: Vector) -> Vec2 {
    vec2(p.x, p.y) * SCALE
}
fn axis(a: f32) -> Vec2 {
    Vec2::from_angle(a)
}
fn wrap(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}

fn moving(
    world: &mut PhysicsWorld,
    p: Vec2,
    angle: f32,
    shape: ColliderBuilder,
    mass: f32,
    rotate: bool,
    z: f32,
) -> Part {
    let (body, collider) = world.insert(
        RigidBodyBuilder::dynamic()
            .translation(v(p) + Vector::Z * z)
            .enabled_translations(true, true, false)
            .enabled_rotations(false, false, rotate)
            .rotation(Vector::Z * angle)
            .linear_damping(9.)
            .angular_damping(12.)
            .ccd_enabled(true)
            .can_sleep(false),
        shape.mass(mass).friction(0.23).restitution(0.08),
    );
    Part { body, collider }
}

impl Table {
    pub const ICE: Vec2 = Vec2::new(339., 91.);
    pub const PORTS: [Vec2; 2] = [Vec2::new(171., 94.), Vec2::new(283., 94.)];
    pub fn new(task: Task, variant: usize, hard: bool, calibrated: bool) -> Self {
        Self::build(task, variant, hard, calibrated, false)
    }

    pub fn trauma(variant: usize, hard: bool, calibrated: bool) -> Self {
        Self::build(Task::Extract, variant, hard, calibrated, true)
    }

    fn build(task: Task, variant: usize, hard: bool, calibrated: bool, trauma: bool) -> Self {
        // Draw once per case. Clearance bands leave both sides of the puzzle open.
        let roll = |key: u32, n: u32| crate::shift::mix(variant as u32 ^ key) % n;
        let mut angle = [-0.48, 0.39, -0.33, 0.52][variant % 4];
        let mut center = CENTER;
        let mut stop_sites = STOPS;
        if variant >= 12 {
            center += vec2(roll(101, 25) as f32 - 12., roll(102, 9) as f32 - 4.);
            angle += (roll(103, 13) as f32 - 6.) * 0.01;
            stop_sites = [
                vec2(119. + roll(104, 27) as f32, 95. + roll(105, 17) as f32),
                vec2(265. + roll(106, 29) as f32, 240. + roll(107, 16) as f32),
            ];
        }
        let mut world = PhysicsWorld {
            gravity: Vector::ZERO,
            ..Default::default()
        };
        world.integration_parameters.dt = DT;
        world.integration_parameters.max_ccd_substeps = 3;
        let mut stops = vec![];
        for (x, y, w, h) in [
            (LO.x - 5., 170., 5., 140.),
            (HI.x + 5., 170., 5., 140.),
            (210., LO.y - 5., 210., 5.),
            (210., HI.y + 5., 210., 5.),
        ] {
            world.insert_collider(
                ColliderBuilder::cuboid(w / SCALE, h / SCALE, 2.).translation(v(vec2(x, y))),
                None,
            );
        }
        if !matches!(task, Task::Press | Task::Xray | Task::Inject | Task::Cool) {
            for p in stop_sites {
                stops.push(
                    world.insert_collider(
                        ColliderBuilder::ball(10. / SCALE).translation(v(p)),
                        None,
                    ),
                );
            }
        }
        let start = match task {
            Task::Xray if variant >= 12 && roll(191, 100) < 35 => vec2(330., 175.),
            Task::Xray => vec2(95., 175.),
            Task::Press if variant >= 12 => {
                vec2(64. + roll(108, 43) as f32, 88. + roll(109, 16) as f32)
            }
            Task::Press => vec2(80., 97.),
            Task::Extract | Task::Cool | Task::Inject | Task::Probe if variant >= 12 => {
                vec2(73. + roll(110, 36) as f32, 245. + roll(111, 13) as f32)
            }
            _ => vec2(83., 249.),
        };
        let (tool, desired_angle) = match task {
            Task::Inject => (
                moving(
                    &mut world,
                    start,
                    0.,
                    ColliderBuilder::capsule_x(29. / SCALE, 8. / SCALE),
                    0.66,
                    false,
                    0.,
                ),
                0.,
            ),
            Task::Cool => (
                moving(
                    &mut world,
                    start,
                    0.,
                    ColliderBuilder::round_cuboid(19. / SCALE, 10. / SCALE, 0.12, 4. / SCALE),
                    1.1,
                    false,
                    0.,
                ),
                0.,
            ),
            Task::Xray => {
                let part = moving(
                    &mut world,
                    start,
                    0.,
                    ColliderBuilder::cuboid(12. / SCALE, 60. / SCALE, 0.12),
                    1.3,
                    false,
                    0.,
                );
                world.bodies[part.body].set_enabled_translations(true, false, false, true);
                (part, 0.)
            }
            Task::Probe | Task::Seal => (
                moving(
                    &mut world,
                    start,
                    0.,
                    ColliderBuilder::ball(15. / SCALE),
                    0.84,
                    false,
                    0.,
                ),
                0.,
            ),
            Task::Extract => (
                moving(
                    &mut world,
                    start,
                    -0.5,
                    ColliderBuilder::capsule_x(32. / SCALE, 5. / SCALE),
                    0.62,
                    true,
                    0.,
                ),
                -0.5,
            ),
            Task::Patch => (
                moving(
                    &mut world,
                    start,
                    0.,
                    ColliderBuilder::capsule_x(15. / SCALE, 9. / SCALE),
                    0.38,
                    false,
                    0.,
                ),
                0.,
            ),
            Task::Align => (
                moving(
                    &mut world,
                    start,
                    0.,
                    ColliderBuilder::cuboid(44. / SCALE, 9. / SCALE, 0.16),
                    1.42,
                    true,
                    0.,
                ),
                0.,
            ),
            Task::Press => (
                moving(
                    &mut world,
                    start,
                    0.,
                    ColliderBuilder::ball(13. / SCALE),
                    1.2,
                    false,
                    0.,
                ),
                0.,
            ),
        };
        // Keep a patient's measurements, fragments and dressings in register.
        let mut sites = [
            [vec2(165., 184.), vec2(249., 155.)],
            [vec2(178., 158.), vec2(253., 183.)],
            [vec2(158., 166.), vec2(241., 185.)],
            [vec2(187., 192.), vec2(277., 165.)],
            [vec2(150., 179.), vec2(226., 149.)],
            [vec2(172., 163.), vec2(270., 180.)],
        ][variant % 6];
        if variant >= 3 && variant % 2 == 1 {
            sites.swap(0, 1);
        }
        // Bounded offsets preserve clearances around the rails, each other and the stops.
        if variant >= 12 {
            for (i, p) in sites.iter_mut().enumerate() {
                let bits = crate::shift::mix(variant as u32 ^ (i as u32 + 71));
                let next = *p + vec2((bits % 15) as f32 - 7., ((bits / 15) % 9) as f32 - 4.);
                if stop_sites.iter().chain(STOPS.iter()).all(|stop| {
                    next.distance(*stop) > 42. && (next - vec2(30., -17.)).distance(*stop) > 36.
                }) {
                    *p = next;
                }
            }
        }
        let targets = match task {
            Task::Inject => [
                Self::PORTS[(variant / 3) % 2],
                vec2(
                    200. + (variant % 74) as f32,
                    166. + ((variant / 4) % 16) as f32,
                ),
            ],
            Task::Xray | Task::Cool | Task::Seal => sites,
            Task::Probe | Task::Extract | Task::Patch => sites,
            Task::Align | Task::Press => [center - axis(angle) * 34., center + axis(angle) * 34.],
        };
        let mut pieces = vec![];
        let heavy = (trauma || (task == Task::Extract && variant >= 12 && roll(124, 3) != 0))
            .then(|| roll(125, 2) as usize);
        for (i, p) in targets.into_iter().enumerate() {
            if task == Task::Extract {
                // A separate height lets the jaws reach over a shard without pushing it away.
                pieces.push(moving(
                    &mut world,
                    p,
                    0.,
                    ColliderBuilder::ball(6. / SCALE),
                    if heavy == Some(i) { 0.39 } else { 0.23 },
                    false,
                    0.48,
                ));
            } else if task == Task::Press {
                let button = moving(
                    &mut world,
                    p - Vec2::Y * 12.,
                    0.,
                    ColliderBuilder::cuboid(10. / SCALE, 6. / SCALE, 0.2),
                    0.40,
                    false,
                    0.,
                );
                world.bodies[button.body].set_enabled_translations(false, true, false, true);
                pieces.push(button);
            }
        }
        Self {
            world,
            tool,
            pieces,
            stops,
            center,
            stop_sites,
            priority: None,
            heavy,
            chute: false,
            feeding: None,
            quick_probe: false,
            demonstrate: false,
            echo: None,
            double_pack: false,
            impact: None,
            released: None,
            grip: None,
            desired_angle,
            task,
            home: start,
            needs_ice: false,
            wait_release: false,
            pressed: false,
            glass: true,
            shadow: false,
            stitches: 0,
            hooked: false,
            scan_offset: 0,
            guides: true,
            hard,
            calibrated,
            angle,
            targets,
            completed: [false; 2],
            attached: None,
            loose: [false; 2],
            progress: 0.,
            load: 0.,
            cooldown: 0.,
            elapsed: 0.,
            started: false,
            broken: false,
            breaking_time: 0.,
            flying: 0.,
            pointer: start,
            flick: Vec2::ZERO,
            auto_grip: false,
            flash: None,
            pick_up: 0.,
            missed: 0.,
            speed: 0.,
            previous: start,
        }
    }

    // Keep the accepted pose, including small errors, for the press stage.
    // A half-turn is equivalent, but the left and right goals must not swap.
    pub fn seat_splint(&mut self, pos: Vec2, rotation: f32) {
        debug_assert_eq!(self.task, Task::Press);
        self.center = pos;
        self.angle = wrap(
            rotation
                + if rotation.cos() < 0. {
                    std::f32::consts::PI
                } else {
                    0.
                },
        );
        let arm = axis(self.angle) * 34.;
        self.targets = [pos - arm, pos + arm];
        for (part, at) in self.pieces.iter().zip(self.targets) {
            let body = &mut self.world.bodies[part.body];
            body.set_translation(v(at - Vec2::Y * 12.), true);
        }
    }

    pub fn pos(&self) -> Vec2 {
        xy(self.world.bodies[self.tool.body].translation())
    }
    pub fn rot(&self) -> f32 {
        let q = self.world.bodies[self.tool.body].rotation();
        2. * q.z.atan2(q.w)
    }
    pub fn tip(&self) -> Vec2 {
        self.pos()
            + if self.task == Task::Inject {
                vec2(41., 0.)
            } else if self.task == Task::Extract {
                axis(self.rot()) * 35.
            } else {
                Vec2::ZERO
            }
    }
    pub fn piece(&self, i: usize) -> Vec2 {
        xy(self.world.bodies[self.pieces[i].body].translation())
    }
    pub fn held(&self) -> bool {
        self.grip.is_some()
    }
    pub fn count(&self) -> usize {
        if self.task == Task::Seal {
            return self.stitches;
        }
        self.completed.iter().filter(|x| **x).count()
    }
    pub fn aligned(&self) -> bool {
        let a = wrap(self.rot() - self.angle).sin().abs();
        self.centered() && a < self.tolerance(0.19, 0.10)
    }
    pub fn centered(&self) -> bool {
        self.pos().distance(self.center) < self.tolerance(10., 6.)
    }
    fn tolerance(&self, easy: f32, hard: f32) -> f32 {
        (if self.hard { hard } else { easy }) * if self.calibrated { 1.24 } else { 1. }
    }
    pub fn in_tray(p: Vec2) -> bool {
        let d = (p - TRAY).abs();
        d.x < 44. && d.y < 28.
    }
    pub fn can_grab(&self, p: Vec2) -> bool {
        let d = axis(-self.rot()).rotate(p - self.pos()).abs();
        match self.task {
            Task::Inject => d.x <= 46. && d.y <= 17.,
            Task::Cool => d.x <= 29. && d.y <= 19.,
            Task::Xray => d.x <= 21. && d.y <= 73.,
            Task::Extract => d.x <= 43. && d.y <= 14.,
            Task::Align => d.x <= 50. && d.y <= 16.,
            Task::Patch => d.x <= 30. && d.y <= 16.,
            _ => d.length() <= 23.,
        }
    }
    pub fn near(&self) -> Option<usize> {
        if self.task != Task::Extract || self.feeding.is_some() {
            return None;
        }
        let i = self.goal();
        (!self.completed[i] && self.tip().distance(self.piece(i)) < self.tolerance(17., 11.))
            .then_some(i)
    }

    pub fn disable(&mut self) {
        self.broken = true;
        self.breaking_time = self.elapsed;
        self.attached = None;
        self.grip = None;
        self.auto_grip = false;
        self.flying = 0.;
        let body = &mut self.world.bodies[self.tool.body];
        body.set_linvel(Vector::ZERO, true);
        body.set_angvel(Vector::ZERO, true);
    }
    pub fn release_input(&mut self) {
        self.hooked = false;
        self.cancel_flick();
        if self.grip.take().is_some() {
            let body = &mut self.world.bodies[self.tool.body];
            body.set_linvel(Vector::ZERO, true);
            body.set_angvel(Vector::ZERO, true);
        }
        self.auto_grip = false;
        self.pick_up = 0.;
        if let Some(i) = self.attached.take() {
            self.released = Some(i);
            self.world.bodies[self.pieces[i].body].set_linvel(Vector::ZERO, true);
        }
    }
    pub fn cancel_flick(&mut self) {
        self.flick = Vec2::ZERO;
    }
    pub fn rest(&mut self) {
        self.feeding = None;
        self.hooked = false;
        self.broken = false;
        self.impact = None;
        self.released = None;
        // A dropped piece can coast into a corner outside the reach of the jaws.
        if self.task == Task::Extract {
            for (i, p) in self.pieces.iter().enumerate() {
                if self.completed[i] {
                    continue;
                }
                let piece = &mut self.world.bodies[p.body];
                piece.set_translation(v(self.targets[i]) + Vector::Z * 0.48, true);
                piece.set_linvel(Vector::ZERO, true);
                piece.set_linear_damping(9.);
                self.loose[i] = false;
            }
        }
        self.flying = 0.;
        self.flick = Vec2::ZERO;
        self.grip = None;
        self.attached = None;
        self.auto_grip = false;
        self.pick_up = 0.;
        let pos = self.home;
        self.wait_release = false;
        self.pressed = false;
        self.desired_angle = if self.task == Task::Extract { -0.5 } else { 0. };
        let body = &mut self.world.bodies[self.tool.body];
        body.set_enabled(true);
        body.set_linear_damping(9.);
        body.set_translation(v(pos), true);
        body.set_rotation(rotation_from_angle(Vector::Z * self.desired_angle), true);
        body.set_linvel(Vector::ZERO, true);
        body.set_angvel(Vector::ZERO, true);
        self.speed = 0.;
        self.load = 0.;
        self.progress = 0.;
        self.missed = 0.;
    }
    pub fn rotate(&mut self, step: f32) {
        if self.held() && matches!(self.task, Task::Align | Task::Extract) {
            self.desired_angle = wrap(self.desired_angle + step);
        }
    }
    pub fn angle_error(&self) -> f32 {
        // Either end of the splint may face the patient.
        wrap(2. * (self.angle - self.rot())) * 0.5
    }
    pub fn goal(&self) -> usize {
        if matches!(self.task, Task::Probe | Task::Inject | Task::Cool) {
            return self.count().min(1);
        }
        if self.completed[0] {
            return 1;
        }
        if self.completed[1] {
            return 0;
        }
        let origin = self.tip();
        let pos = |i| {
            if self.task == Task::Extract {
                self.piece(i)
            } else {
                self.targets[i]
            }
        };
        usize::from(origin.distance_squared(pos(1)) < origin.distance_squared(pos(0)))
    }
    pub fn aim(&self) -> Vec2 {
        if self.needs_ice {
            Self::ICE
        } else {
            self.targets[self.goal()]
        }
    }
    pub fn ready(&self) -> bool {
        self.held()
            && self.tip().distance(self.aim()) < self.tolerance(16., 10.)
            && self.speed < self.tolerance(86., 56.)
    }
    pub fn reverse_scan(&self) -> bool {
        self.task == Task::Xray && self.home.x > 200.
    }
    pub fn scan_edge(&self) -> f32 {
        self.home.x + if self.reverse_scan() { -235. } else { 235. } * self.progress
    }
    pub fn scan_end(&self) -> Vec2 {
        vec2(if self.reverse_scan() { 83. } else { 342. }, 175.)
    }
    pub fn patch_ready(&self) -> bool {
        let i = self.goal();
        !self.completed[i]
            && self.pos().distance(self.targets[i]) < self.tolerance(14., 9.)
            && self.speed < self.tolerance(120., 75.)
    }
    pub fn probe_in_range(&self) -> bool {
        self.pos().distance(self.targets[self.goal()]) < self.tolerance(18., 12.)
    }
    pub fn above_pin(&self, i: usize) -> bool {
        let d = self.pos() - self.piece(i);
        d.x.abs() <= 12. && d.y < 0. && d.y > -55.
    }
    pub fn seam(&self, index: usize) -> (Vec2, Vec2) {
        let i = index.min(2) as f32 - 1.;
        let mid = self.center + vec2(i * 46., i * self.angle * 14.);
        let offset = vec2(4. * i, 20.);
        (mid - offset, mid + offset)
    }
    pub fn seam_ready(&self) -> bool {
        let (a, b) = self.seam(self.stitches);
        self.pos().distance(if self.hooked { b } else { a }) < self.tolerance(16., 11.)
    }
    pub fn in_bin(&self) -> bool {
        self.attached
            .is_some_and(|i| Self::in_tray(self.piece(i)) || self.in_chute(self.piece(i)))
    }
    fn in_chute(&self, p: Vec2) -> bool {
        self.chute && (p.x - TRAY.x).abs() < 44. && (119. ..=164.).contains(&p.y)
    }
    fn drive(&mut self, h: Hand) {
        if h.clicked && self.can_grab(h.cursor) {
            self.started = true;
            self.released = None;
            self.flying = 0.;
            self.pointer = h.cursor;
            self.flick = Vec2::ZERO;
            self.world.bodies[self.tool.body].set_linear_damping(9.);
            self.missed = 0.;
            let grip = axis(-self.rot()).rotate(h.cursor - self.pos());
            self.grip = Some(if self.task == Task::Patch {
                grip * 0.25
            } else {
                grip
            });
            self.desired_angle = self.rot();
        }
        if !h.down {
            if self.grip.is_some() && self.flick.length() > 375. && self.speed > 130. {
                let b = &mut self.world.bodies[self.tool.body];
                b.set_linvel(v(self.flick.clamp_length_max(950.)), true);
                b.set_linear_damping(1.0);
                self.flying = 0.6;
            }
            self.grip = None;
        } else if self.grip.is_some() {
            self.flick = self.flick.lerp(
                ((h.cursor - self.pointer) / DT).clamp_length_max(1400.),
                0.24,
            );
            self.pointer = h.cursor;
        }
        if let Some(grab) = self.grip {
            self.rotate(h.turn * DT * if self.task == Task::Align { 1.65 } else { 2.35 });
            let mut target = h.cursor.clamp(LO, HI) - axis(self.rot()).rotate(grab);
            // Attraction is applied to the spring target, never to the rigid body.
            let assist = if self.hard { 0.12 } else { 0.46 };
            match self.task {
                Task::Align if target.distance(self.center) < self.tolerance(16., 8.) => {
                    target = target.lerp(self.center, assist);
                    if !self.hard && h.turn == 0. && self.angle_error().abs() < 0.20 {
                        self.desired_angle = self.rot() + self.angle_error();
                    }
                }
                Task::Inject | Task::Cool => {
                    let site = self.aim() - (self.tip() - self.pos());
                    if target.distance(site) < self.tolerance(23., 13.) {
                        target = target.lerp(site, assist);
                    }
                }
                Task::Xray => {
                    // A damped motor keeps the carriage from skipping parts of the plate.
                    target.y = 175.;
                    let lead = if self.hard { 16. } else { 23. };
                    target.x = if self.reverse_scan() {
                        target.x.clamp(self.scan_edge() - lead, 334.)
                    } else {
                        target.x.clamp(91., self.scan_edge() + lead)
                    };
                }
                Task::Seal => {
                    let (a, b) = self.seam(self.stitches);
                    let pin = if self.hooked { b } else { a };
                    if target.distance(pin) < 18. {
                        target = target.lerp(pin, assist);
                    }
                }
                Task::Patch | Task::Probe => {
                    let site = self.targets[self.goal()];
                    if target.distance(site) < self.tolerance(19., 11.) {
                        target = target.lerp(site, assist);
                    }
                }
                Task::Extract if !self.hard && self.attached.is_none() => {
                    let offset = self.tip() - self.pos();
                    let jaw = target + offset;
                    let site = self.piece(self.goal());
                    if jaw.distance(site) < 16. {
                        target = target.lerp(site - offset, 0.35);
                    }
                }
                Task::Press => {
                    let pin = self.piece(self.goal());
                    if (target.x - pin.x).abs() < 14. && (target.y - pin.y).abs() < 52. {
                        target.x += (pin.x - target.x) * assist;
                    }
                }
                _ => (),
            }
            let error = wrap(self.desired_angle - self.rot());
            let delta = v(target - self.pos());
            // Brake the probe on a pad and the syringe during a squeeze.
            // The cold pack glides until the user holds it over a target.
            let (response, friction) = match self.task {
                Task::Probe if self.probe_in_range() => (0.95, 10.),
                Task::Inject if h.pinch && self.tip().distance(self.aim()) < 18. => (0.90, 14.),
                Task::Cool if self.tip().distance(self.aim()) > 24. => (0.90, -6.),
                Task::Xray => (0.79, 6.),
                Task::Patch => (1.13, 0.),
                Task::Extract if self.attached.is_some() && self.attached == self.heavy => {
                    (0.90, 5.)
                }
                _ => (1., 0.),
            };
            let spring = if self.hooked {
                (v(self.seam(self.stitches).0) - v(self.pos())) * 65.
            } else {
                Vector::ZERO
            };
            let body = &mut self.world.bodies[self.tool.body];
            // Bounded spring impulses. A heavier plate accelerates more slowly than the pincers.
            let k: f32 = response * if self.calibrated { 740. } else { 600. };
            let drag = 1.65 * (k * body.mass()).sqrt() + friction;
            // Keep a short mouse jump from snapping a carried piece out of its grip.
            let cap = if self.attached.is_some() { 110. } else { 235. };
            let force = (delta * k + spring - body.linvel() * drag).clamp_length_max(cap);
            body.apply_impulse(force * DT, true);
            if matches!(self.task, Task::Align | Task::Extract) {
                let inertia = if self.task == Task::Align { 0.91 } else { 0.24 };
                let torque = (error * 355. - body.angvel().z * 23.).clamp(-140., 140.);
                body.apply_torque_impulse(Vector::Z * (torque * inertia * DT), true);
            }
        }
    }

    fn resistance(&mut self) {
        let tip = v(self.tip());
        for (i, p) in self.pieces.iter().enumerate() {
            if self.completed[i] {
                continue;
            }
            let b = &mut self.world.bodies[p.body];
            let mut force = Vector::ZERO;
            if self.feeding == Some(i) {
                let delta = (v(TRAY) - b.translation()) * Vector::new(1., 1., 0.);
                force = delta * 76. - b.linvel() * 7.;
            } else if self.task == Task::Press {
                let rest = v(self.targets[i] - Vec2::Y * 12.);
                force = (rest - b.translation()) * 148. - b.linvel() * 8.;
            } else {
                if !self.loose[i] {
                    force = (v(self.targets[i]) - b.translation()) * 93. - b.linvel() * 4.;
                }
                if self.attached == Some(i) {
                    let delta = (tip - b.translation()) * Vector::new(1., 1., 0.);
                    force += delta * 244. - b.linvel() * 10.;
                    let reaction = (-delta * 112.).clamp_length_max(36.);
                    self.world.bodies[self.tool.body].apply_impulse(reaction * DT, true);
                }
            }
            self.world.bodies[p.body].apply_impulse(force * DT, true);
        }
    }

    fn hit(&mut self) -> Event {
        if self.cooldown > 0. {
            return Event::None;
        }
        self.cooldown = 0.85;
        Event::Hit
    }

    pub fn step(&mut self, h: Hand) -> Event {
        self.elapsed += DT;
        if let Some(origin) = self.echo
            && self.completed[0]
        {
            // The second echo wanders around its seeded centre. A completed
            // survey freezes the measured location for the cooling stage.
            self.targets[1] = origin
                + vec2(
                    (self.elapsed * 2.7).sin() * 9.,
                    (self.elapsed * 1.35).cos() * 6.,
                );
        }
        if self.broken {
            return Event::None;
        }
        if self.flying > 0. {
            self.flying = (self.flying - DT).max(0.);
            if self.flying == 0. {
                self.world.bodies[self.tool.body].set_linear_damping(9.);
            }
        }
        self.cooldown = (self.cooldown - DT).max(0.);
        self.missed = (self.missed - DT).max(0.);
        self.previous = self.pos();
        let was_held = self.held();
        let miss = h.clicked
            && !self.can_grab(h.cursor)
            && h.cursor.cmpge(LO).all()
            && h.cursor.cmple(HI).all();
        if miss {
            self.missed = 1.;
        }
        self.drive(h);
        let mut event = if miss { Event::MissedGrip } else { Event::None };
        if self.task == Task::Extract && self.attached.is_none() {
            let near = self.near();
            // Manual release wins over arcade pickup until the tip leaves or the player grips again.
            if near != self.released || h.pinch {
                self.released = None;
            }
            if let Some(i) = near.filter(|_| self.held() && self.released.is_none()) {
                if !self.hard && self.speed < 72. {
                    self.pick_up += DT / 0.28;
                } else {
                    self.pick_up = 0.;
                }
                if h.pinch || self.pick_up >= 1. {
                    self.world.bodies[self.pieces[i].body].set_linear_damping(9.);
                    self.attached = Some(i);
                    self.auto_grip = !h.pinch;
                    self.pick_up = 0.;
                    event = Event::Caught;
                }
            } else {
                self.pick_up = 0.;
            }
        }
        // A manual squeeze always takes precedence, including after an automatic pickup.
        if h.pinch {
            self.auto_grip = false;
        }
        let pinch = self.held() && (h.pinch || self.auto_grip);
        self.resistance();
        // A rigid contact can stop all movement in one step. Measure approach before solving.
        let approaching = self.speed > 35.;
        self.world.step();
        self.speed = self.pos().distance(self.previous) / DT;
        let impact = self
            .stops
            .iter()
            .filter_map(|&c| self.world.contact_pair(self.tool.collider, c))
            .map(|pair| pair.total_impulse_magnitude())
            .fold(0., f32::max);
        let can_flash = self
            .impact
            .is_none_or(|(_, at, _)| self.elapsed - at > 0.13);
        let hard_hit = impact > self.tolerance(2.6, 1.6);
        if self.flying > 0. || (can_flash && (approaching || (hard_hit && self.cooldown == 0.))) {
            let blow = self
                .world
                .contact_pairs_with(self.tool.collider)
                .map(|pair| pair.total_impulse_magnitude())
                .fold(impact, f32::max);
            let kick = blow * SCALE / self.world.bodies[self.tool.body].mass();
            if kick > 60. && can_flash {
                self.impact = Some((self.pos(), self.elapsed, (kick / 280.).clamp(0.24, 1.)));
            }
            if self.flying > 0. && kick > 300. {
                self.disable();
                return Event::Broken;
            }
        }
        if hard_hit {
            event = self.hit();
        }
        self.load = (self.load - 2. * DT).max(0.).max((impact / 4.).min(1.));
        let before = self.completed;
        let fresh = h.pinch && !self.pressed;
        self.pressed = h.pinch;
        match self.task {
            Task::Seal => {
                let (a, b) = self.seam(self.stitches);
                if self.hooked {
                    self.load = (self.pos().distance(a) / 46.).min(1.);
                    if !self.held() || !h.pinch {
                        let locked = self.seam_ready();
                        self.hooked = false;
                        if locked {
                            self.stitches += 1;
                            self.flash = Some((b, self.elapsed));
                            return if self.stitches == 3 {
                                Event::Done
                            } else {
                                Event::Good
                            };
                        }
                        return Event::OffTarget;
                    }
                } else if self.held() && h.pinch && self.seam_ready() {
                    self.hooked = true;
                    event = Event::Caught;
                }
                return event;
            }
            Task::Inject => {
                if !h.pinch {
                    self.wait_release = false;
                }
                if self.held() && h.pinch && !self.wait_release {
                    if self.ready() {
                        if self.progress == 0. {
                            event = Event::Pump;
                        }
                        self.progress += DT / if self.hard { 0.95 } else { 0.66 };
                        self.load = self.progress.min(1.);
                        if self.progress >= 1. {
                            let i = self.goal();
                            self.completed[i] = true;
                            self.progress = 0.;
                            self.wait_release = true;
                            event = Event::Good;
                        }
                    } else if fresh && self.tip().distance(self.aim()) > 20. {
                        event = Event::WrongPort;
                    }
                }
            }
            Task::Cool => {
                if self.ready() {
                    self.progress += DT
                        / if self.needs_ice {
                            0.53
                        } else if self.hard {
                            1.05
                        } else {
                            0.73
                        };
                    if self.progress >= 1. {
                        self.progress = 0.;
                        if self.needs_ice {
                            self.needs_ice = false;
                            event = Event::Recharged;
                        } else {
                            let i = self.goal();
                            self.completed[i] = true;
                            self.needs_ice = !self.double_pack;
                            event = Event::Good;
                        }
                    }
                } else {
                    self.progress = (self.progress - DT * 0.55).max(0.);
                }
            }
            Task::Xray => {
                if self.held() {
                    let old = self.progress;
                    self.progress = old.max(
                        ((self.pos().x - self.home.x)
                            / if self.reverse_scan() { -235. } else { 235. })
                        .clamp(0., 1.),
                    );
                    self.load = (self.speed / 220.).min(1.);
                    if (self.progress * 5.) as i32 > (old * 5.) as i32 {
                        event = Event::Sweep;
                    }
                    if self.progress >= 1. {
                        return Event::Done;
                    }
                }
            }
            Task::Patch => {
                if was_held && !self.held() {
                    let i = self.goal();
                    if self.patch_ready() {
                        self.completed[i] = true;
                        event = Event::Good;
                        self.rest();
                    } else {
                        event = Event::OffTarget;
                        self.missed = 1.;
                    }
                }
            }
            Task::Probe => {
                let i = self.count().min(1);

                if self.held() && self.probe_in_range() && self.speed < self.tolerance(56., 29.) {
                    self.progress += DT / if self.hard { 0.81 } else { 0.56 };
                    // A short reading trades the second sample and its
                    // stabilising map for an immediate preliminary diagnosis.
                    if self.quick_probe && i == 0 && h.pinch && self.progress >= 0.2 {
                        self.completed[0] = true;
                        return Event::Done;
                    }
                    if self.progress >= 1. {
                        self.progress = 0.;
                        self.completed[i] = true;
                        event = Event::Good;
                    }
                } else {
                    self.progress = (self.progress - DT * 1.6).max(0.);
                }
            }
            Task::Extract => {
                if let Some(i) = self.feeding {
                    if Self::in_tray(self.piece(i)) {
                        self.feeding = None;
                        self.completed[i] = true;
                        self.world.bodies[self.pieces[i].body].set_enabled(false);
                        event = Event::Good;
                    }
                } else if let Some(i) = self.attached {
                    let p = self.piece(i);
                    let strain = p.distance(self.tip());
                    self.load = (strain / self.tolerance(35., 25.)).min(1.);
                    if p.distance(self.targets[i]) > 11. {
                        self.loose[i] = true;
                    }
                    if !pinch {
                        self.attached = None;
                        self.auto_grip = false;
                        if Self::in_tray(p) {
                            self.completed[i] = true;
                            self.world.bodies[self.pieces[i].body].set_enabled(false);
                            event = Event::Good;
                        } else if self.in_chute(p) {
                            self.feeding = Some(i);
                            self.loose[i] = true;
                            self.world.bodies[self.pieces[i].body].set_linvel(Vector::ZERO, true);
                        } else {
                            // A loose fragment coasts with its Rapier velocity after the jaws open.
                            if self.loose[i] {
                                self.world.bodies[self.pieces[i].body].set_linear_damping(5.5);
                            }
                            self.released = Some(i);
                            event = Event::Dropped;
                        }
                    } else if self.load >= 1. {
                        self.auto_grip = false;
                        self.attached = None;
                        event = self.hit();
                        if event == Event::None {
                            event = Event::Slip;
                        }
                    }
                }
            }
            Task::Align => {
                if self.held() && self.aligned() && self.speed < 40. {
                    self.progress += DT / if self.hard { 0.73 } else { 0.48 };
                    if self.progress >= 1. {
                        return Event::Done;
                    }
                } else {
                    self.progress = (self.progress - DT * 2.).max(0.);
                }
            }
            Task::Press => {
                for i in 0..2 {
                    if self.completed[i] {
                        continue;
                    }
                    let compression = self.piece(i).y - self.targets[i].y + 12.;
                    let contact = self
                        .world
                        .contact_pair(self.tool.collider, self.pieces[i].collider)
                        .filter(|pair| pair.has_any_active_contact());
                    let touching = contact.is_some();
                    let impulse = contact.map_or(0., |p| p.total_impulse_magnitude());
                    if impulse > self.tolerance(2.7, 1.75) {
                        event = self.hit();
                    }
                    if self.held() && touching && self.pos().y < self.piece(i).y {
                        self.load = (compression / 12.).clamp(0., 1.);
                        if compression >= 10. {
                            self.completed[i] = true;
                            self.world.bodies[self.pieces[i].body].set_enabled(false);
                            if event != Event::Hit {
                                event = Event::Good;
                            }
                        }
                    }
                }
            }
        }
        if let Some(i) = (0..2).find(|&i| !before[i] && self.completed[i]) {
            self.flash = Some((
                if self.task == Task::Extract {
                    TRAY
                } else {
                    self.targets[i]
                },
                self.elapsed,
            ));
        }
        if self.count() == 2 && event != Event::Hit {
            Event::Done
        } else {
            event
        }
    }
}
