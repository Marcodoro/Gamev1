use super::super::{Rig, Room3d, clinic_fps};
use super::*;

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
    w.resource_mut::<CarryState>().grip = vec3(-0.6, 1.2, 10.8);
    for _ in 0..15 {
        app.update();
    }
    app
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
            0 => key(&mut app, KeyCode::KeyF),
            1 => {
                app.world_mut()
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(MouseButton::Right);
                app.update();
                assert!(state(&app).sim.body(body).linvel().z < -4.);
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
                app.world_mut().resource_mut::<CarryState>().grip += Vec3::X * 3.;
                app.update();
            }
        }
        assert!(!state(&app).carrying());
    }
}

#[test]
fn pulling_and_throwing_do_not_cross_the_closed_south_door() {
    let mut world = CargoWorld::new();
    let id = world.parcel(0, 1.4);
    let start = vec3(4.91, 1., 8.42);
    world.place(id, start);
    world.step();
    let spec = CarryableProp::new(None);
    assert_eq!(world.pick(start + Vec3::Z * 1.6, Vec3::NEG_Z, None).0, None);
    for _ in 0..100 {
        world.guide(id, spec, start + Vec3::Z * 1.5, Quat::IDENTITY);
        world.step();
        assert!(world.body(id).translation().z < 9.12);
    }
    world.place(id, start);
    world.toss(id, spec, Vec3::Z);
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
        world.guide(id, spec, start + Vec3::Z * 1.5, Quat::IDENTITY);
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
            let mut s = w.resource_mut::<CarryState>();
            slot = s.slots[index];
            eye = slot.mouth().with_y(1.59) - Vec3::Z * 1.35;
            s.grip = eye + vec3(-0.2, -0.41, 0.42);
            item = s.items[0];
            s.sim.place(item.body, eye + vec3(0., -0.44, 0.5));
            s.take(0);
        }
        *w.query_filtered::<&mut Transform, (With<OpCamera>, With<Camera3d>)>()
            .single_mut(w)
            .unwrap() = Transform::from_translation(eye).looking_at(slot.mouth(), Vec3::Y);
        app.update();
        assert_eq!(state(&app).aim, Some(index));
        key(&mut app, KeyCode::KeyE);
        for _ in 0..90 {
            app.update();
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
        *w.query_filtered::<&mut Transform, (With<OpCamera>, With<Camera3d>)>()
            .single_mut(w)
            .unwrap() = Transform::from_translation(eye).looking_at(slot.seat, Vec3::Y);
        key(&mut app, KeyCode::KeyF);
        let s = state(&app);
        assert!(s.sim.body(item.body).is_dynamic());
        assert!(s.slots[index].occupied_by.is_none() && s.carrying());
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
    sim.toss(id, CarryableProp::new(None), vec3(1., 1., 0.74).normalize());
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
    let mut s = app.world_mut().resource_mut::<CarryState>();
    let eye = vec3(4.91, 1.65, 9.24);
    let slot = s.slots[4];
    let dir = (slot.seat - eye).normalize();
    let id = s.items[0].body;
    let yaw = Quat::from_rotation_y(std::f32::consts::PI);
    let prop = CarryableProp::new(Some(SupplyCrateData {
        sku: Supply::Sed,
        doses: BATCH,
    }));
    s.sim.place(id, slot.seat);
    let mut doors = HospitalDoors::default();
    doors.toggle(doors::STORAGE, world::SPAWN);
    doors.tick(0.65, world::SPAWN);
    s.sim.sync(&doors, default());
    s.sim.step();
    assert_eq!(s.sim.pick(eye, dir, None).0, Some(0));
    s.grip = eye + vec3(-0.2, -0.41, 0.46);
    s.take(0);
    for _ in 0..35 {
        s.steer(prop, eye, dir, yaw);
        assert!(s.carrying());
        s.sim.step();
    }
    assert!(s.sim.body(id).translation().distance(s.grip) < 0.4);
    s.grip += Vec3::X * 2.8;
    s.steer(prop, eye, dir, yaw);
    assert!(!s.carrying());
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
    assert!(!sim.seat(offered, slot));
    assert!(sim.body(offered).is_dynamic());
    sim.place(loose, delivery(0));
    sim.step();
    assert!(sim.seat(offered, slot));
    assert_eq!(sim.body(offered).linvel(), Vec3::ZERO);
}
