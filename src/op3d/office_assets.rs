//! Drop-in visual layer of the walkable office. +Y up, +Z south; all mesh
//! coordinates are local to the finished northwest floor corner.
use super::{
    clinic_architecture::{
        Batch, CART, ENAMEL, End::*, LINEN, OAK, OCHRE, OLIVE, PUTTY, TAPE, TEAL, TILE, TRIM,
        WINDOW_TRIM,
    },
    clinic_world as world,
    hospital_doors::{HALF, PORTALS, STORAGE},
    style::{CHARCOAL, COTTON, DRAPE, MATTE, SLATE, STEEL},
};
use bevy::{asset::io::file::FileAssetReader, prelude::*};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub(super) const ORIGIN: Vec3 = Vec3::new(2.81, 0., 3.16);
const MODEL: &str = "models/office.glb";

#[derive(Component)]
pub(super) struct OfficePcAnchor;

#[derive(Component)]
struct OfficePlaceholderShell;

pub(super) fn build(
    commands: &mut Commands,
    parent: Entity,
    assets: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let root = commands
        .spawn((
            Name::new("Office_Root"),
            ChildOf(parent),
            Transform::from_translation(ORIGIN),
            Visibility::Inherited,
        ))
        .id();
    sockets(commands, root);

    // SCALABILITY (Blender .glb Drop-In)
    // Export scene 0 in metres at Office_Root, including desk, PC and chair.
    // Sockets, door leaf, glazing and Rapier bounds remain owned by the clinic.
    // Use Bevy's runtime root for both cargo run and a packaged executable.
    if FileAssetReader::get_base_path()
        .join("assets")
        .join(MODEL)
        .is_file()
    {
        commands.spawn((
            ChildOf(root),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
            Transform::IDENTITY,
        ));
        return;
    }
    let mut batch = Batch::default();
    shell(&mut batch);
    furniture(&mut batch);
    commands.spawn((
        ChildOf(root),
        OfficePlaceholderShell,
        batch.finish(meshes),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: MATTE,
            metallic: 0.,
            ..default()
        })),
        Transform::IDENTITY,
    ));
}

const DESK: Vec3 = Vec3::new(3.55, 0., 1.94);
const CHAIR: Vec3 = Vec3::new(2.41, 0., 1.94);
const DOOR: Vec3 = Vec3::new(-0.08, 0., 4.49);

fn storage_door() -> Vec3 {
    PORTALS[STORAGE].center - ORIGIN
}

fn sockets(commands: &mut Commands, root: Entity) {
    for (name, p) in [
        ("Office_Desk", DESK),
        ("Office_Door_Anchor", DOOR),
        ("Office_SecretDoor_Opening", storage_door()),
        (
            "Office_Window_Opening",
            world::OBSERVATION.center() - ORIGIN,
        ),
    ] {
        commands.spawn((
            ChildOf(root),
            Name::new(name),
            Transform::from_translation(p),
        ));
    }
    commands.spawn((
        ChildOf(root),
        Name::new("Office_PC_Anchor"),
        OfficePcAnchor,
        Transform::from_translation(world::PC - ORIGIN),
    ));
}

fn furniture(m: &mut Batch) {
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    m.place(DESK, west, |m| {
        desk(m);
        paperwork(m);
    });
    m.place(world::PC - ORIGIN, west, computer);
    m.place(CHAIR, west, chair);
}

// The floor and flat roof continue the reception slab right up to the facade.
fn shell(m: &mut Batch) {
    m.block(vec3(2.1, -0.070, 3.), vec3(4.52, 0.100, 6.32), TRIM);
    m.tiles(0., 4.2, 0., 6., 7, 10, TILE);
    m.block(vec3(2.1, 3.06, 3.), vec3(4.52, 0.12, 6.32), PUTTY);
    m.place(Vec3::Z * -0.08, Quat::IDENTITY, |m| {
        m.wall(-0.16, 4.36);
        m.rail(0., 4.2, 0.08, 3., ENAMEL, [Through, Through]);
    });
    partition(m);
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    m.place(Vec3::X * 4.28, west, |m| {
        m.wall(0., 3.32);
        m.window(3.32, 5.38);
        m.wall(5.38, 6.);
        m.rail(0., 6., 0.08, 3., ENAMEL, [Return, Return]);
    });
    m.place(Vec3::X * DOOR.x, west, |m| {
        let w = world::OBSERVATION;
        let lo = w.min.z - ORIGIN.z;
        let hi = w.max.z - ORIGIN.z;
        m.wall(0., lo);
        m.wall(hi, DOOR.z - 0.96);
        m.wall(DOOR.z + 0.96, 6.);
        m.portal(DOOR.z, "OFFICE", "RECEPTION", TEAL);
        m.glazed_opening(lo, hi, w.min.y, w.max.y, COTTON);
        // Return the lower chair rail into the observation sill.
        for (face, paint) in [(-0.08, ENAMEL), (0.08, OLIVE)] {
            let (left, right) = (lo - WINDOW_TRIM, hi + WINDOW_TRIM);
            m.rail(0., left, face, 3., paint, [Return, Through]);
            m.rail(right, DOOR.z - 0.96, face, 3., paint, [Through, Jamb]);
            m.rail(DOOR.z + 0.96, 6., face, 3., paint, [Jamb, Return]);
            m.facing(left, right, 0., 0.13, face, 0.036, TRIM);
            m.facing(left, right, 0.13, w.min.y - 0.068, face, 0.020, paint);
            m.facing(left, right, 2.896, 3., face, 0.040, TRIM);
        }
    });
    exterior(m);
    fittings(m);
}

// The office owns this entire shared wall, including the door reveal.
fn partition(m: &mut Batch) {
    let center = storage_door();
    let (left, right) = (center.x - HALF, center.x + HALF);
    m.place(Vec3::Z * center.z, Quat::IDENTITY, |m| {
        m.wall(-0.16, left);
        m.wall(right, 4.36);
        m.portal(center.x, "OFFICE", PORTALS[STORAGE].name, OCHRE);
        for (face, color) in [(-0.08, ENAMEL), (0.08, OLIVE)] {
            m.rail(0., left, face, 3., color, [Through, Jamb]);
            m.rail(right, 4.2, face, 3., color, [Jamb, Through]);
        }
    });
}

fn fittings(m: &mut Batch) {
    // The notice board and its shallow tray sit flush against the north wall.
    m.block(vec3(2.32, 1.793, 0.028), vec3(1.72, 0.946, 0.056), SLATE);
    m.block(vec3(2.32, 1.793, 0.063), vec3(1.644, 0.866, 0.014), OAK);
    m.block(vec3(2.32, 1.327, 0.076), vec3(1.51, 0.034, 0.104), CART);
    for (x, y, a) in [
        (1.828, 1.936, -0.118),
        (2.253, 1.766, 0.087),
        (2.887, 1.645, -0.04),
    ] {
        m.notice(vec3(x, y, 0.07), a);
    }
    m.block(vec3(2.762, 2.028, 0.079), vec3(0.54, 0.176, 0.018), TEAL);
    m.stencil(vec3(2.762, 2.028, 0.104), 0.02, "CLINIC", LINEN);
    // Return grille above the picture rail on the opposite wall.
    m.place(vec3(3.676, 2.38, 6.), Quat::from_rotation_y(PI), |m| {
        m.block(Vec3::Z * 0.025, vec3(0.82, 0.429, 0.05), SLATE);
        for i in -2..=2 {
            m.place(
                vec3(0., i as f32 * 0.073, 0.072),
                Quat::from_rotation_x(-0.41),
                |m| {
                    m.block(Vec3::ZERO, vec3(0.738, 0.035, 0.068), CART);
                },
            );
        }
    });
    for z in [0.46, 5.57] {
        for (dz, r, color) in [(-0.078, 0.048, STEEL), (0.078, 0.031, OCHRE)] {
            m.pipe(vec3(0., 2.822, z + dz), vec3(4.2, 2.822, z + dz), r, color);
        }
        for x in [0.88, 3.29] {
            m.block(vec3(x, 2.885, z), vec3(0.068, 0.23, 0.037), SLATE);
            m.block(vec3(x, 2.761, z), vec3(0.071, 0.029, 0.326), SLATE);
        }
    }
}

fn exterior(m: &mut Batch) {
    // Match the clinic cornice and plinth, returning at the north service wall.
    for (p, angle, width) in [
        (vec3(4.36, 0., 3.), FRAC_PI_2, 6.32),
        (vec3(2.18, 0., -0.16), PI, 4.36),
    ] {
        m.place(p, Quat::from_rotation_y(angle), |m| {
            for (y, rise, depth, c) in [
                (3.055, 0.14, 0.065, TRIM),
                (2.973, 0.024, 0.023, TAPE),
                (0.45, 0.66, 0.020, OLIVE),
                (0.06, 0.12, 0.036, TRIM),
                (0.80, 0.04, 0.039, TRIM),
            ] {
                // The OP cornice owns the concave north-west corner.
                let inset = if angle == PI { depth } else { 0. };
                m.block(
                    vec3(-inset * 0.5, y, depth * 0.5),
                    vec3(width - inset, rise, depth),
                    c,
                );
            }
        });
    }
}

// Furniture is drawn facing local +Z, then turned west towards reception.
fn desk(m: &mut Batch) {
    // Chamfered laminate top, dark exposed edge and recessed modesty panel.
    m.pad(vec3(0., 0.776, 0.), vec3(2., 0.048, 1.18), 0.047, OAK);
    m.pad(vec3(0., 0.731, 0.), vec3(1.97, 0.042, 1.15), 0.042, SLATE);
    m.block(vec3(0., 0.458, -0.416), vec3(1.08, 0.504, 0.052), TRIM);
    for side in [-1., 1.] {
        let x = side * 0.722;
        m.pad(vec3(x, 0.043, 0.), vec3(0.39, 0.086, 0.835), 0.023, TRIM);
        m.block(vec3(x, 0.398, 0.), vec3(0.446, 0.624, 0.95), SLATE);
        for y in [0.196, 0.398, 0.60] {
            m.block(vec3(x, y, 0.491), vec3(0.415, 0.186, 0.032), ENAMEL);
            m.block(vec3(x, y + 0.032, 0.517), vec3(0.164, 0.035, 0.02), TRIM);
            m.block(vec3(x, y + 0.041, 0.529), vec3(0.145, 0.017, 0.02), STEEL);
        }
    }
}

fn computer(m: &mut Batch) {
    // At the socket, with the front of the CRT exactly on its Z plane.
    m.pad(
        vec3(0., -0.334, -0.173),
        vec3(0.45, 0.052, 0.35),
        0.058,
        TRIM,
    );
    m.pipe(
        vec3(0., -0.308, -0.17),
        vec3(0., -0.238, -0.17),
        0.133,
        CART,
    );
    m.pad(vec3(0., 0., -0.285), vec3(0.48, 0.38, 0.336), 0.077, COTTON);
    m.place(
        vec3(0., -0.009, -0.105),
        Quat::from_rotation_x(FRAC_PI_2),
        |m| {
            m.pad(Vec3::ZERO, vec3(0.62, 0.152, 0.484), 0.034, LINEN);
            m.pad(
                Vec3::Y * 0.084 + Vec3::NEG_Z * 0.009,
                vec3(0.541, 0.016, 0.38),
                0.03,
                TRIM,
            );
            m.pad(
                Vec3::Y * 0.0985 + Vec3::NEG_Z * 0.009,
                vec3(0.502, 0.013, 0.343),
                0.024,
                Color::srgb_u8(26, 55, 55),
            );
        },
    );
    m.cross(Vec3::Z * 0.005, 0.127, ENAMEL);
    m.block(
        vec3(0.225, -0.222, -0.022),
        vec3(0.053, 0.026, 0.014),
        SLATE,
    );
    m.block(
        vec3(0.167, -0.222, -0.026),
        vec3(0.019, 0.013, 0.006),
        OCHRE,
    );
    for i in 0..5 {
        m.block(
            vec3(-0.233 + i as f32 * 0.029, -0.22, -0.027),
            vec3(0.016, 0.018, 0.004),
            CART,
        );
    }

    // Keyboard rows, spacebar and wired mouse.
    m.pad(
        vec3(0., -0.345, 0.291),
        vec3(0.53, 0.03, 0.187),
        0.015,
        COTTON,
    );
    for n in 0..3 {
        let z = 0.228 + 0.04 * n as f32;
        m.block(vec3(-0.046, -0.324, z), vec3(0.391, 0.012, 0.028), LINEN);
        m.block(vec3(0.2, -0.324, z), vec3(0.082, 0.012, 0.028), CART);
    }
    m.block(vec3(-0.06, -0.324, 0.35), vec3(0.221, 0.012, 0.026), LINEN);
    m.pad(
        vec3(0.415, -0.356, 0.27),
        vec3(0.244, 0.008, 0.307),
        0.019,
        SLATE,
    );
    m.pad(
        vec3(0.404, -0.334, 0.281),
        vec3(0.082, 0.036, 0.13),
        0.025,
        LINEN,
    );
    m.block(vec3(0.404, -0.316, 0.247), vec3(0.01, 0.009, 0.034), TRIM);

    // Vented putty-coloured computer with a disk drive and dark power button.
    m.pad(
        vec3(-0.631, -0.341, -0.239),
        vec3(0.254, 0.038, 0.435),
        0.02,
        TRIM,
    );
    m.pad(
        vec3(-0.631, -0.09, -0.239),
        vec3(0.247, 0.464, 0.426),
        0.018,
        COTTON,
    );
    m.block(
        vec3(-0.631, 0.069, -0.018),
        vec3(0.197, 0.063, 0.016),
        LINEN,
    );
    m.block(vec3(-0.631, 0.074, -0.007), vec3(0.163, 0.013, 0.006), TRIM);
    m.pipe(
        vec3(-0.559, -0.016, -0.026),
        vec3(-0.559, -0.016, -0.015),
        0.023,
        TEAL,
    );
    for n in 0..4 {
        m.block(
            vec3(-0.631, -0.26 + 0.028 * n as f32, -0.024),
            vec3(0.17, 0.014, 0.004),
            CART,
        );
    }
    let keyboard = [
        vec3(-0.18, -0.344, 0.199),
        vec3(-0.207, -0.353, 0.122),
        vec3(-0.39, -0.353, 0.026),
        vec3(-0.51, -0.35, -0.119),
    ];
    let mouse = [
        vec3(0.404, -0.339, 0.217),
        vec3(0.398, -0.352, 0.079),
        vec3(0.287, -0.353, -0.066),
        vec3(0.216, -0.35, -0.112),
    ];
    let video = [
        vec3(-0.63, -0.082, -0.45),
        vec3(-0.601, -0.187, -0.519),
        vec3(-0.315, -0.236, -0.53),
        vec3(-0.095, -0.121, -0.45),
    ];
    for cable in [keyboard, mouse, video] {
        for run in cable.windows(2) {
            m.pipe(run[0], run[1], 0.007, CHARCOAL);
        }
    }
}

fn paperwork(m: &mut Batch) {
    m.clipboard(vec3(-0.663, 0.8, 0.311), 0.121);
    for i in 0..3 {
        let n = i as f32;
        m.place(
            vec3(0.676, 0.8 + n * 0.049, -0.277),
            Quat::from_rotation_y(0.07 * (n - 1.)),
            |m| {
                let cover = [DRAPE, TAPE, TEAL][i];
                m.block(Vec3::Y * 0.0245, vec3(0.406, 0.049, 0.32), cover);
                m.block(vec3(0.005, 0.025, 0.161), vec3(0.371, 0.032, 0.002), LINEN);
            },
        );
    }
}

fn chair(m: &mut Batch) {
    for n in 0..5 {
        let yaw = Quat::from_rotation_y(TAU * n as f32 / 5.);
        m.place(Vec3::ZERO, yaw, |m| {
            m.pipe(vec3(0., 0.151, 0.), vec3(0., 0.094, 0.281), 0.031, SLATE);
            m.pipe(vec3(0., 0.096, 0.281), vec3(0., 0.046, 0.281), 0.019, CART);
            m.pipe(
                vec3(-0.027, 0.044, 0.281),
                vec3(0.027, 0.044, 0.281),
                0.044,
                CHARCOAL,
            );
        });
    }
    m.pipe(Vec3::Y * 0.103, Vec3::Y * 0.298, 0.068, SLATE);
    m.pipe(Vec3::Y * 0.298, Vec3::Y * 0.393, 0.046, STEEL);
    m.pad(Vec3::Y * 0.414, vec3(0.487, 0.047, 0.449), 0.07, SLATE);
    m.pad(Vec3::Y * 0.482, vec3(0.525, 0.09, 0.471), 0.063, DRAPE);
    for side in [-1., 1.] {
        let x = 0.256 * side;
        m.pipe(
            vec3(x * 0.76, 0.427, 0.054),
            vec3(x, 0.448, 0.054),
            0.025,
            CART,
        );
        m.pipe(vec3(x, 0.448, 0.054), vec3(x, 0.667, 0.054), 0.025, CART);
        m.pad(vec3(x, 0.677, 0.), vec3(0.07, 0.041, 0.332), 0.018, SLATE);
    }
    m.block(vec3(0., 0.41, 0.246), vec3(0.103, 0.047, 0.149), SLATE);
    m.block(vec3(0., 0.531, 0.306), vec3(0.103, 0.247, 0.046), CART);
    m.place(vec3(0., 0.805, 0.257), Quat::from_rotation_x(1.71), |m| {
        m.pad(Vec3::Y * 0.046, vec3(0.471, 0.055, 0.402), 0.061, SLATE);
        m.pad(Vec3::NEG_Y * 0.024, vec3(0.497, 0.082, 0.411), 0.057, DRAPE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sockets_survive_the_model_swap() {
        let mut scene = World::new();
        let root = scene.spawn_empty().id();
        sockets(&mut scene.commands(), root);
        scene.flush();
        let mut query = scene.query::<(&Name, &Transform, Has<OfficePcAnchor>)>();
        for (name, p) in [
            ("Office_Desk", vec3(6.36, 0., 5.10)),
            ("Office_PC_Anchor", vec3(6.32, 1.16, 5.10)),
            ("Office_Door_Anchor", vec3(2.73, 0., 7.65)),
            ("Office_SecretDoor_Opening", vec3(4.91, 0., 9.24)),
            ("Office_Window_Opening", vec3(2.73, 1.49, 4.87)),
        ] {
            let (_, local, pc) = query
                .iter(&scene)
                .find(|(n, ..)| n.as_str() == name)
                .unwrap();
            assert!((ORIGIN + local.translation).abs_diff_eq(p, 0.0001));
            assert_eq!(pc, name == "Office_PC_Anchor");
        }
    }

    #[test]
    fn storage_reveal_and_grille_clear_the_whole_doorway() {
        let mut m = Batch::default();
        partition(&mut m);
        m.assert_separated();
        fittings(&mut m);
        let mesh = m.into_mesh();
        let bounds = PORTALS[STORAGE].opening();
        for &p in mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
        {
            let v = ORIGIN + Vec3::from(p);
            if v.z > bounds.min.z - 0.18 && v.x > bounds.min.x + 0.001 && v.x < bounds.max.x - 0.001
            {
                assert!(
                    v.y <= 0.001 || v.y >= bounds.max.y - 0.001,
                    "intrusion at {v}"
                );
            }
        }
    }

    #[test]
    fn desk_and_chair_fit_their_walkable_room_bounds() {
        for (p, draw, min, max) in [
            (
                DESK,
                desk as fn(&mut Batch),
                vec3(5.77, 0., 4.10),
                vec3(6.95, 0.8, 6.10),
            ),
            (CHAIR, chair, vec3(4.82, 0., 4.75), vec3(5.62, 1.02, 5.45)),
        ] {
            let mut meshes = Assets::<Mesh>::default();
            let mut batch = Batch::default();
            batch.place(p, Quat::from_rotation_y(-FRAC_PI_2), draw);
            let mesh = batch.finish(&mut meshes);
            let positions = meshes
                .get(&mesh.0)
                .unwrap()
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            for &xyz in positions {
                let v = ORIGIN + Vec3::from(xyz);
                assert!(v.abs_diff_eq(v.clamp(min, max), 0.0001), "{v:?}");
            }
            assert!(positions.iter().any(|v| v[1].abs() < 0.0001));
        }
    }
}
