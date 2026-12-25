//! One-shot import. Bake static geometry, the two stool parts and precisely
//! one child mesh per persistent cargo root. No GLB traversal while carrying.
use super::super::{
    clinic_architecture::{
        Batch, CART, CLAY, ENAMEL, LINEN, OAK, OCHRE, OLIVE, PUTTY, TAPE, TEAL, TRIM,
    },
    desk_props::{self, DeskProp, ITEMS},
    style::{CHARCOAL, COTTON, DRAPE, MATTE, SLATE, STEEL},
    workstation::{CHAIR, ChairPart},
};
use super::{DOOR, HALF, ORIGIN, storage_door, world};
use bevy::{
    gltf::GltfMaterialName, light::NotShadowCaster, math::Affine3A, prelude::*,
    world_serialization::WorldInstanceReady,
};

const MODEL: &str = "embedded://models/BüroEXP.glb";
const SWIVEL: Vec3 = Vec3::new(5.2388, 0.21, 4.529);
const SCALE: Vec3 = Vec3::new(0.205, 0.2035, 0.205);

#[derive(Component)]
struct Source {
    clinic: Entity,
    office: Entity,
}

pub(super) fn load(commands: &mut Commands, assets: &AssetServer, clinic: Entity, office: Entity) {
    commands
        .spawn((
            Source { clinic, office },
            ChildOf(office),
            Visibility::Hidden,
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
        ))
        .observe(assemble);
}

// The artist supplied two solid perpendicular walls and a floor, without
// apertures. Fit copies of those slabs between the permanent Rust reveals.
// All bounds are local to Office_Root. The reception door opens west.
fn spans() -> [(&'static str, Vec3, Vec3); 9] {
    let view = world::OBSERVATION;
    let south = storage_door().x;
    [
        ("Cube", vec3(-0.16, -0.12, -0.16), vec3(4.36, -0.02, 6.16)),
        ("Cube.062", vec3(-0.16, 0., -0.16), vec3(4.36, 3., 0.)),
        (
            "Cube.062",
            vec3(-0.16, 0., 6.),
            vec3(south - HALF, 3., 6.16),
        ),
        ("Cube.062", vec3(south + HALF, 0., 6.), vec3(4.36, 3., 6.16)),
        (
            "Cube.001",
            vec3(-0.16, 0., 0.),
            vec3(0., 3., view.min.z - ORIGIN.z),
        ),
        (
            "Cube.001",
            vec3(-0.16, 0., view.max.z - ORIGIN.z),
            vec3(0., 3., DOOR.z - HALF),
        ),
        ("Cube.001", vec3(-0.16, 0., DOOR.z + HALF), vec3(0., 3., 6.)),
        ("Cube.001", vec3(4.2, 0., 0.), vec3(4.36, 3., 3.32)),
        ("Cube.001", vec3(4.2, 0., 5.38), vec3(4.36, 3., 6.)),
    ]
}

fn finish(surface: &str) -> Color {
    match surface {
        "Bildschirm_aus"
        | "Tasten"
        | "Ordner_Loch"
        | "Kaffe"
        | "Graphit-Mine"
        | "Schwarzer Schriftzug" => CHARCOAL,
        "Schreibtisch_Holz" | "Holz-Kalender" | "Bleistift-Holz" => OAK,
        "Schubladen" | "Drucker_Fach" | "Kaffemaschine" | "Monitor_Knöpfe" | "Ablagefächer_u" => {
            SLATE
        }
        "Monitor" | "Papierkarte" | "Ordner_Label" | "Weiß" => LINEN,
        "Tastatur" | "Ablagenfächer_o" => ENAMEL,
        "Lampe" => STEEL,
        "Stuhl_Polster" => Color::srgb_u8(43, 94, 153),
        "Drucker" => Color::srgb_u8(46, 88, 144),
        "Drucker_hell" => Color::srgb_u8(126, 176, 207),
        "Ordner_gl" => Color::srgb_u8(31, 52, 79),
        "Ordner_l" => Color::srgb_u8(37, 76, 114),
        "Ordner_r" => Color::srgb_u8(57, 106, 152),
        "Ornder_gr" => Color::srgb_u8(91, 145, 179),
        "Schreibtisch_Beine" | "Kontrollleuchte_aus" | "IPAD-Halterung" => TRIM,
        "Schubladen_Griffe" | "Kugelschreiber-Metall" | "Metallringe" => STEEL,
        "Licht" | "Kaffetasse" => TAPE,
        "Kontrollleuchte_an" | "Textmarker" | "Bleistift-Hülle" => OCHRE,
        "Stiftehalter" | "Roter_Knopf" => CLAY,
        "Stoffunterlage" => TEAL,
        "Kaffekanne" | "zFüllstand" => DRAPE,
        "Kugelschreiber-Schwarz" | "Fineliner" => OLIVE,
        "Ablagenfächer_m" | "Kugelschreiber" => CART,
        _ => COTTON,
    }
}

// The original export is right-handed. A quarter turn faces the clinician
// north and leaves the tablet on the east wing. Calendar text stays readable.
fn basis() -> Affine3A {
    Affine3A::from_scale_rotation_translation(
        SCALE,
        Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
        Vec3::ZERO,
    )
}

fn desk(node: (&str, u16)) -> Affine3A {
    let shift = match node {
        ("Cube", 51 | 52) | ("Plane", 9) => vec3(0., 0.005, -0.44),
        ("Cube", 16..=27) => vec3(0., -0.01, -0.30),
        // Leave the mouse beside the keyboard, clear of the pickup envelope.
        ("Cube", 11 | 12) => vec3(0.257, 0.008, 0.181),
        ("Cube", 58..=61) | ("NurbsPath", 5..=8) => Vec3::Y * 0.011,
        _ => Vec3::ZERO,
    };
    Affine3A::from_translation(vec3(5.20, -0.19 * SCALE.y, 3.54) + shift - ORIGIN) * basis()
}

// Each multi-part object is kept intact. Include labels, handles, keycaps and
// bulbs so picking up an object never leaves pieces behind on the worktop.
fn movable(node: (&str, u16)) -> Option<usize> {
    match node {
        ("Cube", 38..=40) | ("Plane", 1 | 2) => Some(0),
        ("Cube", 41..=43) | ("Plane", 3 | 4) => Some(1),
        ("Cube", 45..=47) | ("Plane", 5 | 6) => Some(2),
        ("Cube", 48..=50) | ("Plane", 7 | 8) => Some(3),
        ("Cube", 13 | 14) | ("Cylinder", 11..=14) | ("Sphere", 0 | 1) => Some(desk_props::LAMP),
        ("Cube", 10 | 44) | ("Cylinder", 4..=7) => Some(desk_props::KEYBOARD),
        ("Cylinder", 22 | 28) | ("NurbsPath", 0) | ("Sphere", 2) => Some(desk_props::CARAFE),
        ("Cylinder", 24) | ("NurbsPath", 1) => Some(desk_props::MUG),
        ("Mülleimer", 0) => Some(desk_props::BIN),
        _ => None,
    }
}

// One dog-eared stack with a turned cover and protruding tab. The original
// shift sheet and its printed rules stay on the blotter.
fn files(meshes: &mut Assets<Mesh>) -> Mesh3d {
    let mut m = Batch::default();
    m.pad(
        vec3(0., -0.023, 0.),
        vec3(0.297, 0.010, 0.394),
        0.012,
        DRAPE,
    );
    m.pad(
        vec3(0., -0.011, 0.),
        vec3(0.286, 0.014, 0.385),
        0.007,
        COTTON,
    );
    m.block(vec3(0.146, -0.005, 0.084), vec3(0.016, 0.004, 0.07), OCHRE);
    m.place(Vec3::ZERO, Quat::from_rotation_y(0.045), |m| {
        m.pad(Vec3::ZERO, vec3(0.28, 0.008, 0.38), 0.004, TEAL);
        m.pad(vec3(0., 0.013, 0.), vec3(0.273, 0.018, 0.368), 0.006, LINEN);
        m.block(
            vec3(-0.062, 0.024, -0.136),
            vec3(0.097, 0.004, 0.024),
            SLATE,
        );
        for i in 0..4 {
            m.block(
                vec3(-0.01, 0.024, -0.072 + 0.026 * i as f32),
                vec3(0.19, 0.004, 0.005),
                PUTTY,
            );
        }
        m.block(vec3(0.078, 0.024, 0.124), vec3(0.064, 0.004, 0.033), CLAY);
    });
    m.finish(meshes)
}

#[derive(Default)]
struct Bake {
    p: Vec<[f32; 3]>,
    n: Vec<[f32; 3]>,
    color: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Bake {
    fn fit(&mut self, mesh: &Mesh, lo: Vec3, hi: Vec3, color: Color) {
        let p = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        let (min, max) = p.iter().fold((Vec3::MAX, Vec3::MIN), |(min, max), &v| {
            (min.min(v.into()), max.max(v.into()))
        });
        let scale = (hi - lo) / (max - min);
        self.add(
            mesh,
            Affine3A::from_translation(lo - min * scale) * Affine3A::from_scale(scale),
            color,
        );
    }
    fn add(&mut self, mesh: &Mesh, tx: Affine3A, color: Color) {
        let start = self.p.len() as u32;
        let normal = tx.matrix3.inverse().transpose();
        let data = |attr| mesh.attribute(attr).unwrap().as_float3().unwrap();
        let c = color.to_linear().to_f32_array();
        for (&p, &n) in data(Mesh::ATTRIBUTE_POSITION)
            .iter()
            .zip(data(Mesh::ATTRIBUTE_NORMAL))
        {
            self.p.push(tx.transform_point3(p.into()).to_array());
            self.n
                .push((normal * Vec3::from(n)).normalize_or(Vec3::Y).to_array());
            self.color.push(c);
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
    fn recenter(&mut self) {
        let (lo, hi) = self.p.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), &v| {
            (lo.min(v.into()), hi.max(v.into()))
        });
        let pivot = (lo + hi) * 0.5;
        for v in &mut self.p {
            *v = (Vec3::from(*v) - pivot).to_array();
        }
    }
    fn mesh(self, meshes: &mut Assets<Mesh>) -> Mesh3d {
        Mesh3d(
            meshes.add(
                Mesh::new(
                    bevy::render::render_resource::PrimitiveTopology::TriangleList,
                    default(),
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.p)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.n)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.color)
                .with_inserted_indices(bevy::mesh::Indices::U32(self.indices)),
            ),
        )
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "One-time GLB bake on WorldInstanceReady"
)]
fn assemble(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    sources: Query<&Source>,
    children: Query<&Children>,
    nodes: Query<(&Name, &Transform)>,
    pieces: Query<(&ChildOf, &Mesh3d, Option<&GltfMaterialName>)>,
    props: Query<(Entity, &DeskProp)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(source) = sources.get(ready.entity) else {
        return;
    };
    let [mut shell, mut contents, mut base, mut seat] = [(); 4].map(|_| Bake::default());
    let mut parts = ITEMS.map(|_| Bake::default());
    let swivel = basis() * Affine3A::from_translation(-SWIVEL);
    for entity in children.iter_descendants(ready.entity) {
        let Ok((child, handle, material)) = pieces.get(entity) else {
            continue;
        };
        let Ok((name, transform)) = nodes.get(child.parent()) else {
            continue;
        };
        let Some(mesh) = meshes.get(&handle.0) else {
            continue;
        };
        let paint = finish(material.map_or("", |m| m.0.as_str()));
        let node = name
            .as_str()
            .rsplit_once('.')
            .map_or((name.as_str(), 0), |(n, i)| {
                (n, i.parse::<u16>().unwrap_or(0))
            });
        let tx = transform.compute_affine();
        if let Some(item) = movable(node) {
            parts[item].add(mesh, basis() * tx, paint);
            continue;
        }
        match node {
            ("Cube", 0 | 1 | 62) => {
                for (id, lo, hi) in spans() {
                    if name.as_str() == id {
                        shell.fit(mesh, lo, hi, if id == "Cube" { TRIM } else { PUTTY });
                    }
                }
            }
            ("Cube", 30..=34) | ("Cylinder", 154..=159) => base.add(mesh, swivel * tx, paint),
            ("Cylinder", 160) => seat.add(mesh, swivel * tx, paint),
            // The coat stand is exported outside the artist room.
            ("Cylinder", 26 | 27) | ("Plane", 10..) => {}
            _ => contents.add(mesh, desk(node) * tx, paint),
        }
    }
    commands.entity(ready.entity).despawn();
    let matte = MeshMaterial3d(materials.add(StandardMaterial {
        perceptual_roughness: MATTE,
        double_sided: true,
        cull_mode: None,
        ..default()
    }));
    for (entity, &DeskProp(i)) in &props {
        let visual = if i == desk_props::FILES {
            files(&mut meshes)
        } else {
            let mut item = std::mem::take(&mut parts[i]);
            if item.p.is_empty() {
                warn!("Missing office geometry for {}", ITEMS[i].label);
                continue;
            }
            item.recenter();
            item.mesh(&mut meshes)
        };
        commands.spawn((
            ChildOf(entity),
            Name::new(ITEMS[i].label),
            visual,
            matte.clone(),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }
    for (name, batch) in [("Office shell", shell), ("Büro workstation", contents)] {
        commands.spawn((
            ChildOf(source.office),
            Name::new(name),
            batch.mesh(&mut meshes),
            matte.clone(),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }
    for (part, batch) in [(ChairPart::Base, base), (ChairPart::Seat, seat)] {
        commands.spawn((
            ChildOf(source.clinic),
            part,
            batch.mesh(&mut meshes),
            matte.clone(),
            Transform::from_translation(CHAIR),
            NotShadowCaster,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_artist_scene_contract() {
        let data = include_bytes!("../../assets/models/BüroEXP.glb");
        assert_eq!(&data[0..4], b"glTF");
        let length = u32::from_le_bytes(data[12..16].try_into().unwrap()) as usize;
        let json = std::str::from_utf8(&data[20..20 + length]).unwrap();
        assert!(json.contains("Mülleimer") || json.contains(r"M\u00fclleimer"));
        for name in [
            "Cube.001",
            "Cube.062",
            "Cylinder.160",
            "Cube.058",
            "Cube.059",
            "Cube.060",
            "Cube.061",
            "NurbsPath.005",
            "NurbsPath.008",
            "Kaffekanne",
            "Schreibunterlage",
            "Bildschirm_aus",
            "Drucker_Fach",
        ] {
            assert!(json.contains(name), "Missing {name}");
        }
        let world_pos = |i, p| ORIGIN + desk(("Cube", i)).transform_point3(p);
        let edge = world_pos(3, vec3(10.211, 4.122, -1.027));
        assert!(edge.abs_diff_eq(vec3(5.41, 0.8, 5.633), 0.002));
        assert!(
            world_pos(15, vec3(10.68, 4.11, 8.02)).abs_diff_eq(vec3(3.556, 0.798, 5.729), 0.002)
        );
        assert!(basis().matrix3.determinant() > 0.);
        assert!(world_pos(6, vec3(0.845, 5.380, 0.084)).abs_diff_eq(world::PC, 0.005));
        assert!(world_pos(51, vec3(6.435, 4.415, 9.42)).abs_diff_eq(vec3(3.27, 0.865, 4.42), 0.01));
    }
    #[test]
    fn visitor_chairs_stay_in_place_and_small_assemblies_move_together() {
        for node in [
            ("Cube", 58),
            ("Cube", 59),
            ("Cube", 60),
            ("Cube", 61),
            ("NurbsPath", 5),
            ("NurbsPath", 8),
        ] {
            assert_eq!(movable(node), None);
        }
        let mut count = [0; ITEMS.len()];
        for kind in [
            "Cube",
            "Plane",
            "Cylinder",
            "Sphere",
            "NurbsPath",
            "Mülleimer",
        ] {
            for number in 0..=160 {
                if kind == "Mülleimer" && number != 0 {
                    continue;
                }
                if let Some(i) = movable((kind, number)) {
                    count[i] += 1;
                }
            }
        }
        assert_eq!(count, [5, 5, 5, 5, 8, 6, 4, 2, 1, 0]);
        assert_eq!(movable(("Sphere", 1)), Some(desk_props::LAMP));
        assert_eq!(movable(("NurbsPath", 1)), Some(desk_props::MUG));
        assert_eq!(movable(("NurbsPath", 0)), Some(desk_props::CARAFE));
    }
    #[test]
    fn slab_bounds_fit_both_doors_and_windows() {
        let door = storage_door().x;
        let view = world::OBSERVATION;
        for (_, lo, hi) in spans() {
            assert!(lo.cmplt(hi).all());
            assert!(lo.cmpge(vec3(-0.16, -0.12, -0.16)).all());
            assert!(hi.cmple(vec3(4.36, 3., 6.16)).all());
            if hi.y <= 0. {
                continue;
            }
            if lo.z >= 6. {
                assert!(hi.x <= door - HALF || lo.x >= door + HALF);
            }
            if hi.x <= 0. {
                assert!(hi.z <= DOOR.z - HALF || lo.z >= DOOR.z + HALF);
                assert!(hi.z <= view.min.z - ORIGIN.z || lo.z >= view.max.z - ORIGIN.z);
            }
            if lo.x >= 4.2 {
                assert!(hi.z <= 3.32 || lo.z >= 5.38);
            }
        }
    }
}
