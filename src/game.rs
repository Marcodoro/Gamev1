use crate::{
    career::Career,
    progress::{COURIER, DELIVERY, EXPRESS, GRANT, PRECISION, PROJECTS},
    room::{Kind, Room, Scene},
    stock::Supply,
    story::{FUNDS, MOB},
    table::{DT, Event, Hand, Table, Task},
};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Title,
    Letter,
    Computer,
    Storage,
    Market,
    Shadow,
    Ending,
    Start,
    Tutorial,
    Graduated,
    Replace,
    Duty,
    Desk,
    Lobby,
    Office,
    Admission,
    Diagnosis,
    Work,
    Station,
    Bill,
    Ledger,
    Build,
    Projects,
    Report,
}
use Page::*;

#[derive(Clone, Copy)]
pub struct Patient {
    pub name: &'static str,
    pub age: i32,
    pub complaint: &'static str,
    pub shard: bool,
    pub sensitive: bool,
}

pub const PATIENT_COUNT: usize = 14;
const QUEUE: [Patient; PATIENT_COUNT] = [
    Patient {
        name: "Lotte Kern",
        age: 46,
        complaint: "Die Vitrine hat gewonnen.",
        shard: true,
        sensitive: false,
    },
    Patient {
        name: "Otto Fink",
        age: 69,
        complaint: "Es knackte beim Sturz.",
        shard: false,
        sensitive: true,
    },
    Patient {
        name: "Rita von Lux",
        age: 57,
        complaint: "Mein Pokal ist zersprungen.",
        shard: true,
        sensitive: false,
    },
    Patient {
        name: "Bruno Koch",
        age: 39,
        complaint: "Auf dem Eis ausgerutscht.",
        shard: false,
        sensitive: false,
    },
    Patient {
        name: "Mara Bach",
        age: 31,
        complaint: "Da steckt noch etwas drin.",
        shard: true,
        sensitive: true,
    },
    Patient {
        name: "Theo Berg",
        age: 63,
        complaint: "Der Arm steht schief.",
        shard: false,
        sensitive: false,
    },
    Patient {
        name: "Pia Funk",
        age: 28,
        complaint: "Mein Arm leuchtet im Dunkeln.",
        shard: false,
        sensitive: false,
    },
    Patient {
        name: "Nico Blau",
        age: 47,
        complaint: "Leuchtfieber. Schon wieder!",
        shard: false,
        sensitive: true,
    },
    Patient {
        name: "Mina Kurz",
        age: 39,
        complaint: "Zwei heiße Flecken am Arm.",
        shard: false,
        sensitive: false,
    },
    Patient {
        name: "Kim Mohn",
        age: 56,
        complaint: "Mein Ärmel glüht!",
        shard: false,
        sensitive: false,
    },
    Patient {
        name: "Ari Herbst",
        age: 34,
        complaint: "Der Verband hat gekündigt.",
        shard: false,
        sensitive: false,
    },
    Patient {
        name: "Sven Mond",
        age: 49,
        complaint: "Die Wundränder klaffen auseinander.",
        shard: false,
        sensitive: true,
    },
    Patient {
        name: "Jule Mai",
        age: 36,
        complaint: "Mein Fieber tanzt Polka.",
        shard: false,
        sensitive: false,
    },
    Patient {
        name: "Enno Moos",
        age: 41,
        complaint: "Mein Puls leuchtet violett.",
        shard: false,
        sensitive: false,
    },
];

pub struct Game {
    #[cfg(debug_assertions)]
    pub debug: crate::debug_drag::DebugDrag,
    pub c: Career,
    pub page: Page,
    pub table: Option<Table>,
    pub counter: Option<Box<crate::station::Counter>>,
    pub served: bool,
    pub exam: bool,
    pub express: bool,
    pub delegated: bool,
    pub parked: Option<Page>,
    from_lobby: bool,
    pub reward: i32,
    pub reward_time: f32,
    pub promotion: f32,
    pub shield: u8,
    pub survey: Option<[bevy::math::Vec2; 2]>,
    pub closure: Option<Task>,
    learned: u16,
    pub rooms: [Option<Box<Scene>>; 4],
    pub inspected: Option<usize>,
    pub used: Option<Supply>,
    pub office_choice: usize,
    pub pc: crate::pc::Desktop,
    pub overview: bool,
    pub effects: Vec<(u16, f32)>,
    pub paused: bool,
    pub hp: i32,
    pub scanned: bool,
    pub xray: bool,
    pub prefs: crate::options::Prefs,
    pub settings: bool,
    pub help: bool,
    pub demo_time: f32,
    pub options_error: bool,
    flawless: bool,
    broke_item: bool,
    interrupted: bool,
    first_right: Option<bool>,
    pub wrong: bool,
    retried_patch: bool,
    pub drops: u8,
    pub seconds: f32,
    pub failed: bool,
    pub notice: String,
    pub notice_secs: f32,
    pub sound: u16,
    // Practice uses its own world. The original, including loose objects, is parked here.
    suspended: Option<Box<Game>>,
    pub lesson: usize,
    last_pointer: Option<bevy::math::Vec2>,
    pub checkpoint: Option<Career>,
    pub save_error: bool,
    pub pending_hard: bool,
    pub pending_story: bool,
    pub shadow: bool,
    pub path: Option<PathBuf>,
    accumulated: f32,
    click: Option<bevy::math::Vec2>,
}

impl Game {
    pub fn launch(path: Option<PathBuf>) -> Self {
        let mut g = Self::new(path);
        g.page = Title;
        g
    }
    pub fn new(path: Option<PathBuf>) -> Self {
        let checkpoint = path.as_deref().and_then(Career::load);
        Self {
            #[cfg(debug_assertions)]
            debug: Default::default(),
            c: Career::new(false),
            page: Start,
            table: None,
            counter: None,
            served: false,
            exam: false,
            express: false,
            delegated: false,
            parked: None,
            from_lobby: false,
            reward: 0,
            reward_time: 0.,
            promotion: 0.,
            shield: 0,
            survey: None,
            closure: None,
            learned: 0,
            rooms: Default::default(),
            inspected: None,
            used: None,
            office_choice: 0,
            pc: Default::default(),
            overview: false,
            effects: Vec::new(),
            paused: false,
            hp: 100,
            scanned: false,
            xray: false,
            prefs: crate::options::Prefs::load(path.as_deref()),
            settings: false,
            help: false,
            demo_time: 0.,
            options_error: false,
            flawless: true,
            broke_item: false,
            interrupted: false,
            first_right: None,
            wrong: false,
            retried_patch: false,
            drops: 0,
            seconds: 0.,
            failed: false,
            notice: String::new(),
            notice_secs: 0.,
            sound: 0,
            suspended: None,
            lesson: 0,
            last_pointer: None,
            checkpoint,
            save_error: false,
            pending_hard: false,
            pending_story: false,
            shadow: false,
            path,
            accumulated: 0.,
            click: None,
        }
    }

    pub(crate) fn announce(&mut self, text: &str, tone: u16) {
        self.notice = text.into();
        self.notice_secs = 3.1;
        self.sound = tone;
    }
    pub(crate) fn save(&mut self) {
        if let Some(path) = &self.path {
            self.save_error = self.c.save(path).is_err();
        }
        self.checkpoint = Some(self.c.clone());
    }
    pub fn training(&self) -> bool {
        self.suspended.is_some()
    }
    pub fn tutorial(&mut self) {
        if let Some(game) = self.suspended.take() {
            let prefs = self.prefs;
            *self = *game;
            self.prefs = prefs;
            if let Some(b) = self.table.as_mut() {
                b.guides = prefs.guides;
            }
            self.sound = 420;
        } else {
            if matches!(self.page, Work | Station) {
                self.click = None;
                self.last_pointer = None;
            }
            self.release_input();
            let old = std::mem::replace(self, Self::new(None));
            self.c.hard = old.c.hard && !matches!(old.page, Start | Replace);
            self.prefs = old.prefs;
            self.suspended = Some(Box::new(old));
            self.page = Tutorial;
            self.sound = 740;
        }
    }
    fn lesson_start(&mut self, n: usize) {
        let hard = self.c.hard;
        let prefs = self.prefs;
        let back = self.suspended.take();
        *self = Self::new(None);
        self.c = Career::new(hard);
        self.suspended = back;
        self.prefs = prefs;
        self.lesson = n;
        self.c.assigned = true;
        self.sound = 740;
        match n {
            1 => {
                self.page = Duty;
                // Two practice cases must cover a full night's wages and either upgrade.
                self.c.cash = 300;
                self.c.assigned = false;
            }
            2 => self.setup(Task::Extract),
            3 => {
                self.c.cases = 1;
                self.setup(Task::Align);
            }
            4 => self.setup(Task::Patch),
            5 => self.setup(Task::Inject),
            6 => {
                self.xray = true;
                self.setup(Task::Xray);
            }
            7 => self.setup(Task::Cool),
            _ => self.page = Tutorial,
        }
    }
    pub fn location(&self) -> Option<Room> {
        match self.page {
            Desk | Projects | Office | Computer | Market | Ledger | Build | Report | Bill => {
                Some(Room::Study)
            }
            Storage => Some(Room::Storage),
            Lobby => Some(Room::Lobby),
            Admission | Shadow | Diagnosis | Work => Some(Room::Op),
            _ => None,
        }
    }
    pub fn free_room(&self) -> bool {
        matches!(self.page, Desk | Lobby | Admission) || (self.page == Work && self.overview)
    }
    pub fn scene(&self) -> Option<&Scene> {
        self.rooms[self.location()? as usize].as_deref()
    }
    #[cfg(debug_assertions)]
    pub fn sync_debug_free(&mut self) {
        for scene in self.rooms.iter_mut().flatten() {
            scene.debug_free = self.debug.active;
            scene.debug_telemetry = self.debug.telemetry;
        }
    }
    #[cfg(debug_assertions)]
    pub fn debug_load(&mut self, c: Career) {
        self.release_input();
        self.c = c;
        self.page = Desk;
        self.parked = None;
        self.table = None;
        self.counter = None;
        self.rooms = Default::default();
        self.refresh_storage();
        self.enter();
        self.sync_debug_free();
    }
    #[cfg(debug_assertions)]
    pub fn debug_refresh_storage(&mut self) {
        self.refresh_storage();
    }
    fn room_seed(&self) -> u32 {
        if self.c.seed == 0 {
            0
        } else {
            crate::shift::draw(self.c.seed, self.c.day, 201) as u32
        }
    }
    fn enter(&mut self) {
        if self.page == Storage {
            return;
        }
        if let Some(room) = self.location() {
            let seed = self.room_seed();
            self.rooms[room as usize].get_or_insert_with(|| Box::new(Scene::decorated(room, seed)));
            #[cfg(debug_assertions)]
            self.sync_debug_free();
        }
    }
    pub fn scroll(&mut self, amount: f32) {
        if self.paused || self.parked.is_some() {
            return;
        }
        if let Some(counter) = self.counter.as_mut() {
            counter.scene.turn(amount);
        } else if self.free_room() {
            if let Some(scene) = self
                .location()
                .and_then(|r| self.rooms[r as usize].as_mut())
            {
                scene.turn(amount);
            }
        } else if let Some(b) = self.table.as_mut() {
            b.rotate(amount);
        }
    }
    pub fn release_input(&mut self) {
        self.stop_drag();
        self.click = None;
        self.last_pointer = None;
        if let Some(b) = self.table.as_mut() {
            b.release_input();
        }
    }
    fn stop_drag(&mut self) {
        if self.page == Storage && self.scene().is_some_and(|s| s.held().is_some()) {
            self.refresh_storage();
        }
        if let Some(counter) = self.counter.as_mut() {
            counter.scene.cancel();
            counter.closed = false;
        }
        if let Some(b) = self.table.as_mut() {
            b.cancel_flick();
        }
        if let Some(scene) = self
            .location()
            .and_then(|r| self.rooms[r as usize].as_mut())
        {
            scene.cancel();
        }
    }
    fn breakage(&mut self, name: &str, count: i32) {
        self.flawless = false;
        self.broke_item = true;
        let cost = match self.c.levels[2] {
            0 => 3,
            3 => 0,
            _ => 1,
        } * count;
        if !self.training() {
            self.c.repair(cost);
            // Do not checkpoint a half-completed diagnosis or charge the scan twice.
            if let Some(saved) = &mut self.checkpoint {
                saved.repair(cost);
                if let Some(path) = &self.path {
                    self.save_error = saved.save(path).is_err();
                }
            }
        }
        let charge = if self.training() {
            String::new()
        } else {
            format!("  -{cost} $")
        };
        self.notice = format!("{name} kaputt!{charge}    R für Ersatz");
        self.notice_secs = 3.5;
    }
    fn use_item(&mut self, kind: Kind, at_patient: bool) {
        use Kind::*;
        if self.parked.is_some() {
            self.choose(1);
            return;
        }
        if self.page == Work && self.overview {
            let tool = self.table.as_ref().unwrap().task.kind();
            if kind == tool {
                self.choose(7);
            } else {
                self.announce(
                    &format!(
                        "{} für diesen Schritt nehmen oder Tab drücken.",
                        tool.label()
                    ),
                    205,
                );
            }
            return;
        }
        match kind {
            File if self.page == Desk && self.parked.is_none() && self.can_choose() => {
                self.choose(3)
            }
            File => self.choose(1),
            Books => self.tutorial(),
            Radio => self.announce("Nachtradio   /   Die kurze Pause für zwischendurch", 1210),
            Syringe | Ice | Scanner | Xray | Monitor if self.page == Admission => {
                if let Some(task) = self.order() {
                    if task.kind() == kind {
                        self.choose(1)
                    } else {
                        self.announce(
                            &format!(
                                "{} im rechten Regal anklicken. Oder direkt anklicken.",
                                task.kind().label()
                            ),
                            205,
                        );
                    }
                } else {
                    match kind {
                        Scanner => self.choose(1),
                        Monitor => self.choose(2),
                        Xray => self.choose(3),
                        _ => self
                            .announce("Zuerst das markierte Gerät zur Untersuchung wählen.", 205),
                    }
                }
            }

            _ if at_patient => self.announce("Das markierte Gerät auf das Kreuz ziehen.", 205),
            Terminal | Keyboard if self.page == Desk && !self.training() => self.choose(5),
            Kit if self.page == Desk && !self.training() => self.open_storage(),
            Phone | Badge | Terminal | Keyboard => {
                if self.training() {
                    self.announce("Im Tutorial zuerst die gelbe Patientenakte öffnen.", 205);
                    return;
                }
                self.office_choice = match kind {
                    Phone => 1,
                    Badge => 3,
                    _ => 0,
                };
                self.page = Office;
                self.sound = if kind == Phone { 1050 } else { 420 };
            }
            Lamp => self.announce(
                if self.scene().is_some_and(|s| s.glow) {
                    "Leselicht an."
                } else {
                    "Leselicht aus."
                },
                1013,
            ),
            Globe if self.page == Desk && !self.training() => self.choose(6),
            Clock if self.page == Desk && !self.training() => self.choose(4),
            PenCup if self.page == Desk && !self.training() => self.choose(2),
            Clock => self.announce("Der Wecker klingelt. Die Nacht ist noch lang.", 1050),
            Forceps | Press | Splint | Dressing => {
                self.announce("Den markierten Auftrag am OP-Tisch starten.", 205)
            }
            _ => self.announce(
                &format!(
                    "{}  /  Links ziehen und mit Schwung loslassen.",
                    kind.label()
                ),
                kind.sound(false),
            ),
        }
    }
    fn play_room(&mut self, dt: f32, h: Hand) {
        self.enter();
        let s = self.rooms[self.location().unwrap() as usize]
            .as_mut()
            .unwrap();
        #[cfg(debug_assertions)]
        { s.debug_free = self.debug.active; }
        let was_held = s.held();
        #[cfg(debug_assertions)]
        let dt = if self.debug.slow_mo { dt * 0.2 } else { dt };
        let response = s.update(dt, h);
        if was_held.is_none() && s.held().is_some() {
            self.notice_secs = 0.;
        }
        if response.sound != 0 {
            self.effects
                .push((response.sound, response.volume.unwrap_or(1.)));
        }
        if let Some(kind) = response.broken {
            if let Some(b) = self.table.as_mut()
                && !b.broken
                && s.pos(b.task.kind()).is_none()
            {
                self.drops = self.drops.saturating_add(u8::from(b.attached.is_some()));
                b.disable();
            }
            self.breakage(kind.label(), response.breaks);
        } else if let Some(kind) = response.use_item {
            self.use_item(kind, response.sent_to_patient);
        } else if response.invalid && h.clicked && self.notice_secs == 0. {
            self.announce(
                match self.page {
                    Desk => "Akte für den OP. Koffer für Vorräte. Ausweis für Personal.",
                    Lobby => "Wartende Person anklicken oder Gegenstände ziehen.",
                    Work => "Tab für die Nahansicht. R ersetzt kaputte Geräte.",
                    _ => "Markiertes Gerät anklicken oder zum Kreuz ziehen.",
                },
                420,
            );
        }
    }
    pub fn recover_tool(&mut self) {
        if self.paused || self.parked.is_some() {
            return;
        }
        if self.page == Storage {
            self.refresh_storage();
            return;
        }
        if self.page == Station {
            if self.served {
                return;
            }
            self.start_station();
            self.announce("Alles zurück am Platz. Der Auftrag bleibt gleich.", 740);
            return;
        }
        if self.free_room() {
            if self.page == Work
                && self
                    .table
                    .as_ref()
                    .is_some_and(|b| matches!(b.task, Task::Cool | Task::Inject))
            {
                self.flawless = false;
            }
            let r = self.location().unwrap();
            self.rooms[r as usize] = Some(Box::new(Scene::decorated(r, self.room_seed())));
            if let Some(b) = self.table.as_mut().filter(|b| b.broken) {
                b.rest();
            }
            self.announce("Aufgeräumt. Alle Gegenstände sind wieder da.", 740);
            return;
        }
        let seed = self.room_seed();
        if let Some(table) = self.table.as_mut() {
            self.interrupted |= table.started;
            if table.task == Task::Cool {
                self.flawless = false;
            }
            if table.broken {
                self.rooms[Room::Op as usize] = Some(Box::new(Scene::decorated(Room::Op, seed)));
            }
            if table.task == Task::Inject {
                self.flawless = false;
            }
            self.drops = self
                .drops
                .saturating_add(u8::from(table.attached.is_some()));
            table.rest();
            self.click = None;
            self.last_pointer = None;
            self.announce("Werkzeug zurückgelegt. Erledigte Schritte bleiben.", 420);
        }
    }
    pub fn variant(&self) -> usize {
        if self.c.seed == 0 {
            return ((self.c.day - 1) * crate::career::PATIENTS_PER_DAY as i32 + self.c.cases) as usize;
        }
        12 + crate::shift::draw(self.c.seed, self.c.day, 41 + self.file(self.c.cases) as u32)
            % 60000
    }
    pub fn order(&self) -> Option<Task> {
        match self.queue_id(self.c.cases) {
            6 | 7 => Some(Task::Inject),
            8 | 9 => Some(Task::Cool),
            _ => None,
        }
    }
    pub fn primary(&self) -> Kind {
        if self.is_film(self.c.cases) {
            return Kind::Xray;
        }
        self.order().unwrap_or(Task::Probe).kind()
    }
    pub fn is_film(&self, slot: i32) -> bool {
        self.c.seed != 0 && matches!(self.queue_id(slot), 1 | 3 | 5 | 4)
    }
    pub fn special(&self) -> Option<Task> {
        match self.queue_id(self.c.cases) {
            10 | 11 => Some(Task::Seal),
            12 => Some(Task::Cool),
            13 => Some(Task::Inject),
            _ => None,
        }
    }
    pub fn name(&self, slot: i32) -> &'static str {
        QUEUE[self.identity(slot)].name
    }
    pub fn tomorrow(&self) -> Option<&'static str> {
        self.c.tomorrow.map(|v| QUEUE[v.person].name)
    }
    // Swap portraits if the returning patient was already in tonight's draw.
    pub fn identity(&self, slot: i32) -> usize {
        if self.c.seed == 0 {
            return self.queue_id(slot);
        }
        let file = self.file(slot);
        let scheduled = self.appointments();
        let offset = crate::shift::draw(self.c.seed, self.c.day, 301) % QUEUE.len();
        let portrait = |n: usize| {
            let id = if n < 3 {
                scheduled[n]
            } else {
                (0..QUEUE.len())
                    .filter(|i| !scheduled.contains(i))
                    .nth(n - 3)
                    .unwrap()
            };
            (id + offset) % QUEUE.len()
        };
        let id = portrait(file);
        match self.c.returning {
            Some(visitor) if file == 3 => visitor.person,
            Some(visitor) if id == visitor.person => portrait(3),
            _ => id,
        }
    }
    // One of the three slots contrasts with the other two. Keep the same
    // presentation across admission, examination and follow-up tasks.
    pub fn leg(&self) -> bool {
        if self.c.seed == 0 {
            return self.c.cases == 1;
        }
        let pick = crate::shift::draw(self.c.seed, self.c.day, 303) % 6;
        (self.file(self.c.cases) % 3 == pick % 3) ^ (pick >= 3)
    }
    pub fn patient(&self) -> Patient {
        let id = self.queue_id(self.c.cases);
        let mut case = QUEUE[id];
        if self.leg() {
            case.complaint = match id {
                5 => "Das Bein steht schief.",
                6 => "Mein Bein leuchtet im Dunkeln.",
                8 => "Zwei heiße Flecken am Bein.",
                9 => "Meine Socke glüht!",
                _ => case.complaint,
            };
        }
        let complaint = self.roll(0, &[80, 15, 5]);
        if complaint != 0 && id < 10 {
            let rare = complaint == 2;
            case.complaint = match (id, rare) {
                (6 | 7, false) => "Ich leuchte wie eine Lampe!",
                (6 | 7, true) => "Mein Schatten leuchtet!",
                (8 | 9, false) => "Zwei Punkte glühen!",
                (8 | 9, true) => "Zwei Funken im Schlafanzug!",
                (_, false) if case.shard => "Glasregen im Wintergarten.",
                (_, true) if case.shard => "Die Discokugel ist geplatzt.",
                (_, false) => "Ein Sturz, dann ein Knacks.",
                (_, true) => "Knacks beim Mondspaziergang.",
            };
        }
        match self.file(self.c.cases) {
            3 if let Some(visit) = self.c.returning => case.complaint = visit.case().1,
            crate::clinic::ECHO => case.complaint = "Das Fieber hat ein Echo!",
            crate::clinic::TRAUMA => case.complaint = "Glasregen im Spiegelkabinett.",
            _ => {}
        }
        let who = QUEUE[self.identity(self.c.cases)];
        Patient {
            name: who.name,
            age: who.age,
            ..case
        }
    }
    pub fn queue_id(&self, slot: i32) -> usize {
        if self.training() && slot == self.c.cases {
            match self.lesson {
                5 => return 6,
                7 => return 8,
                _ => {}
            }
        }
        if self.c.seed != 0 {
            let base = self.appointments();
            return match self.file(slot) {
                crate::clinic::ECHO => 12,
                crate::clinic::TRAUMA => 4,
                3 if let Some(visit) = self.c.returning => visit.case().0,
                3 => [8, 6, 9, 7]
                    .into_iter()
                    .find(|id| !base.contains(id))
                    .unwrap(),
                i => base[i],
            };
        }
        let order = [
            [0, 1, 2],
            [3, 4, 5],
            [4, 3, 2],
            [1, 0, 5],
            [3, 0, 2],
            [4, 1, 5],
        ];
        order[(self.c.day as usize - 1) % order.len()][slot.clamp(0, 2) as usize]
    }
    pub fn vip(&self) -> bool {
        self.file(self.c.cases) == 2
    }
    pub fn limit(&self) -> i32 {
        (if self.c.hard { 55 } else { 85 }) + if self.c.levels[0] >= 2 { 15 } else { 0 }
    }
    pub fn overtime(&self) -> bool {
        !self.training()
            && !(self.served && self.c.levels[0] >= 3)
            && self.seconds > self.limit() as f32
    }
    pub fn roll(&self, stream: u32, weights: &[u32]) -> usize {
        if self.c.seed == 0 {
            0
        } else {
            let id = self.file(self.c.cases) as i32;
            crate::shift::weighted(
                self.c.seed,
                self.c.day,
                id % 3,
                stream + 100 * (id / 3) as u32,
                weights,
            )
        }
    }
    fn program(&self) -> usize {
        if self.closure == Some(Task::Seal) || self.file(self.c.cases) == crate::clinic::ECHO {
            1
        } else {
            self.roll(2, &[50, 30, 20])
        }
    }
    pub fn rehab(&self) -> (&'static str, i32, i32) {
        [("Gruppe", 60, 32), ("Musik", 45, 19), ("Bewegung", 75, 40)][self.program()]
    }
    pub fn satisfaction_parts(&self) -> [i32; 5] {
        let comfort = if self.c.levels[0] > 0 { 5 } else { 0 };
        [
            74 - (100 - self.hp) / 2,
            if self.wrong {
                -18
            } else if self.hp == 100 {
                8
            } else {
                0
            },
            if self.overtime() { -12 } else { 0 },
            if self.bonus() > 0 { 6 } else { 0 },
            comfort
                + if self.served {
                    if self.c.care { 12 } else { 9 }
                } else {
                    0
                },
        ]
    }
    pub fn satisfaction(&self) -> i32 {
        if self.failed {
            return 0;
        }
        self.satisfaction_parts().iter().sum::<i32>().clamp(0, 100)
    }
    pub fn service_pay(&self) -> i32 {
        (if self.c.care { 6 } else { 16 }) + if self.c.levels[3] >= 1 { 6 } else { 0 }
    }
    fn award(&mut self, flag: u8, amount: i32) {
        if self.c.paid & flag != 0 {
            return;
        }
        self.c.premium(flag, amount);
        // Persist just the premium and its receipt, never an unfinished scan.
        if let Some(saved) = &mut self.checkpoint {
            saved.premium(flag, amount);
            if let Some(path) = &self.path {
                self.save_error = saved.save(path).is_err();
            }
        }
        self.reward = amount;
        self.reward_time = 1.6;
        self.effects.push((1222, 0.9));
    }
    pub fn bonus(&self) -> i32 {
        if self.c.paid & 1 != 0 { 12 } else { 0 }
    }
    pub fn bonus_status(&self) -> String {
        if self.bonus() > 0 {
            return "Bezahlt".into();
        }
        let id = self.goal_id();
        if !self.eligible() && !(id == 4 && !self.scanned && self.table.is_none()) {
            return "Verpasst".into();
        }
        let Some(t) = &self.table else {
            return "Offen".into();
        };
        match id {
            7 | 9 | 3 => format!(
                "{} / {} S",
                self.seconds as i32,
                if id == 3 { 40 } else { 25 }
            ),
            1 | 4 | 5 => format!("{}% stabil", self.hp),
            11..=14 => {
                if self.first_right.is_none() {
                    "0 / 1".into()
                } else {
                    "Verpasst".into()
                }
            }
            0 | 2 | 6 | 8 | 15 => format!(
                "{} / 2",
                if matches!(
                    (id, t.task),
                    (0, Task::Patch) | (2, Task::Extract) | (6 | 8 | 15, Task::Inject | Task::Cool)
                ) {
                    t.count()
                } else {
                    0
                }
            ),
            _ => "Aktiv".into(),
        }
    }
    pub fn role_pay(&self) -> i32 {
        if self.c.care {
            if self.hp >= 85 { 12 } else { 0 }
        } else {
            8 + self.c.admin.min(6)
        }
    }
    pub fn charges(&self) -> [(&'static str, i32); 9] {
        let mut lines = [
            ("Behandlung", self.base_fee(self.c.cases)),
            (
                "Klammernaht",
                if self.closure == Some(Task::Seal) && self.special() == Some(Task::Seal) {
                    24
                } else {
                    0
                },
            ),
            ("Stabilität", self.hp / 4),
            ("Dienstbonus", self.role_pay()),
            ("Rangzulage", self.c.rank_pay()),
            ("Meisterprüfung", if self.exam_won() { 65 } else { 0 }),
            ("VIP", if self.vip() { 52 } else { 0 }),
            ("Fehldiagnose", if self.wrong { -32 } else { 0 }),
            ("Überzeit", if self.overtime() { -25 } else { 0 }),
        ];
        if self.failed {
            lines.fill(("Übergabe", 0));
        }
        lines
    }
    pub fn fee(&self) -> i32 {
        self.charges().iter().map(|line| line.1).sum()
    }
    pub fn scan_cost(&self) -> i32 {
        if self.c.levels[1] == 3 && !self.c.examined {
            return 0;
        }
        (if self.c.hard { 20 } else { 12 }) - if self.c.levels[1] > 0 { 6 } else { 0 }
    }
    pub fn xray_cost(&self) -> i32 {
        self.scan_cost() + if self.c.levels[1] >= 2 { 0 } else { 6 }
    }
    fn begin(&mut self) {
        self.rooms = Default::default();
        self.overview = false;
        self.c = Career::new(self.pending_hard);
        self.inspected = None;
        self.reward_time = 0.;
        self.promotion = 0.;
        if self.pending_story {
            self.c.story = Some(Default::default());
            self.c.heat = 0;
        }
        if self.path.is_some() || self.pending_story {
            self.c.seed = crate::shift::new_seed();
        }
        self.page = Duty;
        self.save();
    }
    fn setup(&mut self, task: Task) {
        self.overview = false;
        let hard = self.c.hard || self.exam;
        let id = self.file(self.c.cases);
        let mut next = if task == Task::Extract && id == crate::clinic::TRAUMA {
            Table::trauma(self.variant(), hard)
        } else {
            Table::new(task, self.variant(), hard)
        };
        if task == Task::Press
            && let Some(previous) = self.table.as_ref().filter(|b| b.task == Task::Align)
        {
            next.seat_splint(previous.pos(), previous.rot());
        }
        let pack = self.c.packed().filter(|_| !self.training()).map(|l| l.kind);
        if task == Task::Probe
            && !self.training()
            && (self.c.seed != 0 || pack == Some(Supply::Film))
        {
            next.film = pack == Some(Supply::Film);
            next.quick_probe = true;
            if id == crate::clinic::ECHO {
                next.echo = Some(next.targets[1]);
            }
        }
        if task == Task::Cool {
            next.double_pack =
                self.c.assistant || self.survey.is_some() || pack == Some(Supply::Frost);
            if let Some(sites) = self.survey {
                next.targets = sites;
            }
        }
        next.chute = task == Task::Extract && self.c.levels[2] > 0;
        next.demonstrate = self.learned & (1 << task as u16) == 0;
        if matches!(task, Task::Seal | Task::Patch) {
            self.closure = Some(task);
        }
        self.table = Some(next);
        let glass = self.patient().shard;
        let priority = self.priority(task);
        let scan = self.roll(1, &[50, 30, 20]);
        let b = self.table.as_mut().unwrap();
        b.glass = glass;
        b.shadow = self.shadow;
        b.scan_offset = [0, -14, 14][scan];
        b.priority = priority.map(|right| usize::from((b.targets[1].x > b.targets[0].x) == right));
        b.guides = self.prefs.guides;
        self.page = Work;
        self.enter();
        if self.scene().is_some_and(|s| s.pos(task.kind()).is_none()) {
            self.table.as_mut().unwrap().disable();
        }
        self.last_pointer = None;
        self.accumulated = 0.;
        self.click = None;
    }
    fn start_station(&mut self) {
        let mut counter =
            crate::station::Counter::new(self.c.care, self.variant(), self.c.hard, self.training());
        // Match bedside and parcel requests to this case's follow-up program.
        match (self.c.care, self.program()) {
            (true, n @ 1..=2) => {
                let item = if n == 1 { Kind::Radio } else { Kind::Phone };
                if !counter.wishes.contains(&item) {
                    counter.wishes[0] = item;
                }
            }
            (false, 1) => counter.target = if self.c.hard { 7 } else { 5 },
            (false, 2) => counter.target = if self.c.hard { 10 } else { 8 },
            _ => {}
        }
        counter.level = self.c.levels[3];
        self.counter = Some(Box::new(counter));
    }
    fn discharge(&mut self, failed: bool) {
        self.overview = false;
        self.failed = failed;
        self.table = None;
        self.rooms[Room::Op as usize] = None;
        if self.shadow && !failed {
            self.settle(1);
            return;
        }
        self.page = if self.training() && self.lesson != 1 {
            Graduated
        } else if !failed && self.c.paid & 2 != 0 {
            self.served = true;
            Bill
        } else if !failed {
            self.start_station();
            Station
        } else {
            Bill
        };
        self.paused = false;
        self.sound = if failed { 125 } else { 880 };
        if !failed {
            self.announce(
                if self.lesson == 6 {
                    "Röntgenbild fertig. Die ganze Platte ist belichtet."
                } else if self.closure == Some(Task::Seal) {
                    "Alle drei Verschlüsse sitzen."
                } else if self.closure == Some(Task::Patch) && !self.patient().shard {
                    "Beide Wundstreifen sitzen. Zeit für die Station."
                } else if self.order().or(self.special()) == Some(Task::Inject) {
                    "Serum verabreicht. Das Leuchten klingt ab."
                } else if self.used == Some(Supply::Frost) {
                    "Frostkern verbraucht. Beide Stellen ohne Eisstopp gekühlt."
                } else if self.order().or(self.special()) == Some(Task::Cool) {
                    "Beide Stellen gekühlt. Auftrag erledigt."
                } else if self.patient().shard {
                    "Beide Pflaster sitzen. Der Fall ist versorgt."
                } else {
                    "Beide Stifte eingerastet. Die Schiene sitzt."
                },
                880,
            );
        }
    }
    pub fn clean(&self) -> bool {
        !self.wrong && self.hp >= 70 && !self.failed
    }

    fn goal_id(&self) -> usize {
        let id = self.queue_id(self.c.cases);
        if self.c.seed == 0 {
            return id;
        }
        let pool = match id {
            10 | 11 => [1, 3, 4, 10, 5, 1],
            12 => [8, 9, 10, 8, 9, 5],
            13 => [6, 7, 10, 6, 7, 5],
            0 | 2 | 4 => [0, 2, 4, 10, 11, 12],
            1 | 3 | 5 => [1, 3, 5, 10, 13, 14],
            6 | 7 => [6, 7, 10, 6, 7, 15],
            _ => [8, 9, 10, 8, 9, 15],
        };
        pool[self.roll(3, &[20, 15, 15, 10, 20, 20])]
    }
    pub fn goal_text(&self) -> &'static str {
        match self.goal_id() {
            6 => "Serum ohne Fehlgriff oder Ersatz",
            7 => "Spritze in höchstens 25 S",
            8 => "Kühlung ohne Ersatz",
            9 => "Kühlung in höchstens 25 S",
            10 => "Kein Gerät zerbrechen",
            11 => "Linken Splitter zuerst",
            12 => "Rechten Splitter zuerst",
            13 => "Linken Stift zuerst",
            14 => "Rechten Stift zuerst",
            15 => "Links durchgehend halten",
            0 => "Beide Pflaster im ersten Anlauf",
            1 => "Volle Stabilität erhalten",
            2 => "Keinen Splitter fallen lassen",
            3 => "In höchstens 40 Sekunden",
            4 => "Mit Befund und ohne Stoß",
            _ => "Mindestens 90% stabil",
        }
    }
    pub fn priority(&self, task: Task) -> Option<bool> {
        if self.training() || self.first_right.is_some() {
            return None;
        }
        match (task, self.goal_id()) {
            (Task::Extract, 11) | (Task::Press, 13) => Some(false),
            (Task::Extract, 12) | (Task::Press, 14) => Some(true),
            _ => None,
        }
    }
    fn eligible(&self) -> bool {
        match self.goal_id() {
            6 | 8 => self.flawless,
            15 => !self.interrupted,
            10 => !self.broke_item,
            11 | 13 => self.first_right != Some(true),
            12 | 14 => self.first_right != Some(false),
            7 | 9 => self.seconds <= 25.,
            0 => !self.retried_patch && self.closure != Some(Task::Seal),
            1 => self.hp == 100,
            2 => self.drops == 0,
            3 => self.seconds <= 40.,
            4 => self.scanned && self.hp == 100,
            _ => self.hp >= 90,
        }
    }

    /// The hover preview and the committed invoice use the same accounting rules.
    /// Rent and audit fines are posted separately at the end of the shift.
    pub fn invoice(&self, option: usize) -> Career {
        let mut out = self.c.clone();
        // Keep the reservation through checkpoint restarts and bill previews.
        // Removal commits atomically with the case, even after a later failure.
        if self.used.is_some()
            && let Some(i) = out.stock.packed.take()
        {
            out.stock.slots[i] = None;
        }
        if self.shadow && !self.failed {
            out.fulfill(MOB);
            out.cases += 1;
            out.paid = 0;
            out.mia_worked |= out.assistant;
            return out;
        }
        let vip = self.vip();
        let earned = self.fee();
        out.mia_worked |= out.assistant;
        out.receive(earned);
        if self.qualified(option) {
            out.progress.hits += 1;
            if out.progress.hits == 2 {
                out.progress.stars += 1;
                out.receive(GRANT);
            }
        }
        let clean = self.clean();
        if self.books_return(option) {
            out.tomorrow = Some(self.visit());
        }
        if clean {
            out.rep += if vip { 6 } else { 3 };
        } else {
            out.rep -= if self.failed { 16 } else { 6 };
            if vip {
                out.rep -= 6;
            }
            out.add_heat(if self.failed { 28 } else { 13 });
        }
        if self.satisfaction() < 70 || option == 3 {
            out.complaints += 1;
        }
        if !self.failed {
            if self.served {
                if out.care {
                    out.rep += 2;
                } else {
                    out.heat = (out.heat - 9).max(0);
                }
            }
            out.successes += 1;
            if out.care && clean {
                out.medical += 1;
            }
            if !out.care && option == 1 {
                out.admin += 1;
            }
            match option {
                4 if out.active(FUNDS) => out.fulfill(FUNDS),
                2 => {
                    let (_, amount, risk) = self.rehab();
                    out.receive(amount);
                    out.add_heat(risk);
                }
                3 => {
                    out.receive(95);
                    out.add_heat(51);
                    out.rep -= 4;
                }
                _ => out.heat = (out.heat - if out.levels[4] >= 1 { 10 } else { 5 }).max(0),
            }
        }
        out.rep = out.rep.clamp(0, 100);
        out.examined |= self.scanned;
        out.paid = 0;
        out.cases += 1;
        out
    }
    fn settle(&mut self, option: usize) {
        let old = self.c.rank();
        let complaints = self.c.complaints;
        let contract = if !self.failed && self.shadow {
            Some(MOB)
        } else if !self.failed && option == 4 && self.c.active(FUNDS) {
            Some(FUNDS)
        } else {
            None
        };
        let stars = self.c.progress.stars;
        self.c = self.invoice(option);
        self.shadow = false;
        self.page = Desk;
        if self.c.ending().is_some() {
            self.page = Ending;
        } else if self.c.day_complete() || self.c.rep == 0 {
            self.c.finish_day();
            self.page = if self.c.ending().is_some() {
                Ending
            } else {
                Report
            };
        }
        if self.training() {
            if self.c.cases == 2 {
                self.page = Ledger;
                self.announce("Letzter Schritt. Wähle einen Ausbau für die Klinik.", 910);
            } else {
                self.c.care = false;
                self.announce(
                    "Jetzt Verwaltung. Nimm Fall 2 auf, der Befund liegt vor.",
                    740,
                );
            }
            return;
        }
        self.save();
        if let Some(i) = contract {
            self.reward = crate::story::REWARD[i];
            self.reward_time = 2.;
            self.announce(
                if i == MOB {
                    "Ziel verstorben. Mafia-Auftrag erledigt. +15 Ruf."
                } else {
                    "Fälschung eingereicht. Kassenauftrag erledigt. +15 Ruf."
                },
                1222,
            );
        } else if self.c.progress.stars > stars {
            self.reward = GRANT;
            self.reward_time = 2.2;
            self.effects.push((1222, 1.));
            if self.c.rank() != old {
                self.promotion = 2.6;
            }
        } else if self.c.rank() != old {
            self.promotion = 2.6;
            self.announce(&format!("Befördert! Neuer Posten: {}", self.c.rank()), 910);
        } else if self.page == Desk && self.c.complaints > complaints {
            self.announce("Beschwerde! In der Kasse prüfen und klären.", 170);
        } else if option > 1 {
            self.announce("Zusatzhonorar verbucht. Die Kasse wird misstrauisch.", 230);
        } else if self.page == Report {
            self.announce(
                if self.c.fines > 0 {
                    "Prüfung abgeschlossen. Strafe abgezogen."
                } else {
                    "Letzter Fall abgerechnet. Schicht beendet."
                },
                660,
            );
        } else {
            self.announce("Entlassen. Der nächste Fall wartet.", 660);
        }
    }

    pub(crate) fn toggle_mia(&mut self) {
        if !self.c.can_hire() {
            self.announce("Erst nach zwei Karrierepunkten verfügbar.", 185);
            return;
        }
        self.c.assistant = !self.c.assistant;
        self.announce(
            if self.c.assistant {
                "Mia im Dienst. Eis bereit und ein Glasfehler pro Fall abgesichert."
            } else if self.c.mia_worked && self.c.levels[4] < 3 {
                "Mia hat schon geholfen. Ihr Lohn bleibt heute fällig."
            } else {
                "Mia ist abgemeldet. Heute fällt kein Zusatzlohn an."
            },
            420,
        );
        self.save();
    }

    pub(crate) fn buy_improvement(&mut self, index: usize) {
        let n = index + 1;
        let (name, price, _) = self.c.offer(n - 1);
        if price == 0 || self.c.cash < price || (self.training() && self.c.built()) {
            self.announce(
                if self.c.cash < price {
                    "Zu wenig Geld in der Kasse."
                } else {
                    "Ausbau abgeschlossen."
                },
                205,
            );
            return;
        }
        self.c.invest(price);
        if index == 5 {
            self.c.rack = true;
            self.save();
            self.announce(
                "Kühlregal montiert. Vier Fächer und längere Haltbarkeit.",
                1221,
            );
            return;
        }
        self.c.levels[n - 1] += 1;
        self.save();
        let msg = format!("{name} Stufe {}   /   -{price} $", self.c.levels[n - 1]);
        self.announce(
            if self.training() {
                "Investition verbucht. In der Kasse die Nacht abschließen."
            } else if n == 2 && self.c.levels[1] == 1 {
                "Echoambulanz eröffnet. Neuer Fall in der Fallwahl."
            } else if n == 3 && self.c.levels[2] == 1 {
                "Splitter-OP eröffnet. Sogablage montiert."
            } else {
                &msg
            },
            1221,
        );
    }

    pub fn escape(&mut self) {
        if self.settings {
            self.choose(9);
            return;
        }
        if self.help {
            self.choose(10);
            return;
        }
        self.release_input();
        self.notice_secs = 0.;
        if self.paused {
            self.paused = false;
            return;
        }
        if self.page == Tutorial {
            self.tutorial();
            return;
        }
        if self.page == Work && self.overview {
            self.overview = false;
            return;
        }
        if self.training() {
            self.lesson_start(0);
            return;
        }
        match self.page {
            Desk => self.paused = true,
            Build => self.page = Ledger,
            Market => self.page = Computer,
            Computer if self.pc.app.is_some() && !self.pc.minimized => {
                self.pc_choice(crate::pc::CLOSE)
            }
            Computer => {
                self.pc = Default::default();
                self.page = Desk
            }
            Shadow => self.page = Admission,
            Lobby | Office | Ledger | Projects | Storage => self.page = Desk,
            Admission => self.page = if self.from_lobby { Lobby } else { Desk },
            Diagnosis | Work | Station | Bill => {
                self.parked = Some(self.page);
                self.page = Desk;
                self.enter();
            }
            Title => {}
            Start => self.page = Title,
            _ => self.page = Start,
        }
    }
    // One dispatch path for mouse, keyboard and headless tests.
    pub fn choose(&mut self, n: usize) {
        if self.settings {
            match n {
                11..=16 => self.prefs.volume = (n - 11) as u8,
                1 => self.prefs.volume = (self.prefs.volume + 1) % 6,
                2 => self.prefs.fullscreen = !self.prefs.fullscreen,
                3 => self.prefs.guides = !self.prefs.guides,
                4 => self.prefs.zoom = !self.prefs.zoom,
                5 => self.prefs = Default::default(),
                9 => self.settings = false,
                _ => return,
            }
            if let Some(b) = self.table.as_mut() {
                b.guides = self.prefs.guides;
            }
            let path = self
                .path
                .as_deref()
                .or_else(|| self.suspended.as_ref()?.path.as_deref());
            self.options_error = !self.prefs.save(path);
            self.sound = 490;
            return;
        }
        if n == 9 && !self.help {
            self.stop_drag();
            self.settings = true;
            self.sound = 1013;
            return;
        }
        if n == 10 && !self.paused && matches!(self.page, Work | Station) {
            self.stop_drag();
            self.help = !self.help;
            self.demo_time = 0.;
            self.sound = 420;
            return;
        }
        if self.help {
            return;
        }
        if n == 5 && self.page == Start {
            self.tutorial();
            self.lesson_start(5);
            return;
        }
        if n == 7 && self.page == Work && !self.paused {
            self.stop_drag();
            if !self.overview && self.table.as_ref().is_some_and(|b| b.held()) {
                self.announce("Werkzeug erst loslassen, dann mit Tab in den OP.", 205);
                return;
            }
            self.overview = !self.overview;
            self.enter();
            self.last_pointer = None;
            self.click = None;
            self.notice_secs = 0.;
            self.sound = 1040;
            return;
        }
        if n == 8 && !self.paused {
            self.recover_tool();
            return;
        }
        if n == 0 || (self.page == Work && !self.paused) {
            return;
        }
        self.stop_drag();
        self.notice_secs = 0.;
        self.sound = 420;
        if self.paused && self.training() {
            match n {
                1 => self.paused = false,
                2 if self.page == Work => {
                    let task = self.table.as_ref().unwrap().task;
                    self.paused = false;
                    self.setup(task);
                }
                3 => self.lesson_start(0),
                4 => self.tutorial(),
                _ => {}
            }
            return;
        }
        if self.paused {
            match n {
                4 => self.tutorial(),
                1 => self.paused = false,
                2 if self.parked == Some(Work) => {
                    self.parked = None;
                    self.discharge(true);
                }
                3 => {
                    self.paused = false;
                    self.page = Start;
                    self.table = None;
                    self.counter = None;
                    self.parked = None;
                }
                _ => (),
            }
            return;
        }
        if let Some(page) = self.parked {
            if n == 1 {
                self.page = page;
                self.parked = None;
            }
            return;
        }
        if self.training() {
            match (self.page, n) {
                (Tutorial, 1..=7) => {
                    self.lesson_start(n);
                    return;
                }
                (Graduated, 1) => {
                    self.tutorial();
                    return;
                }
                (Graduated, 2) => {
                    self.lesson_start(0);
                    return;
                }
                (Duty, 2) | (Desk, 2..=4) | (Station, 2) | (Bill, 2 | 3) | (Admission, 2..=4) => {
                    self.announce("Im Tutorial folgst du dem markierten Eintrag.", 205);
                    return;
                }
                (Diagnosis, 1 | 2) if self.patient().shard != (n == 1) => {
                    self.announce(
                        if self.patient().shard {
                            "Zwei Einschlüsse bedeuten Fremdkörper. Versuch es noch mal."
                        } else {
                            "Unterbrochene Knochenlinie. Wähle Fraktur."
                        },
                        205,
                    );
                    return;
                }
                _ => {}
            }
        }
        match (self.page, n) {
            (Title, 1) => self.page = Start,
            (Title, 2) => self.choose(9),
            (Start, 6) => {
                self.pending_story = true;
                self.pending_hard = false;
                self.page = if self.checkpoint.is_some() {
                    Replace
                } else {
                    Letter
                };
            }
            (Letter, 1) => self.begin(),
            (Letter, 2) | (Ending, 1) => self.page = Start,
            (Start, 4) => self.tutorial(),
            (Start, 1 | 2) => {
                self.pending_story = false;
                self.pending_hard = n == 2;
                if self.checkpoint.is_some() {
                    self.page = Replace;
                } else {
                    self.begin();
                }
            }
            (Start, 3) => {
                if let Some(c) = self.checkpoint.clone() {
                    self.c = c;
                    self.page = if self.c.ending().is_some() {
                        Ending
                    } else if self.c.day_complete() || self.c.rep == 0 {
                        Report
                    } else if self.c.assigned {
                        Desk
                    } else {
                        Duty
                    };
                }
            }
            (Replace, 1) if self.pending_story => self.page = Letter,
            (Replace, 1) => self.begin(),
            (Replace, 2) => self.page = Start,
            (Duty, 1 | 2) => {
                self.c.care = n == 1;
                self.c.assigned = true;
                self.page = Desk;
                self.save();
            }
            (Lobby, 11..=16) if self.available(n as i32 - 11) => {
                let slot = n - 11;
                self.c.roster[self.c.cases as usize..=slot].rotate_right(1);
                self.save();
                self.choose(1);
                return;
            }
            (Desk | Lobby, 1) => {
                self.shadow = false;
                self.from_lobby = self.page == Lobby;
                self.shield = u8::from(self.c.levels[2] >= 2);
                self.survey = None;
                self.used = None;
                self.closure = None;
                self.hp = 100;
                self.seconds = 0.;
                self.wrong = false;
                self.retried_patch = false;
                self.drops = 0;
                self.failed = false;
                self.served = false;
                self.exam = false;
                self.express = false;
                self.delegated = false;
                self.scanned = false;
                self.flawless = true;
                self.broke_item = false;
                self.interrupted = false;
                self.first_right = None;
                self.xray = false;
                if self.training() && self.c.cases == 1 {
                    self.scanned = true;
                    self.page = Diagnosis;
                } else {
                    self.page = Admission;
                }
            }
            (Desk, 6) if !self.training() => self.page = Projects,
            (Projects, 4) => self.page = Desk,
            (Projects, 1..=3) => {
                let i = n - 1;
                let (name, stars, cost, _) = PROJECTS[i];
                if self.c.can_install(i) {
                    self.c.invest(cost);
                    self.c.progress.installed |= 1 << i;
                    self.save();
                    self.announce(
                        &format!("{name} eingebaut. Ab dem nächsten Fall verfügbar."),
                        1222,
                    );
                } else if self.c.progress.has(i) {
                    self.announce("Bereits in Betrieb.", 420);
                } else if self.c.progress.stars < stars {
                    self.announce("Für jeden erfüllten Nachtauftrag gibt es einen Stern.", 490);
                } else {
                    self.announce(&format!("Es fehlen noch {} $.", cost - self.c.cash), 490);
                }
            }
            (Desk, 20) if !self.training() => self.open_storage(),
            (Storage, 4) => self.page = Desk,
            (Storage, 21) => self.inspect_action(),
            (Storage, 22) => {
                self.page = Computer;
                self.pc = Default::default();
            }
            (Storage, 23) => {
                self.page = Lobby;
            }
            (Desk, 5) if !self.training() => {
                self.pc = Default::default();
                self.page = Computer
            }
            (Computer, 20..=59) => self.pc_choice(n),
            (Computer, 1) if self.c.story.is_some() => {
                self.pc = Default::default();
                self.page = Market
            }
            (Computer, 2) => self.page = Desk,
            (Computer, 3)
                if self.c.levels[4] > 0
                    && self.c.cash >= 35
                    && self.c.heat > 0
                    && self.c.story.as_ref().is_some_and(|s| !s.cover) =>
            {
                self.c.story.as_mut().unwrap().cover = true;
                self.c.invest(35);
                self.c.heat = (self.c.heat - 15).max(0);
                self.save();
                self.announce("Revision bezahlt. Verdacht gesenkt.", 740);
            }
            (Market, 1 | 2) => {
                let i = n - 1;
                if self.c.target(i) < self.c.cases {
                    self.announce("Dieser Fall ist bereits abgeschlossen.", 205);
                } else if let Some(story) = &mut self.c.story {
                    story.accepted |= 1 << i;
                    self.save();
                    self.announce("Auftrag notiert. Im Büro den nächsten Fall öffnen.", 740);
                }
            }
            (Market, 3) => self.page = Computer,
            (Desk, 4) => self.page = Ledger,
            (Ledger, 5) if !self.training() => self.page = Build,
            (Build, 6) => self.page = Ledger,
            (Build, 1..=5) | (Ledger, 1 | 2) => self.buy_improvement(n - 1),
            (Ledger, 3) if self.c.complaints > 0 && self.c.cash >= self.c.refund_cost() => {
                self.c.refund();
                self.save();
                self.announce("Erstattung verbucht. Eine Beschwerde ist geklärt.", 740);
            }
            (Ledger, 4) if self.training() => {
                if self.c.built() {
                    self.c.finish_day();
                    self.page = Report;
                } else {
                    self.announce("Probiere zuerst einen der beiden Ausbauten aus.", 205);
                }
            }
            (Ledger, 4) => self.page = Desk,
            (Desk, 2) => {
                self.office_choice = 0;
                self.page = Office;
            }
            (Desk, 3) => {
                self.page = Lobby;
                self.sound = 1040;
            }
            (Lobby, 2) | (Admission, 4) => {
                self.page = Desk;
                self.sound = 1040;
            }
            (Office, 1 | 3) if self.office_choice != 0 && self.office_choice != n => return,
            (Office, 1 | 3)
                if self.scene().is_some_and(|s| {
                    s.pos(if n == 1 { Kind::Phone } else { Kind::Badge })
                        .is_none()
                }) =>
            {
                self.announce("Gegenstand kaputt. Zurück ins Büro und R drücken.", 205);
            }
            (Office, 1) => {
                if self.c.embargo {
                    self.announce("Polizei ermittelt. Heute kein Markenverkauf.", 205);
                } else if self.c.deal {
                    self.announce("Die Marken sind verkauft. Morgen kommt Nachschub.", 205);
                } else {
                    self.c.trade();
                    if self.c.ending().is_some() {
                        self.page = Ending;
                    }
                    self.save();
                    self.announce(
                        "Marken verkauft. Bei einer Strafe sperrt die Polizei den Handel.",
                        215,
                    );
                }
            }
            (Office, 3) => self.toggle_mia(),
            (Office, 4) => {
                self.office_choice = 0;
                self.page = Desk;
            }
            (Admission, 7) if self.c.progress.has(PRECISION) => {
                self.exam = !self.exam;
                self.announce(
                    if self.exam {
                        "Meisterprüfung aktiv. Korrekt, 90% stabil und unter 45 s für +65 $."
                    } else {
                        "Normaler Fall. Kein Zeitbonus."
                    },
                    910,
                );
            }
            (Admission, 6) if self.c.progress.has(EXPRESS) && self.order().is_none() => {
                let cost = self.express_cost();
                if self.c.cash < cost {
                    self.announce("Zu wenig Geld. Gerät selbst benutzen.", 205);
                } else {
                    self.c.spend(cost);
                    self.scanned = true;
                    self.express = true;
                    self.xray = self.is_film(self.c.cases);
                    self.rooms[Room::Op as usize] = None;
                    self.page = Diagnosis;
                    self.announce(
                        "Eillabor fertig. Befund prüfen und Behandlung auswählen.",
                        860,
                    );
                }
            }
            (Admission, 5) if self.c.active(MOB) => {
                if self.scene().is_some_and(|s| s.pos(Kind::Syringe).is_none()) {
                    self.announce("Spritze zerbrochen. Mit R die Ablage erneuern.", 205);
                } else {
                    self.page = Shadow;
                }
            }
            (Shadow, 1) if self.c.active(MOB) => {
                self.shadow = true;
                self.setup(Task::Inject);
            }
            (Shadow, 2) => self.page = Admission,
            (Admission, 1 | 2) if self.is_film(self.c.cases) => {
                self.announce("Spezialfall. Röntgengerät wählen.", 205)
            }
            (Admission, 3) if !self.is_film(self.c.cases) => {
                self.announce("Kein Röntgenauftrag. Nutze das markierte Gerät.", 205)
            }
            (Admission, 2) if self.special().is_some() => {
                self.announce("Zuerst mit der Sonde mindestens ein Signal prüfen.", 205)
            }
            (Admission, 1..=3) if self.order().is_some() => {
                let task = self.order().unwrap();
                if n != 1 {
                    self.announce("Markiertes Gerät anklicken.", 205);
                } else if self.scene().is_some_and(|s| s.pos(task.kind()).is_none()) {
                    self.announce("Gerät kaputt. R für Ersatz drücken.", 205);
                } else {
                    self.setup(task);
                }
            }
            (Admission, 3) => {
                if self.scene().is_some_and(|s| s.pos(Kind::Xray).is_none()) {
                    self.announce("Röntgengerät kaputt. R für Ersatz drücken.", 205);
                } else {
                    self.c.spend(self.xray_cost());
                    self.scanned = true;
                    self.xray = true;
                    self.setup(Task::Xray);
                }
            }
            (Admission, 1) if self.scene().is_some_and(|s| s.pos(Kind::Scanner).is_none()) => {
                self.announce("Die Sonde ist kaputt. Mit R holst du Ersatz.", 205);
            }
            (Admission, 1) => {
                self.c.spend(self.scan_cost());
                self.scanned = true;
                self.setup(Task::Probe);
            }
            (Admission, 2) => self.page = Diagnosis,
            (Diagnosis, 2) if self.special() == Some(Task::Seal) => self.setup(Task::Patch),
            (Diagnosis, 1 | 2) if self.special().is_some() => {
                let task = self.special().unwrap();
                if (n == 2) != (task == Task::Inject) {
                    self.announce("Lies den Farbbefund noch einmal. Keine Kosten.", 205);
                } else {
                    self.setup(task);
                }
            }
            (Diagnosis, 1 | 2) => {
                self.wrong = self.patient().shard != (n == 1);
                if self.wrong {
                    self.hp -= if self.c.hard { 38 } else { 22 };
                    self.announce("Fehldiagnose! Oberarzt korrigiert den Eingriff. -32 $", 150);
                }
                self.setup(if self.patient().shard {
                    Task::Extract
                } else {
                    Task::Align
                });
            }
            (Station, 3) if self.c.progress.has(COURIER) && !self.served => {
                if self.c.cash < DELIVERY {
                    self.announce("Zu wenig Geld für den Botendienst.", 205);
                } else {
                    self.served = true;
                    self.delegated = true;
                    self.c.spend(DELIVERY);
                    self.counter = None;
                    self.page = Bill;
                    self.announce(
                        "Bote bezahlt. Stationsvorteil bleibt, Prämie entfällt.",
                        740,
                    );
                }
            }
            (Station, 1 | 2) => {
                if n == 1 && !self.counter.as_ref().is_some_and(|s| s.ready()) {
                    self.announce("Auftrag noch offen. Passende Dinge rechts ablegen.", 205);
                    return;
                }
                self.served |= n == 1;
                self.counter = None;
                self.page = Bill;
            }
            (Report, 1) if self.training() => self.page = Graduated,
            (Bill, 4) if !self.failed && self.c.active(FUNDS) => self.settle(4),
            (Bill, 1..=3) if n == 1 || !self.failed => self.settle(n),
            (Report, 1) if self.c.lost() => {
                self.page = Start;
            }
            (Report, 4) if !self.training() && self.c.repayment() > 0 => {
                let amount = self.c.repayment();
                self.c.cash -= amount;
                self.c.story.as_mut().unwrap().debt -= amount;
                self.c.progress.extra += amount;
                if self.c.ending().is_some() {
                    self.page = Ending;
                }
                self.save();
                self.announce(
                    &format!("Sondertilgung verbucht. Schulden um {amount} € gesenkt."),
                    1222,
                );
            }
            (Report, 1..=3) if !self.training() && !self.c.lost() => {
                self.c.next_day();
                self.inspected = None;
                if self.c.seed == 0 && self.path.is_some() {
                    self.c.seed = crate::shift::new_seed();
                }
                self.rooms = Default::default();
                self.c.assigned = n != 3;
                self.page = if n == 3 { Duty } else { Desk };
                self.save();
                if n == 1 {
                    self.choose(if self.c.returning.is_some() { 3 } else { 1 });
                }
            }
            _ => (),
        }
        self.enter();
    }

    pub fn tick(&mut self, dt: f32, hand: Hand) {
        #[cfg(debug_assertions)]
        {
            self.sync_debug_free();
            if self.debug.active {
                if self.free_room() && !self.settings && !self.help && !self.paused {
                    self.play_room(dt, hand);
                }
                return;
            }
        }
        if self.help {
            self.demo_time = (self.demo_time + dt).rem_euclid(10.);
            return;
        }
        if self.paused || self.settings {
            return;
        }
        self.notice_secs = (self.notice_secs - dt).max(0.);
        self.reward_time = (self.reward_time - dt).max(0.);
        self.promotion = (self.promotion - dt).max(0.);
        if self.page == Storage {
            self.storage_step(dt, hand);
            return;
        }
        if self.page == Station
            && let Some(counter) = self.counter.as_mut()
        {
            if self.served {
                counter.update(dt, Hand::default());
                return;
            }
            if let Some(cue) = counter.update(dt, hand) {
                self.effects.push(cue);
            }
            if counter.ready() {
                self.served = true;
                self.award(2, self.service_pay());
            }
            return;
        }
        if self.parked.is_some() {
            return;
        }
        if self.free_room() {
            self.play_room(dt, hand);
            return;
        }
        if self.page != Work {
            return;
        }
        if hand.clicked {
            self.click = Some(hand.cursor);
        }
        #[cfg(debug_assertions)]
        let physics_dt = if self.debug.slow_mo { dt * 0.2 } else { dt };
        #[cfg(not(debug_assertions))]
        let physics_dt = dt;
        self.accumulated += physics_dt.min(0.10);
        while self.accumulated >= DT && self.page == Work {
            self.accumulated -= DT;
            let mut input = hand;
            if let Some(p) = self.click.take() {
                input.clicked = true;
                input.cursor = p;
                self.last_pointer = Some(p);
            } else {
                input.clicked = false;
                // Spread a cursor sample over all physics steps of this frame.
                if hand.down
                    && let Some(prev) = self.last_pointer
                {
                    let steps = (self.accumulated / DT).floor() + 1.;
                    input.cursor = prev.lerp(hand.cursor, 1. / steps);
                }
                self.last_pointer = hand.down.then_some(input.cursor);
            }
            let training = self.training();
            let t = self.table.as_mut().unwrap();
            if t.started && !t.broken && !training {
                self.seconds += DT;
            }
            let task = t.task;
            let held = t.held();
            let carried = t.attached.is_some();
            let event = t.step(input);
            if matches!(event, Event::Good | Event::Done)
                && task == Task::Cool
                && t.double_pack
                && !self.c.assistant
                && self.survey.is_none()
                && !training
            {
                self.used = Some(Supply::Frost);
            }
            if matches!(event, Event::Good | Event::Done) {
                self.learned |= 1 << task as u16;
                t.demonstrate = false;
            }
            if let Some((_, time, power)) = t.impact
                && time == t.elapsed
                && !matches!(event, Event::Hit | Event::Broken)
            {
                self.effects.push((task.kind().sound(false), power * 0.8));
            }
            if matches!(task, Task::Press | Task::Extract)
                && self.first_right.is_none()
                && t.count() == 1
            {
                let i = usize::from(t.completed[1]);
                self.first_right = Some(t.targets[i].x > t.targets[1 - i].x);
            }
            if held
                && !t.held()
                && matches!(task, Task::Cool | Task::Inject)
                && event != Event::Done
            {
                self.interrupted = true;
            }
            let slipped = carried
                && t.attached.is_none()
                && matches!(event, Event::Hit | Event::Slip | Event::Dropped);
            self.drops = self.drops.saturating_add(u8::from(slipped));
            if !held && t.held() {
                self.sound = 490;
                self.notice_secs = 0.;
            }
            match event {
                Event::WrongPort => {
                    self.flawless = false;
                    self.announce(
                        if self.shadow {
                            "Auf den violetten Ring ziehen. Dann rechts halten."
                        } else {
                            "Erst zum markierten Ring ziehen. Dann rechts halten."
                        },
                        205,
                    );
                }
                Event::Pump => {
                    self.notice_secs = 0.;
                    self.sound = if t.count() == 0 { 1201 } else { 1202 };
                }
                Event::Recharged => {
                    self.announce("Kühlpack wieder kalt. Zur zweiten Stelle ziehen.", 1203)
                }
                Event::Sweep => self.sound = 1204 + (t.progress * 5.) as u16,
                Event::Broken => {
                    self.drops = self.drops.saturating_add(u8::from(carried));
                    if let Some(scene) = self.rooms[Room::Op as usize].as_mut() {
                        scene.break_tool(task.kind());
                    }
                    self.breakage(task.kind().label(), 1);
                    self.effects.push((task.kind().sound(true), 1.));
                }
                Event::Hit if training => self.announce(
                    if slipped {
                        "Zu schnell! Verlorenen Splitter erneut greifen."
                    } else if task == Task::Press {
                        "Zu hart! Die Presse langsam nach unten schieben."
                    } else {
                        "Zu schnell. Weiche roten Stoppern aus und zieh langsam."
                    },
                    135,
                ),
                Event::MissedGrip => {
                    self.announce(
                        "Daneben. Greife das gelb markierte Werkzeug mit links.",
                        205,
                    );
                    self.notice_secs = 1.6;
                }
                Event::OffTarget if task == Task::Seal => self.announce(
                    "Zu früh gelöst. Oben neu greifen, im grünen Schloss lösen.",
                    205,
                ),
                Event::OffTarget => {
                    self.retried_patch = true;
                    self.announce("Noch offen. Erst bei grünem Haken links loslassen.", 205)
                }
                Event::Caught => {
                    self.sound = 570;
                    self.notice_secs = 0.;
                }
                Event::Dropped => self.announce(
                    if self.c.assistant && self.drops == 1 {
                        "Mia schützt die Wunde. Glas erneut greifen."
                    } else if self.c.seed != 0 {
                        "Glas verloren. Erneut greifen, danach ist eine Naht nötig."
                    } else {
                        "Zu früh gelöst. Rechts erneut greifen oder mit R zurückholen."
                    },
                    205,
                ),
                Event::Hit if self.shield > 0 => {
                    self.shield -= 1;
                    self.announce("Stoßschutz verbraucht. Keine Stabilität verloren.", 740);
                }
                Event::Hit => {
                    let mut loss = if self.c.hard || self.exam { 22 } else { 14 };
                    if self.scanned && task != Task::Probe {
                        loss -= 4;
                    }
                    if self.patient().sensitive {
                        loss += 5;
                    }
                    if self.c.assistant {
                        loss -= 5;
                    }
                    if self.c.care {
                        loss -= 3 + self.c.medical.min(6);
                    }
                    self.hp = (self.hp - loss.max(3)).max(0);
                    let cause = if slipped {
                        "Splitter verloren! Langsamer ziehen."
                    } else if task == Task::Press {
                        "Zu hart gedrückt!"
                    } else {
                        "Harter Stoß am Stopper!"
                    };
                    self.announce(&format!("{cause} Stabilität -{}", loss.max(3)), 135);
                    if self.hp == 0 {
                        self.discharge(true);
                    }
                }
                Event::Slip => self.announce("Griff verloren. Langsamer ziehen.", 205),
                Event::Good => {
                    self.notice_secs = 0.;
                    self.sound = match task {
                        Task::Seal => {
                            if t.stitches == 1 {
                                740
                            } else {
                                830
                            }
                        }
                        Task::Probe => 1203,
                        Task::Inject => 1200,
                        Task::Cool => 1203,
                        Task::Press => 620,
                        Task::Patch => 630,
                        _ => 740,
                    };
                }
                Event::Done => match task {
                    Task::Xray if training => self.discharge(false),
                    Task::Xray | Task::Probe => {
                        if task == Task::Probe && t.quick_probe && t.count() == 2 {
                            if t.film {
                                self.used = Some(Supply::Film);
                            }
                            self.survey = Some(t.targets);
                            self.shield += 1;
                        }
                        self.rooms[Room::Op as usize] = None;
                        self.enter();
                        self.page = Diagnosis;
                        self.table = None;
                        self.announce(
                            if self.xray {
                                "Röntgenbild fertig. Jetzt den Befund zuordnen."
                            } else if self.used == Some(Supply::Film) {
                                "Echo-Film verbraucht. Doppelbefund und ein Stoßschutz."
                            } else if self.survey.is_some() {
                                "Beide Signale erfasst. Ein Stoß ist jetzt abgesichert."
                            } else if !training && self.c.seed != 0 {
                                "Kurzbefund. Kein zusätzlicher Stoßschutz."
                            } else {
                                "Beide Messungen fertig. Lies jetzt den Befund."
                            },
                            860,
                        );
                    }
                    Task::Extract => {
                        if self.c.seed != 0 && self.drops > u8::from(self.c.assistant) {
                            self.setup(Task::Seal);
                            self.announce(
                                "Komplikation nach Glasverlust. Drei Verschlüsse setzen.",
                                620,
                            );
                        } else {
                            self.setup(Task::Patch);
                            self.announce(
                                "Beide Splitter entfernt. Zwei Pflaster fehlen noch.",
                                860,
                            );
                        }
                    }
                    Task::Align => {
                        self.setup(Task::Press);
                        self.announce(
                            "Deine Schiene sitzt. Beide Stifte von oben eindrücken.",
                            730,
                        );
                    }
                    _ => self.discharge(false),
                },
                Event::None => (),
            }
            if !training
                && !self.shadow
                && !self.failed
                && self.bonus() == 0
                && (event == Event::Done || self.first_right.is_some())
            {
                let due = match self.goal_id() {
                    11..=14 => self.first_right.is_some(),
                    2 => task == Task::Extract && event == Event::Done,
                    _ => self.page == Station || self.page == Bill,
                };
                if due && self.eligible() {
                    self.award(1, 12);
                }
            }
        }
    }
}
