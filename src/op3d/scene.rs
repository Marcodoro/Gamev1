use bevy::{
    gltf::GltfMaterialName, prelude::*, transform::helper::TransformHelper,
    world_serialization::WorldInstanceReady,
};

use super::{
    CHARCOAL, Room3d,
    camera::{Rig, Station},
    layout::*,
};

use super::displays::{Display, screen};

#[derive(Resource)]
pub(super) struct TablePlacement {
    offset: Vec3,
    scale: f32,
    yaw: f32,
    pub stations: std::sync::OnceLock<[(Station, Aabb3d); 4]>,
}

impl Default for TablePlacement {
    fn default() -> Self {
        Self {
            offset: Vec3::ZERO,
            scale: UNIT,
            yaw: TABLE_YAW,
            stations: default(),
        }
    }
}

impl TablePlacement {
    #[cfg(debug_assertions)]
    fn transform(&self) -> Transform {
        Transform::from_translation(self.offset)
            .with_rotation(Quat::from_rotation_y(self.yaw))
            .with_scale(Vec3::splat(self.scale))
    }

    // Camera and hit volume follow live edits about the grounded pedestal.
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.offset + Quat::from_rotation_y(self.yaw - TABLE_YAW) * p * (self.scale / UNIT)
    }

    pub fn pad_bounds(&self) -> Aabb3d {
        let axes = Mat3::from_rotation_y(self.yaw - TABLE_YAW).abs();
        let half = axes * Vec3::new(PAD_HALF.x, 0.218, PAD_HALF.y + 0.075) * (self.scale / UNIT);
        Aabb3d::new(self.point(Vec3::Y * (PAD_TOP + 0.08)), half)
    }

    pub fn surface(&self) -> super::physics::Surface {
        super::physics::Surface {
            top: self.point(Vec3::Y * PAD_TOP),
            half: PAD_HALF * (self.scale / UNIT),
            yaw: self.yaw - TABLE_YAW,
        }
    }
}

#[derive(Component)]
pub(super) struct Table;

#[cfg(debug_assertions)]
pub(super) fn adjust_table(
    keys: Res<ButtonInput<KeyCode>>,
    rig: Res<Rig>,
    mut table: ResMut<TablePlacement>,
    mut root: Query<&mut Transform, With<Table>>,
) {
    use KeyCode::*;
    if rig.room != Room3d::Op || !keys.pressed(KeyO) {
        return;
    }
    let step =
        |plus, minus| (keys.just_pressed(plus) as i32 - keys.just_pressed(minus) as i32) as f32;
    let delta = Vec3::new(
        step(ArrowRight, ArrowLeft),
        step(PageUp, PageDown),
        step(ArrowDown, ArrowUp),
    );
    let turn = step(KeyE, KeyQ);
    let scale = step(BracketRight, BracketLeft);
    if delta == Vec3::ZERO && turn == 0. && scale == 0. {
        return;
    }
    table.stations.take();
    table.offset += delta * 0.01;
    table.yaw += turn.to_radians();
    table.scale = (table.scale + scale * 0.005).clamp(0.1, 0.6);
    for mut pose in &mut root {
        *pose = table.transform();
    }
    let Vec3 { x, y, z } = table.offset;
    println!(
        "const OP_TABLE_OFFSET: Vec3 = Vec3::new({x:.3}, {y:.3}, {z:.3});\n\
              const OP_TABLE_SCALE: f32 = {:.3};\nconst OP_TABLE_ROT_Y: f32 = {:.6};",
        table.scale, table.yaw
    );
}

#[derive(Component)]
pub(super) struct PropModel(pub usize, pub Room3d);

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer, op: &super::rooms::Room) {
    commands
        .spawn((
            ChildOf(op.root),
            WorldAssetRoot(assets.load(
                GltfAssetLabel::Scene(0).from_asset("embedded://models/OPSaalEXPUPDATED.glb"),
            )),
        ))
        .observe(assemble);
}

// The file contains a flat Blender export. Bake its transforms once and merge
// static pieces by finish *within* each independently moving assembly.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Assembly {
    Shell,
    Table,
    Guard,
    Light,
    Cart,
    Stool,
    Viewer,
    Stand,
    Prep,
}

fn group(node: &str, finish: &str) -> Option<Assembly> {
    use Assembly::*;
    let suffix = |base: &str| {
        node.strip_prefix(base)?
            .strip_prefix('.')?
            .parse::<u16>()
            .ok()
    };
    // Two exact duplicate meshes, the old fabric skirt over the drawer, lamp
    // pinpoints, and recessed screen planes replaced by live instrument faces.
    if finish == "Leuchte"
        || matches!(
            node,
            "Cube.008"
                | "Cube.038"
                | "Plane"
                | "Plane.001"
                | "Plane.002"
                | "Plane.003"
                | "Plane.004"
                | "Plane.005"
        )
    {
        return None;
    }
    Some(match node {
        "Boden" | "Hauptwand" | "Cube.043" | "Cube.044" => Shell,
        "Cube" | "Cube.001" | "Cube.002" | "Cube.003" | "Cube.004" | "Cube.005" | "Cube.006" => {
            Table
        }
        "Cylinder" | "Cylinder.001" | "BézierCurve" | "BézierCurve.001" => Guard,
        "Cube.029" | "Cylinder.170" | "Cylinder.171" | "Cylinder.172" => Viewer,
        "02-Flaschen" | "O2-Flasche2" => Cart,
        "NurbsPath" => Stand,
        _ => match (suffix("Cube"), suffix("Cylinder"), suffix("BézierCurve")) {
            (Some(7..=11), _, _) | (_, Some(2..=145 | 152), _) | (_, _, Some(2..=3)) => Light,
            (Some(12..=19), _, _) | (_, Some(146..=151), _) | (_, _, Some(4..=7)) => Cart,
            (Some(20..=23), _, _) => Prep,
            (Some(24..=28), _, _) => return None, // Fitted sliding cabinet replaces the fixed top.
            (Some(30..=34), _, _) | (_, Some(154..=160), _) => Stool,
            (Some(35..=42), _, _) | (_, Some(161..=169), _) | (_, _, Some(8..=11)) => Stand,
            _ => return None,
        },
    })
}

fn finish(name: &str) -> StandardMaterial {
    let (rgb, roughness, metallic) = match name {
        "Boden" => (0x827e78, 0.94, 0.),
        "Wand" => (0xa5978a, 0.94, 0.),
        "OP-Tisch_Polster" => (0x303940, 0.86, 0.),
        "OP-Metall" => (0x9ca7ac, super::style::METAL_ROUGHNESS, super::style::METALNESS),
        "GummiSchlauch" => (0x3f655b, 0.87, 0.),
        "Klinisch_Weiss" => (0xb7bfbe, 0.86, 0.),
        "Klinisch_HellBlau" => (0x788b91, 0.84, 0.),
        "Infusionsbeutel" => (0xb7c6c4, 0.78, 0.),
        "Blut" | "Rot" => (0x80483e, 0.79, 0.),
        "02Flaschenoben" => (0x97a5ab, 0.46, super::style::METALNESS),
        "O2Flaschen" | "Grün" => (0x35675c, 0.82, 0.),
        "Text_O2" => (0xc0cbce, 0.85, 0.),
        "Monitorfläche" => (0x1d292f, 0.79, 0.),
        _ => (0x929e9f, 0.81, 0.),
    };
    StandardMaterial {
        base_color: Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

#[derive(Default)]
struct Batch {
    p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
impl Batch {
    fn append(&mut self, mesh: &Mesh, tx: bevy::math::Affine3A, pivot: Vec3) {
        let start = self.p.len() as u32;
        let normal = tx.matrix3.inverse().transpose();
        let data = |attr| mesh.attribute(attr).unwrap().as_float3().unwrap();
        for (&p, &n) in data(Mesh::ATTRIBUTE_POSITION)
            .iter()
            .zip(data(Mesh::ATTRIBUTE_NORMAL))
        {
            let at = tx.transform_point3(p.into());
            self.p.push((at - pivot).to_array());
            self.n
                .push((normal * Vec3::from(n)).normalize_or(Vec3::Y).to_array());
            let shade = 0.76 + 0.24 * ((at.y - FLOOR) * 1.6).clamp(0., 1.);
            self.colors.push([shade, shade, shade, 1.]);
        }
        let first = self.indices.len();
        self.indices
            .extend(mesh.indices().unwrap().iter().map(|j| start + j as u32));
        if tx.matrix3.determinant() < 0. {
            for tri in self.indices[first..].chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
    }
    fn mesh(self) -> Mesh {
        Mesh::new(
            bevy::render::render_resource::PrimitiveTopology::TriangleList,
            default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(bevy::mesh::Indices::U32(self.indices))
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Scene import runs once on WorldInstanceReady"
)]
fn assemble(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<&Name>,
    transforms: TransformHelper,
    pieces: Query<(&ChildOf, &Mesh3d, Option<&GltfMaterialName>)>,
    placement: Res<TablePlacement>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    use Assembly::*;
    use std::collections::BTreeMap;
    let room = ready.entity;
    let mut assembly = |position, yaw, scale| {
        commands
            .spawn((
                ChildOf(room),
                Visibility::Inherited,
                Transform::from_translation(position)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(scale),
            ))
            .id()
    };
    let shell = assembly(Vec3::ZERO, PLAN_YAW, Vec3::splat(UNIT));
    let table = assembly(
        placement.offset,
        placement.yaw,
        Vec3::splat(placement.scale),
    );
    let stool = assembly(STOOL, PLAN_YAW, Vec3::splat(UNIT));
    let cart = assembly(CART, CART_YAW + std::f32::consts::PI, Vec3::splat(UNIT));
    let viewer = assembly(XRAY, PLAN_YAW, vec3(UNIT, 0.40, 0.46));
    let prep = assembly(
        PREP.top.with_y(0.),
        PLAN_YAW,
        vec3(0.295, (PREP.top.y - 0.150) / 2.522, 0.30),
    );
    commands.entity(table).insert(self::Table);
    commands.entity(stool).insert(PropModel(0, Room3d::Op));
    let mut batches = BTreeMap::new();
    let mut paints = BTreeMap::new();
    for entity in children.iter_descendants(room) {
        let Ok((parent, handle, mat)) = pieces.get(entity) else {
            continue;
        };
        let node = parent.parent();
        let name = names.get(node).unwrap().as_str();
        let surface = mat.map_or("", |n| n.0.as_str());
        commands.entity(node).despawn();
        let Some(kind) = group(name, surface) else {
            continue;
        };
        let (owner, pivot) = match kind {
            Shell | Light | Stand => (shell, ORIGIN),
            Guard | Table => (table, ORIGIN),
            Cart => (cart, CART_PIVOT),
            Viewer => (viewer, VIEWER_PIVOT),
            Stool => (stool, STOOL_PIVOT),
            Prep => (prep, FRAME_PIVOT),
        };
        let mut tx = transforms
            .compute_global_transform(entity)
            .unwrap()
            .affine();
        let src = meshes.get(&handle.0).unwrap();
        // Bring the split pads (up to 3.4 mm lower) flush with the support collider.
        if kind == Table && surface == "OP-Tisch_Polster" {
            let top = src
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
                .iter()
                .map(|p| tx.transform_point3((*p).into()).y)
                .fold(f32::NEG_INFINITY, f32::max);
            tx.translation.y += FLOOR + PAD_TOP / UNIT - top;
        }
        batches
            .entry((kind, surface, owner))
            .or_insert_with(Batch::default)
            .append(src, tx, pivot);
    }
    #[cfg(debug_assertions)]
    println!(
        "OPSaalEXPUPDATED: {} batches, {} triangles",
        batches.len(),
        batches.values().map(|b| b.indices.len() / 3).sum::<usize>()
    );
    for ((kind, name, owner), batch) in batches {
        let mat = paints
            .entry(name)
            .or_insert_with(|| materials.add(finish(name)));
        let mut item = commands.spawn((
            ChildOf(owner),
            Mesh3d(meshes.add(batch.mesh())),
            MeshMaterial3d(mat.clone()),
        ));
        if matches!(kind, Light | Shell | Viewer | Stand) {
            item.insert(bevy::light::NotShadowCaster);
        }
        if kind == Guard {
            item.insert(UpperGuard);
        }
        if kind == Table && name == "OP-Tisch_Polster" {
            item.insert(Highlight::new(Station::Patient, mat, &mut materials));
        }
    }
    fit_room(
        &mut commands,
        room,
        table,
        stool,
        &mut meshes,
        &mut materials,
        &mut images,
    );
}

#[derive(Component)]
pub(super) struct UpperGuard;

pub(super) fn guard_view(
    rig: Res<Rig>,
    mut previous: Local<bool>,
    mut guards: Query<&mut Visibility, With<UpperGuard>>,
    added: Query<(), Added<UpperGuard>>,
) {
    let hidden = rig.room == Room3d::Op && rig.station == Station::Patient;
    if *previous == hidden && added.is_empty() {
        return;
    }
    *previous = hidden;
    for mut visibility in &mut guards {
        visibility.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

#[derive(Component)]
pub(super) struct Highlight {
    station: Station,
    base: Handle<StandardMaterial>,
    lit: Handle<StandardMaterial>,
}

impl Highlight {
    pub(super) fn new(
        station: Station,
        base: &Handle<StandardMaterial>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let mut lit = materials.get(base).unwrap().clone();
        lit.emissive = LinearRgba::rgb(0.012, 0.052, 0.041);
        Self {
            station,
            base: base.clone(),
            lit: materials.add(lit),
        }
    }
}

pub(super) fn highlight(
    rig: Res<Rig>,
    mut previous: Local<Option<Station>>,
    mut surfaces: Query<(&Highlight, &mut MeshMaterial3d<StandardMaterial>)>,
    added: Query<(), Added<Highlight>>,
) {
    let old = *previous;
    if old == rig.hover && (old.is_none() || added.is_empty()) {
        return;
    }
    *previous = rig.hover;
    for (item, mut material) in &mut surfaces {
        if old != Some(item.station) && rig.hover != Some(item.station) {
            continue;
        }
        let target = if rig.hover == Some(item.station) {
            &item.lit
        } else {
            &item.base
        };
        if material.0 != *target {
            material.0 = target.clone();
        }
    }
}

fn fit_room(
    commands: &mut Commands,
    room: Entity,
    table: Entity,
    stool: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let trim = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(63, 66, 65),
        perceptual_roughness: 0.91,
        ..default()
    });
    let casing = materials.add(finish("Klinisch_HellBlau"));
    let wall = materials.add(finish("Wand"));
    let frame = materials.add(StandardMaterial {
        base_color: CHARCOAL,
        perceptual_roughness: 0.87,
        ..default()
    });
    let cube = meshes.add(Cuboid::default());
    let block = |commands: &mut Commands, parent, p, size, mat: &Handle<StandardMaterial>| {
        commands
            .spawn((
                ChildOf(parent),
                Mesh3d(cube.clone()),
                MeshMaterial3d(mat.clone()),
                bevy::light::NotShadowCaster,
                Transform::from_translation(p).with_scale(size),
            ))
            .id()
    };
    // Complete the missing ceiling and trim. The front stays open for the wide lens.
    block(
        commands,
        room,
        vec3(0., CEILING + 0.04, -0.28),
        vec3(5.4, 0.08, 5.32),
        &wall,
    );
    block(
        commands,
        room,
        vec3(0., 0.07, BACK + 0.015),
        vec3(5.1, 0.14, 0.036),
        &trim,
    );
    block(
        commands,
        room,
        vec3(0., 1.02, BACK + 0.024),
        vec3(5.1, 0.09, 0.052),
        &casing,
    );
    for x in [LEFT + 0.015, RIGHT - 0.015] {
        block(
            commands,
            room,
            vec3(x, 0.07, -0.29),
            vec3(0.035, 0.14, 5.23),
            &trim,
        );
    }
    // Cube.044 ends at z=-1.064. Frame the opening on the cart side.
    for z in DOOR.to_array() {
        block(
            commands,
            room,
            vec3(RIGHT, 1.08, z),
            vec3(0.085, 2.16, 0.08),
            &trim,
        );
    }
    block(
        commands,
        room,
        vec3(RIGHT, 2.14, DOOR.element_sum() * 0.5),
        vec3(0.085, 0.10, 1.20),
        &trim,
    );
    block(
        commands,
        room,
        vec3(RIGHT + 0.088, 1.05, DOOR.element_sum() * 0.5),
        vec3(0.10, 2.1, 1.13),
        &casing,
    );
    block(
        commands,
        room,
        vec3(RIGHT + 0.05, 1.28, 1.2),
        vec3(0.10, 2.56, 2.29),
        &wall,
    );
    // Lamp diode clusters reduce to two quiet, diffuse faces under the housings.
    let diffuser = meshes.add(Cylinder::new(0.129, 0.008).mesh().resolution(28));
    let ceramic = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(181, 189, 182),
        emissive: LinearRgba::rgb(0.32, 0.34, 0.33),
        perceptual_roughness: 0.82,
        ..default()
    });
    for p in HEADS {
        commands.spawn((
            ChildOf(room),
            Mesh3d(diffuser.clone()),
            MeshMaterial3d(ceramic.clone()),
            Transform::from_translation(p - Vec3::Y * 0.003),
            bevy::light::NotShadowCaster,
        ));
    }
    let shadow = meshes.add(super::geometry::contact_shadow());
    let shade = materials.add(StandardMaterial {
        base_color: Color::srgba(0.032, 0.038, 0.04, 0.75),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    // The lightbox is the only wall-mounted display. Its contact fades into the tile.
    commands.spawn((
        ChildOf(room),
        Mesh3d(shadow.clone()),
        MeshMaterial3d(shade.clone()),
        Transform::from_translation(XRAY.with_z(BACK + 0.006) - Vec3::Y * 0.023)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
            .with_scale(vec3(FILM.x * 0.62, 1., FILM.y * 0.656)),
        bevy::light::NotShadowCaster,
    ));
    let base = Quat::from_rotation_y(-TABLE_YAW) * PLINTH / UNIT;
    for (owner, p, size) in [
        (table, base, vec2(0.46, 0.46) / UNIT),
        (stool, Vec3::ZERO, vec2(0.41, 0.40) / UNIT),
        (room, CART, vec2(0.56, 0.39)),
        (room, PREP.top.with_y(0.), vec2(0.50, 0.45)),
        (room, STAND, vec2(0.40, 0.36)),
    ] {
        commands.spawn((
            ChildOf(owner),
            Mesh3d(shadow.clone()),
            MeshMaterial3d(shade.clone()),
            Transform::from_translation(p + Vec3::Y * 0.002).with_scale(vec3(size.x, 1., size.y)),
            bevy::light::NotShadowCaster,
        ));
    }
    for (kind, at, dim, yaw, station) in [
        (Display::Xray, XRAY, FILM, 0., Station::Diagnostics),
        (Display::Signal, monitor(), LCD, CART_YAW, Station::Monitor),
    ] {
        let mount = commands
            .spawn((
                ChildOf(room),
                Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw)),
                Visibility::Inherited,
            ))
            .id();
        let housing = block(
            commands,
            mount,
            Vec3::Z * 0.003,
            vec3(dim.x + 0.057, dim.y + 0.057, 0.038),
            &casing,
        );
        commands
            .entity(housing)
            .insert(Highlight::new(station, &casing, materials));
        block(
            commands,
            mount,
            Vec3::Z * 0.023,
            vec3(dim.x + 0.022, dim.y + 0.022, 0.006),
            &frame,
        );
        screen(
            commands,
            mount,
            kind,
            Transform::from_xyz(0., 0., 0.027),
            dim,
            meshes,
            materials,
            images,
        );
    }
}
