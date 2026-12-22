//! Rigid surface attachments. Positions are local metres on a socket pivot.
use bevy::prelude::*;
use super::{Room3d, Workspace, exam::Kind, patient::{PatientRoot, PatientSockets, TreatmentZone}, tools::ToolId};

const MAX_MARKS_PER_PATIENT: usize = 12;

#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum GoreLevel { Off, #[default] Mild }

impl GoreLevel {
    pub fn toggle(&mut self) {
        *self = if *self == Self::Off { Self::Mild } else { Self::Off };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stain_layers_reset_wipe_and_respect_off() {
        let mut canvas = SurfaceStainCanvas::default();
        let p = ivec2(80,40);
        let edge = ivec2(80,12);
        let tone = 0xae8265;
        canvas.reset(tone,TreatmentZone::Torso,GoreLevel::Mild);
        canvas.paint_incision(p,96,4);
        let cut = canvas.pixel(80,40);
        assert_ne!(cut,rgb(tone));
        assert_ne!(cut,canvas.pixel(80,45));
        canvas.paint_blood_splatter(p,ivec2(0,-1),17);
        canvas.paint_drape_stain(edge,ivec2(14,8));
        assert_ne!(canvas.pixel(80,12),canvas.base[(12*WIDTH+80) as usize]);
        assert!(canvas.fluid.iter().filter(|p| p[3]>0).count()>150);
        canvas.wipe_stain_area(p,128);
        assert!(canvas.fluid.iter().all(|p| p[3]==0));
        assert_eq!(canvas.pixel(80,40),cut);
        canvas.clear_patient_stains();
        assert_eq!(canvas.pixel(80,40),rgb(tone));
        canvas.paint_puncture_wound(p,13);
        assert!(canvas.fluid.iter().any(|p| p[3]!=0));
        canvas.reset(tone,TreatmentZone::Forearm,GoreLevel::Off);
        canvas.paint_incision(p,100,4);
        canvas.paint_blood_splatter(p,ivec2(1,0),17);
        canvas.paint_drape_stain(edge,ivec2(14,8));
        canvas.paint_puncture_wound(p,13);
        assert!(canvas.wound.iter().chain(&canvas.fluid).all(|p| p[3]==0));
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum SurfaceMarkKind {
    SplintBand, SurfaceScuff,
}
use SurfaceMarkKind::*;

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

// The site rectangle is 240 by 120 mm. All painting uses its local pixel coordinates.
// Keep the cut separate from fluid so wiping never erases a closure or the cloth.
const WIDTH: i32 = 160;
const HEIGHT: i32 = 80;
const BLUE: u32 = 0x244e66;
const LIP: u32 = 0x356782;
const BLOOD: u32 = 0x903e37;
const SOAK: u32 = 0x82383c;

type Pixel = [u8;4];

fn rgb(tint: u32) -> Pixel { [(tint>>16) as u8,(tint>>8) as u8,tint as u8,255] }

fn blend(mut base: Pixel, ink: Pixel, alpha: u8) -> Pixel {
    let a = alpha as u32;
    for i in 0..3 {
        base[i] = ((base[i] as u32*(255-a)+ink[i] as u32*a)/255) as u8;
    }
    base
}

#[derive(Resource)]
pub(super) struct SurfaceStainCanvas {
    base: Vec<Pixel>,
    wound: Vec<Pixel>,
    fluid: Vec<Pixel>,
    key: Option<(u64,Kind,TreatmentZone,u8,GoreLevel,bool)>,
    level: GoreLevel,
    half: i32,
    closed: i32,
    dirty: bool,
    replaced: bool,
}

impl Default for SurfaceStainCanvas {
    fn default() -> Self {
        let blank = || vec![[0;4];(WIDTH*HEIGHT) as usize];
        Self { base: blank(), wound: blank(), fluid: blank(), key: None, level: GoreLevel::Off,
            half: 18, closed: 0, dirty: true, replaced: true }
    }
}

impl SurfaceStainCanvas {
    fn skin(&self, x: i32, y: i32) -> bool {
        (16..144).contains(&x) && (40-self.half..40+self.half).contains(&y)
    }

    pub fn clear_patient_stains(&mut self) {
        self.wound.fill([0;4]);
        self.fluid.fill([0;4]);
        self.closed = 0;
        self.dirty = true;
    }

    fn reset(&mut self, tone: u32, zone: TreatmentZone, level: GoreLevel) {
        self.clear_patient_stains();
        self.level = level;
        self.replaced = true;
        self.half = if zone==TreatmentZone::Torso { 25 } else { 18 };
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let edge = (16-x).max(x-143).max(40-self.half-y).max(y-(39+self.half));
                let tint = match edge {
                    ..=0 => tone, 1..=2 => 0x1d4054, 3..=5 => LIP, 7 => 0x1e4359, _ => BLUE,
                };
                self.base[(y*WIDTH+x) as usize] = rgb(tint);
            }
        }
    }

    pub fn paint_incision(&mut self, center: IVec2, length: i32, depth: i32) {
        if self.level==GoreLevel::Off { return; }
        let half = (length/2).clamp(1,WIDTH/2);
        for dx in -half..=half {
            let x = center.x+dx;
            let curvature = (dx as f32*0.095).sin().round() as i32;
            let mid = center.y + curvature;
            let radius = 1 + depth.clamp(1,5)*(half*half-dx*dx)/(half*half);
            for dy in -radius-2..=radius+2 {
                let y = mid+dy;
                if !self.skin(x,y) { continue; }
                let i = (y*WIDTH+x) as usize;
                self.wound[i] = match radius-dy.abs() {
                    -2 => blend(self.base[i],rgb(0xb4675d),80),
                    -1 => blend(self.base[i],rgb(0xffc6ae),166),
                    0 => rgb(if dy<0 { 0xb6655d } else { 0xd88777 }),
                    1 => rgb(0x9b514b),
                    _ => rgb(0x713431),
                };
            }
        }
        self.dirty = true;
    }

    // One seed per impact. Flattened ellipses give splashes a direction.
    fn dab(&mut self, p: IVec2, radius: IVec2, cloth: bool, density: u8) {
        if self.level==GoreLevel::Off { return; }
        let r = radius.clamp(IVec2::ONE,ivec2(WIDTH,HEIGHT));
        for y in (p.y-r.y).max(0)..=(p.y+r.y).min(HEIGHT-1) {
            for x in (p.x-r.x).max(0)..=(p.x+r.x).min(WIDTH-1) {
                if self.skin(x,y)==cloth { continue; }
                let d = ((x-p.x) as f32/r.x as f32).powi(2) + ((y-p.y) as f32/r.y as f32).powi(2);
                let grain = ((x*13+y*31+x*y*3)%17) as f32*0.016;
                if d+grain>1.1 { continue; }
                let alpha = (density as f32*(1.-d*0.42-grain)) as u8;
                let pixel = &mut self.fluid[(y*WIDTH+x) as usize];
                if alpha > pixel[3] {
                    *pixel = rgb(if cloth { SOAK } else { BLOOD });
                    pixel[3] = alpha;
                }
            }
        }
        self.dirty = true;
    }

    pub fn paint_drape_stain(&mut self, p: IVec2, radius: IVec2) {
        self.dab(p,radius,true,235);
    }

    pub fn paint_blood_splatter(&mut self, origin: IVec2, direction: IVec2, seed: u64) {
        let mut dice = super::patient::Dice(seed);
        for i in 0..34 {
            let distance = 4+(dice.next()%37) as i32;
            let spread = ((dice.next()%39) as i32-19)*distance/30;
            let p = origin+direction*distance+ivec2(-direction.y,direction.x)*spread;
            let r = 1+(dice.next()%3) as i32;
            self.dab(p,ivec2(r,r),false,224);
            self.paint_drape_stain(p,ivec2(r+1,r));
            if i%7==0 { self.paint_drape_stain(p,ivec2(6,3)); }
        }
    }

    #[allow(dead_code)]
    pub fn paint_puncture_wound(&mut self, p: IVec2, seed: u64) {
        self.paint_incision(p,8,2);
        self.dab(p,ivec2(7,4),false,145);
        self.paint_blood_splatter(p,ivec2(0,-1),seed);
    }

    #[allow(dead_code)]
    pub fn wipe_stain_area(&mut self, center: IVec2, radius: i32) {
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                if (ivec2(x,y)-center).length_squared() <= radius*radius {
                    self.fluid[(y*WIDTH+x) as usize] = [0;4];
                }
            }
        }
        self.dirty = true;
    }

    fn prepare(&mut self, case: &super::cases::Case, tone: u32, level: GoreLevel) {
        let r = &case.record;
        let key = (r.seed,case.action(),case.zone(),r.steps_done,level,case.placebo());
        let seam = case.action()==Kind::Seam && !case.placebo();
        if self.key!=Some(key) {
            self.key = Some(key);
            self.reset(tone,case.zone(),level);
            // Print the guide on the pad so it survives minification in the full view.
            if seam && !case.done() {
                for stroke in 0..11 {
                    for y in 25..29 {
                        let i = (y*WIDTH+28+stroke*10) as usize;
                        self.base[i..i+5].fill(rgb(0xe8e6dc));
                    }
                }
            }
            if seam && level==GoreLevel::Mild {
                let mut dice = super::patient::Dice(r.seed ^ 0x1c98_65d2);
                self.paint_incision(ivec2(80,40),110,2+r.chart.severity/2);
                let side = if dice.next()%2==0 { 1 } else { -1 };
                let x = 56+(dice.next()%51) as i32;
                self.dab(ivec2(x,40+side*6),ivec2(18,6),false,168);
                self.dab(ivec2(x-14,40+side*8),ivec2(13,3),false,188);
                for i in 0..6 {
                    self.dab(ivec2(x+i*5,40+side*(8+i)),ivec2(8-i,2),false,172);
                }
                self.paint_blood_splatter(ivec2(x,40),ivec2(0,side),r.seed);
                self.paint_blood_splatter(ivec2(118,40),ivec2(1,0),r.seed.rotate_left(21));
                let edge = 40+side*self.half;
                self.paint_drape_stain(ivec2(x,edge),ivec2(15,9));
                self.paint_drape_stain(ivec2(x+9,edge+side*5),ivec2(11,5));
            }
        }
        let closed = if !seam { 0 } else if case.done() { 12 } else { (case.progress*12.) as i32 };
        if closed!=self.closed { self.closed = closed; self.dirty = true; }
    }

    fn pixel(&self, x:i32,y:i32) -> Pixel {
        let i = (y*WIDTH+x) as usize;
        let mut p = self.base[i];
        let wet = self.level == GoreLevel::Mild;
        if wet && self.wound[i][3]!=0 { p = self.wound[i]; }
        if wet { p = blend(p,self.fluid[i],self.fluid[i][3]); }
        if (24..24+self.closed*10).contains(&x) && (y-40).abs()<11 {
            if (x-24)%10<6 { return rgb(0xe4ddc4); }
            if self.wound[i][3]!=0 { return blend(self.base[i],rgb(0xb4675d),64); }
        }
        p
    }
}

pub(super) fn upload(mut canvas: ResMut<SurfaceStainCanvas>, kit: Res<Kit>, time: Res<Time>,
    mut last: Local<Option<u32>>, mut images: ResMut<Assets<Image>>, mut layers: Query<&mut Layer>) {
    if !canvas.dirty { return; }
    let tick = (time.elapsed_secs()*10.) as u32;
    // Switching patients or selecting OFF must never show the previous layer.
    if !canvas.replaced && *last==Some(tick) { return; }
    let Ok(mut layer) = layers.single_mut() else { return };
    let Some(mut image) = images.get_mut(&kit.image) else { return };
    let Some(data) = image.data.as_mut() else { return };
    for (i,pixel) in data.chunks_exact_mut(4).enumerate() {
        pixel.copy_from_slice(&canvas.pixel(i as i32%WIDTH,i as i32/WIDTH));
    }
    canvas.dirty = false;
    canvas.replaced = false;
    *last = Some(tick);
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
    liner: Handle<StandardMaterial>,
}

impl Kit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Self {
        let image = super::displays::blank_image((WIDTH as u32,HEIGHT as u32),images);
        let fabric = materials.add(StandardMaterial { base_color_texture: Some(image.clone()),
            perceptual_roughness: 0.96, ..default() });
        let mut matte = |rgb: u32| materials.add(StandardMaterial {
            base_color: Color::srgb_u8((rgb>>16) as u8,(rgb>>8) as u8,rgb as u8),
            perceptual_roughness: 0.96, ..default()
        });
        Self {
            image, fabric, window: meshes.add(Rectangle::new(0.240,0.120)),
            blue: matte(BLUE), lip: matte(LIP),
            cube: meshes.add(Cuboid::default()),
            disc: meshes.add(Cylinder::new(0.5,1.).mesh().resolution(10)),
            colors: MARKS.map(|spec| matte(spec.color)),
            ring: meshes.add(Torus::new(0.021,0.025).mesh().major_resolution(16).minor_resolution(4)),
            rail: matte(0xc5c5b8), liner: matte(0x6a8984),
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
    plan: Option<(Kind,TreatmentZone,u8,GoreLevel,bool)>,
    plate: Entity,
    flap: Entity,
    fittings: [Entity; 4],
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
    let mut fold = |parent, p, size, mat: &Handle<StandardMaterial>| {
        commands.spawn((ChildOf(parent),Mesh3d(kit.cube.clone()),MeshMaterial3d(mat.clone()),
            Transform::from_translation(p).with_scale(size))).id()
    };
    let t = sockets.torso;
    let h = t.half;
    let y = h.y+0.009;
    let cx = sockets.get(TreatmentZone::Torso).local_offset.x;
    // Four panels around a chest opening. The centre flap closes for arm procedures.
    let x0 = cx-0.108;
    let x1 = cx+0.108;
    for (a,b) in [(-h.x+0.026,x0),(x1,h.x)] {
        fold(t.pivot,vec3((a+b)*0.5,y,0.),vec3(b-a,0.008,h.z*2.),&kit.blue);
    }
    for side in [-1.,1.] {
        fold(t.pivot,vec3(cx,y,side*(h.z+0.049)*0.5),vec3(0.216,0.008,h.z-0.049),&kit.blue);
        fold(t.pivot,vec3(0.014,y+0.005,side*(h.z-0.010)),vec3(h.x*2.-0.03,0.004,0.016),&kit.lip);
        fold(t.pivot,vec3(0.014,y-0.026,side*h.z),vec3(h.x*2.-0.028,0.058,0.005),&kit.blue);
    }
    let flap = fold(t.pivot,vec3(cx,y,0.),vec3(0.216,0.008,0.098),&kit.blue);
    let thigh_y = sockets.legs.iter().map(|f| f.half.y*2.).fold(0.,f32::max);
    let drop = (2.*h.y-thigh_y).max(0.004);
    fold(t.pivot,vec3(h.x,y-drop*0.5,0.),vec3(0.006,drop,h.z*2.),&kit.blue);
    for f in sockets.legs {
        let v = f.half;
        let width = v.z*2.+0.016;
        fold(f.pivot,vec3(-0.032,v.y+0.008,0.),vec3(v.x*2.-0.064,0.008,width),&kit.blue);
        fold(f.pivot,vec3(v.x-0.082,v.y+0.014,0.),vec3(0.024,0.004,width),&kit.lip);
        for side in [-1.,1.] {
            fold(f.pivot,vec3(-0.032,v.y-0.022,side*width*0.5),
                vec3(v.x*2.-0.064,0.062,0.005),&kit.blue);
        }
    }
    // A fixed-size fenestration never inherits the limb's nonuniform scale.
    for side in [-1.,1.] {
        fold(plate,vec3(side*0.119,0.,0.),vec3(0.004,0.004,0.120),&kit.lip);
        fold(plate,vec3(0.,0.,side*0.059),vec3(0.234,0.004,0.004),&kit.lip);
        fold(plate,vec3(0.,-0.010,side*0.058),vec3(0.24,0.020,0.004),&kit.blue);
    }
    commands.spawn((ChildOf(plate),Mesh3d(kit.window.clone()),MeshMaterial3d(kit.fabric.clone()),
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        bevy::light::NotShadowCaster));
    flap
}

pub(super) fn mount(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, initial: &[SurfaceMark]) {
    let owner = sockets.arms[0].pivot;
    let slots = std::array::from_fn(|_| commands.spawn((ChildOf(owner), SurfaceDecalSlot,
        Transform::default(), Visibility::Hidden)).id());
    let plate = commands.spawn((ChildOf(owner), Transform::default(), Visibility::Hidden)).id();
    let flap = drape(commands,kit,sockets,plate);
    let fittings = std::array::from_fn(|_| commands.spawn((ChildOf(plate), Transform::default(), Visibility::Hidden)).id());
    let mut piece = |parent, p, size, material: &Handle<StandardMaterial>, round| {
        let mesh = if round { &kit.disc } else { &kit.cube };
        commands.spawn((ChildOf(parent), Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()),
            Transform::from_translation(p).with_scale(size)));
    };
    // Each fitting meets the socket face at y=0. The moving ink lies just
    // above it and the empty area between the fittings stays transparent.
    let [align,_,scan,thermal] = fittings;
    for side in [-1.,1.] {
        piece(align,vec3(side*0.047,0.0015,0.),vec3(0.024,0.003,0.048),&kit.liner,false);
        piece(align,vec3(side*0.047,0.004,0.),vec3(0.012,0.004,0.012),&kit.rail,true);
    }
    piece(thermal,vec3(0.,0.001,0.),vec3(0.060,0.002,0.060),&kit.rail,true);
    piece(thermal,vec3(0.,0.0025,0.),vec3(0.052,0.001,0.052),&kit.liner,true);
    commands.spawn((ChildOf(scan),Mesh3d(kit.ring.clone()),MeshMaterial3d(kit.rail.clone()),
        Transform::from_xyz(0.,0.002,0.)));
    let mut layer = Layer { slots, marks: std::collections::VecDeque::with_capacity(MAX_MARKS_PER_PATIENT),
        persistent: 0, plan: None, plate, flap, fittings };
    for mark in initial.iter().take(MAX_MARKS_PER_PATIENT) { layer.push(*mark); }
    layer.persistent = layer.marks.len();
    commands.entity(owner).insert(layer);
}

pub(super) fn field_height(zone: TreatmentZone) -> f32 {
    if zone==TreatmentZone::Torso { 0.014 } else { 0.006 }
}

pub(super) fn sync(mut commands: Commands, level: Res<GoreLevel>, mut canvas: ResMut<SurfaceStainCanvas>, kit: Res<Kit>, work: Res<Workspace>,
    patients: Query<(&PatientRoot,&PatientSockets)>, mut layers: Query<&mut Layer>) {
    let Some((_,sockets)) = patients.iter().find(|(root,_)| root.0==Room3d::Op) else { return };
    let Ok(mut layer) = layers.single_mut() else { return };
    let case = &work.case;
    let zone = case.zone();
    let action = case.action();
    canvas.prepare(case,sockets.skin,*level);
    let key = (action,zone,case.record.steps_done,*level,case.placebo());
    if layer.plan != Some(key) {
        let persistent = layer.persistent;
        layer.marks.truncate(persistent);
        for (i,(tool,_)) in case.record.tools_used.iter().enumerate() {
            let treated = case.treated_zone(i);
            if treated == zone && (!case.done() || action == Kind::Seam) { continue; }
            let kind = match tool {
                ToolId::Strip | ToolId::Glue => continue, // closure is painted on the field
                ToolId::Clamp | ToolId::Pliers => SplintBand, _ => SurfaceScuff,
            };
            layer.push(SurfaceMark { kind, zone: treated, offset: vec3(0.,0.005,0.) });
        }
        let site = sockets.get(zone);
        let show = !case.placebo() && (!case.done() || action==Kind::Seam);
        let lift = field_height(zone);
        commands.entity(layer.flap).insert(if show && zone==TreatmentZone::Torso {
            Visibility::Hidden
        } else { Visibility::Inherited });
        commands.entity(layer.plate).insert((ChildOf(site.pivot),
            Transform::from_translation(site.local_offset + Vec3::Y*lift).with_rotation(Quat::from_rotation_y(site.yaw)),
            if show { Visibility::Inherited } else { Visibility::Hidden }));
        for (i, &fitting) in layer.fittings.iter().enumerate() {
            commands.entity(fitting).insert(if i==action as usize { Visibility::Inherited } else { Visibility::Hidden });
        }
        layer.plan = Some(key);
    } else if !layer.is_changed() { return; }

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
