//! Metres in room-root space. The fixture meshes are decorative and never own lights.
use bevy::prelude::*;
use super::{OpCamera, Room3d, Rooms};

pub(super) const SHADOW_SIZE: usize = 512;
const COOL: Color = Color::srgb_u8(185,211,228);
const WARM: Color = Color::srgb_u8(255,244,221);

struct KeySpot {
    local_pos: Vec3,
    look_at: Vec3,
    color: Color,
    intensity: f32,
    range: f32,
    inner_angle: f32,
    outer_angle: f32,
    shadows_enabled: bool,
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
    ambient_color: Color,
    ambient_brightness: f32,
    key_spot: KeySpot,
    fill_lights: &'static [Fill],
    table_focus_offset: Vec3,
    clear_color: Color,
}

// Move the overhead pool with the work surface. Wall bounces stay room-local.
const OP_KEY_INTENSITY: f32 = 17_600.;
pub(super) const CLOTH: Color = super::style::COTTON;
const PROFILES: &[RoomLightingProfile] = &[
    RoomLightingProfile {
        room: Room3d::Op,
        ambient_color: COOL, ambient_brightness: 360.,
        table_focus_offset: Vec3::ZERO, clear_color: Color::srgb_u8(32,40,44),
        key_spot: KeySpot {
            local_pos: super::layout::KEY, look_at: Vec3::new(0.06,0.91,0.03),
            color: Color::srgb_u8(253,250,242), intensity: OP_KEY_INTENSITY, range: 3.75,
            inner_angle: 0.53, outer_angle: 1.14, shadows_enabled: true, shadow_bias: 0.002,
        },
        fill_lights: &[
            Fill { local_pos: super::layout::FILL[0], color: COOL, intensity: 14_500., range: 3.45 },
            Fill { local_pos: super::layout::FILL[1], color: COOL, intensity: 15_800., range: 3.65 },
        ],
    },
    RoomLightingProfile {
        room: Room3d::ClinicHub,
        ambient_color: COOL, ambient_brightness: 600.,
        table_focus_offset: Vec3::ZERO, clear_color: Color::srgb_u8(121,139,143),
        key_spot: KeySpot {
            local_pos: Vec3::new(-0.8,2.76,6.03), look_at: Vec3::new(-2.45,0.90,5.08),
            color: WARM, intensity: 71_000., range: 5.1,
            inner_angle: 0.55, outer_angle: 1.28, shadows_enabled: true, shadow_bias: 0.003,
        },
        fill_lights: &[
            Fill { local_pos: Vec3::new(-6.46,2.41,6.43), color: COOL, intensity: 36_000., range: 5.6 },
            Fill { local_pos: Vec3::new(5.24,2.40,5.18), color: WARM, intensity: 42_000., range: 6.3 },
        ],
    },
    RoomLightingProfile {
        room: Room3d::Exam,
        ambient_color: COOL, ambient_brightness: 345.,
        table_focus_offset: Vec3::ZERO, clear_color: Color::srgb_u8(43,50,53),
        key_spot: KeySpot {
            local_pos: Vec3::new(-0.38,2.72,1.12), look_at: Vec3::new(0.05,0.89,-0.32),
            color: WARM, intensity: 106_000., range: 4.65,
            inner_angle: 0.33, outer_angle: 1.02, shadows_enabled: true, shadow_bias: 0.002,
        },
        fill_lights: &[
            Fill { local_pos: Vec3::new(1.14,1.98,-0.82), color: COOL, intensity: 13_500., range: 3.85 },
            Fill { local_pos: Vec3::new(-1.64,2.06,-0.52), color: COOL, intensity: 10_400., range: 2.90 },
        ],
    },
    RoomLightingProfile {
        room: Room3d::Office,
        ambient_color: COOL, ambient_brightness: 335.,
        table_focus_offset: Vec3::ZERO, clear_color: Color::srgb_u8(41,43,42),
        key_spot: KeySpot {
            local_pos: Vec3::new(-0.57,2.56,1.32), look_at: Vec3::new(0.,0.88,-0.22),
            color: WARM, intensity: 115_000., range: 4.85,
            inner_angle: 0.35, outer_angle: 1.02, shadows_enabled: true, shadow_bias: 0.0025,
        },
        fill_lights: &[
            Fill { local_pos: Vec3::new(1.36,1.97,0.12), color: COOL, intensity: 12_500., range: 3.36 },
        ],
    },
];

fn profile(room: Room3d) -> &'static RoomLightingProfile {
    PROFILES.iter().find(|p| p.room == room).expect("missing room lighting profile")
}

#[derive(Resource)]
pub(super) struct RoomLightRig {
    room: Option<Room3d>,
    lamp: bool,
    key: Entity,
    fill: [Entity;2],
}

impl RoomLightRig {
    pub fn spawn(commands: &mut Commands) -> Self {
        Self { room: None, lamp: false, key: commands.spawn_empty().id(),
            fill: std::array::from_fn(|_| commands.spawn_empty().id()) }
    }
}

// One set of emitters for the whole clinic. A hidden room has no light components.
#[expect(clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn sync_room_lighting(mut commands: Commands, rooms: Res<Rooms>, mut rig: ResMut<RoomLightRig>,
    hub:Res<super::clinic_hub::ClinicState>,
    walker:Query<&Transform,With<super::clinic_fps::FirstPersonController>>,
    mut view: Single<(&mut AmbientLight,&mut Camera),(With<Camera3d>,With<OpCamera>)>) {
    // Entering a treatment bay already selects its actual station light rig.
    let zone=rooms.current.map(|room| {
        if room==Room3d::ClinicHub && let Ok(t)=walker.single() {
            let p=t.translation;
            if (-2.886..3.08).contains(&p.z) {
                if (-2.4162..2.65).contains(&p.x){return Room3d::Op;}
                if (-9.0..-2.60).contains(&p.x){return Room3d::Exam;}
            }
        }
        room
    });
    let lamp=zone==Some(Room3d::Op) && crate::economy::ClinicPropAnchor::Lamp.owned(hub.owned());
    if rig.room == zone && rig.lamp==lamp { return; }
    rig.lamp=lamp;
    rig.room = zone;
    let Some(room) = rig.room else {
        commands.entity(rig.key).remove::<SpotLight>();
        for id in rig.fill { commands.entity(id).remove::<PointLight>(); }
        return;
    };
    let p = profile(room);
    let parent = rooms.get(room).root;
    view.0.color = p.ambient_color;
    view.0.brightness = p.ambient_brightness;
    view.1.clear_color = ClearColorConfig::Custom(p.clear_color);
    let key = &p.key_spot;
    commands.entity(rig.key).insert((ChildOf(parent), SpotLight {
        color: key.color, intensity: key.intensity, range: key.range,
        shadow_maps_enabled: key.shadows_enabled, shadow_depth_bias: key.shadow_bias,
        shadow_normal_bias: 1.2, inner_angle: key.inner_angle, outer_angle: key.outer_angle,
        ..default()
    }, Transform::from_translation(key.local_pos+p.table_focus_offset)
        .looking_at(key.look_at+p.table_focus_offset, Dir3::Y)));
    for (i,id) in rig.fill.into_iter().enumerate() {
        let Some(f) = p.fill_lights.get(i) else {
            commands.entity(id).remove::<PointLight>();
            continue;
        };
        // The acquired lamp redirects the existing non-shadow bay bounce.
        let (pos,intensity)=if lamp && i==0 {(Vec3::new(-1.33,1.95,-0.334),21_500.)}
            else {(f.local_pos,f.intensity)};
        commands.entity(id).insert((ChildOf(parent), PointLight {
            color: f.color, intensity, range: f.range, shadow_maps_enabled: false,
            ..default()
        }, Transform::from_translation(pos)));
    }
}

// The close field has baked contact shading. Avoid rendering an off-camera
// room shadow pass while only this small, non-receiving surface is visible.
pub(super) fn field_shadows(
    lights: Res<RoomLightRig>,
    rig: Res<super::Rig>,
    work: Res<super::Workspace>,
    mut keys: Query<&mut SpotLight>,
) {
    let Some(room) = lights.room else {
        return;
    };
    let close = room == Room3d::Op
        && rig.station == super::Station::Patient
        && rig.locked()
        && (rig.zoom > 0.88 || work.case.plan.focused());
    let enabled = profile(room).key_spot.shadows_enabled && !close;
    if let Ok(mut key) = keys.get_mut(lights.key)
        && key.shadow_maps_enabled != enabled
    {
        key.shadow_maps_enabled = enabled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_key_and_bounded_fills_in_each_room() {
        for room in [Room3d::Office,Room3d::Exam,Room3d::Op,Room3d::ClinicHub] {
            let p = profile(room);
            assert_eq!(PROFILES.iter().filter(|p| p.room==room).count(),1);
            let k = &p.key_spot;
            assert!(k.shadows_enabled && k.outer_angle > k.inner_angle);
            assert!(k.local_pos.distance(k.look_at) < k.range);
            assert!((1..=2).contains(&p.fill_lights.len()));
        }
    }
}
