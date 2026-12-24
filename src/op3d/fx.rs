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

const WIDTH: i32 = 160;
const HEIGHT: i32 = 80;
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

#[cfg(test)]
mod contact_tests {
    use super::super::{
        cases::{Case, CaseVisibility},
        seam::Edge,
    };
    use super::*;
    #[test]
    fn reverse_stroke_drives_contact_and_curved_pairs_without_a_height_pop() {
        let mut case = (0..1000)
            .map(Case::first)
            .find(|c| c.def.visibility == CaseVisibility::InternalHidden)
            .unwrap();
        case.scan = case.zone();
        case.xray(true);
        case.plan.finish();
        let mut paint = Transfer::default();
        paint.update(&case, true);
        let mut mesh = geometry::ribbon(false);
        for pass in 0..2 {
            for j in 0..=48 {
                let x = 0.038 * (1. - j as f32 / 24.);
                let offset = if pass == 0 { 0. } else { 0.007 + (x * 120.).sin() * 0.004 };
                case.plan.access(Some(vec2(x, offset)), j == 0, true, 0.016);
                case.plan.tick(0.016, None, 0, &mut Vec::new());
                if pass == 0 {
                    assert_eq!(case.plan.loss.trace_end, 0.);
                }
                assert!(!case.prop_present());
            }
            case.plan.access(None, false, false, 0.016);
            paint.update(&case, true);
            assert_eq!(paint.map.iter().all(|v| *v == 0), pass == 0);
        }
        let p = &mut case.plan;
        assert!(p.incision.deviation > 0.2 && p.delay > 0. && p.incision.spreading());
        assert!(p.incision.path.sample(0.5) > 0.006);
        for _ in 0..210 {
            p.tick(0.016, None, 0, &mut Vec::new());
        }
        paint.update(&case, true);
        assert!(paint.fabric.iter().enumerate().any(|(i, a)| *a > 0 && (i as i32 / WIDTH - 40).abs() > 21));
        let p = &mut case.plan;
        let mut width = 0.;
        for j in 0..=15 {
            p.access(Some(vec2(0., 0.005 - j as f32 * 0.001)), j == 0, true, 0.016);
            geometry::fit_ribbon(&mut mesh, &p.closure, &p.incision, p.cutting(), false);
            let vertices = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            let rim = Vec3::from(vertices[16 * 11 + 8]);
            let lower = Vec3::from(vertices[16 * 11 + 2]);
            assert!((rim.y - p.closure.site.height(rim.xz()) - geometry::RIM_Y).abs() < 0.00001);
            assert!(rim.z - lower.z >= width - 0.00001);
            width = rim.z - lower.z;
        }
        assert!(p.accessed);
        for pair in 0..p.closure.site.profile.pairs {
            for side in [true, false] {
                let e = Edge { pair, side };
                assert_eq!(p.closure.hit(p.closure.point(e)), Some(e));
            }
        }
        let fresh = Case::first(case.record.seed);
        assert!(paint.update(&fresh, true) && paint.changed);
        assert!(paint.map.iter().chain(&paint.fabric).all(|v| *v == 0));
    }
}

// The same planar UV coordinates shade skin and binding. Persist the furthest
// extent reached on fabric, even when the surgical towel takes up the surface film.
#[derive(PartialEq, Clone, Copy)]
struct WetFrame {
    seed: u64,
    wet: [u8; 9],
    spread: u8,
    soak: u8,
    contact: bool,
    enabled: bool,
}
struct Transfer {
    last: Option<WetFrame>,
    map: [u8; (WIDTH * HEIGHT) as usize],
    changed: bool,
    fabric: [u8; (WIDTH * HEIGHT) as usize],
}
impl Default for Transfer {
    fn default() -> Self {
        Self {
            last: None,
            changed: true,
            map: [0; (WIDTH * HEIGHT) as usize],
            fabric: [0; (WIDTH * HEIGHT) as usize],
        }
    }
}

fn tint(pixel: &mut [u8], strength: u8, target: [u8; 3]) {
    for (c, b) in pixel.iter_mut().zip(target) {
        *c = ((*c as u16 * (255 - strength as u16) + b as u16 * strength as u16) / 255) as u8;
    }
}
impl Transfer {
    fn update(&mut self, case: &super::cases::Case, enabled: bool) -> bool {
        let p = &case.plan;
        let cut = &p.incision;
        let loss = &p.loss;
        let key = WetFrame {
            seed: case.record.seed,
            contact: loss.trace_end > 0.,
            wet: loss.wick.map(|v| (v * 16.) as u8),
            spread: (cut.spread * 16.) as u8,
            soak: if loss.trace_end > 0. { loss.soak.ceil() as u8 } else { 0 },
            enabled,
        };
        if self.last == Some(key) {
            return false;
        }
        self.changed = self.last.is_none_or(|old| {
            old.seed != key.seed || old.enabled != key.enabled || old.contact && !key.contact
        });
        if self.changed {
            self.fabric.fill(0);
        }
        self.last = Some(key);
        self.map.fill(0);
        let site = p.closure.site;
        for (i, &wet) in key.wet.iter().enumerate() {
            if wet == 0 {
                continue;
            }
            let u = loss.source(i);
            let dir = loss.direction(i);
            let t = wet as f32 / 16.;
            let noise = loss.beads[i];
            let x = (2. * u - 1.) * site.profile.half.x;
            let source = site.frame().transform_point(vec3(x, 0., cut.centre(u))).xz();
            // Front advances down the crown. Each neighbouring stamp overlaps
            // the last so a stain can only reach the binding from the field.
            let fringe = loss.channel(i);
            let reach = t.sqrt() * (0.005 + fringe * (0.04 + cut.deviation * 0.008));
            for k in 0..=(reach * 1000.) as usize {
                let d = k as f32 * 0.001;
                let wave = (noise * 190. + d * 242.).sin();
                let pt = source + vec2(d * (noise - 0.78) * 1.13 + wave * d * 0.043, d * dir);
                let centre = pt / 0.0015 + vec2(80., 40.);
                let edge = (pt.y.abs() - 0.028).clamp(0., 0.008) * 200.;
                let radius = (1.5 + t * 1.1 + wave * 0.34) * (1. - 0.51 * d / reach)
                    + edge
                    + 0.9 * (-(d / reach - 0.87).powi(2) * 72.).exp();
                let x = centre.x.round() as i32;
                let y = centre.y.round() as i32;
                for row in (y - 5).max(0)..=(y + 5).min(HEIGHT - 1) {
                    for col in (x - 5).max(0)..=(x + 5).min(WIDTH - 1) {
                        let j = (row * WIDTH + col) as usize;
                        let r2 = centre.distance_squared(vec2(col as f32, row as f32));
                        let a = ((1. - r2 / (radius * radius)) * 238. * noise.sqrt()).max(0.) as u8;
                        self.map[j] = self.map[j].max(a);
                        if a > self.fabric[j] && (row - HEIGHT / 2).abs() >= 18 {
                            self.fabric[j] = a;
                            self.changed = true;
                        }
                    }
                }
            }
        }
        true
    }
    fn textile(&self, data: &mut [u8], cotton: bool) {
        let key = self.last.unwrap();
        for (i, texel) in data.chunks_exact_mut(4).take((WIDTH * HEIGHT) as usize).enumerate() {
            let (x, y) = (i % WIDTH as usize, i / WIDTH as usize);
            let grain = 245 + ((x % 2 + y % 2) * 3 + (i * 109 % 5)) as u8;
            texel.copy_from_slice(&[grain, grain, grain, 255]);
            if !key.enabled {
                continue;
            }
            if cotton {
                let centre = 0.46 + 0.12 * ((y as f32) * 0.2).sin();
                let uv = vec2(x as f32 / WIDTH as f32 - centre, y as f32 / HEIGHT as f32 - 0.53);
                let distance = (uv * vec2(2.4, 0.6)).length();
                let a = (((key.soak as f32 * 0.01).sqrt() * 0.72 - distance) * 425.).clamp(0., 187.) as u8;
                tint(texel, a, [134, 58, 51]);
            } else {
                tint(texel, self.fabric[i], [255, 17, 13]);
            }
        }
        geometry::mips(data, WIDTH as usize, HEIGHT as usize);
    }
}

#[derive(Resource,Default)]
pub(super) struct SurfaceStainCanvas {
    key: Option<Field>,
    dirty: bool,
    transfer:Transfer,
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

pub(super) fn upload(
    work: Res<Workspace>,
    mut canvas: ResMut<SurfaceStainCanvas>,
    kit: Res<Kit>,
    level: Res<GoreLevel>,
    mut images: ResMut<Assets<Image>>,
    mut layers: Query<&mut Layer>,
) {
    let Ok(mut layer) = layers.single_mut() else {
        return;
    };
    let enabled = *level == GoreLevel::Mild;
    let previous = canvas.transfer.last;
    if canvas.transfer.update(&work.case, enabled) {
        for (id, h) in kit.textiles.iter().enumerate() {
            if id == 0 && !canvas.transfer.changed {
                continue;
            }
            if id == 1
                && previous
                    .zip(canvas.transfer.last)
                    .is_some_and(|(a, b)| a.soak == b.soak && a.enabled == b.enabled)
            {
                continue;
            }
            if let Some(mut image) = images.get_mut(h)
                && let Some(data) = image.data.as_deref_mut()
            {
                canvas.transfer.textile(data, id == 1);
            }
        }
        canvas.dirty = true;
    }
    if !canvas.dirty {
        return;
    }
    let Some(mut image) = images.get_mut(&kit.image) else { return };
    let Some(data) = image.data.as_deref_mut() else { return };
    for (i, pixel) in data.as_chunks_mut::<4>().0.iter_mut().take((WIDTH * HEIGHT) as usize).enumerate() {
        *pixel = canvas.pixel(&work.case.plan.wash, i as i32 % WIDTH, i as i32 / WIDTH);
        if enabled && work.case.plan.loss.trace_end > 0. && !work.case.plan.dressing && !work.case.done() {
            tint(pixel, canvas.transfer.map[i], [111, 43, 37]);
        }
    }
    geometry::mips(data, WIDTH as usize, HEIGHT as usize);
    canvas.dirty = false;
    layer.set_changed();
}

#[derive(Resource)]
pub(super) struct Kit {
    image: Handle<Image>,
    textiles:[Handle<Image>;2],
    binding:Handle<StandardMaterial>,
    window: Handle<Mesh>,
    fabric: Handle<StandardMaterial>,
    blue: Handle<StandardMaterial>,
    forms:super::mannequin::Forms,
    cube: Handle<Mesh>,
    disc: Handle<Mesh>,
    colors: [Handle<StandardMaterial>; MARKS.len()],
    props:[Handle<Mesh>;4],
    border:Handle<Mesh>,
    towel:Handle<Mesh>,
    cotton:Handle<StandardMaterial>,
    recess:Handle<Mesh>,
    ribbon:Handle<Mesh>,ink:Handle<Mesh>,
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
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, patient:&super::patient::Kit) -> Self {
        let image = super::displays::blank_image((WIDTH as u32,HEIGHT as u32),images);
        geometry::filtered(&mut images.get_mut(&image).unwrap());
        let weave=geometry::weave(images);
        let textiles=std::array::from_fn(|_|{
            let h=super::displays::blank_image((WIDTH as u32,HEIGHT as u32),images);
            geometry::filtered(&mut images.get_mut(&h).unwrap());
            h
        });
        let binding=materials.add(StandardMaterial {base_color:Color::srgb_u8(48,85,101),
            base_color_texture:Some(textiles[0].clone()),perceptual_roughness:0.91,..default()});
        let fabric=materials.add(StandardMaterial {base_color_texture:Some(image.clone()),
            perceptual_roughness:0.76,..default()});
        let cotton=materials.add(StandardMaterial {base_color:super::lighting::CLOTH,
            base_color_texture:Some(textiles[1].clone()),perceptual_roughness:0.94,..default()});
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
            image,textiles,binding,fabric,window:meshes.add(geometry::skin()),
            blue,forms:patient.forms.clone(),cube:patient.cube.clone(),rail,cotton,stain,trace:meshes.add(geometry::trace()),
            border:meshes.add(geometry::drape()),towel:meshes.add(geometry::towel()),
            marker:meshes.add(geometry::marker()),
            strand:meshes.add(Cylinder::new(0.5,1.).mesh().resolution(10)),
            rounded:meshes.add(geometry::rounded()),blade:meshes.add(geometry::blade()),
            props:[Shape::Pin,Shape::Shard,Shape::Ring,Shape::Bolt].map(|s|meshes.add(geometry::prop(s))),
            recess:meshes.add(geometry::recess()),
            ribbon:meshes.add(geometry::ribbon(false)),ink:meshes.add(geometry::ribbon(true)),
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

fn drape(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, plate: Entity) {
    // The fitted cover and its binding share the rigid sockets. The opaque
    // work surface replaces the crown at the active socket only.
    let mut wrap = |parent: Entity, mesh: &Handle<Mesh>, p: Vec3, scale: Vec3| {
        commands.spawn((
            ChildOf(parent),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(kit.blue.clone()),
            Transform::from_translation(p).with_scale(scale),
        ));
    };
    let t = sockets.torso;
    wrap(t.pivot, &kit.forms.shirt, Vec3::Y * 0.004, t.half + vec3(0.002, 0.006, 0.012));
    let leg = sockets.legs[0];
    let h = leg.half;
    wrap(
        leg.pivot,
        &kit.forms.cover,
        vec3(0.032, 0.008, h.z + 0.007),
        vec3(h.x + 0.046, h.y + 0.006, h.z * 2. + 0.027),
    );
    for arm in sockets.arms {
        let v = arm.half;
        wrap(
            arm.pivot,
            &kit.forms.sleeve,
            vec3(-v.x * 0.15, 0.004, 0.),
            vec3(v.x * 0.895, v.y + 0.008, v.z + 0.013),
        );
    }
    for (mesh, mat, pose) in [
        (&kit.window, &kit.fabric, Transform::default()),
        (&kit.border, &kit.binding, Transform::default()),
        (&kit.towel, &kit.cotton, Transform::from_xyz(0., -0.0036, -0.047)),
    ] {
        commands.spawn((
            ChildOf(plate),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            pose,
            bevy::light::NotShadowCaster,
        ));
    }
}

fn object_parts(commands:&mut Commands, kit:&Kit, root:Entity,wanted:Shape) {
    commands.spawn((ChildOf(root),bevy::light::NotShadowCaster,
        Mesh3d(kit.props[wanted as usize].clone()),MeshMaterial3d(kit.rail.clone()),Transform::default()));
}

#[derive(Component)]
pub(super) struct SeamRoot;

#[derive(Component,Clone,Copy)]
pub(super) enum Part {
    Bed,Guide,Ink,Blade,Pen,Retractor(bool),Bead(usize),Eye(Edge), Thread(usize,usize), Preview, Needle, Handle,
}
const LINKS:usize=6;
pub(super) const THREAD_Y:f32=geometry::RIM_Y+0.00029;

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
            Part::Bed=>&kit.ribbon,Part::Pen=>&kit.marker,Part::Retractor(_)=>&kit.strand,
            Part::Handle|Part::Thread(..)|Part::Preview|Part::Needle=>&kit.strand,
            Part::Guide=>&kit.cube,Part::Ink=>&kit.ink,
        };
        commands.spawn((ChildOf(root),part,super::patient::Motion,Visibility::Hidden,Transform::default(),
            Mesh3d(mesh.clone()),MeshMaterial3d(mat.clone()),bevy::light::NotShadowCaster));
    };
    add(Part::Bed,&kit.bevel);
    add(Part::Guide,&kit.slate);
    add(Part::Ink,&kit.nylon);
    add(Part::Blade,&kit.rail);
    add(Part::Pen,&kit.slate);
    for side in [true,false]{add(Part::Retractor(side),&kit.rail);}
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

type RibbonKey = (u64, bool, super::seam::Stroke, super::seam::Stroke, f32, f32);
pub(super) fn seam_view(
    work: Res<Workspace>,
    kit: Res<Kit>,
    level: Res<GoreLevel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<RibbonKey>>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let case = &work.case;
    let c = &case.plan.closure;
    let open = case.slot_open();
    let closing = case.plan.suturing();
    let cutting = case.plan.cutting();
    let cut = &case.plan.incision;
    let loss = &case.plan.loss;
    let key = (case.record.seed, cutting, cut.path, cut.ink, cut.spread, c.width());
    if (open || cutting) && *last != Some(key) {
        let bed_changed = last.is_none_or(|old| {
            old.0 != key.0 || old.1 != key.1 || old.2 != key.2 || old.4 != key.4 || old.5 != key.5
        });
        *last = Some(key);
        if bed_changed && let Some(mut mesh) = meshes.get_mut(&kit.ribbon) {
            geometry::fit_ribbon(&mut mesh, c, cut, cutting, false);
        }
        if cutting
            && !cut.spreading()
            && let Some(mut mesh) = meshes.get_mut(&kit.ink)
        {
            geometry::fit_ribbon(&mut mesh, c, cut, true, true);
        }
    }
    let h = c.site.profile.half.x;
    let at = |p: Vec2| vec3(p.x, c.site.height(p) + THREAD_Y, p.y);
    for (&part, mut pose, mut vis, mut material) in &mut parts {
        let next = if !open && !cutting {
            None
        } else {
            match part {
                Part::Bed if open || cut.progress > 0. => Some(Transform::IDENTITY),
                Part::Guide if cutting && cut.drawing() => {
                    Some(Transform::from_xyz(0., 0.00013, 0.).with_scale(vec3(2. * h, 0.00010, 0.00042)))
                }
                Part::Ink if cutting && cut.mark > 0. && !cut.spreading() => Some(Transform::IDENTITY),
                Part::Pen if cutting && cut.drawing() => cut.tip.map(|p| {
                    Transform::from_translation(at(p) - Vec3::Y * 0.00043).with_rotation(
                        Quat::from_rotation_arc(Vec3::X, vec3(0.032, 0.053, 0.025).normalize()),
                    )
                }),
                Part::Blade if cutting && !cut.drawing() && !cut.spreading() => cut.tip.map(|p| {
                    Transform::from_translation(
                        at(p) + Vec3::Y * if cut.dragging { -0.00052 } else { 0.003 },
                    )
                    .with_rotation(
                        Quat::from_rotation_y(-0.4)
                            * Quat::from_rotation_z(0.34)
                            * Quat::from_rotation_x(1.05),
                    )
                }),
                Part::Retractor(side) if cutting && cut.spreading() => {
                    let s = if side { 1. } else { -1. };
                    let rim =
                        vec2(0., cut.centre(0.5) + s * 0.00091_f32.lerp(c.site.profile.half.y, cut.spread));
                    Some(link(at(rim), at(rim) + vec3(0.013, 0.021, s * 0.061), 0.0026))
                }
                Part::Bead(i) if *level == GoreLevel::Mild && loss.trace_end > 0. && !closing => {
                    let r = loss.beads[i];
                    let u = loss.source(i);
                    let size = loss.wick[i];
                    if size <= 0. {
                        None
                    } else {
                        let x = (2. * u - 1.) * h;
                        let width = if cutting {
                            0.00091_f32.lerp(c.site.profile.half.y, cut.spread)
                        } else {
                            c.width()
                        };
                        let mid = if cutting { cut.centre(u) } else { c.mid(x) };
                        let z = mid + super::seam::rim_factor(x / h) * width * loss.direction(i);
                        let scale = size.sqrt() * r;
                        Some(
                            Transform::from_translation(at(vec2(x, z)) - Vec3::Y * 0.00036)
                                .with_scale(vec3(scale * 0.0040, 0.00042, scale * 0.0017)),
                        )
                    }
                }
                Part::Eye(e) if closing && c.armed && !c.done(e.pair) => {
                    let active = c.selected.is_some_and(|s| s.pair == e.pair) || c.hover == Some(e);
                    let mat = if active { &kit.rail } else { &kit.nylon };
                    if material.0 != *mat {
                        material.0 = mat.clone();
                    }
                    Some(
                        Transform::from_translation(at(c.point(e)))
                            .with_scale(vec3(0.0035, 0.00087, 0.0035)),
                    )
                }
                Part::Thread(pair, i) if c.done(pair) => {
                    let p = c.point(Edge { pair, side: true });
                    let mid = c.mid(p.x);
                    let arc = |k: usize| {
                        let t = 2. * k as f32 / LINKS as f32 - 1.;
                        let bow = 1. - t * t;
                        at(vec2(p.x - bow * 0.0018, mid + (p.y - mid) * t))
                            + Vec3::Y * bow * (0.0018 + c.width() * 0.14)
                    };
                    Some(link(arc(i), arc(i + 1), 0.00165))
                }
                Part::Preview if closing => {
                    c.selected.zip(c.tip).map(|(e, p)| link(at(c.point(e)), at(p) + Vec3::Y * 0.003, 0.001))
                }
                Part::Needle if closing => {
                    c.tip.map(|p| link(at(p), at(p) + vec3(0.010, 0.009, 0.005), 0.0014))
                }
                Part::Handle if closing => c.tip.map(|p| {
                    link(at(p) + vec3(0.010, 0.009, 0.005), at(p) + vec3(0.060, 0.047, 0.030), 0.004)
                }),
                _ => None,
            }
        };
        vis.set_if_neq(if next.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(t) = next {
            pose.set_if_neq(t);
        }
    }
}

pub(super) fn mount(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, initial: &[SurfaceMark],case:&super::cases::Case) {
    let owner = sockets.arms[0].pivot;
    let slots = std::array::from_fn(|_| commands.spawn((ChildOf(owner), SurfaceDecalSlot,
        Transform::default(), Visibility::Hidden)).id());
    let plate = commands.spawn((ChildOf(owner), Transform::default(), Visibility::Hidden)).id();
    drape(commands,kit,sockets,plate);
    mount_seam(commands,kit,plate,case.plan.closure.site);
    if case.def.has_object() {
        let obj=case.plan.object;
        for index in 0..=usize::from(obj.second) {
            let root = commands.spawn((ChildOf(plate), Seated(index), Visibility::Hidden,Transform::default())).id();
            object_parts(commands,kit,root,if index==0 {obj.shape} else {Shape::Shard});
        }
    }
    let mut layer = Layer { slots, marks: std::collections::VecDeque::with_capacity(MAX_MARKS_PER_PATIENT),
        persistent: 0, plan: None, plate };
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
