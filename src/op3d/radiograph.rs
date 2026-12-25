//! Fixed 160 x 120 film, drawn only when the instrument stamp changes.
use super::{Canvas, Film, Finding, Ink, Kind};
use crate::op3d::{
    cases::{AnatomyRegion, CaseAnatomySpec},
    procedure::{Object, Shape},
};
use bevy::prelude::*;

const AIR: Ink = [8, 12, 14, 255];
const TISSUE: Ink = [46, 58, 65, 255];
const CORTEX: Ink = [164, 181, 187, 255];
const MEDULLA: Ink = [83, 102, 111, 255];
const MARK: Ink = [144, 158, 164, 255];
const CONTRAST: Ink = [207, 216, 218, 255];
const METAL: Ink = [245, 247, 246, 255];
type Point = (i32, i32);

struct Layout {
    center: Vec2,
    px_per_metre: f32,
}

impl AnatomyRegion {
    fn layout(self) -> Layout {
        match self {
            Self::LeftArm => Layout {
                center: vec2(88., 62.),
                px_per_metre: 840.,
            },
            Self::LeftShoulder => Layout {
                center: vec2(96., 57.),
                px_per_metre: 820.,
            },
            Self::Torso => Layout {
                center: vec2(78., 60.),
                px_per_metre: 920.,
            },
        }
    }
}

pub(in crate::op3d) fn film_point(a: &CaseAnatomySpec, local: Vec2) -> Vec2 {
    let l = a.region.layout();
    l.center + local * l.px_per_metre
}

fn pixel(p: Vec2) -> Point {
    (p.x.round() as i32, p.y.round() as i32)
}

impl Canvas<'_> {
    // Vary shaft width between control points. One cortex, one marrow
    // pass per bone leaves the neighbouring joint space unpainted.
    fn shaft(&mut self, knots: &[(i32, i32, i32)], tissue: bool) {
        let coats = if tissue {
            &[(0, TISSUE)][..]
        } else {
            &[(0, CORTEX), (1, MEDULLA)][..]
        };
        for &(inset, ink) in coats {
            for pair in knots.windows(2) {
                let (x, y, r) = pair[0];
                let (dx, dy, dr) = (pair[1].0 - x, pair[1].1 - y, pair[1].2 - r);
                let n = dx.abs().max(dy.abs()).max(1);
                for i in 0..=n {
                    self.disk(
                        (x + dx * i / n, y + dy * i / n),
                        (r + dr * i / n - inset).max(0),
                        ink,
                    );
                }
            }
        }
    }

    fn arm(&mut self) {
        self.shaft(
            &[
                (10, 30, 14),
                (33, 51, 17),
                (48, 66, 16),
                (68, 64, 18),
                (93, 61, 15),
                (124, 58, 11),
                (143, 55, 14),
                (159, 51, 12),
            ],
            true,
        );
        self.shaft(&[(3, 24, 7), (15, 34, 5), (32, 50, 5), (42, 61, 8)], false);
        self.shaft(
            &[(56, 68, 6), (71, 70, 4), (96, 68, 3), (121, 64, 3)],
            false,
        );
        self.shaft(
            &[
                (57, 55, 4),
                (63, 56, 3),
                (87, 55, 3),
                (115, 51, 5),
                (120, 51, 6),
            ],
            false,
        );
        for (x, y, r) in [
            (129, 49, 2),
            (129, 55, 3),
            (128, 62, 2),
            (136, 47, 3),
            (136, 54, 2),
            (135, 61, 3),
        ] {
            self.disk((x, y), r, CORTEX);
            self.disk((x, y), r - 1, MEDULLA);
        }
        for y in [45, 52, 59, 65] {
            self.shaft(&[(143, y, 2), (161, y - 7, 2)], false);
        }
        self.shaft(&[(125, 47, 2), (139, 37, 2)], false);
    }

    fn shoulder(&mut self) {
        self.shaft(
            &[
                (14, 62, 36),
                (60, 55, 33),
                (92, 52, 29),
                (109, 65, 24),
                (125, 88, 18),
            ],
            true,
        );
        for y in [43, 54, 65, 76, 87] {
            self.shaft(&[(4, y, 2), (30, y - 6, 2), (49, y - 1, 2)], false);
        }
        self.shaft(&[(12, 33, 4), (40, 28, 3), (65, 34, 3), (79, 32, 4)], false);
        self.shaft(
            &[
                (50, 44, 2),
                (77, 46, 5),
                (79, 59, 4),
                (55, 87, 2),
                (50, 44, 2),
            ],
            false,
        );
        self.shaft(&[(88, 32, 3), (103, 33, 4), (110, 39, 2)], false);
        self.shaft(&[(99, 55, 12), (107, 68, 8), (127, 97, 5)], false);
    }

    fn torso(&mut self) {
        self.shaft(&[(41, 59, 42), (79, 57, 45), (117, 59, 42)], true);
        for row in 0..10 {
            let y = 20 + row * 8;
            self.rect(73, y, 12, 7, CORTEX);
            self.rect(74, y + 1, 10, 5, MEDULLA);
        }
        for side in [-1, 1] {
            let x = |d| 79 + side * d;
            self.shaft(&[(x(9), 33, 3), (x(37), 25, 2), (x(55), 29, 3)], false);
            for row in 0..7 {
                let y = 39 + row * 8;
                let w = 48 - (row - 3_i32).abs() * 3;
                self.shaft(
                    &[
                        (x(8), y, 1),
                        (x(w - 11), y - 6, 2),
                        (x(w), y - 3, 2),
                        (x(w + 3), y + 3, 2),
                        (x(w - 5), y + 9, 1),
                        (x(18), y + 14, 1),
                    ],
                    false,
                );
            }
        }
    }

    fn contrast(&mut self, a: &CaseAnatomySpec) {
        for h in &a.hazards {
            let point = |u: f32| {
                let offset = vec2(
                    u * h.half_length,
                    (u * std::f32::consts::PI).sin() * h.radius * 0.52,
                );
                pixel(film_point(a, h.center.xz() + offset))
            };
            // A dark edge keeps a single film pixel legible over ribs and metal.
            for (radius, ink) in [(1, TISSUE), (0, CONTRAST)] {
                let mut last = point(-1.);
                for n in 1..=24 {
                    let at = point(n as f32 / 12. - 1.);
                    self.stroke(last, at, radius, ink);
                    last = at;
                }
            }
        }
    }

    fn foreign_body(&mut self, a: &CaseAnatomySpec, object: &Object, second: bool) {
        let center = film_point(a, a.anchor.plane(object.origin(second)));
        let scale = a.region.layout().px_per_metre * object.piece_scale(second);
        let half = object.prop(second).half.xz() * scale;
        let shape = object.piece_shape(second);
        let angle = if second && !a.anchor.profile.reveal.progressive() {
            -0.5
        } else {
            object.angle
        };
        let rotation = Vec2::from_angle(angle - a.anchor.angle);
        let span = half.length().ceil() as i32;
        let (cx, cy) = pixel(center);
        // Pixel-centre test in the actual mesh footprint. Preserve the ring's
        // open lumen and the head, taper and threads of turned metal pieces.
        for y in cy - span..=cy + span {
            for x in cx - span..=cx + span {
                let p = rotation.rotate(vec2(x as f32, y as f32) - center);
                let u = p.x / half.x;
                if u.abs() > 1. {
                    continue;
                }
                let inside = match shape {
                    Shape::Pin => {
                        p.y.abs()
                            <= half.y
                                * if u < -0.71 {
                                    0.95
                                } else {
                                    ((1. - u) * 1.8).min(0.44)
                                }
                    }
                    Shape::Bolt => {
                        p.y.abs()
                            <= half.y
                                * if u < -0.67 {
                                    1.
                                } else if u < 0.86 && (x % 3) == 0 {
                                    0.56
                                } else {
                                    0.40
                                }
                    }
                    Shape::Shard => {
                        (p.y + 0.12 * p.x).abs()
                            <= (half.y
                                * (1. - ((u + 0.47) * if u < -0.47 { 1.8 } else { 0.64 }).abs()))
                            .max(0.45)
                    }
                    Shape::Ring => {
                        let e = vec2(0.020, 0.009) * scale;
                        let v = p / e;
                        let q = v / e;
                        (v.length_squared() - 1.).abs()
                            <= 2. * q.length() * (0.0021 * scale).max(0.8)
                            || p.distance(vec2(0.019 * scale, 0.)) < 0.0029 * scale
                    }
                };
                if inside {
                    self.rect(x, y, 1, 1, METAL);
                }
            }
        }
    }

    pub(super) fn film(
        &mut self,
        film: Film,
        distant: bool,
        site: Option<(&CaseAnatomySpec, &Object)>,
    ) {
        self.rect(0, 0, 160, 120, AIR);
        let affected = matches!(film.finding, Finding::Affected(_));
        let active = site.filter(|(a, _)| affected && a.region == film.zone.into());
        let region = active.map_or_else(|| AnatomyRegion::from(film.zone), |(a, _)| a.region);
        if film.finding != Finding::NoScan {
            match region {
                AnatomyRegion::LeftArm => self.arm(),
                AnatomyRegion::LeftShoulder => self.shoulder(),
                AnatomyRegion::Torso => self.torso(),
            }
        }
        if let Some((a, obj)) = active {
            if film.finding == Finding::Affected(Kind::Object) {
                self.foreign_body(a, obj, false);
                if obj.second {
                    self.foreign_body(a, obj, true);
                }
            }
            self.contrast(a);
        }
        self.rect(0, 0, 160, 16, AIR);
        self.rect(0, 101, 160, 19, AIR);
        let pitch = region.layout().px_per_metre * 0.01;
        for i in 0..=16 {
            let x = 80 + ((i - 8) as f32 * pitch).round() as i32;
            self.rect(x, 101, 1, if i % 5 == 3 { 5 } else { 2 }, MARK);
        }
        if !distant {
            self.ink_label("L", 7, 5, CONTRAST);
            self.ink_label(film.zone.label(), 83, 5, CONTRAST);
            self.ink_label("PROX", 31, 5, MARK);
            self.ink_label("DIST", 141, 5, MARK);
            let name = match film.finding {
                Finding::NoScan => "NO SCAN",
                Finding::Normal => "NORMAL",
                Finding::Resolved(_) => "CLEAR",
                Finding::Affected(Kind::Object) => "OBJECT",
                Finding::Affected(Kind::Seam) => "SEAM",
                Finding::Affected(Kind::Align) => "OFFSET",
                Finding::Affected(Kind::Heat) => "HEAT",
            };
            self.ink_label(name, 27, 109, CONTRAST);
            let vessel = active
                .and_then(|(a, _)| a.hazards.first())
                .map_or("10 MM", |h| h.label);
            self.ink_label(vessel, 107, 109, MARK);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::op3d::{
        cases::{Case, REGISTRY},
        patient::TreatmentZone,
    };
    #[test]
    fn regional_contrast_and_dense_prop_share_the_physical_projection() {
        let def = REGISTRY
            .iter()
            .find(|d| !d.site().profile.hazards.is_empty())
            .unwrap();
        for (zone, label) in [
            (TreatmentZone::Forearm, "BRACHIAL ARTERY"),
            (TreatmentZone::Torso, "AORTA"),
            (TreatmentZone::Shoulder, "AXILLARY ARTERY"),
        ] {
            let c = Case::from_def(53, def, zone);
            let a = &c.plan.spec.anatomy;
            let h = a.hazards[0];
            assert_eq!(h.label, label);
            if zone != TreatmentZone::Torso {
                assert!(!h.patched_note.contains("Aorta"));
            }
            let mut pixels = [0; 160 * 120 * 4];
            let mut canvas = Canvas(&mut pixels, 160);
            canvas.contrast(a);
            let (x, y) = pixel(film_point(a, h.center.xz()));
            assert_eq!(
                canvas.0.as_chunks::<4>().0[(160 * y + x) as usize],
                CONTRAST
            );
            canvas.film(
                Film {
                    zone,
                    finding: Finding::Affected(Kind::Object),
                },
                false,
                Some((a, &c.plan.object)),
            );
            let center = film_point(a, a.target_zone.center);
            let footprint = c.plan.object.prop(false).half.xz()
                * a.region.layout().px_per_metre
                * c.plan.object.scale();
            assert!(
                canvas
                    .0
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .enumerate()
                    .any(|(i, &ink)| {
                        let p = vec2((i % 160) as f32, (i / 160) as f32);
                        ink == METAL && (p - center).abs().cmple(footprint + Vec2::ONE).all()
                    })
            );
            assert!(!canvas.0.as_chunks::<4>().0.contains(&super::super::HOT));
        }
    }
}
