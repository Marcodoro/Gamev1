//! Prebuilt parametric meshes with a deformable work ribbon. Coordinates for the work field are in metres.
use super::style;
use bevy::{
    asset::RenderAssetUsages, image::ImageSampler, mesh::Indices, prelude::*,
    render::render_resource::PrimitiveTopology,
};
use std::f32::consts::TAU;

#[derive(Default)]
pub(super) struct Surface {
    positions: Vec<[f32; 3]>,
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
                self.positions.push(p.to_array());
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
        // Fans have one collapsed triangle at each pole. Discard these at build time.
        let mut indices = Vec::with_capacity(self.indices.len());
        for tri in self.indices.chunks_exact(3) {
            let v = |i: usize| Vec3::from(self.positions[tri[i] as usize]);
            if (v(1) - v(0)).cross(v(2) - v(0)).length_squared() > 1e-26 {
                indices.extend_from_slice(tri);
            }
        }
        style::flat(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(indices)),
        )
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
pub fn facet(z: f32, radius: f32) -> f32 {
    // Three planes on each side of the crest. The binding is shared across sizes.
    let z = z.abs();
    let slope = (0.007 / radius.max(0.041)).clamp(0.06, 0.154);
    // All socket sizes meet the same 30 mm binding. A wide chest must
    // flatten inside the field without poking back through the outer fold.
    let edge_slope = 0.244 + 2. * (0.007 / 0.058 - slope);
    -(z - 0.009).clamp(0., 0.014) * slope - (z - 0.023).max(0.) * edge_slope
}
pub(super) fn crown(z: f32) -> f32 {
    facet(z, 0.058)
}
#[cfg(test)]
pub(super) fn skin() -> Mesh {
    let mut m = Surface::default();
    m.patch(6, 8, |u, v| {
        let z = [-0.039, -0.023, -0.009, 0., 0.009, 0.023, 0.039][(u * 6.).round() as usize];
        let x = (v - 0.5) * 0.218;
        (
            vec3(x, crown(z), z),
            vec2(x / 0.24 + 0.5, z / 0.12 + 0.5),
            gray(1.),
        )
    });
    m.finish()
}

// Build once when the patient is admitted. Rows run from the collar to the
// foot skirt. The two central columns follow the actual, yawed opening near
// the field and relax into the channel between the legs further down the bed.
pub(super) fn surgical_drape(s: &super::patient::PatientSockets, site: &super::patient::Socket) -> Mesh {
    let pad = super::layout::PAD_HALF;
    let origin = site.table_pos + Vec3::Y * super::fx::FIELD_HEIGHT;
    let to_world = Quat::from_rotation_y(site.yaw);
    let collar = (s.torso.center.x - s.torso.half.x - 0.012).min(origin.x - 0.154);
    let leg = s.legs[1];
    let heel = (leg.center.x + leg.half.x).min(pad.x - 0.09);
    // Do not taper until the fabric has cleared the knuckles on both sides.
    let wrist = s.arms[0].center.x + s.arms[0].half.x * 1.12 + 0.078;
    let join = wrist.max(origin.x + 0.184).max(leg.center.x - leg.half.x + 0.13).min(heel - 0.31);
    // Table-space cloth grid. In-plane pleats are cut into the pattern. The
    // vertical degree of freedom settles under gravity once per admission.
    // The pinned binding and all picking remain in the same socket frame.
    const WIDTHS: [f32; 11] = [0., 0.09, 0.19, 0.32, 0.45, 0.58, 0.72, 0.87, 1., 1., 1.];
    const MID: usize = WIDTHS.len() - 1;
    const COLS: usize = 2 * WIDTHS.len();
    const ROWS: usize = 17;
    let rows: [f32; ROWS] = [
        collar,
        collar.lerp(origin.x - 0.107, 0.64),
        origin.x - 0.107,
        origin.x,
        origin.x + 0.107,
        (origin.x + 0.107).lerp(join, 0.54),
        join,
        join.lerp(heel, 0.27),
        join.lerp(heel, 0.51),
        join.lerp(heel, 0.68),
        heel - 0.078,
        heel,
        heel + 0.076,
        (heel + 0.076).lerp(pad.x + 0.012, 0.55),
        pad.x + 0.012,
        pad.x + 0.033,
        pad.x + 0.052,
    ];
    let foot = rows.len() - 3;
    use super::mannequin::Form;
    let chest = if s.pear { Form::Pear } else { Form::Torso };
    let mut grid = [[Vec3::ZERO; COLS]; ROWS];
    let mut floor = [[0.; COLS]; ROWS];
    let mut velocity = floor;
    let mut slack = [[Vec2::ZERO; COLS]; ROWS];
    let pinned = |i: usize, j: usize| (i == MID || i == MID + 1) && (2..=4).contains(&j);
    for (j, &x) in rows.iter().enumerate() {
        for i in 0..COLS {
            let side = if i <= MID { -1. } else { 1. };
            let k = if i <= MID { MID - i } else { i - MID - 1 };
            let t = WIDTHS[k];
            let field = origin + to_world * vec3(x - origin.x, 0., side * 0.038);
            let relax = match j {
                0 => 0.12,
                1..=4 => 0.,
                5 => 0.22,
                6 => 0.48,
                7 => 0.86,
                _ => 1.,
            };
            let pleat = (x * 24. + side * 0.94).sin();
            let fold = (i as f32 * 1.72 + x * 11.).cos();
            let mut z =
                field.z.lerp(side * (pad.y + 0.012), t).lerp(side * 0.008_f32.lerp(pad.y + 0.012, t), relax);
            let mut px = field.x.lerp(x, (t + relax).min(1.));
            if k > 8 {
                z += side * (k - 8) as f32 * (0.014 + 0.009 * pleat);
            }
            if j > foot {
                px += fold * 0.008 * (j - foot) as f32;
            }
            let at = vec2(px, z);
            // Expand by a fraction of a grid cell so the triangle spanning two
            // contacts clears the high point between them, including the cuffs.
            let support = |form: Form, center: Vec3, h: Vec3| {
                let dz = (at.y - center.z).clamp(-0.022, 0.022);
                let mut top = f32::NEG_INFINITY;
                for dx in [-0.036, 0., 0.036] {
                    top = top.max(form.support(center, h, at - vec2(dx, dz)));
                }
                top
            };
            let mut contact = support(chest, s.torso.center, s.torso.half);
            for arm in s.arms {
                let h = arm.half;
                contact = contact.max(support(Form::Arm, arm.center, h)).max(support(
                    Form::Hand,
                    arm.center + h * vec3(1.114, -0.214, 0.),
                    vec3(0.071, h.y * 0.68, h.z),
                ));
            }
            for leg in s.legs {
                let shoe = vec3(heel, s.shoe_half.y, leg.center.z);
                contact = contact.max(support(Form::Leg, leg.center, leg.half)).max(support(
                    Form::Shoe,
                    shoe,
                    s.shoe_half + vec3(0.014, 0., 0.004),
                ));
            }
            let rib = 1. - (z.abs() / s.torso.half.z).min(1.).powi(2);
            let chest_fold = (1. - ((x - s.torso.center.x) / s.torso.half.x + 0.35).abs()).max(0.);
            // The broad sheet hangs between the two leg ridges instead of
            // stretching a single flat triangle over both shins.
            let ridge = (1. - (z.abs() - leg.center.z).abs() / leg.half.z).max(0.);
            let pleat_height = (0.021 + 0.008 * pleat) * ridge * relax;
            contact = (contact + 0.019 + 0.024 * rib * chest_fold + pleat_height).max(0.011) + 0.006 * fold;
            let skirt = (k.saturating_sub(8)).max(j.saturating_sub(foot));
            if skirt > 0 {
                contact = if skirt == 1 { -0.063 } else { -0.207 } + pleat * 0.013 + fold * 0.007;
            }
            if (1..=5).contains(&j) && k < 2 {
                contact = contact.min(origin.y - 0.005);
            }
            if pinned(i, j) {
                contact = origin.y - 0.009;
            }
            floor[j][i] = contact;
            let mut p = vec3(px, contact, z);
            // Maximum rise of an unstretched link relative to its horizontal
            // span. Allow extra material for the roll around the mattress.
            let link =
                |q: Vec3, edge: bool| if edge { 0.162 } else { p.xz().distance(q.xz()) * 1.10 + 0.004 };
            if i > 0 {
                slack[j][i].x = link(grid[j][i - 1], i.min(COLS - i) < 3);
            }
            if j > 0 {
                slack[j][i].y = link(grid[j - 1][i], j > foot);
            }
            if !pinned(i, j) {
                p.y += 0.12;
            }
            grid[j][i] = p;
        }
    }

    // Damped, fixed-step position constraints. No edge crosses the window.
    const DT: f32 = 1. / 60.;
    for _ in 0..36 {
        for j in 0..rows.len() {
            for i in 0..COLS {
                if pinned(i, j) {
                    continue;
                }
                let v = &mut velocity[j][i];
                *v = *v * 0.84 - 9.81 * DT;
                let p = &mut grid[j][i];
                p.y = (p.y + *v * DT).max(floor[j][i]);
                if p.y == floor[j][i] {
                    *v = 0.;
                }
            }
        }
        // Bending stiffness spans the valleys between supports. Avoid smoothing
        // across the opening or pulling the free hems back onto the mattress.
        for j in 1..foot {
            for i in 2..COLS - 2 {
                if pinned(i, j) {
                    continue;
                }
                let across = (grid[j][i - 1].y + grid[j][i + 1].y) * 0.5;
                let down = (grid[j - 1][i].y + grid[j + 1][i].y) * 0.5;
                let y = &mut grid[j][i].y;
                *y = y.lerp(across.lerp(down, 0.3), 0.58).max(floor[j][i]);
            }
        }
        for reverse in [false, true] {
            for n in 0..rows.len() * COLS {
                let index = if reverse { rows.len() * COLS - 1 - n } else { n };
                let (i, j) = (index % COLS, index / COLS);
                let mut constrain = |a: usize, b: usize, limit: f32| {
                    let dy = grid[j][i].y - grid[b][a].y;
                    let excess = dy - dy.clamp(-limit, limit);
                    if excess == 0. {
                        return;
                    }
                    if !pinned(i, j) {
                        grid[j][i].y = (grid[j][i].y - excess * 0.5).max(floor[j][i]);
                    }
                    if !pinned(a, b) {
                        grid[b][a].y = (grid[b][a].y + excess * 0.5).max(floor[b][a]);
                    }
                };
                if i > 0 && !(i == MID + 1 && j == 3) {
                    constrain(i - 1, j, slack[j][i].x);
                }
                if j > 0 {
                    constrain(i, j - 1, slack[j][i].y);
                }
            }
        }
    }
    let point = |i: usize, j: usize| {
        let p = grid[j][i];
        let shade = 0.76 + 0.24 * ((p.y + 0.09) / 0.22).clamp(0., 1.);
        (
            to_world.inverse() * (p - origin),
            vec2(i as f32 / (COLS - 1) as f32, j as f32 / (rows.len() - 1) as f32),
            gray(shade),
        )
    };
    let mut m = Surface::default();
    for j in 0..rows.len() - 1 {
        for i in 0..COLS - 1 {
            if i == MID && (2..4).contains(&j) {
                continue;
            }
            m.patch(1, 1, |u, v| point(i + u as usize, j + v as usize));
        }
    }
    m.finish()
}

pub(super) fn drape() -> Mesh {
    let mut m = Surface::default();
    // Radii, height above skin and baked contact falloff across the binding.
    let rings = [
        vec4(0.097, 0.030, -0.002, 0.32),
        vec4(0.097, 0.030, 0.00098, 0.52),
        vec4(0.0976, 0.0306, 0.0012, 1.15),
        vec4(0.101, 0.034, 0.0014, 1.24),
        vec4(0.102, 0.035, 0.0006, 0.68),
        vec4(0.103, 0.036, 0.001, 0.95),
        vec4(0.111, 0.047, 0.0015, 1.),
        vec4(0.120, 0.059, 0.001, 0.92),
        vec4(0.122, 0.061, -0.0005, 0.78),
        vec4(0.122, 0.061, -0.013, 0.44),
    ];
    // Three facets per quadrant. The two short chamfers on either end
    // leave long, straight fabric folds and a crisp bonded edge.
    let quadrant = [Vec2::X, vec2(0.987, 0.61), vec2(0.744, 1.), Vec2::Y];
    m.patch(style::RIM, 9, |u, v| {
        let (i, t) = band(v, rings.len());
        let r = rings[i].lerp(rings[i + 1], t);
        let k = (u * style::RIM as f32).round() as usize % 12;
        let corner = quadrant[if k / 3 % 2 == 0 { k % 3 } else { 3 - k % 3 }];
        let sign = vec2(
            if (3..9).contains(&k) { -1. } else { 1. },
            if k >= 6 { -1. } else { 1. },
        );
        let p = corner * sign * r.xy();
        let s = ((p.y.abs() - 0.034) / 0.021).clamp(0., 1.);
        // The chamfer chords cross the crown's slope change at 23 mm.
        // Leave clearance for the flattest supported chest at the two ends.
        let end = if corner.x > 0.98 { 0.00112 } else { 0. };
        let y = crown(p.y.clamp(-0.04, 0.04))
            + r.z
            + end
            + s * (p.x * 102. + u * TAU * 3.).sin() * 0.00085;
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
    // Extrude the fold lengthwise. Duplicate the end rings at each cap so
    // neither the binding nor the crease needs alpha or a separate decal.
    let section = [
        vec3(-0.88, 0.0001, 0.54),
        vec3(-1., 0.0026, 0.83),
        vec3(-0.97, 0.0039, 0.58),
        vec3(-1., 0.0059, 0.85),
        vec3(-0.83, 0.0075, 0.96),
        vec3(-0.30, 0.008, 1.),
        vec3(-0.13, 0.0069, 0.73),
        vec3(0.06, 0.0082, 1.),
        vec3(0.81, 0.0076, 0.99),
        vec3(1., 0.0061, 0.86),
        vec3(0.95, 0.0040, 0.51),
        vec3(1., 0.0026, 0.81),
        vec3(0.86, 0., 0.53),
    ];
    let mut m = Surface::default();
    let n = section.len() as u32;
    m.patch(n, 5, |u, v| {
        let p = section[(u * n as f32).round() as usize % section.len()];
        let (x, s) = [
            (-1., 0.),
            (-1., 0.58),
            (-0.941, 1.),
            (0.941, 1.),
            (1., 0.58),
            (1., 0.),
        ][(5. * v).round() as usize];
        let y = 0.0039 + (p.y - 0.0039) * s;
        (
            vec3(x * 0.087, y, p.x * s * 0.011),
            vec2(x, p.x * s) * 0.5 + Vec2::splat(0.5),
            gray(p.z * (0.78 + 0.22 * s)),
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
    m.patch(style::RIM, 9, |u, v| {
        let (i, t) = band(v, rings.len());
        let r = rings[i].lerp(rings[i + 1], t);
        let a = TAU * u;
        let x = a.cos();
        let p = vec2(x, a.sin() * (1. + x * x).sqrt()) * r.x;
        (vec3(p.x, r.y, p.y), p * 0.4 + Vec2::splat(0.5), gray(r.z))
    });
    m.finish()
}

// The only mutable meshes have a fixed number of triangle vertices. The GPU
// sees one mesh per surface, including both halves of the cover. No new indices
// or heap buffers are built on pointer movement.
use super::seam::{Closure, Incision, SAMPLES};
const ROW: usize = 11;
const COLUMNS: usize = SAMPLES + 2;
const QUAD: [(usize, usize); 6] = [(0, 0), (0, 1), (1, 0), (1, 0), (0, 1), (1, 1)];
pub(super) const RIM_Y: f32 = 0.00087;
const CROSS: [(f32, f32, f32); ROW] = [
    (-1.13, -0.00021, 0.85),
    (-1.045, 0.0007, 1.08),
    (-1., RIM_Y, 1.15),
    (-0.995, -0.003, 0.74),
    (-0.96, -0.010, 0.41),
    (0., -0.010, 0.31),
    (0.96, -0.010, 0.41),
    (0.995, -0.003, 0.74),
    (1., RIM_Y, 1.15),
    (1.045, 0.0007, 1.08),
    (1.13, -0.00021, 0.85),
];

#[derive(Clone, Copy, Default)]
struct Vertex {
    p: Vec3,
    uv: Vec2,
    ao: f32,
}
type Grid = [[Vertex; ROW]; COLUMNS];
fn sheet() -> Mesh {
    let mut m = Surface::default();
    // Conservative initial bounds for all supported seats and stroke directions.
    m.patch((ROW - 1) as u32, (COLUMNS - 1) as u32, |u, v| {
        (
            vec3(0.24 * v - 0.12, -0.011 + 0.014 * u, u * 0.08 - 0.04),
            vec2(u, v),
            gray(1.),
        )
    });
    m.finish()
}
pub fn cover() -> Mesh {
    sheet()
}
pub fn ribbon() -> Mesh {
    sheet()
}

fn write_grid(mesh: &mut Mesh, grid: &Grid) {
    use bevy::mesh::VertexAttributeValues::{Float32x2, Float32x3, Float32x4};
    let mut normals = [[0.; 3]; (ROW - 1) * (COLUMNS - 1) * 2];
    let cell = |i: usize| {
        let (col, row) = QUAD[i % 6];
        grid[i / 6 / (ROW - 1) + col][i / 6 % (ROW - 1) + row]
    };
    let Some(Float32x3(positions)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else {
        return;
    };
    for (i, t) in positions.chunks_exact_mut(3).enumerate() {
        let [a, b, c] = [0, 1, 2].map(|j| cell(i * 3 + j).p);
        t.copy_from_slice(&[a.to_array(), b.to_array(), c.to_array()]);
        normals[i] = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
    }
    let Some(Float32x3(n)) = mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL) else {
        return;
    };
    for (t, normal) in n.chunks_exact_mut(3).zip(normals) {
        t.fill(normal);
    }
    let Some(Float32x2(uv)) = mesh.attribute_mut(Mesh::ATTRIBUTE_UV_0) else {
        return;
    };
    for (i, p) in uv.iter_mut().enumerate() {
        *p = cell(i).uv.to_array();
    }
    let Some(Float32x4(color)) = mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR) else {
        return;
    };
    for (i, p) in color.iter_mut().enumerate() {
        *p = gray(cell(i).ao);
    }
}

// Five strips per flap. The middle strip degenerates at the cut, so no triangle
// spans the opening. It is omitted by explicitly collapsing its triangle pairs.
pub fn fit_cover(mesh: &mut Mesh, c: &Closure, cut: &Incision, cutting: bool, open: bool) {
    let mut grid = [[Vertex::default(); ROW]; COLUMNS];
    let site = c.site;
    // Sweep along the nearest cardinal axis of the work plane. The residual
    // angle stays within 45 degrees even for a transverse or reversed site.
    let (s, cosa) = site.angle.sin_cos();
    let axis = vec2(cosa, -s);
    let along = if cosa.abs() >= s.abs() {
        Vec2::X * cosa.signum()
    } else {
        Vec2::NEG_Y * s.signum()
    };
    let across = along.perp();
    let sin = -across.dot(axis);
    let cos = along.dot(axis);
    let origin = vec2(site.seat.dot(along), site.seat.dot(across));
    let limits = if along.x == 0. {
        vec2(0.039, 0.109)
    } else {
        vec2(0.109, 0.039)
    };
    for (i, column) in grid.iter_mut().enumerate() {
        let u = i.saturating_sub(1).min(SAMPLES - 1) as f32 / (SAMPLES - 1) as f32;
        let x = (2. * u - 1.) * site.profile.half.x;
        let (mid, w) = if open || cutting {
            site.section(cut, c, cutting, u)
        } else {
            (0., 0.)
        };
        for (row, v) in column.iter_mut().enumerate() {
            let right = row > 4;
            let sign = if right { 1. } else { -1. };
            let edge = origin.y - sin * x + cos * (mid + sign * w);
            let d = sign * edge;
            let across_at = sign
                * match if right { row - 5 } else { 4 - row } {
                    0 => d,
                    1 => d.max(-0.009),
                    2 => d.max(0.009),
                    3 => d.max(0.023),
                    _ => limits.y,
                };
            let bound = limits.x - 0.0001;
            let along_at = if i == 0 {
                -limits.x
            } else if i == COLUMNS - 1 {
                limits.x
            } else {
                (origin.x + (x + (across_at - origin.y) * sin) / cos).clamp(-bound, bound)
            };
            let [x, z] = (along * along_at + across * across_at).to_array();
            *v = Vertex {
                p: vec3(x, facet(z, site.radius), z),
                uv: vec2(x / 0.24 + 0.5, z / 0.12 + 0.5),
                ao: 1.
                    - 0.3 * ((x.abs() / 0.098).max(z.abs() / 0.031) - 0.84).clamp(0., 0.16) / 0.16,
            };
        }
    }
    write_grid(mesh, &grid);
    use bevy::mesh::VertexAttributeValues::Float32x3;
    if let Some(Float32x3(positions)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        for band in positions.chunks_exact_mut(6 * (ROW - 1)) {
            let p = band[24];
            band[24..30].fill(p);
        }
    }
}

pub fn fit_ribbon(mesh: &mut Mesh, c: &Closure, cut: &Incision, cutting: bool) {
    let mut grid = [[Vertex::default(); ROW]; COLUMNS];
    let site = c.site;
    for (j, column) in grid.iter_mut().enumerate() {
        let i = j.saturating_sub(1).min(SAMPLES - 1);
        let u = i as f32 / (SAMPLES - 1) as f32;
        let x = site.profile.half.x * (2. * u - 1.);
        let (mid, width) = site.section(cut, c, cutting, u);
        for (pt, &(lateral, h, shade)) in column.iter_mut().zip(CROSS.iter()) {
            let z = mid + lateral * width;
            let y = site.height(vec2(x, z))
                + if width > 0. {
                    h
                } else {
                    0.
                };
            *pt = Vertex {
                p: vec3(x, y, z),
                uv: vec2(u, lateral),
                ao: shade,
            };
        }
    }
    write_grid(mesh, &grid);
}

pub(super) fn trace() -> Mesh {
    let mut m = Surface::default();
    m.patch(8, 3, |u, v| {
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
    m.patch(style::RIM, 4, |u, v| {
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
    m.patch(
        if matches!(section, HexHead) {
            style::HEX
        } else {
            style::SIDES
        },
        (profile.len() - 1) as u32,
        |u, v| {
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
                    radius *= if x < -16. { 0.96 } else { 1. };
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
        },
    );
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
            for i in 0..6 {
                let x = -10. + i as f32 * 5.;
                profile.extend([
                    (x + 0.45, 3.8),
                    (x + 1.4, 5.),
                    (x + 1.8, 5.),
                    (x + 3.8, 3.7),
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
            m.patch(style::RIM, 5, |u, v| {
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
    for i in 0..5 {
        let x = 23. + 4. * i as f32;
        handle.extend([(x, 3.2), (x + 0.45, 3.), (x + 0.9, 3.2)]);
    }
    handle.extend([(60., 4.25), (81., 4.6), (87., 4.3), (90., 3.), (91., 0.04)]);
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
        m.patch(3, 3, |u, v| {
            let coord = |t: f32| [-0.5, -0.41, 0.41, 0.5][(t * 3.).round() as usize];
            let p = vec3(coord(v), 0.5, coord(u));
            let inner = p.clamp(Vec3::splat(-0.41), Vec3::splat(0.41));
            let pos = q * (inner + (p - inner).normalize() * 0.09);
            (pos, vec2(u, v), gray(0.92 + pos.y * 0.16))
        });
    }
    m.finish()
}

fn filtered(image: &mut Image) {
    image.sampler = ImageSampler::nearest();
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
    fn field_and_tools_have_flat_face_normals() {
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
                normals.len() >= 36
                    && normals.chunks_exact(3).all(|n| n[0] == n[1]
                        && n[1] == n[2]
                        && Vec3::from_array(n[0]).is_normalized())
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
    fn binding_seats_on_extreme_radii_and_transverse_sites_stay_finite() {
        use super::super::{
            procedure::Object,
            seam::{ClosureSpec, STANDARD, SiteAnchor},
        };
        for r in [0.041, 0.058, 0.078, 0.19] {
            assert!((facet(0.030, r) - crown(0.030)).abs() < 1e-6);
        }
        let profile = super::super::seam::SiteProfile {
            closure: ClosureSpec {
                half: vec2(0.023, 0.010),
                pairs: 3,
                ..STANDARD.closure
            },
            ..STANDARD
        };
        let object = Object {
            offset: Vec2::ZERO,
            angle: std::f32::consts::FRAC_PI_2,
            ..Object::new(1, 1, false, &[])
        };
        let c = Closure::new(SiteAnchor::new(profile, object));
        let mut mesh = cover();
        fit_cover(&mut mesh, &c, &Incision::default(), false, true);
        let verts = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let mid = &verts[16 * 6 * (ROW - 1)..];
        assert!(verts.iter().all(|&v| Vec3::from(v).is_finite()));
        assert!((mid[5 * 6][0] - mid[3 * 6 + 1][0] - 0.020).abs() < 0.00001);
    }

    #[test]
    fn physical_cover_reveals_the_same_stationary_prop_in_either_direction() {
        use super::super::{
            cases::{Case, CaseVisibility},
            fx::seated_pose,
        };
        for direction in [-1., 1.] {
            let mut case = (0..1000)
                .map(Case::first)
                .find(|c| {
                    c.def.visibility == CaseVisibility::InternalHidden && !c.plan.object.second
                })
                .unwrap();
            case.scan = case.zone();
            case.xray(true);
            case.plan.finish();
            let seat = seated_pose(&case.plan, false);
            let half = case.plan.object.shape.def().half * seat.scale;
            assert!(seat.translation.y + half.y < 0. && seat.translation.y - half.y > -0.010);
            let mut mesh = cover();
            let mut previous = 0;
            let mut halfway = 0;
            let steps = 31;
            for pass in 0..2 {
                for j in 0..=steps {
                    let x = direction * 0.038 * (2. * j as f32 / steps as f32 - 1.);
                    case.plan.access(Some(vec2(x, 0.)), j == 0, true, 0.016);
                    let p = &case.plan;
                    assert_eq!(seat, seated_pose(p, false));
                    fit_cover(
                        &mut mesh,
                        &p.closure,
                        &p.incision,
                        p.cutting(),
                        case.slot_open(),
                    );
                    let verts = mesh
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap();
                    // Measure the actual gap between last left and first right vertices
                    // at each sample over the prop. No reliance on its visibility flag.
                    let uncovered = verts
                        .chunks_exact(6 * (ROW - 1))
                        .filter(|band| {
                            let a = Vec3::from(band[3 * 6 + 1]);
                            let b = Vec3::from(band[5 * 6]);
                            p.closure.site.plane(a.xz()).x.abs() < half.x && a.distance(b) > 0.001
                        })
                        .count();
                    if pass == 0 {
                        assert_eq!(uncovered, 0);
                        assert!(!case.exposed());
                    } else {
                        assert!(uncovered >= previous);
                        if j == 15 {
                            assert!((p.incision.progress - j as f32 / steps as f32).abs() < 0.001);
                            assert!(case.exposed() && !case.prop_present());
                            halfway = uncovered;
                        }
                        previous = uncovered;
                    }
                    assert_eq!(case.prop_present(), p.incision.progress >= 0.95);
                }
                case.plan.access(None, false, false, 0.016);
            }
            assert!(halfway > 0 && halfway < previous && case.prop_present());
            for n in 0..=45 {
                let grip = super::super::procedure::Contact {
                    id: super::super::tools::ToolId::Forceps, pinch:true, speed:0.1,
                    point:seat.translation.xz() + Vec2::X * n as f32 * 0.0015,
                };
                case.plan.tick(1./60.,Some(grip),0,&mut Vec::new());
                if case.plan.extracted { break; }
            }
            let lifted = seated_pose(&case.plan, false);
            assert!(lifted.translation.y > 0. && lifted.translation.x > seat.translation.x);
        }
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
