//! First-person coat and scrubs. All parts share the walker's yaw.
//! Only the camera pitches. Distances are in metres from the floor.
use super::{
    clinic_fps::{LocalView, PlayerMovementState},
    geometry::Surface,
    movement::TUNE,
    style::{CHARCOAL, COTTON, DRAPE, MATTE, SLATE, STEEL},
};
use bevy::{light::NotShadowCaster, prelude::*};

// SCALABILITY (Future Physics Carry & Co-Op): keep the visual rig under
// its owning walker. Movement and the two prop contacts also pose a remote rig.
#[derive(Component)]
pub(super) struct DoctorBodyRig;

// Palm contact in right glove space. The left contact mirrors it across X.
// This marker follows the solved hand and never drives the physical body.
#[derive(Component)]
pub(super) struct CarrySocket;

#[derive(Component)]
pub(super) struct DoctorPart(usize);

const COAT: Color = Color::srgb_u8(210, 206, 186);
const SCRUB: Color = Color::srgb_u8(50, 100, 94);
const GLOVE: Color = Color::srgb_u8(103, 148, 157);
const SHOE: Color = Color::srgb_u8(65, 75, 76);
const BACK: f32 = 0.14;
const RIGHT_PALM: Vec3 = Vec3::new(-0.031, -0.321, -0.013);
const UPPER_ARM: f32 = 0.296;
const FOREARM: f32 = 0.262;
const ARMS: [(usize, usize, f32); 2] = [(1, 11, -1.), (6, 12, 1.)];
const PARTS: usize = 13;
const SEGMENT: f32 = 0.404;

// A bevelled ring at each Y station, with its own width, depth and Z offset.
// The two end fans and the side panels all get split normals in Surface::finish.
#[derive(Default)]
struct Tailor(Surface);
impl Tailor {
    fn panel(&mut self, x: f32, color: Color, profile: &[[f32; 4]]) {
        const RING: [(f32, f32); 8] = [
            (-0.62, -1.),
            (-1., -0.58),
            (-1., 0.58),
            (-0.62, 1.),
            (0.62, 1.),
            (1., 0.58),
            (1., -0.58),
            (0.62, -1.),
        ];
        let n = profile.len();
        let c = color.to_linear();
        let rgba = [c.red, c.green, c.blue, c.alpha];
        self.0.patch(8, n as u32 + 1, |u, v| {
            let i = (v * (n + 1) as f32).round() as usize;
            let [y, w, d, z] = profile[i.clamp(1, n) - 1];
            let (a, b) = if i == 0 || i > n {
                (0., 0.)
            } else {
                RING[(u * 8.).round() as usize % 8]
            };
            (vec3(x + w * a, y, z + d * b), vec2(u, v), rgba)
        });
    }

    fn band(&mut self, x: f32, y: f32, z: f32, size: Vec3, color: Color) {
        let h = size * 0.5;
        self.panel(x, color, &[[y - h.y, h.x, h.z, z], [y + h.y, h.x, h.z, z]]);
    }
}

fn coat(m: &mut Tailor) {
    // The top is recessed from the eye. The lower panels flare towards the
    // toes, leaving a continuous strip of darker scrubs down the middle.
    m.panel(
        0.,
        SCRUB,
        &[
            [-0.06, 0.157, 0.128, -0.012],
            [0.21, 0.154, 0.13, -0.006],
            [0.45, 0.188, 0.109, 0.008],
            [0.534, 0.115, 0.078, 0.024],
        ],
    );
    for s in [-1., 1.] {
        let x = s * 0.115;
        m.panel(
            x,
            COAT,
            &[
                [-0.114, 0.074, 0.153, -0.027],
                [-0.055, 0.085, 0.155, -0.021],
                [0.19, 0.089, 0.144, -0.017],
                [0.429, 0.092, 0.132, 0.],
                [0.499, 0.082, 0.124, 0.007],
                [0.528, 0.046, 0.085, 0.02],
            ],
        );
        m.panel(
            s * 0.064,
            COTTON,
            &[
                [0.192, 0.012, 0.016, -0.149],
                [0.421, 0.048, 0.029, -0.12],
                [0.494, 0.024, 0.022, -0.112],
            ],
        );
        m.panel(
            x,
            COTTON,
            &[
                [0.015, 0.044, 0.012, -0.171],
                [0.043, 0.059, 0.015, -0.166],
                [0.149, 0.061, 0.019, -0.158],
            ],
        );
        m.band(x, 0.15, -0.171, vec3(0.126, 0.019, 0.025), COAT);
    }
    for (x, y, ink) in [
        (-0.141, 0.181, DRAPE),
        (-0.118, 0.174, Color::srgb_u8(153, 71, 56)),
    ] {
        m.band(x, y, -0.171, vec3(0.015, 0.076, 0.013), ink);
        m.band(x, y + 0.021, -0.178, vec3(0.012, 0.008, 0.008), STEEL);
    }
}

fn sleeve(m: &mut Tailor) {
    m.panel(
        0.,
        COAT,
        &[
            [-0.321, 0.052, 0.056, 0.],
            [-0.27, 0.068, 0.07, 0.],
            [-0.123, 0.072, 0.075, 0.],
            [-0.026, 0.082, 0.084, 0.],
            [0.039, 0.052, 0.055, 0.],
        ],
    );
}

fn cuff(m: &mut Tailor) {
    m.panel(
        0.,
        COAT,
        &[
            [-0.228, 0.055, 0.054, 0.],
            [-0.152, 0.063, 0.062, 0.],
            [-0.049, 0.068, 0.073, 0.],
            [0.036, 0.052, 0.057, 0.],
        ],
    );
    m.band(0., -0.229, 0., vec3(0.125, 0.055, 0.131), COTTON);
    m.band(0., -0.261, 0., vec3(0.095, 0.024, 0.102), DRAPE);
}

fn glove(m: &mut Tailor, side: f32) {
    m.panel(
        0.,
        GLOVE,
        &[
            [-0.355, 0.024, 0.042, -0.015],
            [-0.321, 0.031, 0.05, -0.013],
            [-0.287, 0.026, 0.033, 0.],
            [-0.262, 0.033, 0.035, 0.],
        ],
    );
    m.panel(
        -0.014 * side,
        GLOVE,
        &[
            [-0.362, 0.01, 0.014, -0.073],
            [-0.34, 0.019, 0.021, -0.06],
            [-0.305, 0.015, 0.019, -0.027],
        ],
    );
    for i in 0..4 {
        let z = -0.049 + i as f32 * 0.023;
        let tip = [-0.402, -0.409, -0.401, -0.385][i];
        m.panel(
            -0.016 * side,
            GLOVE,
            &[
                [tip, 0.01, 0.009, z - 0.012],
                [tip + 0.018, 0.016, 0.011, z],
                [-0.345, 0.019, 0.012, z],
            ],
        );
    }
}

fn thigh(m: &mut Tailor) {
    m.panel(
        0.,
        SCRUB,
        &[
            [-0.435, 0.069, 0.071, 0.],
            [-0.367, 0.084, 0.082, 0.],
            [-0.12, 0.102, 0.1, 0.],
            [0.04, 0.089, 0.092, 0.],
        ],
    );
}

fn shin(m: &mut Tailor) {
    m.panel(
        0.,
        SCRUB,
        &[
            [-0.398, 0.062, 0.064, 0.],
            [-0.174, 0.076, 0.084, 0.012],
            [-0.046, 0.083, 0.086, 0.],
            [0.038, 0.065, 0.069, 0.],
        ],
    );
    m.band(0., -0.367, 0., vec3(0.139, 0.047, 0.142), DRAPE);
}

fn clog(m: &mut Tailor) {
    m.band(0., 0.019, -0.062, vec3(0.151, 0.038, 0.297), CHARCOAL);
    m.panel(
        0.,
        SHOE,
        &[
            [0.032, 0.079, 0.15, -0.062],
            [0.073, 0.077, 0.148, -0.062],
            [0.108, 0.069, 0.127, -0.048],
            [0.144, 0.061, 0.076, -0.01],
        ],
    );
    m.band(0., 0.039, -0.063, vec3(0.163, 0.016, 0.304), COTTON);
    m.band(0., 0.128, -0.108, vec3(0.134, 0.024, 0.035), SLATE);
    for x in [-0.027, 0., 0.027] {
        m.band(x, 0.108, -0.146, vec3(0.013, 0.005, 0.019), CHARCOAL);
    }
}

// Torso, then sleeve, glove, thigh, shin and shoe per side. The two
// forearms articulate separately so bending an elbow never moves a palm.
pub(super) fn spawn(
    commands: &mut Commands,
    player: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let root = commands
        .spawn((
            Name::new("DoctorBodyRig"),
            DoctorBodyRig,
            ChildOf(player),
            Transform::IDENTITY,
            Visibility::Hidden,
        ))
        .id();
    let material = materials.add(StandardMaterial {
        perceptual_roughness: MATTE,
        metallic: 0.,
        ..default()
    });
    let mut mesh = |draw: fn(&mut Tailor)| {
        let mut m = Tailor::default();
        draw(&mut m);
        Mesh3d(meshes.add(m.0.finish()))
    };
    let mut part = |i, geometry: Mesh3d| {
        commands
            .spawn((
                ChildOf(root),
                DoctorPart(i),
                geometry,
                NotShadowCaster,
                MeshMaterial3d(material.clone()),
                Transform::IDENTITY,
            ))
            .id()
    };
    part(0, mesh(coat));
    let shared = [mesh(sleeve), mesh(thigh), mesh(shin), mesh(clog)];
    let mut add_side = |i: usize, glove_mesh| {
        part(i, shared[0].clone());
        for (j, limb) in shared[1..].iter().enumerate() {
            part(i + j + 2, limb.clone());
        }
        part(i + 1, glove_mesh)
    };
    add_side(1, mesh(|m| glove(m, -1.)));
    let hand = add_side(6, mesh(|m| glove(m, 1.)));
    let forearm = mesh(cuff);
    for (_, i, _) in ARMS {
        part(i, forearm.clone());
    }
    commands.spawn((
        Name::new("CarrySocket"),
        CarrySocket,
        ChildOf(hand),
        Transform::from_translation(RIGHT_PALM),
    ));
}

fn link(start: Vec3, end: Vec3, length: f32) -> Transform {
    let axis = end - start;
    Transform::from_translation(start)
        .with_rotation(Quat::from_rotation_arc(
            Vec3::NEG_Y,
            axis.normalize_or(Vec3::NEG_Y),
        ))
        .with_scale(vec3(1., (axis.length() / length).max(0.001), 1.))
}

// No local timer. Blocked movement stops the cycle, even with WASD held.
fn pose(state: &PlayerMovementState, yaw: Quat) -> [Transform; PARTS] {
    let mut parts = [Transform::IDENTITY; PARTS];
    let floor = -state.height * 0.5 - TUNE.gap;
    let c = state.crouch;
    let tuck = state.airborne;
    let pace = state.pace * (1. - 0.67 * tuck);
    let (step, swing) = state.stride.sin_cos();
    let travel = (yaw.inverse() * state.velocity)
        .with_y(0.)
        .normalize_or_zero();
    let sway = (0.014 + 0.043 * c) * pace * swing;
    let hip = vec3(sway, floor + 0.905 - 0.495 * c, BACK);
    let rise = (floor + state.eye - hip.y - 0.266) / 0.534;
    parts[0] = Transform::from_translation(hip)
        .with_rotation(Quat::from_rotation_z(sway * 1.45))
        .with_scale(vec3(1., rise, 1.));

    for (i, forearm_index, side) in ARMS {
        let stride = side * step * pace;
        let lift = (side * swing).max(0.) * pace;
        let shoulder = parts[0].transform_point(vec3(side * 0.228, 0.465, -0.047));
        let counter = stride * (-travel.z + 0.45 * travel.x.abs());
        let upper = Quat::from_rotation_z(side * 0.065)
            * Quat::from_rotation_x(-0.06 - counter * 0.226 + 0.07 * tuck + 0.26 * c);
        let elbow = shoulder + upper * Vec3::NEG_Y * UPPER_ARM;
        // Fold the cuffs above the bent knees instead of through the shins.
        let forearm =
            Quat::from_rotation_x(0.52 - counter * 0.36 + 1.46 * c + 0.36 * tuck * (1. - c));
        parts[i] = Transform::from_translation(shoulder).with_rotation(upper);
        parts[i + 1] = Transform::from_translation(elbow).with_rotation(forearm);
        parts[forearm_index] = parts[i + 1];

        let sole = vec3(
            side * (0.119 + 0.044 * c) + travel.x * stride * 0.046,
            floor + 0.084 * lift + tuck * (0.114 + side * 0.021),
            -0.053 - 0.017 * c + travel.z * stride * 0.139 + 0.032 * tuck,
        );
        let ankle = sole + Vec3::Y * 0.112;
        let pelvis = hip + vec3(side * 0.101, 0., -0.076);
        let axis = ankle - pelvis;
        let front = vec3(side * (0.13 + c * 0.18), 0., -1.);
        let ray = axis.normalize();
        let bend = (front - ray * ray.dot(front)).normalize_or_zero();
        let depth = (SEGMENT * SEGMENT - 0.25 * axis.length_squared())
            .max(0.)
            .sqrt();
        let knee = (pelvis + ankle) * 0.5 + bend * depth;
        parts[i + 2] = link(pelvis, knee, SEGMENT);
        parts[i + 3] = link(knee, ankle, SEGMENT);
        parts[i + 4] = Transform::from_translation(sole).with_rotation(
            Quat::from_rotation_y(-side * (0.11 + 0.16 * c))
                * Quat::from_rotation_x(0.15 * lift - 0.145 * tuck),
        );
    }
    parts
}

// Solve from the prop inward. Palm and wrist stay rigid, while the coat
// takes up the small reach difference on a forward push or a tight tuck.
fn fit_arms(
    poses: &mut [Transform; PARTS],
    root: &Transform,
    right_palm: Vec3,
    contacts: [Transform; 2],
    weight: f32,
) {
    if weight <= 0. {
        return;
    }
    let inverse = root.rotation.inverse();
    for ((upper, cuff, side), anchor) in ARMS.into_iter().zip(contacts) {
        let shoulder = poses[upper].translation;
        let idle = poses[upper + 1];
        let palm = right_palm.with_x(right_palm.x * side);
        let target = inverse * (anchor.translation - root.translation);
        let mut orientation = inverse * anchor.rotation;
        if orientation.dot(idle.rotation) < 0. {
            orientation = -orientation;
        }
        let rotation = idle.rotation.slerp(orientation, weight);
        let contact = idle.transform_point(palm).lerp(target, weight);
        let hand = Transform::from_translation(contact - rotation * palm).with_rotation(rotation);
        let wrist = hand.transform_point(Vec3::NEG_Y * FOREARM);

        // A downward, outward bend keeps elbows off the coat. Lengthen both
        // sleeves proportionally when the wrist reaches past a straight arm.
        let reach = wrist - shoulder;
        let distance = reach.length();
        let ray = reach.normalize_or(Vec3::NEG_Z);
        let pole = vec3(side * 0.72, -1., 0.2);
        let outward = (pole - ray * ray.dot(pole)).normalize_or(Vec3::Z);
        let scale = (distance / (UPPER_ARM + FOREARM)).max(1.);
        let arm = UPPER_ARM * scale;
        let lower = FOREARM * scale;
        let along = ((arm * arm - lower * lower + distance * distance)
            / (2. * distance.max(arm - lower)))
        .min(arm);
        let bend = (arm * arm - along * along).max(0.).sqrt();
        let elbow = idle
            .translation
            .lerp(shoulder + ray * along + outward * bend, weight);
        poses[upper] = link(shoulder, elbow, UPPER_ARM);
        poses[cuff] = link(elbow, wrist, FOREARM);
        poses[upper + 1] = hand;
    }
}

pub(super) fn animate(
    view: Res<LocalView>,
    carry: Option<Res<super::carry::CarryVisuals>>,
    socket: Single<&Transform, (With<CarrySocket>, Without<DoctorPart>)>,
    player: Single<(&PlayerMovementState, &Transform)>,
    mut rig: Single<&mut Visibility, With<DoctorBodyRig>>,
    mut parts: Query<(&DoctorPart, &mut Transform), Without<PlayerMovementState>>,
) {
    if !view.show_body() {
        rig.set_if_neq(Visibility::Hidden);
        return;
    }
    rig.set_if_neq(Visibility::Inherited);
    let (state, transform) = *player;
    let mut poses = pose(state, transform.rotation);
    if let Some(frame) = carry
        && let Some(hands) = frame.hands
    {
        fit_arms(
            &mut poses,
            transform,
            socket.translation,
            hands,
            frame.weight,
        );
    }
    for (part, mut local) in &mut parts {
        local.set_if_neq(poses[part.0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    fn standing() -> PlayerMovementState {
        PlayerMovementState {
            height: 1.8,
            eye: 1.65,
            velocity: Vec3::NEG_Z,
            grounded: true,
            pace: 0.,
            ..default()
        }
    }

    #[test]
    fn stops_flat_footed_and_swings_opposite_arms() {
        let mut state = standing();
        let rest = pose(&state, Quat::IDENTITY);
        for shoe in [5, 10] {
            assert!((rest[shoe].translation.y + 0.912).abs() < 1e-5);
        }
        state.stride = FRAC_PI_2;
        assert_eq!(rest, pose(&state, Quat::IDENTITY));
        state.pace = 1.;
        let stride = pose(&state, Quat::IDENTITY);
        assert!(stride[10].translation.z < stride[5].translation.z);
        assert!(stride[7].translation.z > stride[2].translation.z);
        state.stride = -FRAC_PI_2;
        let reverse = pose(&state, Quat::IDENTITY);
        assert!(reverse[10].translation.z > reverse[5].translation.z);
        state.stride = FRAC_PI_2;
        assert_eq!(stride, pose(&state, Quat::IDENTITY));
        state.pace = 0.;
        state.height = 1.2;
        state.crouch = 1.;
        state.eye = 1.05;
        let low = pose(&state, Quat::IDENTITY);
        assert!(low[4].translation.z < rest[4].translation.z);
        let glove = low[2].transform_point(Vec3::NEG_Y * 0.32);
        assert!(glove.y > low[4].translation.y + 0.12 && glove.z < -0.22);
        assert!((low[5].translation.y + 0.612).abs() < 1e-5);
        state.airborne = 1.;
        let tuck = pose(&state, Quat::IDENTITY);
        assert!(tuck[5].translation.y > low[5].translation.y + 0.08);
    }

    #[test]
    fn palms_stay_on_both_handles_through_yaw_wrap_crouch_landing_and_wall_tuck() {
        for (yaw, crouch, reach, phase) in [
            (179.9_f32, 0., 0.68, 0.5),
            (-179.9, 0., 0.68, 1.8),
            (23., 1., 0.34, 3.),
            (-70., 0.5, 0.76, 5.),
        ] {
            let root = Transform::from_xyz(4.91, 0.912 - 0.3 * crouch, 9.24)
                .with_rotation(Quat::from_rotation_y(yaw.to_radians()));
            let mut state = standing();
            state.crouch = crouch;
            state.height -= 0.6 * crouch;
            state.eye -= 0.6 * crouch;
            state.stride = phase;
            state.pace = 1.2;
            let block = root.mul_transform(
                Transform::from_xyz(0.028, 0.25 - 0.3 * crouch, -reach)
                    .with_rotation(Quat::from_rotation_z(0.06) * Quat::from_rotation_x(-0.035)),
            );
            let hands = [-1., 1.].map(|side| {
                block.mul_transform(
                    Transform::from_xyz(0.236 * side, 0.024, 0.036)
                        .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
                )
            });
            for weight in [0., 0.38, 1.] {
                let idle = pose(&state, root.rotation);
                let mut arms = idle;
                fit_arms(&mut arms, &root, RIGHT_PALM, hands, weight);
                let mut reversed = idle;
                fit_arms(
                    &mut reversed,
                    &root,
                    RIGHT_PALM,
                    hands.map(|mut hand| {
                        hand.rotation = -hand.rotation;
                        hand
                    }),
                    weight,
                );
                if weight == 0. {
                    assert_eq!(arms, idle);
                }
                for ((i, cuff, side), anchor) in ARMS.into_iter().zip(hands) {
                    let hand = arms[i + 1];
                    let palm = RIGHT_PALM.with_x(RIGHT_PALM.x * side);
                    let actual = root.transform_point(hand.transform_point(palm));
                    let expected = root
                        .transform_point(idle[i + 1].transform_point(palm))
                        .lerp(anchor.translation, weight);
                    assert!(actual.distance(expected) < 1e-5);
                    assert!(hand.rotation.dot(reversed[i + 1].rotation).abs() > 0.99999);
                    let elbow = arms[i].transform_point(Vec3::NEG_Y * UPPER_ARM);
                    assert!(elbow.distance(arms[cuff].translation) < 1e-5);
                    let wrist = arms[cuff].transform_point(Vec3::NEG_Y * FOREARM);
                    assert!(wrist.distance(hand.transform_point(Vec3::NEG_Y * FOREARM)) < 1e-5);
                }
            }
        }
    }

    #[test]
    fn hidden_rig_has_a_glove_socket_and_clears_the_downward_near_plane() {
        let mut world = World::new();
        let player = world.spawn_empty().id();
        let mut meshes = Assets::default();
        spawn(
            &mut world.commands(),
            player,
            &mut meshes,
            &mut Assets::default(),
        );
        world.flush();
        let root = world
            .query_filtered::<Entity, With<DoctorBodyRig>>()
            .single(&world)
            .unwrap();
        assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Hidden));
        let grip = world
            .query_filtered::<&ChildOf, With<CarrySocket>>()
            .single(&world)
            .unwrap();
        assert_eq!(world.get::<DoctorPart>(grip.parent()).unwrap().0, 7);
        let mut parts = world.query::<(&DoctorPart, &Mesh3d, Has<NotShadowCaster>)>();
        assert_eq!(parts.iter(&world).count(), PARTS);
        let forward = Quat::from_rotation_x(-78_f32.to_radians()) * Vec3::NEG_Z;
        for crouch in [0., 0.5, 1.] {
            let mut state = standing();
            state.height = if crouch == 0. { 1.8 } else { 1.2 };
            state.crouch = crouch;
            state.eye = 1.65 - 0.6 * crouch;
            let pace = 1.42 - 0.93 * crouch;
            let eye = Vec3::Y * (state.eye - state.height * 0.5 - TUNE.gap);
            for (stride, tuck, speed) in [
                (0., 0., 0.),
                (0., 0., pace),
                (FRAC_PI_2, 0., pace),
                (-FRAC_PI_2, 1., pace),
            ] {
                state.pace = speed;
                let mut top = [f32::NEG_INFINITY; PARTS];
                state.stride = stride;
                state.airborne = tuck;
                let pose = pose(&state, Quat::IDENTITY);
                for (part, mesh, no_shadow) in parts.iter(&world) {
                    assert!(no_shadow);
                    let mesh = meshes.get(&mesh.0).unwrap();
                    for &v in mesh
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .unwrap()
                        .as_float3()
                        .unwrap()
                    {
                        let p = pose[part.0].transform_point(Vec3::from(v));
                        assert!((p - eye).dot(forward) > TUNE.near);
                        top[part.0] = top[part.0].max(-p.z / (eye.y - p.y));
                    }
                }
                // At rest the toes should project beyond both trouser legs.
                if crouch == 0. && speed == 0. {
                    for shoe in [5, 10] {
                        assert!(top[shoe] > top[shoe - 1].max(top[shoe - 2]) + 0.025);
                    }
                }
            }
        }
    }
}
