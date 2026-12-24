//! Prebuilt parametric meshes with a deformable work ribbon. Coordinates for the work field are in metres.
use bevy::{
    asset::RenderAssetUsages, image::ImageSampler, mesh::Indices, prelude::*,
    render::render_resource::PrimitiveTopology,
};
use std::f32::consts::TAU;

#[derive(Default)]
pub(super) struct Surface {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
impl Surface {
    pub(super) fn patch(
        &mut self,
        nu: u32,
        nv: u32,
        f: impl Fn(f32, f32) -> (Vec3, Vec2, [f32; 4]),
    ) {
        let start = self.positions.len() as u32;
        for j in 0..=nv {
            for i in 0..=nu {
                let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
                let (p, uv, color) = f(u, v);
                let du = f(u + 0.0001, v).0 - f(u - 0.0001, v).0;
                let dv = f(u, (v + 0.0001).min(1.)).0 - f(u, (v - 0.0001).max(0.)).0;
                self.positions.push(p.to_array());
                self.normals
                    .push(du.cross(dv).normalize_or(Vec3::Y).to_array());
                self.uv.push(uv.to_array());
                self.colors.push(color);
                if i < nu && j < nv {
                    let a = start + j * (nu + 1) + i;
                    let b = a + nu + 1;
                    self.indices
                        .extend_from_slice(&[a, a + 1, b, b, a + 1, b + 1]);
                }
            }
        }
    }
    pub(super) fn finish(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}
fn gray(v: f32) -> [f32; 4] {
    [v, v, v, 1.]
}
fn contour(u: f32, n: f32) -> Vec2 {
    let v = Vec2::from_angle(TAU * u);
    v / (v.x.abs().powf(n) + v.y.abs().powf(n)).powf(1. / n)
}
fn band(v: f32, len: usize) -> (usize, f32) {
    let t = v * (len - 1) as f32;
    let i = (t as usize).min(len - 2);
    (i, t - i as f32)
}
pub(super) fn crown(z: f32) -> f32 {
    -3.4 * z * z
}
pub(super) fn skin() -> Mesh {
    let mut m = Surface::default();
    m.patch(24, 56, |u, v| {
        let (x, z) = ((v - 0.5) * 0.218, (u - 0.5) * 0.078);
        let edge = ((x / 0.098).powi(4) + (z / 0.031).powi(4)).sqrt().sqrt();
        let ao = 1. - 0.37 * ((edge - 0.84) / 0.16).clamp(0., 1.).powi(2);
        (
            vec3(x, crown(z), z),
            vec2(x / 0.24 + 0.5, z / 0.12 + 0.5),
            gray(ao),
        )
    });
    m.finish()
}

pub(super) fn drape() -> Mesh {
    let mut m = Surface::default();
    // Radii, height above skin and baked contact falloff across the binding.
    let rings = [
        vec4(0.097, 0.030, -0.002, 0.32),
        vec4(0.097, 0.030, 0.0003, 0.52),
        vec4(0.0976, 0.0306, 0.0012, 1.15),
        vec4(0.101, 0.034, 0.0014, 1.24),
        vec4(0.102, 0.035, 0.0006, 0.68),
        vec4(0.103, 0.036, 0.001, 0.95),
        vec4(0.111, 0.047, 0.0015, 1.),
        vec4(0.120, 0.059, 0.001, 0.92),
        vec4(0.122, 0.061, -0.0005, 0.78),
        vec4(0.122, 0.061, -0.013, 0.44),
    ];
    m.patch(96, 36, |u, v| {
        let (i, t) = band(v, rings.len());
        let r = rings[i].lerp(rings[i + 1], t);
        let p = contour(u, 4. + v * 3.) * r.xy();
        let s = ((p.y.abs() - 0.034) / 0.021).clamp(0., 1.);
        let y =
            crown(p.y.clamp(-0.04, 0.04)) + r.z + s * (p.x * 102. + u * TAU * 3.).sin() * 0.00085;
        let edge = ((p.y + 0.047).abs() - 0.010).max(p.x.abs() - 0.086);
        let shadow = 0.46 + 0.54 * (edge / 0.007).clamp(0., 1.);
        (
            vec3(p.x, y, p.y),
            p / vec2(0.24, 0.12) + Vec2::splat(0.5),
            gray(r.w * shadow),
        )
    });
    m.finish()
}
pub(super) fn towel() -> Mesh {
    let mut m = Surface::default();
    let rings = [
        vec3(0.001, 0.008, 1.),
        vec3(0.65, 0.008, 1.),
        vec3(0.87, 0.0077, 0.96),
        vec3(0.97, 0.0068, 0.94),
        vec3(1., 0.005, 0.8),
        vec3(0.99, 0.004, 0.64),
        vec3(0.97, 0.0036, 0.53),
        vec3(1., 0.0028, 0.86),
        vec3(0.98, 0.0011, 0.79),
        vec3(0.92, -0.0006, 0.42),
    ];
    m.patch(80, 45, |u, v| {
        let (i, t) = band(v, rings.len());
        let r = rings[i].lerp(rings[i + 1], t);
        let p = contour(u, 6.) * r.x;
        let crease = (-((p.y + 0.28) * 9.).powi(2)).exp();
        let y = r.y - 0.0011 * crease - 0.00055 * p.x.powi(2) + 0.00026 * (p.x * 14. + p.y).cos();
        (
            vec3(p.x * 0.087, y, p.y * 0.011),
            p * 0.5 + Vec2::splat(0.5),
            gray(r.z - crease * 0.14),
        )
    });
    m.finish()
}

// The rolled rim is continuous. A dark inner gradient gives depth without a hole in the mannequin.
pub(super) fn recess() -> Mesh {
    let mut m = Surface::default();
    let rings = [
        vec3(0.001, 0.00022, 0.16),
        vec3(0.48, 0.00025, 0.23),
        vec3(0.76, 0.00036, 0.35),
        vec3(0.87, 0.0007, 0.45),
        vec3(0.94, 0.0021, 0.7),
        vec3(0.99, 0.00265, 1.),
        vec3(1.035, 0.0023, 1.09),
        vec3(1.09, 0.0011, 0.92),
        vec3(1.13, -0.0002, 0.67),
        vec3(1.16, -0.0036, 0.52),
    ];
    m.patch(72, 27, |u, v| {
        let (i, t) = band(v, rings.len());
        let r = rings[i].lerp(rings[i + 1], t);
        let a = TAU * u;
        let x = a.cos();
        let p = vec2(x, a.sin() * (1. + x * x).sqrt()) * r.x;
        (vec3(p.x, r.y, p.y), p * 0.4 + Vec2::splat(0.5), gray(r.z))
    });
    m.finish()
}

// A strip has a fixed index buffer. On pointer changes only the preallocated
// vertices move. Across the strip the profile stays the same height throughout.
pub(super) const RIM_Y: f32 = 0.00088;
const CROSS: &[(f32, f32, f32)] = &[
    (-1.10, -0.0002, 0.66),
    (-1.04, 0.00064, 1.08),
    (-1., RIM_Y, 1.12),
    (-0.94, 0.00055, 0.76),
    (-0.77, 0.00023, 0.36),
    (0., 0.00018, 0.17),
    (0.77, 0.00023, 0.36),
    (0.94, 0.00055, 0.76),
    (1., RIM_Y, 1.12),
    (1.04, 0.00064, 1.08),
    (1.10, -0.0002, 0.66),
];
pub(super) fn ribbon(ink: bool) -> Mesh {
    let mut m = Surface::default();
    m.patch(
        CROSS.len() as u32 - 1,
        super::seam::SAMPLES as u32 - 1,
        |u, v| {
            let (_, height, shade) = CROSS[(u * (CROSS.len() - 1) as f32).round() as usize];
            (
                vec3(0.1 * v - 0.05, height, u * 0.06 - 0.03),
                vec2(u, v),
                gray(if ink { 1. } else { shade }),
            )
        },
    );
    m.finish()
}

pub(super) fn fit_ribbon(
    mesh: &mut Mesh,
    closure: &super::seam::Closure,
    cut: &super::seam::Incision,
    cutting: bool,
    ink: bool,
) {
    use super::seam::{SAMPLES, rim_factor};
    use bevy::mesh::VertexAttributeValues::Float32x3;
    let site = closure.site;
    let h = site.profile.half.x;
    let Some(Float32x3(points)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else {
        return;
    };
    for (i, column) in points.chunks_exact_mut(CROSS.len()).enumerate() {
        let u = i as f32 / (SAMPLES - 1) as f32;
        let x = h * (2. * u - 1.);
        // Taper into the neighbouring sample at a stroke boundary. An unused
        // column's zero offset would pull a visible spike back to the guide.
        let stroke = if ink { &cut.ink } else { &cut.path };
        let j = if !cutting || stroke.contains(u) {
            i
        } else if i > 0 && stroke.mask & (1 << (i - 1)) != 0 {
            i - 1
        } else {
            (i + 1).min(SAMPLES - 1)
        };
        let mid = if ink {
            cut.ink.z[j]
        } else if cutting {
            cut.centre(j as f32 / (SAMPLES - 1) as f32)
        } else {
            closure.mid(x)
        };
        let taper = rim_factor(x / h);
        let width = if ink {
            if cut.ink.contains(u) && !cut.path.contains(u) {
                0.00059
            } else {
                0.
            }
        } else if cutting {
            if cut.path.contains(u) {
                0.00091_f32.lerp(site.profile.half.y, cut.spread) * taper
            } else {
                0.
            }
        } else {
            closure.width() * taper
        };
        for (pt, &(lateral, y, _)) in column.iter_mut().zip(CROSS) {
            // Width alone would leave vertical triangles at the old rim height.
            let z = mid + lateral * width;
            let surface = site.height(vec2(x, z));
            *pt = [
                x,
                surface
                    + if width == 0. {
                        0.
                    } else if ink {
                        0.00039
                    } else {
                        y
                    },
                z,
            ];
        }
    }
    // Same topology, no runtime index reconstruction or mesh traversal for picking.
    let Some(Float32x3(normals)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) else {
        return;
    };
    for row in normals.chunks_exact_mut(CROSS.len()) {
        for (n, &(s, _, _)) in row.iter_mut().zip(CROSS) {
            let tilt = if ink || s.abs() < 0.76 {
                0.
            } else if s.abs() > 1. {
                s.signum() * 0.32
            } else {
                -s.signum() * 0.54
            };
            *n = vec3(0., 1., tilt).normalize().to_array();
        }
    }
}

// A flattened, irregular contact mark. Its edge sinks into the bevel.
pub(super) fn trace() -> Mesh {
    let mut m = Surface::default();
    m.patch(24, 5, |u, v| {
        let a = TAU * u;
        let r = (0.001 + v) * (0.91 + 0.09 * (3. * a).cos() + 0.06 * (5. * a).sin());
        (
            vec3(r * a.cos(), 1. - v * v * 1.4, r * a.sin()),
            vec2(u, v),
            gray(0.68 + 0.32 * v),
        )
    });
    m.finish()
}

pub(super) fn contact_shadow() -> Mesh {
    let mut m = Surface::default();
    m.patch(28, 6, |u, v| {
        let p = contour(u, 3.5) * v;
        (
            vec3(p.x, 0., p.y),
            vec2(u, v),
            [1., 1., 1., 0.6 * (1. - v.powi(3))],
        )
    });
    m.finish()
}

// Profile is (axial mm, radial mm). The blade uses the same chamfered sections with a flattened cross section.
enum Section {
    Oval(f32),
    HexHead,
    Blade,
}
use Section::*;
fn turn(m: &mut Surface, profile: &[(f32, f32)], section: Section, offset: Vec3) {
    m.patch(32, (profile.len() - 1) as u32, |u, v| {
        let (i, t) = band(v, profile.len());
        let (x, r) = profile[i];
        let (next, r2) = profile[i + 1];
        let angle = u * TAU;
        let x = x.lerp(next, t);
        let mut radius = r.lerp(r2, t);
        let (flat, bow) = match section {
            Oval(f) => (f, 0.),
            Blade => (0.22, 0.85 * (v * std::f32::consts::PI).sin()),
            HexHead => {
                // Smoothly fade the six shallow flats into the neck chamfer.
                let fac = (-16. - x).clamp(0., 1.);
                radius *= 1. - fac * 0.052 * (1. + (angle * 6.).cos());
                (1., 0.)
            }
        };
        let point =
            vec3(x, bow + angle.cos() * radius, angle.sin() * radius * flat) * 0.001 + offset;
        let scratch = 0.94 + 0.055 * (angle * 9. + v * 3.).sin();
        (
            point,
            vec2(v, u),
            gray(scratch * (0.78 + 0.22 * angle.cos())),
        )
    });
}
pub(super) fn prop(kind: super::procedure::Shape) -> Mesh {
    use super::procedure::Shape::*;
    let mut m = Surface::default();
    match kind {
        Bolt => {
            let mut profile = vec![
                (-24., 0.03),
                (-24., 3.),
                (-24., 7.),
                (-23.3, 8.5),
                (-22., 9.1),
                (-18., 9.1),
                (-17., 8.4),
                (-16., 5.),
                (-15., 3.7),
                (-10., 3.7),
            ];
            for i in 0..10 {
                let x = -10. + i as f32 * 3.;
                profile.extend([
                    (x + 0.45, 3.8),
                    (x + 1.4, 5.),
                    (x + 1.8, 5.),
                    (x + 2.7, 3.7),
                ]);
            }
            profile.extend([(20., 3.7), (22., 2.8), (23., 0.04)]);
            turn(&mut m, &profile, HexHead, Vec3::ZERO);
        }
        Pin => turn(
            &mut m,
            &[
                (-24., 0.02),
                (-23.6, 3.),
                (-22., 5.),
                (-20., 5.5),
                (-18., 5.),
                (-17., 2.4),
                (17., 2.4),
                (23., 0.02),
            ],
            Oval(1.),
            Vec3::ZERO,
        ),
        Shard => turn(
            &mut m,
            &[
                (-23., 0.02),
                (-21., 1.5),
                (-19., 2.4),
                (-11., 3.1),
                (8., 2.2),
                (21., 0.8),
                (24., 0.02),
            ],
            Oval(3.3),
            Vec3::ZERO,
        ),
        Ring => {
            m.patch(64, 12, |u, v| {
                let a = TAU * u;
                let b = -v * TAU;
                let t = 0.0021 * b.cos();
                (
                    vec3(
                        (0.020 + t) * a.cos(),
                        0.0021 * b.sin(),
                        (0.009 + t) * a.sin(),
                    ),
                    vec2(u, v),
                    gray(0.92),
                )
            });
            turn(
                &mut m,
                &[(-3., 0.05), (-2., 2.9), (2., 2.9), (3., 0.05)],
                Oval(1.),
                Vec3::X * 0.019,
            );
        }
    }
    m.finish()
}
pub(super) fn marker() -> Mesh {
    let mut m = Surface::default();
    turn(
        &mut m,
        &[
            (0., 0.04),
            (0.5, 0.44),
            (2., 0.54),
            (4., 1.45),
            (6., 1.68),
            (7., 1.62),
            (8., 1.98),
            (56., 1.98),
            (57., 1.8),
            (58., 2.),
            (67., 2.),
            (68., 1.7),
            (68., 0.02),
        ],
        Oval(1.),
        Vec3::ZERO,
    );
    m.finish()
}

pub(super) fn blade() -> Mesh {
    let mut m = Surface::default();
    turn(
        &mut m,
        &[
            (0., 0.01),
            (2., 0.65),
            (6., 1.55),
            (12., 2.25),
            (18., 2.45),
            (19., 1.6),
            (26., 1.45),
        ],
        Blade,
        Vec3::ZERO,
    );
    let mut handle = vec![(18., 0.06), (19., 2.4), (22., 3.25)];
    for i in 0..12 {
        let x = 23. + 1.65 * i as f32;
        handle.extend([(x, 3.2), (x + 0.45, 3.), (x + 0.9, 3.2)]);
    }
    handle.extend([(60., 3.9), (81., 4.6), (87., 4.3), (90., 3.), (91., 0.04)]);
    turn(&mut m, &handle, Oval(0.55), Vec3::ZERO);
    m.finish()
}

// Unit bevel used by the hub, tool grips and small folded edges.
pub(super) fn rounded() -> Mesh {
    let mut m = Surface::default();
    for q in [
        Quat::IDENTITY,
        Quat::from_rotation_x(TAU * 0.5),
        Quat::from_rotation_z(TAU * 0.25),
        Quat::from_rotation_z(-TAU * 0.25),
        Quat::from_rotation_x(TAU * 0.25),
        Quat::from_rotation_x(-TAU * 0.25),
    ] {
        m.patch(7, 7, |u, v| {
            let coord = |t: f32| {
                let a = t * 7.;
                if a <= 3. {
                    -0.5 + a * 0.03
                } else if a >= 4. {
                    0.5 + (a - 7.) * 0.03
                } else {
                    (a - 3.5) * 0.82
                }
            };
            let p = vec3(coord(v), 0.5, coord(u));
            let inner = p.clamp(Vec3::splat(-0.41), Vec3::splat(0.41));
            let pos = q * (inner + (p - inner).normalize() * 0.09);
            (pos, vec2(u, v), gray(0.92 + pos.y * 0.16))
        });
    }
    m.finish()
}

pub(super) fn filtered(image: &mut Image) {
    image.sampler = ImageSampler::linear();
    let mut size = image.size();
    let mut len = 0;
    for _ in 0..4 {
        len += size.x * size.y * 4;
        size /= 2;
    }
    image.texture_descriptor.mip_level_count = 4;
    image.data.as_mut().unwrap().resize(len as usize, 255);
}
pub(super) fn mips(data: &mut [u8], mut w: usize, mut h: usize) {
    let mut at = 0;
    for _ in 1..4 {
        let next = at + 4 * w * h;
        for y in 0..h / 2 {
            for x in 0..w / 2 {
                let src = at + 8 * (y * w + x);
                for c in 0..4 {
                    let p = src + c;
                    data[next + 4 * (y * (w / 2) + x) + c] = ((data[p] as u16
                        + data[p + 4] as u16
                        + data[p + w * 4] as u16
                        + data[p + w * 4 + 4] as u16)
                        / 4) as u8;
                }
            }
        }
        at = next;
        w /= 2;
        h /= 2;
    }
}
// StandardMaterial reads roughness from green and metalness from blue.
pub(super) fn steel(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::render::render_resource::TextureFormat;
    let h = super::displays::blank_image((128, 128), images);
    let mut im = images.get_mut(&h).unwrap();
    im.texture_descriptor.format = TextureFormat::Rgba8Unorm;
    filtered(&mut im);
    let data = im.data.as_mut().unwrap();
    for (i, p) in data[..128 * 128 * 4].chunks_exact_mut(4).enumerate() {
        let grain = (((i / 128) * 31 + i / 19) % 33) as u8;
        let scuff = if (i / 128 + i / 53) % 37 == 0 { 26 } else { 0 };
        p.copy_from_slice(&[255, 197 + grain + scuff, 251, 255]);
    }
    mips(data, 128, 128);
    h
}
pub(super) fn weave(images: &mut Assets<Image>) -> Handle<Image> {
    let h = super::displays::blank_image((128, 128), images);
    let mut im = images.get_mut(&h).unwrap();
    filtered(&mut im);
    let data = im.data.as_mut().unwrap();
    for (i, p) in data[..128 * 128 * 4].chunks_exact_mut(4).enumerate() {
        let n = 245 + ((i % 2 + i / 128 % 2) * 3 + (i * 109 % 5)) as u8;
        p.copy_from_slice(&[n, n, n, 255]);
    }
    mips(data, 128, 128);
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues::Float32x3;
    #[test]
    fn field_and_tools_have_finite_smooth_normals() {
        use super::super::procedure::Shape::*;
        for mesh in [
            skin(),
            drape(),
            towel(),
            recess(),
            marker(),
            blade(),
            prop(Bolt),
            prop(Ring),
            prop(Pin),
            prop(Shard),
        ] {
            let Some(Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!()
            };
            assert!(
                normals.len() > 100 && normals.iter().all(|n| Vec3::from_array(*n).is_normalized())
            );
        }
        let limb = skin();
        let Some(Float32x3(points)) = limb.attribute(Mesh::ATTRIBUTE_POSITION) else {
            panic!()
        };
        assert!(
            points
                .iter()
                .all(|&[_, y, z]| (y - crown(z)).abs() < 0.00001)
        );
        assert!(crown(0.) > crown(0.03));
    }
    #[test]
    fn seated_tools_and_all_pair_centers_fit_the_fenestration() {
        use super::super::{cases::Case, seam::Edge};
        for c in (0..256).map(Case::first) {
            let closure = &c.plan.closure;
            let anchor = closure.site;
            let pose = anchor.tangent();
            for pair in 0..anchor.profile.pairs {
                for side in [true, false] {
                    let p = closure.point(Edge { pair, side });
                    let v = pose.transform_point(vec3(p.x, 0., p.y));
                    assert!((v.x / 0.097).powi(4) + (v.z / 0.03).powi(4) < 1.);
                    assert!((crown(v.z) - v.y).abs() < 0.002);
                    assert!(anchor.plane(v.xz()).distance(p) < 0.0001);
                }
            }
            assert!(anchor.seat.x.abs() + 0.024 * c.plan.object.scale() < 0.097);
        }
    }
}
