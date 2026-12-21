//! Office desk, doors and exam referral sign.
use bevy::prelude::*;
use super::{camera::Station, rooms::Room, scene::Highlight, CHARCOAL, TEAL};

const KEY_LM: f32 = 98_000.;
const BOUNCE_LM: f32 = 4_300.;
const BOUNCE_POS: Vec3 = Vec3::new(0.84, 1.94, -0.46);
const DOORS: [(Station, f32); 2] = [(Station::OpDoor, -1.60), (Station::Storage, 1.60)];

const EXAM_SIGN: Vec3 = Vec3::new(0., 1.77, -1.08);

pub(super) fn stations() -> [(Station, Aabb3d); 4] {
    let [op, storage] = DOORS.map(|(station, x)| {
        (station, Aabb3d::new(vec3(x, 1.04, -1.08), vec3(0.52, 1.04, 0.11)))
    });
    [op, storage, (Station::Pc, Aabb3d::new(vec3(0., 0.71, 0.28), vec3(0.92, 0.71, 0.42))),
        (Station::ExamDoor, Aabb3d::new(EXAM_SIGN, vec3(0.84, 0.29, 0.11)))]
}

pub(super) fn spawn(
    commands: &mut Commands, room: &Room, meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>,
) {
    let cube = meshes.add(Cuboid::default());
    let mut matte = |base_color| materials.add(StandardMaterial {
        base_color, perceptual_roughness: 0.94, ..default()
    });
    let plaster = matte(Color::srgb_u8(165, 151, 138));
    let floor = matte(Color::srgb_u8(130, 126, 120));
    let trim = matte(Color::srgb_u8(63, 66, 65));
    let steel = matte(Color::srgb_u8(124, 130, 132));
    let black = matte(CHARCOAL);
    let wood = matte(Color::srgb_u8(124, 93, 73));
    let teal = matte(TEAL);
    let beige = matte(Color::srgb_u8(191, 186, 166));
    let white = matte(Color::srgb_u8(231, 236, 234));
    let phosphor = materials.add(StandardMaterial {
        base_color: TEAL, emissive: LinearRgba::rgb(0.015, 0.063, 0.052), ..default()
    });
    let mut block = |p, size, mat: &Handle<StandardMaterial>| {
        commands.spawn((ChildOf(room.root), Mesh3d(cube.clone()), MeshMaterial3d(mat.clone()),
            Transform::from_translation(p).with_scale(size))).id()
    };
    block(vec3(0.,-0.05,1.9), vec3(6.4,0.10,6.4), &floor);
    block(vec3(0.,1.4,-1.25), vec3(6.4,2.8,0.10), &plaster);
    block(vec3(0.,0.055,-1.17), vec3(6.4,0.11,0.06), &trim);
    block(vec3(0.,1.,-1.18), vec3(6.4,0.075,0.04), &steel);
    let mut targets = Vec::new();
    for (action, x) in DOORS {
        let op = action == Station::OpDoor;
        let door = if op { &teal } else { &steel };
        block(vec3(x.signum()*3.15,1.4,1.9), vec3(0.1,2.8,6.4), &plaster);
        block(vec3(x,1.05,-1.125), vec3(1.05,2.10,0.15), &trim);
        let slab = block(vec3(x,1.01,-1.032), vec3(0.93,2.02,0.04), door);
        targets.push((action, slab, door));
        block(vec3(x,0.14,-1.005), vec3(0.87,0.20,0.02), &trim);
        block(vec3(x - x.signum()*0.32,0.92,-0.97), vec3(0.19,0.05,0.10), &beige);
        if op {
            block(vec3(x,1.48,-1.00), vec3(0.60,0.48,0.04), &black);
            block(vec3(x,1.48,-0.97), vec3(0.53,0.41,0.03), &phosphor);
            for (w, h) in [(0.23,0.075), (0.075,0.23)] {
                block(vec3(x,1.48,-0.94), vec3(w,h,0.035), &white);
            }
        } else {
            for i in 0..4 {
                block(vec3(x,1.75-i as f32*0.075,-0.995), vec3(0.58,0.04,0.04), &trim);
            }
            block(vec3(x,1.26,-1.), vec3(0.32,0.14,0.03), &beige);
            block(vec3(x,1.26,-0.98), vec3(0.24,0.035,0.02), &trim);
        }
    }

    // Steel return desk, a recessed keyboard and a squat CRT.
    let top = block(vec3(0.,0.74,0.28), vec3(1.84,0.08,0.84), &wood);
    targets.push((Station::Pc, top, &wood));
    block(vec3(0.,0.43,0.02), vec3(1.66,0.54,0.08), &trim);
    for x in [-0.62, 0.62] {
        block(vec3(x,0.35,0.27), vec3(0.42,0.7,0.69), &trim);
        for y in [0.18, 0.38, 0.58] {
            block(vec3(x,y,0.62), vec3(0.39,0.18,0.035), &steel);
            block(vec3(x,y+0.03,0.65), vec3(0.15,0.035,0.045), &black);
        }
    }
    block(vec3(0.,0.82,0.15), vec3(0.43,0.08,0.32), &trim);
    let monitor = block(vec3(0.,1.095,0.13), vec3(0.60,0.47,0.42), &beige);
    targets.push((Station::Pc, monitor, &beige));
    block(vec3(0.,1.11,0.35), vec3(0.51,0.355,0.04), &black);
    block(vec3(0.,1.11,0.375), vec3(0.46,0.31,0.02), &phosphor);
    for (w,h) in [(0.13,0.04),(0.04,0.13)] {
        block(vec3(0.,1.11,0.39), vec3(w,h,0.01), &white);
    }
    block(vec3(0.,0.80,0.51), vec3(0.51,0.04,0.18), &beige);
    for z in [0.46, 0.51, 0.56] {
        block(vec3(0.,0.825,z), vec3(0.45,0.012,0.032), &trim);
    }
    block(vec3(-0.57,0.80,0.33), vec3(0.33,0.04,0.43), &teal);
    block(vec3(-0.57,0.83,0.33), vec3(0.27,0.02,0.38), &beige);
    let plate = block(EXAM_SIGN, vec3(1.68,0.58,0.14), &steel);
    targets.push((Station::ExamDoor, plate, &steel));
    super::displays::sign(commands, room.root, Station::ExamDoor.label(), EXAM_SIGN + Vec3::Z*0.075,
        1.52, meshes, materials, images);
    for (station, entity, material) in targets {
        commands.entity(entity).insert(Highlight::new(station, material, materials));
    }
    super::rooms::bounce(commands, room.lights, BOUNCE_POS, BOUNCE_LM);
    commands.spawn((
        ChildOf(room.lights),
        SpotLight {
            color: Color::srgb_u8(255,249,236), intensity: KEY_LM, range: 6.,
            shadow_maps_enabled: true, inner_angle: 0.42, outer_angle: 1.13, ..default()
        },
        Transform::from_xyz(-0.32,2.52,1.40).looking_at(vec3(0.,0.9,-0.35), Dir3::Y),
    ));
}
