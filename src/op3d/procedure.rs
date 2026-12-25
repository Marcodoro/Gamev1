//! Step templates and contact rules. Positions are metres in the socket plane.
//! No drawing, collider edits or Career writes belong to a procedure.
use bevy::prelude::*;
use super::{patient::Dice, tools::{ToolId::{self,*}, ToolTier}};
use super::loss::Loss;
use super::seam::{AccessMode, Closure, Incision};
use super::tools::{self, ToolSpec};
use super::cases::{CaseSpec, CaseAnatomySpec, HazardId, HazardKind, SurgicalHazardSpec};

const CALM_SECONDS: f32 = 4.;
const REPAIR_CONTROL_SECONDS: f32 = 6.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Phase { Prep, Core, Close, Recovery }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Action { Verify, Clean, Access, Extract, Seal, Count }

#[derive(Clone, Copy)]
pub(super) struct OperationStep {
    pub phase: Phase,
    pub kind: Action,
    pub access_mode: AccessMode,
    pub label: &'static str,
    pub instruction: &'static str,
    pub required_tool: Option<ToolId>,
    pub alternate: Option<ToolId>,
    pub progress: f32,
    pub tolerance: f32,
    pub allow_skip: bool,
    pub skipped: bool,
    pub completed: bool,
    pub mistakes: u16,
    pub time_penalty: f32,
}

use Action::*;
use Phase::*;
const fn step(phase: Phase, kind: Action, label: &'static str, instruction: &'static str,
    tools: Option<(ToolId,Option<ToolId>)>, tolerance: f32, allow_skip: bool) -> OperationStep {
    let (required_tool,alternate) = match tools { Some((id,alt)) => (Some(id),alt), None => (None,None) };
    OperationStep { access_mode:AccessMode::None, phase, kind, label, instruction, required_tool, alternate, tolerance, allow_skip,
        progress: 0., skipped: false, completed: false, mistakes: 0, time_penalty: 0. }
}

const CHECK: OperationStep=step(Prep,Verify,"CHECK AND PREP","CHECK SITE AND KIT",None,0.,true);
const WASH: OperationStep=step(Prep,Clean,"DISINFECT","SWEEP UNTOUCHED AREAS",Some((Swab,Some(Wipe))),0.038,true);
const OPEN: OperationStep=OperationStep {access_mode:AccessMode::ScalpelIncision,
    ..step(Core,Access,"ACCESS SITE","PLAN ON SKIN",None,0.,false)};
const REMOVE: OperationStep=step(Core,Extract,"LOCATE AND EXTRACT","GRIP OBJECT / PULL SLOWLY",Some((Forceps,Some(Pliers))),0.035,false);
const SUTURE: OperationStep=step(Close,Seal,"CLOSE AND DRESS","SELECT EDGE A",Some((Strip,Some(Tape))),0.,false);
const RETURN: OperationStep=step(Recovery,Count,"TOOL COUNT","RETURN TOOLS / LET VITALS SETTLE",None,0.,false);

pub(super) const PREP_ONLY: &[OperationStep] = &[WASH, RETURN];
pub(super) const RETRIEVAL: &[OperationStep] = &[CHECK,WASH,REMOVE,SUTURE,RETURN];
pub(super) const INTERNAL: &[OperationStep] = &[
    OperationStep {allow_skip:false,..CHECK},WASH,OPEN,REMOVE,SUTURE,RETURN,
];
pub(super) const SURFACE: &[OperationStep] = &[CHECK,WASH,SUTURE,RETURN];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Shape {
    Pin,
    Shard,
    Ring,
    Bolt,
}

use super::style::{MeshId, MeshSource};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Finish {
    Steel,
    Slate,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub source: MeshSource,
    pub half: Vec3,
    pub seat: Vec3,
    pub lift: Vec3,
    pub finish: Finish,
}
impl PropDef {
    const fn new(shape: Shape, r: f32, w: f32) -> Self {
        Self {
            source: MeshSource::Procedural(MeshId::Prop(shape)),
            half: Vec3::new(0.024, r, w),
            seat: Vec3::new(0., -0.0058, 0.),
            lift: Vec3::new(EXTRACT_DISTANCE, 0.030, 0.),
            finish: Finish::Steel,
        }
    }
    pub fn hit(self, delta: Vec2, scale: f32, pad: f32) -> bool {
        (delta.abs() - self.half.xz() * scale).max(Vec2::ZERO).length_squared() <= pad * pad
    }
    pub fn pose(self, internal: bool, scale: f32, grip: f32) -> Transform {
        let mut seat = self.seat;
        // Internal stock sits below the parting panels, including the raised head.
        let sy = if internal { scale.min(0.0039 / self.half.y) } else { scale };
        if !internal {
            seat.y = self.half.y * scale * 0.68 + 0.0007;
        }
        seat.y += grip * self.lift.y;
        Transform::from_translation(seat).with_scale(vec3(scale, sy, scale))
    }
}
pub const PROPS: [PropDef; 4] = [
    PropDef::new(Shape::Pin, 0.0055, 0.0055),
    PropDef { finish: Finish::Slate, ..PropDef::new(Shape::Shard, 0.0031, 0.0102) },
    PropDef::new(Shape::Ring, 0.0029, 0.0111),
    PropDef::new(Shape::Bolt, 0.0091, 0.0085),
];
impl Shape {
    pub fn def(self) -> PropDef {
        PROPS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Object {
    pub shape: Shape,
    pub size: usize,
    pub offset: Vec2,
    pub angle: f32,
    pub tightness: f32,
    pub second: bool,
    pub fragment_seat: Option<Vec2>,
}

impl Object {
    pub fn new(seed: u64, severity: i32, rare: bool, pool: &[Shape]) -> Self {
        let mut rng = Dice(seed ^ 0x31a5_07a1_9721);
        let roll = rng.next() as usize;
        let shape = if pool.is_empty() { Shape::Pin } else { pool[roll % pool.len()] };
        let size = rng.next() as usize % 3;
        let offset = vec2((rng.next() % 79) as f32 - 50., (rng.next() % 15) as f32 - 7.) * 0.001;
        let angle = ((rng.next() % 121) as f32 - 60.).to_radians();
        let tightness = (rng.next() % 101) as f32 * 0.01;
        Self {
            shape,
            size,
            offset,
            angle,
            tightness,
            fragment_seat: None,
            second: (rare || severity >= 4) && rng.next() % 100 < 48,
        }
    }

    pub fn prop(self, fragment: bool) -> PropDef {
        if fragment { Shape::Shard } else { self.shape }.def()
    }
    pub fn scale(self) -> f32 {
        [0.85, 1., 1.08][self.size]
    }
    pub fn piece_scale(self, fragment: bool) -> f32 {
        if !fragment {
            self.scale()
        } else if self.fragment_seat.is_some() {
            0.19
        } else {
            0.53
        }
    }
    pub fn fragment(self) -> Vec2 {
        if let Some(p) = self.fragment_seat {
            return p;
        }
        vec2(if self.offset.x >= 0. { -0.058 } else { 0.058 }, -0.009)
    }

    pub fn origin(self, fragment: bool) -> Vec2 {
        if fragment { self.fragment() } else { self.offset }
    }
    pub fn direction(self, fragment: bool) -> Vec2 {
        Vec2::from_angle(if fragment { 0. } else { -self.angle * 0.45 })
            .rotate(self.prop(fragment).lift.xz().normalize_or(Vec2::X))
    }
}

#[derive(Clone, Copy)]
pub(super) struct Contact {
    pub id: ToolId,
    pub point: Vec2,
    pub speed: f32,
}

const EXTRACT_DISTANCE: f32 = 0.067;
#[cfg(test)]
const FIELD_HALF: f32 = 0.09;
const STALL_SECS: f32 = 0.48;
const PENALTY_SECS: f32 = 3.;

pub(super) const NEED_PAIRS: &str = "CONNECT THE MINIMUM PAIRS";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ComplicationState { Active, Repaired, Aborted }

pub(super) struct ComplicationRecord {
    pub hazard: SurgicalHazardSpec,
    pub state: ComplicationState,
}

pub(super) struct ProcedureSummary {
    pub used: Vec<ToolId>,
    pub fees: i32,
    pub cut: super::seam::CutQuality,
    pub complications: Vec<ComplicationRecord>,
    pub shortcuts: super::chart::Shortcuts,
}

impl ProcedureSummary {
    fn new(hazards: usize) -> Self {
        Self {
            used: Vec::with_capacity(tools::CATALOG.len() + tools::SCALPELS.len()),
            fees: 0, cut: Default::default(), complications: Vec::with_capacity(hazards),
            shortcuts: Default::default(),
        }
    }

    pub fn price(&self, tool: ToolSpec) -> i32 {
        if self.used.contains(&tool.tool) { 0 } else { tool.use_cost }
    }

    fn record_tool(&mut self, id: ToolId) {
        if self.used.contains(&id) { return; }
        if let Some(spec) = id.scalpel() { self.fees += spec.use_cost; }
        self.used.push(id);
    }
}

pub(super) struct ActiveComplication {
    record: usize,
    pub elapsed: f32,
}

// SCALABILITY: CaseSpec.steps is the uninterrupted order. Interrupts own
// temporary input and equipment without consuming or reordering a step.
// A different emergency can reuse the same record -> pause -> resume hook.
pub(super) struct ComplicationInterrupt {
    pub active: ActiveComplication,
    pub repair: Closure,
}

pub(super) struct ProcedurePlan {
    pub spec: CaseSpec,
    pub summary: ProcedureSummary,
    pub index: usize,
    pub object: Object,
    pub fragment: bool,
    pub accessed: bool,
    pub incision: Incision,
    field: Box<super::field::Field>,
    pub blade: ToolSpec,
    pub blade_selected: bool,
    pub insufficient: bool,
    pub active_interrupt: Option<ComplicationInterrupt>,
    pub calm: f32,
    pub extracted: bool,
    pub dressing: bool,
    pub wash: super::fx::Wash,
    pub closure: super::seam::Closure,
    previous: Option<Vec2>,
    pub total_out: usize,
    pub located: bool,
    pub elapsed: f32,
    pub budget: f32,
    pub stress: f32,
    pub stability: f32,
    pub loss: Loss,
    pub pulse: f32,
    pub baseline: f32,
    pub missing: usize,
    pub flagged: bool,
    pub warning: &'static str,
    pub delay: f32,
    pub errors: u16,
    pub critical: bool,
    pub grip: f32,
    next_slip: f32,
    pub offset: f32,
    pub progress_error: f32,
    pub samples: f32,
    pub seed: u64,
    pub risk: f32,
    reserve: f32,
    cooldown: f32,
    pass: u32,
    engaged: bool,
    wrong: Option<ToolId>,
    last: Option<ToolId>,
    hold: f32,
    speed: f32,
    noise: f32,
}

impl ProcedurePlan {
    pub fn new(template: &[OperationStep], seed: u64, object: Object, budget: f32, risk: f32, site:super::seam::SiteProfile) -> Self {
        let mut dice = Dice(seed ^ 0x7d8f_d615);
        let baseline = (64+dice.next()%21) as f32;
        let reserve = (95+dice.next()%6) as f32;
        let anatomy = CaseAnatomySpec::resolve(site, object, seed);
        let mut object = object;
        object.offset = anatomy.to_socket(anatomy.target_zone.center);
        Self {
            field: super::field::Field::new(&anatomy.hazards),
            closure: Closure::new(anatomy.anchor),
            summary: ProcedureSummary::new(anatomy.hazards.len()),
            spec: CaseSpec { steps: template.to_vec(), anatomy },
            index: 0, object, fragment: false, accessed:false, incision:Incision::default(),
            extracted:false, dressing: false, wash: super::fx::Wash::default(),
            blade: tools::PRECISION, blade_selected: false,
            insufficient: false, active_interrupt: None, calm: 0.,
            previous: None, total_out: 0, located: false,
            elapsed: 0., budget: budget + (dice.next()%25) as f32-12., stress: 0., stability: reserve,
            loss: Loss::new(seed), pulse: baseline, baseline,
            missing: 0, flagged: false, warning: "", delay: 0., errors: 0, critical: false,
            grip: 0., next_slip: 0., offset: 0., progress_error: 0., samples: 0., seed, risk, reserve, cooldown: 0.,
            pass: 0, engaged: false, wrong: None, last: None, hold: 0., speed: 0., noise: 0.,
        }
    }

    pub fn current(&self) -> OperationStep {
        let mut step = self.spec.steps[self.index.min(self.spec.steps.len()-1)];
        if self.interrupted() {
            step.required_tool = SUTURE.required_tool;
            step.alternate = SUTURE.alternate;
            step.label = self.active_hazard().unwrap().label;
            step.instruction = "STITCH THE MARKED PAIR";
        } else if step.kind==Seal && self.dressing {
            step.required_tool = Some(Dressing);
            step.alternate = Some(Pad);
            step.instruction = "HOLD PAD ON THE SEAL";
        }
        step
    }

    pub fn suturing(&self) -> bool {
        self.current().kind == Seal && !self.dressing
    }
    pub fn stitching(&self) -> bool {
        self.interrupted() || self.suturing()
    }

    pub fn stitches(&self) -> &Closure {
        self.active_interrupt.as_ref().map_or(&self.closure, |i| &i.repair)
    }

    pub fn stitches_mut(&mut self) -> &mut Closure {
        self.active_interrupt.as_mut().map_or(&mut self.closure, |i| &mut i.repair)
    }

    pub fn stitch(&mut self, point: Option<Vec2>, press: bool, release: bool, dt: f32) {
        if !self.stitching() || !self.stitches().armed { return; }
        let previous = self.stitches().tip;
        let tip = point.filter(|p| p.is_finite()).map(|p| self.field.needle(previous, p, dt));
        self.stitches_mut().pointer(tip, press, release);
        if self.stitches().complete() && let Some(interrupt) = self.active_interrupt.take() {
            self.summary.complications[interrupt.active.record].state = ComplicationState::Repaired;
            self.calm = CALM_SECONDS;
            self.loss.control = REPAIR_CONTROL_SECONDS;
            self.incision.cancel();
            self.complete_access();
        }
    }

    #[cfg(test)]
    pub fn sew_pair(&mut self, pair: usize) {
        assert!(self.stitching());
        self.equip(Strip);
        let edge = super::seam::Edge { pair, side: false };
        self.stitch(Some(self.stitches().point(edge)), true, false, 0.01);
        self.stitch(Some(self.stitches().point(edge.opposite())), false, true, 0.01);
    }

    pub fn finish_seal(&mut self) -> Result<(), &'static str> {
        if self.done() || !self.suturing() {
            return Err("NOT SUTURING");
        }
        let result = self.closure.accept().ok_or(NEED_PAIRS)?;
        self.summary.shortcuts.closure = Some(result);
        self.dressing = true;
        self.reset_grip();
        // The second half of this step measures dressing, independently of stitch count.
        self.spec.steps[self.index].progress = 0.5;
        self.warning = "SEAL SET / CHANGE TOOL";
        Ok(())
    }
    pub fn cutting(&self) -> bool {
        self.current().access_mode == AccessMode::ScalpelIncision
    }
    pub fn focused(&self) -> bool {
        self.cutting() || self.suturing()
    }
    pub fn choose_blade(&mut self, id: ToolId) {
        let Some(spec) = id.scalpel() else { return };
        self.incision.cancel();
        self.blade = spec;
        self.blade_selected = true;
        self.insufficient = false;
    }

    pub fn blade_fee(&self) -> i32 { self.summary.fees }

    pub fn interrupted(&self) -> bool { self.active_interrupt.is_some() }

    pub fn aborted(&self) -> bool {
        self.done() && self.summary.complications.iter().any(|r| r.state == ComplicationState::Aborted)
    }

    pub fn patient_line(&self) -> Option<&'static str> {
        if self.interrupted() { Some("Hey—what did you just hit?! Fix that!") }
        else if self.calm > 0. { Some("Okay… just finish it cleanly.") }
        else { None }
    }

    pub fn active_hazard(&self) -> Option<SurgicalHazardSpec> {
        let i = self.active_interrupt.as_ref()?.active.record;
        Some(self.summary.complications[i].hazard)
    }

    pub fn grace_left(&self) -> f32 {
        self.active_interrupt.as_ref().map_or(0., |i| {
            (self.summary.complications[i.active.record].hazard.grace_secs - i.active.elapsed).max(0.)
        })
    }

    fn interrupt(&mut self, id: HazardId, at: Vec2) {
        let Some(&hazard) = self.spec.anatomy.hazards.iter().find(|h| h.id == id) else { return };
        let record = self.summary.complications.len();
        self.summary.complications.push(ComplicationRecord { hazard, state: ComplicationState::Active });
        let HazardKind::MajorVessel { repair_pairs_required, .. } = hazard.kind;
        self.active_interrupt = Some(ComplicationInterrupt {
            active: ActiveComplication { record, elapsed: 0. },
            repair: Closure::repair(self.closure.site, at, repair_pairs_required),
        });
        self.incision.cancel();
        self.loss.pulse(self.closure.site, at);
    }

    pub fn clear_mark(&mut self) {
        if self.cutting() && !self.interrupted() && self.incision.progress == 0. {
            self.incision.clear_mark();
            self.insufficient = false;
            self.spec.steps[self.index].progress = 0.;
        }
    }

    #[cfg(test)]
    pub fn access(&mut self, point: Option<Vec2>, press: bool, down: bool, dt: f32) {
        if !self.incision.drawing() && !self.blade_selected { self.choose_blade(self.blade.tool); }
        self.use_field(point, press, down, dt, i32::MAX);
    }

    pub fn use_field(&mut self, point: Option<Vec2>, press: bool, down: bool, dt: f32, cash: i32) {
        if !self.cutting() || !self.located || self.interrupted() { return; }
        let drawing = self.incision.drawing();
        if !drawing {
            if !self.blade_selected { return; }
            let price = self.summary.price(self.blade);
            self.insufficient = price > 0 && price > cash - self.summary.fees;
            if self.insufficient { self.incision.cancel(); return; }
        }
        let anatomy = &self.spec.anatomy;
        let mut contact = None;
        if !down {
            self.incision.lift();
            self.incision.tip = point.filter(|p| p.is_finite() && p.abs().cmple(anatomy.half).all());
        } else if let Some(target) = point.filter(|pt| pt.is_finite()) {
            if press {
                self.incision.begin(target, anatomy);
            } else if let Some(from) = self.incision.stroke_start() {
                let goal = target.clamp(-anatomy.half, anatomy.half);
                let before = self.summary.cut;
                let end = if drawing { goal } else {
                    let Some(hit) = self.field.sweep(self.blade, from, goal, dt) else { return };
                    contact = hit.contact;
                    hit.end.clamp(-anatomy.half, anatomy.half)
                };
                self.incision.segment(anatomy, end, self.blade, &mut self.summary.cut);
                if self.summary.cut.travel > before.travel || contact.is_some() {
                    self.summary.record_tool(self.blade.tool);
                    let distance = self.summary.cut.travel - before.travel;
                    let trauma = self.summary.cut.trauma - before.trauma;
                    let wear = self.blade.edge_loss * distance / (anatomy.half.x * 2.);
                    self.loss.cut(self.incision.progress, wear + trauma * 0.75);
                }
            }
        } else {
            self.incision.cancel();
        }
        self.spec.steps[self.index].progress = (self.incision.mark + self.incision.progress) * 0.5;
        if let Some((id, at)) = contact { self.interrupt(id, at); }
        else { self.complete_access(); }
    }

    fn complete_access(&mut self) {
        if self.incision.complete() {
            let error = self.summary.cut.deviation();
            self.progress_error += error * 2.;
            self.samples += 2.;
            self.delay += error * 3.;
            self.stress += error * 9.;
            self.closure.path = self.incision.path;
            self.finish();
        }
    }

    pub fn equip(&mut self,id:ToolId) {
        if self.cutting() && !self.interrupted() && id.scalpel().is_some() {
            self.choose_blade(id);
            return;
        }
        let step=self.current();
        if self.stitching() && [step.required_tool,step.alternate].contains(&Some(id)) {
            self.summary.record_tool(id);
            self.stitches_mut().armed=true;
        }
    }

    pub fn done(&self) -> bool { self.index==self.spec.steps.len() }
    pub fn skip(&mut self) -> bool {
        let step = self.current();
        if self.done() || !step.allow_skip || step.phase!=Prep { return false; }
        self.spec.steps[self.index].skipped = true;
        self.stress = (self.stress+12.).min(100.);
        if step.kind==Verify { self.located=false; }
        self.finish();
        true
    }

    pub fn finish(&mut self) {
        if self.interrupted() { return; }
        let Some(step) = self.spec.steps.get_mut(self.index) else { return };
        if !step.skipped {
            self.accessed |= step.kind==Access;
            self.extracted |= step.kind==Extract;
            step.completed = true;
            step.progress = 1.;
            self.stress = (self.stress-6.).max(0.);
        }
        self.index += 1;
        self.pass = 0;
        self.reset_grip();
        self.warning = "";
        self.cooldown = 0.;
    }

    fn reset_grip(&mut self) {
        self.engaged = false;
        self.previous = None;
        self.grip = 0.;
        self.hold = 0.;
        self.offset = 0.;
    }

    pub fn towel_prompt(&self) -> bool {
        matches!(self.current().kind,Extract|Seal) && self.loss.needs_towel()
            && matches!(self.warning,""|"SEAL SET / CHANGE TOOL"|"SECOND FRAGMENT")
    }

    pub fn engaged(&self) -> bool { self.engaged && self.hold>0.09+self.object.tightness*0.17 }
    pub fn accuracy(&self) -> i32 {
        (100.-32.*self.progress_error/self.samples.max(0.001)-3.*self.errors as f32).clamp(0.,100.).round() as i32
    }

    pub fn overdue(&self) -> f32 { (self.elapsed+self.delay-self.budget).max(0.) }
    pub fn strain(&self) -> f32 {
        ((self.elapsed+self.delay)/self.budget.max(1.)*100.).clamp(0.,100.)
    }
    pub fn rating(&self) -> f32 {
        self.reserve - (self.errors as f32*4. + self.overdue()*0.32 + self.loss.peak*0.22
            + self.delay*0.18).min(68.)
    }
    pub fn noisy(&self) -> bool { self.noise>0. || self.stress>18. || self.loss.value>28. || self.overdue()>0. }
    pub fn pressure(&self) -> i32 {
        (111. + (self.baseline-64.)*0.8 + self.stress*0.45-self.loss.value*0.58).clamp(72.,182.) as i32
    }
    pub fn oxygen(&self) -> i32 { (99.-self.stress*0.055-self.loss.value*0.10).clamp(82.,99.) as i32 }

    pub fn mistake(&mut self, warning: &'static str, stress: f32) {
        if self.done() { return; }
        self.errors = self.errors.saturating_add(1);
        self.stress = (self.stress+stress*self.risk).min(100.);
        self.delay += PENALTY_SECS;
        let step = &mut self.spec.steps[self.index];
        step.mistakes = step.mistakes.saturating_add(1);
        step.time_penalty += PENALTY_SECS;
        self.warning = warning;
        self.cooldown = STALL_SECS;
        self.noise = 2.4;
        if matches!(step.kind,Extract|Seal) {
            self.loss.impact(self.speed);
        }
        self.reset_grip();
    }

    pub fn verify(&mut self, matching: bool, accessible: bool) {
        if self.done() || self.current().kind!=Verify { return; }
        if !matching { self.warning = "NORMAL / CHANGE SITE"; }
        else if !accessible { self.warning = "KIT INCOMPLETE"; }
        else { self.finish(); }
    }

    pub fn count(&mut self) {
        if self.done() || self.current().kind!=Count { return; }
        if self.missing>0 {
            if self.flagged { return; }
            self.flagged = true;
            self.mistake("COUNT FAILED / RETURN TOOLS",13.);
        } else if self.current().progress>=1. { self.finish(); }
        else { self.warning = "WAIT FOR STABLE VITALS"; }
    }

    pub fn drift(&self, id: ToolId) -> f32 {
        id.reliability().slip_drift * (self.elapsed*9. + self.pass as f32).sin()
    }

    pub fn position(&self) -> Vec2 {
        self.origin()
            + self.object.direction(self.fragment)
                * self.grip
                * self.object.prop(self.fragment).lift.xz().length()
    }

    fn origin(&self) -> Vec2 {
        self.object.origin(self.fragment)
            + Vec2::from_angle(-self.object.angle).rotate(self.object.prop(self.fragment).seat.xz())
    }

    fn snag(&mut self, message: &'static str, mult: f32) {
        let step = &mut self.spec.steps[self.index];
        let floor = if self.fragment && step.kind==Extract || self.dressing && step.kind==Seal { 0.5 } else { 0. };
        if step.kind==Extract || self.dressing { step.progress = (step.progress-0.12).max(floor); }
        let back = (self.grip-0.18).max(0.);
        if step.kind==Extract && self.engaged() && self.grip>0. && self.grip<0.6 && !self.fragment {
            self.loss.snag(self.offset);
        }
        self.mistake(message,11.*mult);
        self.grip = back;
    }

    fn contact(&mut self, dt: f32, held: Option<Contact>) {
        let step = self.current();
        let Some(Contact{id,point,speed}) = held else {
            if self.wrong.is_some() && self.warning=="WRONG TOOL / CHECK STEP" { self.warning=""; }
            self.wrong = None;
            self.last = None;
            self.previous = None;
            self.engaged = false;
            self.hold = 0.;
            return;
        };
        if step.kind==Verify { return; }
        self.speed = speed;
        if self.last!=Some(id) {
            self.last = Some(id);
            self.previous = None;
            self.wrong = None;
            self.engaged = false;
            self.hold = 0.;
        }
        if self.cooldown>0. || point.abs().max_element()>0.19 && !self.engaged { return; }
        if point.x.abs()>0.125 || point.y.abs()>0.063 {
            self.previous = None;
            if step.kind!=Extract || !self.engaged { self.engaged=false; return; }
        }
        self.summary.record_tool(id);
        if !id.def().allows(step.kind) || (Some(id)!=step.required_tool && Some(id)!=step.alternate) {
            if self.wrong!=Some(id) && point.length()<0.12 {
                self.mistake("WRONG TOOL / CHECK STEP",9.);
                self.wrong = Some(id);
            }
            return;
        }
        let rel = id.reliability();
        let tol = step.tolerance * (1.-self.loss.value*0.003)
            * if step.kind==Extract && self.located { 1.18 } else { 1. };
        let sweep = step.kind==Clean;
        let start = if step.kind==Extract { self.position() } else { Vec2::ZERO };
        let over_pad = point.x.abs()<=0.092 && point.y.abs()<=0.047;
        if !self.engaged {
            let on_target = if sweep { point.x.abs()<=0.112 && point.y.abs()<=0.052 }
                else if self.dressing { over_pad }
                else {
                    let local=Vec2::from_angle(self.object.angle).rotate(point-start);
                    self.object.prop(self.fragment).hit(local,self.object.piece_scale(self.fragment),tol*0.6)
                        && speed<0.30 && self.closure.site.profile.reveal.ready(self.incision.progress)
                };
            if !on_target { return; }
            self.pass = self.pass.wrapping_add(1);
            if !rel.catches(self.seed,self.index as u8,self.pass) {
                return self.snag("NO CATCH / LIFT AND RETRY",rel.stress_mult);
            }
            self.engaged = true;
            self.next_slip = self.elapsed + 0.72;
            self.warning = "";
            if id.tier()==ToolTier::Cheap { self.noise = 2.; self.stress += 4.*rel.stress_mult; }
        }
        if id.tier()==ToolTier::Cheap && self.elapsed>=self.next_slip {
            self.next_slip = self.elapsed+0.9;
            self.pass = self.pass.wrapping_add(1);
            if !rel.catches(self.seed,self.index as u8,self.pass) {
                return self.snag("SLIP / RETRY SLOWLY",rel.stress_mult);
            }
        }
        let mut fraction = step.progress;
        let error;
        if step.kind==Extract {
            let (origin,dir,tight) = (self.origin(),
                self.object.direction(self.fragment), self.object.tightness);
            let delta = point-origin;
            self.offset = dir.perp_dot(delta);
            error = self.offset.abs()/tol;
            let travel = delta.dot(dir)/self.object.prop(self.fragment).lift.xz().length().max(0.001);
            if !self.engaged() && (travel-self.grip).abs()>0.55 {
                self.hold=0.;
                self.engaged=false;
                return;
            }
            if speed>0.60-0.14*tight || travel>self.grip+0.72 {
                return self.snag("TOO FAST / REGRIP",rel.stress_mult);
            }
            if error>1. || travel < self.grip-0.55 {
                return self.snag("OFF ANGLE / REGRIP",rel.stress_mult);
            }
            self.hold += dt;
            if self.hold<0.09+tight*0.17 { return; }
            // The piece lags under tension, then clears the rim on release.
            let load = 0.105 * tight * (std::f32::consts::PI * travel.clamp(0., 1.)).sin();
            let demand = if travel >= 0.92 { 1. } else { travel - load };
            let speed = if self.grip > 0.76 && demand >= 1. { 4.8 } else { 2.2 - tight };
            self.grip = self.grip.max(demand.min(self.grip + dt * rel.speed_mult * speed)).clamp(0., 1.);
            fraction = if self.object.second {
                (self.grip + u8::from(self.fragment) as f32) * 0.5
            } else {
                self.grip
            };
            // Use the step's completion gate even for a fractional second lift.
            if fraction >= 0.99 || self.object.second && !self.fragment && fraction >= 0.495 {
                self.loss.release(&self.closure, self.closure.site.plane(origin), self.fragment);
            }
        } else if step.kind==Clean {
            let from=self.previous.replace(point).unwrap_or(point);
            let radius=super::tools::SWAB_RADIUS * if id==Wipe { 1.25 } else { 1. };
            let before = self.wash.coverage();
            self.wash.stamp(from,point,radius);
            self.summary.shortcuts.office_prep |= id == Wipe && self.wash.coverage() > before;
            fraction=self.wash.coverage();
            error=((point.y.abs()-0.026).max(0.)/0.026).min(1.);
        } else {
            error = point.length()/0.095;
            if !over_pad || speed>0.55 { self.engaged = false; return; }
            fraction += dt * rel.speed_mult * if self.dressing { 0.60 } else { 1.15 };
        }
        self.progress_error += dt*error.min(1.);
        self.samples += dt;
        self.spec.steps[self.index].progress = fraction.clamp(0.,1.);
        if step.kind==Extract && self.object.second && !self.fragment && fraction>=0.495 {
            self.fragment = true;
            self.spec.steps[self.index].progress = 0.5;
            self.reset_grip();
            self.warning = "SECOND FRAGMENT";
        } else if fraction>=0.99 || step.kind==Clean && self.wash.complete() {
            self.wrong = Some(id);
            self.finish();
        }
    }

    pub fn tick(&mut self, dt: f32, held: Option<Contact>, missing: usize, effects: &mut Vec<(u16,f32)>) {
        if self.done() { return; }
        self.missing = missing;
        if self.current().kind==Verify { return; }
        self.elapsed += dt;
        self.calm = (self.calm - dt).max(0.);
        if let Some(i) = &mut self.active_interrupt {
            let record = &mut self.summary.complications[i.active.record];
            let HazardKind::MajorVessel { bleed_rate, .. } = record.hazard.kind;
            i.repair.advance(dt);
            self.loss.bleed(self.closure.site, i.repair.origin, i.active.elapsed, dt, bleed_rate);
            i.active.elapsed += dt;
            if i.active.elapsed >= record.hazard.grace_secs {
                record.state = ComplicationState::Aborted;
                self.active_interrupt = None;
                self.index = self.spec.steps.len();
                self.warning = "ABORTED / UNRESOLVED COMPLICATION";
                return;
            }
        }
        self.cooldown = (self.cooldown-dt).max(0.);
        self.noise = (self.noise-dt).max(0.);
        if self.noise==0. && !matches!(self.warning,"SECOND FRAGMENT"|"SEAL SET / CHANGE TOOL") {
            self.warning="";
        }
        let index = self.index;
        let step = self.current();
        let before = self.errors;
        if self.suturing() {
            self.spec.steps[self.index].progress = self.closure.progress()*0.5;
            if self.closure.advance(dt) {
                let _ = self.finish_seal();
            }
        } else if !matches!(step.kind,Count|Access) { self.contact(dt,held); }
        if before!=self.errors { effects.push((1015,0.40)); }
        if index!=self.index { effects.push((1016,0.42)); }
        let recovery = step.phase==Recovery;
        if self.current().kind==Count {
            self.total_out = self.total_out.max(missing).max(self.summary.used.len());
        }
        let active = self.engaged && self.cooldown<=0. && held.is_some()
            || self.suturing() && self.closure.complete();
        let late = (self.strain()-65.).max(0.);
        let idle = if recovery && missing==0 { 0. } else { (late*0.52).min(50.) };
        let target = idle + if recovery && missing>0 { 12. } else { 0. };
        self.stress += (target-self.stress)*(1.-(-dt*if recovery {0.95} else if active {0.52} else {0.27}).exp());
        self.stress = self.stress.clamp(0.,100.);
        let open = (self.loss.trace_end>0. || self.loss.value>0.) && matches!(step.kind,Access|Extract|Seal);
        if !self.interrupted() {
            self.loss.advance(dt, open,active, recovery,self.stress,self.stability, self.accuracy());
        }
        self.loss.flow(&self.incision,self.summary.cut.deviation(),dt,open && !self.dressing && !self.closure.complete());
        self.loss.droplets(&self.incision,&self.closure,step.kind==Access,dt);
        self.critical |= self.loss.value>=85.;
        let target = self.baseline + self.stress*0.63 + self.loss.value*0.58;
        self.pulse += (target-self.pulse)*(1.-(-dt*2.7).exp());
        self.stability = (self.rating()-self.stress*0.45-self.loss.value*0.48).clamp(1.,100.);
        if recovery {
            if missing==0 { self.warning=""; }
            let ready = missing==0 && self.loss.value<8. && (self.pulse-self.baseline).abs()<4.;
            self.spec.steps[index].progress = if ready { (step.progress+dt*0.85).min(1.) } else { 0. };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(template: &[OperationStep]) -> ProcedurePlan {
        ProcedurePlan::new(template,81,Object::new(81,5,true,&[Shape::Pin]),90.,1.,super::super::seam::STANDARD)
    }
    fn pass(p: &mut ProcedurePlan, id: ToolId, from: Vec2, to: Vec2) {
        let start = p.index;
        for n in 0..=120 {
            let t = ((n as f32-22.)/80.).clamp(0.,1.);
            p.tick(1./60.,Some(Contact { id,point:from.lerp(to,t),speed:0.11 }),1,&mut vec![]);
            if p.index!=start { break; }
        }
        p.tick(1./60.,None,0,&mut vec![]);
    }

    fn stitch(p:&mut ProcedurePlan) {
        for pair in 0..p.closure.site.profile.pairs {
            p.sew_pair(pair);
        }
        for _ in 0..9 {p.tick(0.1,None,1,&mut vec![]);}
        assert!(p.dressing);
    }

    #[test]
    fn seal_gate_keeps_the_actual_pairs_and_advances_to_dressing_once() {
        for count in 1..=5 {
            let mut p = plan(&[SUTURE, RETURN]);
            for i in 0..count {
                p.sew_pair(4 - i);
            }
            match count {
                1 => {
                    assert_eq!(p.finish_seal(), Err("CONNECT THE MINIMUM PAIRS"));
                    assert!(p.suturing() && p.closure.armed && p.summary.shortcuts.closure.is_none());
                    continue;
                }
                5 => {
                    for _ in 0..9 {
                        p.tick(0.1, None, 0, &mut vec![]);
                    }
                }
                _ => p.finish_seal().unwrap(),
            }
            assert!(p.dressing && !p.closure.armed && p.closure.selected.is_none());
            assert_eq!(p.current().required_tool, Some(Dressing));
            assert_eq!(p.current().progress, 0.5);
            assert!(p.finish_seal().is_err());
            let result = p.summary.shortcuts.closure.unwrap();
            assert_eq!((result.pairs_done, result.pairs_required, result.early()), (count, 5, count < 5));
            assert_eq!(p.closure.count(), count);
            for i in 0..5 {
                assert_eq!(p.closure.done(i), i >= 5 - count);
            }
            pass(&mut p, Dressing, Vec2::ZERO, Vec2::ZERO);
            assert_eq!(p.current().kind, Count);
            assert_eq!(p.closure.count(), count);
        }
    }

    #[test]
    fn custom_closure_threshold_clamps_to_its_own_pair_count() {
        for (min, expected) in [(0, 1), (3, 3), (usize::MAX, 4)] {
            let mut p = plan(&[SUTURE, RETURN]);
            let spec = &mut p.closure.site.profile.closure;
            spec.pairs = 4;
            spec.min_required_pairs = min;
            assert_eq!(spec.minimum(), expected);
            for i in 0..expected {
                assert!(!p.closure.can_finish());
                p.sew_pair(i);
            }
            assert!(p.closure.can_finish());
            p.finish_seal().unwrap();
            assert_eq!(p.summary.shortcuts.early(), expected < 4);
        }
    }

    #[test]
    fn phases_skips_mistakes_count_and_recovery() {
        let mut p = plan(RETRIEVAL);
        assert_eq!(p.spec.steps.iter().map(|s| s.phase).collect::<Vec<_>>(),[Prep,Prep,Core,Close,Recovery]);
        assert!(p.skip() && p.skip() && !p.skip());
        assert!(p.spec.steps[0].skipped && !p.spec.steps[0].completed);
        p.tick(0.01,Some(Contact { id:Swab, point:Vec2::ZERO,speed:0. }),1,&mut vec![]);
        assert_eq!((p.index,p.errors),(2,1));
        for _ in 0..2000 { p.tick(0.1,None,1,&mut vec![]); }
        assert!(p.critical && p.stability<45. && p.pulse>p.baseline);
        assert!((1.0..=100.).contains(&p.stability) && (80..=100).contains(&p.oxygen()));
        let loss = p.loss.value;
        p.loss.towel();
        for _ in 0..25 { p.tick(0.1,None,1,&mut vec![]); }
        assert!(p.loss.value<loss && p.loss.soak>0.);
        p.loss.soak = 100.;
        p.loss.towel();
        assert_eq!((p.loss.soak,p.loss.towels),(0.,2));
    }

    #[test]
    fn custom_prop_uses_local_bounds_and_lift() {
        let custom = PropDef {
            half: vec3(0.017, 0.003, 0.006),
            seat: vec3(0., -0.005, 0.002),
            lift: vec3(0.032, 0.024, 0.012),
            ..Shape::Bolt.def()
        };
        assert!(custom.hit(vec2(0.013, 0.), 1., 0.));
        assert!(!custom.hit(vec2(0., 0.013), 1., 0.));
        assert_eq!(custom.pose(true, 1., 0.).translation, custom.seat);
        assert_eq!(custom.pose(true, 1., 0.5).translation.y, custom.seat.y + custom.lift.y * 0.5);
    }

    #[test]
    fn complete_two_piece_retrieval_requires_both_close_tools_and_count() {
        let mut p = plan(RETRIEVAL);
        p.object.second = true;
        p.verify(true,true);
        let start = -Vec2::X*FIELD_HALF;
        let row=Vec2::Y*0.014;
        pass(&mut p,Swab,start-row,-start-row);
        assert!(p.wash.coverage()>0.4 && !p.wash.complete());
        pass(&mut p,Swab,-start+row,start+row);
        assert_eq!(p.current().kind,Extract);
        for second in [false,true] {
            let at = p.object.origin(second);
            let to = at + p.object.direction(second)*EXTRACT_DISTANCE;
            pass(&mut p,Forceps,at,to);
            assert!(p.fragment);
        }
        assert_eq!(p.current().kind,Seal);
        stitch(&mut p);
        assert_eq!(p.current().required_tool,Some(Dressing));
        pass(&mut p,Dressing,Vec2::ZERO,Vec2::ZERO);
        assert_eq!(p.current().kind,Count);
        p.tick(0.1,None,1,&mut vec![]);
        p.count();
        assert!(p.flagged && !p.done());
        for _ in 0..100 { p.tick(0.1,None,0,&mut vec![]); }
        p.count();
        assert!(p.done());
    }

    #[test]
    fn verification_and_delay_are_safe() {
        let mut p = plan(RETRIEVAL);
        for _ in 0..1200 {
            p.tick(0.1,Some(Contact { id:Swab, point:Vec2::ZERO, speed:0. }),0,&mut vec![]);
        }
        p.verify(false,true);
        assert_eq!((p.errors,p.elapsed,p.stress),(0,0.,0.));
        p.verify(true,true);
        p.elapsed=350.;
        assert_eq!(p.strain(),100.);
        p.elapsed = -1.;
        assert_eq!(p.strain(),0.);
    }

    #[test]
    fn fast_reverse_pass_and_off_centre_dressing_snap() {
        let mut p = plan(RETRIEVAL);
        p.finish();
        for x in [0.09,-0.09] {
            p.tick(0.05,Some(Contact { id:Swab,point:vec2(x,0.004),speed:1.5 }),2,&mut vec![]);
        }
        assert!(!p.wash.complete());
        pass(&mut p,Swab,vec2(-0.09,-0.015),vec2(0.09,-0.015));
        assert!(p.wash.complete());
        p.finish();
        stitch(&mut p);
        let edge=vec2(0.072,0.027);
        pass(&mut p,Dressing,edge,edge);
        assert_eq!(p.current().kind,Count);
        for _ in 0..60 { p.tick(0.1,None,2,&mut vec![]); }
        assert!(!p.flagged);
        p.count();
        for _ in 0..100 { p.tick(0.1,None,0,&mut vec![]); }
        assert_eq!((p.missing,p.warning,p.errors),(0,"",1));
        p.count();
        assert!(p.done());
    }
}
