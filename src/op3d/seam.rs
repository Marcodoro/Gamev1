//! Socket-plane geometry shared by presentation, direct picking and closure.
use super::{patient::Socket, procedure::Object};
use bevy::prelude::*;

pub(super) const MAX_PAIRS: usize = 8;
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Opening {
    Intact,
    Sleeve(Vec2),
}

#[derive(Clone, Copy)]
pub(super) struct SiteProfile {
    pub opening: Opening,
    pub half: Vec2,
    pub pairs: usize,
    pub pitch: f32,
    pub eye: Vec3,
    pub fov: f32,
}
pub(super) const STANDARD: SiteProfile = SiteProfile {
    opening: Opening::Intact,
    half: Vec2::new(0.038, 0.013),
    pairs: 5,
    pitch: 0.014,
    eye: Vec3::new(0., 0.202, 0.066),
    fov: 27.,
};

// Socket supplies region, pivot, local origin and tangent yaw (+Y normal).
// Seat and rotation are relative to that frame, never to a particular mesh.
#[derive(Clone, Copy)]
pub(super) struct SiteAnchor {
    pub profile: SiteProfile,
    pub seat: Vec2,
    pub angle: f32,
}
impl SiteAnchor {
    pub fn new(profile: SiteProfile, object: Object) -> Self {
        assert!((1..=MAX_PAIRS).contains(&profile.pairs) && profile.pitch > 0.);
        assert!((profile.pairs - 1) as f32 * profile.pitch < 2. * profile.half.x);
        Self {
            profile,
            seat: object.offset,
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
        Transform::from_xyz(
            self.seat.x,
            super::geometry::crown(self.seat.y),
            self.seat.y,
        )
        .with_rotation(Quat::from_rotation_x((6.8 * self.seat.y).atan()) * self.frame().rotation)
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

#[derive(Default)]
pub(super) struct Incision {
    pub mark: f32,
    pub progress: f32,
    pub tip: Option<Vec2>,
    pub dragging: bool,
    pub hint: bool,
}
impl Incision {
    pub fn cancel(&mut self) {
        self.dragging = false;
        self.tip = None;
        self.hint = false;
    }
    pub fn drawing(&self) -> bool {
        self.mark < 1.
    }
    pub fn front(&self) -> f32 {
        if self.drawing() {
            self.mark
        } else {
            self.progress
        }
    }
    // Both passes start at the left endpoint or resume anywhere on the existing stroke.
    // Releasing after marking is mandatory. A jump across the field cannot start a cut.
    pub fn drag(&mut self, half: f32, point: Option<Vec2>, press: bool, down: bool, dt: f32) {
        if !down {
            self.dragging = false;
        }
        let Some(p) = point else {
            self.cancel();
            return;
        };
        let u = (0.5 + 0.5 * p.x / half).clamp(0., 1.);
        if press {
            self.dragging = p.y.abs() <= 0.009 && p.x >= -half - 0.009 && u <= self.front() + 0.1;
            self.hint = !self.dragging;
        }
        let mut target = p;
        if self.dragging {
            let drawing = self.drawing();
            let pass = if drawing {
                &mut self.mark
            } else {
                &mut self.progress
            };
            // Pause outside the guide corridor; resume on the same axis.
            if p.y.abs() < 0.014 {
                *pass = pass.max(u.min(*pass + dt.min(0.06) * 2.8));
            }
            if *pass >= 0.95 {
                *pass = 1.;
                self.dragging = false;
            }
            target = vec2(half * (2. * *pass - 1.), 0.);
        }
        self.tip = Some(if self.dragging || press {
            target
        } else {
            self.tip
                .unwrap_or(target)
                .lerp(target, 1. - (-35. * dt).exp())
        });
    }
}
pub(super) fn rim_factor(x: f32) -> f32 {
    (1. - x.powi(4)).max(0.).sqrt()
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
        self.site.profile.half.y.lerp(0.002, self.draw)
    }
    pub fn point(&self, e: Edge) -> Vec2 {
        let p = self.site.profile;
        let x = (e.pair as f32 - (p.pairs - 1) as f32 * 0.5) * p.pitch;
        vec2(
            x,
            self.width() * rim_factor(x / p.half.x) * if e.side { 1. } else { -1. },
        )
    }
    // The global frame includes the socket pivot, breathing and both yaw offsets.
    pub fn project(ray: Ray3d, frame: &GlobalTransform) -> Option<Vec2> {
        let inverse = frame.affine().inverse();
        let origin = inverse.transform_point3(ray.origin);
        let dir = inverse.transform_vector3(*ray.direction);
        if dir.y >= -0.001 || origin.y < super::fx::THREAD_Y {
            return None;
        }
        let p = (origin + dir * ((super::fx::THREAD_Y - origin.y) / dir.y)).xz();
        p.abs().cmple(vec2(0.085, 0.038)).all().then_some(p)
    }
    pub fn hit(&self, p: Vec2) -> Option<Edge> {
        let spec = self.site.profile;
        let i = (p.x / spec.pitch + (spec.pairs - 1) as f32 * 0.5).round();
        if !(0.0..spec.pairs as f32).contains(&i) || p.y.abs() < 0.0005 {
            return None;
        }
        let edge = Edge {
            pair: i as usize,
            side: p.y > 0.,
        };
        (p.distance_squared(self.point(edge)) <= (spec.pitch * 0.47).powi(2)).then_some(edge)
    }
    pub fn cancel(&mut self) {
        self.selected = None;
        self.hover = None;
        self.tip = None;
    }
    pub fn pointer(&mut self, p: Option<Vec2>, press: bool, release: bool, dt: f32) {
        if self.complete() || !self.armed {
            return;
        }
        let hit = p.and_then(|pt| self.hit(pt));
        self.hover =
            hit.filter(|e| !self.done(e.pair) && self.selected.is_none_or(|a| a.pair == e.pair));
        let target = self.hover.map(|e| self.point(e)).or(p);
        self.tip = target.map(|pt| self.tip.unwrap_or(pt).lerp(pt, 1. - (-35. * dt).exp()));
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
        let mut c = Closure::new(SiteAnchor::new(STANDARD, Object::new(1, 1, false)));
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
                assert_eq!(
                    Closure::project(ray, &frame).and_then(|pt| c.hit(pt)),
                    Some(edge)
                );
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
        c.pointer(Some(c.point(a)), true, false, 0.01);
        c.pointer(Some(c.point(b)), false, true, 0.01);
        assert!(c.done(2));
        c.select(Some(b));
        assert!(c.selected.is_none());
        for edge in [other, other.opposite()] {
            c.pointer(Some(c.point(edge)), true, false, 0.01);
            c.pointer(Some(c.point(edge)), false, true, 0.01);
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
