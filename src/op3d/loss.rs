//! Contact-fed surface transport and a finite pool of local, short-range droplets.
use bevy::prelude::*;
use super::{Workspace,Room3d};

const MAX_SOAK: f32 = 100.;
const CRITICAL: f32 = 85.;

// Two beads per blade sample plus one small, independent release pulse
// per extractable piece. No recycling or emission on idle frames.
const CUT_DROPS: usize = 18;
const RELEASE: usize = 5;
pub const DROPS: usize = CUT_DROPS + 2 * RELEASE;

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
                self.settled = true;
                return;
            }
        }
    }
}

pub(super) struct Loss {
    pub value: f32,
    pub peak: f32,
    pub soak: f32,
    pub towels: u32,
    pub control: f32,
    pub trace_end: f32,
    pub beads: [f32; 9],
    pub wick: [f32; 9],
    snag: Option<usize>,
    pub drops: [Drop; DROPS],
    emitted: u16,
}

impl Loss {
    pub fn new(seed: u64) -> Self {
        let mut dice = super::patient::Dice(seed ^ 0x4288_af37);
        Self {
            value: 0.,
            peak: 0.,
            soak: 0.,
            towels: 1,
            control: 0.,
            trace_end: 0.,
            wick: [0.; 9],
            snag: None,
            drops: [Drop::default(); DROPS],
            emitted: 0,
            beads: std::array::from_fn(|_| 0.55 + (dice.next() % 46) as f32 * 0.01),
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
    pub fn flow(&mut self, cut: &super::seam::Incision, dt: f32, open: bool) {
        if !open || self.trace_end == 0. {
            return;
        }
        for (i, wet) in self.wick.iter_mut().enumerate() {
            if self.snag != Some(i) && !cut.path.contains((i as f32 + self.beads[i] - 0.16) / 9.) {
                continue;
            }
            let rate = self.beads[i] * (0.39 + cut.deviation * 0.52 + self.value * 0.012);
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
            let noise = self.beads[(i + first) % 9];
            let side = if i % 2 == 0 { 1. } else { -1. };
            let at = vec2(x, c.mid(x) + side * edge);
            self.drops[first + i] = Drop::launch(
                c.site,
                at,
                vec3((noise - 0.77) * 1.24, 0.42 + 0.20 * noise, side * (0.14 + i as f32 * 0.044)),
                0.0014 + noise * 0.0012,
            );
        }
    }

    // Each newly contacted sample can displace two small beads once. Idle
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
            if self.emitted & (1 << i) != 0 || self.wick[i] <= 0. {
                continue;
            }
            self.emitted |= 1 << i;
            let u = self.source(i);
            let dir = self.direction(i);
            let (mid, w) = c.site.section(cut, c, cutting, u);
            let p = vec2((2. * u - 1.) * c.site.profile.half.x, mid + w * dir);
            for j in 0..2 {
                let k = i * 2 + j;
                let noise = self.beads[(i + 3 * j) % 9];
                let r = (0.00155 + 0.0011 * noise) * (1. - j as f32 * 0.23);
                // Vary the arc, with one shorter landing near the rim and
                // one farther out toward the reinforced textile.
                let v = vec3(
                    (noise - 0.77) * 1.15,
                    0.35 + 0.22 * noise,
                    dir * (0.11 + 0.067 * noise + j as f32 * 0.17),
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
            loss.flow(&cut, 0.016, true);
            loss.droplets(&cut, c, true, 0.016);
        }
        assert!(loss.drops.iter().all(|d| d.radius == 0.));
        cut.path.mask = u32::MAX;
        cut.spread = 1.;
        loss.trace(1.);
        loss.flow(&cut, 0.016, true);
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
