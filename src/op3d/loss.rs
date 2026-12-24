//! The meter is independent of drawing. Only advancing blade contact leaves a trace.
use bevy::prelude::*;
use super::{Workspace,Room3d};

const MAX_SOAK: f32 = 100.;
const CRITICAL: f32 = 85.;

pub(super) struct Loss {
    pub value: f32,
    pub peak: f32,
    pub soak: f32,
    pub towels: u32,
    pub control: f32,
    pub trace_end:f32,
    pub beads:[f32;9],
}

impl Loss {
    pub fn new(seed:u64)->Self {
        let mut dice=super::patient::Dice(seed^0x4288_af37);
        Self {value:0.,peak:0.,soak:0.,towels:1,control:0.,trace_end:0.,
            beads:std::array::from_fn(|_|0.55+(dice.next()%46) as f32*0.01)}
    }

    pub fn trace(&mut self,progress:f32) {
        self.trace_end=self.trace_end.max(progress.clamp(0.,1.));
    }

    pub fn towel(&mut self) {
        if self.soak>=MAX_SOAK {
            self.towels += 1;
            self.soak = 0.;
        }
        self.control = 3.5;
    }

    pub fn impact(&mut self,speed:f32) {
        self.value=(self.value+3.+speed.min(1.)*7.).min(100.);
        self.peak=self.peak.max(self.value);
    }

    #[expect(clippy::too_many_arguments, reason="Keep meter inputs independent of procedure state")]
    pub fn advance(&mut self,dt:f32,open:bool,active:bool,recovery:bool,stress:f32,stability:f32,accuracy:i32) {
        self.control = (self.control-dt).max(0.);
        if !open && self.value==0. { return; }
        let load = 0.54 + stress*0.016 + (100.-stability)*0.013 + (100-accuracy) as f32*0.018;
        let rate = if recovery { -13. } else if active { -3.2 } else if open { load } else { 0. };
        let absorb = if self.value>0. && self.soak<MAX_SOAK {
            (1.-self.soak*0.007) * if self.control>0. { 10. } else { 0.22 }
        } else { 0. };
        self.soak = (self.soak+absorb*dt*2.4).min(MAX_SOAK);
        self.value = (self.value+dt*(rate-absorb)).clamp(0.,100.);
        self.peak = self.peak.max(self.value);
    }

    pub fn needs_towel(&self) -> bool { self.soak>=MAX_SOAK || (self.value>=4. && self.control<=0.) }

    pub fn warning(&self) -> &'static str {
        if self.soak>=MAX_SOAK { "SWAP SURGICAL TOWEL" }
        else if self.value>=CRITICAL { "CRITICAL / USE SURGICAL TOWEL" }
        else if self.value>=40. { "USE SURGICAL TOWEL" }
        else { "" }
    }
}

#[derive(Component)]
pub(super) struct Glove;

pub(super) fn spawn(commands:&mut Commands,parent:Entity,mesh:Handle<Mesh>,materials:&mut Assets<StandardMaterial>) {
    let glove=materials.add(StandardMaterial {base_color:Color::srgb_u8(67,115,113),perceptual_roughness:0.92,..default()});
    commands.spawn((ChildOf(parent),Glove,Mesh3d(mesh),MeshMaterial3d(glove),
        Transform::default(),Visibility::Hidden,bevy::light::NotShadowCaster));
}

pub(super) fn hand(work:Res<Workspace>,mut glove:Single<(&mut Transform,&mut Visibility),With<Glove>>) {
    let bench=work.bench(Room3d::Op);
    let held=bench.held();
    let pose=bench.poses().find(|(t,_,_,side)| *side && Some(t.id)==held);
    glove.1.set_if_neq(if pose.is_some(){Visibility::Inherited}else{Visibility::Hidden});
    if let Some((_,pos,q,_))=pose {
        glove.0.set_if_neq(Transform::from_translation(pos+q*vec3(0.,0.028,0.062))
            .with_rotation(q).with_scale(vec3(0.054,0.032,0.060)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_trace_outlasts_a_towel_swap_but_not_admission() {
        let mut loss=Loss::new(1);
        loss.impact(1.);
        assert_eq!(loss.trace_end,0.);
        loss.trace(0.48);
        loss.soak=100.;
        loss.towel();
        assert_eq!(loss.trace_end,0.48);
        assert_eq!(Loss::new(2).trace_end,0.);

    }
}
