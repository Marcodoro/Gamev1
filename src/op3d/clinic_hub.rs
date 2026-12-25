//! Resident cutaway floor. Only the admission and signed invoice cross the scene boundary.
use super::{
    CHARCOAL, Game, Mode, OpCamera, Rig, Room3d, TEAL, Workspace, camera, cases, fx,
    patient::Motion, patients::{self, CharacterProfile},
};
use bevy::{prelude::*, ui::DeprecatedInteraction as Interaction};
use std::fmt::Write;
use super::{chart, procedure::{ComplicationState, ProcedureSummary}};

const PATCH_DEDUCTION: i32 = 6;
const PATCH_SUSPICION: i32 = 1;
const ABORT_SUSPICION: i32 = 4;

const TRAUMA_MAX: i32 = 12;
const TRAUMA_PER_RISK: i32 = 4;

pub(super) use crate::career::PATIENTS_PER_DAY;

#[path="day_overview.rs"]
pub(super) mod day_overview;

// SCALABILITY: day length is independent of the number of waiting chairs.
// The HUD mirrors the career's signed data, never a second running ledger.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct DayCycleState {
    day_number: u32,
    patients_completed_today: u32,
    totals: crate::career::DailyTotals,
    survival: crate::economy::Survival,
}
impl DayCycleState {
    fn read(c: &crate::career::Career) -> Self {
        Self { day_number: c.day as u32, patients_completed_today: c.cases as u32, totals: c.daily, survival: c.survival }
    }
    fn complete(self) -> bool { self.patients_completed_today >= PATIENTS_PER_DAY }
}

// SCALABILITY: one signed receipt posts character terms and the whole procedure.
// At quota the same boundary closes the ledger once. F9 and previews never post.
pub(super) fn resolve_procedure_outcome(case:&mut cases::Case, c:&mut crate::career::Career, fees:chart::Fees) -> bool {
    if !case.done() || !case.exam.submitted || case.practice || case.record.receipt.is_some() || c.day_complete() || c.survival.shutdown.is_some() {
        return false;
    }
    c.begin_survival();
    if c.survival.shutdown.is_some() { return false; }
    case.plan.summary.modifiers = c.survival.owned_upgrades.modifiers();
    let (invoice,rep) = case.report(fees);
    let cash = c.cash;
    let heat = c.heat;
    invoice.post(c);
    c.check_license();
    let ledger = &mut c.survival.ledger;
    ledger.gross += invoice.payout;
    ledger.tools += invoice.supplies - invoice.lines.sutures;
    ledger.sutures += invoice.lines.sutures;
    ledger.suture_pairs += invoice.lines.suture_pairs;
    case.record.reputation = c.adjust_reputation(rep);
    case.record.suspicion = c.heat-heat;
    case.record.receipt = Some(invoice);
    let notes = invoice.shortcuts;
    let d = &mut c.daily;
    // Drawer purchases post when paid and already survive checkpoint reload.
    d.daily_cash_delta += c.cash - cash;
    d.daily_suspicion_delta += c.heat - heat;
    d.daily_shortcuts_taken += u32::from(notes.early()) + u32::from(notes.office_prep)
        + notes.dirty_count() as u32 + case.plan.spec.steps.iter().filter(|s|s.skipped).count() as u32;
    d.daily_complications_count += case.plan.summary.complications.len() as u32;
    c.close_clinic_day();
    true
}


// SCALABILITY (Stage 3 Stock-Pricing): this is a pure material quote.
// Consume physical suture stock for these pairs at signed posting above,
// replacing the corresponding cash charge without mutating stock on preview.
fn material_cost(summary: &ProcedureSummary) -> i32 {
    summary.suture_pairs as i32 * summary.modifiers.thread_price()
}

pub(super) fn score_procedure(mut bill: chart::Invoice, summary: &ProcedureSummary) -> chart::Invoice {
    let notes = summary.shortcuts;
    bill.shortcuts = notes;
    if let Some(result) = notes.closure.filter(|r| r.early()) {
        bill.payout = (bill.payout - chart::EARLY_CLOSE_DEDUCTION).max(0);
        bill.risk += result.shortcut_suspicion;
    }
    for record in &summary.complications {
        match (record.hazard.kind, record.state) {
            (cases::HazardKind::MajorVessel { .. }, ComplicationState::Repaired) => {
                bill.payout = (bill.payout - PATCH_DEDUCTION).max(0);
                bill.risk += PATCH_SUSPICION;
                bill.lines.complication = Some(record.hazard.patched_note);
            }
            (_, ComplicationState::Aborted) => {
                bill.payout = 0;
                bill.risk += ABORT_SUSPICION;
                bill.complaint = true;
                bill.lines.complication = Some(record.hazard.aborted_note);
            }
            (_, ComplicationState::Active) => {}
        }
    }
    let trauma = (summary.cut.trauma.round() as i32).clamp(0, TRAUMA_MAX);
    bill.lines.trauma = trauma;
    bill.lines.fees = summary.fees;
    bill.lines.suture_pairs = summary.suture_pairs;
    bill.lines.sutures = material_cost(summary);
    bill.lines.mistakes = summary.cut.mistakes;
    bill.payout = (bill.payout - trauma).max(0);
    bill.risk += (trauma + TRAUMA_PER_RISK - 1) / TRAUMA_PER_RISK;
    bill.supplies = (bill.supplies - chart::DRAWER_SAVING * notes.dirty_count()).max(0) + summary.fees + bill.lines.sutures;
    bill.risk += chart::DRAWER_SUSPICION * notes.dirty_count()
        + chart::OFFICE_PREP_SUSPICION * i32::from(notes.office_prep);
    bill
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Waiting,
    Exam,
    Op,
    Expansion,
}

struct ClinicRoomSlot {
    id: usize,
    label: &'static str,
    kind: Kind,
    unlocked: bool,
    tier: u8,
    bounds: Rect,
    door: Vec2,
    seats: &'static [Vec2],
}

const SEATS: &[Vec2] = &[
    Vec2::new(-4.75, 2.1),
    Vec2::new(-3.55, 2.1),
    Vec2::new(-2.35, 2.1),
];
fn floor_plan() -> [ClinicRoomSlot; 5] {
    use Kind::*;
    let bay = |id, label, kind, bounds: Rect, door_x| ClinicRoomSlot {
        id,
        label,
        kind,
        bounds,
        door: vec2(door_x, bounds.max.y),
        unlocked: kind != Expansion,
        tier: u8::from(kind != Expansion),
        seats: if kind == Waiting { SEATS } else { &[] },
    };
    [
        bay(0, "WAITING", Waiting, Rect::new(-6., 1., 2.8, 4.), 0.),
        bay(
            1,
            "EXAM / OFFICE",
            Exam,
            Rect::new(-6., -4., -1.6, 0.),
            -2.85,
        ),
        bay(2, "OP ROOM", Op, Rect::new(-1.6, -4., 2.8, 0.), -0.4),
        bay(
            3,
            "IMAGING WING",
            Expansion,
            Rect::new(2.8, -4., 6., 0.),
            4.4,
        ),
        bay(
            4,
            "RECOVERY WARD",
            Expansion,
            Rect::new(2.8, 1., 6., 4.),
            4.4,
        ),
    ]
}

#[derive(Clone, Copy)]
struct PatientQueueEntry {
    seed: u64,
    character: CharacterProfile,
    seat: usize,
    def: &'static cases::CaseDef,
    name: (&'static str, &'static str),
    order: u64,
}

impl PatientQueueEntry {
    fn new(seed: u64, seat: usize, order: u64) -> Self {
        let chart = super::chart::PatientChart::new(seed);
        Self {
            seed,
            seat,
            order,
            character: patients::seeded(seed),
            def: cases::select(seed, chart.age).0,
            name: chart.name,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Seat(usize),
    Room(usize),
    Next,
    Exam,
    Op,
    Menu,
}

#[derive(Resource)]
pub(super) struct ClinicState {
    cash: i32,
    suspicion: i32,
    day: DayCycleState,
    pub start_requested: bool,
    pub purchase_requested: Option<&'static str>,
    cases_completed: i32,
    rooms: [ClinicRoomSlot; 5],
    queue: [Option<PatientQueueEntry>; SEATS.len()],
    active_patient: Option<PatientQueueEntry>,
    session: Option<(bool, bool, u32, i32)>,
    pub pending: Option<Target>,
    notice: String,
    remaining: f32,
    revision: usize,
}

impl Default for ClinicState {
    fn default() -> Self {
        Self {
            cash: 0,
            suspicion: 0,
            day: DayCycleState {day_number:1,patients_completed_today:0,totals:default(),survival:default()},
            start_requested: false,
            purchase_requested: None,
            cases_completed: 0,
            rooms: floor_plan(),
            queue: [None; SEATS.len()],
            active_patient: None,
            session: None,
            pending: None,
            notice: String::with_capacity(96),
            remaining: 0.,
            revision: 0,
        }
    }
}

impl ClinicState {

    pub fn settle(&mut self, work: &mut Workspace, game: &mut Game) {
        if work.test_cash.is_some() || work.case.record.receipt.is_some() { return; }
        work.settle(game);
        if work.case.record.receipt.is_some() {
            let c = work.career(game);
            (self.cash, self.suspicion) = (c.cash, c.heat);
            self.day = DayCycleState::read(c);
        }
    }

    pub fn day_complete(&self) -> bool {
        self.day.complete() || self.day.survival.shutdown.is_some()
    }

    pub fn sync_balance(&mut self, c: &crate::career::Career) {
        self.cash = c.cash;
        self.suspicion = c.heat;
        self.day = DayCycleState::read(c);
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn buy(&mut self, id:&str, work:&mut Workspace, game:&mut Game) -> bool {
        if work.test_cash.is_some() || !self.day_complete() { return false; }
        let c = work.preview.as_mut().unwrap_or(&mut game.c);
        if !c.buy_upgrade(id) { return false; }
        self.sync_balance(c);
        if work.preview.is_none() { game.save(); }
        true
    }

    pub fn start_day(&mut self, work:&mut Workspace,game:&mut Game) {
        if !self.day_complete() || work.test_cash.is_some() { return; }
        if self.day.survival.shutdown.is_some() {
            work.new_clinic(game);
            *self = Self::default();
            self.arrive(work,game);
            return;
        }
        work.return_kit();
        work.advance_day(game);
        let seed=cases::admission(work.career(game));
        Self::load(work,PatientQueueEntry::new(seed,0,0));
        *self=Self::default();
        self.arrive(work,game);
    }

    // Reserve a different profile for every visible chair and the person who
    // just left. Choosing a seat manually must never silently recast another.
    fn admit(&self, seed:u64, seat:usize, order:u64, previous:Option<CharacterProfile>) -> PatientQueueEntry {
        let eligible = |p:CharacterProfile| previous.is_none_or(|last|last.id != p.id);
        let mut entry = PatientQueueEntry::new(seed,seat,order);
        entry.character = patients::pick(seed, |p| eligible(p)
            && self.queue.iter().flatten().all(|q|q.character.id != p.id));
        if !eligible(entry.character) {
            entry.character = patients::pick(seed,eligible);
        }
        entry
    }

    fn next(&self) -> Option<PatientQueueEntry> {
        self.queue.iter().flatten().min_by_key(|e| e.order).copied()
    }
    // Only choose among new charts. A seated or active patient's seed never changes.
    fn refill(&self, seed: u64, def: &cases::CaseDef) -> u64 {
        let mut next = cases::refill(seed, def);
        // Keep the presentation in rotation while avoiding lookalikes on adjacent seats.
        for _ in 0..16 {
            let build = super::patient::quirk(next);
            if self
                .queue
                .iter()
                .flatten()
                .all(|p| super::patient::quirk(p.seed) != build)
            {
                break;
            }
            next = cases::refill(next, def);
        }
        next
    }
    fn load(work: &mut Workspace, entry: PatientQueueEntry) {
        work.return_kit();
        for bench in [&mut work.bench, &mut work.exam_bench] {
            bench.drop_floor();
            bench.clear_patient();
        }
        work.drawer.close();
        work.case = cases::Case::first(entry.seed);
        work.case.record.character = entry.character;
        debug_assert_eq!(work.case.def.visibility, entry.def.visibility);
    }
    fn report(&mut self, line: &str) {
        self.revision = self.revision.wrapping_add(1);
        self.remaining = 3.;
        self.notice.clear();
        self.notice.push_str(line);
    }
    pub fn arrive(&mut self, work: &mut Workspace, game: &mut Game) {
        self.pending = None;
        // A fresh preview can reuse the same day and career key. Do not retain
        // the prior admission when its chart or day has been replaced.
        let replaced = self.active_patient.is_some_and(|e| e.seed != work.case.record.seed)
            || self.day.patients_completed_today > work.career(game).cases as u32;
        if self.session != work.session || replaced || self.queue.iter().all(Option::is_none) {
            let revision = self.revision.wrapping_add(1);
            *self = Self { revision, ..Self::default() };
            self.cases_completed = (work.career(game).day - 1).max(0) * PATIENTS_PER_DAY as i32 + work.career(game).cases;
            let mut seed = work.case.record.seed;
            for seat in 0..SEATS.len() {
                self.queue[seat] = Some(self.admit(seed, seat, seat as u64, None));
                if seat+1 < SEATS.len() {
                    let next = cases::cycle_seed(seed);
                    let def = cases::select(next, super::chart::PatientChart::new(next).age).0;
                    seed = self.refill(next, def);
                }
            }
        }
        let c = work.career(game);
        self.day = DayCycleState::read(c);
        if self.day_complete() {
            self.session = work.session;
            self.active_patient = None;
            self.pending = None;
            (self.cash, self.suspicion) = (c.cash,c.heat);
            return;
        }
        // Workspace owns the transaction, including all scan, stock and risk adjustments.
        if let Some(bill) = work.case.record.receipt
            && let Some(entry) = self.active_patient.take()
        {
            self.cases_completed += 1;
            self.report(if work.case.plan.aborted() { "ABORTED   " } else { "CASE COMPLETE   " });
            let _ = write!(self.notice, "${:+}", bill.net() - work.case.record.purchases);
            if let Some(note) = bill.lines.complication {
                let _ = write!(self.notice, "   /   {note}");
            }
            if let Some(result) = bill.shortcuts.closure.filter(|r| r.early()) {
                let _ = write!(self.notice, "   /   {result}");
            }
            if work.case.record.unnecessary_scans != 0 {
                self.notice.push_str("   /   EXTRA SCAN");
            }
            self.remaining = 6.;
            self.queue[entry.seat] = Some(self.admit(
                self.refill(entry.seed, entry.def), entry.seat,
                SEATS.len() as u64 + self.cases_completed as u64, Some(entry.character),
            ));
            Self::load(work, self.next().unwrap());
        } else if self.active_patient.is_none() && work.case.practice {
            Self::load(work, self.next().unwrap());
        } else if work.case.record.receipt.is_none() && {
            let plan = &work.case.plan;
            plan.blade_selected || plan.summary.fees > 0 || plan.summary.incident()
                || plan.incision.mark > 0. || plan.closure.count() > 0 || plan.closure.armed
                || plan.summary.shortcuts.closure.is_some()
        } {
            work.bench.clear_patient();
            work.drawer.close();
            work.case.restart_operation();
            self.report("OP RESET   /   CHART KEPT");
        }
        self.session = work.session;
        let c = work.career(game);
        (self.cash, self.suspicion) = (c.cash, c.heat);
    }
    pub fn refresh_funds(&mut self, work: &Workspace, game: &Game) {
        self.cash = work.career(game).cash;
    }

    pub fn replace_unsigned(&mut self, seed: u64) -> CharacterProfile {
        let Some(old) = self.active_patient else { return patients::seeded(seed) };
        let fresh = self.admit(seed, old.seat, old.order, Some(old.character));
        self.active_patient = Some(fresh);
        fresh.character
    }

    pub fn visit(&mut self, target: Target, work: &mut Workspace) -> Option<Room3d> {
        if self.day_complete() {return None;}
        let target = match target {
            Target::Room(index) => {
                let room = self.rooms.get(index)?;
                if !room.unlocked || room.tier == 0 {
                    self.report("LOCKED  /  FUTURE UPGRADE");
                    return None;
                }
                match room.kind {
                    Kind::Waiting => Target::Next,
                    Kind::Exam => Target::Exam,
                    Kind::Op => Target::Op,
                    Kind::Expansion => return None,
                }
            }
            t => t,
        };
        if target == Target::Menu {
            return None;
        }
        if target == Target::Op {
            if self.active_patient.is_none() {
                work.practice();
            } else if !work.case.exam.submitted {
                self.report("REFER FROM EXAM FIRST");
                return None;
            }
            return Some(Room3d::Op);
        }
        if self.active_patient.is_none() {
            let entry = if let Target::Seat(seat) = target {
                self.queue.get_mut(seat)?.take()?
            } else {
                let e = self.next()?;
                self.queue[e.seat] = None;
                e
            };
            Self::load(work, entry);
            self.active_patient = Some(entry);
        } else if matches!(target, Target::Seat(_)) {
            self.report("FINISH CURRENT CASE FIRST");
            return None;
        }
        Some(if work.case.exam.submitted && target != Target::Exam {
            Room3d::Op
        } else {
            Room3d::Exam
        })
    }

    pub fn resolve_door(
        &mut self,
        source: Room3d,
        door: super::Station,
        work: &mut Workspace,
    ) -> super::Station {
        use super::Station::*;
        // Only the Office shortcut bypasses the clipboard. Exam signs on passage.
        if source == Room3d::Office
            && door == OpDoor
            && self.active_patient.is_some()
            && !work.case.exam.submitted
        {
            return ExamDoor;
        }
        if door == ExamDoor && self.active_patient.is_none() {
            self.visit(Target::Exam, work);
        }
        door
    }

    fn pick(&self, ray: Ray3d) -> Option<Target> {
        // Three fixed seat volumes, then five floor rectangles. No entity or mesh search.
        let cast = RayCast3d::from_ray(ray, 40.);
        for room in &self.rooms {
            for (i, p) in room.seats.iter().enumerate() {
                if self.queue[i].is_some()
                    && cast
                        .aabb_intersection_at(&Aabb3d::new(
                            vec3(p.x, 0.8, p.y + 0.12),
                            vec3(0.39, 0.77, 0.38),
                        ))
                        .is_some()
                {
                    return Some(Target::Seat(i));
                }
            }
        }
        // A door projects across the hall. Resolve its upright bounds before the floor.
        for r in &self.rooms {
            if r.kind != Kind::Waiting
                && cast
                    .aabb_intersection_at(&Aabb3d::new(
                        vec3(r.door.x, 0.72, r.door.y),
                        vec3(0.74, 0.72, 0.12),
                    ))
                    .is_some()
            {
                return Some(Target::Room(r.id));
            }
        }
        let floor = super::plane(ray, 0.)?.xz();
        self.rooms
            .iter()
            .find(|r| r.bounds.contains(floor))
            .map(|r| Target::Room(r.id))
    }
}

#[derive(Component)]
pub(super) struct FloorHud;
#[derive(Clone, Copy, Component)]
pub(super) enum Readout {
    Ledger,
    Status,
    Notice,
}
#[derive(Component)]
pub(super) struct Control(Target);
#[derive(Component)]
pub(super) struct Seated(usize, Option<(u64,&'static str)>, Handle<StandardMaterial>);

// Only replace a chair's occupant on admission/refill, never while hovering.
pub(super) fn occupants(
    mut commands: Commands,
    state: Res<ClinicState>,
    kit: Res<super::patient::Kit>,
    mut seats: Query<(Entity, &mut Seated)>,
) {
    for (root, mut seat) in &mut seats {
        let occupant = state.queue[seat.0];
        let key = occupant.map(|e| (e.seed, e.character.id));
        if seat.1 == key { continue; }
        seat.1 = key;
        commands.entity(root).despawn_children();
        if let Some(entry) = occupant {
            let profile = super::patient::appearance_for(entry.seed, entry.character.appearance);
            let shirt = super::patient::seated(&mut commands, root, &kit, &profile);
            let tint = kit.gown(&profile);
            commands
                .entity(shirt)
                .insert((Motion, Tint(Target::Seat(seat.0), tint, seat.2.clone())));
        }
    }
}
#[derive(Component)]
pub(super) struct Tint(Target, Handle<StandardMaterial>, Handle<StandardMaterial>);

pub(super) fn hud(commands: &mut Commands, backdrop: Entity) {
    day_overview::spawn(commands,backdrop);
    let root = commands
        .spawn((
            ChildOf(backdrop),
            FloorHud,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::FlexStart,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(20)),
                row_gap: px(6),
                ..default()
            },
        ))
        .id();
    let font = TextFont::from_font_size(FontSize::Px(16.));
    let ink = TextColor(Color::srgb_u8(232, 230, 220));
    for field in [Readout::Ledger, Readout::Notice, Readout::Status] {
        let bottom = matches!(field, Readout::Status);
        commands.spawn((
            ChildOf(root),
            field,
            Text::new(String::with_capacity(150)),
            font.clone(),
            ink,
            BackgroundColor(CHARCOAL),
            Node {
                margin: UiRect::top(if bottom { Val::Auto } else { px(0) }),
                padding: UiRect::axes(px(12), px(7)),
                ..default()
            },
        ));
    }
    let row = commands
        .spawn((
            ChildOf(root),
            Node {
                column_gap: px(8),
                ..default()
            },
        ))
        .id();
    for (action, label) in [
        (Target::Next, "CALL NEXT"),
        (Target::Exam, "EXAM"),
        (Target::Op, "OP"),
        (Target::Menu, "MENU"),
    ] {
        commands.spawn((
            ChildOf(row),
            Control(action),
            Interaction::None,
            Text::new(label),
            font.clone(),
            ink,
            BackgroundColor(CHARCOAL),
            BorderColor::all(TEAL),
            Node {
                border: UiRect::left(px(4)),
                padding: UiRect::axes(px(22), px(13)),
                ..default()
            },
        ));
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    mut state: ResMut<ClinicState>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    work: Res<Workspace>,
    time: Res<Time>,
    window: Single<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    camera: Single<(&Camera, &GlobalTransform), (With<Camera3d>, With<OpCamera>)>,
    mut hud: Single<&mut Node, With<FloorHud>>,
    mut fields: Query<(&Readout, &mut Text, &mut Node), Without<FloorHud>>,
    mut controls: Query<(&Control, &Interaction, &mut BackgroundColor)>,
    mut seats: Query<(&Seated, &mut Visibility)>,
    mut tints: Query<(&Tint, &mut MeshMaterial3d<StandardMaterial>)>,
    mut previous: Local<Option<(Option<Target>, i32, i32, bool, bool, usize)>>,
) {
    let show = mode.playing() && rig.room == Room3d::ClinicHub && !state.day_complete();
    let display = if show { Display::Flex } else { Display::None };
    let entered = hud.display != display;
    if entered {
        hud.display = display;
    }
    if !show {
        return;
    }
    let mut over = None;
    for (button, interaction, mut bg) in &mut controls {
        let hover = *interaction != Interaction::None;
        if hover {
            over = Some(button.0);
        }
        bg.set_if_neq(BackgroundColor(if hover { TEAL } else { CHARCOAL }));
    }
    if window.focused && over.is_none() {
        over = camera::cursor_ray(&window, camera.0, camera.1).and_then(|ray| state.pick(ray));
    }
    if window.focused && !entered && mouse.just_pressed(MouseButton::Left) {
        state.pending = over;
    }
    let notice = state.remaining > 0.;
    let key = (
        over,
        state.cash,
        state.cases_completed,
        notice,
        state.active_patient.is_some(),
        state.revision,
    );
    if !entered && *previous == Some(key) {
        if notice {
            state.remaining -= time.delta_secs();
        }
        return;
    }
    *previous = Some(key);
    if notice {
        state.remaining -= time.delta_secs();
    }
    for (seat, mut visibility) in &mut seats {
        visibility.set_if_neq(if state.queue[seat.0].is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (tint, mut material) in &mut tints {
        let handle = if Some(tint.0) == over {
            &tint.2
        } else {
            &tint.1
        };
        if material.0 != *handle {
            material.0 = handle.clone();
        }
    }
    for (field, mut text, mut node) in &mut fields {
        let line = &mut text.0;
        line.clear();
        match field {
            Readout::Ledger => {
                let _ = write!(
                    line,
                    "DAY {}    {}/{PATIENTS_PER_DAY}     CASH: ${}   |   RENT DUE: ${}   |   HEAT: {} / {}{}",
                    state.day.day_number, state.day.patients_completed_today, state.cash,
                    state.day.survival.due(state.day.day_number as i32), state.suspicion,
                    crate::economy::SHUTDOWN_SUSPICION_LIMIT,
                    if state.day.survival.rent_overdue_warnings > 0 { "   /   FINAL NOTICE" } else { "" }
                );
            }
            Readout::Notice => {
                let layout = if notice { Display::Flex } else { Display::None };
                if node.display != layout {
                    node.display = layout;
                }
                if notice {
                    line.push_str(&state.notice);
                }
            }
            Readout::Status => match over {
                Some(Target::Seat(i)) => {
                    if let Some(e) = state.queue[i] {
                        let [opening, clue] = e.character.dialogue.intake_lines;
                        let _ = write!(line, "{} {}   /   WAITING {}\n{} {}", e.name.0,e.name.1,i+1,opening,clue);
                    }
                }
                Some(Target::Next | Target::Exam) if state.active_patient.is_none() => {
                    if let Some(e) = state.next() {
                        let [opening, clue] = e.character.dialogue.intake_lines;
                        let _ = write!(line, "{} {}   /   NEXT\n{} {}", e.name.0,e.name.1,opening,clue);
                    }
                }
                Some(Target::Room(i)) => {
                    let slot = &state.rooms[i];
                    line.push_str(slot.label);
                    line.push_str(if slot.unlocked {
                        "  /  READY"
                    } else {
                        "  /  LOCKED"
                    });
                }
                Some(Target::Op) if state.active_patient.is_none() => {
                    line.push_str("OP ROOM  /  PRACTICE")
                }
                Some(Target::Menu) => line.push_str("MAIN MENU"),
                _ if state.active_patient.is_some() => {
                    let _ = write!(
                        line,
                        "RESUME {}  /  {}",
                        if work.case.exam.submitted {
                            "OP"
                        } else {
                            "EXAM"
                        },
                        work.case.record.chart.name.0
                    );
                }
                _ => line.push_str("SELECT A PATIENT OR CALL NEXT"),
            },
        }
    }
}

#[derive(Clone, Copy)]
enum Finish {
    Base,
    Tile,
    Wall,
    Door,
    Trim,
    Pine,
    Metal,
    Pad,
    Porcelain,
    Tape,
    Shadow,
    Glaze,
    Hover,
    Coat,
}

struct Model<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    parent: Entity,
    block: Handle<Mesh>,
    shadow: Handle<Mesh>,
    paints: [Handle<StandardMaterial>; 14],
}

use Finish::*;

impl Model<'_, '_, '_> {
    fn part(&mut self, mat: Finish, pos: Vec3, size: Vec3) -> Entity {
        let mesh = match mat {
            Shadow => &self.shadow,
            _ => &self.block,
        };
        let pos = if matches!(mat, Shadow) {
            pos + Vec3::Y * 0.004
        } else {
            pos
        };
        self.commands
            .spawn((
                ChildOf(self.parent),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(self.paints[mat as usize].clone()),
                Transform::from_translation(pos).with_scale(size),
            ))
            .id()
    }
    fn interactive(&mut self, id: Entity, mat: Finish, target: Target) {
        self.commands.entity(id).insert((
            Motion,
            Tint(
                target,
                self.paints[mat as usize].clone(),
                self.paints[Hover as usize].clone(),
            ),
        ));
    }
    fn floor(&mut self, r: &ClinicRoomSlot) {
        let size = r.bounds.size();
        let p = r.bounds.center();
        let back = r.bounds.min.y;
        let left = r.bounds.min.x;
        let right = r.bounds.max.x;
        let front = r.bounds.max.y;
        let floor = if r.unlocked { Tile } else { Door };
        let base = self.part(floor, vec3(p.x, -0.063, p.y), vec3(size.x, 0.12, size.y));
        self.interactive(base, floor, Target::Room(r.id));
        self.part(Wall, vec3(left, 0.32, p.y), vec3(0.13, 0.64, size.y));
        self.part(
            Trim,
            vec3(left + 0.07, 0.07, p.y),
            vec3(0.055, 0.14, size.y),
        );
        if r.kind == Kind::Waiting {
            return;
        }
        let height = if back > 0. { 0.38 } else { 1.72 };
        self.part(
            Wall,
            vec3(p.x, height * 0.5, back),
            vec3(size.x, height, 0.14),
        );
        self.part(
            Trim,
            vec3(p.x, height * 0.56, back + 0.075),
            vec3(size.x, 0.25, 0.06),
        );
        self.part(Trim, vec3(p.x, 0.08, back + 0.08), vec3(size.x, 0.16, 0.07));
        let x = r.door.x;
        for (a, b) in [(left, x - 0.64), (x + 0.64, right)] {
            self.part(
                Wall,
                vec3((a + b) * 0.5, 0.23, front),
                vec3(b - a, 0.46, 0.12),
            );
        }
        let edge = if r.unlocked { Trim } else { Metal };
        for side in [-1., 1.] {
            self.part(
                edge,
                vec3(x + side * 0.68, 0.69, front),
                vec3(0.13, 1.38, 0.2),
            );
        }
        self.part(edge, vec3(x, 1.39, front), vec3(1.48, 0.14, 0.2));
        if !r.unlocked {
            self.part(Door, vec3(x, 0.67, front), vec3(1.26, 1.34, 0.1));
            self.part(
                Metal,
                vec3(x - 0.45, 0.75, front + 0.08),
                vec3(0.23, 0.06, 0.08),
            );
            for i in -3..=3 {
                self.part(
                    Tape,
                    vec3(x + i as f32 * 0.38, 0.013, front - 0.46),
                    vec3(0.25, 0.02, 0.075),
                );
            }
            self.part(
                Base,
                vec3(p.x + 0.75, 0.33, back + 0.6),
                vec3(0.92, 0.66, 0.8),
            );
            self.part(
                Metal,
                vec3(p.x + 0.75, 0.69, back + 0.6),
                vec3(0.98, 0.065, 0.84),
            );
        }
    }

    fn station(&mut self, r: &ClinicRoomSlot) {
        let p = r.bounds.center();
        let op = r.kind == Kind::Op;
        let x = p.x + if op { 0.25 } else { -0.57 };
        let z = p.y + 0.08;
        self.part(Shadow, vec3(x, 0., z), vec3(0.81, 0.018, 1.37));
        self.part(Door, vec3(x, 0.10, z), vec3(0.84, 0.2, 1.46));
        self.part(Metal, vec3(x, 0.43, z), vec3(0.53, 0.75, 0.97));
        self.part(Porcelain, vec3(x, 0.81, z), vec3(1.08, 0.15, 2.4));
        self.part(
            if op { Pad } else { Coat },
            vec3(x, 0.94, z),
            vec3(1.05, 0.21, 2.35),
        );
        self.part(Porcelain, vec3(x, 1.1, z - 0.83), vec3(0.87, 0.17, 0.57));
        let desk = p.x + if op { -1.36 } else { 1.29 };
        self.part(Trim, vec3(desk, 0.42, z - 1.13), vec3(1.36, 0.85, 0.68));
        self.part(
            if op { Metal } else { Pine },
            vec3(desk, 0.9, z - 1.13),
            vec3(1.45, 0.1, 0.76),
        );
        self.part(Base, vec3(desk, 1.23, z - 1.16), vec3(0.81, 0.57, 0.14));
        self.part(Glaze, vec3(desk, 1.25, z - 1.08), vec3(0.7, 0.43, 0.035));
        if op {
            self.part(Metal, vec3(x + 1.01, 1.16, z - 0.38), vec3(0.09, 2.3, 0.09));
            self.part(Metal, vec3(x + 0.73, 2.28, z - 0.38), vec3(0.7, 0.09, 0.1));
            self.part(
                Porcelain,
                vec3(x + 0.28, 2.22, z - 0.38),
                vec3(0.78, 0.18, 0.63),
            );
            self.part(
                Metal,
                vec3(x + 0.28, 2.34, z - 0.38),
                vec3(0.35, 0.12, 0.26),
            );
        } else {
            self.part(Metal, vec3(desk, 0.26, z), vec3(0.26, 0.52, 0.26));
            self.part(Pine, vec3(desk, 0.53, z), vec3(0.68, 0.13, 0.62));
            self.part(Trim, vec3(desk, 0.82, z + 0.28), vec3(0.68, 0.56, 0.12));
        }
    }

    fn waiting(&mut self, r: &ClinicRoomSlot) {
        let desk = vec3(0.75, 0., 2.85);
        self.part(Shadow, desk, vec3(1.84, 0.02, 0.74));
        self.part(Trim, desk + Vec3::Y * 0.48, vec3(2.84, 0.96, 0.89));
        self.part(Pine, desk + Vec3::Y, vec3(3., 0.12, 1.03));
        self.part(Wall, desk + vec3(0., 0.52, 0.46), vec3(2.44, 0.53, 0.04));
        self.part(Base, desk + vec3(0.32, 1.35, 0.), vec3(0.76, 0.56, 0.1));
        self.part(
            Porcelain,
            desk + vec3(-0.67, 1.11, 0.05),
            vec3(0.51, 0.1, 0.4),
        );
        for (i, p) in r.seats.iter().enumerate() {
            let at = vec3(p.x, 0., p.y);
            self.part(Shadow, at, vec3(0.59, 0.02, 0.51));
            self.part(Door, at + Vec3::Y * 0.24, vec3(0.56, 0.48, 0.44));
            self.part(
                Pad,
                at + Vec3::Y * (super::patient::BENCH_TOP - 0.08),
                vec3(0.92, 0.16, 0.76),
            );
            self.part(Pad, at + vec3(0., 0.84, -0.32), vec3(0.92, 0.76, 0.15));
            self.commands.spawn((
                ChildOf(self.parent),
                Motion,
                Seated(i, None, self.paints[Hover as usize].clone()),
                Transform::from_translation(at),
                Visibility::Inherited,
            ));
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    state: &ClinicState,
    fx: &fx::Kit,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let paints = [
        (44, 55, 56),
        (135, 142, 134),
        (176, 175, 158),
        (88, 98, 98),
        (63, 100, 97),
        (150, 119, 85),
        (142, 151, 151),
        (74, 112, 126),
        (205, 205, 186),
        (182, 143, 72),
        (48, 56, 52),
        (85, 128, 127),
        (163, 171, 161),
        (143, 155, 158),
    ]
    .map(|(r, g, b)| {
        materials.add(StandardMaterial {
            base_color: Color::srgb_u8(r, g, b),
            perceptual_roughness: 0.87,
            ..default()
        })
    });
    materials
        .get_mut(&paints[Shadow as usize])
        .unwrap()
        .alpha_mode = AlphaMode::Blend;
    let mut m = Model {
        shadow: meshes.add(super::geometry::contact_shadow()),
        parent,
        commands,
        block: fx.rounded.clone(),
        paints,
    };
    m.part(Base, vec3(0., -0.29, 0.), vec3(12.32, 0.4, 8.35));
    m.part(Tile, vec3(0., -0.063, 0.5), vec3(12., 0.12, 1.));
    for x in -5..6 {
        m.part(Coat, vec3(x as f32, 0., 0.), vec3(0.027, 0.004, 8.));
    }
    for z in -3..4 {
        m.part(Coat, vec3(0., 0., z as f32), vec3(12., 0.004, 0.027));
    }
    for r in &state.rooms {
        m.floor(r);
        match r.kind {
            Kind::Waiting => m.waiting(r),
            Kind::Exam | Kind::Op => m.station(r),
            Kind::Expansion => (),
        }
    }
    m.part(Wall, vec3(6., 0.34, 0.), vec3(0.14, 0.68, 8.));
}

#[cfg(test)]
#[path = "operation_tests.rs"]
mod operation_tests;

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn clinic() -> (Game, Workspace, ClinicState) {
        let mut game = Game::new(None);
        let mut work = Workspace::default();
        work.enter(&game);
        work.case = cases::Case::first(81);
        let mut hub = ClinicState::default();
        hub.arrive(&mut work, &mut game);
        (game, work, hub)
    }

    #[test]
    fn distinct_waiting_builds_retain_their_chart_and_seat() {
        let (mut game, mut work, _) = clinic();
        for seed in [9, 31, 81, 144] {
            let mut hub = ClinicState::default();
            work.case = cases::Case::first(seed);
            hub.arrive(&mut work, &mut game);
            let seats = hub.queue.map(Option::unwrap);
            assert_eq!(seats[0].seed, seed);
            for (i, p) in seats.iter().enumerate() {
                assert_eq!(p.seat, i);
                assert!(
                    seats[..i]
                        .iter()
                        .all(|q| super::super::patient::quirk(q.seed)
                            != super::super::patient::quirk(p.seed))
                );
            }
        }
    }

    #[test]
    fn exact_admission_one_invoice_and_one_refill() {
        let (mut game, mut work, mut hub) = clinic();
        let initial = game.c.clone();
        let queue = hub.queue.map(Option::unwrap);
        for v in [
            cases::CaseVisibility::ExternalVisible,
            cases::CaseVisibility::InternalHidden,
            cases::CaseVisibility::Surface,
        ] {
            assert_eq!(queue.iter().filter(|e| e.def.visibility == v).count(), 1);
        }
        let entry = queue
            .into_iter()
            .find(|e| e.def.visibility == cases::CaseVisibility::ExternalVisible)
            .unwrap();
        let p = SEATS[entry.seat];
        let target = hub
            .pick(Ray3d::new(vec3(p.x, 4., p.y), Dir3::NEG_Y))
            .unwrap();
        assert_eq!(target, Target::Seat(entry.seat));
        assert_eq!(hub.visit(target, &mut work), Some(Room3d::Exam));
        assert_eq!(work.case.record.seed, entry.seed);
        assert!(hub.queue[entry.seat].is_none());
        assert_eq!(hub.visit(Target::Op, &mut work), None);
        work.case.spot();
        work.case.note_scan(work.case.zone(), cases::XRAY);
        work.case.submit();
        assert_eq!(hub.visit(Target::Op, &mut work), Some(Room3d::Op));
        while !work.case.plan.done() {
            work.case.plan.finish();
        }
        let before = hub.cash;
        work.settle(&mut game);
        let net = work.case.record.receipt.unwrap().net();
        hub.arrive(&mut work, &mut game);
        assert!(hub.notice.contains("EXTRA SCAN"));
        assert_eq!(hub.cash, before + net);
        assert_eq!(hub.suspicion, work.career(&game).heat);
        assert!(hub.suspicion > 0 && hub.active_patient.is_none());
        let next = hub.queue[entry.seat].unwrap().seed;
        assert_ne!(next, entry.seed);
        hub.arrive(&mut work, &mut game);
        assert_eq!(hub.queue[entry.seat].unwrap().seed, next);
        assert_eq!(hub.cases_completed, 1);
        assert_eq!(hub.queue.iter().flatten().count(), 3);
        assert_eq!(game.c, initial);
    }

    #[test]
    fn actual_pairs_are_signed_once_and_retired_with_the_patient() {
        use super::super::chart::EARLY_CLOSE_DEDUCTION;
        for count in [2, 5] {
            let (mut game, mut work, mut hub) = clinic();
            let entry = hub
                .queue
                .iter()
                .flatten()
                .find(|e| e.def.visibility == cases::CaseVisibility::Surface)
                .copied()
                .unwrap();
            hub.visit(Target::Seat(entry.seat), &mut work);
            work.case.exam.kind = work.case.record.true_kind;
            work.case.exam.zone = work.case.zone();
            work.case.submit();
            let fees = work.case.fees(&game, work.career(&game));
            let p = &mut work.case.plan;
            while !p.suturing() {
                p.finish();
            }
            for i in 0..count {
                p.sew_pair(i);
            }
            p.finish_seal().unwrap();
            while !p.done() {
                p.finish();
            }
            let (preview, _) = work.case.report(fees);
            let before = work.career(&game).clone();
            work.settle(&mut game);
            let signed = work.case.record.receipt.unwrap();
            assert_eq!(signed, preview);
            let early = count < 5;
            let terms = entry.character.behavior;
            let base = (fees.base as f32 * terms.payout_multiplier).round() as i32;
            assert_eq!(signed.payout, base - if early { EARLY_CLOSE_DEDUCTION } else { 0 });
            assert_eq!(signed.risk, if early { terms.shortcut_suspicion } else { terms.clean_suspicion_delta });
            let line = signed.shortcuts.closure.unwrap().to_string();
            assert_eq!(line, if early { "2/5 pairs — optimistic" } else { "" });
            let once = work.career(&game).clone();
            work.settle(&mut game);
            assert_eq!(work.career(&game), &once);
            hub.arrive(&mut work, &mut game);
            hub.arrive(&mut work, &mut game);
            assert_eq!(hub.cash, before.cash + signed.net());
            assert_eq!(hub.suspicion, (before.heat + signed.risk).max(0));
            assert_eq!(hub.cases_completed, 1);
            assert_eq!(hub.notice.contains("optimistic"), early);
            assert_eq!(work.case.plan.summary.shortcuts, Default::default());
            hub.visit(Target::Next, &mut work);
            assert_eq!(work.case.plan.closure.count(), 0);
            assert!(work.case.record.receipt.is_none());
            assert_eq!(work.case.plan.summary.shortcuts, Default::default());
        }
    }

    #[test]
    fn practice_locked_room_and_resuming_do_not_consume_a_seat() {
        let (mut game, mut work, mut hub) = clinic();
        let first = hub.next().unwrap();
        let locked = hub.rooms.iter().find(|r| !r.unlocked).unwrap().id;
        assert_eq!(hub.visit(Target::Room(locked), &mut work), None);
        assert!(hub.notice.contains("LOCKED"));
        assert_eq!(hub.visit(Target::Op, &mut work), Some(Room3d::Op));
        assert!(work.case.practice);
        hub.arrive(&mut work, &mut game);
        assert!(!work.case.practice && hub.active_patient.is_none());
        for _ in 0..4 {
            assert_eq!(hub.visit(Target::Next, &mut work), Some(Room3d::Exam));
            assert_eq!(work.case.record.seed, first.seed);
            assert_eq!(hub.queue.iter().flatten().count(), 2);
            work.leave_room(Room3d::Exam);
            hub.arrive(&mut work, &mut game);
        }
        assert_eq!(hub.cases_completed, 0);
        work.session = None;
        hub.arrive(&mut work, &mut game);
        assert!(hub.active_patient.is_none() && hub.queue.iter().all(Option::is_some));
    }

    // Drive the same Update click and next-frame PreUpdate door handoff as the window.
    #[test]
    fn clipboard_sends_each_admission_to_the_visible_op_and_resumes_it() {
        use super::super::{Clinic, Rooms, Station, Warmup, scene::TablePlacement, switch, ui};
        use cases::CaseVisibility::*;
        fn visible(app: &App, expected: Room3d) {
            let world = app.world();
            let rooms = world.resource::<Rooms>();
            let rig = world.resource::<Rig>();
            assert_eq!(rooms.current, Some(expected));
            assert_eq!(rig.room, expected);
            for r in [Room3d::ClinicHub, Room3d::Exam, Room3d::Office, Room3d::Op] {
                assert_eq!(
                    *world.get::<Visibility>(rooms.get(r).root).unwrap() == Visibility::Inherited,
                    r == expected
                );
            }
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<super::super::fx::GoreLevel>()
            .init_resource::<TablePlacement>()
            .init_resource::<Warmup>()
            .insert_resource(Mode {
                active: true,
                loaded: true,
                ..default()
            })
            .init_resource::<Rig>()
            .add_systems(PreUpdate, switch)
            .add_systems(Update, ui::clipboard);
        let world = app.world_mut();
        let rooms = Rooms::spawn(&mut world.commands());
        world.flush();
        world.insert_resource(rooms);
        world.spawn(Window {
            focused: true,
            ..default()
        });
        world.spawn((ui::Paper, Node::default()));
        let button = world
            .spawn((
                ui::Choice::Send,
                Interaction::Pressed,
                BackgroundColor::default(),
                Node::default(),
            ))
            .id();
        let reason = world.spawn((ui::Entry::Guidance, Text::new(""))).id();

        for presentation in [ExternalVisible, InternalHidden, Surface] {
            let (game, work, mut hub) = clinic();
            let entry = hub
                .queue
                .iter()
                .flatten()
                .find(|e| e.def.visibility == presentation)
                .copied()
                .unwrap();
            for e in hub.queue.iter_mut().flatten() {
                e.order = u64::from(e.seat != entry.seat);
            }
            hub.pending = Some(Target::Next);
            let world = app.world_mut();
            world.insert_resource(Clinic {
                game,
                image: default(),
                muted: true,
                frames: 0,
                loading: None,
                reveal: 1.,
                previous: crate::game::Page::Start,
                sweep: 0.,
                hover: None,
                hover_delay: 0.,
                smoke: false,
            });
            world.insert_resource(work);
            world.insert_resource(hub);
            world.resource_mut::<Rig>().enter(Room3d::ClinicHub);
            app.update();
            visible(&app, Room3d::Exam);
            app.world_mut().resource_mut::<Rig>().station = Station::Clipboard;
            let send = |app: &mut App| {
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(MouseButton::Left);
                app.update();
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .reset_all();
                app.update();
            };
            if presentation == InternalHidden {
                send(&mut app);
                visible(&app, Room3d::Exam);
                assert!(app.world().get::<Text>(reason).unwrap().0.contains("X-RAY"));
                assert_ne!(app.world().get::<BackgroundColor>(button).unwrap().0, TEAL);
                let case = &mut app.world_mut().resource_mut::<Workspace>().case;
                let zone = case.zone();
                case.note_scan(zone, cases::XRAY);
                case.exam.zone = super::super::exam::ZONES[(zone as usize + 1) % 3];
                send(&mut app);
                visible(&app, Room3d::Exam);
                assert!(
                    app.world()
                        .get::<Text>(reason)
                        .unwrap()
                        .0
                        .contains("SELECT")
                );
                let case = &mut app.world_mut().resource_mut::<Workspace>().case;
                case.exam.zone = case.zone();
            }
            send(&mut app);
            visible(&app, Room3d::Op);
            assert_eq!(app.world().get::<BackgroundColor>(button).unwrap().0, TEAL);
            let work = app.world().resource::<Workspace>();
            let active = app
                .world()
                .resource::<ClinicState>()
                .active_patient
                .unwrap();
            assert!(work.case.exam.submitted && !work.case.practice);
            assert_eq!(
                (active.seed, work.case.record.seed),
                (entry.seed, entry.seed)
            );
            assert_eq!(
                (active.def.visibility, work.case.def.visibility),
                (presentation, presentation)
            );
            assert_eq!(work.case.def.id, entry.def.id);
            assert!(!app.world().resource::<Rig>().zoomed());
            for destination in [Room3d::Exam, Room3d::Op] {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::Escape);
                app.update();
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .reset_all();
                visible(&app, Room3d::ClinicHub);
                app.world_mut().resource_mut::<ClinicState>().pending =
                    Some(if destination == Room3d::Exam {
                        Target::Exam
                    } else {
                        Target::Op
                    });
                app.update();
                visible(&app, destination);
                assert_eq!(
                    app.world().resource::<Workspace>().case.record.seed,
                    entry.seed
                );
            }
        }
    }

    #[test]
    fn only_the_selected_floor_root_is_visible() {
        let mut world = World::new();
        let mut rooms = super::super::Rooms::spawn(&mut world.commands());
        let order = [Room3d::ClinicHub, Room3d::Exam, Room3d::Office, Room3d::Op];
        for room in order.into_iter().cycle().take(12) {
            rooms.show(&mut world.commands(), Some(room));
            world.flush();
            for r in order {
                let v = world.get::<Visibility>(rooms.get(r).root).unwrap();
                assert_eq!(*v == Visibility::Inherited, r == room);
            }
        }
    }
}
