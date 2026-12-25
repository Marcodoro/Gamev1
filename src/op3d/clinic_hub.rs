//! Admissions, settlement and the day ledger. View state stays local to the clinic.
use super::{CHARCOAL, Game, Mode, Rig, Room3d, TEAL, Workspace, cases,
    clinic_world::SEATS, patients::{self, CharacterProfile}};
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
    queue: [Option<PatientQueueEntry>; SEATS.len()],
    active_patient: Option<PatientQueueEntry>,
    session: Option<(bool, bool, u32, i32)>,
    pub pending: Option<Target>,
    notice: String,
    remaining: f32,
    pub(super) revision: usize,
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

    pub fn shut_down(&self) -> bool { self.day.survival.shutdown.is_some() }

    pub fn day_complete(&self) -> bool {
        self.day.complete() || self.shut_down()
    }

    pub fn sync_balance(&mut self, c: &crate::career::Career) {
        self.cash = c.cash;
        self.suspicion = c.heat;
        self.day = DayCycleState::read(c);
        self.revision = self.revision.wrapping_add(1);
    }

    // Off-book income affects the shift net, never procedure gross, heat or visit count.
    pub(super) fn street_sale(&mut self, work:&mut Workspace, game:&mut Game, hand:&mut super::carry::CarryState) -> bool {
        if self.day_complete() || work.test_cash.is_some() {return false;}
        let c = work.preview.as_mut().unwrap_or(&mut game.c);
        if !hand.take_street_unit() {return false;}
        c.cash += super::street::PRICE;
        c.daily.daily_cash_delta += super::street::PRICE;
        self.sync_balance(c);
        if work.preview.is_none() {game.save();}
        true
    }

    pub fn buy(&mut self, id:&str, work:&mut Workspace, game:&mut Game) -> bool {
        if work.test_cash.is_some() || self.day.survival.shutdown.is_some() { return false; }
        let c = work.preview.as_mut().unwrap_or(&mut game.c);
        let purchased=if self.day_complete(){c.buy_upgrade(id)}else{c.purchase_equipment(id)};
        if !purchased {return false;}
        work.case.plan.summary.modifiers=c.survival.owned_upgrades.modifiers();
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
    pub(super) fn report(&mut self, line: &str) {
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
        if target == Target::Menu {
            return None;
        }
        if target==Target::Exam && self.admitted() && work.case.active(Room3d::Op){
            self.report("REFERRED   /   USE THE TABLE IN OP");return None;
        }
        if target == Target::Op {
            if self.active_patient.is_none() {
                work.practice();
            } else if work.case.exam.submitted && !work.case.active(Room3d::Op) {
                self.report("TREAT IN DIAGNOSE");return None;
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

    pub fn seated(&self,seat:usize)->Option<(u64,CharacterProfile)> {
        self.queue[seat].map(|entry|(entry.seed,entry.character))
    }

    pub fn intake(&self, target: Target) -> Option<(&'static str,&'static str,[&'static str;2])> {
        let visitor = match target {
            Target::Seat(i) => self.queue[i],
            _ => self.active_patient.or_else(||self.next()),
        }?;
        Some((visitor.name.0,visitor.name.1,visitor.character.dialogue.intake_lines))
    }

    pub fn waiting_note(&self)->Option<(&'static str,&'static str,[&'static str;2])>{
        self.next().and_then(|e|self.intake(Target::Seat(e.seat)))
    }

    pub fn admitted(&self)->bool { self.active_patient.is_some() }

    pub fn owned(&self)->crate::economy::OwnedUpgrades { self.day.survival.owned_upgrades }

    pub fn arrears(&self)->i32 { self.day.survival.arrears }
    pub fn active_name(&self)->Option<(&'static str,&'static str)> {
        self.active_patient.map(|entry| entry.name)
    }
    pub fn ledger(&self) -> (u32,u32,i32,i32,i32,bool) {
        (self.day.day_number,self.day.patients_completed_today,self.cash,
            self.day.survival.due(self.day.day_number as i32),self.suspicion,
            self.day.survival.rent_overdue_warnings>0)
    }

    pub fn notice(&mut self,dt:f32)->&str {
        self.remaining=(self.remaining-dt).max(0.);
        if self.remaining>0. { &self.notice }else{ "" }
    }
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
        use super::super::onboarding::ActiveGoalStep as Goal;
        let here = Room3d::ClinicHub;
        assert_eq!(Goal::current(&hub,&work,here),Some(Goal::Check));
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
        let hit = super::super::clinic_world::pick(Ray3d::new(vec3(p.x, 2.4, p.y), Dir3::NEG_Y),&hub,&default());
        let Some(super::super::clinic_world::InteractableKind::ExamineOrOperatePatient(target))=hit
            else { panic!("missed occupied chair") };
        assert_eq!(target, Target::Seat(entry.seat));
        assert_eq!(hub.visit(target, &mut work), Some(Room3d::Exam));
        assert_eq!(work.case.record.seed, entry.seed);
        assert!(hub.queue[entry.seat].is_none());
        assert_eq!(hub.visit(Target::Op, &mut work), None);
        assert_eq!(Goal::current(&hub,&work,here),Some(Goal::Diagnose));
        work.case.spot();
        work.case.note_scan(work.case.zone(), cases::XRAY);
        work.case.submit();
        assert_eq!(hub.visit(Target::Op, &mut work), Some(Room3d::Op));
        assert_eq!(Goal::current(&hub,&work,here),Some(Goal::Operate));
        while !work.case.plan.done() {
            work.case.plan.finish();
        }
        let before = hub.cash;
        work.settle(&mut game);
        let net = work.case.record.receipt.unwrap().net();
        assert_eq!(Goal::current(&hub,&work,Room3d::Op),Some(Goal::Sign));
        hub.arrive(&mut work, &mut game);
        assert_eq!(Goal::current(&hub,&work,here),Some(Goal::Check));
        work.test_cash=Some(0);
        assert_eq!(Goal::current(&hub,&work,here),None);
        work.test_cash=None;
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
    fn practice_and_resuming_do_not_consume_a_seat() {
        let (mut game, mut work, mut hub) = clinic();
        let first = hub.next().unwrap();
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
                    r != Room3d::Office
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
            visible(&app, Room3d::ClinicHub);
            app.world_mut().resource_mut::<ClinicState>().pending=Some(Target::Op);
            app.update();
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
                if destination==Room3d::Exam {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::Escape);
                app.update();
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .reset_all();
                visible(&app, Room3d::ClinicHub);
                }
                app.world_mut().resource_mut::<ClinicState>().pending =
                    Some(if destination == Room3d::Exam {
                        Target::Exam
                    } else {
                        Target::Op
                    });
                app.update();
                visible(&app, if destination==Room3d::Exam {Room3d::ClinicHub}else{destination});
                assert_eq!(
                    app.world().resource::<Workspace>().case.record.seed,
                    entry.seed
                );
            }
        }
    }

    #[test]
    fn treatment_roots_stay_visible_together() {
        let mut world = World::new();
        let mut rooms = super::super::Rooms::spawn(&mut world.commands());
        let order = [Room3d::ClinicHub, Room3d::Exam, Room3d::Office, Room3d::Op];
        for room in order.into_iter().cycle().take(12) {
            rooms.show(&mut world.commands(), Some(room));
            world.flush();
            for r in order {
                let v = world.get::<Visibility>(rooms.get(r).root).unwrap();
                assert_eq!(*v == Visibility::Inherited, (r==Room3d::Office)==(room==Room3d::Office));
            }
        }
    }
}
