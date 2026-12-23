//! Step templates and contact rules. Positions are metres in the socket plane.
//! No drawing, collider edits or Career writes belong to a procedure.
use bevy::prelude::*;
use super::{patient::Dice, tools::{ToolId::{self,*}, ToolTier}};
use super::loss::Loss;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Phase { Prep, Core, Close, Recovery }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Action { Verify, Clean, Extract, Seal, Count, Cool, Cover, Align, Support }

#[derive(Clone, Copy)]
pub(super) struct OperationStep {
    pub phase: Phase,
    pub kind: Action,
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
    OperationStep { phase, kind, label, instruction, required_tool, alternate, tolerance, allow_skip,
        progress: 0., skipped: false, completed: false, mistakes: 0, time_penalty: 0. }
}

pub(super) const RETRIEVAL: &[OperationStep] = &[
    step(Prep,Verify,"CHECK AND PREP","X-RAY THE CHART SITE / CHECK KIT",None,0.,true),
    step(Prep,Clean,"DISINFECT","SWEEP THE WINDOW LEFT TO RIGHT",Some((Swab,Some(Wipe))),0.038,true),
    step(Core,Extract,"LOCATE AND EXTRACT","GRIP OBJECT / PULL SLOWLY",Some((Forceps,Some(Pliers))),0.027,false),
    step(Close,Seal,"CLOSE AND DRESS","TRACE THE CENTRE LEFT TO RIGHT",Some((Strip,Some(Tape))),0.026,false),
    step(Recovery,Count,"TOOL COUNT","RETURN TOOLS / LET VITALS SETTLE",None,0.,false),
];
pub(super) const HEAT_CARE: &[OperationStep] = &[
    step(Prep,Cool,"COOL SURFACE","HOLD STILL ON SITE",Some((Compress,Some(Saline))),0.078,false),
    step(Prep,Clean,"PREP SITE","SWEEP LEFT TO RIGHT OVER SITE",Some((PrepSwab,None)),0.065,false),
    step(Close,Cover,"DRESS SITE","HOLD STILL ON SITE",Some((DressingPad,None)),0.078,false),
];
pub(super) const SHOULDER: &[OperationStep] = &[
    step(Prep,Verify,"VERIFY OFFSET","X-RAY THE SHOULDER",None,0.,false),
    step(Core,Align,"CONTROLLED RESET","HOLD AT SHOULDER / SLIDE RIGHT",Some((Wrap,None)),0.058,false),
    step(Close,Support,"SUPPORT","HOLD STILL AT SHOULDER",Some((Sling,None)),0.078,false),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Shape { Pin, Shard, Ring, Bolt }

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Object {
    pub shape: Shape,
    pub size: usize,
    pub offset: Vec2,
    pub angle: f32,
    pub tightness: f32,
    pub second: bool,
}

impl Object {
    pub fn new(seed: u64, severity: i32, rare: bool) -> Self {
        let mut rng = Dice(seed ^ 0x31a5_07a1_9721);
        let shape = [Shape::Pin,Shape::Shard,Shape::Ring,Shape::Bolt][rng.next() as usize%4];
        let size = rng.next() as usize%3;
        let offset = vec2((rng.next()%79) as f32-50.,(rng.next()%15) as f32-7.)*0.001;
        let angle = ((rng.next()%121) as f32-60.).to_radians();
        let tightness = (rng.next()%101) as f32*0.01;
        Self { shape,size,offset,angle,tightness,second: (rare || severity>=4) && rng.next()%100<48 }
    }

    pub fn fragment(self) -> Vec2 {
        vec2(if self.offset.x>=0. { -0.058 } else { 0.058 },-0.009)
    }

    pub fn origin(self, fragment: bool) -> Vec2 { if fragment { self.fragment() } else { self.offset } }
    pub fn direction(self, fragment: bool) -> Vec2 {
        Vec2::from_angle(if fragment { 0. } else { -self.angle * 0.45 })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Contact {
    pub id: ToolId,
    pub point: Vec2,
    pub speed: f32,
}

const EXTRACT_DISTANCE: f32 = 0.067;
const SWEEP_HALF: f32 = 0.074;
const STALL_SECS: f32 = 0.48;
const PENALTY_SECS: f32 = 3.;

pub(super) struct ProcedurePlan {
    pub steps: Vec<OperationStep>,
    pub index: usize,
    pub object: Object,
    pub fragment: bool,
    pub dressing: bool,
    pub located: bool,
    pub elapsed: f32,
    pub budget: f32,
    pub stress: f32,
    pub stability: f32,
    pub loss: Loss,
    pub pulse: f32,
    pub baseline: f32,
    pub trend: i32,
    pub beat: f32,
    pub used: Vec<ToolId>,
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
    quiet: f32,
    noise: f32,
}

impl ProcedurePlan {
    pub fn new(template: &[OperationStep], seed: u64, object: Object, budget: f32, risk: f32) -> Self {
        let mut dice = Dice(seed ^ 0x7d8f_d615);
        let baseline = (64+dice.next()%21) as f32;
        let reserve = (95+dice.next()%6) as f32;
        Self {
            steps: template.to_vec(), index: 0, object, fragment: false, dressing: false, located: false,
            elapsed: 0., budget: budget + (dice.next()%25) as f32-12., stress: 0., stability: reserve,
            loss: Loss::new(seed), pulse: baseline, baseline, trend: 0, beat: 0., used: Vec::new(),
            missing: 0, flagged: false, warning: "", delay: 0., errors: 0, critical: false,
            grip: 0., next_slip: 0., offset: 0., progress_error: 0., samples: 0., seed, risk, reserve, cooldown: 0.,
            pass: 0, engaged: false, wrong: None, last: None, hold: 0., speed: 0., quiet: 0., noise: 0.,
        }
    }

    pub fn current(&self) -> OperationStep {
        let mut step = self.steps[self.index.min(self.steps.len()-1)];
        if step.kind==Seal && self.dressing {
            step.required_tool = Some(Dressing);
            step.alternate = Some(Pad);
            step.instruction = "HOLD STILL OVER THE SEAL";
        }
        step
    }

    pub fn done(&self) -> bool { self.index==self.steps.len() }
    pub fn skip(&mut self) -> bool {
        let step = self.current();
        if self.done() || !step.allow_skip || step.phase!=Prep { return false; }
        self.steps[self.index].skipped = true;
        self.stress += 12.;
        if step.kind==Verify { self.located=false; }
        self.finish();
        true
    }

    pub fn finish(&mut self) {
        let Some(step) = self.steps.get_mut(self.index) else { return };
        if !step.skipped {
            step.completed = true;
            step.progress = 1.;
            self.stress = (self.stress-6.).max(0.);
        }
        self.index += 1;
        self.pass = 0;
        self.reset_grip();
        self.warning = "";
        self.cooldown = 0.;
        self.quiet = 0.;
    }

    fn reset_grip(&mut self) {
        self.engaged = false;
        self.grip = 0.;
        self.hold = 0.;
        self.offset = 0.;
    }

    pub fn engaged(&self) -> bool { self.engaged && self.hold>0.09+self.object.tightness*0.17 }
    pub fn accuracy(&self) -> i32 {
        (100.-32.*self.progress_error/self.samples.max(0.001)-3.*self.errors as f32).clamp(0.,100.).round() as i32
    }

    pub fn overdue(&self) -> f32 { (self.elapsed+self.delay-self.budget).max(0.) }
    pub fn strain(&self) -> f32 {
        ((self.elapsed+self.delay)/self.budget*100.).clamp(0.,999.)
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
        let step = &mut self.steps[self.index];
        step.mistakes = step.mistakes.saturating_add(1);
        step.time_penalty += PENALTY_SECS;
        self.warning = warning;
        self.cooldown = STALL_SECS;
        self.noise = 2.4;
        if matches!(step.kind,Extract|Seal) {
            self.loss.impact(self.speed,self.pressure(),self.pulse);
        }
        self.reset_grip();
    }

    pub fn verify(&mut self, matching: bool, accessible: bool) {
        if self.done() || self.current().kind!=Verify { return; }
        if !matching { self.mistake("WRONG SITE / CHECK CHART",12.); }
        else if !accessible { self.warning = "KIT INCOMPLETE"; }
        else { self.finish(); }
    }

    pub fn count(&mut self) {
        if self.done() || self.current().kind!=Count { return; }
        if self.missing>0 {
            self.flagged = true;
            self.mistake("COUNT FAILED / RETURN TOOLS",13.);
        } else if self.current().progress>=1. { self.finish(); }
        else { self.warning = "WAIT FOR STABLE VITALS"; }
    }

    pub fn drift(&self, id: ToolId) -> f32 {
        id.reliability().slip_drift * (self.elapsed*9. + self.pass as f32).sin()
    }

    pub fn position(&self) -> Vec2 {
        self.object.origin(self.fragment) + self.object.direction(self.fragment)*self.grip*EXTRACT_DISTANCE
    }

    fn snag(&mut self, message: &'static str, mult: f32) {
        let step = &mut self.steps[self.index];
        let floor = if self.fragment && step.kind==Extract || self.dressing && step.kind==Seal { 0.5 } else { 0. };
        step.progress = (step.progress-0.12).max(floor);
        let back = (self.grip-0.18).max(0.);
        self.mistake(message,11.*mult);
        self.grip = back;
    }

    fn contact(&mut self, dt: f32, held: Option<Contact>) {
        let step = self.current();
        let Some(Contact{id,point,speed}) = held else {
            self.wrong = None;
            self.last = None;
            self.engaged = false;
            self.hold = 0.;
            return;
        };
        self.speed = speed;
        if self.last!=Some(id) {
            self.last = Some(id);
            self.wrong = None;
            self.engaged = false;
            self.hold = 0.;
        }
        if self.cooldown>0. || point.abs().max_element()>0.19 && !self.engaged { return; }
        if !self.used.contains(&id) { self.used.push(id); }
        if Some(id)!=step.required_tool && Some(id)!=step.alternate {
            if self.wrong!=Some(id) && point.length()<0.12 {
                self.mistake("WRONG TOOL / CHECK STEP",9.);
                self.wrong = Some(id);
            }
            return;
        }
        let rel = id.reliability();
        let tol = step.tolerance * (1.-self.loss.value*0.003)
            * if step.kind==Extract && self.located { 1.18 } else { 1. };
        let pull = matches!(step.kind,Extract|Align);
        let sweep = step.kind==Clean || step.kind==Seal && !self.dressing;
        let start = if step.kind==Extract { self.position() }
            else if sweep { vec2(-SWEEP_HALF+2.*SWEEP_HALF*step.progress*if step.kind==Seal {2.} else {1.},0.) }
            else { Vec2::ZERO };
        if !self.engaged {
            let retry = sweep && point.y.abs()<=tol && (-0.11..=start.x).contains(&point.x);
            if (!retry && point.distance(start)>tol) || speed>0.44 { return; }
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
        if pull {
            let (origin,dir,tight) = if step.kind==Extract {
                (self.object.origin(self.fragment), self.object.direction(self.fragment), self.object.tightness)
            } else { (Vec2::ZERO,Vec2::X,0.2) };
            let delta = point-origin;
            self.offset = dir.perp_dot(delta);
            error = self.offset.abs()/tol;
            let travel = delta.dot(dir)/EXTRACT_DISTANCE;
            if speed>0.52-0.14*tight || travel>self.grip+0.58 {
                return self.snag("TOO FAST / REGRIP",rel.stress_mult);
            }
            if error>1. || travel < self.grip-0.46 {
                return self.snag("OFF ANGLE / REGRIP",rel.stress_mult);
            }
            self.hold += dt;
            if self.hold<0.09+tight*0.17 { return; }
            self.grip = self.grip.max(travel.min(self.grip+dt*rel.speed_mult*(2.2-tight))).clamp(0.,1.);
            fraction = if step.kind==Extract && self.object.second {
                (self.grip+u8::from(self.fragment) as f32)*0.5
            } else { self.grip };
        } else if sweep {
            self.offset = point.y;
            error = point.y.abs()/tol;
            if error>1. || speed>0.72 || point.x.abs()>0.14 {
                return self.snag("PASS LOST / RETRACE",rel.stress_mult);
            }
            let scale = if step.kind==Seal { 0.5 } else { 1. };
            let goal = (point.x/SWEEP_HALF+1.)*0.5;
            if goal>step.progress/scale+0.52 { return self.snag("SLOW DOWN / RETRACE",rel.stress_mult); }
            fraction = fraction.max((scale*goal.clamp(0.,1.)).min(fraction+dt*rel.speed_mult*scale*1.65));
        } else {
            error = point.length()/tol;
            if error>1. || speed>0.28 { self.engaged = false; return; }
            fraction += dt * rel.speed_mult * if self.dressing { 0.60 } else { 1.15 };
        }
        self.progress_error += dt*error.min(1.);
        self.samples += dt;
        self.steps[self.index].progress = fraction.clamp(0.,1.);
        if step.kind==Extract && self.object.second && !self.fragment && fraction>=0.495 {
            self.fragment = true;
            self.steps[self.index].progress = 0.5;
            self.reset_grip();
            self.warning = "SECOND FRAGMENT";
        } else if step.kind==Seal && !self.dressing && fraction>=0.495 {
            self.dressing = true;
            self.steps[self.index].progress = 0.5;
            self.reset_grip();
            self.warning = "SEAL SET / CHANGE TOOL";
            self.wrong = Some(id);
        } else if fraction>=0.99 {
            self.wrong = Some(id);
            self.finish();
        }
    }

    pub fn tick(&mut self, dt: f32, held: Option<Contact>, missing: usize, effects: &mut Vec<(u16,f32)>) {
        if self.done() { return; }
        self.elapsed += dt;
        self.missing = missing;
        self.cooldown = (self.cooldown-dt).max(0.);
        self.noise = (self.noise-dt).max(0.);
        let index = self.index;
        let step = self.current();
        let before = self.errors;
        if step.kind!=Count { self.contact(dt,held); }
        if before!=self.errors { effects.push((1015,0.40)); }
        if index!=self.index { effects.push((1016,0.42)); }
        let recovery = step.phase==Recovery;
        let active = self.engaged && self.cooldown<=0. && held.is_some();
        let late = (self.strain()-65.).max(0.);
        let idle = if recovery && missing==0 { 0. } else { (late*0.52).min(50.) };
        if recovery && missing>0 {
            self.quiet += dt;
            if self.quiet>3. && !self.flagged { self.flagged=true; self.mistake("TOOLS OUT / RETURN TO TRAY",9.); }
        }
        let target = idle + if recovery && missing>0 { 12. } else { 0. };
        self.stress += (target-self.stress)*(1.-(-dt*if recovery {0.95} else if active {0.52} else {0.27}).exp());
        self.stress = self.stress.clamp(0.,100.);
        let open = matches!(step.kind,Extract|Seal);
        self.loss.advance(dt, open,active, recovery,self.stress,self.stability,
            self.accuracy(),self.pressure(),self.pulse, self.speed);
        self.critical |= self.loss.value>=85.;
        let target = self.baseline + self.stress*0.63 + self.loss.value*0.58;
        self.trend = if target-self.pulse>0.65 { 1 } else if self.pulse-target>0.65 { -1 } else { 0 };
        self.pulse += (target-self.pulse)*(1.-(-dt*2.7).exp());
        self.stability = (self.rating()-self.stress*0.45-self.loss.value*0.48).clamp(1.,100.);
        self.beat += self.pulse*dt/60.;
        if self.beat>=1. {
            self.beat %= 1.;
            if self.steps.iter().any(|s| s.kind==Extract) {
                let danger = self.loss.value>=60. || self.stability<45.;
                effects.push(if danger { (1019,if self.loss.value>=85. {0.65} else {0.37}) }
                    else { (1018,0.15+self.stress*0.002) });
            }
        }
        if recovery {
            if missing==0 && self.flagged { self.warning="COUNT ERROR LOGGED"; }
            let ready = missing==0 && self.loss.value<8. && (self.pulse-self.baseline).abs()<4.;
            if ready && !self.flagged { self.warning=""; }
            self.steps[index].progress = if ready { (step.progress+dt*0.85).min(1.) } else { 0. };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(template: &[OperationStep]) -> ProcedurePlan {
        ProcedurePlan::new(template,81,Object::new(81,5,true),90.,1.)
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

    #[test]
    fn phases_skips_mistakes_count_and_recovery() {
        let mut p = plan(RETRIEVAL);
        assert_eq!(p.steps.iter().map(|s| s.phase).collect::<Vec<_>>(),[Prep,Prep,Core,Close,Recovery]);
        assert!(p.skip() && p.skip() && !p.skip());
        assert!(p.steps[0].skipped && !p.steps[0].completed);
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
    fn complete_two_piece_retrieval_requires_both_close_tools_and_count() {
        let mut p = plan(RETRIEVAL);
        p.object.second = true;
        p.verify(true,true);
        let start = -Vec2::X*SWEEP_HALF;
        pass(&mut p,Swab,start,-start);
        assert_eq!(p.current().kind,Extract);
        for second in [false,true] {
            let at = p.object.origin(second);
            let to = at + p.object.direction(second)*EXTRACT_DISTANCE;
            pass(&mut p,Forceps,at,to);
            assert!(p.fragment);
        }
        assert_eq!(p.current().kind,Seal);
        pass(&mut p,Strip,start,-start);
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
    fn exam_treatments_finish_only_after_the_right_actions() {
        let mut heat = plan(HEAT_CARE);
        pass(&mut heat,Compress,Vec2::ZERO,Vec2::ZERO);
        pass(&mut heat,PrepSwab,-Vec2::X*SWEEP_HALF,Vec2::X*SWEEP_HALF);
        pass(&mut heat,DressingPad,Vec2::ZERO,Vec2::ZERO);
        assert!(heat.done());
        let mut shoulder = plan(SHOULDER);
        shoulder.verify(false,true);
        assert_eq!(shoulder.index,0);
        shoulder.verify(true,true);
        pass(&mut shoulder,Wrap,Vec2::ZERO,Vec2::X*EXTRACT_DISTANCE);
        pass(&mut shoulder,Sling,Vec2::ZERO,Vec2::ZERO);
        assert!(shoulder.done());
    }
}
