//! Fixed pixel instruments. All geometry and textures are installed once.
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use super::{Room3d, Workspace, camera::{Rig, Station}, cases::Case,
    exam::{self, Check, Kind, Reading, Vitals}, patient::TreatmentZone, tools::ToolTier};
use Kind::*;
use TreatmentZone::*;

const FILM_SIZE: (u32,u32) = (160,120);
const EXAM_SIZE: (u32,u32) = (224,168);
const CART_SIZE: (u32,u32) = (140,100); // Authored faces are 2.1 by 1.5.
const LIVE_HZ: f64 = 10.;

type Ink = [u8; 4];
const TEAL: Ink = [42,105,91,255];
const PALE: Ink = [162,213,201,255];
const HOT: Ink = [201,139,50,255];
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
                b'm' => [0,0,26,21,21,21,21],
                b'g' => [0,0,15,17,15,1,14],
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

    fn trace(&mut self, y: i32, width: i32, v: &VitalsStrip, kind: Trace, ink: Ink) {
        for x in (4..width-4).step_by(8) { self.rect(x,y-8,1,18,GRID); }
        for dy in [-6,0,6] { self.rect(4,y+dy,width-8,1,GRID); }
        let mut last = (4,y);
        for x in 5..width-6 {
            let cursor = x + v.phase as i32*3;
            let t = cursor % 48;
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
                Trace::Drift(gain) => {
                    let spike = if cursor % v.cadence < 2 { -7 } else { 0 };
                    pulse/2 + noise*gain/6 + spike + (t-24)*v.slope/24
                },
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
        let mid = h/2-6;
        let mut prev = (6,mid);
        for x in 6..w-10 {
            let p = (x+phase as i32*3)%52;
            let v = match p { 8..=15 => (8-p)*3, 16..=21 => (p-16)*6-18,
                22..=27 => (28-p)*2, 30..=42 => (36-p).abs()-6, _ => 0 };
            let next = (x,mid+v*h/80);
            for dy in (0..h/16).step_by(2) {
                self.line((prev.0,prev.1+dy),(x,next.1+dy),ink);
            }
            prev = next;
        }
        let bw = (w-12)/5;
        for i in 0..5 {
            self.rect(6+i*bw,h-h/5,bw-4,h/7,if i*20 >= value { DIM } else if i==0 { CHALK } else { ink });
        }
    }

    fn vitals(&mut self, v: &VitalsStrip) {
        for (x,name) in [(38,"HEART RATE"),(103,"PRESSURE"),(158,"OXYGEN"),(201,"TEMP")] {
            self.label(name,x,44);
        }
        for x in [72,134,181] { self.rect(x,44,1,20,DIM); }
        self.number(v.hr,36,57);
        self.label("BPM",50,57);
        self.pressure(v,103,57);
        self.number(v.o2,160,57);
        self.label("%",168,57);
        self.temperature(v,201,57);
    }

    fn pressure(&mut self, v: &VitalsStrip, x: i32, y: i32) {
        self.number(v.sys,x-3,y);
        self.label("/",x,y);
        self.number(v.dia,x+if v.dia>=100 { 21 } else { 15 },y);
    }

    fn temperature(&mut self, v: &VitalsStrip, x: i32, y: i32) {
        self.number(v.temp/10,x-6,y);
        self.label(".",x-3,y);
        self.number(v.temp%10,x+6,y);
        self.outline(x+7,y,3,3,CHALK);
        self.label("C",x+15,y);
    }

    fn exam(&mut self, case: &Case, f: Stamp) {
        let chart = &case.exam.vitals;
        let last = chart.last;
        let ink = last.map_or(TEAL,reading_ink);
        let v = VitalsStrip::new(case,true,f.phase);
        if f.distant { return self.overview(224,168,v.phase,ink,v.hr); }
        self.rect(0,0,224,168,DARK);
        self.frame(224,168,DIM);
        let channels = ["TEMP","SOUND","PRESSURE","REFLEX"];
        let trace = if let Some(r) = last {
            self.label(r.zone.label(),36,8);
            self.label(channels[r.id.spec().check as usize],108,8);
            self.status(188,8,r.flag,ink);
            if ink == HOT { Trace::Drift(v.jitter + if r.flag=="NOISE" { 6 } else { 0 }) }
            else if r.id.spec().check == Check::Sound { Trace::Sound(r.value+18) }
            else { Trace::Pleth }
        } else {
            self.label("HEART MONITOR",48,8);
            self.status(188,8,"LIVE",TEAL);
            Trace::Ecg
        };
        self.trace(29,224,&v,trace,ink);
        self.vitals(&v);
        self.rect(8,75,208,1,DIM);
        self.label("mmHg",103,66);
        for (i,z) in exam::ZONES.iter().enumerate() {
            let x = 86+i as i32*54;
            if last.is_some_and(|r| r.zone as usize == i) {
                self.rect(x-26,79,52,75,GRID);
                self.rect(x-26,79,52,13,TEAL);
            }
            self.label(z.label(),x,82);
        }
        for (i,channel) in channels.iter().enumerate() {
            let y = 98+i as i32*15;
            self.label(channel,8+channel.len() as i32*3,y);
            for (j,cell) in chart.chart[i].iter().enumerate() {
                let x = 86+j as i32*54;
                if let Some(r) = cell {
                    let active = last == Some(*r);
                    let bar = if !(32..=48).contains(&r.value) { HOT } else { reading_ink(*r) };
                    if active { self.outline(x-26,y-3,52,13,TEAL); }
                    self.number(r.value,x-4,y);
                    self.rect(x+1,y+2,18,3,DIM);
                    self.rect(x+1,y+2,(r.value*18/100).max(1),3,bar);
                } else { self.rect(x-8,y+3,16,1,DIM); }
            }
        }
        self.label("NORMAL RANGE  32-48",112,157);
    }

    fn cart(&mut self, case: &Case, f: Stamp, telemetry: bool) {
        let v = VitalsStrip::new(case,false,f.phase);
        let progress = f.fill*100/52;
        let hot = f.action==Heat && progress < 80;
        let noisy = case.record.decisions.path == super::chart::Path::Cheap || f.noisy;
        let ink = if noisy || (!telemetry && hot) { HOT } else { TEAL };
        if f.distant { return self.overview(140,100,v.phase,ink,if telemetry { v.hr } else { progress.max(20) }); }
        self.rect(0,0,140,100,DARK);
        self.frame(140,100,DIM);
        if telemetry {
            self.label("HEART RATE",38,8);
            self.number(v.hr,106,8);
            self.label("BPM",122,8);
            let trace = if noisy { Trace::Drift(v.jitter+3) } else { Trace::Ecg };
            self.trace(29,140,&v,trace,ink);
            self.label("PRESSURE",32,44);
            self.pressure(&v,84,44);
            self.label("mmHg",121,44);
            self.label("OXYGEN",26,58);
            self.number(v.o2,119,58);
            self.label("%",127,58);
            self.label("TEMP",20,72);
            self.temperature(&v,114,72);
            self.rect(8,83,124,1,DIM);
            self.label("ZONE",22,88);
            self.label(f.zone.label(),104,88);
        } else {
            let status = if case.placebo() { "FILED" } else if case.done() { "DONE" }
                else if hot { "HOT" } else if f.fill==0 { "READY" } else { "LOCKED" };
            self.label(if case.placebo() { "PLACEBO" } else { f.action.label() },32,8);
            self.status(108,8,status,ink);
            let trace = match f.action { Heat => Trace::Cooling(progress), Scan => Trace::Sound(64+progress/4),
                Align => Trace::Pleth, Seam => Trace::Ecg };
            self.trace(29,140,&v,if noisy { Trace::Drift(v.jitter+3) } else { trace },ink);
            let name = match f.action { Align => "OFFSET", Seam => "CLOSURE", Scan => "ECHO LOCK", Heat => "HEAT" };
            self.label(if case.placebo() { "FILE" } else { name },36,45);
            let remaining = matches!(f.action,Align | Heat) && !case.placebo();
            self.number(if remaining {100-progress} else {progress},120,45);
            self.label("%",126,45);
            self.meter(10,58,24,progress,ink);
            if !case.done() && f.action==Scan { self.rect(70+f.offset*2,56,2,9,CHALK); }
            self.label("STEP",22,72);
            for i in 0..case.record.steps_total as i32 {
                self.rect(88+i*24,72,20,7,if i < f.step as i32 { TEAL } else { DIM });
            }
            self.rect(8,83,124,1,DIM);
            self.label(f.zone.label(),32,88);
            self.label(if case.done() { "CLOSED" } else { "ACTIVE" },108,88);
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
        let treated = case.done() && !case.placebo();
        if f.distant {
            // At overview scale a full film header would be three pixels tall.
            self.rect(8,8,24,6,CORE);
            self.rect(37,8,9,6,CORTEX);
            self.rect(133,8,17,6,if treated { TEAL } else { HOT });
        } else {
            self.label("X-RAY",24,8);
            self.label(f.zone.label(),76,8);
            let tag = if case.done() && !case.placebo() { if f.action==Align { "ALIGNED" } else { "CLEAR" } }
                else { match f.action { Align => "OFFSET", Seam => "CUT", Scan => "ECHO", Heat => "HEAT" } };
            self.label(tag,131,8);
        }
        self.rect(7,19,146,1,DIM);
        for x in [9,150] { self.disk((x,110),2,CORE); }
        let offset = if !treated && f.action==Align { 5 } else { 0 };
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
        if !treated {
            let r = if f.distant { 16 } else { 12 };
            let thick = if f.distant { 4 } else { 2 };
            for side in [-1,1] {
                for edge in [-1,1] {
                    let u = x+side*r;
                    let v = y+edge*r;
                    self.rect(if side==1 { u-6 } else { u }, v, 6+thick, thick,HOT);
                    self.rect(u,if edge==1 { v-6 } else { v },thick,6+thick,HOT);
                }
                self.rect(x+side*18-3,y,7,1,CORE);
                self.rect(x,y+side*18-3,1,7,CORE);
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
                self.outline(28,5,9,10,CHALK);
                self.rect(x-2,5,5,10,TEAL);
                self.rect(x,6,1,8,CHALK);
                if x < 23 {
                    for p in (x+4..26).step_by(3) { self.rect(p,9,2,1,CHALK); }
                    self.line((23,7),(25,9),CHALK);
                    self.line((23,11),(25,9),CHALK);
                }
            }
            Seam => {
                self.rect(11,4,stamp.fill*42/52,2,TEAL);
                for y in [3,15] { self.rect(x-1,y,3,2,PALE); }
            }
            Scan => {
                for x in [11,53] {
                    let start = if x == 11 { x } else { x-4 };
                    for y in [4,15] { self.rect(start,y,5,1,CHALK); }
                    self.rect(x,5,1,3,CHALK);
                    self.rect(x,12,1,3,CHALK);
                }
                self.disk((x,10),3,TEAL);
                self.disk((x,10),2,PALE);
                self.disk((x,10),1,[0;4]);
            }
            Heat => {
                let ink = if stamp.fill < 36 { HOT } else { TEAL };
                self.disk((32,10),6,ink);
                self.disk((32,10),4,[0;4]);
                self.rect(31,7,2,6,ink);
                self.rect(29,9,6,2,ink);
                for x in [21,42] {
                    for y in [5,9,13] { self.rect(x,y,2,2,ink); }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patient_baselines_vary_and_stay_in_range() {
        let mut rows = std::collections::BTreeSet::new();
        let mut clues = std::collections::BTreeSet::new();
        for seed in 0..512 {
            let case = Case::first(seed);
            let v = VitalsStrip::new(&case,true,0);
            assert_eq!(v,VitalsStrip::new(&case,true,0));
            assert!((52..=124).contains(&v.hr) && (92..=182).contains(&v.sys));
            assert!((58..=108).contains(&v.dia) && (89..=99).contains(&v.o2));
            assert!((359..=398).contains(&v.temp));
            rows.insert((v.hr,v.sys,v.dia,v.o2,v.temp));
            clues.insert((case.record.true_kind as usize,case.record.true_zone as usize));
        }
        assert_eq!(clues.len(),12);
        assert!(rows.len()>500);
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
    noisy: bool,
    placebo: bool,
}

#[derive(Component)]
pub(super) struct Screen {
    pub display: Display,
    image: Handle<Image>,
    last: Option<Stamp>,
    vitals: Option<Vitals>,
}

enum Trace { Ecg, Pleth, Sound(i32), Drift(i32), Cooling(i32) }

fn reading_ink(r: Reading) -> Ink {
    if r.id.spec().tier != ToolTier::Proper || r.flag=="BAD FIT" { HOT } else { TEAL }
}

// Synthetic telemetry only. After referral the cart follows the signed plan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct VitalsStrip {
    hr: i32, sys: i32, dia: i32, o2: i32, temp: i32,
    phase: u32, jitter: i32, cadence: i32, slope: i32,
}

impl VitalsStrip {
    fn new(case: &Case, exam: bool, phase: u32) -> Self {
        let chart = case.record.chart;
        let mut rng = super::patient::Dice(case.record.seed ^ 0xb403_5726_ce37_16a9);
        let mut draw = |range| (rng.next() % range) as i32;
        let fit: i32 = match case.exam.quirk {
            "BIG ARMS" | "BIG L-ARM" | "BARREL TORSO" => 4, "LANKY" => -4, _ => 0,
        };
        let severity = if !exam && case.done() && !case.placebo() { 0 } else { chart.severity };
        let age = (chart.age-19)/6;
        let warm = i32::from(case.record.true_kind==Heat) * severity;
        let jitter = chart.jitter + fit.abs()/2 + severity;
        let cheap = if exam {
            case.exam.vitals.last.is_some_and(|r| r.id.spec().tier != ToolTier::Proper)
        } else { case.record.decisions.path == super::chart::Path::Cheap };
        let mut noise = super::patient::Dice(case.record.seed.wrapping_add((phase/5) as u64));
        let cadence = 12 + draw(18) + (5-severity)*3;
        let slope = (draw(5)-2).signum() * (1+jitter/4);
        let shift = (noise.next()%9) as i32 - 4;
        let swing = 12 - (phase as i32%48 - 24).abs();
        let drift = if cheap { shift*jitter/4 + swing*slope/5 } else { shift*jitter/14 };
        let hr = (48 + draw(48) + severity*5 + warm*2 + drift).clamp(52,124);
        let sys = (88 + draw(52) + age*2 + severity*4 + fit + drift).clamp(92,182);
        Self {
            hr, sys, dia: (sys/2 + draw(17) + 4).clamp(58,108),
            o2: (100-draw(6)-severity+drift/4).clamp(89,99),
            temp: (358+draw(14)+severity+warm*5+drift/3).clamp(359,398),
            jitter, cadence, slope, phase: (phase*(hr as u32+30)/100 + chart.id)%256,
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

pub(super) fn blank_image((width,height): (u32,u32), images: &mut Assets<Image>) -> Handle<Image> {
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
        Display::Signal | Display::Status => CART_SIZE, Display::Mark(_) => (64,20),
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
        screen(commands, parent, Display::Mark(zone), Transform::default(), vec2(0.267, 0.0834),
            meshes, materials, images);
    }
}

#[derive(Resource)]
pub(super) struct Buffer(Vec<u8>);

impl Default for Buffer {
    fn default() -> Self { Self(vec![0; [EXAM_SIZE,FILM_SIZE,CART_SIZE].map(|(w,h)| (w*h*4) as usize).into_iter().max().unwrap()]) }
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
        step: case.record.steps_done, distant, phase: tick % 240,
        noisy: work.bench.held().is_some_and(|t| t.tier()!=ToolTier::Proper)
            || case.record.decisions.path==super::chart::Path::Cheap,
        placebo: case.placebo(),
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
                && last.distant==f.distant && last.noisy==f.noisy && last.placebo==f.placebo) && (!vitals || screen.vitals==Some(case.exam.vitals)) {
            continue;
        }
        match display {
            Display::Mark(zone) => {
                f.phase = 0;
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
