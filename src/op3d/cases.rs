//! One seeded admission, one immutable clinical target, one guarded invoice.
use bevy::prelude::*;
use super::{Room3d, Rooms, Workspace, camera::{Rig,Station}, patient::{self,Dice,PatientRoot,TreatmentZone},
    scene::TablePlacement, tools::{ToolId, ToolTier}, ui, procedure::{self,OperationStep,ProcedurePlan},
    chart::{Decisions, Fees, Invoice, Path, PatientChart}, exam::{self,Exam,Kind}};
use TreatmentZone::*;
use super::seam::{Opening,SiteProfile,STANDARD};
use CaseVisibility::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Rarity { Common, Uncommon, Rare }
const POOL: [(Rarity,u32);3] = [(Rarity::Common,55),(Rarity::Uncommon,30),(Rarity::Rare,15)];

#[derive(Clone, Copy)]
pub struct SiteDef {
    pub regions: &'static [TreatmentZone],
    pub profile: SiteProfile,
}
// SCALABILITY: a case resolves its treatment socket once. New regions add a
// socket mapping, vessel vocabulary and film layout in radiograph.rs. Keep
// targets and vessels in the same site-local metres for both views.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum AnatomyRegion { LeftArm, LeftShoulder, Torso }

impl From<TreatmentZone> for AnatomyRegion {
    fn from(zone: TreatmentZone) -> Self {
        match zone {
            Forearm => Self::LeftArm,
            Shoulder => Self::LeftShoulder,
            Torso => Self::Torso,
        }
    }
}

impl AnatomyRegion {
    fn localize(self, hazard: &mut SurgicalHazardSpec) {
        let HazardKind::MajorVessel { .. } = hazard.kind;
        let (label, patched, aborted) = match self {
            Self::LeftArm => ("BRACHIAL ARTERY", "BRACHIAL NICK — PATCHED", "BRACHIAL NICK — ABORTED"),
            Self::LeftShoulder => ("AXILLARY ARTERY", "AXILLARY NICK — PATCHED", "AXILLARY NICK — ABORTED"),
            Self::Torso => ("AORTA", "Aorta nick — patched", "Aorta nick — aborted"),
        };
        // The sensor ID is stable across presentations and never a display label.
        (hazard.label, hazard.patched_note, hazard.aborted_note) = (label, patched, aborted);
    }
}

pub(super) type HazardId = &'static str;

// SCALABILITY: register a hazard in the site profile. Its ID joins the Rapier
// sensor, interrupt and receipt. New kinds supply their own response and score,
// without adding organ flags to Case, HUD or save data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum HazardKind {
    MajorVessel { bleed_rate: f32, repair_pairs_required: usize },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SurgicalHazardSpec {
    pub id: HazardId,
    pub patched_note: &'static str,
    pub aborted_note: &'static str,
    pub label: &'static str,
    pub center: Vec3,
    pub half_length: f32,
    pub radius: f32,
    pub grace_secs: f32,
    pub kind: HazardKind,
}

pub(super) const AORTA: SurgicalHazardSpec = SurgicalHazardSpec {
    id: "aorta", label: "AORTA",
    patched_note: "Aorta nick — patched", aborted_note: "Aorta nick — aborted",
    center: Vec3::new(0., -0.006, 0.011),
    half_length: 0.016, radius: 0.0025, grace_secs: 60.,
    kind: HazardKind::MajorVessel { bleed_rate: 0.85, repair_pairs_required: 1 },
};

#[derive(Clone, Copy)]
pub(super) struct TargetZone {
    pub center: Vec2,
    pub radius: f32,
}

// SCALABILITY: resolve anatomy once at admission, in metres relative to the
// moving socket. Add landmarks, target footprints and hazard rows here. Film,
// contact and world models consume this same plane, never separate pixel offsets.
pub(super) struct CaseAnatomySpec {
    pub region: AnatomyRegion,
    pub half: Vec2,
    pub landmarks: [Vec2; 3],
    pub target_zone: TargetZone,
    pub hazards: Vec<SurgicalHazardSpec>,
    pub anchor: super::seam::SiteAnchor,
}

impl CaseAnatomySpec {
    pub fn resolve(profile: SiteProfile, object: procedure::Object, seed: u64, region: AnatomyRegion) -> Self {
        let half = vec2(profile.half.x, 0.018);
        let mut rng = Dice(seed ^ 0x7d1d_78da);
        let center = if profile.reveal.progressive() {
            vec2((rng.next() % 21) as f32 - 10., (rng.next() % 9) as f32 - 4.) * 0.001
        } else { Vec2::ZERO };
        let mut hazards = profile.hazards.to_vec();
        for h in &mut hazards { region.localize(h); }
        // Flip the layout as a unit so the lower and upper approaches vary.
        if rng.next() & 1 != 0 {
            for hazard in &mut hazards { hazard.center.z *= -1.; }
        }
        Self {
            region, half,
            landmarks: [vec2(-0.88, -0.8), vec2(0.82, -0.67), vec2(-0.62, 0.84)].map(|p| p * half),
            target_zone: TargetZone { center, radius: 0.0045 },
            hazards,
            anchor: super::seam::SiteAnchor::new(profile, object),
        }
    }

    pub fn to_socket(&self, local: Vec2) -> Vec2 {
        self.anchor.seat + Vec2::from_angle(-self.anchor.angle).rotate(local)
    }

    pub fn normalized(&self, local: Vec2) -> Vec2 {
        (local / self.half + Vec2::ONE) * 0.5
    }
}

pub(super) struct CaseSpec {
    pub anatomy: CaseAnatomySpec,
    pub steps: Vec<OperationStep>,
}

const HIDDEN: &[SiteDef] = &[SiteDef { regions: &exam::ZONES, profile: super::seam::INTERNAL }];
#[derive(Clone, Copy, Default)]
pub struct Modifiers {
    pub require_prep: bool,
}
#[derive(Clone, Copy)]
pub(super) struct CaseDef {
    pub id: Kind,
    pub visibility: CaseVisibility,
    pub sites: &'static [SiteDef],
    pub props: &'static [procedure::Shape],
    pub modifiers: Modifiers,
    pub label: &'static str,
    pub target_room: Room3d,
    pub scheduled: bool,
    pub min_age: Option<u8>,
    pub rarity: Rarity,
    pub weight: u32,
    pub severity_range: (i32, i32),
    pub base_payout: i32,
    pub time_budget_secs: f32,
    pub risk_weight: f32,
    pub steps: &'static [OperationStep],
}

impl CaseDef {
    pub fn has_object(&self) -> bool {
        !self.props.is_empty()
    }
    pub fn site(&self) -> SiteDef {
        self.sites[0]
    }
    fn plan(&self, seed: u64, mut object: procedure::Object, zone: TreatmentZone) -> ProcedurePlan {
        let profile = self.site().profile;
        object.angle += profile.reveal.axis();
        if profile.reveal.progressive() && object.second {
            object.fragment_seat = Some(
                object.offset + Vec2::from_angle(-object.angle).rotate(vec2(profile.half.x * 0.815, 0.)),
            );
        }
        let mut plan = ProcedurePlan::new(
            if self.steps.is_empty() { procedure::PREP_ONLY } else { self.steps },
            seed,
            object,
            self.time_budget_secs,
            self.risk_weight,
            CaseAnatomySpec::resolve(profile,object,seed,zone.into()),
        );
        plan.wash.exclude((!profile.reveal.progressive()).then_some(plan.closure.site));
        if self.modifiers.require_prep {
            for step in &mut plan.spec.steps {
                if step.phase == procedure::Phase::Prep {
                    step.allow_skip = false;
                }
            }
        }
        plan
    }
}

const FOREIGN: CaseDef = CaseDef {
    id: Kind::Object,
    label: "EXTERNAL FOREIGN OBJECT",
    props: &[
        procedure::Shape::Pin,
        procedure::Shape::Shard,
        procedure::Shape::Ring,
        procedure::Shape::Bolt,
    ],
    visibility: ExternalVisible,
    sites: &[SiteDef {
        regions: &[Forearm],
        profile: SiteProfile { opening: Opening::Sleeve(Vec2::new(0.048, 0.023)), ..STANDARD },
    }],
    target_room: Room3d::Op,
    scheduled: false,
    min_age: None,
    rarity: Rarity::Common,
    weight: 68,
    modifiers: Modifiers { require_prep: false },
    severity_range: (1, 3),
    base_payout: 100,
    time_budget_secs: 110.,
    risk_weight: 1.,
    steps: procedure::RETRIEVAL,
};

// Future scheduled appointments use scheduled:true and e.g. min_age:Some(60).
// Only playable templates enter the lottery. Draw a tier before weighting eligible rows.
pub(super) const REGISTRY: &[CaseDef] = &[
    FOREIGN,
    CaseDef {
        id: Kind::Heat,
        props: &[],
        label: "MINOR HEAT SURFACE CARE",
        target_room: Room3d::Exam,
        weight: 0,
        severity_range: (1, 2),
        base_payout: 64,
        time_budget_secs: 75.,
        risk_weight: 0.75,
        steps: &[],
        ..FOREIGN
    },
    CaseDef {
        visibility: InternalHidden,
        sites: HIDDEN,
        label: "INTERNAL FOREIGN OBJECT",
        steps: procedure::INTERNAL,
        rarity: Rarity::Uncommon,
        weight: 70,
        severity_range: (3, 4),
        base_payout: 118,
        risk_weight: 1.1,
        ..FOREIGN
    },
    CaseDef {
        id: Kind::Seam,
        label: "SURFACE CLOSURE",
        visibility: Surface,
        props: &[],
        sites: &[SiteDef { regions: &[Torso], profile: STANDARD }],
        weight: 32,
        base_payout: 85,
        steps: procedure::SURFACE,
        ..FOREIGN
    },
    CaseDef {
        id: Kind::Align,
        props: &[],
        label: "SIMPLE SHOULDER RESET",
        target_room: Room3d::Exam,
        rarity: Rarity::Uncommon,
        weight: 0,
        sites: &[SiteDef { regions: &[Shoulder], profile: STANDARD }],
        severity_range: (2, 3),
        base_payout: 78,
        time_budget_secs: 82.,
        steps: &[],
        ..FOREIGN
    },
    CaseDef {
        visibility: InternalHidden,
        sites: HIDDEN,
        label: "INTERNAL FOREIGN OBJECT",
        steps: procedure::INTERNAL,
        rarity: Rarity::Rare,
        severity_range: (4, 5),
        base_payout: 142,
        time_budget_secs: 92.,
        risk_weight: 1.25,
        ..FOREIGN
    },
];

fn draw<'a>(rows: &'a [CaseDef], age: i32, rng: &mut Dice) -> Option<&'a CaseDef> {
    let eligible = |d: &&CaseDef| d.weight>0 && !d.steps.is_empty() && d.min_age.is_none_or(|a| age>=i32::from(a));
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
    (def,def.site().regions[dice.next() as usize%def.site().regions.len()])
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
    pub character: super::patients::CharacterProfile,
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
    pub unnecessary_scans:u8, // One bit per completed imaging method, settled with the invoice.
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub(super) enum CaseVisibility { ExternalVisible, InternalHidden, Surface }
pub(super) const XRAY: u8=1;
pub(super) const PROBE: u8=2;
pub(super) const EXTRA_SCAN: &str="UNNECESSARY SCAN   /   REVIEW RISK";

pub(super) struct Case {
    pub garment: super::garment::Garment,
    pub spotted: bool,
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
    pub film_hidden: bool,
}

fn signature(seed: u64) -> (Kind,TreatmentZone,usize,Room3d) {
    let chart = PatientChart::new(seed);
    let (def,zone) = select(seed,chart.age);
    (def.id,zone,procedure::Object::new(seed,chart.severity,def.rarity==Rarity::Rare,def.props).size,def.target_room)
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
        if current!=previous && (!op || current.3==Room3d::Op)
            && patient::quirk(next)!=build && PatientChart::new(next).name!=name { return next; }
        next = next.wrapping_add(1);
    }
}

// Practice and unsigned Exam cycle between distinct playable presentations.
pub(super) fn cycle_seed(seed:u64)->u64 {
    let row=|n|select(n,PatientChart::new(n).age).0;
    let current=row(seed);
    // Each distinct playable presentation appears once, irrespective of rarity.
    let key=|d:&CaseDef|(d.id,d.visibility);
    let playable=REGISTRY.iter().enumerate().filter(|(i,d)|d.weight>0 && !d.steps.is_empty()
        && !REGISTRY[..*i].iter().any(|r|r.weight>0 && !r.steps.is_empty() && key(r)==key(d)));
    let Some((_,target))=playable.clone().chain(playable).skip_while(|(_,d)|key(d)!=key(current)).nth(1)
        else {return next_seed(seed)};
    seed_for(seed.wrapping_add(1),target)
}

// Keep the seat's presentation in rotation, with a different chart and appearance.
pub(super) fn refill(seed:u64,target:&CaseDef)->u64 {
    seed_for(seed.wrapping_add(0x9e3779b97f4a7c15),target)
}

fn seed_for(mut n:u64,target:&CaseDef)->u64 {
    // A parked or currently ineligible row must never lock the input loop.
    for _ in 0..1024 {
        let def=select(n,PatientChart::new(n).age).0;
        if def.id==target.id && def.visibility==target.visibility {return n;}
        n=n.wrapping_add(1);
    }
    n
}

pub(super) fn admission(c: &crate::career::Career) -> u64 {
    let first = ((c.seed as u64)<<32) ^ (c.day as u64).wrapping_mul(65537);
    (0..c.cases).fold(first,|seed,_| next_seed(seed))
}

impl Case {
    pub fn first(seed: u64) -> Self {
        let (def,zone) = select(seed, PatientChart::new(seed).age);
        Self::from_def(seed, def, zone)
    }

    pub fn from_def(seed: u64, def: &'static CaseDef, zone: TreatmentZone) -> Self {
        let chart = PatientChart::for_visit(seed,Some((def,zone)));
        let mut object = procedure::Object::new(seed,chart.severity,def.rarity==Rarity::Rare,def.props);
        // Keep both lips within the 60 mm skin window at every generated angle.
        object.angle*=0.23;
        object.offset.y*=0.4;
        if !def.has_object() {
            object.offset=Vec2::ZERO;
            object.angle=0.;
            object.second=false;
        }
        let plan=def.plan(seed,object,zone);
        let mut exam=Exam::new(seed);
        exam.kind=def.id;
        Self {
            garment:default(),spotted:false,
            record: CaseRecord {
                character: super::patients::seeded(seed),
                seed, chart, decisions: Decisions::default(), receipt: None, appearance_summary: String::new(),
                case_kind: def.label, true_kind: def.id, true_zone: zone, diagnosed_kind: def.id, diagnosed_zone: zone,
                exam_tools_used: Vec::new(), exam_skipped: true, diagnosis_correct: true, reputation: 0, suspicion: 0, purchases: 0, purchase_risk: 0, unnecessary_scans:0,
            },
            def, exam, rebuild: true, practice: false,
            rhythm: super::rhythm::Rhythm::new(seed,plan.baseline,chart.severity), plan,
            wrong_room: false, wrong_exam: false, scan: zone, scan_result: false, film_hidden: false,
        }
    }

    pub fn guidance(&self)->&'static str {
        match self.def.visibility {
            InternalHidden=>"LOCATE SITE WITH X-RAY OR PROBE",
            Surface if !self.visible()=>"LIFT SHIRT TO INSPECT",
            _=>"INSPECT AND CONFIRM FINDING",
        }
    }

    pub fn visible(&self) -> bool {
        match self.def.visibility {
            ExternalVisible => true,
            Surface => self.garment.state.exposed(),
            InternalHidden => false,
        }
    }

    // The logical grip gate is independent of visibility. The panels provide occlusion.
    pub fn exposed(&self) -> bool {
        self.def.has_object()
            && !self.plan.extracted
            && !self.placebo()
            && (self.slot_open() || self.plan.cutting() && self.plan.incision.progress > 0.)
    }
    pub fn slot_open(&self) -> bool {
        if self.plan.summary.shortcuts.early() { return true; }
        !self.placebo()
            && !self.plan.dressing
            && !self.done()
            && self.plan.current().phase != procedure::Phase::Recovery
            && (!self.plan.closure.site.profile.reveal.progressive() || self.plan.accessed)
    }

    pub fn prop_present(&self) -> bool {
        self.slot_open() && self.def.has_object() && !self.plan.extracted
    }

    pub fn spot(&mut self) {
        if self.visible() && !self.exam.submitted {
            self.spotted=true;
            self.exam.zone=self.zone();
            self.exam.kind=self.record.true_kind;
        }
    }

    pub fn note_scan(&mut self,zone:TreatmentZone, method:u8) -> bool {
        if self.done() || self.exam.submitted {return false;}
        if zone==self.zone() {
            self.exam.located=true;
            self.exam.zone=zone;
        }
        if !(self.spotted || self.visible()) || self.record.unnecessary_scans&method!=0 {return false;}
        self.record.unnecessary_scans|=method;
        true
    }

    pub fn scan_charges(&self,bill:&mut Invoice) {
        let n=self.record.unnecessary_scans.count_ones() as i32;
        bill.payout+=12*n;
        bill.risk+=n;
    }

    pub fn site_known(&self) -> bool { self.plan.located || self.visible() || self.spotted || self.practice && self.slot_open() }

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
        if self.practice { room == Room3d::Op } else { self.exam.submitted && self.def.target_room == room }
    }

    pub fn fees(&self, game: &crate::game::Game, c: &crate::career::Career) -> Fees {
        Fees::new(game, self.def.base_payout + c.rank_pay(), self.record.chart)
    }

    pub fn prep_quality(&self) -> i32 {
        let mut total = 0;
        let mut clean = 0;
        for step in &self.plan.spec.steps {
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
            + plan.summary.complications.len() as u32
            + u32::from(!self.record.diagnosis_correct && !self.placebo())
            + plan.spec.steps.iter().filter(|s| s.skipped).count() as u32
    }

    pub fn report(&self,fees: Fees) -> (Invoice,i32) {
        let r = &self.record;
        let terms = r.character.behavior;
        let mut fees = fees;
        if !self.placebo() { fees.base = terms.payout(fees.base); }
        let mut bill = r.decisions.outcome(r.chart,fees,r.diagnosis_correct);
        // Legacy chart extras use a 100-point scale. Convert once, before
        // applying the ten-point clinic's procedure and character reactions.
        bill.risk = crate::economy::clinic_heat(bill.risk);
        let mut rep = if bill.complaint { -3 } else { 2 };
        if !self.placebo() {
            let p = &self.plan;
            let skips = p.spec.steps.iter().filter(|s| s.skipped).count() as i32;
            let penalty = (p.overdue()*0.45).ceil() as i32 + i32::from(p.errors)*4
                + skips*9 + (100-p.accuracy())/5 + p.loss.peak as i32/6
                + 12*i32::from(p.critical);
            bill.payout = (bill.payout-penalty).max(0);
            bill.risk += skips + i32::from(p.flagged) + i32::from(p.critical);
            let ordinary_risk = bill.risk;
            rep -= (i32::from(p.errors) + skips + (p.overdue()/12.).ceil() as i32
                + 2*i32::from(p.critical)).min(15);
            bill.complaint |= p.critical || p.errors>=8;
            bill = super::clinic_hub::score_procedure(bill, &p.summary);
            let clean = !bill.complaint && r.diagnosis_correct && p.errors == 0 && skips == 0
                && !p.critical && !p.flagged && !self.wrong_room && !self.wrong_exam
                && r.unnecessary_scans == 0 && r.purchase_risk == 0 && bill.risk == 0;
            // Keep any explicit case surcharge above the standard Seal rate.
            if let Some(result) = bill.shortcuts.closure.filter(|r| r.early()) {
                bill.risk -= result.shortcut_suspicion.min(super::chart::EARLY_CLOSE_SUSPICION);
            }
            bill.lines.patient_delta = terms.suspicion(&p.summary, clean);
            bill.risk += bill.lines.patient_delta;
            // A single paperwork credit can never cancel unrelated billing
            // risk or turn an incident into a spotless-work cooldown.
            let eligible = (bill.risk - ordinary_risk).max(0);
            bill.risk -= p.summary.modifiers.incident_relief.min(eligible);
        }
        // Room penalties are posted once, with the signed invoice.
        if self.wrong_room { bill.supplies += 28; bill.risk += 2; }
        if self.wrong_exam { rep -= 2; }
        self.scan_charges(&mut bill);
        (bill,rep)
    }


    pub fn quick_tool(&self) -> Option<ToolId> {
        let s = self.plan.current();
        if self.record.decisions.path==Path::Cheap { s.alternate.or(s.required_tool) }
        else { s.required_tool }
    }

    pub fn kit(&self) -> impl Iterator<Item=ToolId> + '_ {
        let cheap = self.record.decisions.path==Path::Cheap;
        self.plan.spec.steps.iter().flat_map(move |s| {
            let id = if cheap { s.alternate.or(s.required_tool) } else { s.required_tool };
            let cover = (s.kind==procedure::Action::Seal).then_some(if cheap { ToolId::Pad } else { ToolId::Dressing });
            [id,cover].into_iter().flatten()
        }).filter(|_| (self.exam.submitted || self.practice) && !self.placebo())
    }

    pub fn op_blocker(&self) -> Option<&'static str> {
        if self.exam.submitted || self.def.visibility!=InternalHidden { return None; }
        if !self.exam.located { return Some("! LOCATE SITE WITH X-RAY OR PROBE"); }
        (self.exam.zone!=self.zone()).then_some("! SELECT THE IMAGED SITE")
    }

    pub fn route(&mut self, room: Room3d) -> Result<(), &'static str> {
        if room==Room3d::Op && let Some(reason)=self.op_blocker() { return Err(reason); }
        if self.def.target_room==room { return Ok(()); }
        if self.exam.submitted { return Err("CASE ALREADY SIGNED"); }
        if room==Room3d::Op {
            if !self.wrong_room { self.plan.delay += 20.; self.wrong_room = true; }
            Err("EXAM ONLY / ROOM FEE 28 / REVIEW RISK")
        } else {
            if !self.wrong_exam { self.plan.delay += 12.; self.wrong_exam = true; }
            Err("TRANSFER TO OP / REPUTATION -2")
        }
    }

    pub fn submit(&mut self) {
        if self.record.receipt.is_some() { return; }
        if self.practice {
            self.scan_result = false;
            self.plan = Self::from_def(self.record.seed, self.def, self.zone()).plan;
            if self.wrong_exam { self.plan.delay=12.; }
        }
        self.practice = false;
        self.exam.record(&mut self.record);

        self.exam.submitted = true;
        self.scan = self.record.diagnosed_zone;
        self.plan.located = self.exam.located || self.spotted;
        self.record.exam_skipped &= !self.spotted;
    }

    // Returning to the hub abandons this attempt, never the signed diagnosis.
    pub fn restart_operation(&mut self) {
        self.plan = Self::from_def(self.record.seed, self.def, self.zone()).plan;
        self.plan.located = self.exam.located || self.spotted;
        self.scan_result = false;
        self.film_hidden = false;
        self.rebuild = true;
        if self.wrong_exam { self.plan.delay = 12.; }
    }

    pub fn xray(&mut self,accessible: bool) {
        let matching = self.scan==self.zone();
        if !matching || !self.site_known() { self.exam.vitals.xray(self.scan); }
        self.plan.verify(matching,accessible);
        self.scan_result = !matching || !accessible;
        self.plan.located |= matching;
    }

    pub fn zone(&self) -> TreatmentZone { self.record.true_zone }
    pub fn show_film(&self) -> bool {
        self.scan_result || (self.plan.cutting() && !self.plan.interrupted() && !self.film_hidden)
    }

    pub fn film(&self) -> Film {
        let r = &self.record;
        let Some(zone) = self.exam.vitals.scanned() else {
            return Film { zone: self.scan, finding: Finding::NoScan };
        };
        let finding = if zone!=r.true_zone { Finding::Normal }
            else if self.done() && !self.plan.aborted() && !self.placebo() && r.diagnosis_correct { Finding::Resolved(r.true_kind) }
            else { Finding::Affected(r.true_kind) };
        Film { zone,finding }
    }
}

#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn prepare(
    mut commands: Commands, clinic: Res<super::Clinic>, rooms: Res<Rooms>, mut rig: ResMut<Rig>, mut work: ResMut<Workspace>,
    kit: Res<patient::Kit>, fx: Res<super::fx::Kit>, mut hub: ResMut<super::clinic_hub::ClinicState>,
    mut meshes: ResMut<Assets<Mesh>>, table: Res<TablePlacement>, old: Query<Entity, With<PatientRoot>>,
    window: Single<&Window>, mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>, view:Option<Res<super::clinic_fps::LocalView>>,
) {
    if rig.room == Room3d::Office { return; }
    let walking=rig.room==Room3d::ClinicHub;
    let next = window.focused && mouse.just_pressed(MouseButton::Left)
        && ui::button_at(&window, &rig, &work.case) == Some(ui::Button::Next);
    let cycle=window.focused && keys.just_pressed(KeyCode::F6) && !work.case.exam.submitted;
    let next = next || cycle || (cfg!(debug_assertions) && window.focused && !work.case.exam.submitted && keys.just_pressed(KeyCode::KeyN));
    if next && !walking && !view.is_some_and(|v|v.gliding()) {
        let signed = work.case.record.receipt.is_some();
        let previous = work.case.record.seed;
        let mut seed = next_seed(previous);
        if signed {
            if work.preview.is_none() { seed = distinct_after(previous, admission(&clinic.game.c),false); }
            rig.pending = Some(Station::ExamDoor);
        }
        let practice = !signed && rig.room==Room3d::Op;
        if practice { seed = distinct_after(previous,seed,true); }
        if cycle { seed=cycle_seed(previous); }
        rig.go(Station::Overview,&table);
        rig.bump=0.;
        work.bench.drop_floor();
        work.exam_bench.drop_floor();
        work.return_kit();
        work.bench.clear_patient();
        work.exam_bench.clear_patient();
        work.case = Case::first(seed);
        if work.test_cash.is_none() { hub.refresh_funds(&work, &clinic.game); }
        if !signed && !practice && work.test_cash.is_none() {
            work.case.record.character = hub.replace_unsigned(seed);
        }
        if practice { work.practice(); }
        work.drawer.close();
        work.notice = (work.case.def.label,2.);
    }
    if !work.case.rebuild && !table.is_changed() { return; }
    work.case.plan.summary.modifiers = work.career(&clinic.game).survival.owned_upgrades.modifiers();
    let seed = work.case.record.seed;
    let a = patient::appearance_for(seed, work.case.record.character.appearance);
    let object = work.case.plan.object;
    work.bench.prepare_pan(object);
    let work = &mut *work;
    work.bench.supply_blades(work.preview.as_ref().unwrap_or(&clinic.game.c));
    for id in super::tools::CATALOG {
        if id.tier() == super::tools::ToolTier::Proper {
            let tool = id.quote(work.career(&clinic.game));
            work.bench.stock(tool);
        }
    }
    let sockets = patient::spawn_patient_rig(
        &mut commands,
        rooms.get(Room3d::Op).root,
        &kit,
        table.surface(),
        &a,
        &mut work.bench,
        Room3d::Op,
    );
    let radius = sockets.get(work.case.zone()).half.z;
    work.case.plan.spec.anatomy.anchor.radius = radius;
    work.case.plan.closure.site.radius = radius;
    let socket = sockets.get(work.case.zone());
    let sheet = meshes.add(super::geometry::surgical_drape(&sockets, socket));
    let frame = super::garment::opening(
        &mut commands,
        &kit,
        &sockets,
        socket,
        work.case.plan.closure.site,
        kit.gown(&a),
    );
    super::fx::mount(&mut commands, &fx, &sockets, &a.persistent_marks, &work.case, sheet, frame);
    let exam = exam::patient(&mut commands, rooms.get(Room3d::Exam).root, &kit, &a, &mut work.exam_bench);
    let site = exam.get(work.case.zone());
    let anchor = work.case.plan.closure.site;
    if !anchor.profile.reveal.progressive() {
        let frame = super::garment::opening(&mut commands, &kit, &exam, site, anchor, kit.gown(&a));
        let finding = commands
            .spawn((ChildOf(site.pivot), super::garment::Finding, patient::Motion, Visibility::Hidden, frame))
            .id();
        super::fx::exam_site(
            &mut commands,
            &fx,
            finding,
            anchor,
            work.case.plan.object,
            work.case.def.has_object(),
        );
    }
    work.case.exam.quirk = a.quirk;
    #[cfg(debug_assertions)]
    if next && !work.case.exam.submitted && keys.just_pressed(KeyCode::KeyN) {
        println!("{seed} | {} | {} | head {:?}, neck {:.3}, torso {:?}, L {:?}, R {:?}, legs {:?} | {:?}",
            a.quirk, a.appearance_summary, a.head_scale, a.neck_len, a.torso_scale,
            a.left_arm_scale, a.right_arm_scale, a.leg_scale, sockets);
    }
    for entity in &old { commands.entity(entity).despawn(); }
    work.case.record.appearance_summary = a.appearance_summary;
    work.case.rebuild = false;
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    fn example(v:CaseVisibility)->Case {
        (0..1000).map(Case::first).find(|c|c.def.visibility==v).unwrap()
    }

    #[test]
    fn visibility_imaging_route_and_access_are_independent() {
        use super::super::garment::GarmentState;
        use procedure::Action::*;
        for v in [ExternalVisible,InternalHidden] {
            let mut c=example(v);
            let external=v==ExternalVisible;
            assert_eq!(matches!(c.def.site().profile.opening,Opening::Sleeve(_)),external);
            for state in [GarmentState::Covered,GarmentState::Lifted(0.9),GarmentState::Removed] {
                c.garment.state=state;
                assert_eq!((c.visible(),c.prop_present(),c.slot_open()),(external,external,external));
            }
            c.spot();
            assert_eq!(c.spotted,external);
            assert_eq!(c.route(Room3d::Op).is_ok(),external);
            let zone=c.zone();
            c.exam.vitals.xray(zone);
            for method in [XRAY,PROBE] {
                assert_eq!(c.note_scan(zone,method),external);
                assert!(!c.note_scan(zone,method));
            }
            assert_eq!(c.record.unnecessary_scans,if external {XRAY|PROBE} else {0});
            assert_eq!(c.film().finding,Finding::Affected(c.def.id));
            assert_eq!((c.visible(),c.prop_present(),c.slot_open()),(external,external,external));
            assert!(c.route(Room3d::Op).is_ok());
            c.submit();
            c.xray(true);
            assert_eq!(c.plan.current().kind,Clean);
            assert_eq!(c.prop_present(),external);
            c.plan.finish();
            if !external {
                assert_eq!(c.plan.current().kind,Access);
                assert!(!c.prop_present() && !c.slot_open());
                for _ in 0..2 {
                    for i in 0..=24 {
                        c.plan.access(Some(vec2((i as f32/12.-1.)*0.038,0.)),i==0,true,0.02);
                        if c.plan.cutting() {assert!(!c.prop_present());}
                    }
                    c.plan.access(None,false,false,0.02);
                }
                assert!(c.plan.incision.complete() && c.prop_present());
            }
            assert_eq!(c.plan.current().kind,Extract);
            assert!(c.prop_present() && c.slot_open());
            c.plan.finish();
            assert!(!c.prop_present() && c.slot_open());
        }
    }

    #[test]
    fn prepped_fields_have_no_automatic_emission_or_prop_change() {
        for v in [ExternalVisible,InternalHidden,Surface] {
            let mut c=example(v);
            c.xray(true);
            let before=(c.slot_open(),c.prop_present());
            let mut effects=Vec::new();
            for point in [vec2(-0.09,-0.014),vec2(0.09,-0.014),vec2(0.09,0.014),vec2(-0.09,0.014)] {
                c.plan.tick(0.02,Some(procedure::Contact {pinch:false, id:ToolId::Swab,point,speed:0.1}),1,&mut effects);
                if c.plan.wash.complete(){break;}
            }
            assert!(c.plan.wash.complete());
            for i in 0..180 {
                let held=(i<30).then_some(procedure::Contact {pinch:false, id:ToolId::Swab,point:Vec2::ZERO,speed:0.});
                c.plan.tick(1./60.,held,1,&mut effects);
                assert_eq!((c.slot_open(),c.prop_present()),before);
                assert_eq!((c.plan.loss.value,c.plan.loss.trace_end,c.plan.errors),(0.,0.,0));
            }
            assert_eq!(c.plan.cutting(),v==InternalHidden);
        }
    }

    #[test]
    fn access_spreads_during_the_second_stroke_and_can_pause_resume_and_reset() {
        let mut c=example(InternalHidden);
        c.xray(true);
        c.plan.finish();
        let point=|u:f32,z|Some(vec2((u*2.-1.)*0.038,z));
        let dt=1./60.;
        c.plan.access(Some(vec2(0.06,0.)),true,true,dt);
        assert!(c.plan.incision.hint);
        for i in 0..=30 {c.plan.access(point(i as f32/30.,0.),i==0,true,dt);}
        c.plan.access(None,false,false,dt);
        assert_eq!((c.plan.incision.mark,c.plan.incision.progress,c.plan.loss.trace_end),(1.,0.,0.));
        assert!(!c.slot_open() && !c.prop_present());
        c.plan.access(None,false,false,dt);
        for i in 0..=7 {c.plan.access(point(i as f32/30.,0.),i==0,true,dt);}
        let mid=c.plan.incision.progress;
        assert!((0.20..0.26).contains(&mid));
        c.plan.access(point(0.9,0.02),false,false,dt);
        c.plan.access(point(0.3,0.),false,false,dt);
        c.plan.access(None,false,false,dt);
        assert_eq!(mid,c.plan.incision.progress);
        assert_eq!(mid,c.plan.loss.trace_end);
        assert!(c.exposed() && !c.slot_open() && !c.prop_present() && !c.plan.incision.dragging);
        let reset=Case::first(c.record.seed);
        assert_eq!((reset.plan.incision.mark,reset.plan.incision.progress,reset.plan.loss.trace_end),(0.,0.,0.));
        assert!(!reset.prop_present() && !reset.plan.focused());
        for i in 7..=30 {
            let last=c.plan.incision.progress;
            c.plan.access(point(i as f32/30.,0.),i==7,true,dt);
            assert!(last<=c.plan.incision.progress);
            assert_eq!(c.prop_present(),c.plan.incision.progress>=0.95);
        }
        assert!(c.plan.incision.complete() && c.plan.incision.spread==1.);
        assert!(c.plan.accessed && c.prop_present());
        assert_eq!(c.plan.current().kind,procedure::Action::Extract);
    }

    #[test]
    fn shoulder_variant_uses_site_prop_and_prep_data() {
        use super::super::{
            procedure::{Object, Shape},
            seam::{ClosureSpec, INTERNAL, RevealSpec},
        };
        const VARIANT: CaseDef = CaseDef {
            sites: &[SiteDef {
                regions: &[Shoulder],
                profile: SiteProfile {
                    closure: ClosureSpec { pairs: 3, pitch: 0.012, ..INTERNAL.closure },
                    reveal: RevealSpec::ProgressiveSlit { axis: 0.12, unlock: 0.95 },
                    ..INTERNAL
                },
            }],
            props: &[Shape::Ring],
            modifiers: Modifiers { require_prep: true },
            visibility: InternalHidden,
            steps: procedure::INTERNAL,
            ..FOREIGN
        };
        let mut c = Case::first(81);
        c.def = &VARIANT;
        c.record.true_zone = c.def.site().regions[0];
        let object = Object { offset: Vec2::ZERO, angle: 0., ..Object::new(81, 1, false, c.def.props) };
        c.plan = c.def.plan(81, object, c.zone());
        assert_eq!((c.zone(), c.plan.object.shape), (Shoulder, Shape::Ring));
        assert_eq!(c.plan.closure.site.profile.pairs, 3);
        assert_eq!(c.plan.closure.site.angle, 0.12);
        c.scan = c.zone();
        c.xray(true);
        assert!(!c.plan.skip());
        c.plan.finish();
        let at = |u: f32| Some(vec2((u - 0.5) * 0.076, 0.));
        for _ in 0..2 {
            for j in 0..=32 {
                c.plan.access(at(j as f32 / 32.), j == 0, true, 0.016);
            }
            c.plan.access(None, false, false, 0.016);
        }
        assert!(c.prop_present() && c.exposed());
    }

    #[test]
    fn brush_crossing_external_seat_reaches_threshold_without_moving_prop() {
        let mut tested=0;
        for mut c in (0..256).map(Case::first).filter(|c|c.def.visibility==ExternalVisible) {
            c.xray(true);
            let obj=c.plan.object;
            let mut effects=vec![];
            for point in [obj.offset,vec2(-0.09,-0.014),vec2(0.09,-0.014),vec2(0.09,0.014),vec2(-0.09,0.014)] {
                c.plan.tick(0.02,Some(procedure::Contact {pinch:false, id:ToolId::Swab,point,speed:0.1}),1,&mut effects);
                assert!(c.prop_present() && c.slot_open());
                assert_eq!(c.plan.object.offset,obj.offset);
                if c.plan.wash.complete(){break;}
            }
            assert!(c.plan.wash.coverage()>=0.9);
            assert_eq!(c.plan.current().kind,procedure::Action::Extract);
            tested+=1;
        }
        assert!(tested>50);
    }

    pub(in crate::op3d) fn field_app() -> (App,u64) {
        use super::super::{Clinic, Game, clinic_hub::ClinicState, fx, style::MeshCache};
        let mut app = App::new();
        let mut meshes = Assets::default();
        let mut mats = Assets::default();
        let mut cache = MeshCache::default();
        let models = patient::Kit::new(&mut cache, &mut meshes, &mut mats);
        let field = fx::Kit::new(&mut cache, &mut meshes, &mut mats, &mut Assets::default(), &models);
        let mut game = Game::new(None);
        let mut work = Workspace { case: example(InternalHidden), ..default() };
        work.practice();
        let original = work.case.record.seed;
        let mut rig = Rig::default();
        rig.go(Station::Patient, &TablePlacement::default());
        rig.zoom = 1.;
        let rooms = Rooms::spawn(&mut app.world_mut().commands());
        app.world_mut().spawn(Window { focused: true, ..default() });
        work.take_tool(&mut game, ToolId::Forceps).unwrap();
        app.insert_resource(work)
            .insert_resource(rooms)
            .insert_resource(rig)
            .insert_resource(Clinic {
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
            })
            .insert_resource(models)
            .insert_resource(field)
            .insert_resource(meshes)
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<TablePlacement>()
            .init_resource::<ClinicState>()
            .init_resource::<Time>()
            .init_resource::<fx::GoreLevel>()
            .init_resource::<fx::SurfaceStainCanvas>()
            .add_systems(Update, (prepare, fx::sync, fx::seam_view).chain());
        app.update();
        (app, original)
    }

    #[test]
    fn early_finish_keeps_only_real_bridges_and_open_eyelets_through_report() {
        use super::super::fx::Part;
        let (mut app, _) = field_app();
        {
            let mut work = app.world_mut().resource_mut::<Workspace>();
            let p = &mut work.case.plan;
            while !p.suturing() {
                p.finish();
            }
            p.sew_pair(1);
            p.sew_pair(4);
            p.finish_seal().unwrap();
        }
        // Dressing, count, then the report. An arbitrary noncontiguous mask must survive.
        for _ in 0..3 {
            app.update();
            let world = app.world_mut();
            let mut eyes = [0; 5];
            let mut bridges = [0; 5];
            for (part, vis) in world.query::<(&Part, &Visibility)>().iter(world) {
                if *vis == Visibility::Hidden {
                    continue;
                }
                match *part {
                    Part::Eye(e) => eyes[e.pair] += 1,
                    Part::Thread(pair, _) => bridges[pair] += 1,
                    Part::Needle | Part::Preview | Part::Handle => panic!("stale pointer"),
                    _ => {}
                }
            }
            assert_eq!(eyes, [2, 0, 2, 2, 0]);
            assert_eq!(bridges.map(|n| n > 0), [false, true, false, false, true]);
            world.resource_mut::<Workspace>().case.plan.finish();
        }
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::F6);
        app.update();
        let work = app.world().resource::<Workspace>();
        assert_eq!(work.case.plan.summary.shortcuts, Default::default());
        assert_eq!(work.case.plan.closure.count(), 0);
    }

    #[test]
    fn f6_during_access_replaces_the_rig_and_releases_tools_and_zoom() {
        use super::super::fx;
        let (mut app, original)=field_app();
        let world = app.world_mut();
        let mut props = world.query_filtered::<(Entity, &Visibility, &Transform), With<fx::Seated>>();
        let (id, visible, pose) = props.iter(world).next().unwrap();
        assert_eq!(*visible, Visibility::Hidden);
        let seat = *pose;
        {
            let mut work = world.resource_mut::<Workspace>();
            let c = &mut work.case;
            c.scan = c.zone();
            c.xray(true);
            c.plan.finish();
            for end in [0.038, -0.024] {
                c.plan.access(Some(vec2(-0.038, 0.)), true, true, 0.016);
                c.plan.access(Some(vec2(end, 0.)), false, true, 0.016);
                c.plan.access(None, false, false, 0.016);
            }
            assert!(c.exposed() && !c.prop_present());
            c.plan.choose_blade(ToolId::CheapScalpel);
            let z = c.plan.spec.anatomy.hazards[0].center.z;
            c.plan.access(Some(vec2(-0.03, z)), true, true, 0.016);
            c.plan.access(Some(vec2(0., z)), false, true, 0.016);
            assert!(c.plan.interrupted());
            assert!(c.plan.blade_fee() > 0);
        }
        app.update();
        let world = app.world_mut();
        let (_, visible, pose) = props.get(world, id).unwrap();
        assert_eq!((*visible, *pose), (Visibility::Inherited, seat));
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::F6);
        app.update();
        let world = app.world_mut();
        assert!(props.iter(world).next().is_none());
        assert_eq!(world.query::<&PatientRoot>().iter(world).count(), 2);
        let work = world.resource::<Workspace>();
        let c = &work.case;
        assert_eq!(c.record.seed, cycle_seed(original));
        assert_eq!(c.record.appearance_summary, patient::appearance_for(c.record.seed,c.record.character.appearance).appearance_summary);
        assert!(work.bench.held().is_none() && c.def.visibility == Surface);
        assert!(c.plan.active_interrupt.is_none() && c.plan.summary.complications.is_empty() && c.plan.blade_fee() == 0);
        assert_eq!(c.plan.summary.shortcuts, Default::default());
        assert_eq!(c.plan.closure.count(), 0);
        assert_eq!((c.plan.incision.path.mask, c.plan.incision.spread, c.plan.displacement(false)), (0, 0., Vec3::ZERO));
        assert_eq!(world.resource::<Rig>().zoom, 0.);
        assert!(!world.resource::<Rig>().zoomed());
    }

    #[test]
    fn case_cycle_loads_registry_templates_and_resets_contact() {
        let mut c=example(ExternalVisible);
        for v in [InternalHidden,Surface,ExternalVisible] {
            c.plan.wash.stamp(Vec2::ZERO,Vec2::ZERO,0.1);
            let s=&mut c.plan.closure;
            s.armed=true;
            let e=super::super::seam::Edge{pair:1,side:false};
            s.pointer(Some(s.point(e)),true,false);
            s.pointer(Some(s.point(e.opposite())),false,true);
            assert_eq!(s.count(),1);
            c=Case::first(cycle_seed(c.record.seed));
            assert_eq!(c.def.visibility,v);
            assert_eq!(c.plan.wash.coverage(),0.);
            let s=&c.plan.closure;
            assert!(!s.armed && s.selected.is_none() && s.tip.is_none() && s.count()==0);
            assert!(c.plan.spec.steps.iter().map(|s|s.kind).eq(c.def.steps.iter().map(|s|s.kind)));
            assert_eq!(c.plan.spec.steps.iter().any(|s|s.kind==procedure::Action::Extract),v!=Surface);
            assert_eq!(c.plan.spec.steps.iter().any(|s|s.kind==procedure::Action::Access),v==InternalHidden);
        }
    }

    #[test]
    fn budget_kit_costs_less_and_only_actual_contact_wears_the_edge() {
        use super::super::chart::OFFICE_PREP_SUSPICION;
        let mut results = Vec::new();
        for path in [Path::Proper, Path::Cheap] {
            let mut c = example(InternalHidden);
            c.exam.decisions.path = path;
            c.exam.zone = c.zone();
            c.exam.located = true;
            c.submit();
            c.plan.finish();
            let id = c.quick_tool().unwrap();
            let fees = Fees { base: 150, extras: [(0, 0); 3] };
            let before = c.report(fees).0;
            assert_eq!(before.shortcuts, Default::default());
            assert_eq!(id, if path == Path::Cheap { ToolId::Wipe } else { ToolId::Swab });
            let p = &mut c.plan;
            for _ in 0..120 {
                p.tick(0.03, Some(procedure::Contact {pinch:false,  id, point: Vec2::ZERO, speed: 0. }), 1, &mut vec![]);
                if p.wash.coverage() > 0. {
                    break;
                }
            }
            assert!(p.wash.coverage() > 0.);
            assert_eq!(p.summary.shortcuts.office_prep, path == Path::Cheap);
            assert_eq!(p.loss.value, 0.);
            assert!(p.loss.drops.iter().all(|d| d.radius == 0.));
            p.finish();
            p.choose_blade(if path == Path::Cheap { ToolId::CheapScalpel } else { ToolId::Scalpel });
            let h = p.closure.site.profile.half.x;
            for pass in 0..2 {
                p.access(Some(vec2(-h, 0.)), true, true, 0.016);
                p.access(Some(vec2(h, 0.)), false, true, 0.016);
                p.access(None, false, false, 0.016);
                if pass == 0 {
                    assert_eq!((p.incision.progress, p.loss.value), (0., 0.));
                    assert_eq!(p.blade_fee(),0);
                }
            }
            assert!(p.accessed);
            p.tick(0.016, None, 0, &mut vec![]);
            let launched = p.loss.drops.iter().filter(|d| d.radius > 0.).count();
            results.push((before.supplies, p.summary.cut.deviation(), p.loss.peak, launched));
            let bill = c.report(fees).0;
            assert_eq!(bill.lines.fees, if path == Path::Cheap { 0 } else { super::super::tools::PRECISION.use_cost });
            assert_eq!(bill.risk - before.risk, if path == Path::Cheap { OFFICE_PREP_SUSPICION } else { 0 });
        }
        let (clean, cheap) = (results[0], results[1]);
        assert!(cheap.0 < clean.0 && cheap.1 == clean.1 && cheap.2 > clean.2 && cheap.3 > clean.3);
    }

    #[test]
    fn visual_confirmation_and_scan_billing() {
        let mut c=example(Surface);
        c.spot();
        assert!(!c.spotted);
        c.garment.state=super::super::garment::GarmentState::Lifted(0.7);
        c.spot();
        assert!(c.spotted);
        assert!(c.note_scan(c.zone(),PROBE));
        assert!(!c.note_scan(c.zone(),PROBE));
        assert!(c.note_scan(c.zone(),XRAY));
        c.submit();
        c.xray(true);
        assert!(c.exam.vitals.scanned().is_none());
        let mut deep=example(InternalHidden);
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
            assert!(d.site().regions.contains(&c.zone()));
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
            if room==Room3d::Exam { assert_eq!((before.supplies,before.risk,c.plan.delay),(52,2,20.)); }
            else { assert_eq!((rep,c.plan.delay),(0,12.)); }
            c.plan.mistake("SLIP",16.);
            c.plan.elapsed = c.plan.budget+20.;
            while !c.done() { c.plan.finish(); }
            let (bill,after) = c.report(fees);
            assert!(after<rep && bill.net()<before.net());
            let mut career = crate::career::Career::new(false);
            let cash = career.cash;
            assert!(super::super::clinic_hub::resolve_procedure_outcome(&mut c,&mut career,fees));
            let once = career.clone();
            assert!(!super::super::clinic_hub::resolve_procedure_outcome(&mut c,&mut career,fees));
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
