//! Fictional loss meter. Dry, flat flecks use a bounded pool and swept plane
//! contacts. No fluid solver, wound geometry or additional Rapier bodies.
use bevy::prelude::*;
use super::{Workspace, Room3d, fx::{FIELD_HEIGHT,GoreLevel}, patient::{Dice,PatientRoot,PatientSockets},
    physics::Bench, scene::TablePlacement};

const CAPACITY: usize = 18;
const TOWEL: Vec3 = Vec3::new(0.,0.005,-0.052);
const CLOTH_HALF: Vec3 = Vec3::new(0.099,0.004,0.013);
const MAX_SOAK: f32 = 100.;
const CRITICAL: f32 = 85.;

#[derive(Clone,Copy,Default)]
struct Drop {
    p: Vec3,
    v: Vec3,
    life: f32,
    settled: bool,
}

pub(super) struct Loss {
    pub value: f32,
    pub peak: f32,
    pub soak: f32,
    pub towels: u32,
    pub control: f32,
    drops: [Drop;CAPACITY],
    dice: Dice,
    spray: u8,
    clock: f32,
}

impl Loss {
    pub fn new(seed: u64) -> Self {
        Self { value: 0., peak: 0., soak: 0., towels: 1, control: 0., drops: [Drop::default();CAPACITY],
            dice: Dice(seed^0x4288_af37), spray: 0, clock: 0. }
    }

    pub fn towel(&mut self) {
        if self.soak>=MAX_SOAK {
            self.towels += 1;
            self.soak = 0.;
        }
        self.control = 3.5;
    }

    pub fn impact(&mut self, speed: f32, pressure: i32, pulse: f32) {
        self.value = (self.value+3.+speed.min(1.)*7.).min(100.);
        self.peak = self.peak.max(self.value);
        let chance = 0.38 + speed*0.25 + self.value*0.003 + (pressure as f32+pulse)*0.001;
        if self.dice.next()%100 < (chance*100.) as u32 {
            self.spray = (self.spray+4).min(9);
        }
    }

    pub fn advance(&mut self, dt: f32, open: bool, active: bool, recovery: bool, stress: f32,
        stability: f32, accuracy: i32, pressure: i32, pulse: f32, speed: f32) {
        if !open && self.value==0. { return; }
        self.control = (self.control-dt).max(0.);
        let load = 0.54 + stress*0.016 + (100.-stability)*0.013 + (100-accuracy) as f32*0.018;
        let rate = if recovery { -13. } else if active { -3.2 } else if open { load } else { 0. };
        let absorb = if self.value>0. && self.soak<MAX_SOAK {
            (1.-self.soak*0.007) * if self.control>0. { 10. } else { 0.16 }
        } else { 0. };
        self.soak = (self.soak+absorb*dt*1.6).min(MAX_SOAK);
        self.value = (self.value+dt*(rate-absorb)).clamp(0.,100.);
        self.peak = self.peak.max(self.value);
        self.clock -= dt;
        if self.clock<=0. && open && self.value>12. {
            self.clock = 0.6;
            let chance = self.value*0.43 + stress*0.35 + speed.min(1.)*10. + (pulse+pressure as f32)*0.06;
            if self.dice.next()%100 < chance as u32 { self.spray = self.spray.max(2); }
        }
    }

    pub fn warning(&self) -> &'static str {
        if self.soak>=MAX_SOAK { "TOWEL FULL / REPLACE" }
        else if self.value>=CRITICAL { "CRITICAL / USE TOWEL" }
        else if self.value>=40. { "LOSS RISING / USE TOWEL" }
        else { "" }
    }
}

#[derive(Component)]
pub(super) struct Particle(usize);

pub fn spawn(commands: &mut Commands, parent: Entity, cube: Handle<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let matte = |base_color| StandardMaterial { base_color,perceptual_roughness: 1.,..default() };
    let tint = materials.add(matte(Color::srgb_u8(132,67,61)));
    let towel = materials.add(matte(Color::srgb_u8(218,212,190)));
    let glove = materials.add(matte(Color::srgb_u8(67,115,113)));
    for i in 0..CAPACITY+2 {
        let mat = if i==CAPACITY { &towel } else if i>CAPACITY { &glove } else { &tint };
        commands.spawn((ChildOf(parent), Particle(i), Mesh3d(cube.clone()), MeshMaterial3d(mat.clone()),
            Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
    }
}

const PALM: Vec3 = Vec3::new(0.,0.028,0.062);
const GLOVE_HALF: Vec3 = Vec3::new(0.027,0.016,0.030);

fn contact(p: Vec3, origin: Vec3, angle: Quat, bench: &Bench, table: &TablePlacement) -> Option<(f32,bool)> {
    let local = angle.inverse()*(p-origin);
    if (local-TOWEL).xz().abs().cmple(CLOTH_HALF.xz()).all() {
        return Some((origin.y+TOWEL.y+CLOTH_HALF.y,true));
    }
    for (tool,pos,q,patient) in bench.poses() {
        if !patient { continue; }
        let d = q.inverse()*(p-pos);
        if bench.held()==Some(tool.id) && (d-PALM).xz().abs().cmple(GLOVE_HALF.xz()).all() {
            return Some((pos.y+PALM.y+GLOVE_HALF.y,false));
        }
        if d.xz().abs().cmple(tool.half.xz()).all() { return Some((pos.y+tool.half.y,false)); }
    }
    if local.x.abs()<0.12 && local.z.abs()<0.06 { return Some((origin.y,false)); }
    if let Some(y) = bench.drape_height(p) { return Some((y,false)); }
    let surface = table.surface();
    if surface.contains(p) { return Some((surface.top.y,false)); }
    Some((0.,false))
}

pub(super) fn simulate(time: Res<Time>, rig: Res<super::Rig>, mut work: ResMut<Workspace>, level: Res<GoreLevel>,
    patients: Query<(&PatientRoot,&PatientSockets)>, table: Res<TablePlacement>,
    mut pieces: Query<(&Particle,&mut Transform,&mut Visibility,&MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some((_,sites)) = patients.iter().find(|(root,_)| root.0==Room3d::Op) else { return };
    let Workspace { bench,case,.. } = &mut *work;
    let site = sites.get(case.zone());
    let origin = site.world_pos + Vec3::Y*FIELD_HEIGHT;
    let angle = Quat::from_rotation_y(table.surface().yaw+site.yaw);
    let at = case.plan.position();
    let enabled = *level==GoreLevel::Mild && !case.placebo();
    let loss = &mut case.plan.loss;
    let dt = time.delta_secs().min(0.1);
    let mut absorbed = 0.;
    for drop in &mut loss.drops {
        if drop.life<=0. && loss.spray>0 {
            loss.spray -= 1;
            let mut u = || (loss.dice.next()%1000) as f32*0.001;
            let speed = 0.24+u()*0.7;
            let dir = Vec2::from_angle(u()*std::f32::consts::TAU);
            let mut v = vec3(dir.x*speed,0.42+u()*0.83,dir.y*speed);
            if u()<0.35 { v = vec3(0.,0.65,-0.40); }
            *drop = Drop { p: origin+angle*vec3(at.x,0.008,at.y), v: angle*v, life: 3., settled: false };
        }
        if drop.life<=0. { continue; }
        drop.life -= dt;
        if drop.settled { continue; }
        let steps = (dt*120.).ceil().max(1.) as usize;
        let h = dt/steps as f32;
        for _ in 0..steps {
            let prev = drop.p;
            drop.v.y -= 9.81*h;
            drop.p += drop.v*h;
            if drop.v.y>=0. { continue; }
            if let Some((height,towel)) = contact(drop.p,origin,angle,bench,&table)
                && prev.y>=height && drop.p.y<=height {
                if towel {
                    absorbed += 4.;
                    drop.life = 0.;
                } else {
                    drop.p.y = height+0.001;
                    drop.life = if height>origin.y { 0. } else { 1.8 };
                    drop.settled = true;
                }
                break;
            }
        }
    }
    loss.soak = (loss.soak+absorbed).min(MAX_SOAK);
    // Off-camera effects still absorb and expire, without invalidating the cached room.
    if rig.locked() && !matches!(rig.station,super::Station::Patient|super::Station::Overview) { return; }
    for (part,mut pose,mut visible,mat) in &mut pieces {
        let transform = if part.0==CAPACITY {
            let tint = (loss.soak/5.).floor() as u8;
            let color = Color::srgb_u8(218-tint*4,212-tint*7,190-tint*6);
            if materials.get(&mat.0).is_some_and(|m| m.base_color!=color) {
                materials.get_mut(&mat.0).unwrap().base_color = color;
            }
            enabled.then(|| Transform::from_translation(origin+angle*TOWEL)
                .with_rotation(angle).with_scale(CLOTH_HALF*2.))
        } else if part.0>CAPACITY {
            bench.poses().find(|(tool,_,_,patient)| *patient && bench.held()==Some(tool.id))
                .map(|(_,pos,q,_)| Transform::from_translation(pos+q*PALM).with_rotation(q).with_scale(GLOVE_HALF*2.))
        } else {
            let d = loss.drops[part.0];
            (enabled && d.life>0.).then(|| Transform::from_translation(d.p).with_scale(
                if d.settled { vec3(0.006,0.001,0.005) } else { Vec3::splat(0.004) }))
        };
        visible.set_if_neq(if transform.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(t) = transform { pose.set_if_neq(t); }
    }
}
