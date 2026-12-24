use std::f32::consts::FRAC_PI_2;

use bevy::{
    camera::primitives::Aabb,
    gltf::GltfMaterialName,
    prelude::*,
    transform::helper::TransformHelper,
    world_serialization::WorldInstanceReady,
};

use super::{CHARCOAL, Room3d, TEAL, camera::{Rig, Station, XRAY}, physics::FLOOR_PROPS};

use super::displays::{Display, screen};

const PAD: Color = Color::srgb_u8(62, 70, 77);

const OP_TABLE_OFFSET: Vec3 = Vec3::ZERO;
const OP_TABLE_SCALE: f32 = 0.30;
const OP_TABLE_ROT_Y: f32 = -FRAC_PI_2;

const CEILING_Y: f32 = 2.48;
const MODEL_UNIT: f32 = 0.30;
const MONITOR_FACE_OFFSET: Vec3 = Vec3::new(0., 0., -0.006);
pub(super) const CART_YAW: f32 = -2.29;

#[derive(Resource)]
pub(super) struct TablePlacement {
    offset: Vec3,
    scale: f32,
    yaw: f32,
    pub stations: std::sync::OnceLock<[(Station, Aabb3d); 4]>,
}

impl Default for TablePlacement {
    fn default() -> Self {
        Self { offset: OP_TABLE_OFFSET, scale: OP_TABLE_SCALE, yaw: OP_TABLE_ROT_Y, stations: default() }
    }
}

impl TablePlacement {
    fn transform(&self) -> Transform {
        Transform::from_translation(self.offset)
            .with_rotation(Quat::from_rotation_y(self.yaw))
            .with_scale(Vec3::splat(self.scale))
    }

    // Camera and hit volume follow live edits about the grounded pedestal.
    pub fn point(&self, p: Vec3) -> Vec3 {
        self.offset + Quat::from_rotation_y(self.yaw + FRAC_PI_2) * p * (self.scale / MODEL_UNIT)
    }

    pub fn pad_bounds(&self) -> Aabb3d {
        let axes = Mat3::from_rotation_y(self.yaw + FRAC_PI_2).abs();
        let half = axes * Vec3::new(1.126, 0.15, 0.375) * (self.scale / MODEL_UNIT);
        Aabb3d::new(self.point(Vec3::Y * 1.045), half)
    }

    pub fn surface(&self) -> super::physics::Surface {
        super::physics::Surface {
            top: self.point(Vec3::new(0., 0.987, 0.007)),
            half: Vec2::new(1.1255, 0.30) * (self.scale / MODEL_UNIT),
            yaw: self.yaw + FRAC_PI_2,
        }
    }
}

#[derive(Component)]
pub(super) struct Table;

#[cfg(debug_assertions)]
pub(super) fn adjust_table(
    keys: Res<ButtonInput<KeyCode>>, rig: Res<Rig>,
    mut table: ResMut<TablePlacement>,
    mut root: Query<&mut Transform, With<Table>>,
) {
    use KeyCode::*;
    if rig.room != Room3d::Op || !keys.pressed(KeyO) {
        return;
    }
    let step = |plus, minus| (keys.just_pressed(plus) as i32 - keys.just_pressed(minus) as i32) as f32;
    let delta = Vec3::new(step(ArrowRight, ArrowLeft), step(PageUp, PageDown), step(ArrowDown, ArrowUp));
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
    println!("const OP_TABLE_OFFSET: Vec3 = Vec3::new({x:.3}, {y:.3}, {z:.3});\n\
              const OP_TABLE_SCALE: f32 = {:.3};\nconst OP_TABLE_ROT_Y: f32 = {:.6};",
        table.scale, table.yaw);
}

#[derive(Component)]
pub(super) struct PropModel(pub usize, pub Room3d);

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer, op: &super::rooms::Room) {
    commands.spawn((
        ChildOf(op.root),
        WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset("embedded://models/OPSaal.glb"))),
    )).observe(assemble);
}

// Scene 0 is a flat Blender room. Keep the authored node transforms intact below
// a pivot per prop. The exported room floor is not the bottom of the table.
struct Parts {
    nodes: Vec<Entity>,
    min: Vec3,
    max: Vec3,
}

impl Parts {
    fn new() -> Self {
        Self { nodes: Vec::new(), min: Vec3::splat(f32::INFINITY), max: Vec3::splat(f32::NEG_INFINITY) }
    }

    fn add(&mut self, node: Entity, center: Vec3, half: Vec3) {
        self.nodes.push(node);
        self.min = self.min.min(center - half);
        self.max = self.max.max(center + half);
    }

    fn base(&self) -> Vec3 {
        let center = (self.min + self.max) * 0.5;
        Vec3::new(center.x, self.min.y, center.z)
    }

    fn mount(&self, commands: &mut Commands, parent: Entity, pose: Transform, pivot: Vec3) -> Entity {
        let root = commands.spawn((ChildOf(parent), pose, Visibility::Inherited)).id();
        commands.spawn((ChildOf(root), Transform::from_translation(-pivot), Visibility::Inherited))
            .add_children(&self.nodes);
        root
    }
}

#[expect(clippy::too_many_arguments, reason = "Keep asset stores and room placement explicit during scene setup")]
fn assemble(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    children: Query<&Children>,
    names: Query<&Name>,
    transforms: TransformHelper,
    #[cfg(debug_assertions)] geometry: Query<&Mesh3d>,
    pieces: Query<(&ChildOf, &Aabb, &MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
    placement: Res<TablePlacement>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let room = ready.entity;
    #[cfg(debug_assertions)]
    {
        let mut count = 0;
        let mut triangles = 0;
        let mut textures = std::collections::BTreeSet::new();
        for node in children.iter_descendants(room) {
            let Ok(handle) = geometry.get(node) else { continue };
            if let Some(mesh) = meshes.get(&handle.0) {
                count += 1;
                triangles += mesh.indices().map_or_else(|| mesh.count_vertices(), |i| i.len()) / 3;
            }
            if let Ok((_, _, handle, _)) = pieces.get(node)
                && let Some(mat) = materials.get(&handle.0)
            {
                for tex in [&mat.base_color_texture, &mat.normal_map_texture,
                    &mat.metallic_roughness_texture, &mat.occlusion_texture, &mat.emissive_texture]
                    .into_iter().flatten()
                {
                    if let Some(img) = images.get(tex) { textures.insert(img.size().to_array()); }
                }
            }
        }
        println!("assets/models/OPSaal.glb: {count} meshes, {triangles} triangles, textures {textures:?}");
    }
    let mut table = Parts::new();
    let mut table_tops = Vec::new();
    let mut stool = Parts::new();
    let mut cart = Parts::new();
    let mut monitors = Vec::new();
    let mut lamps = [Parts::new(), Parts::new()];

    for mesh in children.iter_descendants(room) {
        let Ok((parent, bounds, material, name)) = pieces.get(mesh) else { continue };
        let node = parent.parent();
        let node_name = names.get(node).unwrap().as_str();
        let surface = name.map_or("", |n| n.0.as_str());
        // WorldInstanceReady precedes transform propagation. Transform the local
        // boxes with the full affine basis, including nonuniform Blender scales.
        let affine = transforms.compute_global_transform(mesh).unwrap().affine();
        let center: Vec3 = affine.transform_point3a(bounds.center).into();
        let half: Vec3 = (affine.matrix3.abs() * bounds.half_extents).into();

        // Replace the bare shell and old wall sign. Drop the stray back casters,
        // duplicate boom and subpixel LEDs (one diffuser per head replaces them).
        if center.x < 0. || matches!(node_name, "Boden" | "Cube.008") || surface == "Leuchte" {
            commands.entity(node).despawn();
            continue;
        }
        let is_table = matches!(node_name,
            "Cube" | "Cube.001" | "Cube.002" | "Cube.003" | "Cube.004" | "Cube.005" | "Cube.006"
            | "Cylinder" | "Cylinder.001" | "BézierCurve" | "BézierCurve.001"
        );
        let group = if is_table {
            table_tops.push((mesh,center.y+half.y));
            &mut table
        } else if center.y > 6. {
            commands.entity(mesh).insert(bevy::light::NotShadowCaster);
            &mut lamps[usize::from(center.z < 0.)]
        } else if center.z < -4.5 {
            // Only hide the two raised bezel indicators on the authored cart.
            if surface=="Rot" && matches!(node_name,"Cylinder.150"|"Cylinder.151") {
                commands.entity(mesh).insert(Visibility::Hidden);
            }
            if surface == "Monitorfläche" {
                monitors.push((center, half));
                commands.entity(mesh).insert(Highlight::new(Station::Monitor, &material.0, &mut materials));
            }
            &mut cart
        } else if center.z > 0. {
            // The fitted cabinet replaces the old floor-length cloth and its frame.
            commands.entity(node).despawn();
            continue;
        } else {
            &mut stool
        };
        // Small fasteners and spokes sit inside the larger prop shadow.
        if half.max_element()*MODEL_UNIT < 0.062 {
            commands.entity(mesh).insert(bevy::light::NotShadowCaster);
        }
        group.add(node, center, half);

        if let Some(mut source) = materials.get_mut(&material.0) {
            match surface {
                "OP-Tisch_Polster" => {
                    source.base_color = PAD;
                    source.perceptual_roughness = 0.68;
                    source.metallic = 0.;
                }
                "BlauesOPTuch" => {
                    source.base_color = TEAL;
                    source.perceptual_roughness = 0.92;
                }
                "Klinisch_Weiss" | "Klinisch_HellBlau" => {
                    source.base_color = if surface=="Klinisch_Weiss" { Color::srgb_u8(156,161,163) }
                        else { Color::srgb_u8(124,130,132) };
                    source.perceptual_roughness = 0.78;
                }
                "OP-Metall" => {
                    source.metallic = 0.38;
                    source.perceptual_roughness = 0.42;
                }
                _ => {}
            }
        }
        let station = match surface {
            "OP-Tisch_Polster" if is_table => Station::Patient,
            _ => continue,
        };
        commands.entity(mesh).insert(Highlight::new(station, &material.0, &mut materials));
    }

    let pose = placement.transform();
    let pivot = table.base();
    // The exported upper guards cross the wrist sightline. Retract only
    // geometry above the pad in Patient view, leaving the table and picks intact.
    for (mesh, top) in table_tops {
        if (top-pivot.y)*MODEL_UNIT > 1.01 { commands.entity(mesh).insert(UpperGuard); }
    }
    let root = table.mount(&mut commands, room, pose, pivot);
    commands.entity(root).insert(Table);
    #[cfg(debug_assertions)]
    {
        let half = Mat3::from_quat(pose.rotation).abs() * ((table.max - table.min) * pose.scale * 0.5);
        let center = pose.translation + Vec3::Y * half.y;
        println!("OPSaal table AABB (min, max, size) = ({:.4}, {:.4}, {:.4})",
            center - half, center + half, half * 2.);
    }

    let prop = |at, yaw| Transform::from_translation(at)
        .with_rotation(Quat::from_rotation_y(yaw)).with_scale(Vec3::splat(MODEL_UNIT));
    let base = stool.mount(&mut commands, room, prop(FLOOR_PROPS[0].spawn, -FRAC_PI_2), stool.base());
    commands.entity(base).insert(PropModel(0, Room3d::Op));
    let cart_root = cart.mount(&mut commands, room, prop(Vec3::new(1.63, 0., -0.07), CART_YAW), cart.base());
    // Tight matte contact footprints share the prop transform, including a rolling stool.
    let footprint = meshes.add(Cylinder::new(0.5,1.).mesh().resolution(12));
    let contact = materials.add(StandardMaterial { base_color: Color::srgb_u8(63,68,68),
        perceptual_roughness: 0.95, ..default() });
    for (owner,w,d) in [(root,0.92,1.14),(base,0.74,0.68),(cart_root,0.92,0.78)] {
        commands.spawn((ChildOf(owner), Mesh3d(footprint.clone()), MeshMaterial3d(contact.clone()),
            Transform::from_xyz(0.,0.002/MODEL_UNIT,0.).with_scale(vec3(w,0.003,d)/MODEL_UNIT),
            bevy::light::NotShadowCaster));
    }
    for (center, half) in monitors {
        let display = if center.x > cart.base().x { Display::Signal } else { Display::Status };
        let face = Transform::from_translation(center - cart.base() + MONITOR_FACE_OFFSET)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI));
        screen(&mut commands, cart_root, display, face, vec2(half.x, half.y) * 2.,
            &mut meshes, &mut materials, &mut images);
    }

    for (lamp, side, head_z) in [(&lamps[0], -1., 0.56), (&lamps[1], 1., -2.22)] {
        let mount = Vec3::new(side * 0.62, CEILING_Y, 0.68);
        let pivot = Vec3::new(4.40, lamp.max.y, head_z);
        let ceiling = commands.spawn((ChildOf(room), Transform::from_translation(mount), Visibility::Inherited)).id();
        lamp.mount(&mut commands, ceiling, prop(Vec3::ZERO, -FRAC_PI_2), pivot);
        let y = (6.575 - lamp.max.y) * MODEL_UNIT;
        commands.spawn((
            ChildOf(ceiling), bevy::light::NotShadowCaster,
            Mesh3d(meshes.add(Cylinder::new(0.128, 0.012))),
            MeshMaterial3d(materials.add(StandardMaterial {
                emissive: LinearRgba::rgb(0.72, 0.79, 0.82),
                ..default()
            })),
            Transform::from_xyz(0., y, 0.),
        ));
    }
    shell(&mut commands, room, &mut meshes, &mut materials, &mut images);
}

#[derive(Component)]
pub(super) struct UpperGuard;

pub(super) fn guard_view(rig: Res<Rig>, mut previous: Local<bool>,
    mut guards: Query<&mut Visibility, With<UpperGuard>>, added: Query<(),Added<UpperGuard>>) {
    let hidden = rig.room==Room3d::Op && rig.station==Station::Patient;
    if *previous == hidden && added.is_empty() { return; }
    *previous = hidden;
    for mut visibility in &mut guards {
        visibility.set_if_neq(if hidden { Visibility::Hidden } else { Visibility::Inherited });
    }
}

#[derive(Component)]
pub(super) struct Highlight {
    station: Station,
    base: Handle<StandardMaterial>,
    lit: Handle<StandardMaterial>,
}

impl Highlight {
    pub(super) fn new(station: Station, base: &Handle<StandardMaterial>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut lit = materials.get(base).unwrap().clone();
        lit.emissive = LinearRgba::rgb(0.012, 0.052, 0.041);
        Self { station, base: base.clone(), lit: materials.add(lit) }
    }
}

pub(super) fn highlight(
    rig: Res<Rig>,
    mut previous: Local<Option<Station>>,
    mut surfaces: Query<(&Highlight, &mut MeshMaterial3d<StandardMaterial>)>,
    added: Query<(), Added<Highlight>>,
) {
    let old = *previous;
    if old == rig.hover && (old.is_none() || added.is_empty()) { return; }
    *previous = rig.hover;
    for (item, mut material) in &mut surfaces {
        if old != Some(item.station) && rig.hover != Some(item.station) { continue; }
        let target = if rig.hover == Some(item.station) { &item.lit } else { &item.base };
        if material.0 != *target {
            material.0 = target.clone();
        }
    }
}

fn shell(
    commands: &mut Commands,
    room: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let matte = |base_color| StandardMaterial { base_color, perceptual_roughness: 0.94, ..default() };
    let concrete = materials.add(matte(Color::srgb_u8(130, 126, 120)));
    let wall = materials.add(matte(Color::srgb_u8(165, 151, 138)));
    let trim = materials.add(matte(Color::srgb_u8(63, 66, 65)));
    let frame = materials.add(matte(CHARCOAL));
    let casing = materials.add(matte(Color::srgb_u8(86, 92, 94)));
    let cube = meshes.add(Cuboid::default());
    let block = |c: &mut Commands, parent, pos, size, material: &Handle<StandardMaterial>| {
        c.spawn((
            ChildOf(parent),
            Mesh3d(cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(pos).with_scale(size),
        )).id()
    };

    block(commands, room, Vec3::new(0., -0.05, 2.), Vec3::new(6.6, 0.1, 7.6), &concrete);
    block(commands, room, Vec3::new(0., CEILING_Y + 0.05, 2.), Vec3::new(6.6, 0.1, 7.6), &wall);
    block(commands, room, Vec3::new(0., 1.5, -1.8), Vec3::new(6.6, 3., 0.1), &wall);
    block(commands, room, Vec3::new(0., 0.055, -1.73), Vec3::new(6.6, 0.11, 0.04), &trim);
    for side in [-1., 1.] {
        block(commands, room, Vec3::new(side * 3.25, 1.5, 2.), Vec3::new(0.1, 3., 7.6), &wall);
        block(commands, room, Vec3::new(side * 3.18, 0.055, 2.), Vec3::new(0.04, 0.11, 7.6), &trim);
    }

    let box_root = commands.spawn((ChildOf(room), Transform::from_translation(XRAY), Visibility::Inherited)).id();
    block(commands, box_root, Vec3::new(0., 0., -0.07), Vec3::new(1.05, 0.79, 0.12), &frame);
    let bezel = block(commands, box_root, Vec3::ZERO, Vec3::new(1.08, 0.82, 0.03), &casing);
    commands.entity(bezel).insert(Highlight::new(Station::Diagnostics, &casing, materials));
    screen(commands, box_root, Display::Xray, Transform::from_xyz(0., 0., 0.016),
        vec2(1.024, 0.768), meshes, materials, images);
}
