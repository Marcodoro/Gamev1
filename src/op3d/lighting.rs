//! Metres in room-root space. The fixture meshes are decorative and never own lights.
use super::{Room3d, Rooms};
use bevy::prelude::*;

pub(super) const SHADOW_SIZE: usize = 512;
const COOL: Color = Color::srgb_u8(185, 211, 228);
const WARM: Color = Color::srgb_u8(255, 244, 221);

struct KeySpot {
    local_pos: Vec3,
    look_at: Vec3,
    color: Color,
    intensity: f32,
    range: f32,
    inner_angle: f32,
    outer_angle: f32,
    shadow_bias: f32,
}

struct Fill {
    local_pos: Vec3,
    color: Color,
    intensity: f32,
    range: f32,
}

struct RoomLightingProfile {
    room: Room3d,
    key_spot: KeySpot,
    fill_lights: &'static [Fill],
}

// The OP is always lit, including from the other side of a doorway.
const OP_KEY_INTENSITY: f32 = 17_600.;
pub(super) const CLOTH: Color = super::style::COTTON;
const OP_BOUNCE: Fill = Fill {
    local_pos: super::layout::FILL[0],
    color: COOL,
    intensity: 14_500.,
    range: 3.45,
};
const PROFILES: &[RoomLightingProfile] = &[
    RoomLightingProfile {
        room: Room3d::Op,
        key_spot: KeySpot {
            local_pos: super::layout::KEY,
            look_at: Vec3::new(0.06, 0.91, 0.03),
            color: Color::srgb_u8(253, 250, 242),
            intensity: OP_KEY_INTENSITY,
            range: 3.75,
            inner_angle: 0.53,
            outer_angle: 1.14,
            shadow_bias: 0.002,
        },
        fill_lights: &[
            OP_BOUNCE,
            Fill {
                local_pos: super::layout::FILL[1],
                color: COOL,
                intensity: 15_800.,
                range: 3.65,
            },
        ],
    },
    RoomLightingProfile {
        room: Room3d::ClinicHub,
        key_spot: KeySpot {
            local_pos: Vec3::new(-0.8, 2.76, 6.03),
            look_at: Vec3::new(-2.45, 0.90, 5.08),
            color: WARM,
            intensity: 71_000.,
            range: 5.1,
            inner_angle: 0.55,
            outer_angle: 1.28,
            shadow_bias: 0.003,
        },
        fill_lights: &[
            Fill {
                local_pos: Vec3::new(-6.46, 2.41, 6.43),
                color: COOL,
                intensity: 36_000.,
                range: 5.6,
            },
            Fill {
                local_pos: Vec3::new(5.24, 2.40, 5.18),
                color: WARM,
                intensity: 42_000.,
                range: 6.3,
            },
        ],
    },
    RoomLightingProfile {
        room: Room3d::Exam,
        key_spot: KeySpot {
            local_pos: Vec3::new(-0.38, 2.72, 1.12),
            look_at: Vec3::new(0.05, 0.89, -0.32),
            color: WARM,
            intensity: 106_000.,
            range: 4.65,
            inner_angle: 0.33,
            outer_angle: 1.02,
            shadow_bias: 0.002,
        },
        fill_lights: &[
            Fill {
                local_pos: Vec3::new(1.14, 1.98, -0.82),
                color: COOL,
                intensity: 13_500.,
                range: 3.85,
            },
            Fill {
                local_pos: Vec3::new(-1.64, 2.06, -0.52),
                color: COOL,
                intensity: 10_400.,
                range: 2.90,
            },
        ],
    },
    RoomLightingProfile {
        room: Room3d::Office,
        key_spot: KeySpot {
            local_pos: Vec3::new(-0.57, 2.56, 1.32),
            look_at: Vec3::new(0., 0.88, -0.22),
            color: WARM,
            intensity: 115_000.,
            range: 4.85,
            inner_angle: 0.35,
            outer_angle: 1.02,
            shadow_bias: 0.0025,
        },
        fill_lights: &[Fill {
            local_pos: Vec3::new(1.36, 1.97, 0.12),
            color: COOL,
            intensity: 12_500.,
            range: 3.36,
        }],
    },
];
// The world camera sees the same sky through every window. Emitters live on
// the actual furniture roots, never on a player-selected lighting zone.
pub(super) const SKY: Color = Color::srgb_u8(121, 139, 143);
pub(super) fn ambient() -> AmbientLight {
    AmbientLight {
        color: COOL,
        brightness: 490.,
        ..default()
    }
}
#[derive(Component)]
pub(super) struct LampBounce;

// The non-shadow cone belongs to the portable lamp, including while it tumbles.
pub(super) fn mount_reading_lamp(
    mut commands: Commands,
    roots: Query<(Entity, &super::desk_props::DeskProp), Added<super::desk_props::DeskProp>>,
) {
    use super::desk_props::{BULB, ITEMS, LAMP};
    for (entity, desk_prop) in &roots {
        if desk_prop.0 != LAMP {
            continue;
        }
        let pivot = ITEMS[LAMP].center;
        commands.spawn((
            ChildOf(entity),
            SpotLight {
                color: Color::srgb_u8(255, 213, 159),
                intensity: 5_800.,
                range: 0.80,
                inner_angle: 0.33,
                outer_angle: 0.78,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(BULB - pivot)
                .looking_at(super::workstation::BLOTTER - pivot, Dir3::Y),
        ));
    }
}

pub(super) fn spawn(commands: &mut Commands, rooms: &Rooms) {
    for profile in PROFILES {
        let root = rooms.get(profile.room).root;
        let key = &profile.key_spot;
        commands.spawn((
            ChildOf(root),
            SpotLight {
                color: key.color,
                intensity: key.intensity,
                range: key.range,
                shadow_maps_enabled: profile.room == Room3d::Op,
                shadow_depth_bias: key.shadow_bias,
                shadow_normal_bias: 1.2,
                inner_angle: key.inner_angle,
                outer_angle: key.outer_angle,
                ..default()
            },
            Transform::from_translation(key.local_pos).looking_at(key.look_at, Dir3::Y),
        ));
        for (i, f) in profile.fill_lights.iter().enumerate() {
            let mut emitter = commands.spawn((
                ChildOf(root),
                PointLight {
                    color: f.color,
                    intensity: f.intensity,
                    range: f.range,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(f.local_pos),
            ));
            if profile.room == Room3d::Op && i == 0 {
                emitter.insert(LampBounce);
            }
        }
    }
}

// Only buying the physical lamp changes this bounce. Its position and energy
// stay identical when walking, inspecting a patient, and returning to the bay.
pub(super) fn sync_lamp(
    hub: Res<super::clinic_hub::ClinicState>,
    mut lamp: Single<(&mut Transform, &mut PointLight), With<LampBounce>>,
    mut last: Local<bool>,
) {
    let owned = crate::economy::ClinicPropAnchor::Lamp.owned(hub.owned());
    if owned == *last {
        return;
    }
    *last = owned;
    let (pos, power) = if owned {
        (Vec3::new(-1.33, 1.95, -0.334), 21_500.)
    } else {
        (OP_BOUNCE.local_pos, OP_BOUNCE.intensity)
    };
    lamp.0.translation = pos;
    lamp.1.intensity = power;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_key_and_bounded_fills_in_each_room() {
        for room in [Room3d::Office, Room3d::Exam, Room3d::Op, Room3d::ClinicHub] {
            let mut matches = PROFILES.iter().filter(|p| p.room == room);
            let p = matches.next().unwrap();
            assert!(matches.next().is_none());
            let k = &p.key_spot;
            assert!(k.outer_angle > k.inner_angle && k.local_pos.distance(k.look_at) < k.range);
            assert!((1..=2).contains(&p.fill_lights.len()));
        }
    }

    #[test]
    fn walking_and_station_handoffs_keep_the_same_live_emitters() {
        let mut app = App::new();
        app.init_resource::<super::super::clinic_hub::ClinicState>()
            .add_systems(Update, sync_lamp);
        let mut rooms = Rooms::spawn(&mut app.world_mut().commands());
        spawn(&mut app.world_mut().commands(), &rooms);
        let walker = app.world_mut().spawn(Transform::IDENTITY).id();
        let mut previous = None;
        for room in [
            Room3d::ClinicHub,
            Room3d::Exam,
            Room3d::ClinicHub,
            Room3d::Op,
            Room3d::ClinicHub,
        ] {
            rooms.show(&mut app.world_mut().commands(), Some(room));
            for door in super::super::hospital_doors::PORTALS {
                for sign in [-1., 1.] {
                    let p =
                        door.center + sign * 0.02 * (if door.along_z { Vec3::X } else { Vec3::Z });
                    app.world_mut()
                        .get_mut::<Transform>(walker)
                        .unwrap()
                        .translation = p;
                    app.update();
                    let w = app.world_mut();
                    let mut lamps = w.query::<(
                        Entity,
                        &ChildOf,
                        &Transform,
                        Option<&SpotLight>,
                        Option<&PointLight>,
                    )>();
                    let mut live = Vec::new();
                    for (id, parent, t, key, fill) in lamps.iter(w) {
                        if w.get::<Visibility>(parent.parent()) == Some(&Visibility::Hidden) {
                            continue;
                        }
                        if let Some(k) = key {
                            live.push((
                                id,
                                parent.parent(),
                                *t,
                                k.intensity,
                                k.shadow_maps_enabled,
                            ));
                        }
                        if let Some(f) = fill {
                            live.push((
                                id,
                                parent.parent(),
                                *t,
                                f.intensity,
                                f.shadow_maps_enabled,
                            ));
                        }
                    }
                    assert_eq!(live.iter().filter(|l| l.4).count(), 1);
                    assert!(live.iter().any(|l| l.1 == rooms.get(Room3d::Op).root
                        && l.4
                        && l.3 == OP_KEY_INTENSITY));
                    assert!(live.iter().all(|l| l.3 > 0.));
                    if let Some(before) = previous.as_ref() {
                        assert_eq!(before, &live);
                    }
                    previous = Some(live);
                }
            }
        }
    }
}
