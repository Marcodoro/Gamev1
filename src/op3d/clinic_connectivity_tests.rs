use super::super::{Room3d, Station, Workspace, clinic_fps::RADIUS, layout, scene::TablePlacement};
use super::*;

fn overlaps(a: Bounds, b: Bounds) -> bool {
    (a.max.min(b.max) - a.min.max(b.min)).min_element() > 0.0001
}
fn distance(p: Vec2, b: Bounds) -> f32 {
    p.distance(p.clamp(b.min.xz(), b.max.xz()))
}

#[test]
fn clinic_footprints_and_routes_clear_each_finished_jamb() {
    let all: Vec<_> = fixtures(default())
        .chain(UPGRADES.iter().map(|u| u.prop.bounds()))
        .collect();
    for (i, &b) in all.iter().enumerate() {
        assert!(distance(SPAWN.xz(), b) > RADIUS && distance(WALKIN_ANCHOR.xz(), b) > RADIUS);
        for other in walls().chain(all[..i].iter().copied()) {
            assert!(!overlaps(b, other), "{b:?} vs {other:?}");
        }
    }
    for i in 0..SEATS.len() {
        let a = seat_volume(i);
        assert!(!overlaps(a, BENCH));
        for j in 0..i {
            assert!(!overlaps(a, seat_volume(j)));
        }
    }
    for portal in doors::PORTALS {
        let o = portal.opening();
        assert!(o.size().xz().max_element() >= 1.6);
        for i in 0..doors::PANELS {
            assert!(!overlaps(portal.panel(i, 1.), o));
            assert!(overlaps(portal.panel(i, 0.), o));
        }
    }
    let hall = vec2(-1., 7.65);
    let links = [
        (SPAWN.xz(), hall),
        (hall, vec2(4., 7.65)),
        (vec2(4., 7.65), vec2(4.27, 7.52)),
        (vec2(4.27, 7.52), vec2(4.27, 6.35)),
        (vec2(4., 7.65), vec2(4.91, 7.65)),
        (vec2(4.91, 7.65), vec2(4.91, 10.96)),
        (vec2(4.11, 10.96), vec2(5.71, 10.96)),
        (hall, vec2(-5.80, 7.53)),
        (vec2(-5.8, 7.53), vec2(-5.80, 0.72)),
        (hall, vec2(0., 7.65)),
        (vec2(0., 7.65), vec2(0., 1.95)),
        (vec2(-2.6, 7.65), vec2(-2.60, 12.7)),
    ];
    for (from, to) in links {
        for j in 0..=96 {
            let at = from.lerp(to, j as f32 / 96.);
            for b in walls().chain(FENCE).chain(all.iter().copied()) {
                if b.min.y < 1.8 {
                    assert!(distance(at, b) >= 2.5 * RADIUS, "{at:?} vs {b:?}");
                }
            }
        }
    }
}
#[test]
fn observation_glass_and_pc_have_clear_sightlines_in_the_office() {
    let eye = vec3(4.11, 1.65, 5.32);
    for seat in SEATS {
        let p = vec3(seat.x, 1.33, seat.y);
        let point = eye.lerp(p, (OBSERVATION.center().x - eye.x) / (p.x - eye.x));
        assert!(point.cmpge(OBSERVATION.min).all() && point.cmple(OBSERVATION.max).all());
        let cast = RayCast3d::from_ray(
            Ray3d::new(eye, Dir3::new(p - eye).unwrap()),
            eye.distance(p),
        );
        for b in fixtures(default()).filter(|b| b.min.x != BENCH.min.x) {
            assert!(b.hit(&cast).is_none());
        }
    }
    let hub = ClinicState::default();
    let aim = |eye: Vec3, p: Vec3| {
        pick(
            Ray3d::new(eye, Dir3::new(p - eye).unwrap()),
            &hub,
            &default(),
        )
    };
    use InteractableKind::*;
    assert_eq!(aim(vec3(4., 1.65, 5.10), PC), Some(OfficePc));
    assert_eq!(aim(vec3(2.40, 1.65, 5.10), PC), None);
    assert_eq!(aim(vec3(-7., 1.65, 7.), DESK.center()), Some(ClinicLedger));
    assert_eq!(
        aim(vec3(-8.30, 1.65, 7.), STOCK_SHELF_ANCHOR),
        Some(SupplyShelf)
    );
    for (i, portal) in doors::PORTALS.iter().enumerate() {
        let center = portal.opening().center();
        let dir = if portal.along_z { Vec3::X } else { Vec3::Z };
        assert_eq!(aim(center - dir, center), Some(Door(i, false)));
        assert_eq!(aim(center + dir, center), Some(Door(i, false)));
    }
}

#[test]
fn persistent_station_roots_and_picking_share_the_real_table_coordinates() {
    let mut world = World::new();
    let mut rooms = super::super::Rooms::spawn(&mut world.commands());
    for r in [Room3d::ClinicHub, Room3d::Exam, Room3d::Op] {
        rooms.show(&mut world.commands(), Some(r));
        world.flush();
        for (room, b) in [Room3d::Op, Room3d::Exam].into_iter().zip(tables()) {
            let root = rooms.get(room).root;
            assert_eq!(world.get::<Visibility>(root), Some(&Visibility::Inherited));
            let offset = world.get::<Transform>(root).unwrap().translation;
            let surface = if room == Room3d::Op {
                TablePlacement::default().surface()
            } else {
                super::super::exam::TABLE
            };
            let target = offset + surface.top;
            assert!(target.distance(b.center().with_y(b.max.y)) < 0.0001);
            let eye = target + vec3(-0.2, 0.63, 1.92);
            let ray = Ray3d::new(eye, Dir3::new(target - eye).unwrap());
            assert_eq!(
                room.pick(room.local_ray(ray), &default()),
                Some(Station::Patient)
            );
            assert_eq!(
                pick(ray, &default(), &default()),
                Some(InteractableKind::ExamineOrOperatePatient(
                    if room == Room3d::Exam {
                        Target::Exam
                    } else {
                        Target::Op
                    }
                ))
            );
        }
    }
    assert!(layout::OVERVIEW.0.z < 3. && layout::OVERVIEW.0.y < layout::CEILING);
    let eye = EXAM + super::super::exam::view(Station::Overview).0;
    assert!(eye.z < 3. && eye.y < 3.);
    assert!(WALKER.test(BUILDING) && !WALKER.test(WALKER));
}

#[test]
fn pc_investments_are_immediate_unique_and_preserved_at_day_end() {
    let mut game = crate::game::Game::new(None);
    let mut work = Workspace::default();
    work.enter(&game);
    let mut hub = ClinicState::default();
    hub.arrive(&mut work, &mut game);
    let u = &UPGRADES[0];
    work.preview.as_mut().unwrap().cash = u.price - 1;
    assert!(!hub.buy(u.id, &mut work, &mut game));
    work.preview.as_mut().unwrap().cash = 500;
    assert!(hub.buy(u.id, &mut work, &mut game));
    assert!(!hub.buy(u.id, &mut work, &mut game));
    assert_eq!(hub.ledger().2, 500 - u.price);
    assert!(u.prop.owned(hub.owned()));
    let c = work.preview.as_mut().unwrap();
    c.cases = crate::career::PATIENTS_PER_DAY as i32;
    c.close_clinic_day();
    assert_eq!(c.survival.ledger.investments, u.price);
    assert_eq!(c.cash, 500 - u.price - crate::economy::DAILY_RENT_BASE);
    assert!(!c.buy_upgrade(u.id));
    work.new_clinic(&mut game);
    hub.arrive(&mut work, &mut game);
    assert_eq!(hub.owned().count(), 0);
}

#[test]
fn props_follow_ownership_and_reset_with_a_fresh_clinic() {
    let mut c = crate::career::Career::new(false);
    c.begin_survival();
    c.cash = 1000;
    c.cases = crate::career::PATIENTS_PER_DAY as i32;
    c.close_clinic_day();
    let mut app = App::new();
    app.init_resource::<ClinicState>()
        .add_systems(Update, sync_props);
    let root = app.world_mut().spawn_empty().id();
    super::super::clinic_architecture::build(
        &mut app.world_mut().commands(),
        root,
        &mut default(),
        &mut default(),
    );
    app.world_mut().flush();
    let mut props = app.world_mut().query::<(&ClinicPropAnchor, &Visibility)>();
    assert_eq!(props.iter(app.world()).count(), UPGRADES.len());
    let mut check = |hub: ClinicState, count: usize| {
        app.insert_resource(hub);
        app.update();
        let mut shown = 0;
        for (p, v) in props.iter(app.world()) {
            let visible = UPGRADES[..count].iter().any(|u| u.prop == *p);
            assert_eq!(
                *v,
                if visible {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                }
            );
            shown += usize::from(visible);
        }
        assert_eq!(shown, count);
    };
    check(default(), 0);
    let mut game = crate::game::Game::new(None);
    let mut work = super::super::Workspace::default();
    for (i, u) in UPGRADES.iter().enumerate() {
        assert!(c.buy_upgrade(u.id));
        game.c = c.clone();
        work.preview = None;
        let mut hub = ClinicState::default();
        hub.arrive(&mut work, &mut game);
        check(hub, i + 1);
    }
    check(default(), 0);
}

#[test]
fn the_desk_has_clear_seat_travel_and_a_standing_aisle() {
    use super::super::{
        clinic_fps::STAND,
        workstation::{CHAIR, SEAT},
    };
    for body in walls().chain(fixtures(default())) {
        for p in [STAND, CHAIR, SEAT] {
            assert!(distance(p.xz(), body) > RADIUS + 0.02, "{p:?} vs {body:?}");
        }
    }
    assert!(STAND.distance(CHAIR) > RADIUS + 0.35);
    let at = |eye: Vec3| {
        chair_target(
            Ray3d::new(eye, Dir3::new(CHAIR + Vec3::Y * 0.45 - eye).unwrap()),
            CHAIR,
        )
    };
    assert!(at(STAND + Vec3::Y * 1.65));
    assert!(at(vec3(3.70, 1.65, 6.20)));
    assert!(!at(vec3(6.5, 1.65, 5.05)));
    assert!(!at(vec3(2.40, 1.65, 5.28)));
}
