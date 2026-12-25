//! Startup-only architectural batches. The same solid bounds feed Rapier and
//! the joinery. All details are baked into flat vertex-coloured geometry.
#[path = "clinic_storage.rs"]
mod storage;
#[path = "clinic_yard.rs"]
mod yard;

use super::{
    clinic_world::{self as world, ClinicPropAnchor},
    geometry::Surface,
    style,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

pub(super) const PUTTY: Color = Color::srgb_u8(165, 151, 138);
pub(super) const TILE: Color = Color::srgb_u8(130, 126, 120);
pub(super) const TRIM: Color = Color::srgb_u8(63, 66, 65);
pub(super) const ENAMEL: Color = Color::srgb_u8(132, 148, 142);
pub(super) const OLIVE: Color = Color::srgb_u8(101, 107, 91);
pub(super) const TEAL: Color = Color::srgb_u8(42, 105, 91);
pub(super) const OCHRE: Color = Color::srgb_u8(180, 131, 64);
pub(super) const OAK: Color = Color::srgb_u8(118, 87, 68);
pub(super) const TAPE: Color = Color::srgb_u8(201, 176, 136);
pub(super) const GLASS: Color = Color::srgb_u8(112, 139, 145);
pub(super) const CART: Color = Color::srgb_u8(124, 130, 132);
pub(super) const LINEN: Color = Color::srgb_u8(212, 204, 182);
pub(super) const CLAY: Color = Color::srgb_u8(138, 68, 59);
use style::{CHARCOAL, COTTON, DRAPE, SLATE, STEEL};

// Through bands own the corner. A perpendicular Return stops at their
// face. Lower courses stop short of the portal casing, cornices continue.
#[derive(Clone, Copy)]
pub(super) enum End {
    Through,
    Return,
    Jamb,
}
use End::*;
const JAMB_WIDTH: f32 = 0.088;
pub(super) const WINDOW_TRIM: f32 = 0.064;

#[derive(Default)]
pub(super) struct Batch {
    #[cfg(test)]
    faces: Vec<[Vec3; 4]>,
    surface: Surface,
    origin: Vec3,
    rotation: Quat,
}

impl Batch {
    pub(super) fn place(&mut self, origin: Vec3, rotation: Quat, f: impl FnOnce(&mut Self)) {
        let prev = (self.origin, self.rotation);
        self.origin += self.rotation * origin;
        self.rotation *= rotation;
        f(self);
        (self.origin, self.rotation) = prev;
    }

    pub(super) fn quad(&mut self, corners: [Vec3; 4], color: Color) {
        let [a, b, c, d] = corners.map(|p| self.origin + self.rotation * p);
        #[cfg(test)]
        self.faces.push([a, b, c, d]);
        let rgb = color.to_linear();
        let tint = [rgb.red, rgb.green, rgb.blue, rgb.alpha];
        self.surface.patch(1, 1, |u, v| {
            (a.lerp(b, u).lerp(d.lerp(c, u), v), vec2(u, v), tint)
        });
    }

    pub(super) fn block(&mut self, p: Vec3, size: Vec3, c: Color) {
        let half = size * 0.5;
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| v * half);
        for (u, v, w) in [(x, y, z), (y, z, x), (z, x, y)] {
            for sign in [-1., 1.] {
                let mid = p + w * sign;
                let u = u * sign;
                self.quad([mid - u - v, mid + u - v, mid + u + v, mid - u + v], c);
            }
        }
    }

    // One-step clipped corners on worktops, padding and steel cases.
    pub(super) fn pad(&mut self, p: Vec3, size: Vec3, bevel: f32, c: Color) {
        let h = size * 0.5;
        let (x, z) = (h.x, h.z);
        let b = bevel.min(x.min(z) * 0.85);
        let ring = [
            (-x + b, -z),
            (x - b, -z),
            (x, -z + b),
            (x, z - b),
            (x - b, z),
            (-x + b, z),
            (-x, z - b),
            (-x, -z + b),
        ]
        .map(|(x, z)| vec3(x, 0., z));
        self.prism(p - Vec3::Y * h.y, p + Vec3::Y * h.y, ring, c);
    }

    fn prism(&mut self, a: Vec3, b: Vec3, ring: [Vec3; 8], c: Color) {
        let mut u = ring[7];
        for v in ring {
            self.quad([a + u, b + u, b + v, a + v], c);
            self.quad([a, a + u, a + v, a], c);
            self.quad([b, b + v, b + u, b], c);
            u = v;
        }
    }

    pub(super) fn pipe(&mut self, a: Vec3, b: Vec3, r: f32, c: Color) {
        let rot = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize());
        self.prism(
            a,
            b,
            std::array::from_fn(|i| {
                let (s, k) = (i as f32 * PI / 4.).sin_cos();
                rot * vec3(k * r, 0., s * r)
            }),
            c,
        );
    }

    // Tiny painted stencils on the front plane of an existing solid sign.
    pub(super) fn stencil(&mut self, at: Vec3, s: f32, word: &str, color: Color) {
        self.lettering(at, s, word, color, None);
    }

    // Fill the unprinted cells too when the stencil forms part of the floor.
    fn lettering(&mut self, at: Vec3, s: f32, word: &str, color: Color, background: Option<Color>) {
        let x = at.x - (word.len() * 4).saturating_sub(1) as f32 * s * 0.5;
        for (i, ch) in word.bytes().enumerate() {
            let rows = match ch {
                b'-' => [0, 0, 7, 0, 0],
                b'A' => [7, 5, 7, 5, 5],
                b'B' => [6, 5, 6, 5, 6],
                b'C' => [7, 4, 4, 4, 7],
                b'D' => [6, 5, 5, 5, 6],
                b'E' => [7, 4, 6, 4, 7],
                b'F' => [7, 4, 6, 4, 4],
                b'G' => [7, 4, 5, 5, 7],
                b'H' => [5, 5, 7, 5, 5],
                b'I' => [7, 2, 2, 2, 7],
                b'J' => [7, 1, 1, 5, 2],
                b'K' => [5, 5, 6, 5, 5],
                b'L' => [4, 4, 4, 4, 7],
                b'M' => [5, 7, 7, 5, 5],
                b'N' => [5, 7, 7, 7, 5],
                b'O' => [7, 5, 5, 5, 7],
                b'P' => [7, 5, 7, 4, 4],
                b'Q' => [7, 5, 5, 7, 3],
                b'R' => [6, 5, 6, 5, 5],
                b'S' => [7, 4, 7, 1, 7],
                b'T' => [7, 2, 2, 2, 2],
                b'U' => [5, 5, 5, 5, 7],
                b'V' => [5, 5, 5, 5, 2],
                b'W' => [5, 5, 7, 7, 5],
                b'X' => [5, 5, 2, 5, 5],
                b'Y' => [5, 5, 2, 2, 2],
                b'Z' => [7, 1, 2, 4, 7],
                b'0' => [7, 5, 5, 5, 7],
                b'1' => [2, 6, 2, 2, 7],
                b'2' => [7, 1, 7, 4, 7],
                b'3' => [7, 1, 7, 1, 7],
                b'4' => [5, 5, 7, 1, 1],
                b'5' => [7, 4, 7, 1, 7],
                b'6' => [4, 7, 7, 5, 7],
                b'7' => [7, 1, 2, 2, 2],
                b'8' => [7, 5, 7, 5, 7],
                b'9' => [7, 5, 7, 1, 1],
                _ => [0; 5],
            };
            for (j, row) in rows.into_iter().enumerate() {
                let columns = if i + 1 == word.len() { 3 } else { 4 };
                for k in 0..columns {
                    let paint = if row & (4 >> k) != 0 {
                        color
                    } else if let Some(bg) = background {
                        bg
                    } else {
                        continue;
                    };
                    let o = vec3(
                        x + (i * 4 + k) as f32 * s,
                        at.y + (1.5 - j as f32) * s,
                        at.z,
                    );
                    self.quad(
                        [o, o + Vec3::X * s, o + vec3(s, s, 0.), o + Vec3::Y * s],
                        paint,
                    );
                }
            }
        }
    }

    // Inspect the exact quads emitted by the builders before triangulation.
    // Opposite-facing butt joints and edges shared by adjacent bands are legal.
    #[cfg(test)]
    pub(super) fn assert_separated(&self) {
        const EPS: f32 = 1e-5;
        // Adjacent triangles in a fan share an edge but their axis-aligned
        // boxes overlap. Check both polygons' edge normals in the face plane.
        let disjoint = |a: &[Vec3; 4], b: &[Vec3; 4], normal: Vec3| {
            [a, b].into_iter().any(|face| {
                (0..4).any(|k| {
                    let edge = face[(k + 1) % 4] - face[k];
                    let Some(axis) = normal.cross(edge).try_normalize() else {
                        return false;
                    };
                    let range = |f: &[Vec3; 4]| {
                        let p = f.map(|v| v.dot(axis));
                        (
                            p.into_iter().fold(f32::INFINITY, f32::min),
                            p.into_iter().fold(f32::NEG_INFINITY, f32::max),
                        )
                    };
                    let (l, r) = range(a);
                    let (u, v) = range(b);
                    r <= u + EPS || v <= l + EPS
                })
            })
        };
        let patches: Vec<_> = self
            .faces
            .iter()
            .map(|&face| {
                let [a, b, c, d] = face;
                // Bevel caps use triangles [a, b, c, a]. Using just the
                // fourth corner gave NaN normals on legitimate butt joints.
                let n = ((b - a).cross(c - a) + (c - a).cross(d - a)).normalize();
                let lo = face.into_iter().fold(a, Vec3::min);
                let hi = face.into_iter().fold(a, Vec3::max);
                (n, lo, hi)
            })
            .collect();
        for (i, &(n, lo, hi)) in patches.iter().enumerate() {
            for (j, &(other, p, q)) in patches[..i].iter().enumerate() {
                const CLEARANCE: f32 = 0.015 - EPS;
                if n.dot(other) < 1. - EPS || (hi.min(q) - lo.max(p)).min_element() < -CLEARANCE {
                    continue;
                }
                // A sloped plank's parallel edges can share every AABB range.
                // Measure separation along its true normal, then check the
                // projected polygons against both sets of in-plane SAT axes.
                let gap = (self.faces[i][0] - self.faces[j][0]).dot(n).abs();
                assert!(
                    gap >= CLEARANCE || disjoint(&self.faces[i], &self.faces[j], n),
                    "overlapping finishes {lo}..{hi} and {p}..{q} (gap {gap})"
                );
            }
        }
    }

    pub(super) fn finish(self, meshes: &mut Assets<Mesh>) -> Mesh3d {
        Mesh3d(meshes.add(self.into_mesh()))
    }

    pub(super) fn into_mesh(self) -> Mesh {
        self.surface.finish()
    }

    fn shell(&mut self) {
        // Building slab, room lids and lowered operating-room soffit.
        self.block(
            vec3(-3.355, -0.070, 3.137),
            vec3(12.01, 0.100, 12.366),
            TRIM,
        );
        self.block(vec3(-3.355, 3.06, 3.137), vec3(12.01, 0.12, 12.366), PUTTY);
        self.block(
            vec3(0.1169, 2.7685, 0.057),
            vec3(5.0662, 0.463, 5.886),
            LINEN,
        );
        self.tiles(-9.20, 2.65, 3.16, 9.16, 18, 9, TILE);
        self.tiles(-9., -2.6, -2.886, 3., 10, 9, ENAMEL);
        self.tiles(-2.4162, 2.65, -2.886, 3., 8, 9, CART);

        // North wall, outer returns, and the shared plumbing chase.
        self.block(vec3(-3.275, 1.5, -2.966), vec3(11.85, 3., 0.16), PUTTY);
        self.block(vec3(2.73, 1.5, -0.023), vec3(0.16, 3., 6.046), PUTTY);
        self.block(vec3(2.73, 3.06, -0.023), vec3(0.16, 0.12, 6.046), PUTTY);
        self.block(vec3(2.73, -0.07, -0.023), vec3(0.16, 0.100, 6.046), TRIM);
        self.block(vec3(-9.10, 1.5, 0.057), vec3(0.20, 3., 5.886), PUTTY);
        self.block(vec3(-2.5081, 1.5, 0.057), vec3(0.1838, 3., 5.886), PUTTY);
        self.place(Vec3::X * -9.28, Quat::from_rotation_y(FRAC_PI_2), |m| {
            m.wall(-9.32, -8.48);
            m.window(-8.48, -6.46);
            m.wall(-6.46, 3.046);
            m.rail(-9.16, -3.16, 0.08, 3., OLIVE, [Return, Return]);
        });

        self.place(Vec3::Z * 9.24, Quat::IDENTITY, |m| {
            m.wall(-9.2, -8.8);
            m.window(-8.8, -5.);
            m.wall(-5., -3.56);
            m.portal(-2.6, "CLINIC", "EXIT", OCHRE);
            m.wall(-1.64, -0.80);
            m.window(-0.80, 1.95);
            m.wall(1.95, 2.65);
            m.rail(-9.2, -3.56, -0.08, 3., OLIVE, [Through, Jamb]);
            m.rail(-1.64, 2.65, -0.08, 3., OLIVE, [Jamb, Through]);
        });

        self.place(Vec3::Z * 3.08, Quat::IDENTITY, |m| {
            m.wall(-9.20, -6.76);
            m.wall(-4.84, -0.96);
            m.op_observation_wall();
            m.portal(-5.8, "DIAGNOSE", "RECEPTION", TEAL);
            m.portal(0., "OP", "RECEPTION", CLAY);
            m.rail(-9.2, -6.76, 0.08, 3., OLIVE, [Through, Jamb]);
            m.rail(-4.84, -0.96, 0.08, 3., OLIVE, [Jamb, Jamb]);
            m.rail(-9., -6.76, -0.08, 3., ENAMEL, [Through, Jamb]);
            m.rail(-4.84, -2.6, -0.08, 3., ENAMEL, [Jamb, Through]);
            m.rail(-2.4162, -0.96, -0.08, 2.537, ENAMEL, [Through, Jamb]);
        });

        // Return each room's dado and base rail around the rear three walls.
        for (lo, hi, ceiling) in [(-9., -2.60, 3.), (-2.4162, 2.65, 2.537)] {
            self.place(Vec3::Z * -2.966, Quat::IDENTITY, |m| {
                m.rail(lo, hi, 0.08, ceiling, ENAMEL, [Through, Through]);
            });
            for (x, sign) in [(lo, 1.), (hi, -1.)] {
                self.place(
                    Vec3::X * (x - 0.08 * sign),
                    Quat::from_rotation_y(FRAC_PI_2),
                    |m| {
                        m.rail(-3., 2.886, 0.08 * sign, ceiling, ENAMEL, [Return, Return]);
                    },
                );
            }
        }
        self.services();
    }

    // Only top faces for the tile inlays, with narrow exposed grout channels.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tiles(
        &mut self,
        x0: f32,
        x1: f32,
        z0: f32,
        z1: f32,
        cols: i32,
        rows: i32,
        base: Color,
    ) {
        let w = (x1 - x0) / cols as f32;
        let d = (z1 - z0) / rows as f32;
        for i in 0..cols {
            for j in 0..rows {
                let p = vec3(x0 + i as f32 * w + 0.002, 0., z0 + j as f32 * d + 0.002);
                let x = Vec3::X * (w - 0.004);
                let z = Vec3::Z * (d - 0.004);
                let c = if (i * 7 + j * 3) % 11 == 1 {
                    base.mix(&TRIM, 0.08)
                } else {
                    base
                };
                self.quad([p, p + z, p + x + z, p + x], c);
            }
        }
    }

    pub(super) fn wall(&mut self, lo: f32, hi: f32) {
        self.block(
            vec3((lo + hi) * 0.5, 1.5, 0.),
            vec3(hi - lo, 3., 0.16),
            PUTTY,
        );
    }

    // Side-by-side courses, never stacked coplanar sheets.
    pub(super) fn rail(
        &mut self,
        lo: f32,
        hi: f32,
        face: f32,
        h: f32,
        color: Color,
        ends: [End; 2],
    ) {
        for (bottom, top, depth, c) in [
            (0., 0.13, 0.036, TRIM),
            (0.13, 1.0175, 0.020, color),
            (1.0175, 1.0825, 0.036, SLATE),
            (1.094, 1.112, 0.020, TAPE),
            (h - 0.104, h, 0.040, TRIM),
        ] {
            let [l, r] = ends.map(|end| match end {
                Return => depth,
                Jamb if top < 2.30 => JAMB_WIDTH,
                _ => 0.,
            });
            self.facing(lo + l, hi - r, bottom, top, face, depth, c);
        }
    }

    // The solid cutout owns the entire reveal. Finish pieces start on the
    // wall face and project outward. Their backs never cross the opening.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn facing(
        &mut self,
        lo: f32,
        hi: f32,
        bottom: f32,
        top: f32,
        face: f32,
        depth: f32,
        c: Color,
    ) {
        self.block(
            vec3(
                (lo + hi) * 0.5,
                (bottom + top) * 0.5,
                face + face.signum() * depth * 0.5,
            ),
            vec3(hi - lo, top - bottom, depth),
            c,
        );
    }

    // The office sightline crosses a corner of Reception. Keep the sliding
    // leaf pocket solid and stop both dado rails at the lower OP sill.
    fn op_observation_wall(&mut self) {
        let b = world::OP_OBSERVATION;
        self.wall(0.96, b.min.x);
        self.glazed_opening(b.min.x, b.max.x, b.min.y, b.max.y, TRIM);
        self.wall(b.max.x, 2.65);
        let (left, right) = (b.min.x - WINDOW_TRIM, b.max.x + WINDOW_TRIM);
        for (face, h, paint) in [(0.08, 3., OLIVE), (-0.08, 2.537, ENAMEL)] {
            self.rail(0.96, left, face, h, paint, [Jamb, Through]);
            self.rail(right, 2.65, face, h, paint, [Through, Through]);
            self.facing(left, right, 0., 0.13, face, 0.036, TRIM);
            self.facing(left, right, 0.13, b.min.y - 0.068, face, 0.020, paint);
            self.facing(left, right, h - 0.104, h, face, 0.040, TRIM);
        }
    }

    pub(super) fn window(&mut self, lo: f32, hi: f32) {
        self.glazed_opening(lo, hi, 1.20, 2.28, TRIM);
    }
    pub(super) fn glazed_opening(&mut self, lo: f32, hi: f32, bottom: f32, top: f32, sill: Color) {
        let x = (lo + hi) * 0.5;
        let width = hi - lo;
        self.block(vec3(x, bottom * 0.5, 0.), vec3(width, bottom, 0.16), PUTTY);
        self.block(
            vec3(x, (top + 3.) * 0.5, 0.),
            vec3(width, 3. - top, 0.16),
            PUTTY,
        );
        let (left, right) = (lo - WINDOW_TRIM, hi + WINDOW_TRIM);
        for face in [-0.08, 0.08] {
            self.facing(left, lo, bottom, top, face, 0.026, SLATE);
            self.facing(hi, right, bottom, top, face, 0.026, SLATE);
            self.facing(left, right, top, top + 0.078, face, 0.026, SLATE);
            self.facing(left, right, bottom - 0.046, bottom, face, 0.036, sill);
            self.facing(
                left,
                right,
                bottom - 0.068,
                bottom - 0.046,
                face,
                0.036,
                TAPE,
            );
        }
    }

    pub(super) fn portal(&mut self, x: f32, front: &str, back: &str, band: Color) {
        self.block(vec3(x, 2.65, 0.), vec3(1.92, 0.70, 0.16), PUTTY);
        self.block(vec3(x, -0.01, 0.), vec3(1.92, 0.02, 0.16), STEEL);
        for face in [-0.08, 0.08] {
            for lo in [x - 0.96 - JAMB_WIDTH, x + 0.96] {
                self.facing(lo, lo + JAMB_WIDTH, 0., 0.252, face, 0.046, STEEL);
                self.facing(lo, lo + JAMB_WIDTH, 0.252, 2.30, face, 0.040, SLATE);
            }
            for (y, top, c) in [
                (2.30, 2.329, SLATE),
                (2.329, 2.361, band),
                (2.361, 2.39, SLATE),
            ] {
                self.facing(x - 1.048, x + 1.048, y, top, face, 0.040, c);
            }
        }
        self.place(vec3(x, 2.629, 0.08), Quat::IDENTITY, |m| {
            m.room_sign(front, 1.);
        });
        // Keep the reverse reception signs below the treatment soffit.
        let (height, depth, scale) = if back == "RECEPTION" {
            (2.397, -0.120, 0.52)
        } else {
            (2.629, -0.08, 1.)
        };
        self.place(vec3(x, height, depth), Quat::from_rotation_y(PI), |m| {
            m.room_sign(back, scale)
        });
    }

    fn room_sign(&mut self, label: &str, scale: f32) {
        let ink = Color::srgb_u8(14, 19, 20);
        self.block(
            Vec3::Z * 0.018,
            vec3(1.70 * scale, 0.36 * scale, 0.036),
            ink,
        );
        // Nine-cut silhouettes read at the native world resolution. The icon
        // and stencil share one print plane with disjoint footprints.
        let glyph = match label {
            "STAFF ONLY" => [0o070, 0o104, 0o104, 0o376, 0o376, 0o356, 0o356, 0o376, 0],
            "OFFICE" => [0o070, 0o050, 0o777, 0o401, 0o777, 0o421, 0o401, 0o777, 0],
            "DIAGNOSE" => [0o020, 0o020, 0o050, 0o050, 0o747, 0o004, 0o004, 0, 0],
            "OP" => [
                0o003, 0o007, 0o016, 0o034, 0o010, 0o060, 0o140, 0o300, 0o600,
            ],
            "EXIT" => [
                0o376, 0o302, 0o342, 0o342, 0o242, 0o342, 0o342, 0o376, 0o300,
            ],
            "CLINIC" => [
                0o070, 0o070, 0o070, 0o777, 0o777, 0o777, 0o070, 0o070, 0o070,
            ],
            _ => [0, 0o707, 0o505, 0o505, 0o777, 0o777, 0o202, 0o202, 0],
        };
        let pixel = 0.027 * scale;
        for (row, bits) in glyph.into_iter().enumerate() {
            for column in 0..9 {
                if bits & (0o400 >> column) == 0 {
                    continue;
                }
                let p = vec3(
                    -0.757 * scale + column as f32 * pixel,
                    (3.5 - row as f32) * pixel,
                    0.058,
                );
                self.quad(
                    [
                        p,
                        p + Vec3::X * pixel,
                        p + vec3(pixel, pixel, 0.),
                        p + Vec3::Y * pixel,
                    ],
                    Color::srgb_u8(227, 194, 134),
                );
            }
        }
        let size = (1.205 / (label.len() * 4 - 1) as f32).min(0.046) * scale;
        self.stencil(
            vec3(0.165 * scale, 0., 0.058),
            size,
            label,
            Color::srgb_u8(232, 230, 220),
        );
    }

    fn services(&mut self) {
        // Low linen box closes the blind slot at the wall without intruding
        // into the drawer's travel above it.
        let box_at = world::LINEN_BOX;
        self.place(box_at.center().with_y(0.), Quat::IDENTITY, |b| {
            b.pad(Vec3::Y * 0.042, vec3(0.652, 0.084, 0.51), 0.048, TRIM);
            b.pad(Vec3::Y * 0.248, vec3(0.693, 0.328, 0.546), 0.038, ENAMEL);
            b.pad(Vec3::Y * 0.436, vec3(0.718, 0.048, 0.576), 0.041, SLATE);
            b.block(vec3(0., 0.31, 0.275), vec3(0.202, 0.054, 0.022), TRIM);
            b.block(vec3(0., 0.31, 0.287), vec3(0.144, 0.033, 0.003), TAPE);
        });
        // One set of overhead diffusers and a chart rail over the exam bench.
        for x in [-7.43, -4.17] {
            self.pad(
                vec3(x, 2.965, -0.676),
                vec3(0.653, 0.07, 1.705),
                0.059,
                SLATE,
            );
            self.block(vec3(x, 2.92, -0.676), vec3(0.577, 0.02, 1.61), LINEN);
        }
        self.place(vec3(-5.8, 1.68, -2.886), Quat::IDENTITY, |m| {
            m.block(Vec3::Z * 0.021, vec3(2.46, 0.187, 0.042), SLATE);
            for x in [-1.04, -0.78, 0.78, 1.04] {
                m.block(vec3(x, 0., 0.051), vec3(0.129, 0.132, 0.018), LINEN);
                m.pipe(vec3(x, 0., 0.06), vec3(x, 0., 0.077), 0.048, TRIM);
            }
            for x in [-0.19, 0.19] {
                m.notice(vec3(x, -0.147, 0.042), x * 0.142);
                m.block(vec3(x, 0.054, 0.053), vec3(0.157, 0.039, 0.025), STEEL);
            }
            for x in [-2.008, 2.008] {
                m.block(vec3(x, 0.712, 0.02), vec3(0.916, 0.391, 0.04), TRIM);
                for i in 0..5 {
                    m.block(
                        vec3(x, 0.575 + i as f32 * 0.069, 0.047),
                        vec3(0.848, 0.043, 0.022),
                        CART,
                    );
                }
            }
        });
        // High, paired service lines, with saddles bolted to a dropped ceiling.
        for z in [3.62, 8.73] {
            for (offset, rad, c) in [(-0.078, 0.048, STEEL), (0.078, 0.031, OCHRE)] {
                self.pipe(
                    vec3(-9.2, 2.822, z + offset),
                    vec3(2.65, 2.822, z + offset),
                    rad,
                    c,
                );
            }
            for x in [-8.52, -6., -3.48, -0.96, 1.56] {
                self.block(vec3(x, 2.757, z), vec3(0.063, 0.036, 0.319), TRIM);
                self.block(vec3(x, 2.884, z), vec3(0.029, 0.232, 0.029), TRIM);
            }
        }
        for x in [-7.62, -3.3, 1.02] {
            self.pad(
                vec3(x, 2.961, 6.225),
                vec3(0.599, 0.078, 1.55),
                0.061,
                SLATE,
            );
            for s in [-1., 1.] {
                self.block(
                    vec3(x + s * 0.124, 2.914, 6.225),
                    vec3(0.213, 0.016, 1.43),
                    LINEN,
                );
            }
        }
        // Return-air slots and a restrained occupancy strip flank the treatment rooms.
        for x in [-7.93, -3.11, 1.76] {
            self.block(vec3(x, 2.501, 3.176), vec3(0.83, 0.268, 0.032), SLATE);
            for i in 0..4 {
                self.block(
                    vec3(x, 2.419 + i as f32 * 0.054, 3.2),
                    vec3(0.742, 0.026, 0.016),
                    STEEL,
                );
            }
        }
        for x in [-4.54, 1.26] {
            self.block(vec3(x, 1.406, 3.185), vec3(0.183, 0.285, 0.05), TRIM);
            self.block(vec3(x, 1.464, 3.220), vec3(0.14, 0.099, 0.020), ENAMEL);
            self.block(vec3(x, 1.356, 3.220), vec3(0.118, 0.054, 0.020), CART);
        }
    }

    fn reception(&mut self) {
        let bench = world::BENCH;
        let center = bench.center().with_y(0.);
        self.place(center, Quat::from_rotation_y(FRAC_PI_2), |m| {
            m.block(
                vec3(0., 0.294, 0.),
                vec3(bench.size().z - 0.072, 0.072, 0.406),
                TRIM,
            );
            for seat in world::SEATS {
                let x = center.z - seat.y;
                m.block(vec3(x, 0.13, 0.), vec3(0.08, 0.26, 0.25), CART);
                m.pad(vec3(x, 0.025, 0.), vec3(0.145, 0.05, 0.588), 0.029, SLATE);
                m.pad(
                    vec3(x, bench.max.y - 0.054, 0.054),
                    vec3(0.975, 0.108, 0.555),
                    0.059,
                    TEAL,
                );
                m.pad(
                    vec3(x, 0.335, 0.053),
                    vec3(0.98, 0.016, 0.558),
                    0.061,
                    SLATE,
                );
                m.block(vec3(x, 0.318, -0.207), vec3(0.107, 0.072, 0.272), CART);
                m.block(vec3(x, 0.547, -0.313), vec3(0.952, 0.466, 0.073), TEAL);
                m.block(vec3(x, 0.803, -0.313), vec3(0.963, 0.046, 0.078), SLATE);
                for s in [-1., 1.] {
                    m.block(
                        vec3(x + s * 0.321, 0.498, -0.350),
                        vec3(0.061, 0.32, 0.01),
                        CART,
                    );
                }
            }
        });
        self.place(
            vec3(-9.2, 1.74, 4.87),
            Quat::from_rotation_y(FRAC_PI_2),
            |m| {
                m.block(Vec3::Z * 0.018, vec3(1.81, 0.663, 0.036), TRIM);
                m.block(Vec3::Z * 0.039, vec3(1.74, 0.604, 0.006), OAK);
                for (x, a) in [
                    (-0.58, 0.086),
                    (-0.17, -0.037),
                    (0.23, 0.059),
                    (0.629, -0.086),
                ] {
                    m.notice(vec3(x, 0., 0.042), a);
                }
                m.stencil(vec3(0., 0.411, 0.016), 0.027, "RECEPTION", TRIM);
            },
        );
        // A stopped analogue clock. Its hands never quite agree.
        self.place(vec3(-2.899, 1.916, 3.16), Quat::IDENTITY, |m| {
            m.pipe(Vec3::ZERO, Vec3::Z * 0.076, 0.32, SLATE);
            m.pipe(Vec3::Z * 0.076, Vec3::Z * 0.088, 0.278, COTTON);
            for n in 0..12 {
                m.place(Vec3::ZERO, Quat::from_rotation_z(n as f32 * PI / 6.), |k| {
                    k.block(vec3(0., 0.215, 0.092), vec3(0.016, 0.052, 0.008), TRIM)
                });
            }
            m.pipe(Vec3::Z * 0.101, vec3(-0.14, 0.005, 0.101), 0.015, CHARCOAL);
            m.pipe(Vec3::Z * 0.108, vec3(0.084, 0.17, 0.108), 0.012, CLAY);
        });

        let desk = world::COUNTER;
        self.place(
            vec3(desk.center().x, 0., desk.center().z),
            Quat::from_rotation_y(FRAC_PI_2),
            |m| {
                let size = vec3(desk.size().z, desk.size().y, desk.size().x);
                m.worktop(size, OAK);
                for x in [-0.689, 0., 0.689] {
                    m.block(vec3(x, 0.492, 0.305), vec3(0.632, 0.648, 0.02), OLIVE);
                    m.block(vec3(x, 0.492, 0.318), vec3(0.58, 0.588, 0.004), OAK);
                }
                m.cross(vec3(0., 0.492, 0.325), 0.349, COTTON);
                for x in [-0.98, -0.21] {
                    m.block(vec3(x, 1.16, 0.19), vec3(0.039, 0.32, 0.039), TRIM);
                }
                m.block(vec3(-0.595, 1.323, 0.19), vec3(0.815, 0.042, 0.09), TRIM);
                m.block(vec3(-0.595, 1.185, 0.19), vec3(0.731, 0.235, 0.024), GLASS);
                m.clipboard(vec3(0.22, 1., 0.04), -0.198);
                m.clipboard(vec3(0.699, 1., -0.029), 0.104);
            },
        );
        // The leak has commandeered the existing reception bin. Keep the
        // pail with its solid even after the wet finish is repaired.
        self.place(world::BIN.center().with_y(0.), Quat::IDENTITY, |m| {
            let ring = |i: usize, y, radius| {
                let angle = i as f32 * PI / 4.;
                vec3(angle.cos() * radius, y, angle.sin() * radius)
            };
            let dent = |i| ring(i, 0.327, if i == 0 { 0.142 } else { 0.183 });
            for i in 0..8 {
                let j = (i + 1) % 8;
                let side = if i == 0 { OAK } else { OCHRE };
                m.quad(
                    [ring(i, 0., 0.154), dent(i), dent(j), ring(j, 0., 0.154)],
                    side,
                );
                m.quad(
                    [
                        dent(i),
                        ring(i, 0.549, 0.197),
                        ring(j, 0.549, 0.197),
                        dent(j),
                    ],
                    side,
                );
                m.quad(
                    [
                        ring(i, 0.549, 0.197),
                        ring(i, 0.549, 0.215),
                        ring(j, 0.549, 0.215),
                        ring(j, 0.549, 0.197),
                    ],
                    OAK,
                );
                m.quad(
                    [
                        ring(i, 0.549, 0.215),
                        ring(i, 0.60, 0.215),
                        ring(j, 0.60, 0.215),
                        ring(j, 0.549, 0.215),
                    ],
                    OAK,
                );
                m.quad(
                    [
                        ring(i, 0.60, 0.215),
                        ring(i, 0.60, 0.179),
                        ring(j, 0.60, 0.179),
                        ring(j, 0.60, 0.215),
                    ],
                    TAPE,
                );
                m.quad(
                    [
                        ring(i, 0.60, 0.179),
                        ring(i, 0.445, 0.177),
                        ring(j, 0.445, 0.177),
                        ring(j, 0.60, 0.179),
                    ],
                    TRIM,
                );
            }
            m.pipe(Vec3::Y * 0.419, Vec3::Y * 0.445, 0.177, CHARCOAL);
            for s in [-1., 1.] {
                m.pipe(
                    vec3(0., 0.564, s * 0.215),
                    vec3(0.21, 0.416, s * 0.132),
                    0.009,
                    CART,
                );
            }
            m.pipe(
                vec3(0.21, 0.416, -0.132),
                vec3(0.21, 0.416, 0.132),
                0.016,
                TRIM,
            );
        });
    }

    pub(super) fn cross(&mut self, p: Vec3, span: f32, color: Color) {
        self.block(p, vec3(span, 0.32 * span, 0.01), color);
        for s in [-1., 1.] {
            self.block(
                p + Vec3::Y * (s * 0.33 * span),
                vec3(0.32 * span, 0.34 * span, 0.01),
                color,
            );
        }
    }

    pub(super) fn notice(&mut self, p: Vec3, a: f32) {
        self.place(p, Quat::from_rotation_z(a), |m| {
            m.block(Vec3::Z * 0.004, vec3(0.31, 0.398, 0.008), COTTON);
            m.block(vec3(0., 0.12, 0.01), vec3(0.258, 0.037, 0.004), SLATE);
            for n in 0..4 {
                m.block(
                    vec3(0., 0.038 - 0.05 * n as f32, 0.01),
                    vec3(0.218, 0.012, 0.004),
                    CART,
                );
            }
            m.block(vec3(0.019, 0.185, 0.015), vec3(0.038, 0.024, 0.014), CLAY);
        });
    }

    pub(super) fn clipboard(&mut self, p: Vec3, a: f32) {
        self.place(p, Quat::from_rotation_y(a), |m| {
            m.pad(Vec3::Y * 0.01, vec3(0.328, 0.02, 0.435), 0.024, TRIM);
            m.block(Vec3::Y * 0.023, vec3(0.275, 0.006, 0.374), LINEN);
            m.block(vec3(0., 0.033, -0.18), vec3(0.153, 0.014, 0.053), STEEL);
            for n in 0..5 {
                m.block(
                    vec3(-0.018, 0.027, -0.105 + 0.052 * n as f32),
                    vec3(0.18, 0.002, 0.013),
                    CART,
                );
            }
            m.block(vec3(0.074, 0.028, 0.14), vec3(0.083, 0.004, 0.046), CLAY);
        });
    }

    fn worktop(&mut self, size: Vec3, finish: Color) {
        let s = size - vec3(0.084, 0., 0.10);
        self.block(Vec3::Y * 0.075, vec3(s.x - 0.11, 0.15, s.z - 0.065), TRIM);
        self.block(Vec3::Y * 0.515, vec3(s.x, 0.801, s.z), finish);
        self.pad(
            Vec3::Y * 0.922,
            vec3(size.x - 0.026, 0.055, size.z - 0.03),
            0.033,
            SLATE,
        );
        self.pad(Vec3::Y * 0.9725, vec3(size.x, 0.055, size.z), 0.049, TAPE);
    }

    fn ledger(&mut self) {
        let rack = world::SHELF;
        self.place(rack.center().with_y(0.), Quat::from_rotation_y(PI), |m| {
            let p = Vec3::ZERO;
            m.block(
                p - Vec3::Z * 0.214 + Vec3::Y * 1.023,
                vec3(0.899, 2.046, 0.042),
                SLATE,
            );
            for s in [-1., 1.] {
                m.block(p + vec3(0.44 * s, 1.04, 0.), vec3(0.056, 2.078, 0.45), CART);
            }
            for y in [0.082, 0.514, 0.91, 1.30, 1.68, 2.08] {
                m.block(p + Vec3::Y * (y - 0.025), vec3(0.856, 0.05, 0.46), ENAMEL);
                m.block(
                    p + vec3(-0.25, y - 0.025, 0.232),
                    vec3(0.202, 0.032, 0.004),
                    TAPE,
                );
            }
            for (a, y) in [
                (-0.18, 0.082),
                (0.18, 0.082),
                (-0.084, 0.514),
                (0.145, 0.91),
            ] {
                m.boxed(p + vec3(a, y, 0.017), 0.343, 0.261);
            }
        });
        let desk = world::DESK;
        self.place(desk.center().with_y(0.), Quat::from_rotation_y(PI), |m| {
            m.worktop(desk.size(), SLATE);
            for x in [-0.344, 0.344] {
                for i in 0..3 {
                    m.drawer(
                        vec3(x, 0.249 + i as f32 * 0.257, 0.30),
                        0.663,
                        0.226,
                        ENAMEL,
                    );
                }
            }
            m.clipboard(vec3(-0.16, 1., 0.01), 0.113);
            for n in 0..3 {
                let p = vec3(0.40, 1.0305 + 0.061 * n as f32, -0.053);
                m.place(p, Quat::from_rotation_y(n as f32 * 0.086), |b| {
                    b.block(
                        Vec3::ZERO,
                        vec3(0.28, 0.061, 0.398),
                        if n == 2 { CLAY } else { TEAL },
                    );
                    b.block(vec3(0., 0., 0.199), vec3(0.252, 0.042, 0.004), COTTON);
                });
            }
        });
        self.place(
            vec3(desk.center().x, 1.815, 9.082),
            Quat::from_rotation_y(PI),
            |m| {
                for x in [-0.349, 0.349] {
                    m.pipe(vec3(x, 0.187, 0.), vec3(x, 0.507, 0.), 0.012, TRIM);
                    m.block(vec3(x, 0.507, -0.034), vec3(0.058, 0.034, 0.088), STEEL);
                }
                m.block(Vec3::ZERO, vec3(0.984, 0.411, 0.043), TRIM);
                m.block(Vec3::Z * 0.030, vec3(0.917, 0.354, 0.017), LINEN);
                m.stencil(vec3(0., 0.03, 0.055), 0.025, "RENT DUE", CLAY);
                m.block(vec3(0., -0.087, 0.047), vec3(0.771, 0.021, 0.017), CLAY);
            },
        );
    }

    fn boxed(&mut self, base: Vec3, w: f32, h: f32) {
        self.pad(base + Vec3::Y * (h * 0.5), vec3(w, h, 0.317), 0.013, OAK);
        self.block(
            base + vec3(0., h * 0.5, 0.),
            vec3(0.069, h - 0.001, 0.322),
            TAPE,
        );
        self.block(
            base + vec3(-0.061, h * 0.54, 0.163),
            vec3(0.131, h * 0.62, 0.006),
            COTTON,
        );
        self.block(
            base + vec3(-0.061, h * 0.54, 0.167),
            vec3(0.098, 0.021, 0.002),
            TRIM,
        );
    }

    fn drawer(&mut self, p: Vec3, w: f32, h: f32, c: Color) {
        self.block(p, vec3(w, h, 0.028), c);
        self.block(p + Vec3::Z * 0.024, vec3(w * 0.39, 0.036, 0.023), TRIM);
        self.block(p + Vec3::Z * 0.04, vec3(w * 0.336, 0.024, 0.009), STEEL);
    }

    fn upgrade(&mut self, anchor: ClinicPropAnchor) {
        use ClinicPropAnchor::*;
        match anchor {
            SecretShelves => storage::shelves(self),
            Thread => self.place(
                world::THREAD.center().with_y(world::THREAD.min.y),
                Quat::from_rotation_y(PI),
                |m| {
                    for x in [-0.184, 0.184] {
                        for i in 0..2 {
                            let p = vec3(x, 0.158 * i as f32, 0.);
                            m.boxed(p, 0.346, 0.158);
                            m.block(
                                p + vec3(0.076, 0.08, 0.163),
                                vec3(0.081, 0.103, 0.005),
                                TEAL,
                            );
                            m.cross(p + vec3(0.076, 0.08, 0.17), 0.062, COTTON);
                        }
                    }
                },
            ),
            Cooler => self.place(world::COOLER.center().with_y(0.), Quat::IDENTITY, |m| {
                m.pad(Vec3::Y * 0.036, vec3(0.49, 0.072, 0.63), 0.06, SLATE);
                m.pad(Vec3::Y * 0.318, vec3(0.54, 0.51, 0.685), 0.054, DRAPE);
                m.pad(Vec3::Y * 0.58, vec3(0.544, 0.038, 0.699), 0.039, TRIM);
                m.pad(Vec3::Y * 0.644, vec3(0.557, 0.109, 0.714), 0.047, COTTON);
                for x in [-0.179, 0.179] {
                    m.block(vec3(x, 0.534, 0.346), vec3(0.058, 0.171, 0.033), STEEL);
                }
                m.cross(vec3(0., 0.297, 0.347), 0.207, COTTON);
            }),
            Lamp => self.place(world::LAMP.center().with_y(0.), Quat::IDENTITY, |m| {
                let a = vec3(-0.328, 2.37, -0.237);
                let b = vec3(-0.175, 2.274, 0.183);
                let c = vec3(0.129, 2.17, -0.024);
                m.pipe(a.with_y(world::LAMP.max.y), a.with_y(2.48), 0.132, SLATE);
                m.pipe(a, a.with_y(2.49), 0.046, STEEL);
                for (u, v) in [(a, b), (b, c)] {
                    m.pipe(u, v, 0.037, CART);
                    m.pipe(u - Vec3::Z * 0.045, u + Vec3::Z * 0.045, 0.069, COTTON);
                }
                m.pipe(c, c.with_y(2.07), 0.054, STEEL);
                m.pipe(c.with_y(2.11), c.with_y(2.069), 0.16, TRIM);
                m.pipe(c.with_y(2.069), c.with_y(1.987), 0.283, ENAMEL);
                m.pipe(c.with_y(1.987), c.with_y(1.979), 0.259, SLATE);
                for i in 0..6 {
                    let axis = Vec2::from_angle(i as f32 * PI / 3.) * 0.159;
                    let p = c.with_y(1.979) + vec3(axis.x, 0., axis.y);
                    m.pipe(p, p.with_y(1.96), 0.073, LINEN);
                }
            }),
            Shredder => self.place(
                world::SHREDDER.center().with_y(0.),
                Quat::from_rotation_y(PI),
                |m| {
                    m.pad(Vec3::Y * 0.045, vec3(0.473, 0.09, 0.497), 0.032, TRIM);
                    m.pad(Vec3::Y * 0.361, vec3(0.519, 0.617, 0.536), 0.046, SLATE);
                    m.block(vec3(0., 0.325, 0.273), vec3(0.404, 0.408, 0.014), CHARCOAL);
                    for i in -4..=4 {
                        let x = i as f32 * 0.039;
                        m.place(
                            vec3(x, 0.215 + 0.02 * (i % 2) as f32, 0.283),
                            Quat::from_rotation_z(0.175 * i as f32),
                            |b| b.block(Vec3::ZERO, vec3(0.016, 0.14, 0.006), COTTON),
                        );
                    }
                    m.pad(Vec3::Y * 0.746, vec3(0.551, 0.17, 0.568), 0.042, CART);
                    m.block(vec3(0., 0.834, -0.05), vec3(0.434, 0.006, 0.062), CHARCOAL);
                    m.block(vec3(0.136, 0.756, 0.291), vec3(0.099, 0.04, 0.019), OCHRE);
                },
            ),
        }
    }
}

pub(super) fn build(
    commands: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let finish = materials.add(StandardMaterial {
        perceptual_roughness: style::MATTE,
        metallic: 0.,
        ..default()
    });
    storage::light(commands, root);
    let mut spawn = |batch: Batch, upgrade: Option<ClinicPropAnchor>| {
        let mut entity = commands.spawn((
            ChildOf(root),
            batch.finish(meshes),
            MeshMaterial3d(finish.clone()),
            Transform::IDENTITY,
        ));
        if let Some(anchor) = upgrade {
            entity.insert((Visibility::Hidden, anchor, super::patient::Motion));
        }
    };
    let mut shell = Batch::default();
    shell.shell();
    spawn(shell, None);
    let mut annex = Batch::default();
    storage::build(&mut annex);
    spawn(annex, None);
    let mut furnishings = Batch::default();
    furnishings.reception();
    furnishings.ledger();
    spawn(furnishings, None);
    let mut exterior = Batch::default();
    yard::build(&mut exterior);
    spawn(exterior, None);
    for spec in crate::economy::UPGRADES {
        let anchor = spec.prop;
        let mut batch = Batch::default();
        batch.upgrade(anchor);
        spawn(batch, Some(anchor));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "overlapping finishes")]
    fn sloped_finishes_still_reject_a_too_thin_overlay() {
        let mut m = Batch::default();
        m.place(Vec3::ZERO, Quat::from_rotation_z(0.35), |m| {
            for y in [0., 0.009] {
                let p = Vec3::Y * y;
                m.quad([p, p + Vec3::X, p + Vec3::X + Vec3::Z, p + Vec3::Z], OAK);
            }
        });
        m.assert_separated();
    }

    #[test]
    fn window_reveals_have_one_owner_and_clear_the_pane() {
        for b in world::WINDOWS {
            let w = b.size().x.max(b.size().z);
            let mut m = Batch::default();
            m.wall(-1., 0.);
            m.glazed_opening(0., w, b.min.y, b.max.y, TRIM);
            m.wall(w, w + 1.);
            m.assert_separated();
            // Cast down the wall centreline. Only one reveal per edge may span the wall depth.
            for (axis, edge) in [(0, 0.), (0, w), (1, b.min.y), (1, b.max.y)] {
                let hits = m
                    .faces
                    .iter()
                    .filter(|face| {
                        let lo = face
                            .iter()
                            .fold(Vec3::splat(f32::INFINITY), |v, &p| v.min(p));
                        let hi = face
                            .iter()
                            .fold(Vec3::splat(f32::NEG_INFINITY), |v, &p| v.max(p));
                        let mid = if axis == 0 { b.center().y } else { w * 0.5 };
                        (lo[axis] - edge).abs() < 1e-5
                            && (hi[axis] - edge).abs() < 1e-5
                            && lo[1 - axis] < mid
                            && hi[1 - axis] > mid
                            && lo.z < 0.
                            && hi.z > 0.
                    })
                    .count();
                assert_eq!(hits, 1);
            }
        }
    }

    #[test]
    fn office_sightline_clears_op_pockets_rails_and_fixtures() {
        use super::super::{hospital_doors, layout};

        let glass = world::OP_OBSERVATION;
        let mut reveal = Batch::default();
        reveal.op_observation_wall();
        reveal.assert_separated();
        let op = hospital_doors::PORTALS[0];
        for i in 0..hospital_doors::PANELS {
            assert!(op.panel(i, 1.).max.x < glass.min.x - WINDOW_TRIM);
        }

        let mut shell = Batch::default();
        shell.shell();
        let eye = vec3(4., 1.65, 5.90);
        let delta = Vec3::Y * layout::PAD_TOP - eye;
        let ray = Ray3d::new(eye, Dir3::new(delta).unwrap());
        let cast = RayCast3d::from_ray(ray, delta.length());
        assert!(world::OBSERVATION.hit(&cast).is_some());
        assert!(glass.hit(&cast).is_some());
        for face in shell.faces {
            let bounds = world::Bounds {
                min: face.into_iter().fold(face[0], Vec3::min),
                max: face.into_iter().fold(face[0], Vec3::max),
            };
            assert!(bounds.hit(&cast).is_none(), "blocked by {bounds:?}");
        }
    }

    #[test]
    fn frames_and_returning_courses_have_no_duplicate_finish_faces() {
        let mut m = Batch::default();
        m.wall(-3., -0.96);
        m.wall(0.96, 3.);
        m.portal(0., "OP", "RECEPTION", CLAY);
        m.rail(-3., -0.96, 0.08, 3., OLIVE, [Through, Jamb]);
        m.rail(0.96, 3., 0.08, 3., OLIVE, [Jamb, Through]);
        m.place(Vec3::X * (-3.08), Quat::from_rotation_y(FRAC_PI_2), |m| {
            m.rail(-3., -0.08, 0.08, 3., OLIVE, [Return, Return]);
        });
        m.assert_separated();
    }

    #[test]
    fn clinic_tile_bed_and_apron_clear_their_walking_surfaces() {
        let mut m = Batch::default();
        m.shell();
        yard::build(&mut m);
        let mut slabs = 0;
        for face in &m.faces {
            let [a, b, _, d] = *face;
            if (b - a).cross(d - a).y > 1e-5
                && a.y < -1e-5
                && face.iter().all(|p| (p.y - a.y).abs() < 1e-5)
            {
                assert!(a.y <= -0.015, "interfering floor at {a}");
                slabs += 1;
            }
        }
        assert!(slabs >= 3);
    }

    #[test]
    fn directional_plaques_have_unique_pictograms_on_one_clear_plane() {
        let mut seen = Vec::new();
        for label in ["OFFICE", "OP", "DIAGNOSE", "EXIT", "CLINIC", "STAFF ONLY"] {
            let mut m = Batch::default();
            m.room_sign(label, 1.);
            m.assert_separated();
            // The mounted back is a butt joint. Outward plate and print planes
            // are separated from the header and from one another.
            for face in &m.faces {
                if face.iter().all(|v| (v.z - face[0].z).abs() < 1e-5) {
                    assert!(
                        [0., 0.036, 0.058]
                            .iter()
                            .any(|z| (face[0].z - z).abs() < 1e-5)
                    );
                }
            }
            let icon: Vec<_> = m
                .faces
                .iter()
                .filter(|q| q.iter().all(|p| p.x < -0.5 && p.z > 0.056))
                .copied()
                .collect();
            assert!(!icon.is_empty() && !seen.contains(&icon));
            seen.push(icon);
        }
    }

    #[test]
    fn fitted_props_stay_inside_their_world_envelopes() {
        for spec in crate::economy::UPGRADES {
            let mut geometry = Batch::default();
            geometry.upgrade(spec.prop);
            let mesh = geometry.surface.finish();
            let vertices = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let bounds = match spec.prop {
                ClinicPropAnchor::SecretShelves => world::SECRET_RACK,
                ClinicPropAnchor::Lamp => world::LAMP,
                ClinicPropAnchor::Thread => world::THREAD,
                ClinicPropAnchor::Shredder => world::SHREDDER,
                ClinicPropAnchor::Cooler => world::COOLER,
            };
            let mut mounted = false;
            for &xyz in vertices {
                let v = Vec3::from(xyz);
                assert!(
                    v.cmpge(bounds.min - Vec3::splat(1e-5)).all()
                        && v.cmple(bounds.max + Vec3::splat(1e-5)).all(),
                    "{} exceeds its reserved volume at {v}",
                    spec.id
                );
                let support = if spec.prop == ClinicPropAnchor::Lamp {
                    bounds.max.y
                } else {
                    bounds.min.y
                };
                mounted |= (v.y - support).abs() < 1e-5;
            }
            assert!(mounted, "{} must touch its support", spec.id);
        }
    }
}
