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
// Keep physical wash coordinates independent of the tiny display texture.
const TEXELS: usize = 128;
fn field_image(images: &mut Assets<Image>) -> Handle<Image> {
    super::displays::blank_image((TEXELS as u32, TEXELS as u32), images)
}
fn texel(i: usize) -> (usize, usize) {
    let source = |x: usize, n: i32| (2 * x + 1) * n as usize / (2 * TEXELS);
    (source(i % TEXELS, WIDTH), source(i / TEXELS, HEIGHT))
}
#[test]
fn live_field_uses_only_the_updated_mip() {
    let mut images = Assets::default();
    let h = field_image(&mut images);
    let im = images.get(&h).unwrap();
    assert_eq!(im.texture_descriptor.mip_level_count, 1);
    assert_eq!(im.size(), UVec2::splat(128));
    for i in 0..TEXELS * TEXELS {
        let (x, y) = texel(i);
        assert!(x < WIDTH as usize && y < HEIGHT as usize);
    }
}

fn rgb(tint: u32) -> Pixel { [(tint>>16) as u8,(tint>>8) as u8,tint as u8,255] }

// Two canvas pixels per sample, clipped to the actual 192 x 60 mm opening.
const COLS: usize = 64;
const ROWS: usize = 20;
const CELL: f32 = 0.003;
const AUTO_PERCENT: u32 = 90;
use super::seam::{Edge,SiteAnchor};
#[derive(Clone)]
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
    marks: u32,
    seed: u64,
    finish: u8,
    dressing:bool,
    partial:bool,
}

#[cfg(test)]
mod contact_tests {
    use super::super::{
        cases::{Case, CaseVisibility},
        seam::Edge,
    };
    use super::*;
    #[test]
    fn release_hits_fabric_once_without_continuous_spawning() {
        let mut c =
            (0..1000).map(Case::first).find(|c| c.def.visibility == CaseVisibility::ExternalVisible).unwrap();
        let p = &mut c.plan;
        p.loss.release(&p.closure, Vec2::ZERO, false);
        assert!(p.loss.drops.iter().any(|d| d.radius > 0. && !d.settled));
        for _ in 0..30 {
            p.loss.droplets(&p.incision, &p.closure, false, 0.016);
        }
        assert!(p.loss.drops.iter().all(|d| d.radius == 0. || d.settled));
        let mut paint = Transfer::default();
        assert!(paint.update(&c, true));
        assert!(paint.fabric.iter().chain(&paint.cotton).any(|&v| v > 128));
        assert!(!paint.update(&c, true));
        c.plan.loss.towel();
        paint.update(&c, true);
        assert!(paint.fabric.iter().chain(&paint.cotton).any(|&v| v > 128));
    }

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
        let mut mesh = geometry::ribbon();
        for pass in 0..2 {
            for j in 0..=48 {
                let x = 0.038 * (1. - j as f32 / 24.);
                let target = case.plan.spec.anatomy.target_zone.center;
                let offset = if pass == 0 { -0.012 } else { target.y + ((x - target.x) * 120.).sin() * 0.002 };
                case.plan.access(Some(vec2(x, offset)), j == 0, true, 0.016);
                case.plan.tick(0.016, None, 0, &mut Vec::new());
                if pass == 0 {
                    assert_eq!(case.plan.loss.trace_end, 0.);
                }
                if case.plan.cutting(){assert!(!case.prop_present());}
            }
            case.plan.access(None, false, false, 0.016);
            paint.update(&case, true);
            assert_eq!(paint.map.iter().all(|v| *v == 0), pass == 0);
        }
        let p = &mut case.plan;
        assert!(p.summary.cut.deviation() > 0.2 && p.delay > 0. && p.incision.complete());
        assert!((p.incision.path.sample(0.5) - p.incision.path.sample(0.8)).abs() > 0.0001);
        for _ in 0..210 {
            p.tick(0.016, None, 0, &mut Vec::new());
        }
        paint.update(&case, true);
        assert!(paint.fabric.iter().enumerate().any(|(i, a)| *a > 0 && (i as i32 / WIDTH - 40).abs() > 21));
        let p = &mut case.plan;
        geometry::fit_ribbon(&mut mesh,&p.closure,&p.incision,false);
        let vertices=mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
        assert!(vertices.iter().all(|v|v[1]-p.closure.site.height(vec2(v[0],v[2]))<=geometry::RIM_Y+0.00001));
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
    landed: u64,
    intensity: u16,
    enabled: bool,
}
struct Transfer {
    last: Option<WetFrame>,
    map: [u8; (WIDTH * HEIGHT) as usize],
    changed: bool,
    cotton: [u8; (WIDTH * HEIGHT) as usize],
    fabric: [u8; (WIDTH * HEIGHT) as usize],
}
impl Default for Transfer {
    fn default() -> Self {
        Self {
            last: None,
            changed: true,
            map: [0; (WIDTH * HEIGHT) as usize],
            cotton: [0; (WIDTH * HEIGHT) as usize],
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
            intensity: (loss.visual_amount * 100.).round() as u16,
            landed: loss
                .drops
                .iter()
                .enumerate()
                .fold(0, |mask, (i, d)| mask | (u64::from(d.settled && d.radius > 0.) << i)),
            wet: loss.wick.map(|v| (v * 16.) as u8),
            spread: (cut.spread * 16.) as u8,
            soak: if loss.trace_end > 0. { loss.soak.ceil() as u8 } else { 0 },
            enabled,
        };
        if !enabled && self.last.is_some_and(|k| !k.enabled && k.seed == key.seed) {
            return false;
        }
        if self.last == Some(key) {
            return false;
        }
        self.changed = self.last.is_none_or(|old| {
            old.seed != key.seed || old.enabled != key.enabled || old.contact && !key.contact
        });
        if self.changed {
            self.fabric.fill(0);
            self.cotton.fill(0);
        }
        // Keep absorbed pigment across slider changes, then re-tint the
        // existing masks without advancing the simulation or respawning drops.
        self.changed |= self.last.is_some_and(|old| old.intensity != key.intensity);
        self.last = Some(key);
        self.map.fill(0);
        let site = p.closure.site;
        // Project impact centres through exactly the same UVs as the mesh.
        // The small beads can be wiped away, but absorbed colour remains.
        for d in &loss.drops {
            if !d.settled || d.radius <= 0. {
                continue;
            }
            let at = site.frame().transform_point(d.at).xz();
            let cotton = at.y < -0.036 && at.x.abs() < 0.087;
            let (uv, extent) =
                if cotton { (at + vec2(0., 0.047), vec2(0.174, 0.022)) } else { (at, vec2(0.24, 0.12)) };
            let dims = vec2(WIDTH as f32, HEIGHT as f32);
            let xy = (uv / extent + Vec2::splat(0.5)) * dims;
            let r = dims / extent * d.radius * 2.7;
            let min = (xy - r).as_ivec2().max(IVec2::ZERO);
            let max = (xy + r).as_ivec2().min(ivec2(WIDTH - 1, HEIGHT - 1));
            for y in min.y..=max.y {
                for x in min.x..=max.x {
                    let dist = ((vec2(x as f32, y as f32) - xy) / r).length_squared();
                    let strength = (274. * (1. - dist)) as u8;
                    let j = (y * WIDTH + x) as usize;
                    let dest = if cotton {
                        &mut self.cotton[j]
                    } else if at.y.abs() >= 0.029 {
                        &mut self.fabric[j]
                    } else {
                        &mut self.map[j]
                    };
                    if *dest < strength {
                        *dest = strength;
                        self.changed |= at.y.abs() >= 0.029;
                    }
                }
            }
        }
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
            let reach = t.sqrt() * (0.005 + fringe * (0.04 + p.summary.cut.deviation() * 0.008));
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
        let gain = (key.intensity as f32 * 0.01).sqrt();
        let scale = |v: u8| (v as f32 * gain) as u8;
        for (n, texel) in data.chunks_exact_mut(4).enumerate() {
            let (x, y) = self::texel(n);
            let i = y * WIDTH as usize + x;
            let grain = 245 + ((x % 2 + y % 2) * 3 + (i * 109 % 5)) as u8;
            if cotton {
                texel.copy_from_slice(&[grain, grain, grain, 255]);
            } else {
                let v = (grain - 245) / 3;
                texel.copy_from_slice(&[48 + v, 70 + v, 79 + v, 255]);
            }
            if !key.enabled {
                continue;
            }
            if cotton {
                let centre = 0.46 + 0.12 * ((y as f32) * 0.2).sin();
                let uv = vec2(x as f32 / WIDTH as f32 - centre, y as f32 / HEIGHT as f32 - 0.53);
                let distance = (uv * vec2(2.4, 0.6)).length();
                let a = (((key.soak as f32 * 0.01).sqrt() * 0.72 - distance) * 425.).clamp(0., 187.) as u8;
                tint(texel, scale(a.max(self.cotton[i])), [134, 58, 51]);
            } else {
                tint(texel, scale(self.fabric[i]), [141, 49, 42]);
            }
        }
    }
}

#[derive(Resource, Default)]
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
        let key = Some(Field { tone, action:p.current().kind, revision:p.wash.revision, marks:p.incision.revision,
            seed:case.record.seed,finish,dressing:p.dressing,partial:p.summary.shortcuts.early() });
        if self.key!=key {
            self.key=key;
            self.dirty=true;
        }
    }

    fn pixel(&self, wash:&Wash,x:i32,y:i32) -> Pixel {
        let Field { tone,action,finish,dressing,partial,.. } = self.key.unwrap();
        let dx = (x-80).abs();
        let dy = (y-40).abs();
        match action {
            // Leave the actual open pairs visible between two dressing tabs.
            Action::Seal | Action::Count if partial => {
                if (47..56).contains(&dx) && dy<16 {
                    return rgb(if dy>12 {0x2a695b} else {0xc8c6bc});
                }
            }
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
        let grain=((n.wrapping_mul(0x9e3779b9)^n.wrapping_mul(0x8da6b343).rotate_left(11))>>30) as i8-2;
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
                && !canvas.transfer.changed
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
    let p = &work.case.plan;
    let a = &p.spec.anatomy;
    let projection = Vec2::from_angle(a.anchor.angle);
    let showing_plan = p.cutting();
    let gain = p.loss.visual_amount.sqrt();
    for (n, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = texel(n);
        let i = y * WIDTH as usize + x;
        *pixel = canvas.pixel(&work.case.plan.wash, x as i32, y as i32);
        if enabled && !work.case.plan.dressing && !work.case.done() {
            let amount = (canvas.transfer.map[i] as f32 * gain).min(255.);
            tint(pixel, amount as u8, [111, 43, 37]);
        }
        if showing_plan {
            let uv = (vec2((n % TEXELS) as f32, (n / TEXELS) as f32) + Vec2::splat(0.5)) / TEXELS as f32;
            let surface = (uv - Vec2::splat(0.5)) * vec2(0.24, 0.12);
            let local = projection.rotate(surface - a.anchor.seat);
            if let Some(color) = p.incision.pigment(a.normalized(local)) {
                *pixel = rgb(color);
            } else if let Some(index) = a.landmarks.iter().position(|m| local.distance_squared(*m) < 0.0019_f32.powi(2)) {
                *pixel = rgb([0x79594b, 0x937361, 0x825c48][index]);
            }
        }
    }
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
    cube: Handle<Mesh>,
    disc: Handle<Mesh>,
    colors: [Handle<StandardMaterial>; MARKS.len()],
    props:[Handle<Mesh>;super::procedure::PROPS.len()],
    border:Handle<Mesh>,
    towel:Handle<Mesh>,
    cotton:Handle<StandardMaterial>,
    recess:Handle<Mesh>,
    ribbon:Handle<Mesh>,
    marker:Handle<Mesh>,
    strand:Handle<Mesh>,
    pub blade:Handle<Mesh>,
    pub rounded:Handle<Mesh>,
    trace:Handle<Mesh>,
    drop:Handle<Mesh>,
    stain:Handle<StandardMaterial>,
    pub rail: Handle<StandardMaterial>,
    pub worn: Handle<StandardMaterial>,
    pub residue: Handle<StandardMaterial>,
    pub nylon: Handle<StandardMaterial>,
    pub sterile: Handle<StandardMaterial>,
    slate: Handle<StandardMaterial>,
    bevel: Handle<StandardMaterial>,
}

impl Kit {
    pub fn new(cache:&mut super::style::MeshCache, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>, patient:&super::patient::Kit) -> Self {
        use super::style::{self,MeshId};
        // Bevy reuses an updated GPU image by copying only mip zero.
        // Never sample stale lower levels of a live mask at table distance.
        let image = field_image(images);
        let weave=geometry::weave(images);
        let textiles=std::array::from_fn(|_|field_image(images));
        let binding=materials.add(StandardMaterial {base_color:Color::srgb_u8(218,218,218),
            base_color_texture:Some(textiles[0].clone()),perceptual_roughness:0.91,..default()});
        let fabric=materials.add(StandardMaterial {base_color:Color::srgb_u8(222,218,212),base_color_texture:Some(image.clone()),
            perceptual_roughness:0.84,..default()});
        let cotton=materials.add(StandardMaterial {base_color:super::lighting::CLOTH,
            base_color_texture:Some(textiles[1].clone()),perceptual_roughness:0.94,..default()});
        let blue=materials.add(StandardMaterial {base_color:style::DRAPE,
            base_color_texture:Some(weave),perceptual_roughness:0.91,..default()});
        let rail=materials.add(StandardMaterial {metallic_roughness_texture:Some(geometry::steel(images)),..style::metal()});
        let stain=materials.add(StandardMaterial {base_color:Color::srgb_u8(112,46,40),
            perceptual_roughness:0.81,..default()});
        let mut matte = |rgb: u32| materials.add(StandardMaterial {
            base_color: Color::srgb_u8((rgb>>16) as u8,(rgb>>8) as u8,rgb as u8),
            perceptual_roughness: style::MATTE, ..default()
        });
        Self {
            image,textiles,binding,fabric,window:meshes.add(geometry::cover()),
            blue,cube:patient.cube.clone(),rail,cotton,stain,trace:meshes.add(geometry::trace()),drop:cache.get(MeshId::Drop,meshes),
            border:meshes.add(geometry::drape()),towel:meshes.add(geometry::towel()),
            marker:meshes.add(geometry::marker()),
            strand:cache.get(MeshId::Hex,meshes),
            rounded:cache.get(MeshId::Bevel,meshes),blade:cache.resolve(super::tools::BLADE.source,meshes),
            props:super::procedure::PROPS.map(|p|cache.resolve(p.source,meshes)),
            recess:meshes.add(geometry::recess()),
            ribbon:meshes.add(geometry::ribbon()),
            disc:cache.get(MeshId::Hex,meshes),
            colors: MARKS.map(|spec| matte(spec.color)),
            sterile:matte(0xd0cec0),residue:matte(0x8b5a43),worn:matte(0x7d7366),nylon:matte(0x162636),slate:matte(0x49474a),bevel:matte(0x956f5d),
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
    undraped: Entity,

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

fn drape(commands: &mut Commands, kit: &Kit, sheet: Handle<Mesh>, plate: Entity) {
    commands.spawn((ChildOf(plate),Mesh3d(sheet),MeshMaterial3d(kit.blue.clone()),Transform::default()));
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
            // These layered surfaces share the baked contact gradient. Sampling
            // the room shadow map here introduces stair steps in the close view.
            bevy::light::NotShadowReceiver,
            bevy::light::NotShadowCaster,
        ));
    }
}

fn object_parts(commands: &mut Commands, kit: &Kit, root: Entity, wanted: Shape) {
    commands.spawn((
        ChildOf(root),
        bevy::light::NotShadowCaster,
        Mesh3d(kit.props[wanted as usize].clone()),
        MeshMaterial3d(match wanted.def().finish {
            super::procedure::Finish::Steel => kit.rail.clone(),
            super::procedure::Finish::Slate => kit.slate.clone(),
        }),
        Transform::default(),
    ));
}

#[derive(Component)]
pub(super) struct SeamRoot;

#[derive(Component, Clone, Copy)]
pub(super) enum Part {
    Bed,
    Blade(super::ToolId),
    Vessel(usize),
    Pulse,
    Pen,
    Retractor(bool),
    Bead(usize),
    Drop(usize),
    Eye(Edge),
    Thread(usize, usize),
    Preview,
    Needle,
    Handle,
}
const LINKS: usize = 3;
pub(super) const THREAD_Y:f32=geometry::RIM_Y+0.00029;

fn bed(half:f32,width:f32)->Transform {
    Transform::from_scale(vec3(half,1.,width))
}

pub(super) fn exam_site(
    commands: &mut Commands,
    kit: &Kit,
    parent: Entity,
    site: SiteAnchor,
    object: super::procedure::Object,
    external: bool,
) {
    if !external {
        let h = site.profile.half;
        commands.spawn((
            ChildOf(parent),
            Mesh3d(kit.recess.clone()),
            MeshMaterial3d(kit.bevel.clone()),
            bed(h.x,h.y),
            bevy::light::NotShadowCaster,
        ));
    }
    if external {
        let root = commands
            .spawn((
                ChildOf(parent),
                object.shape.def().pose(false, object.scale(), 0.),
                Visibility::Inherited,
            ))
            .id();
        object_parts(commands, kit, root, object.shape);
    }
}

fn mount_seam(commands: &mut Commands, kit: &Kit, plate: Entity, anatomy: &super::cases::CaseAnatomySpec) {
    let site = anatomy.anchor;
    let root = commands.spawn((ChildOf(plate), SeamRoot, site.tangent(), Visibility::Inherited)).id();
    if site.profile.reveal.progressive() {
        for spec in super::tools::SCALPELS {
            let pivot = commands.spawn((ChildOf(root), Part::Blade(spec.tool), super::patient::Motion,
                Visibility::Hidden, Transform::IDENTITY, MeshMaterial3d(kit.rail.clone()))).id();
            super::tools::blade_model(commands, pivot, kit, spec.visual_style);
        }
    }
    let mut add = |part: Part, mat: &Handle<StandardMaterial>| {
        let mesh = match part {
            Part::Drop(_) | Part::Pulse => &kit.drop,
            Part::Eye(_) => &kit.disc,
            Part::Bead(_) => &kit.trace,
            Part::Blade(_) => unreachable!("blade models have their own pivot"),
            Part::Bed => &kit.ribbon,
            Part::Pen => &kit.marker,
            Part::Retractor(_) | Part::Vessel(_) => &kit.strand,
            Part::Handle | Part::Thread(..) | Part::Preview | Part::Needle => &kit.strand,
        };
        commands.spawn((
            ChildOf(root),
            part,
            super::patient::Motion,
            Visibility::Hidden,
            Transform::default(),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            bevy::light::NotShadowReceiver,
            bevy::light::NotShadowCaster,
        ));
    };
    add(Part::Bed, &kit.bevel);

    add(Part::Pen, &kit.slate);
    if !anatomy.hazards.is_empty() {
        for i in 0..anatomy.hazards.len() { add(Part::Vessel(i), &kit.stain); }
        add(Part::Pulse, &kit.stain);
    }
    for side in [true, false] {
        add(Part::Retractor(side), &kit.rail);
    }
    for i in 0..9 {
        add(Part::Bead(i), &kit.stain);
    }
    for i in 0..super::loss::DROPS {
        add(Part::Drop(i), &kit.stain);
    }
    let capacity = if !anatomy.hazards.is_empty() {
        site.profile.pairs.max(super::seam::Closure::MAX_REPAIR_PAIRS)
    } else { site.profile.pairs };
    for pair in 0..capacity {
        for side in [false, true] {
            add(Part::Eye(Edge { pair, side }), &kit.nylon);
        }
        for i in 0..LINKS {
            add(Part::Thread(pair, i), &kit.nylon);
        }
    }
    add(Part::Preview, &kit.nylon);
    add(Part::Needle, &kit.rail);
    add(Part::Handle, &kit.slate);
}

fn link(a:Vec3,b:Vec3,r:f32)->Transform {
    let d=b-a;
    Transform::from_translation((a+b)*0.5)
        .with_rotation(Quat::from_rotation_arc(Vec3::Y,d.normalize_or(Vec3::Y)))
        .with_scale(vec3(r,d.length()+r*0.22,r))
}

type RibbonKey = (u64, bool, bool, super::seam::Stroke, f32, f32);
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
    let closing = case.plan.stitching();
    let emergency = case.plan.interrupted();
    let cutting = case.plan.cutting();
    let cut = &case.plan.incision;
    let loss = &case.plan.loss;
    let key = (case.record.seed, cutting, open, cut.path, cut.spread, c.width());
    if *last != Some(key) {
        *last = Some(key);
        {
            if let Some(mut mesh) = meshes.get_mut(&kit.window) {
                geometry::fit_cover(&mut mesh, c, cut, cutting, open);
            }
            if (open || cut.progress > 0.)
                && let Some(mut mesh) = meshes.get_mut(&kit.ribbon)
            {
                geometry::fit_ribbon(&mut mesh, c, cut, cutting);
            }
        }

    }
    let h = c.site.profile.half.x;
    let site = c.site;
    let at = |p: Vec2| vec3(p.x, site.height(p) + THREAD_Y, p.y);
    // Keep the opening on the original wound. Only the eyelet/needle pool moves.
    let c = case.plan.stitches();
    for (&part, mut pose, mut vis, mut material) in &mut parts {
        let next = if !open && !cutting {
            None
        } else {
            match part {
                Part::Bed if open || cut.progress > 0. => Some(Transform::IDENTITY),
                Part::Vessel(i) if emergency || cut.progress > 0. && (cutting || case.plan.current().kind == Action::Extract)
                    => case.plan.spec.anatomy.hazards.get(i).map(|spec| {
                    let end = |x: f32| {
                        let p = spec.center.xz() + Vec2::X * x;
                        vec3(p.x, site.height(p) + spec.center.y, p.y)
                    };
                    link(end(-spec.half_length), end(spec.half_length), spec.radius * 2.)
                }),
                Part::Pulse if emergency && *level == GoreLevel::Mild => {
                    let elapsed = case.plan.active_interrupt.as_ref().unwrap().active.elapsed;
                    let size = (0.0026 + 0.00055 * (elapsed * 7.).sin()) * loss.visual_amount.sqrt();
                    Some(Transform::from_translation(at(c.origin)).with_scale(vec3(size, size*0.68, size)))
                }

                Part::Pen if cutting && cut.drawing() => cut.tip.map(|p| {
                    Transform::from_translation(at(p) - Vec3::Y * 0.00043).with_rotation(
                        Quat::from_rotation_arc(Vec3::X, vec3(0.032, 0.053, 0.025).normalize()),
                    )
                }),
                Part::Blade(id) if cutting && !emergency && case.plan.blade_selected && case.plan.blade.tool == id
                    && !cut.drawing() => cut.tip.map(|p| {
                    Transform::from_translation(
                        at(p) + Vec3::Y * if cut.dragging { -super::tools::BLADE.clearance } else { 0.003 },
                    )
                    .with_rotation(
                        Quat::from_rotation_y(-0.4)
                            * Quat::from_rotation_z(super::tools::BLADE.pitch)
                            * Quat::from_rotation_x(1.05),
                    )
                }),
                Part::Retractor(side)
                    if cutting && !emergency && cut.progress > 0. && !cut.dragging && cut.path.contains(0.5) =>
                {
                    let s = if side { 1. } else { -1. };
                    let (mid, width) = c.site.section(cut, c, true, 0.5);
                    let rim = vec2(0., mid + s * width);
                    Some(link(at(rim), at(rim) + vec3(0.013, 0.021, s * 0.061), 0.0026))
                }
                Part::Drop(i) if *level == GoreLevel::Mild && loss.drops[i].radius > 0. => {
                    let mut drop = loss.drops[i].shape();
                    drop.scale *= loss.visual_amount.sqrt();
                    Some(drop)
                }
                Part::Bead(i) if *level == GoreLevel::Mild && loss.trace_end > 0. && !closing && !case.plan.dressing => {
                    let r = loss.beads[i];
                    let u = loss.source(i);
                    let size = loss.wick[i];
                    if size <= 0. {
                        None
                    } else {
                        let x = (2. * u - 1.) * h;
                        let (mid, width) = c.site.section(cut, c, cutting, u);
                        let z = mid + width * loss.direction(i);
                        let scale = (size * loss.visual_amount).sqrt() * r;
                        Some(
                            Transform::from_translation(at(vec2(x, z)) - Vec3::Y * 0.00036)
                                .with_scale(vec3(scale * 0.0040, 0.00042, scale * 0.0017)),
                        )
                    }
                }
                Part::Eye(e) if (closing && (c.armed || emergency) || case.plan.summary.shortcuts.early())
                    && e.pair < c.site.profile.pairs && !c.done(e.pair) => {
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
                    Some(link(arc(i), arc(i + 1), c.site.profile.thread))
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

pub(super) fn mount(
    commands: &mut Commands,
    kit: &Kit,
    sockets: &PatientSockets,
    initial: &[SurfaceMark],
    case: &super::cases::Case,
    sheet: Handle<Mesh>,
    frame: Transform,
) {
    let owner = sockets.get(case.zone()).pivot;
    let slots = std::array::from_fn(|_| {
        commands.spawn((ChildOf(owner), SurfaceDecalSlot, Transform::default(), Visibility::Hidden)).id()
    });
    let plate = commands.spawn((ChildOf(owner), Transform::default(), Visibility::Hidden)).id();
    let undraped = commands.spawn((ChildOf(owner), frame, Visibility::Hidden)).id();
    if !case.plan.closure.site.profile.reveal.progressive() && !case.placebo() {
        exam_site(commands, kit, undraped, case.plan.closure.site, case.plan.object, case.def.has_object());
    }
    drape(commands, kit, sheet, plate);
    mount_seam(commands, kit, plate, &case.plan.spec.anatomy);
    if case.def.has_object() {
        let obj = case.plan.object;
        for index in 0..=usize::from(obj.second) {
            let root = commands
                .spawn((
                    ChildOf(plate),
                    Seated(index),
                    Visibility::Hidden,
                    seated_pose(&case.plan, index == 1),
                ))
                .id();
            object_parts(commands, kit, root, if index == 0 { obj.shape } else { Shape::Shard });
        }
    }
    let mut layer = Layer {
        slots,
        marks: std::collections::VecDeque::with_capacity(MAX_MARKS_PER_PATIENT),
        persistent: 0,
        plan: None,
        plate,
        undraped,
    };
    for mark in initial.iter().take(MAX_MARKS_PER_PATIENT) {
        layer.push(*mark);
    }
    layer.persistent = layer.marks.len();
    commands.entity(owner).insert(layer);
}

// Minimum separation from the fitted cover includes the recessed floor.
pub(super) const FIELD_HEIGHT: f32 = 0.026;
pub(super) fn field_frame(site: &super::patient::Socket) -> Transform {
    Transform::from_translation(site.world_pos + Vec3::Y * FIELD_HEIGHT).with_rotation(site.frame)
}

pub(super) fn seated_pose(plan: &super::procedure::ProcedurePlan, second: bool) -> Transform {
    let obj = plan.object;
    let moving = second == plan.fragment;
    let prop = obj.prop(second);
    let pos = if moving {
        plan.position() - Vec2::from_angle(-obj.angle).rotate(prop.seat.xz())
    } else {
        obj.origin(second)
    };
    let scale = obj.piece_scale(second);
    let c = &plan.closure.site;
    let angle = if second && !c.profile.reveal.progressive() { -0.5 } else { obj.angle };
    let frame = Transform::from_xyz(pos.x, geometry::facet(pos.y, c.radius), pos.y)
        .with_rotation(Quat::from_rotation_y(angle));
    frame * prop.pose(c.profile.reveal.progressive(), scale, if moving { plan.grip } else { 0. })
}

#[derive(Component)]
pub(super) struct Seated(usize);

#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn sync(
    time: Res<Time>,
    mut commands: Commands,
    mut canvas: ResMut<SurfaceStainCanvas>,
    kit: Res<Kit>,
    work: Res<Workspace>,
    patients: Query<(&PatientRoot, &PatientSockets)>,
    mut layers: Query<&mut Layer>,
    mut objects: Query<(&Seated, &mut Transform, &mut Visibility)>,
) {
    let Some((_, sockets)) = patients.iter().find(|(root, _)| root.0 == Room3d::Op) else { return };
    let Ok(mut layer) = layers.single_mut() else { return };
    let case = &work.case;
    let zone = case.zone();
    let plan = &case.plan;
    let obj = plan.object;
    let show = !case.placebo() && case.def.target_room == Room3d::Op && plan.current().kind != Action::Verify;
    canvas.prepare(case, sockets.skin, time.delta_secs());
    for (index, mut pose, mut vis) in &mut objects {
        if let Some(mut sample) = work.bench.sample(index.0) {
            // Keep the original entity and mesh, including across room swaps.
            let field = field_frame(sockets.get(zone));
            let inv = field.rotation.inverse();
            sample.translation = inv * (sample.translation - field.translation);
            sample.rotation = inv * sample.rotation;
            pose.set_if_neq(sample);
            vis.set_if_neq(Visibility::Inherited);
            continue;
        }
        let second = index.0 == 1;
        let present = case.exposed() && if second { obj.second } else { !plan.fragment };
        vis.set_if_neq(if present { Visibility::Inherited } else { Visibility::Hidden });
        if !present {
            continue;
        }
        pose.set_if_neq(seated_pose(plan, second));
    }
    let key = (zone, show);
    if layer.plan==Some(key) { return; }
    let site = sockets.get(zone);
    commands.entity(layer.undraped).insert(if show { Visibility::Hidden } else { Visibility::Inherited });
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
