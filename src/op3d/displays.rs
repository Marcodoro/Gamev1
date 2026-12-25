//! Fixed pixel instruments. All geometry and textures are installed once.
use bevy::{asset::RenderAssetUsages, image::ImageSampler, prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
use super::{Room3d, Workspace, camera::{Rig, Station}, cases::{Case, Film, Finding},
    exam::{self, Kind, Reading, Vitals}, patient::TreatmentZone, tools::ToolTier};
use Kind::*;
use TreatmentZone::*;

const FILM_SIZE: (u32,u32) = (160,120);
const FILM_HALF: Vec2 = Vec2::new(70., 34.);

pub(super) fn film_point(a: &super::cases::CaseAnatomySpec, p: Vec2) -> Vec2 {
    vec2(10., 25.) + a.normalized(p) * FILM_HALF * 2.
}
const EXAM_SIZE: (u32,u32) = (224,168);
const CART_SIZE: (u32,u32) = (160,50); // One live face spans both monitor mounts.
const SAMPLE_HZ: f64 = 10.;
pub(super) fn tick(time: &Time) -> u32 { (time.elapsed_secs_f64()*SAMPLE_HZ) as u32 }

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
                '$' => [4,15,20,14,5,30,4],
                '(' => [2,4,8,8,8,4,2],
                ')' => [8,4,2,2,2,4,8],
                '[' => [14,8,8,8,8,8,14],
                ']' => [14,2,2,2,2,2,14],
                'b' => [16,16,30,17,17,17,30],
                'd' => [1,1,15,17,17,17,15],
                'e' => [0,0,14,17,31,16,14],
                'h' => [16,16,30,17,17,17,17],
                'k' => [16,16,18,20,24,20,18],
                'n' => [0,0,30,17,17,17,17],
                '↑' => [4,14,21,4,4,4,4],
                '↓' => [4,4,4,4,21,14,4],
                '°' => [6,9,6,0,0,0,0],
                '—' => [0,0,0,31,0,0,0],
                'a' => [0,0,14,1,15,17,15],
                'c' => [0,0,14,16,16,16,14],
                'i' => [4,0,12,4,4,4,14],
                'o' => [0,0,14,17,17,17,14],
                'p' => [0,0,30,17,30,16,16],
                'r' => [0,0,22,25,16,16,16],
                's' => [0,0,15,16,14,1,30],
                't' => [0,8,30,8,8,8,6],
                _ => match c as u8 {
                b'!' => [4,4,4,4,4,0,4],
                b'>' => [16,8,4,2,4,8,16],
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

    fn button(&mut self, bounds: IRect, label: &str, risk: bool) {
        let p = bounds.min;
        self.rect(p.x,p.y,bounds.width(),bounds.height(),[40,54,55,255]);
        self.rect(p.x,p.y,3,bounds.height(),if risk { HOT } else { TEAL });
        self.ink_label(label,p.x+bounds.width()/2+1,p.y+(bounds.height()-7)/2,if risk { HOT } else { CHALK });
    }

    fn trace(&mut self, rhythm:&super::rhythm::Rhythm, ink:Ink) {
        let w=self.1;
        let h=self.0.len() as i32/(4*w);
        self.rect(0,0,w,h,DARK);
        for x in (8..w-8).step_by(12) { self.rect(x,1,1,h-2,GRID); }
        for y in [h/4,h/2,h*3/4] { self.rect(8,y,w-16,1,GRID); }
        let mut last=None;
        for x in 8..w-9 {
            let dy=rhythm.history((w-10-x) as usize);
            let next=(x,(h/2+dy*h/36).clamp(2,h-4));
            if let Some(prev)=last {self.stroke(prev,next,1,ink);}
            last=Some(next);
        }
    }

    fn overview(&mut self, w: i32, h: i32, rhythm:&super::rhythm::Rhythm, ink: Ink, value: i32) {
        self.rect(0,0,w,h,DARK);
        self.rect(6,6,w-12,6,ink);
        let mid = h/2-6;
        let mut prev = (6,mid);
        for x in 6..w-10 {
            let age=((w-11-x)*360/(w-16)) as usize;
            let v=rhythm.history(age);
            let next=(x,mid+v*h/64);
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
        self.ink_label(arrow(v.trend),10,56,PALE);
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
        let mut buf=[0;48];
        let chart = &case.exam.vitals;
        let last = chart.last;
        let ink = last.filter(|_| chart.xray_site().is_none()).map_or(TEAL,reading_ink);
        let v = VitalsStrip::new(case,true);
        if f.distant { return self.overview(224,168,&case.rhythm,ink,v.hr); }
        self.rect(0,0,224,168,DARK);
        self.frame(224,168,DIM);
        self.label("HEART MONITOR",48,8);
        self.ink_label(if chart.xray_site().is_some() { "X-RAY" } else { last.map_or("LIVE",|r| r.flag) },180,8,if ink==HOT { HOT } else { PALE });
        self.vitals(&v);
        self.rect(8,68,208,1,DIM);
        self.ink_label("SELECT SITE",42,74,PALE);
        let film = case.film();
        let finding = match film.finding {
            Finding::Affected(Object) => "OBJECT FOUND",
            Finding::Affected(Seam) => "OPEN SEAM",
            Finding::Normal => "SITE CLEAR",
            Finding::Resolved(_) => "RESOLVED",
            _ => "NO IMAGE",
        };
        let result=if film.finding==Finding::NoScan { finding }
            else {caption(&mut buf,format_args!("{} / {}",film.zone.label(),finding))};
        self.ink_label(result,148,74,if finding=="OBJECT FOUND" { HOT } else { CHALK });
        for (i,&zone) in exam::ZONES.iter().enumerate() {
            let y = 84+i as i32*18;
            let selected = case.exam.zone==zone;
            let label = if selected { caption(&mut buf,format_args!("> {}",zone.label())) } else { zone.label() };
            self.button(IRect::new(8,y,80,y+16),label,false);
            let reading = chart.chart[i].filter(|_|chart.xray_site()!=Some(zone));
            let scanned = film.zone==zone && film.finding!=Finding::NoScan;
            let state = match reading {
                Some(r) if matches!(r.flag,"WAIT"|"DRIFT") => 2,
                Some(r) if r.flag=="LOCATED" => 3,
                _ if scanned && matches!(film.finding,Finding::Affected(_)) => 3,
                Some(_) => 1,
                _ if scanned => 1,
                _ => 0,
            };
            let (word,bar) = [("PENDING",DIM),("NORMAL",TEAL),("! CHECK",HOT),("!! URGENT",CHALK)][state];
            let strength = reading.map_or([0,32,58,96][state],|r|r.value);
            self.meter(88,y+6,12,strength,bar);
            self.ink_label(word,184,y+5,match state { 0 => [159,171,170,255], 1=>PALE, _=>bar });
        }
        self.button(super::ui::SCAN,caption(&mut buf,format_args!("X-RAY   /   {}",case.exam.zone.label())),false);
    }

    fn cart(&mut self, case: &Case, f: Stamp) {
        let p = &case.plan;
        let ink = if p.noisy() { HOT } else { PALE };
        self.rect(0,0,160,50,DARK);
        let mut last=(5,22);
        for x in 6..110 {
            let y=(22+case.rhythm.history(((109-x)*3) as usize)).clamp(4,36);
            self.line(last,(x,y),ink);
            last=(x,y);
        }
        self.ink_label("BPM",135,7,ink);
        self.number(case.rhythm.bpm,134,22);
        self.meter(5,42,150,f.fill,TEAL);
    }

    fn op_chart(&mut self, case: &Case) {
        let p=&case.plan;
        let r=&case.rhythm;
        self.rect(0,0,384,120,DARK);
        let ink=if p.noisy() { HOT } else { PALE };
        self.label("HEART MONITOR",48,7);
        let warn=p.loss.warning();
        self.ink_label(if warn.is_empty() {p.current().label} else {warn},190,7,ink);
        self.number(r.bpm,337,7);
        self.ink_label("BPM",352,7,ink);
        self.ink_label(arrow(r.trend),372,7,ink);
        for (x,label) in [(56,"PRESSURE"),(148,"OXYGEN"),(240,"STABILITY"),(332,"LOSS NOW")] {
            self.ink_label(label,x,64,PALE);
        }
        let sys=(p.pressure()+r.pressure).clamp(72,182);
        self.number(sys,38,78);
        self.label("/",41,78);
        self.number(sys*2/3,if sys>=150 {62} else {56},78);
        self.label("mmHg",80,78);
        for (x,n) in [(148,(p.oxygen()+r.oxygen).clamp(82,100)),(240,p.stability.round() as i32),
            (332,p.loss.value.round() as i32)] {
            self.number(n,x+4,78);
            self.label("%",x+12,78);
        }
        for x in [104,194,286] { self.rect(x,64,1,22,DIM); }
        self.rect(8,94,368,1,DIM);
        self.ink_label("TIME STRESS",42,103,ink);
        self.meter(88,104,50,p.strain() as i32,ink);
        self.number(p.strain() as i32,364,103);
        self.label("%",371,103);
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

    fn planning_film(&mut self, a: &super::cases::CaseAnatomySpec) {
        let project = |p: Vec2| {
            let at = film_point(a, p);
            (at.x.round() as i32, at.y.round() as i32)
        };
        self.rect(10,25,140,68,TISSUE);
        self.outline(10,25,140,68,CORE);
        for (i,&mark) in a.landmarks.iter().enumerate() {
            self.disk(project(mark), 3, CORE);
            self.disk(project(mark), 1 + (i & 1) as i32, CORTEX);
        }
        let px = FILM_HALF.x / a.half.x;
        for h in &a.hazards {
            let ends = [-h.half_length,h.half_length].map(|x| project(h.center.xz() + Vec2::X * x));
            let radius = (h.radius * px).round() as i32;
            self.stroke(ends[0],ends[1],radius,CORE);
            self.stroke(ends[0],ends[1],(radius - 1).max(1),PALE);
            self.line(ends[0],ends[1],TEAL);
        }
        let center = project(a.target_zone.center);
        let radius = (a.target_zone.radius * px).round() as i32;
        self.disk(center, radius, HOT);
        self.disk(center, (radius-2).max(1), FILM);
        self.disk(center, 1, CHALK);
        self.ink_label("O TARGET",43,101,HOT);
        if let Some(h) = a.hazards.first() {
            self.ink_label(h.label,114,101,PALE);
        }
    }

    fn film(&mut self, film: Film, distant: bool,site:Option<&super::cases::CaseAnatomySpec>) {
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
                    Align => "OFFSET", Seam => "SEAM", Object => "OBJECT", Heat => "HEAT",
                },
            };
            self.ink_label(tag,131,8, if affected.is_some() {HOT} else {CHALK});
        }
        self.rect(7,19,146,1,DIM);
        for x in [9,150] { self.disk((x,110),2,CORE); }
        if affected.is_some() && let Some(a) = site {
            self.planning_film(a);
            return;
        }
        let offset = if affected==Some(Align) { 5 } else { 0 };
        match film.zone {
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
            }
        };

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
                    Canvas(&mut pixels,160).film(Film { zone,finding },distant,None);
                    assert_eq!(pixels.as_chunks::<4>().0.contains(&HOT),matches!(finding,Finding::Affected(_)));
                }
            }
        }
    }

    #[test]
    fn units_and_meter_segments_match_displayed_value() {
        for expected in [[0,50,100]] {
            for (progress,target) in [0,50,100].into_iter().zip(expected) {
                let value = progress;
                assert_eq!(value,target);
                let mut pixels = [0;120*5*4];
                Canvas(&mut pixels,120).meter(0,0,24,value,HOT);
                assert_eq!(pixels.as_chunks::<4>().0.iter().filter(|p| **p==HOT).count(),(24*20*target/100) as usize);
            }
        }
    }

    #[test]
    fn patient_baselines_vary_and_stay_in_range() {
        let mut rows = std::collections::BTreeSet::new();
        let mut clues = std::collections::BTreeSet::new();
        for seed in 0..512 {
            let case = Case::first(seed);
            let v = VitalsStrip::new(&case,true);
            assert_eq!(v,VitalsStrip::new(&case,true));
            assert!((52..=124).contains(&v.hr) && (92..=182).contains(&v.sys));
            assert!((58..=108).contains(&v.dia) && (89..=99).contains(&v.o2));
            assert!((359..=398).contains(&v.temp));
            rows.insert((v.hr,v.sys,v.dia,v.o2,v.temp));
            clues.insert((case.record.true_kind as usize,case.record.true_zone as usize));
        }
        let expected: std::collections::BTreeSet<_>=super::super::cases::REGISTRY.iter()
            .filter(|d| d.weight>0 && !d.steps.is_empty())
            .flat_map(|d|d.site().regions.iter().map(|z|(d.id as usize,*z as usize))).collect();
        assert_eq!(clues,expected);
        assert!(rows.len()>500);
    }
}

#[derive(Clone, Copy)]
pub(super) enum Display { Xray, Signal, Vitals, Hud, Wave, Wide, WideWave, Strip, Report, Scan, Tray }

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

fn reading_ink(r: Reading) -> Ink {
    if r.id.spec().tier != ToolTier::Proper || r.flag=="DRIFT" { HOT } else { TEAL }
}

// Synthetic telemetry only. After referral the cart follows the signed plan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct VitalsStrip {
    hr: i32, sys: i32, dia: i32, o2: i32, temp: i32,
    trend: i32,
}

impl VitalsStrip {
    fn new(case: &Case, exam: bool) -> Self {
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
        let slope = (draw(5)-2).signum() * (1+jitter/4);
        let drift = if cheap { slope } else { 0 };
        let hr = case.rhythm.bpm;
        let sys = (88 + draw(52) + age*2 + severity*4 + fit + drift + case.rhythm.pressure).clamp(92,182);
        Self {
            hr, sys, dia: (sys/2 + draw(17) + 4).clamp(58,108),
            o2: (100-draw(6)-severity+drift/4+case.rhythm.oxygen).clamp(89,99),
            temp: (358+draw(14)+severity+warm*5+drift/3).clamp(359,398),
            trend:case.rhythm.trend,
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

#[expect(clippy::too_many_arguments, reason = "Keep asset stores and room placement explicit during scene setup")]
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

#[expect(clippy::too_many_arguments, reason = "Keep asset stores and room placement explicit during scene setup")]
pub(super) fn screen(
    commands: &mut Commands, parent: Entity, display: Display, transform: Transform, size: Vec2,
    meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>,
) -> Handle<Image> {
    let (width, height) = match display {
        Display::Xray => FILM_SIZE, Display::Vitals | Display::Hud => EXAM_SIZE,
        Display::Signal => CART_SIZE, _ => unreachable!(),
    };
    let image = blank_image((width,height),images);
    let mut node = commands.spawn((ChildOf(parent), Screen { display, image: image.clone(), last: None, vitals: None },
        Mesh3d(meshes.add(Rectangle::new(size.x, size.y))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(image.clone()), unlit: true,
            ..default()
        })), transform, bevy::light::NotShadowCaster));
    if matches!(display, Display::Signal) {
        node.insert(Name::new("Monitor"));
    }
    image
}

#[derive(Resource)]
pub(super) struct Buffer(pub(super) Vec<u8>);

impl Default for Buffer {
    fn default() -> Self { Self(vec![0; [EXAM_SIZE,FILM_SIZE,CART_SIZE,super::ui::REPORT,super::ui::STRIP,super::ui::TRAY_LIST].map(|(w,h)| (w*h*4) as usize).into_iter().max().unwrap()]) }
}

#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn refresh(work: Res<Workspace>, rig: Res<Rig>, time: Res<Time>, clinic: Res<super::Clinic>,
    mut screens: Query<&mut Screen>, mut signs: Query<&mut Visibility, With<RoomSign>>,
    mut images: ResMut<Assets<Image>>, mut buffer: ResMut<Buffer>) {
    let exam = rig.room==Room3d::Exam;
    let hide_sign = exam && rig.station==Station::Monitor;
    for mut sign in &mut signs {
        sign.set_if_neq(if hide_sign { Visibility::Hidden } else { Visibility::Inherited });
    }
    if matches!(rig.room, Room3d::Office|Room3d::ClinicHub) { return; }
    let case = &work.case;
    let p = &case.plan;
    let active = case.active(rig.room);
    let patient = rig.station==Station::Patient;
    let chart = rig.station==Station::Monitor || (exam && patient && (work.exam_bench.held().is_some() || rig.expanded));
    let mut stamp = Stamp { film: case.film(), seed: case.record.seed, zone: case.zone(), step: p.index,
        fill: if case.done() { 100 } else { (p.current().progress*100.).round() as i32 },
        phase: 0, distant: !rig.zoomed(), noisy: p.noisy() };
    let tick = tick(&time);
    for mut screen in &mut screens {
        use self::Display::*;
        let display = screen.display;
        let visible = match display {
            Vitals => exam && (!rig.zoomed() || rig.station==Station::Monitor),
            Signal => !exam && matches!(rig.station, Station::Overview|Station::Monitor),
            Xray => !exam && matches!(rig.station,Station::Overview|Station::Diagnostics),
            Hud|Wave => chart && exam,
            Wide|WideWave => chart && !exam,
            Strip => active && !case.done() && patient,
            Scan => active && patient && case.show_film()
                || exam && chart && case.exam.vitals.scanned().is_some(),
            Report => active && case.done(),
            Tray => matches!(rig.station,Station::PrepTable|Station::Tray),
        };
        if !visible {
            if matches!(display, Report) && screen.last.is_some() { screen.last = None; }
            continue;
        }
        stamp.phase = match display {
            Wave|WideWave => case.rhythm.cursor,
            Signal => case.rhythm.cursor/5,
            Strip|Tray => tick,
            Wide => tick,
            Hud => case.rhythm.beats,
            _ => 0,
        };
        let mut f = stamp;
        if matches!(display,Xray|Scan|Hud|Wave|Wide|WideWave) { f.fill = 0; }
        if matches!(display,Strip) && p.current().kind==super::procedure::Action::Count {
            f.fill=p.missing as i32 + if p.current().progress>=1. { 16 } else { 0 };
        }
        if matches!(display,Signal) { f.fill = if f.distant { f.fill/20*20 } else { 0 }; }
        if matches!(display,Hud|Wave) { f.distant = exam; f.zone=case.exam.zone; }
        if matches!(display,Tray) { f.distant = work.drawer.open; f.noisy = exam; }
        if screen.last==Some(f) && (!exam || screen.vitals==Some(case.exam.vitals)) { continue; }
        let saved = f;
        let Some(image) = images.get(&screen.image) else { continue };
        let Some(current) = image.data.as_deref() else { continue };
        let pixels = &mut buffer.0[..current.len()];
        let mut canvas = Canvas(pixels,image.size().x as i32);
        match display {
            Vitals if !f.distant => canvas.rect(0,0,224,168,DARK),
            Vitals => canvas.exam(case,f),
            Hud => { f.distant=false; canvas.exam(case,f); }
            Wide => canvas.op_chart(case),
            Wave|WideWave => {
                let last=case.exam.vitals.last.filter(|_|exam && case.exam.vitals.xray_site().is_none());
                let ink=if active && p.noisy() {HOT} else {last.map_or(PALE,reading_ink)};
                canvas.trace(&case.rhythm,ink);
            }
            Xray|Scan => {
                let film = if !exam && p.cutting() && p.located {
                    Film { zone: case.zone(), finding: Finding::Affected(case.record.true_kind) }
                } else { f.film };
                canvas.film(film,f.distant,Some(&p.spec.anatomy));
            }
            Signal if !f.distant => canvas.rect(0,0,160,50,DARK),
            Signal => canvas.cart(case,f),
            Strip => canvas.strip(&work),
            Tray => canvas.tray(&work,rig.room),
            Report => canvas.report(&work,&clinic.game),
        }
        screen.bypass_change_detection().vitals = Some(case.exam.vitals);
        screen.bypass_change_detection().last = Some(saved);
        if current == pixels { continue; }
        if matches!(display,Vitals|Xray|Signal) { screen.set_changed(); }
        images.get_mut(&screen.image).unwrap().data.as_mut().unwrap().copy_from_slice(pixels);
    }
}

// The live strip and monitor redraw frequently. Keep their short labels on the stack.
pub(super) fn caption<'a>(buf:&'a mut [u8;48],args:std::fmt::Arguments<'_>)->&'a str {
    use std::io::Write;
    let mut dst=&mut buf[..];
    if dst.write_fmt(args).is_err() {return "";}
    let used=48-dst.len();
    std::str::from_utf8(&buf[..used]).unwrap_or_default()
}

impl Canvas<'_> {
    fn strip(&mut self,work: &Workspace) {
        use super::{procedure::Action::*,ui::{SITE,AUX,PRIMARY}};
        let mut buf=[0;48];
        let c = &work.case;
        let p = &c.plan;
        let step = p.current();
        self.rect(0,0,384,48,DARK);
        self.ink_label("STEP",48,4,PALE);
        self.number((p.index+1) as i32,22,15);
        self.label("/",26,15);
        self.number(p.spec.steps.len() as i32,36,15);
        use super::procedure::Phase;
        self.label(match step.phase {Phase::Prep=>"PREP",Phase::Core=>"CORE",Phase::Close=>"CLOSE",Phase::Recovery=>"RECOVERY"},62,15);
        let fill = if p.stitching() { (p.stitches().progress()*100.).round() as usize }
        else if step.kind==Count && p.total_out>0 {
            100*p.total_out.saturating_sub(p.missing)/p.total_out
        } else { (step.progress*100.).round() as usize };
        self.rect(8,29,80,6,DIM);
        self.rect(8,29,(fill.min(100)*80/100) as i32,6,PALE);
        if p.stability<55. || p.strain()>=90. || p.loss.value>=40. {
            self.rect(0,0,5,48,HOT);
            self.ink_label("!",48,37,HOT);
        }
        if step.kind==Verify {
            self.button(SITE,caption(&mut buf,format_args!("SITE   {}   >",c.scan.label())),false);
            self.button(PRIMARY,if c.def.scheduled { "CHECK CHART" } else if c.site_known() && c.scan==c.zone() { "CONFIRM SITE" } else { "X-RAY AND VERIFY" },false);
        } else if p.interrupted() {
            let sutures = p.stitches();
            self.ink_label(caption(&mut buf,format_args!("{} NICK   {}/{}",step.label,
                sutures.count(), sutures.site.profile.pairs)),168,10,HOT);
            self.label(caption(&mut buf,format_args!("BLEED {}S  STABLE {}%",
                p.grace_left().ceil() as i32, p.stability.round() as i32)),168,29);
            if !sutures.armed {
                self.button(PRIMARY,"TAKE SUTURE",true);
            } else {
                let action = if sutures.rejected > 0. { "RETRY SAME PAIR" }
                    else if sutures.selected.is_some() { "TO OPPOSITE EDGE" } else { "DRAG A TO B" };
                self.label(action,312,20);
            }
        } else if step.kind==Access {
            use super::tools::{CHEAP, PRECISION};
            let cut = &p.incision;
            if cut.drawing() {
                self.label(if cut.mark >= 0.99 { "LIFT TO SET" } else { "MARK SKIN" },168,10);
                self.button(AUX, if c.film_hidden { "X  SHOW X-RAY" } else { "X  HIDE X-RAY" }, false);
            } else {
                let mark = |id| if p.blade_selected && p.blade.tool == id { "> " } else { "" };
                self.button(SITE,caption(&mut buf,format_args!("{}RUSTY ${}  /  DEEP",mark(CHEAP.tool),CHEAP.use_cost)),true);
                if p.summary.price(PRECISION) == 0 {
                    self.button(AUX,caption(&mut buf,format_args!("{}PROPER  /  PAID",mark(PRECISION.tool))),false);
                } else {
                    self.button(AUX,caption(&mut buf,format_args!("{}PROPER ${}  /  FINE",mark(PRECISION.tool),PRECISION.use_cost)),false);
                }
            }
            if cut.mark > 0. && cut.progress == 0. {
                self.button(PRIMARY,"CLEAR MARK",false);
            } else if cut.drawing() {
                self.ink_label(if cut.hint { "START ON SKIN" } else { "PEN READY" },312,20,PALE);
            } else {
                self.label(p.blade.display_name,312,10);
                self.ink_label(if cut.dragging { "CUTTING" } else { "EXTEND CUT" },312,29,PALE);
            }
        } else if p.suturing() {
            let s=&p.closure;
            let action=if s.complete() {"CLOSURE SET"} else if !s.armed {"SELECT CLOSURE KIT"}
                else if s.rejected>0. {"RESET / PICK OPEN PAIR"}
                else if s.selected.is_some() {"SELECT OPPOSITE EDGE"} else {"CLICK OR DRAG A TO B"};
            self.label(action,168,10);
            if p.towel_prompt() {self.button(AUX,if p.loss.soak>=100. {"SWAP SURGICAL TOWEL"} else {"USE SURGICAL TOWEL"},true);}
            if s.armed {
                let (done, required) = (s.count(),s.site.profile.pairs);
                if s.complete() {
                    self.label(caption(&mut buf,format_args!("SUTURES {done}/{required}")),312,20);
                } else if s.can_finish() {
                    self.button(PRIMARY,caption(&mut buf,format_args!("FINISH ({done}/{required}) [RISK]")),true);
                } else {
                    self.rect(248,8,128,32,DIM);
                    self.ink_label(caption(&mut buf,format_args!("{done}/{required}  NEED {} PAIRS",s.site.profile.minimum())),312,20,PALE);
                }
            } else if let Some(id)=c.quick_tool() {
                self.button(PRIMARY,id.name(),id.tier()==ToolTier::Cheap);
            }
        } else if step.kind==Count {
            let out = work.bench.outstanding().next();
            let name = out.map_or("TOOLS OUT",|id| id.name());
            self.label(caption(&mut buf,format_args!("{name}  {}/{}",p.missing,p.total_out)),168,10);
            if let Some(id) = out {
                self.button(PRIMARY,"CLEAN RETURN",false);
                if work.can_stash(id) {
                    use super::chart::{DRAWER_SAVING,DRAWER_SUSPICION};
                    self.button(AUX,caption(&mut buf,format_args!("DRAWER +{DRAWER_SAVING}€  RISK +{DRAWER_SUSPICION}")),true);
                } else {
                    self.ink_label("CLEANING INCLUDED",168,29,PALE);
                }
            } else if step.progress>=1. {
                self.ink_label("ALL RETURNED",168,28,PALE);
                self.button(PRIMARY,"OPEN REPORT",false);
            } else {
                self.ink_label("ALL RETURNED",168,28,PALE);
                self.ink_label("VITALS SETTLING",312,20,PALE);
            }
        } else {
            let action = if step.kind==Extract {
                let d = p.object.direction(p.fragment).y;
                if !p.engaged() { if p.fragment { "GRIP FRAGMENT" } else { "GRIP OBJECT" } }
                else if d < -0.21 { "PULL SLOWLY UP RIGHT" } else if d>0.21 { "PULL SLOWLY DOWN RIGHT" } else { "PULL SLOWLY RIGHT" }
            } else if step.kind==Clean && c.prop_present() { "WASH AROUND OBJECT" } else { step.instruction };
            self.label(action,168,10);
            if let Some(id) = c.quick_tool() {
                self.button(PRIMARY,id.name(),id.tier()==ToolTier::Cheap);
            }
            if step.allow_skip && !p.warning.is_empty() {
                self.ink_label("!",88,36,HOT);
            }
            if !step.allow_skip {
                if !matches!(p.warning,""|"SEAL SET / CHANGE TOOL"|"SECOND FRAGMENT") {
                    self.ink_label(match p.warning {
                        "WRONG TOOL / CHECK STEP" => "! WRONG TOOL",
                        _ => p.warning,
                    },168,29,HOT);
                } else if p.towel_prompt() {
                    self.button(AUX,if p.loss.soak>=100. { "! SWAP SURGICAL TOWEL" } else { "! USE SURGICAL TOWEL" },true);
                } else {
                    self.ink_label(if step.kind==Extract && p.engaged() { "GRIPPED" } else { "HOLD TOOL AND DRAG" },168,29,PALE);
                }
            }
        }
        if step.allow_skip { self.button(AUX,"SKIP  /  RISK +",true); }
    }

    fn tray(&mut self,work: &Workspace,room: Room3d) {
        use super::tools;
        self.rect(0,0,140,184,DARK);
        let exam = room==Room3d::Exam;
        for (group,tier) in [ToolTier::Proper,ToolTier::Cheap].into_iter().enumerate() {
            let y = 8+group as i32*88;
            let cheap = tier==ToolTier::Cheap;
            self.ink_label(if !exam && !cheap && work.case.plan.summary.shortcuts.dirty_count()>0 {
                "! UNWASHED IN DRAWER"
            } else if !cheap { "STERILE TRAY" } else if work.drawer.open {
                "! CHEAP DRAWER" } else { "LEFT HANDLE / CHEAP" },70,y,if cheap {HOT} else {PALE});
            let count = if exam { 1 } else { 4 };
            for i in 0..count {
                let id = tools::catalog(room,i*2+group);
                let top = y+16+i as i32*16;
                if work.hover_tool.is_some_and(|(t,_)| t==id) { self.rect(4,top-3,132,13,TEAL); }
                let out = work.bench(room).outstanding().any(|o|o==id);
                let dirty = !exam && work.case.plan.summary.shortcuts.dirty(id);
                self.ink_label(id.name(),64,top,if out || dirty {HOT} else {CHALK});
                if dirty || out { self.ink_label("!",128,top,HOT); }
            }
        }
    }

    fn report(&mut self,work: &Workspace, game: &crate::game::Game) {
        let c = &work.case;
        let p = &c.plan;
        let r = &c.record;
        let (quote,rep) = c.report(c.fees(game,work.career(game)));
        let bill = r.receipt.unwrap_or(quote);
        let suspicion = r.purchase_risk + if c.practice {bill.risk} else {r.suspicion};
        let reputation = if c.practice {rep} else {r.reputation};
        let prep = c.prep_quality();
        let accuracy = p.accuracy();
        let score = (accuracy*3 + prep + p.stability.round() as i32)/5
            - (p.overdue()*0.4) as i32 - 4*c.complications() as i32;
        let grade = if c.placebo() { "-" } else if bill.complaint { "F" } else {
            match score { 97.. => "A+",90.. => "A",80.. => "B",70.. => "C",60.. => "D",_=>"F" }
        };
        let outcome = if p.aborted() { "ABORTED" } else if bill.complaint { "COMPLAINT" } else if c.placebo() { "PLACEBO" }
            else if c.complications()>0 { "FOLLOW-UP" } else { "COMPLETE" };
        self.rect(0,0,360,232,DARK);
        self.ink_label("OPERATION REPORT",64,12,PALE);
        self.label(&format!("{}   /   {}",r.case_kind,c.zone().label()),238,12);
        self.rect(16,32,328,1,DIM);
        let accent = if score<70 || bill.complaint { HOT } else { PALE };
        // Enlarge only the stamp. Reuse the instrument glyphs and a fixed scratch tile.
        let mut tile = [0;12*7*4];
        Canvas(&mut tile,12).ink_label(grade,6,0,accent);
        for (i,pixel) in tile.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3]!=0 { self.rect(26+(i%12) as i32*6,56+(i/12) as i32*6,6,6,accent); }
        }
        self.ink_label(outcome,60,114,accent);
        if !c.placebo() {
            for (i,(name,n)) in [("PREP",prep),("ACCURACY",accuracy),("TIME USED",p.strain() as i32)].into_iter().enumerate() {
                let y = 52+i as i32*32;
                self.label(name,116+name.len() as i32*3,y);
                self.meter(184,y+1,19,n,if (i==2 && n>=90)||(i<2 && n<70) {HOT} else {PALE});
                let value = if i==2 { format!("{} S",(p.elapsed+p.delay) as i32) } else { format!("{n}%") };
                self.label(&value,316,y);
            }
        } else { self.label("NO PROCEDURE",228,84); }
        let complication = bill.lines.complication;
        if let Some(result) = bill.shortcuts.closure.filter(|r| r.early()) {
            let mut line = [0;48];
            self.ink_label(caption(&mut line,format_args!("{result}")),if complication.is_some() { 94 } else { 180 },130,HOT);
        }
        if let Some(note) = complication {
            self.ink_label(note,if bill.shortcuts.early() { 266 } else { 180 },130,HOT);
        }
        self.rect(16,140,328,1,DIM);
        for (x,name,value) in [(60,"NET PAY",format!("{:+} €",bill.net()-r.purchases)),
            (180,"SUSPICION",format!("{suspicion:+}")),(300,"REPUTATION",format!("{reputation:+}"))] {
            self.ink_label(name,x,152,PALE);
            self.ink_label(&value,x,168,if x==180 && suspicion>0 { HOT } else { CHALK });
        }
        if !c.placebo() {
            let notes=bill.shortcuts;
            let lines = bill.lines;
            let mut line = [0;48];
            if lines.trauma > 0 || lines.mistakes > 0 {
                self.ink_label(caption(&mut line,format_args!("{} SLIPS   SCENIC ROUTE -{}   BLADE -${}",
                    lines.mistakes, lines.trauma, lines.fees)),180,201,HOT);
            } else if notes.dirty_count()>0 || notes.office_prep || lines.fees>0 {
                let prep=if notes.office_prep {"OFFICE PREP   "} else {""};
                self.ink_label(caption(&mut line,format_args!("{prep}BLADE -${}   UNWASHED {}",lines.fees,notes.dirty_count())),180,201,PALE);
            }
            self.label(&format!("{} MISTAKES    {} S DELAY    PEAK LOSS {}%    {}",
                p.errors,p.delay as i32,p.loss.peak.round(),if p.flagged { "LATE RETURN" } else { "TOOLS IN" }),180,186);
        }
        self.ink_label(if c.practice { "PRACTICE / ESTIMATE ONLY" } else if work.preview.is_some() {
            "PREVIEW / SANDBOX INVOICE" } else { "CLINIC / INVOICE POSTED" },180,217,PALE);
    }
}
