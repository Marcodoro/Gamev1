//! Fixed pixel instruments. All geometry and textures are installed once.
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use super::{Room3d, Workspace, camera::{Rig, Station}, cases::Case,
    exam::{self, Check, Kind, Reading, Vitals}, patient::TreatmentZone, tools::ToolTier};
use Kind::*;
use TreatmentZone::*;

const FILM_SIZE: (u32,u32) = (160,120);
const EXAM_SIZE: (u32,u32) = (128,96);
const CART_SIZE: (u32,u32) = (112,80); // Authored faces are 2.1 by 1.5.
const LIVE_HZ: f64 = 10.;

type Ink = [u8; 4];
const TEAL: Ink = [42,105,91,255];
const PALE: Ink = [162,213,201,255];
const HOT: Ink = [201,139,50,255];
const BLACK: Ink = [0,0,0,255];
const DIM: Ink = [51,65,66,255];
const GRID: Ink = [26,39,41,255];
const CHALK: Ink = [232,230,220,255];
const DARK: Ink = [14,19,20,255];
const FILM: Ink = [13,21,24,255];
const TISSUE: Ink = [49,67,74,255];
const CORTEX: Ink = [204,219,218,255];
const CORE: Ink = [121,149,157,255];

struct Canvas<'a>(&'a mut [u8], i32);
impl Canvas<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let height = self.0.len() as i32 / (self.1 * 4);
        for row in y.max(0)..(y+h).min(height) {
            for col in x.max(0)..(x+w).min(self.1) {
                let i = ((row * self.1 + col) * 4) as usize;
                self.0[i..i+4].copy_from_slice(&ink);
            }
        }
    }

    fn line(&mut self, a: (i32,i32), b: (i32,i32), ink: Ink) {
        let (dx, dy) = (b.0-a.0, b.1-a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n { self.rect(a.0+dx*i/n, a.1+dy*i/n, 2, 2, ink); }
    }

    // Exam labels use five ink columns, one clear column and seven rows.
    fn label(&mut self, word: &str, center: i32, y: i32) {
        const FONT: [[u8; 7]; 36] = [
            [14,17,19,21,25,17,14], [4,12,4,4,4,4,14], [14,17,1,2,4,8,31],
            [30,1,1,14,1,1,30], [2,6,10,18,31,2,2], [31,16,16,30,1,1,30],
            [14,16,16,30,17,17,14], [31,1,2,4,8,8,8], [14,17,17,14,17,17,14],
            [14,17,17,15,1,1,14],
            [14,17,17,31,17,17,17], [30,17,17,30,17,17,30], [15,16,16,16,16,16,15],
            [30,17,17,17,17,17,30], [31,16,16,30,16,16,31], [31,16,16,30,16,16,16],
            [15,16,16,23,17,17,15], [17,17,17,31,17,17,17], [14,4,4,4,4,4,14],
            [7,2,2,2,2,18,12], [17,18,20,24,20,18,17], [16,16,16,16,16,16,31],
            [17,27,21,21,17,17,17], [17,25,25,21,19,19,17], [14,17,17,17,17,17,14],
            [30,17,17,30,16,16,16], [14,17,17,17,21,18,13], [30,17,17,30,20,18,17],
            [15,16,16,14,1,1,30], [31,4,4,4,4,4,4], [17,17,17,17,17,17,14],
            [17,17,17,17,17,10,4], [17,17,17,21,21,21,10], [17,17,10,4,10,17,17],
            [17,17,10,4,4,4,4], [31,1,2,4,8,16,31],
        ];
        let start = center - 3 * word.len() as i32;
        for (i, c) in word.bytes().enumerate() {
            let glyph = match c {
                b'0'..=b'9' => FONT[(c-b'0') as usize],
                b'A'..=b'Z' => FONT[(c-b'A') as usize + 10],
                b'/' => [1,1,2,4,8,16,16],
                b'%' => [17,2,2,4,8,8,17],
                b'.' => [0,0,0,0,0,6,6],
                b'-' => [0,0,0,31,0,0,0],
                b'+' => [0,4,4,31,4,4,0],
                _ => continue,
            };
            for (row, bits) in glyph.into_iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 { self.rect(start+i as i32*6+col,y+row as i32,1,1,CHALK); }
                }
            }
        }
    }


    fn number(&mut self, n: i32, right: i32, y: i32) {
        let n = n.clamp(0,999);
        let digits = [b'0'+(n/100) as u8,b'0'+(n/10%10) as u8,b'0'+(n%10) as u8];
        let count = if n >= 100 { 3 } else if n >= 10 { 2 } else { 1 };
        self.label(std::str::from_utf8(&digits[3-count..]).unwrap(), right-count as i32*3, y);
    }

    fn frame(&mut self, w: i32, h: i32, ink: Ink) {
        for x in [1,w-2] {
            for y in [1,h-2] {
                self.rect(if x==1 { x } else { x-5 }, y, 6, 1, ink);
                self.rect(x, if y==1 { y } else { y-5 }, 1, 6, ink);
            }
        }
    }

    fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        for dy in [0,h-1] { self.rect(x,y+dy,w,1,ink); }
        for dx in [0,w-1] { self.rect(x+dx,y,1,h,ink); }
    }

    fn meter(&mut self, x: i32, y: i32, count: i32, fill: i32, ink: Ink) {
        for i in 0..count {
            self.rect(x+i*5,y,4,5,if i*100 < fill*count { ink } else { DIM });
        }
    }

    fn status(&mut self, x: i32, y: i32, label: &str, ink: Ink) {
        let w = label.len() as i32 * 6 + 4;
        self.rect(x-w/2,y-2,w,11,ink);
        self.label(label,x,y);
    }

    fn trace(&mut self, y: i32, width: i32, phase: u32, kind: Trace, ink: Ink) {
        for x in (4..width-4).step_by(8) { self.rect(x,y-8,1,18,GRID); }
        for dy in [-6,0,6] { self.rect(4,y+dy,width-8,1,GRID); }
        let mut last = (4,y);
        for x in 5..width-6 {
            let t = (x + (phase % 48) as i32*3) % 48;
            let pulse = match t {
                5..=9 => (t-7).abs()-2, 14 => 2, 15 => -3, 16 => -8, 17 => -4, 18 => 5, 19 => 2,
                24..=32 => (t-28).abs()-4, _ => 0,
            };
            let noise = (x*37 + t*13 + x*t)%11 - 5;
            let v = match kind {
                Trace::Ecg => pulse,
                Trace::Pleth => match t { 0..=6 => 3-t*2, 7..=16 => t-15, 17..=21 => -2, _ => ((t-21)/5-1).min(3) },
                Trace::Sound(value) => {
                    let k = t % 21;
                    let amp = match k { 3 => -8, 4 => -3, 5 => 5, 7 => -2, 10 => -4, 11 => 2, _ => 0 };
                    amp*value/80
                }
                Trace::Drift(loud) => pulse/2 + if loud { noise*2 } else { noise/2 },
                Trace::Cooling(fill) => 6 - (15-x/7).max(0)*(100-fill)/100,
            };
            let next = (x,y+v.clamp(-8,7));
            self.line(last,next,ink);
            last = next;
        }
    }

    fn overview(&mut self, w: i32, h: i32, phase: u32, ink: Ink, value: i32) {
        self.rect(0,0,w,h,DARK);
        self.rect(6,6,w-12,6,ink);
        let mid = h/2-3;
        let mut prev = (6,mid);
        for x in 6..w-10 {
            let p = (x+phase as i32*3)%52;
            let v = match p { 8..=15 => (8-p)*3, 16..=21 => (p-16)*6-18,
                22..=27 => (28-p)*2, 30..=42 => (36-p).abs()-6, _ => 0 };
            let next = (x,mid+v);
            self.line(prev,next,ink);
            self.line((prev.0,prev.1+2),(x,next.1+2),ink);
            prev = next;
        }
        let bw = (w-12)/5;
        for i in 0..5 { self.rect(6+i*bw,h-19,bw-4,12,if i*20 < value { CHALK } else { DIM }); }
    }

    fn bp(&mut self, v: &VitalsStrip, x: i32, y: i32) {
        self.label("BP",x+6,y);
        self.number(v.sys,x+34,y);
        self.label("/",x+37,y);
        self.number(v.dia,x+52,y);
    }

    fn temp(&mut self, v: &VitalsStrip, x: i32, y: i32) {
        self.label("TEMP",x+12,y);
        self.number(v.temp/10,x+40,y);
        self.label(".",x+42,y);
        self.number(v.temp%10,x+51,y);
        self.outline(x+52,y,3,3,CHALK);
        self.label("C",x+59,y);
    }

    fn exam(&mut self, case: &Case, f: Stamp) {
        let chart = &case.exam.vitals;
        let last = chart.last;
        let ink = last.map_or(TEAL,reading_ink);
        let v = VitalsStrip::new(case,true,f.phase);
        if f.distant { return self.overview(128,96,f.phase,ink,v.hr); }
        self.rect(0,0,128,96,DARK);
        self.frame(128,96,DIM);
        self.rect(5,5,3,7,ink);
        let zones = ["ARM","SHL","TOR"];
        let channels = ["TMP","SND","PSI","ARC"];
        let trace = if let Some(r) = last {
            self.label(zones[r.zone as usize],23,5);
            self.label(channels[r.id.spec().check as usize],53,5);
            self.status(97,5,r.flag,ink);
            if r.id.spec().tier != ToolTier::Proper { Trace::Drift(r.flag=="NOISE") }
            else if r.id.spec().check == Check::Sound { Trace::Sound(r.value+18) }
            else { Trace::Pleth }
        } else {
            self.label("ECG",23,5);
            self.label("II",50,5);
            self.status(100,5,"OK",TEAL);
            Trace::Ecg
        };
        self.trace(23,128,f.phase,trace,ink);
        self.label("HR",11,34);
        self.number(v.hr,40,34);
        self.bp(&v,43,34);
        self.label("MMHG",110,34);
        self.label("SPO2",17,44);
        self.number(v.o2,48,44);
        self.label("%",52,44);
        self.temp(&v,62,44);
        self.rect(4,53,120,1,DIM);
        self.label("32-48",19,54);
        for (i,z) in zones.iter().enumerate() {
            let x = 49+i as i32*30;
            if last.is_some_and(|r| r.zone as usize == i) { self.outline(x-14,53,29,41,ink); }
            self.label(z,x,54);
        }
        for (i,channel) in channels.iter().enumerate() {
            let y = 63+i as i32*8;
            self.label(channel,18,y);
            for (j,cell) in chart.chart[i].iter().enumerate() {
                let x = 49+j as i32*30;
                if let Some(r) = cell {
                    let color = reading_ink(*r);
                    if last == Some(*r) { self.rect(x-13,y-1,27,9,if color==HOT { DIM } else { color }); }
                    self.number(r.value,x+1,y);
                    self.rect(x+3,y+2,9,3,DIM);
                    self.rect(x+3,y+2,(r.value*9/100).max(1),3,if last == Some(*r) { CHALK } else { color });
                } else { self.rect(x-6,y+3,12,1,DIM); }
            }
        }
    }

    fn cart(&mut self, case: &Case, f: Stamp, telemetry: bool) {
        let v = VitalsStrip::new(case,false,f.phase);
        let ink = if !telemetry && f.action==Heat && !case.done() { HOT } else { TEAL };
        let progress = f.fill*100/52;
        if f.distant { return self.overview(112,80,f.phase,ink,if telemetry { v.hr } else { progress.max(20) }); }
        self.rect(0,0,112,80,DARK);
        self.frame(112,80,DIM);
        self.rect(5,5,3,7,ink);
        self.label(if telemetry { "ECG II" } else { f.action.label() },32,5);
        let status = if case.done() { "OK" } else if telemetry { short_zone(f.zone) }
            else if f.action==Heat { "WARN" } else if f.fill==0 { "HOLD" } else { "LOCK" };
        self.status(84,5,status,ink);
        if telemetry {
            self.trace(23,112,f.phase,Trace::Ecg,TEAL);
            self.label("HR",12,35);
            self.number(v.hr,40,35);
            self.label("SPO2",62,35);
            self.number(v.o2,99,35);
            self.label("%",103,35);
            self.bp(&v,6,46);
            self.label("MMHG",80,46);
            self.temp(&v,6,57);
            self.rect(5,66,102,1,DIM);
            self.label(if case.done() { "POST" } else { "INTRA" },23,69);
            self.label(f.zone.label(),78,69);
        } else {
            let trace = match f.action { Heat => Trace::Cooling(progress), Scan => Trace::Sound(64+progress/4),
                Align => Trace::Pleth, Seam => Trace::Ecg };
            self.trace(23,112,f.phase,trace,ink);
            self.label(match f.action { Align => "OFFSET", Seam => "SEAL", Scan => "ECHO", Heat => "COOL" },26,35);
            self.number(if f.action == Align {100-progress} else {progress},96,35);
            self.label("%",100,35);
            self.meter(7,46,20,if f.action==Align {100-progress} else {progress}, ink);
            if f.action==Align { self.rect(6+(100-progress)*96/100,44,2,9,CHALK); }
            if f.action==Scan { self.rect(54+f.offset*2,44,2,9,CHALK); }
            self.label("STEP",19,57);
            for i in 0..case.record.steps_total as i32 {
                self.rect(42+i*16,58,12,5,if i < f.step as i32 { TEAL } else { DIM });
            }
            self.label(f.zone.label(),32,68);
            self.label(if case.done() { "DONE" } else { "ACTIVE" },86,68);
        }
    }

    fn disk(&mut self, p: (i32,i32), radius: i32, ink: Ink) {
        for y in -radius..=radius {
            let r = ((radius*radius-y*y) as f32).sqrt() as i32;
            self.rect(p.0-r,p.1+y,2*r+1,1,ink);
        }
    }

    fn stroke(&mut self, a: (i32,i32), b: (i32,i32), radius: i32, ink: Ink) {
        let n = (a.0-b.0).abs().max((a.1-b.1).abs()).max(1);
        for i in 0..=n {
            self.disk((a.0+(b.0-a.0)*i/n,a.1+(b.1-a.1)*i/n),radius,ink);
        }
    }

    fn bone(&mut self, a: (i32,i32), b: (i32,i32), r: i32) {
        self.stroke(a,b,r,CORTEX);
        self.stroke(a,b,r-1,CORE);
        for p in [a,b] {
            self.disk(p,r+1,CORTEX);
            self.disk(p,r,CORE);
        }
    }

    fn film(&mut self, case: &Case, f: Stamp) {
        self.rect(0,0,160,120,FILM);
        self.rect(3,3,154,114,[19,32,38,255]);
        self.outline(3,3,154,114,DIM);
        self.frame(160,120,CORE);
        if f.distant {
            // At overview scale a full film header would be three pixels tall.
            self.rect(8,8,24,6,CORE);
            self.rect(37,8,9,6,CORTEX);
            self.rect(133,8,17,6,if case.done() { TEAL } else { HOT });
        } else {
            self.label("RAD //",26,8);
            self.label(f.zone.label(),80,8);
            let tag = if case.done() { if f.action==Align { "ALIGNED" } else { "CLEAR" } }
                else { f.action.label() };
            self.label(tag,131,8);
        }
        self.rect(7,19,146,1,DIM);
        for x in [9,150] { self.disk((x,110),2,CORE); }
        let offset = if !case.done() && f.action==Align { 5 } else { 0 };
        let (x,y) = match f.zone {
            Forearm => {
                self.stroke((26,82),(94,61),19,TISSUE);
                self.stroke((94,61),(120,53),17,TISSUE);
                for i in 0..4 {
                    let a = (110+i*4,42+i*7);
                    let b = (127+i*5,30+i*8);
                    let c = (b.0+6,b.1-4);
                    self.stroke(a,c,4,TISSUE);
                    self.bone(a,b,2);
                    self.bone((b.0+3,b.1-2),c,1);
                }
                self.bone((107,41),(111,28),2);
                for i in 0..3 {
                    self.bone((96+i*3,55+i*6),(101+i*3,51+i*6),2);
                }
                self.bone((21,94),(93,70),3);
                if offset == 0 { self.bone((19,76),(87,55),4); }
                else {
                    self.bone((19,76),(51,66),4);
                    self.bone((59,63-offset),(87,55),4);
                }
                (55,64)
            }
            Shoulder => {
                self.stroke((42,53),(97,53),26,TISSUE);
                self.stroke((100,55),(123,97),16,TISSUE);
                self.bone((25,45),(56,36),3);
                self.bone((56,36),(83,42),3);
                for i in 0..4 {
                    let y = 55+i*11;
                    self.line((26,y),(49,y-5),CORE);
                    self.line((49,y-5),(62,y+2),CORE);
                }
                self.stroke((66,47),(83,54),3,CORTEX);
                self.stroke((83,54),(82,64),3,CORTEX);
                self.stroke((82,64),(55,92),3,CORE);
                self.stroke((55,92),(66,47),2,CORE);
                self.bone((102+offset,62),(123,100),6);
                self.disk((98+offset,55),11,CORTEX);
                self.disk((98+offset,55),9,CORE);
                (89,55)
            }
            Torso => {
                self.stroke((65,66),(95,66),39,TISSUE);
                for i in 0..10 {
                    self.rect(75,28+i*8,11,7,CORTEX);
                    self.rect(77,29+i*8,7,5,CORE);
                }
                for side in [-1,1] {
                    self.bone((80+side*7,38),(80+side*38,30),3);
                    self.bone((80+side*39,30),(80+side*50,34),2);
                    for i in 0..6 {
                        let y = 46+i*9;
                        let w = 36+(3-(3i32-i).abs())*3;
                        let dx = if side==1 && i==2 { offset } else { 0 };
                        let rib = [(7,y),(w-9,y-4),(w,y),(w-2,y+5+dx),(16+i*2,y+10+dx)];
                        for segment in rib.windows(2) {
                            let [a,b] = [segment[0],segment[1]].map(|(x,y)| (80+side*x,y));
                            self.stroke(a,b,1,CORTEX);
                            self.line(a,b,CORE);
                        }
                    }
                }
                (118,66)
            }
        };
        if !case.done() {
            let r = if f.distant { 16 } else { 12 };
            let thick = if f.distant { 4 } else { 2 };
            for side in [-1,1] {
                for edge in [-1,1] {
                    let u = x+side*r;
                    let v = y+edge*r;
                    self.rect(if side==1 { u-6 } else { u }, v, 6+thick, thick,HOT);
                    self.rect(u,if edge==1 { v-6 } else { v },thick,6+thick,HOT);
                }
                self.rect(x+side*18-3,y,7,1,CHALK);
                self.rect(x,y+side*18-3,1,7,CHALK);
            }
            match f.action {
                Heat => { self.disk((x,y),4,HOT); self.disk((x,y),2,CORE); }
                Scan => for x in [x-5,x+5] { self.rect(x,y-7,1,15,HOT); },
                Seam => for i in -2..=2 { self.rect(x+i*4,y-2,2,6,HOT); },
                Align => self.line((x-2,y+1),(x+2,y-3),HOT),
            }
        }
    }

    fn mark(&mut self, case: &Case, stamp: Stamp, zone: TreatmentZone) {
        self.0.fill(0);
        if case.done() || zone != case.zone() { return; }
        let x = 32 + stamp.offset;
        match case.action() {
            Align => {
                for edge in [27,36] { self.rect(edge,11,2,26,CHALK); }
                self.rect(27,11,11,2,CHALK);
                self.rect(27,35,11,2,CHALK);
                self.rect(x-3,13,7,22,TEAL);
                self.rect(x-1,13,3,22,PALE);
            }
            Seam | Scan => {
                for i in 0..9 { self.rect(11+i*5,22,3,4,CHALK); }
                self.rect(10,21,stamp.fill*44/52,6,TEAL);
                self.rect(x-3,15,7,18,PALE);
                self.rect(x-1,17,3,14,BLACK);
            }
            Heat => {
                let r = 11 + stamp.phase as i32;
                self.rect(32-r,24-r,2*r,2*r,HOT);
                self.rect(35-r,27-r,2*r-6,2*r-6,DIM);
                self.rect(30,17,4,14,HOT);
                self.rect(26,22,12,4,HOT);
            }
        }
        self.rect(6,40,52,4,DIM);
        self.rect(6,40,stamp.fill,4,PALE);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Display { Xray, Signal, Status, Mark(TreatmentZone), Vitals, Hud }

#[derive(PartialEq, Eq, Clone, Copy)]
struct Stamp {
    seed: u64,
    action: Kind,
    zone: TreatmentZone,
    step: u8,
    fill: i32,
    offset: i32,
    phase: u32,
    distant: bool,
}

#[derive(Component)]
pub(super) struct Screen {
    pub display: Display,
    image: Handle<Image>,
    last: Option<Stamp>,
    vitals: Option<Vitals>,
}

enum Trace { Ecg, Pleth, Sound(i32), Drift(bool), Cooling(i32) }

fn short_zone(zone: TreatmentZone) -> &'static str { ["ARM","SHL","TOR"][zone as usize] }

fn reading_ink(r: Reading) -> Ink {
    if r.id.spec().tier != ToolTier::Proper || r.flag=="BAD FIT" { HOT } else { TEAL }
}

// Synthetic telemetry only. After referral the cart follows the signed plan.
struct VitalsStrip { hr: i32, sys: i32, dia: i32, o2: i32, temp: i32 }

impl VitalsStrip {
    fn new(case: &Case, exam: bool, phase: u32) -> Self {
        let seed = case.record.seed;
        let kind = if exam { case.record.true_kind } else { case.action() };
        let bias = if exam { case.exam.vitals.last.filter(|r| r.id.spec().tier != ToolTier::Proper)
            .map_or(0, |r| (r.value-40)/5) } else { 0 };
        let warm = !case.done() && kind==Heat;
        let fit = match case.exam.quirk { "BIG ARMS" | "BIG L-ARM" => 4, "LANKY" => -4, _ => 0 };
        let beat = (phase/8%3) as i32-1;
        Self {
            hr: 68+(seed%19) as i32+beat+bias+if warm { 6 } else { 0 },
            sys: 110+((seed>>8)%16) as i32+fit+bias,
            dia: 69+((seed>>16)%12) as i32+fit/2+bias/2,
            o2: 97+((seed>>24)%3) as i32-bias.abs()/4,
            temp: 364+((seed>>32)%7) as i32+bias/2+if warm { 10 } else { 0 },
        }
    }
}

#[derive(Component)]
pub(super) struct RoomSign;

pub(super) fn label_image(label: &str, width: u32, height: u32) -> Image {
    let mut pixels = vec![0; (width * height * 4) as usize];
    let mut canvas = Canvas(&mut pixels, width as i32);
    canvas.rect(0,0,width as i32,height as i32,DARK);
    canvas.label(label, width as i32/2, (height as i32-7)/2);
    let mut image = Image::new(Extent3d { width, height, depth_or_array_layers: 1 },
        TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    image.sampler = ImageSampler::nearest();
    image
}

pub(super) fn sign(commands: &mut Commands, parent: Entity, label: &str, p: Vec3, width: f32,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    let image = if label.len() <= 7 { label_image(label, 48, 12) } else { label_image(label, 64, 16) };
    commands.spawn((RoomSign, ChildOf(parent), Transform::from_translation(p),
        Mesh3d(meshes.add(Rectangle::new(width, width*0.25))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image)), unlit: true, ..default()
        })), bevy::light::NotShadowCaster));
}

fn blank_image((width,height): (u32,u32), images: &mut Assets<Image>) -> Handle<Image> {
    let mut image = Image::new_fill(
        Extent3d { width, height, depth_or_array_layers: 1 }, TextureDimension::D2,
        &[0,0,0,0], TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    images.add(image)
}

pub(super) fn hud(commands: &mut Commands, parent: Entity, images: &mut Assets<Image>) -> Handle<Image> {
    let image = blank_image(EXAM_SIZE, images);
    commands.spawn((ChildOf(parent), Screen { display: Display::Hud, image: image.clone(), last: None, vitals: None }));
    image
}

pub(super) fn screen(
    commands: &mut Commands, parent: Entity, display: Display, transform: Transform, size: Vec2,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>,
) -> Handle<Image> {
    let (width, height) = match display {
        Display::Xray => FILM_SIZE, Display::Vitals | Display::Hud => EXAM_SIZE,
        Display::Signal | Display::Status => CART_SIZE, Display::Mark(_) => (64,48),
    };
    let image = blank_image((width,height),images);
    let mark = matches!(display, Display::Mark(_));
    let mut node = commands.spawn((ChildOf(parent), Screen { display, image: image.clone(), last: None, vitals: None },
        Mesh3d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(image.clone()), unlit: true,
            alpha_mode: if mark { AlphaMode::Mask(0.5) } else { AlphaMode::Opaque },
            ..default()
        })), transform, bevy::light::NotShadowCaster));
    if mark { node.insert(Visibility::Hidden); }
    if matches!(display, Display::Signal | Display::Status) {
        node.insert(Name::new("Monitor"));
    }
    image
}

pub(super) fn spawn_marks(commands: &mut Commands, parent: Entity, meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    for zone in exam::ZONES {
        screen(commands, parent, Display::Mark(zone), Transform::default(), vec2(0.268, 0.136),
            meshes, materials, images);
    }
}

#[derive(Resource)]
pub(super) struct Buffer(Vec<u8>);

impl Default for Buffer {
    fn default() -> Self { Self(vec![0; (FILM_SIZE.0*FILM_SIZE.1*4) as usize]) }
}

pub(super) fn refresh(work: Res<Workspace>, rig: Res<Rig>, time: Res<Time>,
    mut screens: Query<&mut Screen>, mut signs: Query<&mut Visibility, With<RoomSign>>,
    mut images: ResMut<Assets<Image>>, mut buffer: ResMut<Buffer>) {
    let hide_sign = rig.room==Room3d::Exam && rig.station==Station::Monitor;
    for mut sign in &mut signs {
        sign.set_if_neq(if hide_sign { Visibility::Hidden } else { Visibility::Inherited });
    }
    if rig.room==Room3d::Office { return; }
    let case = &work.case;
    let tick = (time.elapsed_secs_f64()*LIVE_HZ) as u32;
    let distant = !rig.zoomed();
    let mut stamp = Stamp {
        seed: case.record.seed, action: case.action(), zone: case.zone(),
        step: case.record.steps_done, distant, phase: tick % 48,
        fill: (case.progress*52.).round() as i32, offset: 0,
    };
    if case.done() { stamp.fill = 52; }
    else { stamp.offset = (case.display_target(work.bench.held())*240.).round() as i32; }
    for mut screen in &mut screens {
        let display = screen.display;
        let vitals = matches!(display, Display::Vitals | Display::Hud);
        if matches!(display, Display::Hud) && rig.station != Station::Patient { continue; }
        if vitals != (rig.room == Room3d::Exam) { continue; }
        let mut f = stamp;
        f.distant = match display {
            Display::Xray => rig.station != Station::Diagnostics,
            Display::Signal | Display::Status | Display::Vitals => rig.station != Station::Monitor,
            _ => false,
        };
        // Hold the most recent instrument sample within each 100ms tick.
        // Changes to the patient or signed plan bypass the sample clock.
        if !matches!(display, Display::Mark(_) | Display::Xray)
            && screen.last.is_some_and(|last| last.phase==f.phase && last.seed==f.seed
                && last.step==f.step && last.zone==f.zone && last.action==f.action
                && last.distant==f.distant) && (!vitals || screen.vitals==Some(case.exam.vitals)) {
            continue;
        }
        match display {
            Display::Mark(zone) => {
                f.phase = if case.action()==Heat && !case.done() && zone==case.zone() {
                    ((tick as f32 * 0.5).sin()*3.+3.) as u32
                } else { 0 };
                f.distant = false;
                if zone != case.zone() { f.fill = 0; f.offset = 0; }
            }
            Display::Xray => { f.fill = 0; f.offset = 0; f.phase = 0; }
            Display::Vitals | Display::Hud => { f.fill = 0; f.offset = 0; }
            Display::Signal => { f.fill = 0; f.offset = 0; }
            Display::Status => {}
        }
        let unchanged = screen.last == Some(f) && (!vitals || screen.vitals == Some(case.exam.vitals));
        if unchanged { continue; }
        let Some(image) = images.get(&screen.image) else { continue };
        let Some(current) = image.data.as_deref() else { continue };
        let pixels = &mut buffer.0[..current.len()];
        let mut canvas = Canvas(pixels, image.size().x as i32);
        match display {
            Display::Vitals | Display::Hud => canvas.exam(case,f),
            Display::Xray => canvas.film(case,f),
            Display::Signal => canvas.cart(case,f,true),
            Display::Status => canvas.cart(case,f,false),
            Display::Mark(zone) => canvas.mark(case,f,zone),
        }
        if vitals { screen.bypass_change_detection().vitals = Some(case.exam.vitals); }
        screen.bypass_change_detection().last = Some(f);
        if current == pixels { continue; }
        screen.set_changed();
        images.get_mut(&screen.image).unwrap().data.as_mut().unwrap().copy_from_slice(pixels);
    }
}
