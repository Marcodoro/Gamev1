//! OPSaalEXPUPDATED, Blender Y-up export. Metres after rotation into table space.
//! +X runs head to foot, +Z faces the open side. Measured from transformed vertices.
use super::physics::Surface;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub const UNIT: f32 = 0.30;
pub const FLOOR: f32 = 0.0912;
pub const ORIGIN: Vec3 = Vec3::new(3.93154, FLOOR, -0.45605);
pub const PLAN_YAW: f32 = -FRAC_PI_2;
pub const TABLE_YAW: f32 = FRAC_PI_2; // Cube.003/.004 are the split foot pads.
pub const PAD_TOP: f32 = (3.3734 - FLOOR) * UNIT;
pub const PAD_HALF: Vec2 = Vec2::new(3.75175 * UNIT, UNIT);
// Cube pedestal in the +X foot orientation. Its centre sits toward the feet.
pub const PLINTH: Vec3 = Vec3::new(0.1394, 0., -0.0021);
pub const PLINTH_HALF: Vec3 = Vec3::new(0.2675, 0.365, 0.2701);
pub const LEFT: f32 = -2.4162;
pub const RIGHT: f32 = 2.6458;
pub const BACK: f32 = -2.886;
pub const FRONT: f32 = 2.318;
pub const CEILING: f32 = (8.548 - FLOOR) * UNIT;
pub const PREP: Surface = Surface {
    // Centre of Cube.028, slid along the open aisle for the pull-out drawer.
    top: Vec3::new(-1.28, (3.0551 - FLOOR) * UNIT, 1.04),
    half: Vec2::new(0.333, 0.300),
    yaw: 0.,
};
pub const TRAY: Surface = Surface {
    top: Vec3::new(PREP.top.x - 0.154, PREP.top.y + 0.012, PREP.top.z + 0.052),
    half: Vec2::new(0.151, 0.210),
    yaw: 0.,
};
pub const STOOL: Vec3 = Vec3::new(0.62, 0., 0.92);
pub const CART: Vec3 = Vec3::new(1.76, 0., -0.47);
pub const CART_YAW: f32 = -0.31;
pub const CART_PIVOT: Vec3 = Vec3::new(3.102, 0.08546, -5.43862);
pub const STOOL_PIVOT: Vec3 = Vec3::new(7., 0.10019, -1.6625);
pub const FRAME_PIVOT: Vec3 = Vec3::new(9.524, 0.072, 2.237);
pub const VIEWER_PIVOT: Vec3 = Vec3::new(-5.1215, 4.2523, 3.1793);
pub const STAND: Vec3 = Vec3::new(0.815, 0., -2.445);
pub const XRAY: Vec3 = Vec3::new(-1.25, 1.57, BACK + 0.184);
pub const FILM: Vec2 = Vec2::new(0.96, 0.72);
pub const LCD: Vec2 = Vec2::new(0.94, 0.294);
pub const MONITOR_LOCAL: Vec3 = Vec3::new(0., (3.8994 - CART_PIVOT.y) * UNIT, 0.062);
pub fn monitor() -> Vec3 {
    CART + Quat::from_rotation_y(CART_YAW) * MONITOR_LOCAL
}
pub const HEADS: [Vec3; 2] = [
    Vec3::new(-0.306, 1.945, 0.142),
    Vec3::new(0.530, 1.945, 0.142),
];
pub const KEY: Vec3 = Vec3::new(HEADS[0].x, HEADS[0].y - 0.025, HEADS[0].z);
pub const FILL: [Vec3; 2] = [Vec3::new(-1.30, 1.96, 1.32), Vec3::new(1.23, 2.02, -0.78)];
pub const OVERVIEW: (Vec3, Vec3, f32) = (Vec3::new(0., 2.12, 2.74), Vec3::new(0., 1.01, 0.), 59.);
pub const PATIENT: (Vec3, Vec3, f32) = (Vec3::new(0.026, 1.944, 0.32), Vec3::new(0.026, 1.105, 0.), 84.);
pub const PREP_EYE: Vec3 = Vec3::new(-0.28, 1.08, 0.79);
pub const PREP_TARGET: Vec3 = Vec3::new(-0.20, 0., 0.012);

pub const PREP_FOV: f32 = 38.;
pub const FILM_VIEW: (Vec3, Vec3, f32) = (Vec3::new(XRAY.x, XRAY.y, XRAY.z + 1.36), XRAY, 40.);
pub fn monitor_view() -> (Vec3, Vec3, f32) {
    (
        monitor() + Quat::from_rotation_y(CART_YAW) * Vec3::Z * 1.16,
        monitor(),
        32.,
    )
}

pub fn station_bounds(pad: Aabb3d) -> [(super::camera::Station, Aabb3d); 4] {
    use super::camera::Station;
    [
        (
            Station::PrepTable,
            Aabb3d::new(
                PREP.top - Vec3::Y * 0.37,
                vec3(PREP.half.x + 0.03, 0.42, PREP.half.y + 0.03),
            ),
        ),
        (Station::Patient, pad),
        (
            Station::Diagnostics,
            Aabb3d::new(XRAY, vec3(FILM.x * 0.5 + 0.04, FILM.y * 0.5 + 0.04, 0.04)),
        ),
        // Include the cart controls below the tilted panel.
        (
            Station::Monitor,
            Aabb3d::new(
                monitor() - Vec3::Y * 0.22,
                vec3(LCD.x * 0.5 + 0.06, 0.42, 0.23),
            ),
        ),
    ]
}

// Half extents of the skirting, foreground boundary, prep legs and cart plinth.
pub const OBSTACLES: &[(f32, f32, f32, f32)] = &[
    (0., BACK - 0.05, 2.8, 0.05),
    (0., FRONT + 0.05, 2.8, 0.05),
    (LEFT - 0.05, 0., 0.05, 3.),
    (RIGHT + 0.05, 0., 0.05, 3.),
    (PREP.top.x, PREP.top.z, PREP.half.x, PREP.half.y),
    (-2.01,1.04,0.36,0.29), // storage box below drawer travel
    (CART.x, CART.z, 0.44, 0.24),
    (STAND.x, STAND.z, 0.31, 0.30),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stations_clear_the_export_and_lamp_heads() {
        let surface = super::super::scene::TablePlacement::default().surface();
        assert!((surface.top.y - 0.98466).abs() < 0.0001);
        assert!((surface.half.x * 2. - 2.25105).abs() < 0.0001);
        assert_eq!(surface.half.y, 0.30);
        assert!(PLINTH.x > 0. && (PLINTH.xz().abs() + PLINTH_HALF.xz()).cmplt(PAD_HALF).all());
        for p in [
            PREP.top,
            TRAY.top,
            XRAY,
            monitor(),
            STOOL,
            PATIENT.0,
            PREP.top + PREP_EYE,
        ] {
            assert!(p.x > LEFT && p.x < RIGHT && p.z > BACK && p.z < FRONT && p.y < CEILING);
        }
        assert!(
            ((TRAY.top - PREP.top).xz().abs() + TRAY.half)
                .cmple(PREP.half)
                .all()
        );
        assert!(PATIENT.0.y < HEADS[0].y && KEY.y < HEADS[0].y);
    }
}
