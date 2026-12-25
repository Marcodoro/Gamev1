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
    pub hazards: &'static [super::cases::SurgicalHazardSpec],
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
    hazards: &[],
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
    hazards: &[super::cases::AORTA],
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

// The fitted opening and closure rims use a compact cross-section cache.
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
    fn paint(&mut self, a: Vec2, b: Vec2) {
        let (a, b) = if a.x > b.x { (b, a) } else { (a, b) };
        for i in Self::index(a.x)..=Self::index(b.x) {
            self.mask |= 1 << i;
            let f = (i as f32 / (SAMPLES - 1) as f32 - a.x) / (b.x - a.x).max(0.00001);
            self.z[i] = a.y.lerp(b.y, f.clamp(0., 1.));
        }
    }
}

// One bounded 2D contact map per pen/edge. No polyline search, and crossing
// a previous stroke or drawing vertically never erases earlier marks.
const ROWS: usize = 48;
const COLS: usize = ROWS * 2;
const MIN_MARK: f32 = 0.012;
const SAMPLE_SPACING: f32 = 0.00065;
const INK_TOLERANCE: i32 = 3;
const TRAUMA_UNIT: f32 = 0.012;

struct Trace([u128; ROWS]);
impl Default for Trace {
    fn default() -> Self { Self([0; ROWS]) }
}
impl Trace {
    fn cell(uv: Vec2) -> IVec2 {
        (uv * vec2((COLS - 1) as f32, (ROWS - 1) as f32)).round().as_ivec2()
    }
    fn put(&mut self, uv: Vec2) {
        let p = Self::cell(uv.clamp(Vec2::ZERO, Vec2::ONE));
        self.0[p.y as usize] |= 1 << p.x;
    }
    fn near(&self, uv: Vec2, margin: i32) -> bool {
        if !uv.cmpge(Vec2::ZERO).all() || !uv.cmple(Vec2::ONE).all() { return false; }
        let p = Self::cell(uv);
        let mask = ((1u128 << (margin * 2 + 1)) - 1) << (p.x - margin).max(0);
        ((p.y - margin).max(0)..=(p.y + margin).min(ROWS as i32 - 1))
            .any(|i| self.0[i as usize] & mask != 0)
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub(super) struct CutQuality {
    pub travel: f32,
    pub off_line: f32,
    pub mistakes: u16,
    pub trauma: f32,
}
impl CutQuality {
    pub fn deviation(self) -> f32 {
        (self.off_line / self.travel.max(SAMPLE_SPACING)).clamp(0., 1.)
    }
}

#[derive(Default)]
pub(super) struct Incision {
    pub mark: f32,
    pub progress: f32,
    pub spread: f32,
    pub path: Stroke,
    pub tip: Option<Vec2>,
    pub dragging: bool,
    pub hint: bool,
    pub revision: u32,
    pub edge_loss: f32,
    ink: Trace,
    cuts: Trace,
    mark_len: f32,
    previous: Option<Vec2>,
    previous_dir: Option<Vec2>,
    outside_ink: bool,
    reached: bool,
    pull: f32,
    base_spread: f32,
}

use super::cases::CaseAnatomySpec;

impl Incision {
    pub fn cancel(&mut self) {
        self.dragging = false;
        self.tip = None;
        self.previous = None;
        self.previous_dir = None;
        self.hint = false;
    }
    pub fn clear_mark(&mut self) {
        if self.progress == 0. {
            let revision = self.revision.wrapping_add(1);
            *self = Self { revision, ..Default::default() };
        }
    }
    pub fn drawing(&self) -> bool { self.mark < 1. }
    pub fn complete(&self) -> bool { self.progress >= 1. }

    pub fn centre(&self, t: f32) -> f32 {
        self.path.sample(t) * (1. - self.spread * 0.92)
    }
    pub fn stroke_start(&self) -> Option<Vec2> { self.previous }

    pub fn pigment(&self, uv: Vec2) -> Option<u32> {
        if self.cuts.near(uv, 1) { Some(0x754c40) }
        else if self.ink.near(uv, 1) { Some(0x273b42) }
        else { None }
    }

    pub fn lift(&mut self) {
        if self.mark_len >= MIN_MARK { self.mark = 1.; }
        if self.reached {
            self.progress = 1.;
            self.spread = 1.;
        }
        self.cancel();
    }

    pub fn begin(&mut self, point: Vec2, anatomy: &CaseAnatomySpec) {
        self.cancel();
        self.dragging = point.abs().cmple(anatomy.half + Vec2::splat(0.005)).all();
        self.hint = !self.dragging;
        if self.dragging {
            let p = point.clamp(-anatomy.half, anatomy.half);
            self.previous = Some(p);
            self.tip = Some(p);
            self.pull = p.y;
            self.base_spread = self.spread;
        }
    }

    // Only the field boundary limits the tool. Ink is read for grading and
    // display, never to alter the velocity, contact point or direction.
    pub fn segment(&mut self, a: &CaseAnatomySpec, end: Vec2, tool: super::tools::ToolSpec, grade: &mut CutQuality) {
        let Some(start) = self.previous.replace(end) else { return };
        let delta = end - start;
        let length = delta.length();
        if length < 1e-6 { return; }
        let steps = (length / SAMPLE_SPACING).ceil() as usize;
        let direction = delta / length;
        let distance = length / steps as f32;
        self.tip = Some(end);
        self.revision = self.revision.wrapping_add(1);
        if self.drawing() {
            for i in 0..=steps {
                self.ink.put(a.normalized(start.lerp(end, i as f32 / steps as f32)));
            }
            self.mark_len += length;
            self.mark = (self.mark_len / MIN_MARK).min(0.99);
            return;
        }
        let target = a.target_zone;
        let closest = start + direction * (target.center - start).dot(direction).clamp(0., length);
        self.reached |= closest.distance(target.center) <= target.radius + tool.cut_width * 0.5;
        let kink = self.previous_dir.replace(direction).is_some_and(|d| d.dot(direction) < 0.25);
        if kink {
            grade.mistakes = grade.mistakes.saturating_add(1);
            grade.trauma += tool.off_line_trauma_mult * 0.5;
        }
        for i in 1..=steps {
            let uv = a.normalized(start.lerp(end, i as f32 / steps as f32));
            let off = !self.ink.near(uv, INK_TOLERANCE);
            let extra = grade.travel > a.half.x * 2.;
            if off && !self.outside_ink { grade.mistakes = grade.mistakes.saturating_add(1); }
            self.outside_ink = off;
            if off { grade.off_line += distance; }
            if off || extra {
                grade.trauma += distance * tool.off_line_trauma_mult / TRAUMA_UNIT;
            }
            grade.travel += distance;
            self.cuts.put(uv);
        }
        let column = |p: Vec2| vec2(a.normalized(p).x, p.y);
        self.path.paint(column(start), column(end));
        self.edge_loss = tool.edge_loss;
        let travel = grade.travel / (a.half.x * 2.);
        self.progress = travel.min(0.94);
        self.spread = self.spread.max((self.base_spread + (end.y - self.pull).abs() / 0.022).min(1.))
            .max(a.anchor.profile.reveal.width(self.progress));
        if self.reached && a.anchor.profile.reveal.ready(travel) { self.lift(); }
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
