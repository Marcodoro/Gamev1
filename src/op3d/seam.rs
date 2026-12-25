//! Socket-plane geometry shared by presentation, direct picking and closure.
use super::{patient::Socket, procedure::Object};
use bevy::prelude::*;

pub(super) const MAX_PAIRS: usize = 8;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Opening {
    Intact,
    Sleeve(Vec2),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RevealSpec {
    AlwaysVisible,
    // Length and final width are shared with the closure rim. The local X
    // direction follows the socket, object yaw and this extra site rotation.
    ProgressiveSlit { axis: f32, unlock: f32 },
}
impl RevealSpec {
    pub fn progressive(self) -> bool {
        matches!(self, Self::ProgressiveSlit { .. })
    }
    pub fn ready(self, t: f32) -> bool {
        match self {
            Self::AlwaysVisible => true,
            Self::ProgressiveSlit { unlock, .. } => t >= unlock,
        }
    }
    pub fn axis(self) -> f32 {
        match self {
            Self::AlwaysVisible => 0.,
            Self::ProgressiveSlit { axis, .. } => axis,
        }
    }
    pub fn width(self, progress: f32) -> f32 {
        if self.ready(progress) {
            1.
        } else {
            (progress * 1.35).min(1.).sqrt()
        }
    }
}
#[derive(Clone, Copy)]
pub struct ClosureSpec {
    pub half: Vec2,
    pub pairs: usize,
    pub min_required_pairs: usize,
    pub shortcut_suspicion: i32,
    pub pitch: f32,
    pub thread: f32,
    pub closed_width: f32,
}
impl ClosureSpec {
    pub fn minimum(self) -> usize {
        self.min_required_pairs.clamp(1, self.pairs)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ClosureOutcome {
    pub pairs_done: usize,
    pub pairs_required: usize,
    pub closed_early: bool,
    pub shortcut_suspicion: i32,
}
impl ClosureOutcome {
    pub fn early(self) -> bool {
        self.closed_early
    }
}
impl std::fmt::Display for ClosureOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.early() {
            write!(f, "{}/{} pairs — optimistic", self.pairs_done, self.pairs_required)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct SiteProfile {
    pub opening: Opening,
    pub reveal: RevealSpec,
    pub closure: ClosureSpec,
    pub aorta: Option<super::cases::AortaSpec>,
    pub eye: Vec3,
    pub fov: f32,
}
impl std::ops::Deref for SiteProfile {
    type Target = ClosureSpec;
    fn deref(&self) -> &ClosureSpec {
        &self.closure
    }
}
pub(super) const STANDARD: SiteProfile = SiteProfile {
    opening: Opening::Intact,
    aorta: None,
    reveal: RevealSpec::AlwaysVisible,
    closure: ClosureSpec {
        half: Vec2::new(0.038, 0.013),
        pairs: 5,
        min_required_pairs: 2,
        shortcut_suspicion: super::chart::EARLY_CLOSE_SUSPICION,
        pitch: 0.014,
        thread: 0.00165,
        closed_width: 0.002,
    },
    eye: Vec3::new(0., 0.202, 0.066),
    fov: 27.,
};
pub(super) const INTERNAL: SiteProfile = SiteProfile {
    aorta: Some(super::cases::AORTA),
    reveal: RevealSpec::ProgressiveSlit {
        axis: 0.,
        unlock: 0.95,
    },
    ..STANDARD
};

// Socket supplies region, pivot, local origin and tangent yaw (+Y normal).
// Seat and rotation are relative to that frame, never to a particular mesh.
#[derive(Clone, Copy)]
pub(super) struct SiteAnchor {
    pub profile: SiteProfile,
    pub seat: Vec2,
    pub radius: f32,
    pub angle: f32,
}
impl SiteAnchor {
    pub fn new(profile: SiteProfile, object: Object) -> Self {
        assert!((1..=MAX_PAIRS).contains(&profile.pairs) && profile.pitch > 0.);
        assert!((profile.pairs - 1) as f32 * profile.pitch < 2. * profile.half.x);
        Self {
            profile,
            seat: object.offset,
            radius: 0.058,
            angle: object.angle,
        }
    }
    pub fn local(self, s: &Socket, height: f32) -> Transform {
        Transform::from_translation(s.local_offset + Vec3::Y * height)
            .with_rotation(Quat::from_rotation_y(s.yaw))
            * self.frame()
    }
    pub fn frame(self) -> Transform {
        Transform::from_xyz(self.seat.x, 0., self.seat.y)
            .with_rotation(Quat::from_rotation_y(self.angle))
    }
    // The local work plane touches the crest at the selected seat. Exam uses the garment frame.
    pub fn tangent(self) -> Transform {
        self.frame()
    }
    pub fn height(self, p: Vec2) -> f32 {
        super::geometry::facet(
            self.seat.y + self.angle.cos() * p.y - self.angle.sin() * p.x,
            self.radius,
        )
    }
    // One cross-section drives the two panels, walls, transfer and suture positions.
    pub fn section(self, cut: &Incision, c: &Closure, cutting: bool, u: f32) -> (f32, f32) {
        let x = (u * 2. - 1.) * self.profile.half.x;
        let (mid, width) = if cutting {
            (
                cut.centre(u),
                self.profile.half.y * cut.spread * cut.path.aperture(u),
            )
        } else {
            (c.mid(x), c.width())
        };
        (mid, width * rim_factor(2. * u - 1.))
    }
    pub fn plane(self, point: Vec2) -> Vec2 {
        Vec2::from_angle(self.angle).rotate(point - self.seat)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AccessMode {
    None,
    ScalpelIncision,
}

pub const SAMPLES: usize = 32;

// Fixed samples in site space. Coverage, not drag direction, determines completion.
// One column lookup serves the marker, blade, contact effects and the paired rims.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Stroke {
    pub z: [f32; SAMPLES],
    pub mask: u32,
}
impl Stroke {
    fn index(t: f32) -> usize {
        (t.clamp(0., 1.) * (SAMPLES - 1) as f32).round() as usize
    }
    pub fn contains(&self, t: f32) -> bool {
        self.mask & (1 << Self::index(t)) != 0
    }
    // Taper both moving ends over the last three touched columns. Only
    // neighbours in the stroke matter, including after a lift or reversal.
    fn aperture(&self, t: f32) -> f32 {
        let i = Self::index(t);
        for (r, scale) in [0., 0.26, 0.65, 0.9].into_iter().enumerate() {
            let a = i.saturating_sub(r);
            let b = (i + r).min(SAMPLES - 1);
            if self.mask & (1 << a) == 0 || self.mask & (1 << b) == 0 {
                return scale;
            }
        }
        1.
    }
    pub fn sample(&self, t: f32) -> f32 {
        let i = t.clamp(0., 1.) * (SAMPLES - 1) as f32;
        let a = i as usize;
        self.z[a].lerp(self.z[(a + 1).min(SAMPLES - 1)], i - a as f32)
    }
    fn paint(&mut self, a: Vec2, b: Vec2, dull: bool) {
        let (a, b) = if a.x > b.x { (b, a) } else { (a, b) };
        let lo = Self::index(a.x);
        let hi = Self::index(b.x);
        for i in lo..=hi {
            self.mask |= 1 << i;
            let f = (i as f32 / (SAMPLES - 1) as f32 - a.x) / (b.x - a.x).max(0.00001);
            let z = a.y.lerp(b.y, f.clamp(0., 1.));
            // A worn edge catches and releases under lateral load. Sample by
            // distance, so a fast swipe and many small moves leave the same teeth.
            let chatter = if dull {
                const TEETH: [f32; 6] = [0., 0.6, -0.8, 0.2, -0.4, 1.];
                TEETH[i % TEETH.len()] * (0.0015 - z.abs()*0.06).max(0.)
            } else { 0. };
            self.z[i] = z + chatter;
        }
    }
    fn coverage(&mut self) -> f32 {
        // Allow a slight miss at either end. Interior gaps still need contact.
        if self.mask & 2 != 0 && self.mask & 1 == 0 {
            self.mask |= 1;
            self.z[0] = self.z[1];
        }
        if self.mask & (1 << 30) != 0 && self.mask & (1 << 31) == 0 {
            self.mask |= 1 << 31;
            self.z[31] = self.z[30];
        }
        self.mask.count_ones() as f32 / SAMPLES as f32
    }
}

#[derive(Default)]
pub(super) struct Incision {
    pub mark: f32,
    pub progress: f32,
    pub spread: f32,
    pub ink: Stroke,
    pub path: Stroke,
    pub tip: Option<Vec2>,
    pub dragging: bool,
    pub dull: bool,
    pub hint: bool,
    previous: Option<Vec2>,
    pull: f32,
    base_spread: f32,
    pub deviation: f32,
}
impl Incision {
    pub fn cancel(&mut self) {
        self.dragging = false;
        self.tip = None;
        self.previous = None;
        self.hint = false;
    }
    pub fn drawing(&self) -> bool {
        self.mark < 1.
    }
    pub fn complete(&self) -> bool {
        self.progress >= 1.
    }
    pub fn front(&self) -> f32 {
        if self.drawing() {
            self.mark
        } else {
            self.progress
        }
    }
    pub fn centre(&self, t: f32) -> f32 {
        self.path.sample(t) * (1. - self.spread * 0.92)
    }
    pub fn stroke_start(&self, site: SiteAnchor) -> Option<Vec2> {
        self.previous.map(|p| vec2((p.x * 2. - 1.) * site.profile.half.x, p.y))
    }

    pub fn bound(site: SiteAnchor, mut p: Vec2) -> Vec2 {
        let h = site.profile.half.x;
        p.x = p.x.clamp(-h, h);
        let extent = 0.024 - 0.005 * (p.x / h).powi(4);
        let (sin, cos) = site.angle.sin_cos();
        let z0 = if cos.abs() >= sin.abs() { (site.seat.y - sin * p.x) / cos } else { 0. };
        p.y = p.y.clamp(-extent - z0, extent - z0);
        p
    }

    pub fn drag(
        &mut self,
        site: SiteAnchor,
        point: Option<Vec2>,
        press: bool,
        down: bool,
        dt: f32,
    ) {
        let Some(mut p) = point.filter(|p| p.is_finite()) else {
            self.cancel();
            return;
        };
        let h = site.profile.half.x;
        let t = (p.x / h * 0.5 + 0.5).clamp(0., 1.);
        if !down {
            self.dragging = false;
            self.previous = None;
        }
        if press && down {
            self.dragging = p.x.abs() < h + 0.011 && p.y.abs() <= 0.023;
            self.hint = !self.dragging;
            self.previous = None;
            self.pull = p.y;
            self.base_spread = self.spread;
        }
        // Only the physical edge of the field limits the tool. Neither pass
        // magnets to the guide. Lifting/repressing cannot join distant points.
        p = Self::bound(site, p);
        // A sideways pull on a previously cut portion still spreads the rims.
        if self.dragging && !self.drawing() && self.path.contains(t) {
            self.spread = self
                .spread
                .max((self.base_spread + (p.y - self.pull).abs() / 0.022).min(1.));
        }
        if self.dragging {
            let sample = vec2(t, p.y);
            if let Some(last) = self.previous.replace(sample) {
                let drawing = self.drawing();
                let (stroke, pass) = if drawing {
                    (&mut self.ink, &mut self.mark)
                } else {
                    (&mut self.path, &mut self.progress)
                };
                stroke.paint(last, sample, !drawing && self.dull);
                *pass = stroke.coverage();
                if !drawing {
                    if site.profile.reveal.ready(*pass) {
                        // Only one column can be missing at the 95% handoff.
                        for i in 1..SAMPLES - 1 {
                            if stroke.mask & (1 << i) == 0 {
                                stroke.z[i] = (stroke.z[i - 1] + stroke.z[i + 1]) * 0.5;
                            }
                        }
                        stroke.mask = u32::MAX;
                        *pass = 1.;
                    }
                    self.spread = self.spread.max(site.profile.reveal.width(*pass));
                }
                if *pass >= 1. {
                    self.dragging = false;
                    self.previous = None;
                    if !drawing {
                        let mut err = 0.;
                        for i in 0..SAMPLES {
                            let z = self.path.z[i];
                            let slope = (z - self.path.z[i.saturating_sub(1)]).abs();
                            err += 0.45 * z.abs() + 0.55 * (z - self.ink.z[i]).abs() + slope * 1.35;
                        }
                        self.deviation = (err / (SAMPLES as f32 * 0.009)).min(1.);
                    }
                }
            }
        }
        if self.dull && self.dragging && !self.drawing() && self.path.contains(t) {
            p.y = self.path.sample(t);
        }
        self.tip = Some(if self.dragging || press {
            p
        } else {
            self.tip.unwrap_or(p).lerp(p, 1. - (-35. * dt).exp())
        });
    }
}
pub(super) fn rim_factor(x: f32) -> f32 {
    let t = (1. - x.abs()).max(0.);
    (t * 5.7).min(0.484 + t * 1.83).min(0.78 + t * 0.49).min(1.)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Edge {
    pub pair: usize,
    pub side: bool,
}
impl Edge {
    pub fn opposite(self) -> Self {
        Self {
            side: !self.side,
            ..self
        }
    }
}

pub(super) struct Closure {
    pub site: SiteAnchor,
    pub origin: Vec2,
    pub path: Stroke,
    closed: u16,
    pub selected: Option<Edge>,
    pub hover: Option<Edge>,
    pub tip: Option<Vec2>,
    pub armed: bool,
    pub rejected: f32,
    draw: f32,
    hold: f32,
}

impl Closure {
    pub fn new(site: SiteAnchor) -> Self {
        Self {
            site,
            origin: Vec2::ZERO,
            path: Stroke::default(),
            closed: 0,
            selected: None,
            hover: None,
            tip: None,
            armed: false,
            rejected: 0.,
            draw: 0.,
            hold: 0.,
        }
    }
    pub const MAX_REPAIR_PAIRS: usize = 2;

    pub fn repair(mut site: SiteAnchor, at: Vec2, requested: usize) -> Self {
        let pairs = requested.clamp(1, Self::MAX_REPAIR_PAIRS);
        site.profile.closure = ClosureSpec {
            half: vec2(0.018, 0.006), pitch: 0.012, pairs, min_required_pairs: pairs,
            ..site.profile.closure
        };
        let mut repair = Self::new(site);
        repair.origin = at;
        repair
    }
    pub fn count(&self) -> usize {
        self.closed.count_ones() as usize
    }
    pub fn progress(&self) -> f32 {
        self.count() as f32 / self.site.profile.pairs as f32
    }
    pub fn complete(&self) -> bool {
        self.count() == self.site.profile.pairs
    }
    pub fn done(&self, i: usize) -> bool {
        i < self.site.profile.pairs && self.closed & (1 << i) != 0
    }
    pub fn width(&self) -> f32 {
        self.site
            .profile
            .half
            .y
            .lerp(self.site.profile.closed_width, self.draw)
    }
    pub fn mid(&self, x: f32) -> f32 {
        self.origin.y + self.path.sample((x-self.origin.x) / self.site.profile.half.x * 0.5 + 0.5) * 0.08
    }
    pub fn point(&self, e: Edge) -> Vec2 {
        let p = self.site.profile;
        let x = self.origin.x + (e.pair as f32 - (p.pairs - 1) as f32 * 0.5) * p.pitch;
        vec2(
            x,
            self.mid(x) + self.width() * rim_factor((x-self.origin.x) / p.half.x) * if e.side { 1. } else { -1. },
        )
    }
    // The global frame includes the socket pivot, breathing and both yaw offsets.
    pub fn project(&self, ray: Ray3d, frame: &GlobalTransform) -> Option<Vec2> {
        let inverse = frame.affine().inverse();
        let origin = inverse.transform_point3(ray.origin);
        let dir = inverse.transform_vector3(*ray.direction);
        if dir.y >= -0.001 || origin.y < super::fx::THREAD_Y {
            return None;
        }
        let mut p = (origin + dir * ((super::fx::THREAD_Y - origin.y) / dir.y)).xz();
        // One correction for the curved crown, with constant cost per ray.
        p = (origin + dir * ((self.site.height(p) + super::fx::THREAD_Y - origin.y) / dir.y)).xz();
        p.abs().cmple(vec2(0.085, 0.038)).all().then_some(p)
    }
    pub fn hit(&self, p: Vec2) -> Option<Edge> {
        let spec = self.site.profile;
        let i = ((p.x-self.origin.x) / spec.pitch + (spec.pairs - 1) as f32 * 0.5).round();
        if !(0.0..spec.pairs as f32).contains(&i) || (p.y - self.mid(p.x)).abs() < 0.0005 {
            return None;
        }
        let edge = Edge {
            pair: i as usize,
            side: p.y > self.mid(self.origin.x + (i - (spec.pairs - 1) as f32 * 0.5) * spec.pitch),
        };
        super::field::eye_contact(p, self.point(edge), spec.pitch).then_some(edge)
    }
    pub fn cancel(&mut self) {
        self.selected = None;
        self.hover = None;
        self.tip = None;
    }
    pub fn pointer(&mut self, p: Option<Vec2>, press: bool, release: bool) {
        if self.complete() || !self.armed {
            return;
        }
        let hit = p.and_then(|pt| self.hit(pt));
        self.hover =
            hit.filter(|e| !self.done(e.pair) && self.selected.is_none_or(|a| a.pair == e.pair));
        self.tip = p;
        if press || release && self.selected.is_some() && hit != self.selected {
            self.select(hit);
        }
    }
    fn select(&mut self, hit: Option<Edge>) {
        let first = self.selected.take();
        if let Some(e) = hit
            && e.pair < self.site.profile.pairs
            && !self.done(e.pair)
        {
            if first.is_none() {
                self.selected = Some(e);
                self.rejected = 0.;
                return;
            }
            if first == Some(e.opposite()) {
                self.closed |= 1 << e.pair;
                self.rejected = 0.;
                if self.complete() {
                    self.cancel();
                }
                return;
            }
        }
        self.rejected = 0.65;
    }
    pub fn can_finish(&self) -> bool {
        self.count() >= self.site.profile.minimum()
    }
    // Freeze the actual stitch mask, including any gaps, through recovery.
    pub fn accept(&mut self) -> Option<ClosureOutcome> {
        if !self.can_finish() {
            return None;
        }
        self.cancel();
        self.armed = false;
        self.draw = self.progress();
        Some(ClosureOutcome {
            pairs_done: self.count(), pairs_required: self.site.profile.pairs,
            closed_early: !self.complete(), shortcut_suspicion: self.site.profile.shortcut_suspicion,
        })
    }
    pub fn advance(&mut self, dt: f32) -> bool {
        self.rejected = (self.rejected - dt).max(0.);
        let goal = self.progress();
        self.draw = self.draw.lerp(goal, 1. - (-17. * dt).exp());
        if goal - self.draw < 0.001 {
            self.draw = goal;
        }
        if self.complete() {
            self.hold += dt;
        }
        self.hold >= 0.78
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fresh() -> Closure {
        let mut c = Closure::new(SiteAnchor::new(STANDARD, Object::new(1, 1, false, &[])));
        c.armed = true;
        c
    }
    #[test]
    fn projected_edges_match_a_translated_rotated_surface() {
        let c = fresh();
        let pose = Transform::from_xyz(0.19, 1.08, -0.15)
            .with_rotation(Quat::from_rotation_y(0.23) * Quat::from_rotation_x(0.08));
        let frame = GlobalTransform::from(pose);
        let eye = pose.transform_point(c.site.profile.eye);
        for pair in 0..c.site.profile.pairs {
            for side in [true, false] {
                let edge = Edge { pair, side };
                let p = c.point(edge);
                let goal = pose.transform_point(vec3(p.x, super::super::fx::THREAD_Y, p.y));
                let ray = Ray3d::new(eye, Dir3::new(goal - eye).unwrap());
                assert_eq!(c.project(ray, &frame).and_then(|pt| c.hit(pt)), Some(edge));
            }
        }
    }

    #[test]
    fn pair_validation_drag_and_two_clicks() {
        let mut c = fresh();
        let a = Edge {
            pair: 2,
            side: false,
        };
        let b = a.opposite();
        let other = Edge {
            pair: 3,
            side: true,
        };
        for bad in [
            Some(a),
            Some(other),
            Some(Edge {
                pair: usize::MAX,
                side: true,
            }),
            None,
        ] {
            c.select(Some(a));
            c.select(bad);
            assert!(c.selected.is_none() && c.count() == 0 && c.rejected > 0.);
        }
        assert_eq!(c.hit(Vec2::splat(1.)), None);
        c.pointer(Some(c.point(a)), true, false);
        c.pointer(Some(c.point(b)), false, true);
        assert!(c.done(2));
        c.select(Some(b));
        assert!(c.selected.is_none());
        for edge in [other, other.opposite()] {
            c.pointer(Some(c.point(edge)), true, false);
            c.pointer(Some(c.point(edge)), false, true);
        }
        assert_eq!(c.count(), 2);
        c.select(Some(Edge {
            pair: 0,
            side: false,
        }));
        c.cancel();
        assert!(c.selected.is_none() && c.tip.is_none() && c.hover.is_none());
        assert_eq!(c.count(), 2);
    }
    #[test]
    fn narrowing_is_monotone_and_final_view_holds() {
        let mut c = fresh();
        assert_eq!(c.progress(), 0.);
        let mut width = c.width();
        for pair in 0..STANDARD.pairs {
            let a = Edge { pair, side: true };
            for e in [a, a.opposite()] {
                assert_eq!(c.hit(c.point(e)), Some(e));
                c.select(Some(e));
            }
            assert_eq!(c.progress(), (pair + 1) as f32 / STANDARD.pairs as f32);
            for _ in 0..30 {
                assert!(!c.advance(1. / 60.));
                assert!(c.width() <= width);
                width = c.width();
            }
        }
        assert_eq!(c.progress(), 1.);
        assert!((c.width() - 0.002).abs() < 0.00001);
        assert!(c.advance(0.31));
        assert_eq!(fresh().width(), STANDARD.half.y);
    }
}
