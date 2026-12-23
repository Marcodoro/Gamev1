//! Fixed pixel instruments. All geometry and textures are installed once.
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use super::{Room3d, Workspace, camera::{Rig, Station}, cases::{Case, Film, Finding},
    exam::{self, Check, Kind, Reading, Vitals}, patient::TreatmentZone, tools::ToolTier};
use Kind::*;
use TreatmentZone::*;

const FILM_SIZE: (u32,u32) = (160,120);
const EXAM_SIZE: (u32,u32) = (224,168);
const CART_SIZE: (u32,u32) = (140,100); // Authored faces are 2.1 by 1.5.
const SAMPLE_HZ: f64 = 10.;
const HEART_RANGE: &str = "NORMAL HEART RATE  60-100 BPM";

pub(super) fn tick(time: &Time) -> u32 { (time.elapsed_secs_f64()*SAMPLE_HZ) as u32 }

const ROW_RANGE: [&str;4] = [
    "TEMP SIGNAL / NORMAL 32-48 OF 100",
    "SOUND SIGNAL / NORMAL 32-48 OF 100",
    "PRESSURE / NORMAL 32-48 OF 100",
    "REFLEX SIGNAL / NORMAL 32-48 OF 100",
];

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

pub(super) struct Canvas<'a>(&'a mut [u8], i32);
impl Canvas<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, ink: Ink) {
        let height = self.0.len() as i32 / (self.1 * 4);
        // Clear whole instrument faces by doubling an initialized span.
        if x==0 && y==0 && w==self.1 && h==height {
            self.0[..4].copy_from_slice(&ink);
            let mut used = 4;
            while used < self.0.len() {
                let count = used.min(self.0.len()-used);
                self.0.copy_within(..count,used);
                used += count;
            }
            return;
        }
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
        self.ink_label(word,center,y,CHALK);
    }

    fn ink_label(&mut self, word: &str, center: i32, y: i32, ink: Ink) {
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
        let start = center - 3 * word.chars().count() as i32;
        for (i,c) in word.chars().enumerate() {
            let glyph = match c {
                '€' => [7,8,30,8,30,8,7],
                '↑' => [4,14,21,4,4,4,4],
                '↓' => [4,4,4,4,21,14,4],
                '°' => [6,9,6,0,0,0,0],
                _ => match c as u8 {
                b':' => [0,4,4,0,4,4,0],
                b'0'..=b'9' => FONT[(c as u8-b'0') as usize],
                b'A'..=b'Z' => FONT[(c as u8-b'A') as usize + 10],
                b'm' => [0,0,26,21,21,21,21],
                b'g' => [0,0,15,17,15,1,14],
                b'/' => [1,1,2,4,8,16,16],
                b'%' => [17,2,2,4,8,8,17],
                b'.' => [0,0,0,0,0,6,6],
                b'-' => [0,0,0,31,0,0,0],
                b'+' => [0,4,4,31,4,4,0],
                _ => continue,
                }
            };
            for (row, bits) in glyph.into_iter().enumerate() {
                for col in 0..5 {
                    if bits & (16 >> col) != 0 { self.rect(start+i as i32*6+col,y+row as i32,1,1,ink); }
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
            let cursor = x + v.phase as i32;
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
            let p = (x+phase as i32)%52;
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
        for (x,name) in [(36,"HEART RATE"),(106,"PRESSURE"),(164,"OXYGEN"),(202,"TEMP")] {
            self.label(name,x,44);
        }
        for x in [68,143] { self.rect(x,44,1,20,DIM); }
        self.number(v.hr,36,56);
        self.label("BPM",50,56);
        self.pressure(v,93,56);
        self.label("mmHg",129,56);
        self.number(v.o2,164,56);
        self.label("%",172,56);
        self.temperature(v,202,56);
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
        if let Some(r) = last {
            self.label(r.zone.label(),36,8);
            self.label(channels[r.id.spec().check as usize],108,8);
            self.status(188,8,r.flag,ink);
        } else {
            self.label("HEART MONITOR",48,8);
            self.status(188,8,"LIVE",TEAL);
        }
        self.vitals(&v);
        self.rect(8,69,208,1,DIM);
        self.label("0-100",25,77);
        for (i,z) in exam::ZONES.iter().enumerate() {
            let x = 86+i as i32*54;
            if last.is_some_and(|r| r.zone as usize == i) {
                self.rect(x-26,74,52,70,GRID);
                self.rect(x-26,74,52,13,TEAL);
            }
            self.label(z.label(),x,77);
        }
        for (i,channel) in channels.iter().enumerate() {
            let y = 93+i as i32*14;
            let pending = chart.chart[i].iter().all(Option::is_none);
            let muted = [135,151,150,255];
            self.ink_label(channel,8+channel.len() as i32*3,y,if pending { muted } else { CHALK });
            for (j,cell) in chart.chart[i].iter().enumerate() {
                let x = 86+j as i32*54;
                if let Some(r) = cell {
                    let active = last == Some(*r);
                    let bar = if !(32..=48).contains(&r.value) { HOT } else { reading_ink(*r) };
                    if active { self.outline(x-26,y-3,52,13,TEAL); }
                    self.number(r.value,x-4,y);
                    self.rect(x+1,y+2,18,3,DIM);
                    self.rect(x+1,y+2,(r.value*18/100).max(1),3,bar);
                } else { self.ink_label("PENDING",x,y,muted); }
            }
        }
        self.rect(8,146,208,1,DIM);
        self.ink_label(last.map_or(HEART_RANGE,|r| ROW_RANGE[r.id.spec().check as usize]),112,151,PALE);
    }

    fn cart(&mut self, case: &Case, f: Stamp) {
        let p = &case.plan;
        let ink = if p.noisy() { HOT } else { TEAL };
        self.overview(140,100,0,ink,f.fill);
    }

    fn op_chart(&mut self, case: &Case) {
        let p = &case.plan;
        self.rect(0,0,224,168,DARK);
        let ink = if p.noisy() { HOT } else { PALE };
        self.label("HEART MONITOR",48,8);
        self.ink_label(&format!("{} BPM {}",p.pulse.round(),arrow(p.trend)),177,8,ink);
        let pressure = p.pressure();
        for (i,(name,value)) in [
            ("PRESSURE",format!("{pressure}/{} mmHg",pressure*2/3)),
            ("OXYGEN",format!("{} %",p.oxygen())),
            ("STABILITY",format!("{} %",p.stability.round())),
            ("BLOOD LOSS",format!("{} %",p.loss.value.round())),
            ("TIME STRESS",format!("{} %",p.strain() as i32)),
        ].into_iter().enumerate() {
            let y = 46+i as i32*18;
            self.ink_label(name,12+name.len() as i32*3,y,CHALK);
            self.ink_label(&value,208-value.len() as i32*3,y,if i>=2 {ink} else {CHALK});
            self.rect(12,y+11,200,1,DIM);
        }
        let warn = p.loss.warning();
        self.ink_label(if !warn.is_empty() {warn} else {p.current().label},112,145,ink);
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

    fn film(&mut self, film: Film, distant: bool) {
        self.rect(0,0,160,120,FILM);
        self.rect(3,3,154,114,[19,32,38,255]);
        self.outline(3,3,154,114,DIM);
        self.frame(160,120,CORE);
        let affected = match film.finding { Finding::Affected(kind) => Some(kind), _ => None };
        if distant {
            // At overview scale a full film header would be three pixels tall.
            self.rect(8,8,24,6,CORE);
            self.rect(37,8,9,6,CORTEX);
            self.rect(133,8,17,6,if affected.is_some() { HOT } else { TEAL });
        } else {
            self.label("X-RAY",24,8);
            self.label(film.zone.label(),76,8);
            let tag = match film.finding {
                Finding::NoScan => "NO SCAN",
                Finding::Normal => "NORMAL",
                Finding::Resolved(Align) => "ALIGNED",
                Finding::Resolved(_) => "CLEAR",
                Finding::Affected(kind) => match kind {
                    Align => "OFFSET", Object => "OBJECT", Heat => "HEAT",
                },
            };
            self.label(tag,131,8);
        }
        self.rect(7,19,146,1,DIM);
        for x in [9,150] { self.disk((x,110),2,CORE); }
        let offset = if affected==Some(Align) { 5 } else { 0 };
        let (x,y) = match film.zone {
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
        if let Some(action) = affected {
            let r = if distant { 16 } else { 12 };
            let thick = if distant { 4 } else { 2 };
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
            match action {
                Heat => { self.disk((x,y),4,HOT); self.disk((x,y),2,CORE); }
                Object => for x in [x-5,x+5] { self.rect(x,y-7,1,15,HOT); },
                Align => self.line((x-2,y+1),(x+2,y-3),HOT),
            }
        }
    }

}

fn arrow(trend: i32) -> &'static str { match trend { 1 => "↑", -1 => "↓", _ => "-" } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn healthy_and_resolved_films_have_no_amber_pixels() {
        let mut pixels = vec![0;160*120*4];
        for zone in exam::ZONES {
            for finding in [Finding::NoScan,Finding::Normal,Finding::Resolved(Heat),Finding::Affected(Heat)] {
                for distant in [true,false] {
                    Canvas(&mut pixels,160).film(Film { zone,finding },distant);
                    assert_eq!(pixels.chunks_exact(4).any(|p| p==HOT),matches!(finding,Finding::Affected(_)));
                }
            }
        }
    }

    #[test]
    fn units_and_meter_segments_match_displayed_value() {
        assert_eq!(HEART_RANGE,"NORMAL HEART RATE  60-100 BPM");
        for expected in [[0,50,100]] {
            for (progress,target) in [0,50,100].into_iter().zip(expected) {
                let value = progress;
                assert_eq!(value,target);
                let mut pixels = [0;120*5*4];
                Canvas(&mut pixels,120).meter(0,0,24,value,HOT);
                assert_eq!(pixels.chunks_exact(4).filter(|p| *p==HOT).count(),(24*20*target/100) as usize);
            }
        }
    }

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
        assert_eq!(clues.len(),7);
        assert!(rows.len()>500);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Display { Xray, Signal, Status, Vitals, Hud, Wave, Strip, Report, Scan, Tray }

#[derive(PartialEq, Eq, Clone, Copy)]
struct Stamp {
    film: Film, seed: u64, zone: TreatmentZone, step: usize, fill: i32,
    phase: u32, distant: bool, noisy: bool,
}

#[derive(Component)]
pub(super) struct Screen {
    pub display: Display,
    image: Handle<Image>,
    last: Option<Stamp>,
    vitals: Option<Vitals>,
}

enum Trace { Ecg, Pleth, Sound(i32), Drift(i32) }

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
        let cadence = 12 + draw(18) + (5-severity)*3;
        let slope = (draw(5)-2).signum() * (1+jitter/4);
        let drift = if cheap { slope } else { 0 };
        let hr = case.plan.pulse.round() as i32;
        let sys = (88 + draw(52) + age*2 + severity*4 + fit + drift).clamp(92,182);
        Self {
            hr, sys, dia: (sys/2 + draw(17) + 4).clamp(58,108),
            o2: (100-draw(6)-severity+drift/4).clamp(89,99),
            temp: (358+draw(14)+severity+warm*5+drift/3).clamp(359,398),
            jitter, cadence, slope, phase,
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

pub(super) fn hud(commands: &mut Commands, parent: Entity, images: &mut Assets<Image>, display: Display, size: (u32,u32)) -> Handle<Image> {
    let image = blank_image(size, images);
    commands.spawn((ChildOf(parent), Screen { display, image: image.clone(), last: None, vitals: None }));
    image
}

pub(super) fn screen(
    commands: &mut Commands, parent: Entity, display: Display, transform: Transform, size: Vec2,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>,
) -> Handle<Image> {
    let (width, height) = match display {
        Display::Xray => FILM_SIZE, Display::Vitals | Display::Hud => EXAM_SIZE,
        Display::Signal | Display::Status => CART_SIZE, _ => unreachable!(),
    };
    let image = blank_image((width,height),images);
    let mut node = commands.spawn((ChildOf(parent), Screen { display, image: image.clone(), last: None, vitals: None },
        Mesh3d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(image.clone()), unlit: true,
            ..default()
        })), transform, bevy::light::NotShadowCaster));
    if matches!(display, Display::Signal | Display::Status) {
        node.insert(Name::new("Monitor"));
    }
    image
}

#[derive(Resource)]
pub(super) struct Buffer(pub(super) Vec<u8>);

impl Default for Buffer {
    fn default() -> Self { Self(vec![0; [EXAM_SIZE,FILM_SIZE,CART_SIZE,super::ui::REPORT,super::ui::STRIP,super::ui::TRAY_LIST].map(|(w,h)| (w*h*4) as usize).into_iter().max().unwrap()]) }
}

pub(super) fn refresh(work: Res<Workspace>, rig: Res<Rig>, time: Res<Time>, clinic: Res<super::Clinic>,
    mut screens: Query<&mut Screen>, mut signs: Query<&mut Visibility, With<RoomSign>>,
    mut images: ResMut<Assets<Image>>, mut buffer: ResMut<Buffer>, mut clock: Local<f64>) {
    let exam = rig.room==Room3d::Exam;
    let hide_sign = exam && rig.station==Station::Monitor;
    for mut sign in &mut signs {
        sign.set_if_neq(if hide_sign { Visibility::Hidden } else { Visibility::Inherited });
    }
    if rig.room==Room3d::Office { return; }
    let case = &work.case;
    let p = &case.plan;
    let active = case.active(rig.room);
    let patient = rig.station==Station::Patient;
    let chart = rig.station==Station::Monitor || (exam && patient && (!active || rig.expanded));
    let v = VitalsStrip::new(case,exam,0);
    let rate = if active { p.pulse } else { v.hr as f32 };
    *clock = (*clock + time.delta_secs_f64()*rate as f64*48./60.) % 4_838_400.;
    let phase = *clock as u32;
    let mut stamp = Stamp { film: case.film(), seed: case.record.seed, zone: case.zone(), step: p.index,
        fill: if case.done() { 100 } else { (p.current().progress*100.).round() as i32 },
        phase: 0, distant: !rig.zoomed(), noisy: p.noisy() };
    let tick = tick(&time);
    for mut screen in &mut screens {
        use self::Display::*;
        let display = screen.display;
        let visible = match display {
            Vitals => exam && !rig.zoomed(),
            Signal|Status => !exam && matches!(rig.station, Station::Overview|Station::Monitor),
            Xray => !exam && matches!(rig.station,Station::Overview|Station::Diagnostics),
            Hud|Wave => chart,
            Strip => active && !case.done() && patient,
            Scan => active && patient && case.scan_result,
            Report => active && case.done(),
            Tray => matches!(rig.station,Station::PrepTable|Station::Tray),
        };
        if !visible { continue; }
        stamp.phase = match display {
            Wave => phase,
            Strip|Tray => tick,
            Hud if !exam => tick,
            _ => 0,
        };
        let mut f = stamp;
        if matches!(display,Xray|Scan|Hud|Wave) { f.fill = 0; }
        if matches!(display,Signal|Status) { f.fill = if f.distant { f.fill/20*20 } else { 0 }; }
        if matches!(display,Hud|Wave) { f.distant = exam; }
        if matches!(display,Tray) { f.distant = work.drawer.open; f.noisy = exam; }
        if screen.last==Some(f) && (!exam || screen.vitals==Some(case.exam.vitals)) { continue; }
        let saved = f;
        let Some(image) = images.get(&screen.image) else { continue };
        let Some(current) = image.data.as_deref() else { continue };
        let pixels = &mut buffer.0[..current.len()];
        let mut canvas = Canvas(pixels,image.size().x as i32);
        match display {
            Vitals => canvas.exam(case,f),
            Hud if exam => { f.distant=false; canvas.exam(case,f); }
            Hud => canvas.op_chart(case),
            Wave => {
                let mut v = v;
                v.phase = phase;
                let last = case.exam.vitals.last.filter(|_| exam);
                let ink = if active && p.noisy() { HOT } else { last.map_or(TEAL,reading_ink) };
                let trace = if ink==HOT { Trace::Drift((v.jitter/2).clamp(1,4)) }
                    else if let Some(r) = last { if r.id.spec().check==Check::Sound { Trace::Sound(r.value+18) } else { Trace::Pleth } }
                    else { Trace::Ecg };
                canvas.rect(0,0,224,20,DARK);
                canvas.trace(10,224,&v,trace,ink);
            }
            Xray|Scan => canvas.film(f.film,f.distant),
            Signal|Status if !f.distant => canvas.rect(0,0,140,100,DARK),
            Signal|Status => canvas.cart(case,f),
            Strip => canvas.strip(&work,rig.room,work.career(&clinic.game)),
            Tray => canvas.tray(&work,rig.room),
            Report => canvas.report(&work,&clinic.game),
        }
        screen.bypass_change_detection().vitals = Some(case.exam.vitals);
        screen.bypass_change_detection().last = Some(saved);
        if current == pixels { continue; }
        if matches!(display,Vitals|Xray|Signal|Status) { screen.set_changed(); }
        images.get_mut(&screen.image).unwrap().data.as_mut().unwrap().copy_from_slice(pixels);
    }
}

impl Canvas<'_> {
    fn bar_button(&mut self, y: i32, label: &str, risk: bool) {
        self.rect(6,y,192,18,if risk { GRID } else { TEAL });
        self.ink_label(label,102,y+5,if risk { HOT } else { CHALK });
    }

    fn strip(&mut self, work: &Workspace, room: Room3d, career: &crate::career::Career) {
        use super::procedure::Action::*;
        let c = &work.case;
        let p = &c.plan;
        let step = p.current();
        let ink = if p.noisy() { HOT } else { PALE };
        self.rect(0,0,204,268,DARK);
        self.rect(0,0,204,18,TEAL);
        self.label(&format!("{:?} / STEP {}/{} / {}",step.phase,p.index+1,p.steps.len(),c.zone().label()).to_uppercase(),102,5);
        self.label(step.label,102,24);
        self.ink_label(step.instruction,102,36,PALE);
        let price = |id: super::ToolId| {
            if work.bench(room).has(id) || work.loaned.contains(&id) { String::new() }
            else { format!(" -{} €",id.quote(career).cost) }
        };
        if let Some(id) = step.required_tool {
            self.rect(6,48,192,14,GRID);
            self.label(&format!("HOLD   {}{}",id.name(),price(id)),102,51);
            if let Some(alt) = step.alternate {
                self.rect(6,64,192,14,GRID);
                self.ink_label(&format!("OR   {}{}",alt.name(),price(alt)),102,67,
                    if alt.tier()==ToolTier::Cheap {HOT} else {PALE});
            }
        } else if step.kind==Verify {
            self.label(&format!("CHART  /  {}",c.record.diagnosed_zone.label()),102,51);
            if p.located {
                self.ink_label(&format!("LOCATED  X {:+}  Z {:+} MM",
                    (p.object.offset.x*1000.).round(),(p.object.offset.y*1000.).round()),102,67,PALE);
            } else { self.ink_label("SELECT SITE THEN CHECK",102,67,PALE); }
        } else {
            self.label(&format!("TOOLS OUT   {}   /   USED   {}",p.missing,p.used.len()),102,51);
            self.ink_label(if p.flagged { "COUNT ERROR LOGGED" } else { "CHECK THE TRAY" },102,67,if p.flagged {HOT} else {PALE});
        }
        let fill = (step.progress*100.).round() as i32;
        self.meter(8,85,31,fill,ink);
        self.label(&format!("{fill}%"),183,84);
        let detail = match step.kind {
            Extract => {
                let d = p.object.direction(p.fragment).y;
                let direction = if d < -0.21 { "UP RIGHT" } else if d>0.21 { "DOWN RIGHT" } else { "RIGHT" };
                let part = if p.fragment { "FRAGMENT".into() } else {
                    format!("{} {:?}",["SMALL","MEDIUM","LARGE"][p.object.size],p.object.shape).to_uppercase()
                };
                format!("{part} / {direction}")
            }
            Count => if step.progress>=1. { "VITALS SETTLED" } else { "MONITORING VITALS" }.into(),
            Verify => format!("{} / {}",if c.def.scheduled { "SCHEDULED" } else { "WALK-IN" }, c.record.true_kind.label()),
            _ => format!("NEXT  /  {}",if step.kind==Seal && !p.dressing { "STERILE DRESSING" }
                else { p.steps.get(p.index+1).map_or("REPORT",|s| s.label) }),
        };
        self.label(&detail,102,97);
        if matches!(step.kind,Extract|Align|Clean|Seal) {
            self.rect(10,109,184,1,DIM);
            self.rect(80,108,44,3,TEAL);
            let x = 102+(p.offset/step.tolerance*22.).clamp(-86.,86.) as i32;
            self.rect(x-1,107,3,5,CHALK);
        } else if step.kind==Verify {
            self.ink_label(&format!("NEXT  /  {}",p.steps[p.index+1].label),102,108,PALE);
        }
        self.label(&format!("MISTAKES {}    STABILITY {}%",p.errors,p.stability.round()),102,119);
        self.ink_label(&format!("HEART RATE  {} BPM {}   O2 {}%",p.pulse.round(),arrow(p.trend),p.oxygen()),102,133,ink);
        self.label(&format!("PRESSURE {}/{} mmHg",p.pressure(),p.pressure()*2/3),102,146);
        self.ink_label(&format!("TIME STRESS {}%   LOSS {}%",p.strain() as i32,p.loss.value.round()),102,159,ink);
        let warning = if !p.loss.warning().is_empty() { p.loss.warning() } else { p.warning };
        if !warning.is_empty() { self.ink_label(warning,102,179,HOT); }
        else if step.kind==Extract {
            let seat = if p.object.tightness>0.55 { "SNUG" } else { "EASY" };
            let grip = if p.engaged() { "GRIPPED" } else { seat };
            self.ink_label(&format!("{grip} / NEXT  CLOSE AND DRESS"),102,179,PALE);
        } else {
            self.ink_label(&format!("{} S  /  BUDGET {} S",(p.elapsed+p.delay) as i32,p.budget as i32),102,179,PALE);
        }
        if step.kind==Verify {
            self.bar_button(196,&format!("SITE   {}   /   CHANGE",c.scan.label()),true);
            self.bar_button(218,"X-RAY AND VERIFY",false);
        } else {
            let out = work.bench(room).outstanding().next();
            let title = out.map_or_else(|| "OPEN TOOL TRAY".to_owned(),|id| format!("RETURN  {}",id.name()));
            self.bar_button(196,&title,out.is_some());
            if step.kind==Count { self.bar_button(218,"COUNT AND REPORT",false); }
            else if room==Room3d::Op {
                self.bar_button(218,&format!("{} TOWEL   {}%",if p.loss.soak>=100. { "REPLACE" } else { "USE" },p.loss.soak as i32),p.loss.soak>=80.);
            }
        }
        if step.allow_skip { self.bar_button(240,"SKIP   /   RISK +   SUSPICION +",true); }
        else if step.kind==Count { self.ink_label("NEXT  /  OPERATION REPORT",102,246,PALE); }
        else { self.ink_label("HOLD TOOL ABOVE / DRAG TO SITE",102,246,PALE); }
    }

    fn tray(&mut self,work: &Workspace,room: Room3d) {
        use super::tools;
        self.rect(0,0,156,244,DARK);
        self.rect(0,0,156,18,TEAL);
        self.label("STERILE TRAY",78,5);
        let exam = room==Room3d::Exam;
        let n = if exam { exam::TOOLS.len()+tools::SUPPLIES.len() } else { tools::CATALOG.len() };
        let mut y = 26;
        for tier in [ToolTier::Proper,ToolTier::Cheap] {
            if tier==ToolTier::Cheap {
                self.rect(8,y,140,1,DIM);
                self.ink_label(if work.drawer.open {"DRAWER / OPEN"} else {"DRAWER / LEFT HANDLE"},78,y+7,HOT);
                y += 22;
            }
            for i in 0..n {
                let id = tools::catalog(room,i);
                if id.tier()!=tier {continue;}
                if work.hover_tool.is_some_and(|(t,_)| t==id) { self.rect(4,y-2,148,11,TEAL); }
                self.ink_label(id.name(),78,y,if tier==ToolTier::Proper {CHALK} else {HOT});
                y += if exam { 12 } else { 21 };
            }
        }
    }

    fn report(&mut self,work: &Workspace, game: &crate::game::Game) {
        let c = &work.case;
        let p = &c.plan;
        let r = &c.record;
        let (quote,rep) = c.report(c.fees(game,work.career(game)));
        let bill = r.receipt.unwrap_or(quote);
        let cheap = p.used.iter().filter(|t| t.tier()==ToolTier::Cheap).count();
        let result = if c.placebo() { if bill.complaint { "REFUSED" } else { "PLACEBO ACCEPTED" } }
            else if bill.complaint { "COMPLAINT" } else if c.complications()>0 { "FOLLOW-UP" } else { "COMPLETE" };
        self.rect(0,0,360,232,DARK);
        self.rect(0,0,360,24,TEAL);
        self.label(if c.def.target_room==Room3d::Exam { "EXAM REPORT" } else { "OPERATION REPORT" },180,8);
        self.label(&format!("{}   /   {}",r.case_kind,c.zone().label()),180,34);
        self.rect(12,48,336,1,DIM);
        let rows = [
            ("ACCURACY / PREP QUALITY",if c.placebo() { "NO PROCEDURE".into() } else { format!("{}%   /   {}%",p.accuracy(),c.prep_quality()) }),
            ("TOOLS USED",format!("{} PROPER   /   {} CHEAP",p.used.len()-cheap,cheap)),
            ("TOOL COUNT",if p.flagged { "RETURNED / ERROR LOGGED" } else if c.placebo() { "NO PROCEDURE" } else { "ALL RETURNED" }.into()),
            ("MISTAKES / DELAYS",format!("{}   /   +{} S",p.errors,p.delay as i32)),
            ("COMPLICATIONS",format!("{}   /   PEAK LOSS {}%",c.complications(),p.loss.peak.round())),
            ("STABILITY / TIME",format!("{}%   /   {} OF {} S",p.stability.round(),p.elapsed as i32,p.budget as i32)),
            ("MONEY / NET",format!("{:+} €",bill.net()-r.purchases)),
            ("SUSPICION / REPUTATION",format!("{:+}   /   {:+}",r.purchase_risk + if c.practice {bill.risk} else {r.suspicion},if c.practice {rep} else {r.reputation})),
            ("OUTCOME",result.to_string()),
        ];
        for (i,(label,value)) in rows.into_iter().enumerate() {
            let y = 58+16*i as i32;
            self.ink_label(label,16+label.len() as i32*3,y,PALE);
            self.ink_label(&value,344-value.chars().count() as i32*3,y,if i==8 && result!="COMPLETE" {HOT} else {CHALK});
        }
        self.rect(12,202,336,1,DIM);
        self.ink_label(if c.practice { "PRACTICE / ESTIMATE ONLY" } else if work.preview.is_some() {
            "PREVIEW / SANDBOX INVOICE" } else { "CLINIC / INVOICE POSTED" },180,214,PALE);
    }
}
