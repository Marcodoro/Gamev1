//! Rigid surface attachments. Positions are local metres on a socket pivot.
use bevy::prelude::*;
use super::{Room3d, Workspace,geometry, procedure::{Action, Shape}, patient::{PatientRoot, PatientSockets, TreatmentZone}};

const MAX_MARKS_PER_PATIENT: usize = 12;

#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum GoreLevel { Off, #[default] Mild }

impl GoreLevel {
    pub fn toggle(&mut self) {
        *self = if *self == Self::Off { Self::Mild } else { Self::Off };
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum SurfaceMarkKind {
    #[allow(dead_code)] SplintBand, #[allow(dead_code)] SurfaceScuff,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct SurfaceMark {
    pub kind: SurfaceMarkKind,
    pub zone: TreatmentZone,
    pub offset: Vec3,
}

struct Spec {
    size: Vec3,
    color: u32,
    round: bool,
}

const MARKS: [Spec; 2] = [
    Spec { size: Vec3::new(0.052,0.006,0.060), color: 0x9ca1a3, round: false },
    Spec { size: Vec3::new(0.062,0.003,0.026), color: 0x80786c, round: true },
];

// All lengths are in metres, relative to rigid sockets.
const DRAPE_OVERHANG: f32 = 0.016;
const HEM_CLEARANCE: f32 = 0.009;
const FOOT_ALLOWANCE: f32 = 0.076;
const COLLAR_INSET: f32 = 0.008;
const FOLD_LIP: f32 = 0.016;
const WINDOW_HALF: Vec2 = Vec2::new(0.120,0.060);
const WINDOW_PADDING: f32 = 0.012;
const WIDTH: i32 = 160;
const HEIGHT: i32 = 80;
const LIP: u32 = 0x356782;
type Pixel = [u8;4];

fn rgb(tint: u32) -> Pixel { [(tint>>16) as u8,(tint>>8) as u8,tint as u8,255] }

// Two canvas pixels per sample, clipped to the actual 192 x 60 mm opening.
const COLS: usize = 64;
const ROWS: usize = 20;
const CELL: f32 = 0.003;
const AUTO_PERCENT: u32 = 90;
use super::seam::{Edge,SiteAnchor};
// Align each shape's underside with the recessed bed.
fn seat_height(shape:Shape,scale:f32)->f32 {
    let depth=match shape {Shape::Pin=>0.003,Shape::Ring=>0.0025,Shape::Bolt=>0.005,Shape::Shard=>0.0031};
    0.001+depth*scale
}

pub(super) struct Wash {
    opacity: [u8;COLS*ROWS],
    hits: u32,
    eligible:[u64;ROWS],
    total:u32,
    revision: u32,
}

impl Default for Wash {
    fn default() -> Self { Self { opacity:[0;COLS*ROWS], hits:0, eligible:[u64::MAX;ROWS], total:(COLS*ROWS) as u32, revision:0 } }
}

impl Wash {
    // Only the opening is exempt. The surface still receives the full swept brush.
    pub fn exclude(&mut self,site:Option<SiteAnchor>) {
        for (row,bits) in self.eligible.iter_mut().enumerate() {
            for col in 0..COLS {
                let p=vec2(col as f32-31.5,row as f32-9.5)*CELL;
                let mask=(p.x/0.097).powi(4)+(p.y/0.030).powi(4);
                if mask>1. || site.is_some_and(|s| {
                    let local=s.plane(p)/s.profile.half;
                    local.x.powi(4)+local.y.powi(2)<1.
                }) {
                    *bits &= !(1<<col);
                    self.total-=1;
                }
            }
        }
    }
    pub fn coverage(&self) -> f32 { self.hits as f32/self.total as f32 }
    pub fn complete(&self) -> bool { self.hits*100>=AUTO_PERCENT*self.total }

    // A swept disc also covers the distance between two cursor samples.
    pub fn stamp(&mut self, a: Vec2, b: Vec2, radius: f32) {
        let d=b-a;
        let inv=1./d.length_squared().max(1e-10);
        let edge=radius+CELL;
        let mut dirty=false;
        for (i,pixel) in self.opacity.iter_mut().enumerate() {
            if *pixel==255 {continue;}
            let point=vec2((i%COLS) as f32-31.5,(i/COLS) as f32-9.5)*CELL;
            let nearest=a+d*((point-a).dot(d)*inv).clamp(0.,1.);
            let dist=point.distance_squared(nearest);
            if dist>=edge*edge {continue;}
            let alpha=((edge-dist.sqrt())*(255./(2.*CELL))).round() as u8;
            if alpha>*pixel {
                if alpha>=128 && *pixel<128 && self.eligible[i/COLS]&(1<<(i%COLS))!=0 { self.hits+=1; }
                *pixel=alpha;
                dirty=true;
            }
        }
        if dirty { self.revision=self.revision.wrapping_add(1); }
    }

    fn sample(&self,x:i32,y:i32) -> u8 {
        let u=((x-16)*2-1).clamp(0,252) as usize;
        let v=((y-20)*2-1).clamp(0,76) as usize;
        let row=|j:usize| {
            let at=j*COLS;
            u32::from(self.opacity[at+u/4])*(4-u%4) as u32
                +u32::from(self.opacity[at+(u/4+1).min(COLS-1)])*(u%4) as u32
        };
        ((row(v/4)*(4-v%4) as u32+row((v/4+1).min(ROWS-1))*(v%4) as u32)/16) as u8
    }
}

#[test]
fn brush_threshold_and_repeat_contact() {
    let mut wash=Wash::default();
    let tip=super::tools::SWAB_RADIUS;
    wash.stamp(Vec2::ZERO,Vec2::ZERO,tip);
    let revision=wash.revision;
    wash.stamp(Vec2::ZERO,Vec2::ZERO,tip);
    assert_eq!(revision,wash.revision);
    wash.hits=1151;
    assert!(!wash.complete());
    wash.hits+=1;
    assert!(wash.complete());
}

fn amber(tone:u32, amount:u8) -> Pixel {
    let mut skin=rgb(tone);
    let golden=if skin[0]>175 { [151,80,24] } else { [194,120,46] };
    for (channel,warm) in skin.iter_mut().zip(golden) {
        *channel=(f32::from(*channel)+(warm as f32-f32::from(*channel))*(amount as f32*0.68/255.)) as u8;
    }
    skin
}

#[derive(Clone,Copy,PartialEq)]
struct Field {
    tone: u32,
    action: Action,
    revision: u32,
    seed: u64,
    finish: u8,
    dressing:bool,
}

#[derive(Resource,Default)]
pub(super) struct SurfaceStainCanvas {
    key: Option<Field>,
    dirty: bool,
}

impl SurfaceStainCanvas {
    fn prepare(&mut self, case: &super::cases::Case, tone: u32, dt:f32) {
        let p = &case.plan;
        let finish=if p.wash.complete() {
            let old=self.key.filter(|k| k.seed==case.record.seed).map_or(0,|k| k.finish);
            old.saturating_add((dt*1150.).ceil() as u8)
        } else {0};
        let key = Some(Field { tone, action:p.current().kind, revision:p.wash.revision,
            seed:case.record.seed,finish,dressing:p.dressing });
        if self.key!=key {
            self.key=key;
            self.dirty=true;
        }
    }

    fn pixel(&self, wash:&Wash,x:i32,y:i32) -> Pixel {
        let Field { tone,action,finish,dressing,.. } = self.key.unwrap();
        let dx = (x-80).abs();
        let dy = (y-40).abs();
        match action {
            Action::Seal if dressing => {
                if (dx-56).abs()<=1 && y%8<5 || (dy-15).abs()<=1 && x%8<5 && dx<=56 {
                    return rgb(0xc8c6bc);
                }
                if dx<55 && dy<14 { return rgb(0x2a695b); }
            }
            Action::Count if dx<56 && dy<16 => {
                return rgb(if dy>12 || dx>50 {0x2a695b} else {0xc8c6bc});
            }
            _ => {}
        }
        let mut pixel=amber(tone,wash.sample(x,y).max(finish));
        let n=(x+y*WIDTH) as u32;
        let grain=((n.wrapping_mul(0x9e3779b9)^n.wrapping_mul(0x8da6b343).rotate_left(11))>>29) as i8-4;
        for c in &mut pixel[..3] {*c=c.saturating_add_signed(grain);}
        pixel
    }
}

pub(super) fn upload(work:Res<Workspace>,mut canvas: ResMut<SurfaceStainCanvas>, kit: Res<Kit>,
    mut images: ResMut<Assets<Image>>, mut layers: Query<&mut Layer>) {
    if !canvas.dirty { return; }
    let Ok(mut layer) = layers.single_mut() else { return };
    let Some(mut image) = images.get_mut(&kit.image) else { return };
    let Some(data) = image.data.as_deref_mut() else { return };
    for (i,pixel) in data.as_chunks_mut::<4>().0.iter_mut().take((WIDTH*HEIGHT) as usize).enumerate() {
        *pixel = canvas.pixel(&work.case.plan.wash,i as i32%WIDTH,i as i32/WIDTH);
    }
    geometry::mips(data,WIDTH as usize,HEIGHT as usize);
    canvas.dirty = false;
    layer.set_changed();
}

#[derive(Resource)]
pub(super) struct Kit {
    image: Handle<Image>,
    window: Handle<Mesh>,
    fabric: Handle<StandardMaterial>,
    blue: Handle<StandardMaterial>,
    lip: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    disc: Handle<Mesh>,
    colors: [Handle<StandardMaterial>; MARKS.len()],
    props:[Handle<Mesh>;4],
    border:Handle<Mesh>,
    towel:Handle<Mesh>,
    cotton:Handle<StandardMaterial>,
    recess:Handle<Mesh>,
    marker:Handle<Mesh>,
    strand:Handle<Mesh>,
    pub blade:Handle<Mesh>,
    pub rounded:Handle<Mesh>,
    trace:Handle<Mesh>,
    stain:Handle<StandardMaterial>,
    pub rail: Handle<StandardMaterial>,
    nylon: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    bevel: Handle<StandardMaterial>,
}

impl Kit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, cube: Handle<Mesh>) -> Self {
        let image = super::displays::blank_image((WIDTH as u32,HEIGHT as u32),images);
        geometry::filtered(&mut images.get_mut(&image).unwrap());
        let weave=geometry::weave(images);
        let fabric=materials.add(StandardMaterial {base_color_texture:Some(image.clone()),
            perceptual_roughness:0.76,..default()});
        let cotton=materials.add(StandardMaterial {base_color:super::lighting::CLOTH,
            base_color_texture:Some(weave.clone()),perceptual_roughness:0.94,..default()});
        let blue=materials.add(StandardMaterial {base_color:Color::srgb_u8(48,85,101),
            base_color_texture:Some(weave),perceptual_roughness:0.91,..default()});
        let rail=materials.add(StandardMaterial {base_color:Color::srgb_u8(201,211,216),
            metallic_roughness_texture:Some(geometry::steel(images)),metallic:0.77,perceptual_roughness:0.43,..default()});
        let stain=materials.add(StandardMaterial {base_color:Color::srgb_u8(112,46,40),
            perceptual_roughness:0.52,..default()});
        let mut matte = |rgb: u32| materials.add(StandardMaterial {
            base_color: Color::srgb_u8((rgb>>16) as u8,(rgb>>8) as u8,rgb as u8),
            perceptual_roughness: 0.92, ..default()
        });
        Self {
            image,fabric,window:meshes.add(geometry::skin()),
            blue,lip:matte(LIP),cube,rail,cotton,stain,trace:meshes.add(geometry::trace()),
            border:meshes.add(geometry::drape()),towel:meshes.add(geometry::towel()),
            marker:meshes.add(geometry::marker()),
            strand:meshes.add(Cylinder::new(0.5,1.).mesh().resolution(10)),
            rounded:meshes.add(geometry::rounded()),blade:meshes.add(geometry::blade()),
            props:[Shape::Pin,Shape::Shard,Shape::Ring,Shape::Bolt].map(|s|meshes.add(geometry::prop(s))),
            recess:meshes.add(geometry::recess()),
            disc: meshes.add(Cylinder::new(0.5,1.).mesh().resolution(24)),
            colors: MARKS.map(|spec| matte(spec.color)),
            nylon:matte(0x162636),slate:matte(0x49474a),bevel:matte(0x956f5d),
        }
    }
}

#[derive(Component)]
struct SurfaceDecalSlot;

#[derive(Component)]
pub(super) struct Layer {
    slots: [Entity; MAX_MARKS_PER_PATIENT],
    marks: std::collections::VecDeque<SurfaceMark>,
    persistent: usize,
    plan: Option<(TreatmentZone,bool)>,
    plate: Entity,
    flap: Entity,

}

impl Layer {
    // Persistent marks stay at the front. Recycle the oldest dynamic slot.
    pub fn push(&mut self, mark: SurfaceMark) {
        if self.marks.len() == MAX_MARKS_PER_PATIENT {
            if self.persistent == MAX_MARKS_PER_PATIENT { return; }
            self.marks.remove(self.persistent);
        }
        self.marks.push_back(mark);
        self.plan=None;
    }
}

fn drape(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, plate: Entity) -> Entity {
    let fold = |commands: &mut Commands, parent: Entity, p: Vec3, size: Vec3, mat: &Handle<StandardMaterial>| {
        let panel=commands.spawn((ChildOf(parent),bevy::light::NotShadowCaster,Mesh3d(kit.cube.clone()),MeshMaterial3d(mat.clone()),
            Transform::from_translation(p).with_scale(size)));
        panel.id()
    };
    let t = sockets.torso;
    let h = t.half;
    let y = h.y+0.009;
    let cx = sockets.get(TreatmentZone::Torso).local_offset.x;
    // Four panels around a chest opening. The centre flap closes for arm procedures.
    let opening = WINDOW_HALF-Vec2::splat(WINDOW_PADDING);
    let collar = -h.x+COLLAR_INSET;
    for (a,b) in [(collar,cx-opening.x),(cx+opening.x,h.x)] {
        fold(commands,t.pivot,vec3((a+b)*0.5,y,0.),vec3(b-a,0.008,h.z*2.),&kit.blue);
    }
    fold(commands,t.pivot,vec3(collar+FOLD_LIP,y+0.006,0.),vec3(FOLD_LIP*2.,0.008,h.z*2.),&kit.lip);
    for side in [-1.,1.] {
        fold(commands,t.pivot,vec3(cx,y,side*(h.z+opening.y)*0.5),vec3(2.*opening.x,0.008,h.z-opening.y),&kit.blue);
        fold(commands,t.pivot,vec3(0.006,y+0.005,side*(h.z-0.010)),vec3(h.x*2.-0.016,0.004,FOLD_LIP),&kit.lip);
        fold(commands,t.pivot,vec3(0.006,y-0.026,side*h.z),vec3(h.x*2.-0.014,0.058,0.005),&kit.blue);
    }
    let flap = fold(commands,t.pivot,vec3(cx,y,0.),vec3(2.*opening.x,0.008,2.*opening.y),&kit.blue);
    // Both legs share a cover centred between their pivots, tucked just above the pad.
    let leg = sockets.legs[0];
    let v = leg.half;
    let drop = (2.*h.y-2.*v.y).max(0.004);
    fold(commands,t.pivot,vec3(h.x,y-drop*0.5,0.),vec3(0.008,drop+0.012,h.z*2.),&kit.blue);
    let center = v.z+0.007;
    let inner = center+v.z+0.005;
    let width = inner+DRAPE_OVERHANG;
    let start = -v.x;
    let toe = v.x+FOOT_ALLOWANCE;
    let ankle = v.x-0.072;
    let cover_y = v.y+0.010;
    let foot_y = 0.137;
    let length = toe-start;
    let mid = (toe+start)*0.5;
    let bottom = -v.y+HEM_CLEARANCE;
    fold(commands,leg.pivot,vec3((start+ankle)*0.5,cover_y,center),vec3(ankle-start,0.010,inner*2.),&kit.blue);
    fold(commands,leg.pivot,vec3(ankle,(foot_y+cover_y)*0.5,center),
        vec3(0.012,(foot_y-cover_y).abs()+0.008,width*2.),&kit.lip);
    fold(commands,leg.pivot,vec3((ankle+toe)*0.5,foot_y,center),vec3(toe-ankle,0.010,width*2.),&kit.blue);
    fold(commands,leg.pivot,vec3(toe,(foot_y+bottom)*0.5,center),vec3(0.009,foot_y-bottom,width*2.),&kit.blue);
    for side in [-1.,1.] {
        let edge = center+width*side;
        // Fold down beside the calves, ending where the foot panel starts.
        let span = width-inner;
        let fall = cover_y-0.012;
        commands.spawn((ChildOf(leg.pivot),bevy::light::NotShadowCaster,
            Mesh3d(kit.cube.clone()),MeshMaterial3d(kit.blue.clone()),
            Transform::from_xyz((start+ankle)*0.5,cover_y-fall*0.5,center+side*(inner+span*0.5))
                .with_scale(vec3(ankle-start,0.010,span.hypot(fall)))
                .with_rotation(Quat::from_rotation_x(side*fall.atan2(span)))));
        fold(commands,leg.pivot,vec3(mid,(bottom+0.012)*0.5,edge),vec3(length,0.012-bottom,0.010),&kit.blue);
        fold(commands,leg.pivot,vec3(mid,bottom,edge),vec3(length,0.012,0.012),&kit.lip);
        fold(commands,leg.pivot,vec3((ankle+toe)*0.5,(foot_y+0.012)*0.5,edge),
            vec3(toe-ankle,foot_y-0.012,0.010),&kit.blue);
        fold(commands,leg.pivot,vec3((start+ankle)*0.5,cover_y+0.005,center+side*(inner-0.014)),
            vec3(ankle-start,0.004,FOLD_LIP),&kit.lip);
    }
    // Separate sleeve covers preserve the arm profiles and expose the hands.
    for arm in sockets.arms {
        let v = arm.half;
        let width = 2.*v.z+0.012;
        let y = v.y+0.009;
        fold(commands,arm.pivot,vec3(-v.x*0.17,y,0.),vec3(v.x*1.66,0.008,width),&kit.blue);
        fold(commands,arm.pivot,vec3(v.x*0.63,y+0.004,0.),vec3(FOLD_LIP,0.004,width),&kit.lip);
        for side in [-1.,1.] {
            fold(commands,arm.pivot,vec3(-v.x*0.17,y-v.y*0.65,side*width*0.5),
                vec3(v.x*1.66,1.3*v.y,0.006),&kit.blue);
        }
    }
    for (mesh,mat,pose) in [(&kit.window,&kit.fabric,Transform::default()),
        (&kit.border,&kit.blue,Transform::default()),
        (&kit.towel,&kit.cotton,Transform::from_xyz(0.,-0.0036,-0.047))] {
        commands.spawn((ChildOf(plate),Mesh3d(mesh.clone()),MeshMaterial3d(mat.clone()),pose,
            bevy::light::NotShadowCaster));
    }
    flap
}

fn object_parts(commands:&mut Commands, kit:&Kit, root:Entity,wanted:Shape) {
    commands.spawn((ChildOf(root),bevy::light::NotShadowCaster,
        Mesh3d(kit.props[wanted as usize].clone()),MeshMaterial3d(kit.rail.clone()),Transform::default()));
}

#[derive(Component)]
pub(super) struct SeamRoot;

#[derive(Component,Clone,Copy)]
pub(super) enum Part {
    Bed,Guide,Ink,Blade,Pen,Bead(usize),Eye(Edge), Thread(usize,usize), Preview, Needle, Handle,
}
const LINKS:usize=6;
pub(super) const THREAD_Y:f32=0.00295;

fn bed(half:f32,width:f32)->Transform {
    Transform::from_scale(vec3(half,1.,width))
}

pub(super) fn exam_site(commands:&mut Commands,kit:&Kit,parent:Entity,site:SiteAnchor,
    object:super::procedure::Object,external:bool) {
    let h=site.profile.half;
    commands.spawn((ChildOf(parent),Mesh3d(kit.recess.clone()),MeshMaterial3d(kit.bevel.clone()),
        bed(h.x,h.y),bevy::light::NotShadowCaster));
    if external {
        let root=commands.spawn((ChildOf(parent),Transform::from_xyz(0.,seat_height(object.shape,object.scale()),0.)
            .with_scale(Vec3::splat(object.scale())),Visibility::Inherited)).id();
        object_parts(commands,kit,root,object.shape);
    }
}

fn mount_seam(commands:&mut Commands,kit:&Kit,plate:Entity,site:SiteAnchor) {
    let root=commands.spawn((ChildOf(plate),SeamRoot,site.tangent(),Visibility::Inherited)).id();
    let mut add=|part:Part,mat:&Handle<StandardMaterial>| {
        let mesh=match part {
            Part::Eye(_)=>&kit.disc, Part::Bead(_)=>&kit.trace, Part::Blade=>&kit.blade,
            Part::Bed=>&kit.recess,Part::Pen=>&kit.marker,
            Part::Handle|Part::Thread(..)|Part::Preview|Part::Needle=>&kit.strand,
            Part::Guide|Part::Ink=>&kit.cube,
        };
        commands.spawn((ChildOf(root),part,super::patient::Motion,Visibility::Hidden,Transform::default(),
            Mesh3d(mesh.clone()),MeshMaterial3d(mat.clone()),bevy::light::NotShadowCaster));
    };
    add(Part::Bed,&kit.bevel);
    add(Part::Guide,&kit.slate);
    add(Part::Ink,&kit.nylon);
    add(Part::Blade,&kit.rail);
    add(Part::Pen,&kit.slate);
    for i in 0..9 {add(Part::Bead(i),&kit.stain);}
    for pair in 0..site.profile.pairs {
        for side in [false,true] {add(Part::Eye(Edge{pair,side}),&kit.nylon);}
        for i in 0..LINKS { add(Part::Thread(pair,i),&kit.nylon); }
    }
    add(Part::Preview,&kit.nylon);
    add(Part::Needle,&kit.rail);
    add(Part::Handle,&kit.slate);
}

fn link(a:Vec3,b:Vec3,r:f32)->Transform {
    let d=b-a;
    Transform::from_translation((a+b)*0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y,d.normalize_or(Vec3::Y)))
        .with_scale(vec3(r,d.length()+r*0.22,r))
}

pub(super) fn seam_view(work:Res<Workspace>,kit:Res<Kit>,level:Res<GoreLevel>,
    mut parts:Query<(&Part,&mut Transform,&mut Visibility,&mut MeshMaterial3d<StandardMaterial>)>) {
    let case=&work.case;
    let c=&case.plan.closure;
    let open=case.slot_open();
    let closing=case.plan.suturing();
    let cutting=case.plan.cutting();
    let cut=&case.plan.incision;
    let loss=&case.plan.loss;
    let length=if cutting {cut.progress} else {1.};
    let w=c.width()*length.sqrt();
    let angle=c.site.angle;
    let height=|p:Vec2|geometry::crown(angle.cos()*p.y-angle.sin()*p.x);
    let h=c.site.profile.half.x;
    let at=|p:Vec2|vec3(p.x,THREAD_Y,p.y);
    for (&part,mut pose,mut vis,mut material) in &mut parts {
        let next=if !open && !cutting {None} else {match part {
            Part::Bed if length>0.001=>{
                Some(bed(h*length,w).with_translation(Vec3::X*(length-1.)*h))
            }
            Part::Guide if cutting && cut.drawing()=>Some(Transform::from_xyz(cut.mark*h,0.00024,0.)
                .with_scale(vec3(2.*h*(1.-cut.mark),0.00018,0.00058))),
            Part::Ink if cutting && cut.mark>0.=>{
                let len=cut.mark-cut.progress;
                (len>0.).then(|| Transform::from_xyz((cut.mark+cut.progress-1.)*h,0.00051,0.)
                    .with_scale(vec3(2.*h*len,0.00025,0.0011)))
            }
            Part::Pen if cutting && cut.drawing()=>cut.tip.map(|p|{
                let tip=vec3(p.x,height(p)+0.0009,p.y);
                Transform::from_translation(tip).with_rotation(Quat::from_rotation_arc(Vec3::X,vec3(0.032,0.053,0.025).normalize()))
            }),
            Part::Blade if cutting && !cut.drawing()=>cut.tip.map(|p|{
                Transform::from_xyz(p.x,height(p)+if cut.dragging {0.00065}else{0.0038},p.y)
                    .with_rotation(Quat::from_rotation_y(-0.4)*Quat::from_rotation_z(0.34)*Quat::from_rotation_x(1.05))
            }),
            Part::Bead(i) if *level==GoreLevel::Mild && loss.trace_end>0. && !closing=>{
                let r=loss.beads[i];
                let u=(i as f32+r-0.16)/9.;
                let age=(loss.trace_end-u)*12.;
                if age<=0. {None} else {
                    let t=2.*u/length-1.;
                    let x=(2.*u-1.)*h;
                    let z=super::seam::rim_factor(t)*w*(if i%2==0 {1.} else {-1.});
                    let size=age.min(1.)*r*r;
                    Some(Transform::from_xyz(x,0.00269,z)
                        .with_scale(vec3(size*0.0048,0.00055,size*0.00165)))
                }
            }
            Part::Eye(e) if closing && c.armed && !c.done(e.pair)=>{
                let active=c.selected.is_some_and(|s|s.pair==e.pair) || c.hover==Some(e);
                let mat=if active {&kit.rail} else {&kit.nylon};
                if material.0!=*mat {material.0=mat.clone();}
                Some(Transform::from_translation(at(c.point(e))).with_scale(vec3(0.0035,0.00087,0.0035)))
            }
            Part::Thread(pair,i) if c.done(pair)=>{
                let p=c.point(Edge{pair,side:true});
                let arc=|k:usize| {
                    let t=2.*k as f32/LINKS as f32-1.;
                    let bow=1.-t*t;
                    vec3(p.x-bow*0.0018,THREAD_Y+bow*(0.0018+p.y*0.14),p.y*t)
                };
                Some(link(arc(i),arc(i+1),0.00165))
            }
            Part::Preview if closing=>c.selected.zip(c.tip).map(|(e,p)|
                link(at(c.point(e)),at(p)+Vec3::Y*0.003,0.001)),
            Part::Needle if closing=>c.tip.map(|p|link(at(p),at(p)+vec3(0.010,0.009,0.005),0.0014)),
            Part::Handle if closing=>c.tip.map(|p|link(at(p)+vec3(0.010,0.009,0.005),
                at(p)+vec3(0.060,0.047,0.030),0.004)),
            _=>None,
        }};
        vis.set_if_neq(if next.is_some(){Visibility::Inherited}else{Visibility::Hidden});
        if let Some(t)=next {pose.set_if_neq(t);}
    }
}

pub(super) fn mount(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, initial: &[SurfaceMark],case:&super::cases::Case) {
    let owner = sockets.arms[0].pivot;
    let slots = std::array::from_fn(|_| commands.spawn((ChildOf(owner), SurfaceDecalSlot,
        Transform::default(), Visibility::Hidden)).id());
    let plate = commands.spawn((ChildOf(owner), Transform::default(), Visibility::Hidden)).id();
    let flap = drape(commands,kit,sockets,plate);
    mount_seam(commands,kit,plate,case.plan.closure.site);
    if case.def.has_object() {
        let obj=case.plan.object;
        for index in 0..=usize::from(obj.second) {
            let root = commands.spawn((ChildOf(plate), Seated(index), Visibility::Hidden,Transform::default())).id();
            object_parts(commands,kit,root,if index==0 {obj.shape} else {Shape::Shard});
        }
    }
    let mut layer = Layer { slots, marks: std::collections::VecDeque::with_capacity(MAX_MARKS_PER_PATIENT),
        persistent: 0, plan: None, plate, flap };
    for mark in initial.iter().take(MAX_MARKS_PER_PATIENT) { layer.push(*mark); }
    layer.persistent = layer.marks.len();
    commands.entity(owner).insert(layer);
}

// Above the 15 mm folded sleeve edge, even on a narrow arm.
pub(super) const FIELD_HEIGHT: f32 = 0.022;

#[derive(Component)]
pub(super) struct Seated(usize);

#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn sync(time:Res<Time>,mut commands: Commands, mut canvas: ResMut<SurfaceStainCanvas>, kit: Res<Kit>, work: Res<Workspace>,
    patients: Query<(&PatientRoot,&PatientSockets)>, mut layers: Query<&mut Layer>,
    mut objects: Query<(&Seated,&mut Transform,&mut Visibility)>) {
    let Some((_,sockets)) = patients.iter().find(|(root,_)| root.0==Room3d::Op) else { return };
    let Ok(mut layer) = layers.single_mut() else { return };
    let case = &work.case;
    let zone = case.zone();
    let plan = &case.plan;
    let obj = plan.object;
    let show = !case.placebo() && case.def.target_room==Room3d::Op;
    canvas.prepare(case,sockets.skin,time.delta_secs());
    for (index,mut pose,mut vis) in &mut objects {
        let second = index.0==1;
        let present = case.prop_present()
            && if second { obj.second } else { !plan.fragment };
        vis.set_if_neq(if present { Visibility::Inherited } else { Visibility::Hidden });
        if !present { continue; }
        let moving = second==plan.fragment;
        let pos = if moving { plan.position() } else { obj.fragment() };
        let scale = if second { 0.53 } else { obj.scale() };
        let lift = if moving { plan.grip*0.018 } else { 0. };
        let seat=if second {seat_height(Shape::Shard,scale)} else {seat_height(obj.shape,scale)};
        pose.set_if_neq(Transform::from_xyz(pos.x,seat+lift+geometry::crown(pos.y),pos.y)
            .with_rotation(Quat::from_rotation_y(if second { -0.5 } else { obj.angle }))
            .with_scale(Vec3::splat(scale)));
    }
    let key = (zone,show);
    if layer.plan==Some(key) { return; }
    let site = sockets.get(zone);
    commands.entity(layer.flap).insert(if show && zone==TreatmentZone::Torso {
        Visibility::Hidden
    } else { Visibility::Inherited });
    commands.entity(layer.plate).insert((ChildOf(site.pivot),
        Transform::from_translation(site.local_offset + Vec3::Y*FIELD_HEIGHT).with_rotation(Quat::from_rotation_y(site.yaw)),
        if show { Visibility::Inherited } else { Visibility::Hidden }));
    layer.plan = Some(key);

    for (i,&entity) in layer.slots.iter().enumerate() {
        let Some(mark) = layer.marks.get(i)
            else { commands.entity(entity).insert(Visibility::Hidden); continue };
        let spec = &MARKS[mark.kind as usize];
        let socket = sockets.get(mark.zone);
        let mesh = if spec.round { &kit.disc } else { &kit.cube };
        commands.entity(entity).insert((ChildOf(socket.pivot), Visibility::Inherited,
            Transform::from_translation(socket.local_offset+mark.offset).with_scale(spec.size),
            Mesh3d(mesh.clone()), MeshMaterial3d(kit.colors[mark.kind as usize].clone())));
    }
}
