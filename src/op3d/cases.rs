//! One seeded admission, one immutable clinical target, one guarded invoice.
use bevy::prelude::*;
use super::{Room3d, Rooms, Workspace, camera::{Rig,Station}, patient::{self,Dice,PatientRoot,TreatmentZone},
    scene::TablePlacement, tools::{ToolId, ToolTier}, ui, procedure::{self,OperationStep,ProcedurePlan},
    chart::{Decisions, Fees, Invoice, Path, PatientChart}, exam::{self,Exam,Kind}};
use TreatmentZone::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Rarity { Common, Uncommon, Rare }
const POOL: [(Rarity,u32);3] = [(Rarity::Common,55),(Rarity::Uncommon,30),(Rarity::Rare,15)];

#[derive(Clone,Copy)]
pub(super) struct CaseDef {
    pub id: Kind,
    pub label: &'static str,
    pub target_room: Room3d,
    pub scheduled: bool,
    pub min_age: Option<u8>,
    pub rarity: Rarity,
    pub weight: u32,
    pub zone_pool: &'static [TreatmentZone],
    pub severity_range: (i32,i32),
    pub base_payout: i32,
    pub time_budget_secs: f32,
    pub risk_weight: f32,
    pub plan_template: &'static [OperationStep],
}

const FOREIGN: CaseDef = CaseDef {
    id: Kind::Object, label: "FOREIGN OBJECT RETRIEVAL", target_room: Room3d::Op,
    scheduled: false, min_age: None, rarity: Rarity::Common, weight: 68, zone_pool: &exam::ZONES,
    severity_range: (1,3), base_payout: 100, time_budget_secs: 110., risk_weight: 1.,
    plan_template: procedure::RETRIEVAL,
};

// Future scheduled appointments use scheduled:true and e.g. min_age:Some(60).
// Only playable templates enter the lottery. Draw a tier before weighting eligible rows.
pub(super) const REGISTRY: &[CaseDef] = &[
    FOREIGN,
    CaseDef { id: Kind::Heat, label: "MINOR HEAT SURFACE CARE", target_room: Room3d::Exam,
        weight: 0, severity_range: (1,2), base_payout: 64, time_budget_secs: 75.,
        risk_weight: 0.75, plan_template: &[], ..FOREIGN },
    CaseDef { rarity: Rarity::Uncommon, weight: 70, severity_range: (3,4), base_payout: 118,
        risk_weight: 1.1, ..FOREIGN },
    CaseDef { id: Kind::Align, label: "SIMPLE SHOULDER RESET", target_room: Room3d::Exam,
        rarity: Rarity::Uncommon, weight: 0, zone_pool: &[Shoulder], severity_range: (2,3),
        base_payout: 78, time_budget_secs: 82., plan_template: &[], ..FOREIGN },
    CaseDef { rarity: Rarity::Rare, severity_range: (4,5), base_payout: 142,
        time_budget_secs: 92., risk_weight: 1.25, ..FOREIGN },
];

fn draw<'a>(rows: &'a [CaseDef], age: i32, rng: &mut Dice) -> Option<&'a CaseDef> {
    let eligible = |d: &&CaseDef| d.weight>0 && !d.plan_template.is_empty() && d.min_age.is_none_or(|a| age>=i32::from(a));
    let tiers = POOL.map(|(tier,w)| {
        let total: u32 = rows.iter().filter(eligible).filter(|d| d.rarity==tier).map(|d| d.weight).sum();
        (tier,if total>0 { w } else { 0 },total)
    });
    let total: u32 = tiers.iter().map(|t| t.1).sum();
    if total==0 { return None; }
    let mut ticket = rng.next()%total;
    for (tier,w,pool) in tiers {
        if ticket>=w { ticket -= w; continue; }
        let mut pick = rng.next()%pool;
        for d in rows.iter().filter(eligible).filter(|d| d.rarity==tier) {
            if pick<d.weight { return Some(d); }
            pick -= d.weight;
        }
    }
    None
}

pub(super) fn select(seed: u64, age: i32) -> (&'static CaseDef,TreatmentZone) {
    let mut dice = Dice(seed ^ 0x7d39_8ecc_2375_6d10);
    let def = draw(REGISTRY,age,&mut dice).expect("registry needs an all-age case");
    (def,def.zone_pool[dice.next() as usize%def.zone_pool.len()])
}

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
    pub reputation: i32,
    pub suspicion: i32,
    pub purchases: i32,
    pub purchase_risk: i32,
}

#[derive(Clone,Copy,PartialEq,Eq)]
pub(super) enum CaseVisibility { VisibleThroughClothing, VisibleWhenExposed, RequiresImaging }
pub(super) const XRAY: u8=1;
pub(super) const PROBE: u8=2;
pub(super) const EXTRA_SCAN: &str="UNNECESSARY SCAN   +12 €   +6 SUSPICION";

pub(super) struct Case {
    pub garment: super::garment::Garment,
    pub visibility: CaseVisibility,
    pub spotted: bool,
    extra_scans: u8,
    pub record: CaseRecord,
    pub def: &'static CaseDef,
    pub exam: Exam,
    pub plan: ProcedurePlan,
    pub rhythm: super::rhythm::Rhythm,
    pub rebuild: bool,
    pub practice: bool,
    pub wrong_room: bool,
    pub wrong_exam: bool,
    pub scan: TreatmentZone,
    pub scan_result: bool,
}

fn signature(seed: u64) -> (Kind,TreatmentZone,usize) {
    let chart = PatientChart::new(seed);
    let (def,zone) = select(seed,chart.age);
    (def.id,zone,procedure::Object::new(seed,chart.severity,def.rarity==Rarity::Rare).size)
}

fn next_seed(seed: u64) -> u64 {
    distinct_after(seed,seed.wrapping_add(0x9e3779b97f4a7c15),false)
}

fn distinct_after(seed: u64, mut next: u64, op: bool) -> u64 {
    let previous = signature(seed);
    let name = PatientChart::new(seed).name;
    let build = patient::quirk(seed);
    loop {
        let current = signature(next);
        if current!=previous && (!op || current.0==Kind::Object)
            && patient::quirk(next)!=build && PatientChart::new(next).name!=name { return next; }
        next = next.wrapping_add(1);
    }
}

pub(super) fn admission(c: &crate::career::Career) -> u64 {
    let first = ((c.seed as u64)<<32) ^ (c.day as u64).wrapping_mul(65537);
    (0..c.cases).fold(first,|seed,_| next_seed(seed))
}

impl Case {
    pub fn first(seed: u64) -> Self {
        let chart = PatientChart::new(seed);
        let (def,zone) = select(seed,chart.age);
        let object = procedure::Object::new(seed,chart.severity,def.rarity==Rarity::Rare);
        let mut plan=ProcedurePlan::new(def.plan_template,seed,object,def.time_budget_secs,def.risk_weight);
        let visibility=if Dice(seed^0x5236_bd91).next().is_multiple_of(3) { CaseVisibility::RequiresImaging }
            else if zone==Torso { CaseVisibility::VisibleWhenExposed } else { CaseVisibility::VisibleThroughClothing };
        if visibility==CaseVisibility::RequiresImaging { plan.steps[0].allow_skip=false; }
        Self {
            garment:default(),visibility,spotted:false,extra_scans:0,
            record: CaseRecord {
                seed, chart, decisions: Decisions::default(), receipt: None, appearance_summary: String::new(),
                case_kind: def.label, true_kind: def.id, true_zone: zone, diagnosed_kind: def.id, diagnosed_zone: zone,
                exam_tools_used: Vec::new(), exam_skipped: true, diagnosis_correct: true, reputation: 0, suspicion: 0, purchases: 0, purchase_risk: 0,
            },
            def, exam: Exam::new(seed), rebuild: true, practice: false,
            rhythm: super::rhythm::Rhythm::new(seed,plan.baseline,chart.severity), plan,
            wrong_room: false, wrong_exam: false, scan: zone, scan_result: false,
        }
    }

    pub fn visible(&self) -> bool {
        match self.visibility {
            CaseVisibility::VisibleThroughClothing => true,
            CaseVisibility::VisibleWhenExposed => self.garment.state.exposed(),
            CaseVisibility::RequiresImaging => false,
        }
    }

    pub fn spot(&mut self) {
        if self.visible() && !self.exam.submitted {
            self.spotted=true;
            self.exam.zone=self.zone();
            self.exam.kind=self.record.true_kind;
        }
    }

    pub fn note_scan(&mut self,zone:TreatmentZone, method:u8) -> bool {
        if self.done() || zone!=self.zone() {return false;}
        self.exam.located=true;
        if !(self.spotted || self.visible()) || self.extra_scans&method!=0 {return false;}
        self.extra_scans|=method;
        true
    }

    pub fn scan_charges(&self,bill:&mut Invoice) {
        let n=self.extra_scans.count_ones() as i32;
        bill.payout+=12*n;
        bill.risk+=6*n;
    }

    pub fn site_known(&self) -> bool { self.plan.located || self.visible() || self.spotted }

    pub fn practice(&mut self) {
        if self.exam.submitted { return; }
        if self.def.target_room!=Room3d::Op {
            let seed = self.record.seed;
            *self = Self::first(distinct_after(seed,next_seed(seed),true));
        }
        self.practice = true;
    }

    pub fn placebo(&self) -> bool { self.exam.submitted && self.record.decisions.path==Path::Placebo }
    pub fn done(&self) -> bool { self.placebo() || self.plan.done() }
    pub fn active(&self,room: Room3d) -> bool {
        (self.exam.submitted || self.practice) && self.def.target_room==room
    }

    pub fn fees(&self, game: &crate::game::Game, c: &crate::career::Career) -> Fees {
        let mut fees = Fees::new(game,c,self.record.chart);
        fees.base += self.def.base_payout-FOREIGN.base_payout;
        fees
    }

    pub fn prep_quality(&self) -> i32 {
        let mut total = 0;
        let mut clean = 0;
        for step in &self.plan.steps {
            if step.phase==procedure::Phase::Prep {
                total += 1;
                if !step.skipped && step.completed { clean += 1; }
            }
        }
        100*clean/total.max(1)
    }

    pub fn complications(&self) -> u32 {
        let plan = &self.plan;
        u32::from(plan.critical) + u32::from(plan.flagged) + u32::from(plan.errors>=4)
            + u32::from(!self.record.diagnosis_correct && !self.placebo())
            + plan.steps.iter().filter(|s| s.skipped).count() as u32
    }

    pub fn report(&self,fees: Fees) -> (Invoice,i32) {
        let r = &self.record;
        let mut bill = r.decisions.outcome(r.chart,fees,r.diagnosis_correct);
        let mut rep = if bill.complaint { -3 } else { 2 };
        if !self.placebo() {
            let p = &self.plan;
            let skips = p.steps.iter().filter(|s| s.skipped).count() as i32;
            let penalty = (p.overdue()*0.45).ceil() as i32 + i32::from(p.errors)*4
                + skips*9 + (100-p.accuracy())/5 + p.loss.peak as i32/6
                + 12*i32::from(p.critical);
            bill.payout = (bill.payout-penalty).max(0);
            bill.risk += 7*skips + 4*i32::from(p.flagged) + 10*i32::from(p.critical);
            rep -= (i32::from(p.errors) + skips + (p.overdue()/12.).ceil() as i32
                + 2*i32::from(p.critical)).min(15);
            bill.complaint |= p.critical || p.errors>=8;
        }
        // Room penalties are posted once, with the signed invoice.
        if self.wrong_room { bill.supplies += 28; bill.risk += 18; }
        if self.wrong_exam { rep -= 2; }
        self.scan_charges(&mut bill);
        (bill,rep)
    }

    pub fn settle(&mut self, c: &mut crate::career::Career, fees: Fees) -> bool {
        if !self.done() || !self.exam.submitted || self.record.receipt.is_some() || c.cases>=3 { return false; }
        let (invoice,rep) = self.report(fees);
        let before = c.heat;
        invoice.post(c);
        self.record.reputation = c.adjust_reputation(rep);
        self.record.suspicion = c.heat-before;
        self.record.receipt = Some(invoice);
        true
    }

    pub fn quick_tool(&self) -> Option<ToolId> {
        let s = self.plan.current();
        if self.record.decisions.path==Path::Cheap { s.alternate.or(s.required_tool) }
        else { s.required_tool }
    }

    pub fn kit(&self) -> impl Iterator<Item=ToolId> + '_ {
        let cheap = self.record.decisions.path==Path::Cheap;
        self.def.plan_template.iter().flat_map(move |s| {
            let id = if cheap { s.alternate.or(s.required_tool) } else { s.required_tool };
            let cover = (s.kind==procedure::Action::Seal).then_some(if cheap { ToolId::Pad } else { ToolId::Dressing });
            [id,cover].into_iter().flatten()
        }).filter(|_| (self.exam.submitted || self.practice) && !self.placebo())
    }

    pub fn route(&mut self, room: Room3d) -> Result<(), &'static str> {
        if self.def.target_room==room { return Ok(()); }
        if self.exam.submitted { return Err("CASE ALREADY SIGNED"); }
        if room==Room3d::Op {
            if !self.wrong_room { self.plan.delay += 20.; self.wrong_room = true; }
            Err("EXAM ONLY / ROOM FEE 28 / SUSPICION +18")
        } else {
            if !self.wrong_exam { self.plan.delay += 12.; self.wrong_exam = true; }
            Err("TRANSFER TO OP / REPUTATION -2")
        }
    }

    pub fn submit(&mut self) {
        if self.record.receipt.is_some() { return; }
        if self.practice {
            self.scan_result = false;
            self.plan = Self::first(self.record.seed).plan;
            if self.wrong_exam { self.plan.delay=12.; }
        }
        self.practice = false;
        self.exam.record(&mut self.record);
        self.exam.submitted = true;
        self.scan = self.record.diagnosed_zone;
        self.plan.located = self.exam.located || self.spotted;
        self.record.exam_skipped &= !self.spotted;
    }

    pub fn xray(&mut self,accessible: bool) {
        let matching = self.scan==self.zone();
        if !matching || !self.site_known() { self.exam.vitals.xray(self.scan); }
        self.plan.verify(matching,accessible);
        self.scan_result = !matching || !accessible;
        self.plan.located |= matching;
    }

    pub fn zone(&self) -> TreatmentZone { self.record.true_zone }
    pub fn film(&self) -> Film {
        let r = &self.record;
        let Some(zone) = self.exam.vitals.scanned() else {
            return Film { zone: self.scan, finding: Finding::NoScan };
        };
        let finding = if zone!=r.true_zone { Finding::Normal }
            else if self.done() && !self.placebo() && r.diagnosis_correct { Finding::Resolved(r.true_kind) }
            else { Finding::Affected(r.true_kind) };
        Film { zone,finding }
    }
}

#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn prepare(
    mut commands: Commands, mut clinic: ResMut<super::Clinic>, rooms: Res<Rooms>, mut rig: ResMut<Rig>, mut work: ResMut<Workspace>,
    kit: Res<patient::Kit>, fx: Res<super::fx::Kit>,
    table: Res<TablePlacement>, old: Query<Entity, With<PatientRoot>>,
    window: Single<&Window>, mouse: Res<ButtonInput<MouseButton>>,
    #[cfg(debug_assertions)] keys: Res<ButtonInput<KeyCode>>,
) {
    if rig.room == Room3d::Office { return; }
    let next = window.focused && mouse.just_pressed(MouseButton::Left)
        && ui::button_at(&window, &rig, &work.case) == Some(ui::Button::Next);
    #[cfg(debug_assertions)]
    let next = next || (window.focused && keys.just_pressed(KeyCode::KeyN));
    if next {
        let signed = work.case.record.receipt.is_some();
        let previous = work.case.record.seed;
        let mut seed = next_seed(previous);
        if signed {
            work.advance_day(&mut clinic.game);
            if work.preview.is_none() { seed = distinct_after(previous, admission(&clinic.game.c),false); }
            rig.pending = Some(Station::ExamDoor);
        }
        let practice = !signed && rig.room==Room3d::Op;
        if practice { seed = distinct_after(previous,seed,true); }
        work.return_kit();
        work.bench.clear_patient();
        work.exam_bench.clear_patient();
        work.case = Case::first(seed);
        if practice { work.practice(); }
        work.drawer.close();
        work.notice.1 = 0.;
    }
    if !work.case.rebuild && !table.is_changed() { return; }
    let seed = work.case.record.seed;
    let a = patient::generate_appearance(seed);
    let sockets = patient::spawn_patient_rig(&mut commands, rooms.get(Room3d::Op).root,
        &kit, table.surface(), &a, &mut work.bench, Room3d::Op);
    super::fx::mount(&mut commands, &fx, &sockets, &a.persistent_marks);
    let exam=exam::patient(&mut commands,rooms.get(Room3d::Exam).root,&kit,&a,&mut work.exam_bench);
    let site=exam.get(work.case.zone());
    let object=work.case.plan.object;
    let finding=commands.spawn((ChildOf(site.pivot),super::garment::Finding,patient::Motion,Visibility::Hidden,
        Transform::from_translation(site.local_offset+Vec3::Y*0.008)
            .with_rotation(Quat::from_rotation_y(site.yaw+object.angle))
            .with_scale(Vec3::splat([1.2,1.45,1.7][object.size])))).id();
    super::fx::object_parts(&mut commands,&fx,finding,Some((object.shape,&kit.ink())));
    work.case.exam.quirk = a.quirk;
    #[cfg(debug_assertions)]
    if next && keys.just_pressed(KeyCode::KeyN) {
        println!("{seed} | {} | {} | head {:?}, neck {:.3}, torso {:?}, L {:?}, R {:?}, legs {:?} | {:?}",
            a.quirk, a.appearance_summary, a.head_scale, a.neck_len, a.torso_scale,
            a.left_arm_scale, a.right_arm_scale, a.leg_scale, sockets);
    }
    for entity in &old { commands.entity(entity).despawn(); }
    work.case.record.appearance_summary = a.appearance_summary;
    work.case.rebuild = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visual_confirmation_and_scan_billing() {
        let mut c=Case::first(123);
        c.visibility=CaseVisibility::VisibleWhenExposed;
        c.spot();
        assert!(!c.spotted);
        c.garment.state=super::super::garment::GarmentState::Lifted(0.7);
        c.spot();
        assert!(c.spotted);
        c.submit();
        c.xray(true);
        assert!(c.exam.vitals.scanned().is_none());
        assert!(c.note_scan(c.zone(),PROBE));
        assert!(!c.note_scan(c.zone(),PROBE));
        assert!(c.note_scan(c.zone(),XRAY));
        let mut deep=Case::first(45);
        deep.visibility=CaseVisibility::RequiresImaging;
        deep.spot();
        assert!(!deep.spotted && !deep.note_scan(deep.zone(),XRAY));
    }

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
        let sample = |zone| exam::Reading { id: exam::DiagToolId::Probe,zone,value:42,flag:"LOCKED" };
        case.exam.vitals.last = Some(sample(other));
        case.submit();
        assert_eq!(case.film(),Film { zone: other, finding: Finding::Normal });
        case.exam.vitals.last = Some(sample(site));
        assert_eq!(case.film(),Film { zone: site, finding: Finding::Affected(kind) });
        while !case.plan.done() { case.plan.finish(); }
        assert_eq!(case.film().finding,Finding::Resolved(kind));
        case.record.decisions.path = Path::Placebo;
        assert_eq!(case.film().finding,Finding::Affected(kind));
    }

    #[test]
    fn registry_is_weighted_age_gated_and_varied() {
        let gated = [CaseDef { min_age: Some(60), scheduled:true, ..FOREIGN }];
        assert!(draw(&gated,59,&mut Dice(0)).is_none());
        assert!(draw(&gated,60,&mut Dice(0)).unwrap().scheduled);
        let mut tiers = [0;3];
        let mut exam = 0;
        let mut shapes = std::collections::BTreeSet::new();
        let mut fragments = 0;
        for seed in 0..10000 {
            let c = Case::first(seed);
            let d = c.def;
            tiers[d.rarity as usize] += 1;
            assert!(d.zone_pool.contains(&c.zone()));
            assert!((d.severity_range.0..=d.severity_range.1).contains(&c.record.chart.severity));
            if d.target_room==Room3d::Exam { exam+=1; continue; }
            let o = c.plan.object;
            assert_eq!(o,Case::first(seed).plan.object);
            shapes.insert((o.shape as u8,o.size,c.zone() as u8));
            if o.second { fragments += 1; assert!(c.record.chart.severity>=4); }
        }
        assert_eq!(shapes.len(),36);
        assert!(fragments>200 && exam==0);
        for (n,w) in tiers.into_iter().zip([5500i32,3000,1500]) { assert!((n-w).abs()<200); }
    }

    #[test]
    fn wrong_rooms_and_performance_affect_one_invoice() {
        let fees = Fees { base:100,extras:[(0,0);3] };
        for room in [Room3d::Exam,Room3d::Op] {
            let mut c = Case::first(81);
            if room==Room3d::Exam {
                // Exercise the parked route without adding it back into the draw.
                c.def = REGISTRY.iter().find(|row| row.target_room==room).unwrap();
                c.record.true_kind = c.def.id;
                c.record.case_kind = c.def.label;
            }
            let wrong = if room==Room3d::Exam { Room3d::Op } else { Room3d::Exam };
            assert!(c.route(wrong).is_err());
            assert!(c.route(wrong).is_err());
            assert!(!c.done());
            assert!(c.route(room).is_ok());
            c.exam.kind=c.def.id;
            c.exam.zone=c.zone();
            c.submit();
            let (before,rep) = c.report(fees);
            if room==Room3d::Exam { assert_eq!((before.supplies,before.risk,c.plan.delay),(52,18,20.)); }
            else { assert_eq!((rep,c.plan.delay),(0,12.)); }
            c.plan.mistake("SLIP",16.);
            c.plan.elapsed = c.plan.budget+20.;
            while !c.done() { c.plan.finish(); }
            let (bill,after) = c.report(fees);
            assert!(after<rep && bill.net()<before.net());
            let mut career = crate::career::Career::new(false);
            let cash = career.cash;
            assert!(c.settle(&mut career,fees));
            let once = career.clone();
            assert!(!c.settle(&mut career,fees));
            assert_eq!(career,once);
            assert_eq!(career.cash,cash+bill.net());
        }
    }

    #[test]
    fn rerolls_change_name_build_and_finding() {
        let mut seed = 0;
        for _ in 0..1024 {
            let next = next_seed(seed);
            assert_ne!(signature(next),signature(seed));
            assert_ne!(patient::quirk(next),patient::quirk(seed));
            assert_ne!(PatientChart::new(next).name,PatientChart::new(seed).name);
            seed = next;
        }
    }
}
