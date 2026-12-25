use super::super::{OpCamera, Rig, Room3d, clinic_fps};
use super::*;
use bevy_rapier3d::rapier::prelude::RigidBodyType;

fn scene() -> App {
    let mut app = App::new();
    let mut rig = Rig::default();
    rig.enter(Room3d::ClinicHub);
    app.insert_resource(rig)
        .insert_resource(Mode {
            active: true,
            loaded: true,
            ..default()
        })
        .init_resource::<Time>()
        .init_resource::<HospitalDoors>()
        .init_resource::<ClinicState>()
        .init_resource::<dev::Panel>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<LocalView>()
        .add_systems(PreUpdate, clinic_fps::cursor)
        .add_systems(Update, (prepare, simulate).chain());
    let w = app.world_mut();
    w.spawn(Window {
        focused: true,
        ..default()
    });
    let parent = w.spawn_empty().id();
    spawn(&mut w.commands(), parent, &mut default(), &mut default());
    clinic_fps::spawn(&mut w.commands());
    let eye = vec3(-0.80, 1.5, 11.42);
    w.spawn((Camera2d, OpCamera));
    w.spawn((
        Camera3d::default(),
        OpCamera,
        Transform::from_translation(eye).looking_at(delivery(0), Vec3::Y),
    ));
    w.flush();
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(1. / 60.));
    aim(
        w,
        Transform::from_translation(eye).looking_at(delivery(0), Vec3::Y),
    );
    for _ in 0..15 {
        app.update();
    }
    app
}

fn aim(w: &mut World, pose: Transform) {
    w.query::<&mut FirstPersonController>()
        .single_mut(w)
        .unwrap()
        .roam_pose = pose;
}

fn tick(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

fn state(app: &App) -> &CarryState {
    app.world().resource::<CarryState>()
}

#[test]
fn classification_and_valid_spawns() {
    for p in [
        CARTON_SPAWN,
        world::STORAGE.center(),
        world::SECRET_RACK.center(),
    ] {
        assert!(world::is_inside_secret_room(p));
    }
    for p in [
        world::SPAWN,
        world::PC,
        delivery(0),
        doors::PORTALS[doors::STORAGE].center,
        vec3(4.91, 3.2, 11.),
    ] {
        assert!(!world::is_inside_secret_room(p));
    }
    let app = scene();
    let s = state(&app);
    let qty = |p: Parcel| {
        app.world()
            .get::<SupplyCrateData>(p.entity)
            .map(|s| (s.sku, s.doses))
    };
    assert_eq!(qty(s.items[0]), Some((Supply::Sed, 4)));
    assert_eq!(qty(s.items[PER_KIND]), Some((Supply::Coag, 4)));
    assert_eq!(qty(s.items[CAP - 1]), None);
    assert!(
        !app.world()
            .get::<CarryableProp>(s.items[CAP - 1].entity)
            .unwrap()
            .can_rack_on_shelf
    );
    assert!(matches!(s.prompt, Prompt::Grab("SED-X CRATE", Some(4))));
    assert!(physics::PROP_GROUPS.test(physics::PROP_GROUPS));
    assert!(!world::WALKER.test(physics::PROP_GROUPS));
    assert!(!physics::PROP_GROUPS.test(world::WALKER));
}

fn key(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
}

#[test]
fn f_drop_rmb_toss_and_focus_loss_are_exclusive_to_roam() {
    for op in 0..5 {
        let mut app = scene();
        let body = state(&app).items[0].body;
        key(&mut app, KeyCode::KeyF);
        assert_eq!(state(&app).held, Some(0));
        for _ in 0..22 {
            app.update();
        }
        assert!(state(&app).sim.body(body).translation().y > 0.75);
        match op {
            0 => {
                key(&mut app, KeyCode::KeyF);
                assert!(matches!(
                    state(&app).items[0].state,
                    PropCarryState::Releasing {
                        kind: Release::Drop,
                        ..
                    }
                ));
                tick(&mut app, 4);
                assert!(state(&app).sim.body(body).linvel().length() < 0.4);
            }
            1 => {
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(MouseButton::Right);
                app.update();
                assert!(matches!(
                    state(&app).items[0].state,
                    PropCarryState::Releasing {
                        kind: Release::Toss,
                        ..
                    }
                ));
                tick(&mut app, 4);
                let b = state(&app).sim.body(body);
                assert!(b.linvel().z < -3.4 && b.angvel().length() < 2.5);
            }
            2 => {
                app.world_mut().resource_mut::<Rig>().enter(Room3d::Op);
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(MouseButton::Right);
                app.update();
                assert!(state(&app).sim.body(body).linvel().length() < 2.);
                assert!(
                    app.world()
                        .resource::<ButtonInput<MouseButton>>()
                        .just_pressed(MouseButton::Right)
                );
            }
            3 => {
                let w = app.world_mut();
                w.query::<&mut Window>().single_mut(w).unwrap().focused = false;
                app.update();
            }
            _ => {
                aim(app.world_mut(), Transform::from_xyz(3., 1.5, 11.42));
                app.update();
            }
        }
        assert!(!state(&app).carrying());
        assert_eq!(state(&app).items[0].state, PropCarryState::FreeDynamic);
        assert!(state(&app).sim.body(body).is_dynamic());
        tick(&mut app, 10);
        assert!(app.world().resource::<CarryVisuals>().hands.is_none());
    }
}

#[test]
fn pulling_and_throwing_do_not_cross_the_closed_south_door() {
    let mut world = CargoWorld::new();
    let id = world.parcel(0, 1.4);
    let start = vec3(4.91, 1., 8.42);
    world.place(id, start);
    world.step();
    let toss = |sim: &mut CargoWorld, dir: Vec3| {
        let p = CarryableProp::new(None).profile;
        sim.release(
            id,
            dir * p.toss_speed + Vec3::Y * p.toss_up_boost,
            p.toss_spin,
        );
    };
    assert_eq!(world.pick(start + Vec3::Z * 1.6, Vec3::NEG_Z, None).0, None);
    for _ in 0..100 {
        let goal = Transform::from_translation(start + Vec3::Z * 1.5);
        let pose = world.tuck(id, start, goal, &mut 1., physics::DT).unwrap();
        world.lock(id, pose);
        world.step();
        assert!(world.body(id).translation().z < 9.12);
    }
    world.place(id, start);
    toss(&mut world, Vec3::Z);
    for _ in 0..70 {
        world.step();
        assert!(world.body(id).translation().z < 9.12);
    }
    let mut doors = HospitalDoors::default();
    doors.toggle(doors::STORAGE, start);
    doors.tick(0.65, start);
    world.sync(&doors, default());
    world.place(id, start);
    for _ in 0..70 {
        let goal = Transform::from_translation(start + Vec3::Z * 1.5);
        let pose = world.tuck(id, start, goal, &mut 1., physics::DT).unwrap();
        world.lock(id, pose);
        world.step();
    }
    assert!(world.body(id).translation().z > 9.75);
}

#[test]
fn loose_pile_settles_without_shelves_and_blocks_unsafe_installation() {
    let mut app = scene();
    let mut s = app.world_mut().resource_mut::<CarryState>();
    let pos = world::SECRET_RACK.center().with_y(0.30);
    let a = s.items[0].body;
    let b = s.items[PER_KIND].body;
    s.sim.place(a, pos);
    s.sim.place(b, pos + Vec3::Y * 0.52);
    for _ in 0..300 {
        s.sim.step();
    }
    let lo = s.sim.body(a);
    let hi = s.sim.body(b);
    assert!(lo.is_dynamic() && hi.is_dynamic());
    assert!((lo.translation().y - HALF.y).abs() < 0.015);
    assert!((hi.translation().y - HALF.y * 3.).abs() < 0.025);
    s.shelves(true, world::SPAWN);
    assert!(s.pending && !s.installed);
    s.sim.place(a, delivery(0));
    s.sim.place(b, delivery(1));
    s.shelves(true, world::SPAWN);
    assert!(!s.pending && s.installed);
}

#[test]
fn f9_spawns_toggle_and_new_game_restore_the_pool() {
    let mut app = scene();
    for action in [
        DevAction::SpawnSed,
        DevAction::SpawnCoag,
        DevAction::ToggleShelves,
    ] {
        app.world_mut().resource_mut::<dev::Panel>().carry_request = Some(action);
        app.update();
    }
    let count = |h: &CarryState| {
        h.items
            .iter()
            .filter(|p| h.sim.body(p.body).is_enabled())
            .count()
    };
    assert_eq!(count(state(&app)), 5);
    assert!(state(&app).installed);
    assert_eq!(app.world().resource::<ClinicState>().owned().count(), 0);
    app.world_mut().resource_mut::<Mode>().new_visit();
    app.update();
    let h = state(&app);
    assert_eq!(count(h), 3);
    assert!(!h.installed && !h.carrying() && h.slots.iter().all(|slot| slot.occupied_by.is_none()));
}

#[test]
fn e_racks_and_f_unseats_every_bay() {
    let mut app = scene();
    app.world_mut().resource_mut::<dev::Panel>().carry_request = Some(DevAction::ToggleShelves);
    app.update();
    for index in 0..SLOTS {
        let w = app.world_mut();
        let eye;
        let slot;
        let item;
        {
            let holder = w
                .query_filtered::<Entity, With<FirstPersonController>>()
                .single(w)
                .unwrap();
            let mut s = w.resource_mut::<CarryState>();
            slot = s.slots[index];
            eye = slot.mouth().with_y(1.59) - Vec3::Z * 1.35;

            item = s.items[0];
            s.sim.place(item.body, eye + vec3(0., -0.44, 0.5));
            s.take(0, holder, CarryProfile::package(false));
        }
        aim(
            w,
            Transform::from_translation(eye).looking_at(slot.mouth(), Vec3::Y),
        );
        tick(&mut app, 12);
        assert_eq!(state(&app).aim, Some(index));
        key(&mut app, KeyCode::KeyE);
        assert!(matches!(
            state(&app).items[0].state,
            PropCarryState::RackSlide { .. }
        ));
        for _ in 0..12 {
            app.update();
            let b = state(&app).sim.body(item.body);
            assert!(b.rotation().angle_between(slot.parked().rotation) < 0.10);
        }
        let s = state(&app);
        let b = s.sim.body(item.body);
        assert_eq!(
            s.slots[index].occupied_by,
            Some(item.entity),
            "slot {index} at {:?}",
            b.translation()
        );
        assert_eq!(b.body_type(), RigidBodyType::KinematicPositionBased);
        assert!(b.translation().distance(slot.seat) < 0.001);
        assert_eq!(b.linvel(), Vec3::ZERO);
        assert!(!s.carrying());
        let w = app.world_mut();
        aim(
            w,
            Transform::from_translation(eye).looking_at(slot.seat, Vec3::Y),
        );
        key(&mut app, KeyCode::KeyF);
        let s = state(&app);
        assert!(matches!(
            s.items[0].state,
            PropCarryState::PickupPull {
                from_shelf: true,
                ..
            }
        ));
        assert!(s.slots[index].occupied_by.is_none() && s.carrying());
        for _ in 0..12 {
            app.update();
            let b = state(&app).sim.body(item.body);
            assert!(b.rotation().angle_between(slot.parked().rotation) < 0.10);
        }
        assert!(matches!(
            state(&app).items[0].state,
            PropCarryState::Held { .. }
        ));
        app.world_mut().resource_mut::<CarryState>().release();
    }
}

#[test]
fn packaging_stays_inside_its_collider() {
    for sku in [None, Some(Supply::Coag), Some(Supply::Sed)] {
        let design = art::package(sku);
        design.assert_separated();
        let m = design.into_mesh();
        let points = m
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        for &p in points {
            assert!(
                Vec3::from_array(p)
                    .abs()
                    .cmple(HALF + Vec3::splat(1e-5))
                    .all(),
                "{sku:?} {p:?}"
            );
        }
    }
}

#[test]
fn shift_reset_and_manual_close_respect_the_threshold() {
    let mut app = scene();
    let mut s = app.world_mut().resource_mut::<CarryState>();
    let mut doors = HospitalDoors::default();
    let staff = doors::STORAGE;
    doors.toggle(staff, world::SPAWN);
    doors.tick(0.65, world::SPAWN);
    let id = s.items[0].body;
    s.sim.place(id, doors::PORTALS[staff].center.with_y(0.18));
    doors.toggle(staff, world::SPAWN);
    s.guard_doors(&mut doors);
    assert!(doors.0[staff].open);
    s.reset_clear_doors(&mut doors);
    assert!(doors.0[staff].open && doors.amount(staff) == 1.);
    s.sim.place(id, delivery(0));
    s.reset_clear_doors(&mut doors);
    assert_eq!(doors.amount(staff), 0.);
}

#[test]
fn lofted_carton_cannot_escape_the_yard() {
    let mut sim = CargoWorld::new();
    let id = sim.parcel(0, 0.44);
    sim.place(id, vec3(10., 2.15, 13.));
    sim.step();
    let p = CarryProfile::package(true);
    sim.release(
        id,
        vec3(1., 1., 0.74).normalize() * p.toss_speed + Vec3::Y * p.toss_up_boost,
        p.toss_spin,
    );
    for _ in 0..225 {
        sim.step();
        let p = sim.body(id).translation();
        assert!(
            p.y > 0. && p.x < world::YARD.max.x && p.z < world::YARD.max.z,
            "{p:?}"
        );
    }
}

#[test]
fn far_face_grip_pulls_in_then_enforces_stretch() {
    let mut app = scene();
    let eye = vec3(4.91, 1.65, 9.24);
    let at = state(&app).slots[4].seat;
    let w = app.world_mut();
    let mut doors = w.resource_mut::<HospitalDoors>();
    doors.toggle(doors::STORAGE, world::SPAWN);
    doors.tick(0.65, world::SPAWN);
    let mut s = w.resource_mut::<CarryState>();
    let id = s.items[0].body;
    s.sim.place(id, at);
    aim(w, Transform::from_translation(eye).looking_at(at, Vec3::Y));
    app.update();
    key(&mut app, KeyCode::KeyF);
    tick(&mut app, 11);
    assert!(matches!(
        state(&app).items[0].state,
        PropCarryState::Held { .. }
    ));
    aim(
        app.world_mut(),
        Transform::from_translation(eye + Vec3::X * 4.),
    );
    app.update();
    assert!(!state(&app).carrying());
}

#[test]
fn occupied_volume_denies_insertion_even_without_a_slot_owner() {
    let mut sim = CargoWorld::new();
    let slot = ShelfSlot::new(1);
    let at = slot.mouth() + vec3(0., 0.04, -0.28);
    let loose = sim.parcel(0, 1.4);
    let offered = sim.parcel(1, 1.4);
    sim.place(loose, slot.seat);
    sim.place(offered, at);
    sim.step();
    assert!(!sim.segment_clear(offered, at, Transform::from_translation(slot.seat)));
    assert!(sim.body(offered).is_dynamic());
    sim.place(loose, delivery(0));
    sim.step();
    assert!(sim.segment_clear(offered, at, Transform::from_translation(slot.seat)));
    sim.lock(offered, Transform::from_translation(slot.seat));
    assert_eq!(
        sim.body(offered).body_type(),
        RigidBodyType::KinematicPositionBased
    );
    assert_eq!(sim.body(offered).linvel(), Vec3::ZERO);
}

#[test]
fn signed_yaw_crossing_uses_two_degree_arc() {
    for sign in [1., -1.] {
        let q = |degrees: f32| Quat::from_rotation_y((sign * degrees).to_radians());
        let a = q(179.);
        for b in [q(-179.), -q(-179.)] {
            let error = motion::nearest(a, b) * a.inverse();
            assert!(error.to_scaled_axis().length() < 0.036);
            let mid = mix(
                Transform::from_rotation(a),
                Transform::from_rotation(b),
                0.5,
            );
            assert!(mid.forward().z > 0.99999);
        }
        assert!(
            (motion::wrap(sign * (-358_f32).to_radians()) - sign * 2_f32.to_radians()).abs() < 1e-5
        );
    }
}

#[test]
fn rapid_strafe_turn_and_stance_keep_body_and_both_palms_in_phase() {
    let mut app = scene();
    key(&mut app, KeyCode::KeyF);
    tick(&mut app, 12);
    let p = CarryProfile::package(false);
    let body = state(&app).items[0].body;
    let mut previous = *state(&app).sim.body(body).rotation();
    for frame in 0..180 {
        let sign = if frame < 90 { 1. } else { -1. };
        let rad = if frame % 17 == 0 {
            std::f32::consts::PI
        } else {
            sign * 0.52 * frame as f32
        };
        let q = Quat::from_rotation_y(rad);
        let at = vec3(
            -0.80 + 0.12 * rad.sin(),
            if frame % 40 < 20 { 1.65 } else { 1.05 },
            11.42,
        );
        let w = app.world_mut();
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1. / 165.));
        aim(w, Transform::from_translation(at).with_rotation(q));
        let mut walk = w.query::<&mut PlayerMovementState>().single_mut(w).unwrap();
        walk.velocity = q * Vec3::X * sign * 6.;
        walk.pace = 1.;
        walk.stride = rad;
        walk.grounded = frame % 50 < 40;
        app.update();
        let s = state(&app);
        let pose = s.sim.pose(body);
        let visual = app.world().resource::<CarryVisuals>();
        assert!(
            matches!(s.items[0].state, PropCarryState::Held { .. }),
            "frame {frame}"
        );
        assert!(s.sim.body(body).angvel().length() < 1e-5);
        assert!(pose.rotation.dot(previous) >= -1e-6);
        previous = pose.rotation;
        assert!(pose.rotation.angle_between(q) < 0.082);
        assert!(pose.translation.distance(at + q * p.hold_local_offset) < 0.080);
        let mesh = app.world().get::<Transform>(s.items[0].entity).unwrap();
        assert_eq!(*mesh, pose);
        assert_eq!(visual.weight, 1.);
        for (hand, local) in visual
            .hands
            .unwrap()
            .into_iter()
            .zip([p.left_hand_local, p.right_hand_local])
        {
            assert!(
                hand.translation
                    .distance(pose.transform_point(local.translation))
                    < 1e-5
            );
            assert!(hand.rotation.dot(pose.rotation * local.rotation).abs() > 0.99999);
        }
    }
}

#[test]
fn held_wall_tuck_and_interrupt_leave_a_clear_dynamic_body() {
    let mut app = scene();
    let eye = vec3(4.91, 1.65, 8.35);
    let holder = app
        .world_mut()
        .query_filtered::<Entity, With<FirstPersonController>>()
        .single(app.world())
        .unwrap();
    let mut s = app.world_mut().resource_mut::<CarryState>();
    let body = s.items[0].body;
    s.sim.place(body, eye + vec3(0., -0.42, 0.44));
    s.take(0, holder, CarryProfile::package(false));
    let pose = Transform::from_translation(eye).looking_to(Vec3::Z, Vec3::Y);
    aim(app.world_mut(), pose);
    tick(&mut app, 12);
    for n in 0..20 {
        let at = eye + vec3(0.01 * n as f32, 0., 0.023 * n as f32);
        aim(app.world_mut(), pose.with_translation(at));
        app.update();
        let s = state(&app);
        assert!(s.carrying());
        assert!(s.sim.clear(body, s.sim.pose(body)));
    }
    assert!(state(&app).extension < 0.6);
    app.world_mut().resource_mut::<Rig>().enter(Room3d::Exam);
    app.update();
    let s = state(&app);
    assert!(s.sim.body(body).is_dynamic());
    assert!(s.sim.clear(body, s.sim.pose(body)));
    assert!(app.world().resource::<CarryVisuals>().hands.is_none());
}

#[test]
fn pickup_crossing_pi_keeps_one_continuous_arc() {
    let mut app = scene();
    let w = app.world_mut();
    let holder = w
        .query_filtered::<Entity, With<FirstPersonController>>()
        .single(w)
        .unwrap();
    let eye = vec3(4.91, 1.62, 11.);
    let mut s = w.resource_mut::<CarryState>();
    let body = s.items[0].body;
    s.sim.place(body, eye + vec3(0., -1.42, 1.));
    s.take(0, holder, CarryProfile::package(false));
    let mut last = Quat::IDENTITY;
    for frame in 0..15 {
        let q = Quat::from_rotation_y((177. + frame as f32).to_radians());
        aim(
            app.world_mut(),
            Transform::from_translation(eye).with_rotation(q),
        );
        app.update();
        let now = state(&app).sim.pose(body).rotation;
        assert!(
            now.angle_between(last) < 1.12,
            "turn jumped at frame {frame}"
        );
        last = now;
    }
    assert!(matches!(
        state(&app).items[0].state,
        PropCarryState::Held { .. }
    ));
}

#[test]
fn pile_at_chest_does_not_pin_the_held_box() {
    let mut sim = CargoWorld::new();
    let held = sim.parcel(0, 1.4);
    let loose = sim.parcel(1, 1.4);
    let chest = vec3(4., 0.63, 10.6);
    sim.place(held, chest + Vec3::Z);
    sim.place(loose, chest);
    sim.step();
    let goal = Transform::from_translation(chest + Vec3::NEG_Z * 0.68);
    let at = sim.tuck(held, chest, goal, &mut 1., physics::DT).unwrap();
    assert!(at.translation.distance(goal.translation) < 1e-4);
    assert!(sim.clear(held, at));
}

#[test]
fn throw_inherits_motion_and_steep_sprint_hop_stays_retrievable() {
    let mut sim = CargoWorld::new();
    let id = sim.parcel(0, 0.44);
    let p = CarryProfile::package(true);
    for x in [1., -1.] {
        let start = vec3(9.8, 1.8, 5.);
        let mut visuals = CarryVisuals::default();
        let frame = visuals.sample(
            Transform::from_translation(start).looking_to(vec3(x * 0.21, 0.978, 0.), Vec3::Y),
            &PlayerMovementState {
                velocity: vec3(6. * x, 2.17, 0.),
                ..default()
            },
            1. / 60.,
        );
        let (v, spin) = Release::Toss.launch(p, frame);
        assert!(v.y > 10. && (v.x - 6. * x - frame.forward.x * p.toss_speed).abs() < 1e-5);
        sim.place(id, start);
        sim.lock(id, Transform::from_translation(start));
        sim.release(id, v, spin);
        for _ in 0..425 {
            sim.step();
            let at = sim.body(id).translation();
            assert!(
                at.y > 0. && at.x < world::YARD.max.x && at.x > 7.16,
                "{at:?}"
            );
        }
        assert!(sim.body(id).translation().y < 0.45);
    }
}

#[test]
fn escape_during_throw_cancels_impulse_and_clears_the_glove_pose() {
    let mut app = scene();
    app.init_resource::<super::super::Workspace>()
        .add_systems(PreUpdate, clinic_fps::actions.before(clinic_fps::cursor));
    key(&mut app, KeyCode::KeyF);
    tick(&mut app, 10);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    app.update();
    key(&mut app, KeyCode::Escape);
    let s = state(&app);
    let b = s.sim.body(s.items[0].body);
    assert!(b.is_dynamic() && b.linvel().length() < 0.5);
    assert!(!s.carrying() && app.world().resource::<CarryVisuals>().hands.is_none());
}

#[test]
fn smooth_carry_through_both_office_doors_and_into_storage() {
    let mut app = scene();
    let w = app.world_mut();
    let holder = w
        .query_filtered::<Entity, With<FirstPersonController>>()
        .single(w)
        .unwrap();
    let mut doors = w.resource_mut::<HospitalDoors>();
    for leaf in &mut doors.0 {
        leaf.open = true;
    }
    doors.tick(0.65, world::SPAWN);
    let mut s = w.resource_mut::<CarryState>();
    let body = s.items[0].body;
    s.sim.place(body, vec3(1.40, 0.25, 7.65));
    s.take(0, holder, CarryProfile::package(false));
    let start = vec3(0.6, 1.65, 7.65);
    let bend = vec3(4.91, 1.65, 7.65);
    let end = vec3(4.91, 1.65, 10.3);
    aim(
        w,
        Transform::from_translation(start).looking_at(bend, Vec3::Y),
    );
    tick(&mut app, 12);
    for (from, to) in [(start, bend), (bend, end)] {
        for j in 0..60 {
            let at = from.lerp(to, j as f32 / 60.);
            aim(
                app.world_mut(),
                Transform::from_translation(at).looking_to(to - from, Vec3::Y),
            );
            app.update();
            let s = state(&app);
            assert!(s.carrying());
            assert!(s.sim.clear(body, s.sim.pose(body)));
            assert!(s.sim.pose(body).translation.distance(at) < 1.);
        }
    }
    let s = state(&app);
    assert!(world::is_inside_secret_room(s.sim.body(body).translation()));
}

#[test]
fn pickup_buffers_one_toss_and_rack_preview_cannot_unseat_a_held_item() {
    let mut app = scene();
    key(&mut app, KeyCode::KeyF);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .reset_all();
    for _ in 0..2 {
        app.world_mut().resource_mut::<dev::Panel>().carry_request = Some(DevAction::ToggleShelves);
        app.update();
        let s = state(&app);
        assert!(s.carrying() && !s.sim.body(s.items[0].body).is_dynamic());
    }
    for _ in 0..14 {
        app.update();
        if !state(&app).carrying() {
            break;
        }
    }
    let s = state(&app);
    let b = s.sim.body(s.items[0].body);
    assert!(!s.carrying() && b.is_dynamic() && b.linvel().z < -3.4);
}

#[test]
fn gait_and_landing_recover_to_the_ergonomic_rest_pose() {
    let mut visuals = CarryVisuals::default();
    let mut state = PlayerMovementState {
        grounded: false,
        ..default()
    };
    let p = CarryProfile::package(false);
    let dt = 1. / 120.;
    let view = Transform::from_xyz(0., 1.65, 0.);
    visuals.sample(view, &state, dt);
    state.grounded = true;
    let mut greatest = 0.0_f32;
    for _ in 0..24 {
        let frame = visuals.sample(view, &state, dt);
        let sample = visuals.rest(frame, &state, p);
        greatest = greatest.max(view.translation.y + p.hold_local_offset.y - sample.translation.y);
    }
    assert!((0.03..0.05).contains(&greatest));
    let frame = visuals.sample(view, &state, dt);
    let rest = visuals.rest(frame, &state, p);
    assert!(
        rest.translation
            .distance(view.translation + p.hold_local_offset)
            < 0.003
    );
    assert!(rest.rotation.angle_between(Quat::IDENTITY) < 0.001);
    state.pace = 1.4;
    state.stride = std::f32::consts::FRAC_PI_2;
    let moving = visuals.rest(frame, &state, p);
    assert!((0.009..0.035).contains(&moving.translation.distance(rest.translation)));
}
