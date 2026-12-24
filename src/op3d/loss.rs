//! Fictional loss meter. Dry, flat flecks use a bounded pool and swept plane
//! contacts. No fluid solver, wound geometry or additional Rapier bodies.
use bevy::prelude::*;
use super::{Workspace, Room3d, fx::{FIELD_HEIGHT,GoreLevel}, patient::{Dice,PatientRoot,PatientSockets},
    physics::Bench, scene::TablePlacement};

const CAPACITY: usize = 48;
const PATCHES: usize = 40;
pub(super) const STAIN: Color=Color::srgb_u8(143,43,38);

#[derive(Component)]
pub(super) struct WorkingEnd(pub super::ToolId,pub Handle<StandardMaterial>,pub Handle<StandardMaterial>);
#[derive(Component)]
pub(super) struct DrapePanel;

#[derive(Clone,Copy)]
struct Patch {
    panel: Entity,
    offset: Vec3,
    direction: f32,
    width: f32,
    target: f32,
}

// Store absorbed marks relative to the actual cloth panels, including moving chest folds.
fn wick(patches:&mut [Option<Patch>;PATCHES],panel:Entity,offset:Vec3,v:Vec3) {
    let nearest=patches.iter_mut().flatten().filter(|p| p.panel==panel)
        .min_by(|a,b| a.offset.distance_squared(offset).total_cmp(&b.offset.distance_squared(offset)));
    if let Some(p)=nearest && p.offset.distance_squared(offset)<0.00055 {
        p.target=(p.target+0.006).min(0.048);
        return;
    }
    if let Some(slot)=patches.iter_mut().find(|p| p.is_none()) {
        *slot=Some(Patch { panel,offset,direction:v.x.atan2(v.z),width:0.007,
            target:(0.013+v.xz().length()*0.008).min(0.028) });
    }
}

const TOWEL: Vec3 = Vec3::new(0.,0.009,-0.047);
const CLOTH_HALF: Vec3 = Vec3::new(0.099,0.005,0.014);
const MAX_SOAK: f32 = 100.;
const CRITICAL: f32 = 85.;

#[derive(Clone,Copy,Default)]
struct Drop {
    p: Vec3,
    v: Vec3,
    life: f32,
    settled: bool,
    attached: Option<(super::ToolId,Vec3)>,
    soak: bool,
}

pub(super) struct Loss {
    pub value: f32,
    pub peak: f32,
    pub soak: f32,
    pub towels: u32,
    pub control: f32,
    drops: [Drop;CAPACITY],
    patches: [Option<Patch>;PATCHES],
    stained: u16,
    dice: Dice,
    spray: u8,
    clock: f32,
}

impl Loss {
    pub fn new(seed: u64) -> Self {
        Self { value: 0., peak: 0., soak: 0., towels: 1, control: 0., drops: [Drop::default();CAPACITY],
            patches:[None;PATCHES],stained:0,
            dice: Dice(seed^0x4288_af37), spray: 0, clock: 0. }
    }

    pub fn towel(&mut self) {
        if self.soak>=MAX_SOAK {
            self.towels += 1;
            self.soak = 0.;
            for d in &mut self.drops { if d.soak { d.life=0.; } }
        }
        self.control = 3.5;
    }

    pub fn impact(&mut self, speed: f32, pressure: i32, pulse: f32) {
        self.value = (self.value+3.+speed.min(1.)*7.).min(100.);
        self.peak = self.peak.max(self.value);
        let chance = 0.38 + speed*0.25 + self.value*0.003 + (pressure as f32+pulse)*0.001;
        if self.dice.next()%100 < (chance*100.) as u32 {
            self.spray = (self.spray+16).min(32);
        }
    }

    #[expect(clippy::too_many_arguments, reason = "Sample the current vitals without borrowing the entire mutable plan")]
    pub fn advance(&mut self, dt: f32, open: bool, active: bool, recovery: bool, stress: f32,
        stability: f32, accuracy: i32, pressure: i32, pulse: f32, speed: f32) {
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
        self.clock -= dt;
        if self.clock<=0. && open && self.value>0.08 {
            self.clock = (0.36-self.value*0.003).max(0.14);
            self.spray = self.spray.max(4);
            let chance = self.value*0.43 + stress*0.35 + speed.min(1.)*10. + (pulse+pressure as f32)*0.06;
            if self.dice.next()%100 < chance as u32 { self.spray = self.spray.max(5); }
        }
    }

    pub fn needs_towel(&self) -> bool { self.soak>=MAX_SOAK || (self.value>=4. && self.control<=0.) }

    pub fn warning(&self) -> &'static str {
        if self.soak>=MAX_SOAK { "TOWEL FULL / REPLACE" }
        else if self.value>=CRITICAL { "CRITICAL / USE TOWEL" }
        else if self.value>=40. { "LOSS RISING / USE TOWEL" }
        else { "" }
    }
}

#[derive(Component)]
pub(super) struct Particle(usize);

pub fn spawn(commands: &mut Commands, parent: Entity, cube: Handle<Mesh>, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let matte = |base_color| StandardMaterial { base_color,perceptual_roughness: 1.,..default() };
    let drop_mesh = meshes.add(Sphere::new(0.5).mesh().uv(8,4));
    let tint = materials.add(matte(STAIN));
    let towel = materials.add(matte(super::lighting::CLOTH));
    let glove = materials.add(matte(Color::srgb_u8(67,115,113)));
    for i in 0..CAPACITY+2+PATCHES {
        let mat = if i==CAPACITY { &towel } else if i==CAPACITY+1 { &glove } else { &tint };
        commands.spawn((ChildOf(parent), Particle(i), Mesh3d(if !(CAPACITY..=CAPACITY+1).contains(&i) { drop_mesh.clone() } else { cube.clone() }), MeshMaterial3d(mat.clone()),
            Transform::default(), Visibility::Hidden, bevy::light::NotShadowCaster));
    }
}

const PALM: Vec3 = Vec3::new(0.,0.028,0.062);
const GLOVE_HALF: Vec3 = Vec3::new(0.027,0.016,0.030);

#[derive(Clone,Copy)]
enum SurfaceHit { Cloth, Drape(Entity,Vec3), Solid, Tool(super::ToolId,Vec3,Quat) }

fn contact(p: Vec3, ceiling: f32, origin: Vec3, angle: Quat, bench: &Bench, table: &TablePlacement,
    panels:&Query<(Entity,&GlobalTransform),With<DrapePanel>>) -> (f32,SurfaceHit) {
    let local = angle.inverse()*(p-origin);
    let mut hit = (0.,SurfaceHit::Solid);
    let mut test = |y, surface| { if y<=ceiling && y>hit.0 { hit=(y,surface); } };
    let surface = table.surface();
    if surface.contains(p) { test(surface.top.y,SurfaceHit::Solid); }
    if local.x.abs()>=0.12 || local.z.abs()>=0.06 {
        for (entity,pose) in panels {
            let frame=pose.affine();
            let offset=p-pose.translation();
            let x=Vec3::from(frame.matrix3.x_axis);
            let z=Vec3::from(frame.matrix3.z_axis);
            if offset.dot(x).abs()<=0.5*x.length_squared() && offset.dot(z).abs()<=0.5*z.length_squared() {
                let top=frame.matrix3.y_axis.y*0.5;
                test(pose.translation().y+top,SurfaceHit::Drape(entity,vec3(offset.x,top+0.0015,offset.z)));
            }
        }
        if let Some(y)=bench.drape_height(p) {test(y-0.01,SurfaceHit::Solid);}
    }
    if local.x.abs()<0.12 && local.z.abs()<0.06 { test(origin.y,SurfaceHit::Solid); }
    if (local-TOWEL).xz().abs().cmple(CLOTH_HALF.xz()).all() {
        test(origin.y+TOWEL.y+CLOTH_HALF.y,SurfaceHit::Cloth);
    }
    for (tool,pos,q,patient) in bench.poses() {
        if !patient { continue; }
        let d = q.inverse()*(p-pos);
        if bench.held()==Some(tool.id) && (d-PALM).xz().abs().cmple(GLOVE_HALF.xz()).all() {
            test(pos.y+PALM.y+GLOVE_HALF.y,SurfaceHit::Tool(tool.id,pos,q));
        }
        if d.xz().abs().cmple(tool.half.xz()).all() {
            test(pos.y+tool.half.y,SurfaceHit::Tool(tool.id,pos,q));
        }
    }
    hit
}

#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn simulate(time: Res<Time>, rig: Res<super::Rig>, mut work: ResMut<Workspace>, level: Res<GoreLevel>,
    patients: Query<(&PatientRoot,&PatientSockets)>, table: Res<TablePlacement>,
    panels:Query<(Entity,&GlobalTransform),With<DrapePanel>>,
    mut ends: Query<(&WorkingEnd,&mut MeshMaterial3d<StandardMaterial>),Without<Particle>>,
    mut pieces: Query<(&Particle,&mut Transform,&mut Visibility,&MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some((_,sites)) = patients.iter().find(|(root,_)| root.0==Room3d::Op) else { return };
    let Workspace { bench,case,.. } = &mut *work;
    let site = sites.get(case.zone());
    let origin = site.world_pos + Vec3::Y*FIELD_HEIGHT;
    let angle = Quat::from_rotation_y(table.surface().yaw+site.yaw);
    let at = case.plan.position();
    let enabled = *level==GoreLevel::Mild && !case.placebo();
    let covered = case.plan.current().kind==super::procedure::Action::Count;
    let sealing = case.plan.current().kind==super::procedure::Action::Seal;
    let loss = &mut case.plan.loss;
    let dt = time.delta_secs().min(0.1);
    let mut absorbed = 0.;
    if loss.peak>0.08 && !covered && let Some((tool,pos,_))=bench.in_hand() {
        let d=angle.inverse()*(pos-origin);
        if d.y.abs()<0.085 && d.x.abs()<0.11 && d.z.abs()<0.044 {
            loss.stained|=1<<tool.id.dock();
        }
    }
    for drop in &mut loss.drops {
        if drop.life<=0. && loss.spray>0 {
            loss.spray -= 1;
            let mut u = || (loss.dice.next()%1000) as f32*0.001;
            let speed = 0.08+u()*0.55;
            let dir = Vec2::from_angle(u()*std::f32::consts::TAU);
            let mut v = vec3(dir.x*speed,0.26+u()*0.54,dir.y*speed);
            let path=u();
            if path<0.44 {
                // Bias part of the stream onto the sleeve or chest beyond the work window.
                let side=if site.local_offset.x>0. {-1.} else {1.};
                let target=if u()<0.55 {vec2(side*(0.133+u()*0.067),(u()-0.5)*0.064)}
                    else {vec2((u()-0.5)*0.24,0.082+u()*0.069)};
                let d=(target-at)/0.16;
                v=vec3(d.x,0.76,d.y);
            } else if path<0.70 {
                let target = vec2((u()-0.5)*0.145,TOWEL.z);
                let d = (target-at)/0.12;
                v = vec3(d.x,0.65,d.y);
            }
            *drop = Drop { p: origin+angle*vec3(at.x,0.008,at.y), v: angle*v, life: 3., ..default() };
        }
        if drop.life<=0. { continue; }
        drop.life -= dt;
        if drop.settled {
            // The dressing covers the working face. Wick settled marks into the
            // towel while closing so they cannot obscure the remaining slots.
            if (sealing || covered) && drop.attached.is_none() && !drop.soak {
                let mut local = angle.inverse()*(drop.p-origin);
                if local.x.abs()<0.10 && local.z.abs()<0.06 && local.y.abs()<0.004 {
                    local.z -= dt*0.095;
                    if local.z < TOWEL.z+CLOTH_HALF.z || covered {
                        drop.soak=true;
                        absorbed+=1.5;
                        local.z=TOWEL.z;
                        local.y=TOWEL.y+CLOTH_HALF.y+0.001;
                        drop.life=drop.life.min(2.);
                    }
                    drop.p=origin+angle*local;
                }
            }
            if let Some((id,offset))=drop.attached {
                if let Some((_,pos,q,_))=bench.poses().find(|(t,_,_,side)| *side && t.id==id) {
                    drop.p=pos+q*offset;
                } else { drop.life=0.; }
            }
            continue;
        }
        let steps = (dt*120.).ceil().max(1.) as usize;
        let h = dt/steps as f32;
        for _ in 0..steps {
            let prev = drop.p;
            drop.v.y -= 9.81*h;
            drop.p += drop.v*h;
            if drop.v.y>=0. { continue; }
            let (height,hit) = contact(drop.p,prev.y,origin,angle,bench,&table,&panels);
            if drop.p.y<=height {
                drop.p.y = height+0.0015;
                drop.settled = true;
                drop.life=6.;
                match hit {
                    SurfaceHit::Cloth => {
                        absorbed += 2.5;
                        drop.soak=true;
                        drop.life=3.;
                    }
                    SurfaceHit::Drape(panel,offset) => {
                        wick(&mut loss.patches,panel,offset,drop.v);
                        drop.life=0.;
                    }
                    SurfaceHit::Tool(id,pos,q) => {
                        loss.stained|=1<<id.dock();
                        drop.attached=Some((id,q.inverse()*(drop.p-pos)));
                    }
                    SurfaceHit::Solid => {
                        // Wick across the work face, away from the prop and into the absorbent strip.
                        let mut local=angle.inverse()*(drop.p-origin);
                        if local.y.abs()<0.004 && local.x.abs()<0.10 && local.z.abs()<0.06
                            && local.xz().distance(at)<0.035 {
                            local.z=TOWEL.z;
                            local.y=TOWEL.y+CLOTH_HALF.y+0.001;
                            drop.p=origin+angle*local;
                            drop.soak=true;
                            drop.life=3.;
                            absorbed+=1.5;
                        }
                    }
                }
                break;
            }
        }
    }
    loss.soak = (loss.soak+absorbed).min(MAX_SOAK);
    for (end,mut mat) in &mut ends {
        let handle=if enabled && loss.stained&(1<<end.0.dock())!=0 {&end.2} else {&end.1};
        if mat.0!=*handle {mat.0=handle.clone();}
    }
    // Off-camera effects still absorb and expire, without invalidating the cached room.
    if rig.locked() && !matches!(rig.station,super::Station::Patient|super::Station::Overview) { return; }
    for (part,mut pose,mut visible,mat) in &mut pieces {
        let transform = if part.0==CAPACITY {
            let tint = (loss.soak*0.01).sqrt().mul_add(20.,0.49) as u8;
            let color = Color::srgb_u8(198-tint*4,196-tint*8,186-tint*7);
            if materials.get(&mat.0).is_some_and(|m| m.base_color!=color) {
                materials.get_mut(&mat.0).unwrap().base_color = color;
                pose.set_changed();
            }
            enabled.then(|| Transform::from_translation(origin+angle*TOWEL)
                .with_rotation(angle).with_scale(CLOTH_HALF*2.))
        } else if part.0>CAPACITY+1 {
            loss.patches[part.0-CAPACITY-2].as_mut().filter(|_|enabled).and_then(|p| {
                let (_,panel)=panels.get(p.panel).ok()?;
                p.width=(p.width+dt*0.052).min(p.target);
                Some(Transform::from_translation(panel.translation()+p.offset)
                    .with_rotation(Quat::from_rotation_y(p.direction))
                    .with_scale(vec3(p.width,0.002,p.width*1.48)))
            })
        } else if part.0==CAPACITY+1 {
            bench.poses().find(|(tool,_,_,patient)| *patient && bench.held()==Some(tool.id))
                .map(|(_,pos,q,_)| Transform::from_translation(pos+q*PALM).with_rotation(q).with_scale(GLOVE_HALF*2.))
        } else {
            let d = loss.drops[part.0];
            (enabled && d.life>0.).then(|| {
                let pose=Transform::from_translation(d.p);
                if d.settled {
                    let duration=if d.soak {3.} else {6.};
                    let spread=1.+(duration-d.life).clamp(0.,0.4)*2.;
                    let width=0.008*spread*d.life.min(1.);
                    pose.with_rotation(Quat::from_rotation_y(d.v.x.atan2(d.v.z)))
                        .with_scale(vec3(width,0.002,width*1.5))
                } else {
                    pose.with_rotation(Quat::from_rotation_arc(Vec3::Y,d.v.normalize_or(Vec3::Y)))
                        .with_scale(vec3(0.007,0.008+d.v.length()*0.012,0.007))
                }
            })
        };
        visible.set_if_neq(if transform.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(t) = transform { pose.set_if_neq(t); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drape_and_tip_outlast_a_towel_swap_but_not_admission() {
        let mut loss=Loss::new(1);
        let id=Entity::PLACEHOLDER;
        wick(&mut loss.patches,id,Vec3::ZERO,Vec3::X);
        wick(&mut loss.patches,id,Vec3::X*0.002,Vec3::Z);
        loss.stained=1<<super::super::ToolId::Forceps.dock();
        loss.soak=100.;
        loss.towel();
        assert_eq!(loss.patches.iter().flatten().count(),1);
        assert!(loss.patches[0].unwrap().target>0.021);
        assert_ne!(loss.stained,0);
        let next=Loss::new(2);
        assert_eq!(next.stained,0);
        assert!(next.patches.iter().all(Option::is_none));
    }
}
