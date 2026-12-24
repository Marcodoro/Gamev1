//! Short, finite mono cues. Soft envelopes avoid clicks at the buffer boundaries.
use bevy::{
    audio::{ChannelCount, SampleRate, Source},
    prelude::*,
    reflect::TypePath,
};
use std::time::Duration;

#[derive(Asset, TypePath)]
pub struct Cue(pub u16, pub f32);

const RATE: u32 = 24000;
pub struct Voice {
    tone: u16,
    volume: f32,
    frame: u32,
    seed: u32,
    frames: u32,
}
impl Decodable for Cue {
    type Decoder = Voice;
    fn decoder(&self) -> Voice {
        let ms = match self.0 {
            401 => 48,
            402 => 160,
            403 => 245,
            420 | 490 => 75,
            570 | 620 => 105,
            630 => 160,
            730..=859 => 185,
            1000..=1004 => 175,
            1013 => 86,
            1014 => 170,
            1015 => 125,
            1016 => 210,
            1017 => 276,
            1018 => 180,
            1019 => 260,
            1040 => 145,
            1050 => 500,
            1100..=1104 => 480,
            1200 => 235,
            1201 | 1202 => 480,
            1203 => 360,
            1204..=1209 => 120,
            1210 => 1260,
            1220 => 110,
            1221 | 1222 => 520,
            860.. => 320,
            _ => 200,
        };
        Voice {
            tone: self.0,
            volume: self.1,
            frame: 0,
            seed: 76543,
            frames: ms * RATE / 1000,
        }
    }
}
impl Iterator for Voice {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.frame >= self.frames {
            return None;
        }
        let t = self.frame as f32 / RATE as f32;
        self.frame += 1;
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = self.seed as f32 / u32::MAX as f32 * 2. - 1.;
        let note = |start: f32, f: f32, d: f32| {
            let x = (t - start).max(0.);
            let a = std::f32::consts::TAU * f * x;
            (a.sin() + 0.18 * (a * 2.01).sin()) * (x * 640.).min(1.) * (-x * d).exp()
        };
        let rustle = |start: f32, decay: f32| {
            let x = (t - start).max(0.);
            noise * (x * 1100.).min(1.) * (-x * decay).exp()
        };
        let f = self.tone as f32;
        let y = match self.tone {
            401 => 0.25 * note(0., 885., 98.) + 0.12 * rustle(0., 150.),
            402 => {
                0.8 * note(0., 340., 48.) + 0.55 * note(0.026, 590., 36.) + 0.12 * rustle(0., 52.)
            }
            403 => {
                0.5 * note(0., 185., 31.) + 0.31 * note(0.035, 368., 27.) + 0.19 * rustle(0., 55.)
            }
            420 => note(0., 260., 82.) + noise * 0.42 * (-t * 52.).exp(), // chart
            490 => note(0., 365., 67.) + note(0.018, 670., 90.) * 0.56,
            570 => note(0., 1130., 48.) + 0.48 * note(0.014, 1760., 60.), // jaws
            620 => {
                note(0., 152., 42.) + 0.62 * note(0.02, 810., 65.) + noise * 0.3 * (-t * 46.).exp()
            }
            630 => noise * 0.45 * (t * 65.).sin().abs() * (-t * 14.).exp() + note(0.073, 320., 55.),
            730..=859 => note(0., f * 0.75, 26.) + note(0.065, f, 29.),
            1000 => {
                0.15 * note(0., 312., 65.)
                    + 0.62 * note(0., 1480., 24.)
                    + 0.29 * note(0.009, 2340., 27.)
            }
            1001 => {
                0.23 * note(0., 169., 56.)
                    + note(0., 508., 27.)
                    + 0.48 * note(0., 1920., 26.)
                    + 0.32 * rustle(0., 70.)
            }
            1002 => note(0., 176., 42.) + 0.6 * note(0.012, 254., 60.) + 0.48 * rustle(0., 72.),
            1003 => note(0., 372., 60.) + 0.57 * note(0.012, 670., 57.) + 0.3 * rustle(0., 81.),
            1004 => 0.77 * rustle(0., 30.) + 0.38 * rustle(0.046, 44.) + 0.28 * note(0., 138., 38.),
            1013 => note(0., 1210., 99.) + 0.6 * note(0.026, 540., 74.),
            1014 => 0.32 * rustle(0., 21.) + 0.24 * note(0., 116., 22.) + 0.18 * note(0.06, 135., 29.),
            1015 => 0.65 * note(0., 166., 44.) + 0.35 * note(0.012, 480., 51.) + 0.27 * rustle(0., 54.),
            1018 => 0.8*note(0.,104.,33.) + 0.48*note(0.09,82.,38.),
            1019 => 0.52*note(0.,868.,21.) + 0.44*note(0.13,1020.,24.),
            1017 => 0.35*rustle(0.,12.) + 0.12*note(0.,246.,26.)
                + 0.42*note(0.21,165.,58.) + 0.13*rustle(0.21,65.),
            1016 => 0.48 * note(0., 612., 29.) + 0.40 * note(0.065, 918., 24.) + 0.13 * rustle(0., 95.),
            1040 => {
                0.3 * noise * (t * 23.).min(std::f32::consts::PI).sin().max(0.)
                    + 0.35 * note(0., 165. - t * 310., 19.)
            }
            1050 => [0., 0.22]
                .into_iter()
                .map(|d| note(d, 740., 22.) + 0.55 * note(d + 0.076, 988., 25.))
                .sum(),
            1100 => {
                rustle(0., 22.)
                    + 0.8 * note(0., 1230., 23.)
                    + 0.7 * note(0.027, 2630., 29.)
                    + 0.57 * note(0.069, 1860., 20.)
                    + 0.44 * note(0.13, 3190., 22.)
                    + 0.29 * note(0.217, 2300., 20.)
                    + 0.28 * rustle(0.088, 16.)
            }
            1101 => {
                note(0., 228., 14.)
                    + 0.58 * note(0., 1190., 11.)
                    + 0.57 * note(0.092, 770., 19.)
                    + rustle(0., 39.)
                    + 0.47 * rustle(0.16, 46.)
            }
            1102 => {
                note(0., 116., 24.)
                    + rustle(0., 27.)
                    + rustle(0.037, 37.)
                    + 0.8 * note(0.063, 260., 40.)
                    + 0.51 * rustle(0.131, 22.)
            }
            1103 => {
                note(0., 270., 36.)
                    + rustle(0., 44.)
                    + 0.91 * note(0.05, 548., 38.)
                    + 0.85 * rustle(0.052, 42.)
                    + 0.55 * note(0.133, 714., 38.)
                    + 0.42 * note(0.22, 444., 46.)
            }
            1104 => {
                (rustle(0., 8.) + rustle(0.077, 11.)) * (t * 110.).cos().abs()
                    + 0.3 * note(0., 132., 16.)
            }
            1200 => note(0., 423., 36.) + note(0.026, 940., 24.) + 0.6 * note(0.082, 1340., 30.),
            1201 | 1202 => {
                let d = if self.tone == 1201 { 1. } else { -1. };
                let sweep = (std::f32::consts::TAU * t * (420. + d * 306. * t)).sin();
                0.38 * sweep * (-t * 5.).exp()
                    + 0.26 * rustle(0., 6.)
                    + 0.48 * note(0., 216., 52.)
                    + 0.38 * note(0.14, 792. + d * 170., 35.)
            }
            1203 => {
                0.3 * rustle(0., 10.)
                    + note(0., 1060., 21.)
                    + 0.57 * note(0.055, 1590., 24.)
                    + 0.38 * note(0.129, 2120., 22.)
            }
            1204..=1209 => {
                0.27 * note(0., 340. + (f - 1204.) * 64., 38.)
                    + 0.34 * note(0., 110., 41.)
                    + 0.25 * rustle(0., 42.)
            }
            1220 => note(0., 280., 65.) + 0.52 * note(0.025, 760., 48.),
            1221 => note(0., 523., 13.) + note(0.083, 659., 13.) + 0.8 * note(0.17, 784., 11.),
            1222 => {
                0.55 * note(0., 880., 17.)
                    + 0.6 * note(0.055, 1318., 15.)
                    + 0.48 * note(0.12, 1760., 10.)
            }
            1210 => {
                [392., 494., 587., 0., 659., 587., 494., 784.]
                    .iter()
                    .enumerate()
                    .map(|(i, f)| note(i as f32 * 0.135, *f, 16.) * 0.68)
                    .sum::<f32>()
                    + 0.35 * note(0., 196., 7.)
                    + 0.32 * note(0.54, 262., 9.)
            }
            860.. => note(0., 523., 17.) + note(0.085, 659., 17.) + note(0.17, 784., 17.),
            0..=300 => {
                note(0., f * 1.35, 21.) + note(0.075, f, 27.) + noise * 0.17 * (-t * 38.).exp()
            }
            _ => note(0., f, 22.) + note(0.066, f * 1.25, 28.) * 0.6,
        };
        Some(
            y * self.volume
                * (t * 1000.).min(1.)
                * ((self.frames - self.frame) as f32 / 160.).min(1.)
                * 0.12,
        )
    }
}
impl Source for Voice {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(1).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(self.frames as f32 / RATE as f32))
    }
}
