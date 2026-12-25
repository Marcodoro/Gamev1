//! Startup batches for the building's condition. The ledger is read-only here.
#[path = "clinic_wear.rs"]
pub(super) mod wear;
use wear::DecayElement;

use super::{
    Workspace,
    clinic_architecture::{Batch, CLAY, LINEN, OAK, OCHRE, OLIVE, TAPE, TEAL, TRIM},
    clinic_world::{self as world, Bounds},
    hospital_doors::{HospitalDoors, PORTALS, POSTED_LEAF, STREET},
    office_assets, style,
};
use crate::{Clinic, economy::Survival};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

const WORN: u8 = 1;
const FINAL_NOTICE: u8 = 2;

// SCALABILITY (Upgrades & Night Clock-Off): read a paid repair from the
// upgrade registry here. Day-end settlement remains the sole ledger writer.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ClinicConditionState {
    pub decay_level: u8,
    pub overdue_notices_visible: bool,
    pub repaired_windows: bool,
}
impl ClinicConditionState {
    fn read(day: i32, account: &Survival) -> Self {
        let late = account.arrears > 0 || account.rent_overdue_warnings > 0;
        // The first occupant inherited the previous tenant's paperwork.
        // This opening gag never adds a cent to the balance.
        let inherited = day <= 1 && account.ledger.rent_paid == 0 && !account.ledger.closed;
        Self {
            decay_level: if late { FINAL_NOTICE } else { WORN },
            overdue_notices_visible: late || inherited,
            repaired_windows: false,
        }
    }

    fn shows(self, layer: Detail, leaf_clear: bool) -> bool {
        match layer {
            Detail::Wear => self.decay_level >= WORN && !self.repaired_windows,
            Detail::Structure => self.decay_level >= WORN,
            Detail::Review => true,
            Detail::Bills => self.overdue_notices_visible,
            Detail::Door => self.overdue_notices_visible && leaf_clear,
            Detail::Final => self.decay_level >= FINAL_NOTICE,
        }
    }
}

#[derive(Component, Clone, Copy)]
pub(super) enum Detail {
    Wear,
    Structure,
    Review,
    Bills,
    Door,
    Final,
}

#[derive(Component)]
pub(super) struct Fluorescent {
    lit: Handle<StandardMaterial>,
    dim: Handle<StandardMaterial>,
}

fn weak_contact(seconds: f32) -> bool {
    // A soft double sag in one diffuser only. No flash or room light change.
    let phase = seconds % 8.67;
    (2.01..2.14).contains(&phase) || (2.43..2.51).contains(&phase)
}

pub(super) fn flicker(
    time: Res<Time>,
    mut fixtures: Query<(&Fluorescent, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let dim = weak_contact(time.elapsed_secs());
    for (tube, mut surface) in &mut fixtures {
        let next = if dim { &tube.dim } else { &tube.lit };
        if surface.0 != *next {
            surface.0 = next.clone();
        }
    }
}

fn clear_of_pocket(travel: f32) -> bool {
    let portal = PORTALS[STREET];
    portal.panel(POSTED_LEAF, travel).min.x > portal.opening().min.x + 0.024
}

pub(super) fn sync(
    clinic: Res<Clinic>,
    work: Res<Workspace>,
    doors: Res<HospitalDoors>,
    mut state: ResMut<ClinicConditionState>,
    mut was_clear: Local<Option<bool>>,
    repairs: Query<(), Changed<DecayElement>>,
    mut layers: Query<(&Detail, Option<&DecayElement>, &mut Visibility)>,
) {
    let c = work.career(&clinic.game);
    let next = ClinicConditionState::read(c.day, &c.survival);
    let clear = clear_of_pocket(doors.amount(STREET));
    if *state == next && *was_clear == Some(clear) && repairs.is_empty() {
        return;
    }
    state.set_if_neq(next);
    *was_clear = Some(clear);
    for (&layer, wear, mut visible) in &mut layers {
        visible.set_if_neq(
            if next.shows(layer, clear) && !wear.is_some_and(|e| e.repaired) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        );
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let finish = materials.add(StandardMaterial {
        perceptual_roughness: style::MATTE,
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    for element in wear::registry() {
        let mut b = Batch::default();
        element.build(&mut b);
        let site = commands
            .spawn((
                ChildOf(parent),
                element.name(),
                element.layer(),
                element,
                b.finish(meshes),
                MeshMaterial3d(finish.clone()),
                Transform::IDENTITY,
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
            ))
            .id();
        if let Some(tube) = element.live_tube() {
            let mut face = |base_color| {
                materials.add(StandardMaterial {
                    base_color,
                    unlit: true,
                    ..default()
                })
            };
            let lit = face(Color::srgb_u8(253, 249, 242));
            let dim = face(Color::srgb_u8(203, 205, 198));
            commands.spawn((
                ChildOf(site),
                Detail::Structure,
                tube.finish(meshes),
                MeshMaterial3d(lit.clone()),
                Fluorescent { lit, dim },
                bevy::light::NotShadowCaster,
            ));
        }
    }
    for layer in [Detail::Review, Detail::Bills, Detail::Final] {
        let mut b = Batch::default();
        match layer {
            Detail::Review => {
                review(&mut b);
                folders(&mut b, false);
            }
            Detail::Bills => folders(&mut b, true),
            Detail::Final => final_notice(&mut b),
            Detail::Wear | Detail::Structure | Detail::Door => unreachable!(),
        }
        commands.spawn((
            ChildOf(parent),
            layer,
            b.finish(meshes),
            MeshMaterial3d(finish.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
    }
}

// Child of the inside leaf, on its exposed side. Remove the whole card
// before its carrier enters the pocket, even during a close reversal.
pub(super) fn post_demand(
    commands: &mut Commands,
    leaf: Entity,
    meshes: &mut Assets<Mesh>,
    finish: Handle<StandardMaterial>,
) {
    let mut b = Batch::default();
    demand(&mut b);
    commands.spawn((
        ChildOf(leaf),
        Detail::Door,
        b.finish(meshes),
        MeshMaterial3d(finish),
        Transform::IDENTITY,
        Visibility::Hidden,
        bevy::light::NotShadowCaster,
    ));
}

fn demand(m: &mut Batch) {
    m.place(
        vec3(0., 0.428, -0.021),
        Quat::from_rotation_y(PI) * Quat::from_rotation_z(-0.122),
        |m| {
            paper(m, 0.378, 0.294, "OVERDUE", 0.012, CLAY);
        },
    );
}

fn paper(m: &mut Batch, w: f32, h: f32, title: &str, pitch: f32, ink: Color) {
    // Top surface plus raised print. The ruled lines and the masking strip
    // are disjoint regions, so none of the paper's ink has a second owner.
    m.block(
        Vec3::Z * 0.012,
        vec3(w, h, 0.024),
        Color::srgb_u8(231, 218, 187),
    );
    m.stencil(vec3(0., 0.13 * h, 0.046), pitch, title, ink);
    // A broad two-piece rubber-stamp impression, legible at 360p even
    // before the smaller print resolves. Same print plane, separate footprint.
    for (bottom, top) in [(-0.385, -0.305), (-0.258, -0.068)] {
        let p = |x, y| vec3(w * x, h * y, 0.046);
        m.quad(
            [p(0.26, bottom), p(0.34, bottom), p(0.34, top), p(0.26, top)],
            CLAY,
        );
    }
    for (n, width) in [0.55, 0.38].into_iter().enumerate() {
        m.block(
            vec3(
                (width - 0.715) * w * 0.5,
                -h * (0.154 + n as f32 * 0.127),
                0.035,
            ),
            vec3(width * w, 0.023, 0.022),
            TRIM,
        );
    }
    m.block(
        vec3(0., h * 0.437, 0.035),
        vec3(w * 0.237, 0.042, 0.022),
        OCHRE,
    );
}

fn review(m: &mut Batch) {
    // On the inside of the ledger window, beside the suspended rent placard.
    let window = world::WINDOWS[2];
    let p = vec3(
        window.max.x - 0.56,
        window.max.y - 0.331,
        window.center().z - 0.026,
    );
    m.place(
        p,
        Quat::from_rotation_y(PI) * Quat::from_rotation_z(0.055),
        |m| {
            paper(m, 0.849, 0.402, "HEALTH REVIEW", 0.014, TEAL);
        },
    );
    // Northwest Office corkboard. Clear of its tray and the three pinned slips.
    m.place(
        office_assets::ORIGIN + vec3(1.838, 1.548, 0.070),
        Quat::from_rotation_z(-0.047),
        |m| {
            paper(m, 0.415, 0.275, "HEALTH REVIEW", 0.007, TEAL);
        },
    );
}

fn final_notice(m: &mut Batch) {
    // A red demand goes up on the wall between the ledger window and the exit.
    m.place(
        vec3(-4.286, 1.681, 9.16),
        Quat::from_rotation_y(PI) * Quat::from_rotation_z(-0.079),
        |m| {
            m.block(Vec3::Z * 0.012, vec3(1.014, 0.525, 0.024), CLAY);
            m.place(Vec3::Z * 0.024, Quat::IDENTITY, |m| {
                paper(m, 0.935, 0.454, "FINAL NOTICE", 0.017, CLAY)
            });
        },
    );
}

// The office paperwork is free cargo. Only the reception pile is built here.
const FILES: [(Vec3, f32); 1] = [(Vec3::new(-8.92, 1., 5.39), FRAC_PI_2)];
fn folders(m: &mut Batch, bills: bool) {
    for (origin, yaw) in FILES {
        m.place(origin, Quat::from_rotation_y(yaw), |m| {
            if bills {
                for (i, col) in [LINEN, TAPE, LINEN].into_iter().enumerate() {
                    let angle = [-0.129, 0.054, -0.047][i];
                    m.place(
                        Vec3::Y * (0.09 + i as f32 * 0.027),
                        Quat::from_rotation_y(angle),
                        |m| {
                            m.block(Vec3::Y * 0.0135, vec3(0.303, 0.027, 0.246), col);
                            if i == 2 {
                                m.place(Vec3::Y * 0.049, Quat::from_rotation_x(-FRAC_PI_2), |m| {
                                    m.stencil(Vec3::ZERO, 0.0105, "UNPAID", CLAY);
                                });
                            }
                        },
                    );
                }
            } else {
                for (i, col) in [OLIVE, OAK].into_iter().enumerate() {
                    m.place(
                        Vec3::Y * (i as f32 * 0.045),
                        Quat::from_rotation_y([0.088, -0.13][i]),
                        |m| {
                            m.pad(Vec3::Y * 0.0225, vec3(0.347, 0.045, 0.303), 0.018, col);
                            m.block(vec3(0.058, 0.0225, 0.164), vec3(0.123, 0.034, 0.025), TAPE);
                        },
                    );
                }
            }
        });
    }
}

#[derive(Clone, Copy)]
struct Patch {
    pane: Bounds,
    yaw: f32,
    rise: f32,
    split: f32,
}

// Local +Z points into the yard. Office panes never participate in a repair.
const REPAIRS: [Patch; 2] = [
    Patch {
        pane: world::WINDOWS[3],
        yaw: 0.,
        rise: 0.672,
        split: 0.52,
    },
    Patch {
        pane: world::WINDOWS[4],
        yaw: -FRAC_PI_2,
        rise: -0.587,
        split: -0.40,
    },
];

impl Patch {
    fn build(self, m: &mut Batch) {
        let size = self.pane.size();
        let width = size.x.max(size.z);
        m.place(self.pane.center(), Quat::from_rotation_y(self.yaw), |m| {
            // A continuous broken contour. Adjacent ribbon segments share their
            // end edges; there are no intersecting rods at the turns.
            let points = [
                (-0.109, -0.496),
                (0.019, -0.265),
                (-0.051, -0.183),
                (0.124, 0.042),
                (0.069, 0.183),
                (0.122, 0.258),
                (-0.061, 0.489),
            ];
            let corner = |(x, y): (f32, f32)| vec3(self.split + x, y, 0.024);
            let edge = Vec3::X * 0.012;
            for pair in points.windows(2) {
                let a = corner(pair[0]);
                let b = corner(pair[1]);
                m.quad([a - edge, a + edge, b + edge, b - edge], style::COTTON);
            }
            for (p, angle) in [(corner(points[1]), 0.294), (corner(points[5]), -0.218)] {
                m.place(p.with_z(0.060), Quat::from_rotation_z(angle), |m| {
                    m.block(Vec3::ZERO, vec3(0.307, 0.067, 0.024), TAPE);
                });
            }

            // Seat the plank directly on the two outside jambs. The joint is
            // flush on the casing and 26 mm proud of the surrounding wall.
            let run = width + 0.175;
            let length = run.hypot(self.rise);
            m.place(
                Vec3::Z * 0.106,
                Quat::from_rotation_z(self.rise.atan2(run)),
                |m| {
                    for (y, rise, c) in [
                        (-0.061, 0.034, OAK),
                        (0.017, 0.122, Color::srgb_u8(158, 118, 84)),
                    ] {
                        m.block(vec3(0., y, 0.021), vec3(length, rise, 0.042), c);
                    }
                    for sign in [-1., 1.] {
                        let bolt = vec3(sign * (length * 0.5 - 0.058), 0.006, 0.042);
                        m.pipe(bolt, bolt + Vec3::Z * 0.023, 0.021, TRIM);
                    }
                },
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn vertices(build: impl FnOnce(&mut Batch)) -> Vec<Vec3> {
        let mut m = Batch::default();
        build(&mut m);
        let mesh = m.into_mesh();
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .iter()
            .copied()
            .map(Vec3::from)
            .collect()
    }

    #[test]
    fn waiting_tube_is_a_single_replaceable_diffuser_with_a_brief_dip() {
        assert_eq!(wear::registry().filter_map(|s| s.live_tube()).count(), 1);
        assert!(!weak_contact(0.));
        assert!(weak_contact(2.07));
        assert!(!weak_contact(2.30));
        assert!(weak_contact(2.48));
        assert!(!weak_contact(2.68));
    }

    #[test]
    fn repair_sites_have_stable_unique_ids_and_keep_routes_and_sightlines_clear() {
        let protected = [
            world::SECRET_RACK,
            world::OBSERVATION,
            world::area(-2.87, 4.12, 3.55, 6.37, 0.80, 2.15), // seats to office
            world::area(-1.20, 0.90, 9.62, 11.32, 0., 2.30),  // delivery
            world::area(-6.98, -4.62, -2.55, 2.68, 0., 2.73), // exam station camera
        ];
        let mut ids = std::collections::HashSet::new();
        for site in wear::registry() {
            assert!(!site.id.is_empty() && ids.insert(site.id), "{}", site.id);
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for v in vertices(|m| {
                site.build(m);
                m.assert_separated();
            }) {
                assert!(v.is_finite(), "{}", site.id);
                min = min.min(v);
                max = max.max(v);
            }
            assert!(min.is_finite() && max.is_finite() && (max - min).length() > 0.02);
            for space in protected.into_iter().chain(PORTALS.map(|p| p.opening())) {
                let gap = (space.min - max).max(min - space.max).max_element();
                assert!(gap >= 0.02, "{} intrudes on {space:?}", site.id);
            }
        }
    }

    #[test]
    fn rent_and_new_game_change_only_the_expected_layers() {
        let mut account = Survival::default();
        let initial = ClinicConditionState::read(1, &account);
        assert!(initial.shows(Detail::Door, true) && initial.shows(Detail::Bills, true));
        assert!(!initial.shows(Detail::Final, true));
        account.ledger.closed = true;
        account.ledger.rent_paid = 43;
        account.arrears = 17;
        account.rent_overdue_warnings = 1;
        let late = ClinicConditionState::read(1, &account);
        assert!(late.shows(Detail::Final, true));
        account.ledger = default();
        assert_eq!(late, ClinicConditionState::read(2, &account));
        account.arrears = 0;
        assert!(ClinicConditionState::read(2, &account).shows(Detail::Final, true));
        account.rent_overdue_warnings = 0;
        account.ledger.closed = true;
        account.ledger.rent_paid = 88;
        let paid = ClinicConditionState::read(2, &account);
        assert_eq!(paid, ClinicConditionState::read(1, &account));
        assert_eq!(paid, ClinicConditionState::read(3, &Survival::default()));
        for layer in [Detail::Door, Detail::Final, Detail::Bills] {
            assert!(!paid.shows(layer, true));
        }
        assert!(paid.shows(Detail::Review, true) && paid.shows(Detail::Wear, true));
        let repaired = ClinicConditionState {
            repaired_windows: true,
            ..paid
        };
        assert!(!repaired.shows(Detail::Wear, true));
        assert_eq!(initial, ClinicConditionState::read(1, &Survival::default()));
    }

    #[test]
    fn actual_plank_and_tape_vertices_clear_both_panes_and_seat_on_trim() {
        let depths = [0.024, 0.048, 0.072, 0.106, 0.148, 0.171];
        assert!(depths.windows(2).all(|p| p[1] - p[0] >= 0.020));
        for patch in REPAIRS {
            let w = patch.pane;
            let turn = Quat::from_rotation_y(-patch.yaw);
            let half = w.size().x.max(w.size().z) * 0.5;
            let mut found = [false; 6];
            let mut ends = [false; 2];
            for v in vertices(|m| patch.build(m)) {
                assert!(v.x < world::OBSERVATION.min.x - 0.35);
                let p = turn * (v - w.center());
                assert!(p.y.abs() <= w.size().y * 0.5 - 0.020);
                let index = depths.iter().position(|&z| (p.z - z).abs() < 1e-5).unwrap();
                found[index] = true;
                if index < 3 {
                    assert!(p.x.abs() <= half - 0.020);
                }
                if index == 3 && p.x.abs() >= half + 0.064 {
                    ends[usize::from(p.x > 0.)] = true;
                }
            }
            assert!(ends.into_iter().all(|n| n) && found.into_iter().all(|n| n));
        }
    }

    #[test]
    fn notice_surfaces_clear_glass_cork_and_front_wall() {
        let glass = world::WINDOWS[2].center().z;
        for v in vertices(review) {
            let depth = if v.x < 0. {
                glass - v.z
            } else {
                v.z - office_assets::ORIGIN.z - 0.070
            };
            if v.x < 0. {
                assert!(depth >= 0.02);
            } else {
                assert!(depth.abs() < 1e-5 || depth >= 0.02);
            }
        }
        for v in vertices(final_notice) {
            let depth = PORTALS[STREET].opening().min.z - v.z;
            assert!(depth.abs() < 1e-5 || depth >= 0.02);
        }
    }

    #[test]
    fn moving_notice_fits_the_leaf_and_disappears_before_the_jamb() {
        let portal = PORTALS[STREET];
        let verts = vertices(demand);
        let opening = portal.opening();
        let condition = ClinicConditionState::read(1, &default());
        assert!(clear_of_pocket(0.) && !clear_of_pocket(1.));
        for i in 0..=100 {
            let amount = i as f32 / 100.;
            if !condition.shows(Detail::Door, clear_of_pocket(amount)) {
                continue;
            }
            let leaf = portal.panel(POSTED_LEAF, amount);
            for &local in &verts {
                let p = local + leaf.center();
                assert!(local.x.abs() < leaf.size().x * 0.5 - 0.020);
                let depth = -local.z - 0.021;
                assert!(depth.abs() < 1e-5 || depth >= 0.02);
                assert!(p.x > opening.min.x + 0.02 && p.x < opening.max.x - 0.02);
                assert!(p.y > opening.min.y && p.y < opening.max.y);
            }
        }
    }

    #[test]
    fn registration_pile_rests_on_the_reception_counter() {
        for bills in [false, true] {
            let mut min = [f32::INFINITY; FILES.len()];
            for p in vertices(|m| folders(m, bills)) {
                let i = 0;
                let d = p - FILES[i].0;
                assert!(d.x.abs() < 0.207 && d.z.abs() < 0.207);
                min[i] = min[i].min(d.y);
            }
            for y in min {
                assert!((y - if bills { 0.09 } else { 0. }).abs() < 1e-5);
            }
        }
    }
}
