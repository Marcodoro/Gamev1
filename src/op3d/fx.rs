//! Rigid surface attachments. Positions are local metres on a socket pivot.
use bevy::prelude::*;
use super::{Room3d, Workspace, procedure::{Action, Shape}, patient::{PatientRoot, PatientSockets, TreatmentZone}};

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
const BLUE: u32 = 0x244e66;
const LIP: u32 = 0x356782;
type Pixel = [u8;4];

fn rgb(tint: u32) -> Pixel { [(tint>>16) as u8,(tint>>8) as u8,tint as u8,255] }

// Two canvas pixels per sample, clipped to the actual 192 x 60 mm opening.
const COLS: usize = 64;
const ROWS: usize = 20;
const CELL: f32 = 0.003;
const AUTO_PERCENT: u32 = 90;
const SLOT_HALF: Vec2 = Vec2::new(0.034,0.015);
const SLOT_OFFSET: Vec2 = Vec2::new(0.,0.);
const RIM_DEPTH: f32 = 0.0035;

pub(super) struct Wash {
    opacity: [u8;COLS*ROWS],
    hits: u32,
    revision: u32,
}

impl Default for Wash {
    fn default() -> Self { Self { opacity:[0;COLS*ROWS], hits:0, revision:0 } }
}

impl Wash {
    pub fn coverage(&self) -> f32 { self.hits as f32/(COLS*ROWS) as f32 }
    pub fn complete(&self) -> bool { self.hits*100>=AUTO_PERCENT*(COLS*ROWS) as u32 }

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
                if alpha>=128 && *pixel<128 { self.hits+=1; }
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
    angle: f32,
    strips: u16,
    seat: Vec2,
    size: usize,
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
        let key = Some(Field { tone, action:if p.current().kind==Action::Verify && !case.site_known() {Action::Clean} else {p.current().kind}, revision:p.wash.revision,seed:case.record.seed,finish,
            angle:if p.fragment {-0.5} else {p.object.angle}, strips:p.strips,
            seat:p.object.origin(p.fragment), size:if p.fragment {0} else {p.object.size} });
        if self.key!=key {
            self.key=key;
            self.dirty=true;
        }
    }

    fn pixel(&self, wash:&Wash,x:i32,y:i32) -> Pixel {
        use super::procedure::{STRIPS,slot_center};
        let Field { tone,action,finish,strips,seat,size,angle,.. } = self.key.unwrap();
        let dx = (x-80).abs();
        let dy = (y-40).abs();
        let point = vec2((x-80) as f32,(y-40) as f32)*0.0015;
        let edge = (16-x).max(x-143).max(20-y).max(y-59);
        if edge>0 { return rgb(match edge {1..=2=>0x1d4054,3..=5=>LIP,7=>0x1e4359,_=>BLUE}); }
        match action {
            Action::Verify|Action::Extract => {
                let local=Vec2::from_angle(angle).rotate(point-seat-SLOT_OFFSET);
                let half=SLOT_HALF*[0.75,0.9,1.][size];
                let d=local.abs()-half;
                let bevel=d.max_element().max((d.x+d.y+0.006)*std::f32::consts::FRAC_1_SQRT_2);
                if bevel<0. {
                    return rgb(if bevel < -RIM_DEPTH {0x685247}
                        else if local.y<0. || local.x< -half.x+0.004 {0x493c36} else {0x99745c});
                }
            }
            Action::Seal if strips==15 => {
                if (dx-56).abs()<=1 && y%8<5 || (dy-15).abs()<=1 && x%8<5 && dx<=56 {
                    return rgb(0xc8c6bc);
                }
                if dx<55 && dy<14 { return rgb(0x2a695b); }
            }
            Action::Seal if dx<60 && dy<=14 => {
                let i = ((x-20)/30) as usize;
                debug_assert!(i<STRIPS);
                let d = ((point.x-slot_center(i).x).abs()/0.0015).round() as i32;
                if d<=8 {
                    if strips&(1<<i)!=0 { return rgb(if d>5 {0x2a695b} else {0xc8c6bc}); }
                    if d>=7 && y%6<4 || dy>=13 && x%6<4 { return rgb(0xc8c6bc); }
                    return rgb(0x555b56);
                }
            }
            Action::Count if dx<56 && dy<16 => {
                return rgb(if dy>12 || dx>50 {0x2a695b} else {0xc8c6bc});
            }
            _ => {}
        }
        amber(tone,wash.sample(x,y).max(finish))
    }
}

pub(super) fn upload(work:Res<Workspace>,mut canvas: ResMut<SurfaceStainCanvas>, kit: Res<Kit>,
    mut images: ResMut<Assets<Image>>, mut layers: Query<&mut Layer>) {
    if !canvas.dirty { return; }
    let Ok(mut layer) = layers.single_mut() else { return };
    let Some(mut image) = images.get_mut(&kit.image) else { return };
    let Some(data) = image.data.as_deref_mut() else { return };
    for (i,pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        *pixel = canvas.pixel(&work.case.plan.wash,i as i32%WIDTH,i as i32/WIDTH);
    }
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
    ring: Handle<Mesh>,
    rail: Handle<StandardMaterial>,
    shard: Handle<Mesh>,
}

impl Kit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, cube: Handle<Mesh>) -> Self {
        let image = super::displays::blank_image((WIDTH as u32,HEIGHT as u32),images);
        let fabric = materials.add(StandardMaterial { base_color_texture: Some(image.clone()),
            perceptual_roughness: 0.92, ..default() });
        let mut matte = |rgb: u32| materials.add(StandardMaterial {
            base_color: Color::srgb_u8((rgb>>16) as u8,(rgb>>8) as u8,rgb as u8),
            perceptual_roughness: 0.92, ..default()
        });
        Self {
            image, fabric, window: meshes.add(Rectangle::new(WINDOW_HALF.x*2.,WINDOW_HALF.y*2.)),
            blue: matte(BLUE), lip: matte(LIP),
            cube,
            disc: meshes.add(Cylinder::new(0.5,1.).mesh().resolution(10)),
            colors: MARKS.map(|spec| matte(spec.color)),
            ring: meshes.add(Torus::new(0.021,0.025).mesh().major_resolution(16).minor_resolution(4)),
            rail: matte(0xbac7c8), shard: meshes.add(Cylinder::new(0.5,1.).mesh().resolution(3)),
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
    }
}

fn drape(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, plate: Entity) -> Entity {
    let fold = |commands: &mut Commands, parent: Entity, p: Vec3, size: Vec3, mat: &Handle<StandardMaterial>| {
        let mut panel=commands.spawn((ChildOf(parent),bevy::light::NotShadowCaster,Mesh3d(kit.cube.clone()),MeshMaterial3d(mat.clone()),
            Transform::from_translation(p).with_scale(size)));
        if mat==&kit.blue && size.y<=0.010 && size.x>0.02 && size.z>0.02 {
            panel.insert(super::loss::DrapePanel);
        }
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
    // A fixed-size fenestration never inherits the limb's nonuniform scale.
    let (w,h) = (WINDOW_HALF.x,WINDOW_HALF.y);
    for side in [-1.,1.] {
        fold(commands,plate,vec3(side*(w-0.001),0.,0.),vec3(0.004,0.004,h*2.),&kit.lip);
        fold(commands,plate,vec3(0.,0.,side*(h-0.001)),vec3(w*2.-0.006,0.004,0.004),&kit.lip);
        fold(commands,plate,vec3(0.,-0.010,side*(h-0.002)),vec3(w*2.,0.020,0.004),&kit.blue);
    }
    commands.spawn((ChildOf(plate),Mesh3d(kit.window.clone()),MeshMaterial3d(kit.fabric.clone()),
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        bevy::light::NotShadowCaster));
    flap
}

pub(super) fn object_parts(commands:&mut Commands, kit:&Kit, root:Entity,
    finding:Option<(Shape,&Handle<StandardMaterial>)>) {
    let mut piece = |shape, mesh: &Handle<Mesh>, p, size| {
        if finding.is_some_and(|(wanted,_)| wanted!=shape) { return; }
        let material=finding.map_or(&kit.rail,|(_,ink)| ink);
        let mut part=commands.spawn((ChildOf(root),bevy::light::NotShadowCaster,
            Mesh3d(mesh.clone()),MeshMaterial3d(material.clone()),Transform::from_translation(p).with_scale(size)));
        if finding.is_none() { part.insert((ObjectPiece(shape),Visibility::Hidden)); }
    };
    use Shape::*;
    piece(Pin,&kit.cube,Vec3::ZERO,vec3(0.045,0.006,0.005));
    piece(Pin,&kit.disc,vec3(-0.02,0.001,0.),vec3(0.012,0.009,0.012));
    piece(Shard,&kit.shard,Vec3::ZERO,vec3(0.053,0.009,0.031));
    // The ring sits inside the recess even at the largest object scale.
    piece(Ring,&kit.ring,Vec3::ZERO,vec3(0.76,0.96,0.43));
    piece(Ring,&kit.cube,vec3(0.016,0.001,0.),vec3(0.007,0.006,0.009));
    piece(Bolt,&kit.cube,Vec3::ZERO,vec3(0.044,0.009,0.010));
    piece(Bolt,&kit.cube,vec3(-0.017,0.,0.),vec3(0.013,0.014,0.023));
    for x in [0.,0.008,0.016] {
        piece(Bolt,&kit.cube,vec3(x,0.,0.),vec3(0.003,0.012,0.014));
    }
}

pub(super) fn mount(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, initial: &[SurfaceMark]) {
    let owner = sockets.arms[0].pivot;
    let slots = std::array::from_fn(|_| commands.spawn((ChildOf(owner), SurfaceDecalSlot,
        Transform::default(), Visibility::Hidden)).id());
    let plate = commands.spawn((ChildOf(owner), Transform::default(), Visibility::Hidden)).id();
    let flap = drape(commands,kit,sockets,plate);
    for index in 0..2 {
        let rim=commands.spawn((ChildOf(plate), Rim(index), Visibility::Hidden, Transform::default())).id();
        for sign in [-1.,1.] {
            commands.spawn((ChildOf(rim),Mesh3d(kit.cube.clone()),MeshMaterial3d(kit.colors[1].clone()),
                Transform::from_xyz(0.,RIM_DEPTH*0.35,sign*SLOT_HALF.y)
                    .with_rotation(Quat::from_rotation_x(sign*0.4))
                    .with_scale(vec3(2.*SLOT_HALF.x-0.01,RIM_DEPTH,0.004))));
        }
        let root = commands.spawn((ChildOf(plate), Seated(index), Visibility::Hidden,Transform::default())).id();
        object_parts(commands,kit,root,None);
    }
    let mut layer = Layer { slots, marks: std::collections::VecDeque::with_capacity(MAX_MARKS_PER_PATIENT),
        persistent: 0, plan: None, plate, flap };
    for mark in initial.iter().take(MAX_MARKS_PER_PATIENT) { layer.push(*mark); }
    layer.persistent = layer.marks.len();
    commands.entity(owner).insert(layer);
}

pub(super) const FIELD_HEIGHT: f32 = 0.015;

#[derive(Component)]
pub(super) struct Seated(usize);
#[derive(Component)]
pub(super) struct Rim(usize);
#[derive(Component)]
pub(super) struct ObjectPiece(Shape);

#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn sync(time:Res<Time>,mut commands: Commands, mut canvas: ResMut<SurfaceStainCanvas>, kit: Res<Kit>, work: Res<Workspace>,
    patients: Query<(&PatientRoot,&PatientSockets)>, mut layers: Query<&mut Layer>,
    mut objects: Query<(&Seated,&mut Transform,&mut Visibility)>,
    mut rims: Query<(&Rim,&mut Transform,&mut Visibility),Without<Seated>>,
    mut pieces: Query<(&ObjectPiece,&ChildOf,&mut Visibility),(Without<Seated>,Without<Rim>)>) {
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
        let present = (plan.current().kind==Action::Extract || plan.current().kind==Action::Verify && case.site_known())
            && if second { obj.second } else { !plan.fragment };
        vis.set_if_neq(if present { Visibility::Inherited } else { Visibility::Hidden });
        if !present { continue; }
        let moving = second==plan.fragment;
        let pos = if moving { plan.position() } else { obj.fragment() };
        let scale = if second { 0.53 } else { [0.65,0.86,1.08][obj.size] };
        let lift = if moving { plan.grip*0.018 } else { 0. };
        pose.set_if_neq(Transform::from_xyz(pos.x,RIM_DEPTH*0.75+lift,pos.y)
            .with_rotation(Quat::from_rotation_y(if second { -0.5 } else { obj.angle }))
            .with_scale(Vec3::splat(scale)));
    }
    for (index,mut pose,mut vis) in &mut rims {
        let second=index.0==1;
        let visible=second==plan.fragment && (plan.current().kind==Action::Extract || plan.current().kind==Action::Verify && case.site_known());
        vis.set_if_neq(if visible {Visibility::Inherited} else {Visibility::Hidden});
        if !visible {continue;}
        let at=obj.origin(second)+SLOT_OFFSET;
        let scale=if second {0.75} else {[0.75,0.9,1.][obj.size]};
        pose.set_if_neq(Transform::from_xyz(at.x,0.,at.y)
            .with_rotation(Quat::from_rotation_y(if second {-0.5} else {obj.angle}))
            .with_scale(Vec3::splat(scale)));
    }
    let key = (zone,show);
    if layer.plan==Some(key) && !layer.is_changed() { return; }
    for (piece,parent,mut vis) in &mut pieces {
        let second = objects.get(parent.parent()).is_ok_and(|(index,_,_)| index.0==1);
        let shape = if second { Shape::Shard } else { obj.shape };
        vis.set_if_neq(if piece.0==shape { Visibility::Inherited } else { Visibility::Hidden });
    }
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
