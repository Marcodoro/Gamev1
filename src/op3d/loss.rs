//! Contact-fed surface transport and a finite pool of local, short-range droplets.
use bevy::prelude::*;
use super::{Workspace,Room3d};

const MAX_SOAK: f32 = 100.;
const CRITICAL: f32 = 85.;

// Finite slots per contacted column and per gripped piece. No frame-rate-dependent emitters.
const SOURCES: usize = 9;
const CLEAN_EDGE: usize = 3;
const WORN_EDGE: usize = 5;
const CUT_DROPS: usize = SOURCES * WORN_EDGE;
const RELEASE: usize = 8;
const PULSE_START: usize = CUT_DROPS + 2 * RELEASE;
const PULSE_PERIOD: f32 = 1.2;
const PULSE_VELOCITIES: [Vec3; 3] = [
    Vec3::new(-0.11, 0.42, 0.28),
    Vec3::new(0.07, 0.48, 0.32),
    Vec3::new(0.15, 0.34, -0.22),
];
pub const DROPS: usize = PULSE_START + PULSE_VELOCITIES.len();
const _: () = assert!(DROPS <= u64::BITS as usize);


#[derive(Clone, Copy, Default)]
pub struct Drop {
    pub at: Vec3,
    velocity: Vec3,
    pub radius: f32,
    pub settled: bool,
}
impl Drop {
    fn launch(site: super::seam::SiteAnchor, p: Vec2, velocity: Vec3, radius: f32) -> Self {
        Self {
            at: vec3(p.x, site.height(p) + super::geometry::RIM_Y + radius * 0.52, p.y),
            velocity,
            radius,
            settled: false,
        }
    }
    pub fn shape(self) -> Transform {
        let (scale, rotation) = if self.settled {
            (vec3(1.70, 0.54, 1.58), Quat::IDENTITY)
        } else {
            let stretch = 1. + self.velocity.length().min(0.7);
            let width = stretch.sqrt().recip();
            (
                vec3(width, stretch, width),
                Quat::from_rotation_arc(Vec3::Y, self.velocity.normalize_or(Vec3::Y)),
            )
        };
        Transform::from_translation(self.at).with_rotation(rotation).with_scale(scale * self.radius)
    }
    fn tick(&mut self, site: super::seam::SiteAnchor, dt: f32) {
        if self.radius == 0. || self.settled {
            return;
        }
        // Integrate in metres on the site frame. Small fixed substeps prevent
        // tunnelling through the binding during a long frame.
        let mut left = dt.min(0.1);
        while left > 0. {
            let dt = left.min(1. / 120.);
            left -= dt;
            self.velocity.y -= 9.81 * dt;
            self.at += self.velocity * dt;
            let surface = site.frame().transform_point(self.at).xz();
            let z = surface.y;
            if surface.x.abs() > 0.111 || z.abs() > 0.056 {
                *self = Self::default();
                return;
            }
            let floor = if z.abs() >= 0.03 {
                super::geometry::crown(z.clamp(-0.04, 0.04))
                    + if z < -0.037 && surface.x.abs() < 0.084 { 0.0085 } else { 0.0017 }
            } else {
                site.height(self.at.xz())
            };
            if self.velocity.y < 0. && self.at.y <= floor + self.radius {
                self.at.y = floor + self.radius * 0.34;
                // Lose normal momentum, slide over the crown, then wick rapidly
                // into fabric. Only settled beads transfer colour to the texture.
                self.velocity.y = 0.;
                let friction = if z.abs() >= 0.03 { 100. } else { 42. };
                self.velocity *= 1. / (1. + dt * friction);
                if self.velocity.length_squared() < 0.0004 {
                    self.settled = true;
                    return;
                }
            }
        }
    }
}

pub(super) struct Loss {
    pub visual_amount: f32,
    pub value: f32,
    pub peak: f32,
    pub soak: f32,
    pub towels: u32,
    pub control: f32,
    pub trace_end: f32,
    pub beads: [f32; SOURCES],
    pub wick: [f32; SOURCES],
    snag: Option<usize>,
    pub drops: [Drop; DROPS],
    emitted: u16,
}

impl Loss {
    pub fn new(seed: u64) -> Self {
        let mut dice = super::patient::Dice(seed ^ 0x4288_af37);
        Self {
            visual_amount: 1.,
            value: 0.,
            peak: 0.,
            soak: 0.,
            towels: 1,
            control: 0.,
            trace_end: 0.,
            wick: [0.; SOURCES],
            snag: None,
            drops: [Drop::default(); DROPS],
            emitted: 0,
            beads: std::array::from_fn(|_| 0.55 + (dice.next() % 46) as f32 * 0.01),
        }
    }

    pub fn cut(&mut self, progress: f32, extra_loss: f32) {
        self.trace(progress);
        self.value = (self.value + extra_loss).min(MAX_SOAK);
        self.peak = self.peak.max(self.value);
    }

    pub fn pulse(&mut self, site: super::seam::SiteAnchor, nick: Vec2) {
        for (drop, velocity) in self.drops[PULSE_START..].iter_mut().zip(PULSE_VELOCITIES) {
            *drop = Drop::launch(site, nick, velocity, 0.0018);
        }
    }

    pub fn bleed(&mut self, site: super::seam::SiteAnchor, nick: Vec2, elapsed: f32, dt: f32, rate: f32) {
        self.value = (self.value + rate * dt).min(MAX_SOAK);
        self.peak = self.peak.max(self.value);
        // Presentation only. Never change the bleed rate or the deadline.
        let period = PULSE_PERIOD / self.visual_amount.sqrt();
        if ((elapsed + dt) / period).floor() > (elapsed / period).floor() {
            self.pulse(site, nick);
        }
    }

    pub fn trace(&mut self, progress: f32) {
        self.trace_end = self.trace_end.max(progress.clamp(0., 1.));
    }

    // Only resistance on an already gripped object can seed an extra source.
    pub fn snag(&mut self, side: f32) {
        self.snag = Some(if side >= 0. { 1 } else { 5 });
        self.trace(1.);
    }

    // Capillary spread from nine seeded contact points. The active blade footprint
    // determines which sources can feed. Surgical towel pressure changes the rate.
    pub fn flow(&mut self, cut: &super::seam::Incision, deviation: f32, dt: f32, open: bool) {
        if !open || self.trace_end == 0. {
            return;
        }
        for (i, wet) in self.wick.iter_mut().enumerate() {
            if self.snag != Some(i) && !cut.path.contains((i as f32 + self.beads[i] - 0.16) / 9.) {
                continue;
            }
            let rate = self.beads[i] * (0.39 + deviation * 0.52 + self.value * 0.012);
            let feed = if self.control > 0. { -0.33 } else { rate };
            *wet = (*wet + dt * feed).clamp(0., 1.);
        }
    }

    // A forceps release displaces only the material at the gripped rim.
    // Keep this visual event independent of the clinical loss meter.
    pub fn release(&mut self, c: &super::seam::Closure, point: Vec2, second: bool) {
        let x = point.x.clamp(-c.site.profile.half.x, c.site.profile.half.x);
        let edge = c.width() * super::seam::rim_factor(x / c.site.profile.half.x);
        let first = CUT_DROPS + usize::from(second) * RELEASE;
        for i in 0..RELEASE {
            let noise = self.beads[(i + first) % SOURCES];
            let side = if i % 2 == 0 { 1. } else { -1. };
            let at = vec2(x, c.mid(x) + side * edge);
            self.drops[first + i] = Drop::launch(
                c.site,
                at,
                vec3((noise - 0.77) * 1.51, 0.46 + 0.23 * noise, side * (0.093 + i as f32 * 0.035)),
                0.0014 + noise * 0.0012,
            );
        }
    }

    // Each newly contacted sample can displace its beads only once. Idle
    // frames, marker strokes and prep cannot create a spray.
    pub fn droplets(
        &mut self,
        cut: &super::seam::Incision,
        c: &super::seam::Closure,
        cutting: bool,
        dt: f32,
    ) {
        for drop in &mut self.drops {
            drop.tick(c.site, dt);
        }
        for i in 0..self.beads.len() {
            if self.emitted & (1 << i) != 0 || self.trace_end <= 0. || !cut.path.contains(self.source(i)) {
                continue;
            }
            self.emitted |= 1 << i;
            let u = self.source(i);
            let dir = self.direction(i);
            let (mid, w) = c.site.section(cut, c, cutting, u);
            let p = vec2((2. * u - 1.) * c.site.profile.half.x, mid + w * dir);
            let intensity = (cut.edge_loss / super::tools::CHEAP.edge_loss).clamp(0., 1.);
            let base = CLEAN_EDGE as f32 + (WORN_EDGE - CLEAN_EDGE) as f32 * intensity;
            let n = ((base * self.visual_amount.sqrt()).round() as usize).clamp(1, WORN_EDGE);
            for j in 0..n {
                let k = i * WORN_EDGE + j;
                let noise = self.beads[(i + 2 * j) % SOURCES];
                let r = (0.00155 + 0.0011 * noise) * (1. - j as f32 * 0.105);
                let lateral = [0.09,0.24,0.315,-0.27,0.19][j];
                let v = vec3(
                    (noise - 0.77) * 1.53 + 0.046 * (j as f32 - 1.),
                    0.38 + 0.26 * noise + intensity * 0.078,
                    dir * lateral,
                );
                self.drops[k] = Drop::launch(c.site, p, v, r);
            }
        }
    }
    pub fn source(&self, i: usize) -> f32 {
        (i as f32 + self.beads[i] - 0.16) / 9.
    }
    // A few longer runs follow the surgical drape weave. Other contacts stay at the lip.
    pub fn channel(&self, i: usize) -> f32 {
        if i % 4 == 1 { self.beads[i].sqrt() } else { (self.beads[i] - 0.55) * 0.56 }
    }
    pub fn direction(&self, i: usize) -> f32 {
        if i % 4 == 1 {
            if i == 1 { 1. } else { -1. }
        } else if self.beads[i] < 0.71 {
            -1.
        } else {
            1.
        }
    }

    pub fn towel(&mut self) {
        if self.soak >= MAX_SOAK {
            self.towels += 1;
            self.soak = 0.;
        }
        self.control = 3.5;
        for p in &mut self.drops {
            if p.settled {
                p.radius = 0.;
            }
        }
    }

    pub fn impact(&mut self, speed: f32) {
        self.value = (self.value + 3. + speed.min(1.) * 7.).min(100.);
        self.peak = self.peak.max(self.value);
    }

    #[expect(clippy::too_many_arguments, reason = "Keep meter inputs independent of procedure state")]
    pub fn advance(
        &mut self,
        dt: f32,
        open: bool,
        active: bool,
        recovery: bool,
        stress: f32,
        stability: f32,
        accuracy: i32,
    ) {
        self.control = (self.control - dt).max(0.);
        if !open && self.value == 0. {
            return;
        }
        let load = 0.54 + stress * 0.016 + (100. - stability) * 0.013 + (100 - accuracy) as f32 * 0.018;
        let rate = if recovery {
            -13.
        } else if active {
            -3.2
        } else if open {
            load
        } else {
            0.
        };
        let absorb = if self.value > 0. && self.soak < MAX_SOAK {
            (1. - self.soak * 0.007) * if self.control > 0. { 10. } else { 0.22 }
        } else {
            0.
        };
        self.soak = (self.soak + absorb * dt * 2.4).min(MAX_SOAK);
        self.value = (self.value + dt * (rate - absorb)).clamp(0., 100.);
        self.peak = self.peak.max(self.value);
    }

    pub fn needs_towel(&self) -> bool {
        self.soak >= MAX_SOAK || (self.value >= 4. && self.control <= 0.)
    }

    pub fn warning(&self) -> &'static str {
        if self.soak >= MAX_SOAK {
            "SWAP SURGICAL TOWEL"
        } else if self.value >= CRITICAL {
            "CRITICAL / USE SURGICAL TOWEL"
        } else if self.value >= 40. {
            "USE SURGICAL TOWEL"
        } else {
            ""
        }
    }
}

#[derive(Component)]
pub(super) struct Glove;

pub(super) fn spawn(commands:&mut Commands,parent:Entity,mesh:Handle<Mesh>,materials:&mut Assets<StandardMaterial>) {
    let glove=materials.add(StandardMaterial {base_color:Color::srgb_u8(67,115,113),perceptual_roughness:0.92,..default()});
    commands.spawn((ChildOf(parent),Glove,Mesh3d(mesh),MeshMaterial3d(glove),
        Transform::default(),Visibility::Hidden,bevy::light::NotShadowCaster));
}

pub(super) fn hand(
    work: Res<Workspace>,
    models: Query<(&super::tools::Model, &Transform), Without<Glove>>,
    mut glove: Single<(&mut Transform, &mut Visibility), With<Glove>>,
) {
    let bench = work.bench(Room3d::Op);
    let held = bench.held();
    let on_patient = bench.poses().any(|(t, _, _, side)| side && Some(t.id) == held);
    glove.1.set_if_neq(if on_patient { Visibility::Inherited } else { Visibility::Hidden });
    // Follow the rendered grip even while the jaws are lifted off the work plane.
    if on_patient && let Some((id, pose)) = models.iter().find(|(t, _)| Some(t.0) == held) {
        glove.0.set_if_neq(
            Transform::from_translation(pose.transform_point(id.0.def().grip))
                .with_rotation(pose.rotation)
                .with_scale(vec3(0.054, 0.032, 0.060)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn droplets_launch_from_contact_once_and_fall_or_leave_the_field() {
        use super::super::{
            cases::{Case, CaseVisibility},
            seam::Incision,
        };
        let case =
            (0..500).map(Case::first).find(|c| c.def.visibility == CaseVisibility::InternalHidden).unwrap();
        let c = &case.plan.closure;
        let mut loss = Loss::new(14);
        let mut cut = Incision::default();
        for _ in 0..4 {
            loss.flow(&cut, 0., 0.016, true);
            loss.droplets(&cut, c, true, 0.016);
        }
        assert!(loss.drops.iter().all(|d| d.radius == 0.));
        cut.path.mask = u32::MAX;
        cut.spread = 1.;
        loss.trace(1.);
        loss.flow(&cut, 0., 0.016, true);
        loss.droplets(&cut, c, true, 0.016);
        let first = loss.drops[0];
        assert!(first.radius > 0. && (first.at.y - c.site.height(first.at.xz())).abs() < 0.003);
        loss.droplets(&cut, c, true, 0.016);
        assert!(loss.drops[0].at.y > first.at.y);
        for _ in 0..24 {
            loss.droplets(&cut, c, false, 0.016);
        }
        assert!(loss.drops.iter().all(|d| d.radius == 0. || d.settled));
        assert!(loss.drops.iter().any(|d| d.settled));
        assert!(Loss::new(14).drops.iter().all(|d| d.radius == 0.));
    }

    #[test]
    fn contact_retains_tangential_motion_then_stops_without_idle_emission() {
        let c = super::super::cases::Case::first(31);
        let mut site = c.plan.closure.site;
        site.angle = 0.;
        site.seat = Vec2::ZERO;
        let mut drop = Drop::launch(site, Vec2::ZERO, vec3(0.18, -0.2, 0.), 0.002);
        drop.tick(site, 1. / 120.);
        let at = drop.at;
        assert!(!drop.settled && drop.velocity.x > 0. && drop.velocity.x < 0.18);
        drop.tick(site, 0.1);
        assert!(drop.settled && drop.at.x > at.x);
        let rest = drop.at;
        drop.tick(site, 0.1);
        assert_eq!(drop.at, rest);
    }

    #[test]
    fn contact_trace_outlasts_a_towel_swap_but_not_admission() {
        let mut loss=Loss::new(1);
        loss.impact(1.);
        assert_eq!(loss.trace_end,0.);
        loss.trace(0.48);
        loss.soak=100.;
        loss.towel();
        assert_eq!(loss.trace_end,0.48);
        assert_eq!(Loss::new(2).trace_end,0.);

    }
}
