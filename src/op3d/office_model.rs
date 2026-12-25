//! One-shot import of the flat Blender export. Keep the four independent meshes
//! (shell, contents, casters, cushion) out of physics and the interaction queries.
use super::super::{
    clinic_architecture::{CART, CLAY, ENAMEL, LINEN, OAK, OCHRE, OLIVE, PUTTY, TAPE, TEAL, TRIM},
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
const SCALE: Vec3 = Vec3::new(-0.205, 0.2035, 0.205);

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
        "Monitor" | "Papierkarte" | "Ordner_Label" | "Drucker_hell" | "Weiß" => LINEN,
        "Tastatur" | "Drucker" | "Ablagenfächer_o" => ENAMEL,
        "Lampe" | "Stuhl_Polster" | "Ordner_l" => DRAPE,
        "Schreibtisch_Beine" | "Kontrollleuchte_aus" | "IPAD-Halterung" => TRIM,
        "Schubladen_Griffe" | "Kugelschreiber-Metall" | "Metallringe" => STEEL,
        "Licht" | "Kaffetasse" => TAPE,
        "Ordner_gl" | "Kontrollleuchte_an" | "Textmarker" | "Bleistift-Hülle" => OCHRE,
        "Stiftehalter" | "Roter_Knopf" | "Ordner_r" => CLAY,
        "Stoffunterlage" | "Ornder_gr" => TEAL,
        "Kaffekanne" | "zFüllstand" | "Kugelschreiber-Schwarz" | "Fineliner" => OLIVE,
        "Ablagenfächer_m" | "Kugelschreiber" => CART,
        _ => COTTON,
    }
}

// Correct the export's handedness and match the 0.80 m worktop. Layout on
// the right return is clustered within arm's reach of the tucked chair.
fn desk(node: (&str, u16)) -> Affine3A {
    let shift = match node {
        ("Cube", 51 | 52) | ("Plane", 9) => vec3(0.70, 0.004, -0.02),
        ("Cube", 16..=27) => vec3(0.90, -0.01, 0.),
        ("Cube", 38..=43 | 45..=50) | ("Plane", 1..=8) => Vec3::X * 0.255,
        ("Cylinder", 24) | ("NurbsPath", 1) => vec3(0.19, 0., -0.16),
        _ => Vec3::ZERO,
    };
    let mut scale = SCALE;
    let mut pos = vec3(6.70, -0.19 * SCALE.y, 4.34) + shift;
    // Keep the 1.75 m west aisle clear, compressing only the drawer return.
    if matches!(
        node,
        ("Cube", 15) | ("BézierCurve", _) | ("Cylinder", 15..=18)
    ) {
        scale.x *= 0.97;
        pos.x += SCALE.x.abs() * 0.03;
    }
    Affine3A::from_translation(pos - ORIGIN) * Affine3A::from_scale(scale)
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
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(source) = sources.get(ready.entity) else {
        return;
    };
    let [mut shell, mut contents, mut base, mut seat] = [(); 4].map(|_| Bake::default());
    let swivel = Affine3A::from_scale(SCALE) * Affine3A::from_translation(-SWIVEL);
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
        let mut tx = transform.compute_affine();
        if node.0 == "Text" {
            // The desk is mirrored. Reflect the lettering a second time
            // about each calendar card's local centre to keep DAY readable.
            let xs = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            let (lo, hi) = xs
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p[0]), hi.max(p[0]))
                });
            tx = tx
                * Affine3A::from_translation(Vec3::X * (lo + hi))
                * Affine3A::from_scale(vec3(-1., 1., 1.));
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
            // Give the artist's round stool a visible swivel by reusing the
            // upholstered visitor backrest, facing +X with its base in the cushion.
            ("Cube", 60) => {
                let back = Affine3A::from_scale_rotation_translation(
                    Vec3::splat(0.205),
                    Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
                        * Quat::from_rotation_x(1.48),
                    vec3(-0.177, 0.598, 0.014),
                );
                seat.add(mesh, back, paint);
            }
            // Detached visitor furniture and a coat stand outside the export's room.
            ("Cube", 58..=61) | ("NurbsPath", 5..=8) | ("Cylinder", 26 | 27) | ("Plane", 10..) => {}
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
        for name in [
            "Cube.001",
            "Cube.062",
            "Cylinder.160",
            "Schreibunterlage",
            "Bildschirm_aus",
            "Drucker_Fach",
        ] {
            assert!(json.contains(name), "Missing {name}");
        }
        let world_pos = |i, p| ORIGIN + desk(("Cube", i)).transform_point3(p);
        let edge = world_pos(3, vec3(10.211, 4.122, -1.027));
        assert!(edge.abs_diff_eq(vec3(4.607, 0.8, 4.129), 0.002));
        assert!(world_pos(15, vec3(10.68, 4.11, 8.02)).x > 4.57);
        assert!(world_pos(6, vec3(0.845, 5.380, 0.084)).abs_diff_eq(world::PC, 0.005));
        assert!(world_pos(51, vec3(6.435, 4.415, 9.42)).abs_diff_eq(vec3(6.08, 0.86, 6.25), 0.01));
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
