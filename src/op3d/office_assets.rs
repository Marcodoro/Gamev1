//! The artist Office and its permanent clinic sockets. +Y up, +Z south.
use super::{
    clinic_architecture::{
        Batch, CART, CLAY, ENAMEL, End::*, LINEN, OAK, OCHRE, OLIVE, PUTTY, TAPE, TEAL, TILE, TRIM,
        WINDOW_TRIM,
    },
    clinic_world as world,
    hospital_doors::{HALF, PORTALS, STORAGE},
    style::{COTTON, MATTE, SLATE, STEEL},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

#[path = "office_model.rs"]
mod model;

pub(super) const ORIGIN: Vec3 = Vec3::new(2.81, 0., 3.16);

#[derive(Component)]
pub(super) struct OfficePcAnchor;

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
    let face = Quat::from_rotation_y(-40_f32.to_radians());
    let cursor = world::PC - ORIGIN + face * vec3(-0.174, 0.091, 0.023);
    commands.spawn((
        ChildOf(root),
        StandbyCursor,
        Mesh3d(meshes.add(Cuboid::new(0.028, 0.006, 0.002))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: OCHRE,
            unlit: true,
            ..default()
        })),
        Transform::from_translation(cursor).with_rotation(face),
        bevy::light::NotShadowCaster,
    ));

    model::load(commands, assets, parent, root);
    // Keep fitted glazing, door sockets, reveals and wear independent of art reloads.
    let mut batch = Batch::default();
    shell(&mut batch);
    commands.spawn((
        ChildOf(root),
        Name::new("Office trim and glazing"),
        batch.finish(meshes),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: MATTE,
            metallic: 0.,
            ..default()
        })),
        Transform::IDENTITY,
    ));
}

#[derive(Component)]
pub(super) struct StandbyCursor;

pub(super) fn blink(
    view: Res<super::clinic_fps::LocalView>,
    time: Res<Time>,
    mut marker: Single<&mut Visibility, With<StandbyCursor>>,
) {
    // Let cached frames rest when the doctor is away from the screen.
    let blink_off = view.monitor_focused() && time.elapsed_secs() % 1.15 > 0.72;
    marker.set_if_neq(if blink_off {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}

const DESK: Vec3 = Vec3::new(3.77, 0., 2.16);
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

// The floor and flat roof continue the reception slab right up to the facade.
fn shell(m: &mut Batch) {
    m.tiles(0., 4.2, 0., 6., 7, 10, TILE);
    m.block(vec3(2.1, 3.06, 3.), vec3(4.52, 0.12, 6.32), PUTTY);
    m.place(Vec3::Z * -0.08, Quat::IDENTITY, |m| {
        m.rail(0., 4.2, 0.08, 3., ENAMEL, [Through, Through]);
    });
    partition(m);
    let west = Quat::from_rotation_y(-FRAC_PI_2);
    m.place(Vec3::X * 4.28, west, |m| {
        m.window(3.32, 5.38);
        m.rail(0., 6., 0.08, 3., ENAMEL, [Return, Return]);
    });
    m.place(Vec3::X * DOOR.x, west, |m| {
        let w = world::OBSERVATION;
        let lo = w.min.z - ORIGIN.z;
        let hi = w.max.z - ORIGIN.z;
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
        m.portal(center.x, "OFFICE", PORTALS[STORAGE].name, OCHRE);
        for (face, color) in [(-0.08, ENAMEL), (0.08, OLIVE)] {
            m.rail(0., left, face, 3., color, [Through, Jamb]);
            m.rail(right, 4.2, face, 3., color, [Jamb, Through]);
        }
    });
}

fn fittings(m: &mut Batch) {
    // The exported paper is blank. Print a small clinic shift form along the
    // sheet's own tilt and keep the status fields free for the next gameplay pass.
    let orientation = Quat::from_rotation_y(0.227 - FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2);
    m.place(vec3(6.591, 0.822, 5.317) - ORIGIN, orientation, |m| {
        m.stencil(vec3(0., 0.108, 0.), 0.0044, "SHIFT LOG", TRIM);
        for (i, width) in [0.172, 0.111, 0.172, 0.172, 0.172, 0.076]
            .into_iter()
            .enumerate()
        {
            m.block(
                vec3(-0.086 + width * 0.5, 0.077 - 0.032 * i as f32, 0.),
                vec3(width, 0.002, 0.001),
                if i == 0 { TEAL } else { PUTTY },
            );
        }
        m.cross(vec3(0.063, -0.092, 0.004), 0.032, CLAY);
    });
    // Fan-fold paper in the feed and a short stack in the upper outbox.
    m.place(
        vec3(6.056, 0.973, 6.455) - ORIGIN,
        Quat::from_rotation_x(0.55),
        |m| {
            m.block(Vec3::ZERO, vec3(0.121, 0.118, 0.009), LINEN);
        },
    );
    m.block(
        vec3(5.606, 0.928, 6.299) - ORIGIN,
        vec3(0.19, 0.024, 0.29),
        LINEN,
    );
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
            ("Office_Desk", vec3(6.58, 0., 5.32)),
            ("Office_PC_Anchor", world::PC),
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
}
