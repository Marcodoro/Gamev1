//! Fixed-rate synthetic monitor signal. The ring stores history, never a repeated tile.
use super::patient::{Dice,breathing_rate};

const WIDTH: usize = 384;
const HZ: f32 = 84.;
const HISTORY: usize = 3;

pub(super) struct Rhythm {
    rng: Dice,
    trace: [i8;WIDTH],
    intervals: [u32;HISTORY],
    pub cursor: u32,
    pub beats: u32,
    pub bpm: i32,
    pub trend: i32,
    pub pressure: i32,
    pub oxygen: i32,
    carry: f32,
    at: u32,
    period: u32,
    breath: f32,
    breath_step: f32,
    gain: f32,
    floor: f32,
    skew: f32,
    qrs: f32,
    t_height: f32,
    t_width: f32,
    p_height: f32,
    ripple: bool,
}

impl Rhythm {
    pub fn new(seed:u64, rate:f32, severity:i32) -> Self {
        let mut rng=Dice(seed^0x477e_28c3_e94b);
        let mut roll=|| (rng.next()%1000) as f32/1000.;
        let period=(60.*HZ/rate).round() as u32;
        let mut rhythm=Self {
            trace:[0;WIDTH], intervals:[period;HISTORY], cursor:0, beats:0,
            bpm:rate as i32, trend:0, pressure:0, oxygen:0, carry:0., at:period, period,
            breath:roll()*std::f32::consts::TAU,
            breath_step:breathing_rate(severity)*std::f32::consts::TAU/(60.*HZ),
            gain:0.87+roll()*0.22, floor:0.24+roll()*0.48, skew:roll()*0.05-0.025,
            qrs:0.,t_height:0.,t_width:0.,p_height:0.,ripple:false,rng,
        };
        for _ in 0..WIDTH { rhythm.sample(rate,false); }
        rhythm
    }

    fn signed(&mut self) -> f32 { (self.rng.next()%2001) as f32*0.001-1. }

    fn next_beat(&mut self,rate:f32,noisy:bool) {
        self.intervals[self.beats as usize%HISTORY]=self.period;
        let bpm=(60.*HZ*HISTORY as f32/self.intervals.iter().sum::<u32>() as f32).round() as i32;
        self.trend=(bpm-self.bpm).signum();
        self.bpm=bpm;
        self.beats=self.beats.wrapping_add(1);
        let breath=self.breath.sin();
        self.pressure=(breath*2.+self.signed()).round() as i32;
        self.oxygen=match self.rng.next()%10 {0=>-1,1=>1,_=>0};
        self.ripple=noisy && self.rng.next()%5==0;
        let rr=1.+0.045*breath+0.072*self.signed()-if self.ripple {0.12} else {0.};
        self.period=(HZ*60.*rr/rate.clamp(45.,190.)).round() as u32;
        self.at=0;
        self.qrs=11.*self.gain*(1.+0.18*self.signed());
        self.t_height=4.*self.gain*(1.+0.2*self.signed());
        self.t_width=0.105*(1.+0.2*self.signed());
        self.p_height=1.8*self.gain*(1.+0.25*self.signed());
    }

    fn sample(&mut self,rate:f32,noisy:bool) {
        if self.at>=self.period { self.next_beat(rate,noisy); }
        let t=self.at as f32/self.period as f32;
        let wave=|peak:f32,width:f32| (1.-(t-peak).abs()/width).max(0.);
        let q=(self.period as f32*0.34).round()/self.period as f32;
        let noise=self.signed()*if noisy {2.3} else {self.floor};
        let signal=1.6*self.breath.sin()+noise
            -self.p_height*wave(0.14+self.skew,0.065)
            +self.qrs*(0.23*wave(q-0.05,0.036)-wave(q,0.043)+0.48*wave(q+0.055,0.047))
            -self.t_height*wave(0.63+self.skew,self.t_width)
            +if self.ripple { (t*39.).sin()*2.2 } else {0.};
        self.trace[self.cursor as usize%WIDTH]=signal.round().clamp(-15.,13.) as i8;
        self.at+=1;
        self.cursor=self.cursor.wrapping_add(1);
        self.breath=(self.breath+self.breath_step)%std::f32::consts::TAU;
    }

    pub fn advance(&mut self,dt:f32,rate:f32,noisy:bool) -> bool {
        let before=self.beats;
        self.carry+=dt.min(0.25)*HZ;
        while self.carry>=1. {
            self.carry-=1.;
            self.sample(rate,noisy);
        }
        self.beats!=before
    }

    pub fn history(&self, age:usize) -> i32 {
        i32::from(self.trace[(self.cursor as usize%WIDTH+WIDTH-1-age)%WIDTH])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_beats_have_spacing_shape_and_rate_variance() {
        let mut a=Rhythm::new(109,71.,3);
        let mut b=Rhythm::new(109,71.,3);
        assert_ne!(a.trace,Rhythm::new(110,71.,3).trace);
        let mut rates=std::collections::BTreeSet::new();
        let mut peaks=std::collections::BTreeSet::new();
        let mut gaps=std::collections::BTreeSet::new();
        for _ in 0..900 {
            if a.advance(1./60.,71.,false) {
                rates.insert(a.bpm);
                peaks.insert(a.qrs.round() as i32);
                gaps.insert(a.period);
            }
            b.advance(1./60.,71.,false);
        }
        assert_eq!(a.trace,b.trace);
        assert!(rates.len()>2 && peaks.len()>2 && gaps.len()>2);
        for _ in 0..40 { a.advance(0.1,120.,true); }
        assert!(a.bpm>100);
    }
}
