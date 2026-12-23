//! One record drives both instruments, the marks on the dummy and the current task.
use bevy::prelude::*;
use super::chart::{Decisions, Fees, Invoice, Path, PatientChart};
use super::displays::{Display, Screen};
use super::{Room3d, Rooms, Workspace, camera::Rig, patient::{self, PatientRoot,
    PatientSockets, TreatmentZone}, scene::TablePlacement, tools::{Tool, ToolId, ToolTier}, ui};
use super::exam::{self, Exam, Kind};
use TreatmentZone::*;
use ToolId::*;

const MARK_LIFT: f32 = 0.004;
const PATH: f32 = 0.085;
const BLIP_TRAVEL: f32 = 0.018;

use Kind::{Align, Seam as Seal, Scan, Heat as Cool};

struct Task {
    // The target zone can be overridden by a signed referral.
    zone: TreatmentZone,
    pair: [ToolId; 2],
    request: &'static str,
    instruction: &'static str,
}
const TASKS: [Task; 4] = [
    Task { zone: Forearm, pair: [Clamp, Pliers],
        request: "ALIGN THE BRACKET WITH THE STEEL CLAMP OR SHOP PLIERS", instruction: "PULL THE BRACKET INTO THE OUTLINE" },
    Task { zone: Torso, pair: [Strip, Glue],
        request: "SEAL THE CUT WITH A MED-STRIP OR BARGAIN GLUE", instruction: "SEAL THE CUT FROM LEFT TO RIGHT" },
    Task { zone: Forearm, pair: [Film, ShadyFilm],
        request: "SCAN LEFT TO RIGHT WITH ECHO-FILM OR SHADY FILM", instruction: "FOLLOW THE RING FROM LEFT TO RIGHT" },
    Task { zone: Shoulder, pair: [Cryo, Ice],
        request: "COOL THE HOT SPOT WITH A CRYO PACK OR ICE BAG", instruction: "HOLD STILL ON THE HOT SPOT" },
];

struct Protocol {
    name: &'static str,
    steps: &'static [Kind],
}
const CASES: &[Protocol] = &[
    Protocol { name: "BRACKET ALIGNED", steps: &[Align] },
    Protocol { name: "CUT SEALED", steps: &[Seal] },
    Protocol { name: "SCAN AND ALIGNMENT COMPLETE", steps: &[Scan, Align] },
    Protocol { name: "COOLING AND SEAL COMPLETE", steps: &[Cool, Seal] },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Finding {
    NoScan,
    Normal,
    Affected(Kind),
    Resolved(Kind),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Film {
    pub zone: TreatmentZone,
    pub finding: Finding,
}

pub(super) struct CaseRecord {
    pub seed: u64,
    pub chart: PatientChart,
    pub decisions: Decisions,
    pub receipt: Option<Invoice>,
    pub appearance_summary: String,
    pub case_kind: &'static str,
    pub true_kind: Kind,
    pub true_zone: TreatmentZone,
    pub diagnosed_kind: Kind,
    pub diagnosed_zone: TreatmentZone,
    pub exam_tools_used: Vec<(exam::DiagToolId, ToolTier)>,
    pub exam_skipped: bool,
    pub diagnosis_correct: bool,
    pub tools_used: Vec<(ToolId, ToolTier)>,
    pub shortcuts_taken: u8,
    pub steps_done: u8,
    pub steps_total: u8,
    pub execution_score: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn film_follows_the_last_measurement_instead_of_the_treatment_plan() {
        let mut case = Case::first(81);
        assert_eq!(case.film().finding,Finding::NoScan);
        let (kind,site) = (case.record.true_kind,case.record.true_zone);
        let other = if site==Torso { Forearm } else { Torso };
        case.exam.kind = kind;
        case.exam.zone = site;
        case.submit();
        assert_eq!(case.film(),Film { zone: site, finding: Finding::NoScan });
        let sample = |zone| exam::Reading { id: exam::DiagToolId::Ir,zone,value:42,flag:"LOCKED" };
        case.exam.vitals.last = Some(sample(other));
        case.submit();
        assert_eq!(case.film(),Film { zone: other, finding: Finding::Normal });
        case.exam.vitals.last = Some(sample(site));
        assert_eq!(case.film(),Film { zone: site, finding: Finding::Affected(kind) });
        case.record.steps_done = case.record.steps_total;
        assert_eq!(case.film().finding,Finding::Resolved(kind));
        case.record.decisions.path = Path::Placebo;
        assert_eq!(case.film().finding,Finding::Affected(kind));
    }

    #[test]
    fn rerolls_change_name_build_and_finding() {
        let mut seed = 0;
        for _ in 0..1024 {
            let next = next_seed(seed);
            assert_ne!(exam::truth(next),exam::truth(seed));
            assert_ne!(patient::quirk(next),patient::quirk(seed));
            assert_ne!(PatientChart::new(next).name,PatientChart::new(seed).name);
            seed = next;
        }
    }
}

pub(super) struct Case {
    pub record: CaseRecord,
    pub exam: Exam,
    protocol: usize,
    pub rebuild: bool,
    pub progress: f32,
    elapsed: f32,
    quality: f32,
    contact_time: f32,
    touching: bool,
    click_cd: f32,
}

fn next_seed(seed: u64) -> u64 {
    distinct_after(seed, seed.wrapping_add(0x9e3779b97f4a7c15))
}

fn distinct_after(seed: u64, mut next: u64) -> u64 {
    let previous = exam::truth(seed);
    let name = PatientChart::new(seed).name;
    let build = patient::quirk(seed);
    while exam::truth(next)==previous || patient::quirk(next)==build || PatientChart::new(next).name==name {
        next = next.wrapping_add(1);
    }
    next
}

// Resume at the same admission without storing an extra queue in the save.
pub(super) fn admission(c: &crate::career::Career) -> u64 {
    let first = ((c.seed as u64) << 32) ^ (c.day as u64).wrapping_mul(65537);
    (0..c.cases).fold(first, |seed,_| next_seed(seed))
}

impl Case {
    pub fn first(seed: u64) -> Self {
        Self::new(seed, (seed ^ (seed >> 32)) as usize % CASES.len())
    }

    pub fn new(seed: u64, protocol: usize) -> Self {
        let plan = &CASES[protocol];
        let (true_kind, true_zone) = exam::truth(seed);
        Self {
            record: CaseRecord {
                seed, chart: PatientChart::new(seed), decisions: Decisions::default(), receipt: None,
                appearance_summary: String::new(), case_kind: plan.name,
                true_kind, true_zone, diagnosed_kind: plan.steps[0],
                diagnosed_zone: TASKS[plan.steps[0] as usize].zone,
                exam_tools_used: Vec::new(), exam_skipped: true, diagnosis_correct: false,
                steps_total: plan.steps.len() as u8, tools_used: Vec::new(), shortcuts_taken: 0,
                steps_done: 0, execution_score: 0.,
            },
            exam: Exam::new(seed), protocol, rebuild: true, progress: 0., elapsed: 0., quality: 0.,
            contact_time: 0., touching: false, click_cd: 0.,
        }
    }

    pub fn placebo(&self) -> bool {
        self.exam.submitted && self.record.decisions.path == Path::Placebo
    }

    pub fn done(&self) -> bool { self.placebo() || self.record.steps_done == self.record.steps_total }

    pub fn settle(&mut self, c: &mut crate::career::Career, fees: Fees) -> bool {
        if !self.done() || !self.exam.submitted || self.record.receipt.is_some() || c.cases >= 3 {
            return false;
        }
        let r = &mut self.record;
        let invoice = r.decisions.outcome(r.chart, fees, r.diagnosis_correct);
        invoice.post(c);
        r.receipt = Some(invoice);
        true
    }

    // A referral includes a temporary kit. Direct OP practice accepts either tray or drawer tools.
    pub fn kit(&self) -> impl Iterator<Item=ToolId> + '_ {
        let cheap = usize::from(self.record.decisions.path == Path::Cheap);
        CASES[self.protocol].steps.iter().map(move |kind| TASKS[*kind as usize].pair[cheap])
            .filter(|_| self.exam.submitted && !self.placebo())
    }

    fn accepts(&self, id: ToolId) -> bool {
        self.task().pair.contains(&id) && (!self.exam.submitted || self.kit().any(|t| t == id))
    }

    pub fn submit(&mut self) {
        if self.record.receipt.is_some() { return; }
        let changed = !self.exam.submitted || self.record.decisions != self.exam.decisions
            || self.record.diagnosed_kind != self.exam.kind || self.record.diagnosed_zone != self.exam.zone;
        self.exam.record(&mut self.record);
        self.exam.submitted = true;
        if !changed { return; }
        // Keep identity and both rigs. Only the treatment plan starts over.
        self.protocol = self.record.diagnosed_kind as usize;
        let plan = &CASES[self.protocol];
        self.record.case_kind = plan.name;
        self.record.steps_total = plan.steps.len() as u8;
        self.record.steps_done = 0;
        self.record.execution_score = 0.;
        self.record.tools_used.clear();
        self.record.shortcuts_taken = 0;
        self.progress = 0.;
        self.elapsed = 0.;
        self.quality = 0.;
        self.contact_time = 0.;
        self.touching = false;
        self.click_cd = 0.;
    }

    // Use the last tool contact. A signed guess alone may select anatomy but cannot reveal a finding.
    pub fn film(&self) -> Film {
        let r = &self.record;
        let Some(reading) = self.exam.vitals.last else {
            return Film { zone: self.zone(), finding: Finding::NoScan };
        };
        let zone = reading.zone;
        let finding = if zone != r.true_zone {
            Finding::Normal
        } else if self.done() && !self.placebo() && r.diagnosis_correct {
            Finding::Resolved(r.true_kind)
        } else {
            Finding::Affected(r.true_kind)
        };
        Film { zone, finding }
    }

    pub fn steps(&self) -> &'static [Kind] { CASES[self.protocol].steps }

    pub fn action(&self) -> Kind {
        CASES[self.protocol].steps[self.record.steps_done.min(self.record.steps_total - 1) as usize]
    }

    fn task(&self) -> &'static Task { &TASKS[self.action() as usize] }

    pub fn hint(&self, held: Option<ToolId>) -> &'static str {
        if self.done() { return "COMPLETE"; }
        let task = self.task();
        if held.is_some_and(|id| self.accepts(id)) { return task.instruction; }
        match self.kit().nth(self.record.steps_done as usize) {
            Some(Clamp) => "ALIGN THE BRACKET WITH THE STEEL CLAMP",
            Some(Pliers) => "ALIGN THE BRACKET WITH THE SHOP PLIERS",
            Some(Strip) => "SEAL THE CUT WITH A MED-STRIP",
            Some(Glue) => "SEAL THE CUT WITH BARGAIN GLUE",
            Some(Film) => "SCAN LEFT TO RIGHT WITH ECHO-FILM",
            Some(ShadyFilm) => "SCAN LEFT TO RIGHT WITH SHADY FILM",
            Some(Cryo) => "COOL THE HOT SPOT WITH A CRYO PACK",
            Some(Ice) => "COOL THE HOT SPOT WITH AN ICE BAG",
            _ => task.request,
        }
    }

    pub fn zone(&self) -> TreatmentZone {
        if self.exam.submitted { self.record.diagnosed_zone } else { self.task().zone }
    }

    pub fn treated_zone(&self, step: usize) -> TreatmentZone {
        if self.exam.submitted { self.record.diagnosed_zone }
        else { TASKS[CASES[self.protocol].steps[step] as usize].zone }
    }

    fn target(&self, held: Option<ToolId>, elapsed: f32) -> f32 {
        match self.action() {
            Align => PATH * (self.progress - 1.),
            Seal => PATH * (2. * self.progress - 1.),
            Scan => PATH * (2. * self.progress - 1.) + BLIP_TRAVEL
                * (elapsed * (3.4 + self.record.chart.jitter as f32 * 0.25)).sin() * if held == Some(ShadyFilm) { 1.6 } else { 1. },
            Cool => 0.,
        }
    }

    pub fn display_target(&self, held: Option<ToolId>) -> f32 {
        self.target(held, (self.elapsed * 10.).floor() * 0.1)
    }

    pub fn steer(&self, id: ToolId, point: Vec3, goal: Vec3, right: Vec3) -> Vec3 {
        if self.done() || !self.accepts(id) { return goal; }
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
        let Some((tool, position, speed)) = held.filter(|(tool, _, _)| self.accepts(tool.id))
            else { self.touching = false; return false };
        let socket = sockets.get(self.zone());
        let delta = Quat::from_rotation_y(-yaw-socket.yaw) * (position - socket.world_pos);
        let target = self.target(Some(tool.id), self.elapsed);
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
    mut commands: Commands, mut clinic: ResMut<super::Clinic>, rooms: Res<Rooms>, mut rig: ResMut<Rig>, mut work: ResMut<Workspace>,
    kit: Res<patient::Kit>, fx: Res<super::fx::Kit>, screens: Query<(Entity, &Screen)>,
    table: Res<TablePlacement>, old: Query<Entity, With<PatientRoot>>,
    window: Single<&Window>, mouse: Res<ButtonInput<MouseButton>>,
    #[cfg(debug_assertions)] keys: Res<ButtonInput<KeyCode>>,
) {
    if rig.room == Room3d::Office { return; }
    let next = window.focused && mouse.just_pressed(MouseButton::Left)
        && ui::button_at(&window, &rig, work.case.done()) == Some(ui::Button::Next);
    #[cfg(debug_assertions)]
    let next = next || (window.focused && keys.just_pressed(KeyCode::KeyN));
    if next {
        let signed = work.case.record.receipt.is_some();
        let previous = work.case.record.seed;
        let mut seed = next_seed(previous);
        if signed {
            work.advance_day(&mut clinic.game);
            if work.preview.is_none() { seed = distinct_after(previous, admission(&clinic.game.c)); }
            rig.pending = Some(super::camera::Station::ExamDoor);
        }
        // Practice also changes tasks, without a predictable four-patient cycle.
        let skip = 1 + patient::Dice(seed).next() as usize % (CASES.len()-1);
        let index = (work.case.protocol + skip) % CASES.len();
        work.return_kit();
        work.bench.clear_patient();
        work.exam_bench.clear_patient();
        work.case = Case::new(seed, index);
        work.drawer.close();
        work.notice.1 = 0.;
    }
    if !work.case.rebuild && !table.is_changed() { return; }
    let seed = work.case.record.seed;
    let a = patient::generate_appearance(seed);
    let sockets = patient::spawn_patient_rig(&mut commands, rooms.get(Room3d::Op).root,
        &kit, table.surface(), &a, &mut work.bench, Room3d::Op);
    super::fx::mount(&mut commands, &fx, &sockets, &a.persistent_marks);
    exam::patient(&mut commands, rooms.get(Room3d::Exam).root, &kit, &a, &mut work.exam_bench);
    work.case.exam.quirk = a.quirk;
    #[cfg(debug_assertions)]
    if next && keys.just_pressed(KeyCode::KeyN) {
        println!("{seed} | {} | {} | head {:?}, neck {:.3}, torso {:?}, L {:?}, R {:?}, legs {:?} | {:?}",
            a.quirk, a.appearance_summary, a.head_scale, a.neck_len, a.torso_scale,
            a.left_arm_scale, a.right_arm_scale, a.leg_scale, sockets);
    }
    // Reparent before recursively despawning the old rig. Keep the same
    // three textured meshes, image buffers and material bindings for life.
    for (entity, screen) in &screens {
        let Display::Mark(zone) = screen.display else { continue };
        let socket = sockets.get(zone);
        let transform = Transform::from_translation(socket.local_offset + Vec3::Y * (super::fx::FIELD_HEIGHT+MARK_LIFT))
            .with_rotation(Quat::from_rotation_y(socket.yaw)*Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2));
        commands.entity(entity).insert((ChildOf(socket.pivot), transform, Visibility::Inherited));
    }
    for entity in &old { commands.entity(entity).despawn(); }
    work.case.record.appearance_summary = a.appearance_summary;
    work.case.rebuild = false;
}
