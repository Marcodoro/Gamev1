use super::*;

struct Trial {
    walker: FirstPersonController,
    state: PlayerMovementState,
    shape: Collider,
    k: KinematicCharacterController,
    out: KinematicCharacterControllerOutput,
}
impl Trial {
    fn new() -> Self {
        let shape = capsule();
        let mut trial = Self {
            walker: FirstPersonController::new(
                default(),
                world::SPAWN,
                RigidBody::KinematicPositionBased,
                &shape,
            ),
            shape,
            state: default(),
            k: motor(),
            out: default(),
        };
        trial.step(default(), 1. / 60.);
        trial
    }
    fn foot(&self) -> f32 {
        self.walker.at().y - self.state.height * 0.5 - TUNE.gap
    }
    fn step(&mut self, drive: Drive, dt: f32) {
        self.walker.advance(
            dt,
            drive,
            &mut self.state,
            &mut self.shape,
            &self.k,
            &mut self.out,
        );
    }
}

#[test]
fn braking_along_walls_and_across_thresholds_keeps_the_feet_on_the_slab() {
    use super::super::hospital_doors::{HospitalDoors, PORTALS};
    let mut doors = HospitalDoors::default();
    for d in &mut doors.0 {
        d.open = true;
    }
    doors.tick(0.65, Vec3::ZERO);
    let work = Workspace::default();
    let run = |start, axis, brisk, hz: usize, ticks| {
        let mut t = Trial::new();
        t.walker = FirstPersonController::new(
            default(),
            start,
            RigidBody::KinematicPositionBased,
            &t.shape,
        );
        t.walker.space.sync(&doors, &work);
        assert!(t.k.autostep.is_none());
        let mut eye = 0.;
        for frame in 0..ticks + hz {
            let input = if frame < ticks {
                Drive {
                    axis,
                    brisk,
                    ..default()
                }
            } else {
                default()
            };
            t.step(input, 1. / hz as f32);
            let y = t.foot() + t.walker.lens.bob.y + t.walker.lens.dip;
            assert!(
                t.foot().abs() < 0.001 && (y - eye).abs() < 0.03,
                "{hz} Hz frame {frame}, {axis:?}, foot {} eye {y}",
                t.foot()
            );
            assert!(t.out.desired_translation.y < 0.);
            eye = y;
        }
        t.walker.at()
    };
    for hz in [24, 30, 60, 90, 120, 144] {
        // Include the oblique sprint into the SE corner followed by key-up
        // that used to lift the camera by 0.4501 m at 24 Hz.
        for i in 0..28 {
            let axis = Vec2::from_angle(std::f32::consts::TAU * i as f32 / 28.);
            run(world::SPAWN, axis, i % 2 == 0, hz, hz * 3 / 2);
        }
        for d in PORTALS {
            let axis = if d.along_z {
                Vec3::X
            } else if d.center.z > world::SPAWN.z {
                Vec3::Z
            } else {
                Vec3::NEG_Z
            };
            let end = run(d.center - axis * 1.1, axis.xz(), false, hz, hz / 2);
            assert!((end - d.center).dot(axis) > RADIUS);
        }
    }
}
#[test]
fn same_sprint_and_braking_at_sixty_and_one_twenty() {
    let run = |hz: usize| {
        let mut t = Trial::new();
        let mut peak = 0f32;
        let dt = 1. / hz as f32;
        let mut bob = Vec2::ZERO;
        for _ in 0..hz / 2 {
            t.step(
                Drive {
                    axis: Vec2::X,
                    brisk: true,
                    ..default()
                },
                dt,
            );
            peak = peak.max(t.state.velocity.x);
            bob = bob.max(t.walker.lens.bob.abs());
        }
        assert!(peak > TUNE.sprint - 0.02);
        assert!(bob.x > 0.01 && bob.y > 0.01);
        assert!(t.walker.lens.roll < -0.02 && t.walker.lens.boost > TUNE.boost * 0.95);
        let x = t.walker.at().x;
        let expected =
            world::SPAWN.x + TUNE.sprint * (0.5 - (1. - (-TUNE.accel * 0.5).exp()) / TUNE.accel);
        assert!(
            (x - expected).abs() < 0.001,
            "{hz} Hz: {x} expected {expected}"
        );
        for _ in 0..hz {
            t.step(default(), dt);
        }
        assert!((t.walker.at().x - x) < 0.24);
        assert_eq!(t.state.pace, 0.);
        assert_eq!(t.walker.lens.bob, Vec2::ZERO);
        assert_eq!(t.walker.lens.roll, 0.);
        assert_eq!(t.walker.lens.boost, 0.);
        (x, t.walker.at().x)
    };
    let (a, b) = run(60);
    let (c, d) = run(120);
    for hz in [30, 144] {
        let (x, stop) = run(hz);
        assert!((x - a).abs() < 0.001 && (stop - b).abs() < 0.001);
    }
    assert!(
        (a - c).abs() < 0.001 && (b - d).abs() < 0.001,
        "{a} {b} {c} {d}"
    );
}

#[test]
fn crouch_preserves_feet_and_detects_a_shelf_even_off_axis() {
    use bevy_rapier3d::rapier::prelude::ColliderBuilder;
    let mut t = Trial::new();
    let y = t.foot();
    for _ in 0..40 {
        t.step(
            Drive {
                crouch: true,
                ..default()
            },
            1. / 60.,
        );
        assert!((t.foot() - y).abs() < 0.001);
    }
    assert!(t.state.grounded && t.state.height == TUNE.crouched && t.state.eye == TUNE.low_eye);
    let space = &mut t.walker.space;
    let shelf = space.world.insert_collider(
        ColliderBuilder::cuboid(0.06, 0.07, 0.34).translation(world::SPAWN + vec3(0.24, 1.48, 0.)),
        None,
    );
    space.world.step();
    t.step(default(), 1. / 60.);
    assert_eq!(t.state.height, TUNE.crouched);
    assert_eq!(t.state.eye, TUNE.low_eye);
    let space = &mut t.walker.space;
    space.world.colliders[shelf].set_translation(vec3(0., 6., 0.));
    space.world.step();
    t.step(default(), 1. / 60.);
    assert_eq!(t.state.height, TUNE.standing);
    assert!(t.state.eye > TUNE.low_eye && t.state.eye < TUNE.eye);
    assert!((t.foot() - y).abs() < 0.001);
    assert!(t.state.grounded);
    let space = &t.walker.space;
    assert_eq!(
        space.world.colliders[space.capsule].collision_groups(),
        world::WALKER
    );
    assert!(!world::WALKER.test(world::WALKER));
}

#[test]
fn short_initial_ticks_and_remainders_do_not_eject_the_capsule() {
    let mut t = Trial::new();
    t.state = default();
    for dt in [0.001, 1. / 60. + 0.00001, 1. / 30. + 0.00002] {
        t.step(default(), dt);
        assert!(t.state.grounded && t.foot().abs() < 0.001);
    }
}

#[test]
fn hop_is_bounded_consumes_grace_and_springs_back() {
    for hz in [60, 120, 165] {
        let mut t = Trial::new();
        let dt = 1. / hz as f32;
        let mut peak = 0f32;
        let mut dip = 0f32;
        for i in 0..hz * 2 {
            t.step(
                Drive {
                    hop: i == 0 || i == hz / 10,
                    ..default()
                },
                dt,
            );
            peak = peak.max(t.foot());
            dip = dip.min(t.walker.lens.dip);
            if i == 0 {
                assert!(!t.state.grounded);
            }
        }
        assert!((peak - TUNE.hop).abs() < 0.003, "peak {peak}");
        assert!((-0.036..-0.020).contains(&dip), "dip {dip}");
        assert!(t.state.grounded && t.foot().abs() < 0.002);
        assert_eq!(t.walker.lens.dip, 0.);
    }
}

#[test]
fn buffered_second_hop_waits_for_contact_and_coyote_expires() {
    let jump = Drive {
        hop: true,
        ..default()
    };
    let mut t = Trial::new();
    t.step(jump, 0.01);
    let mut second = false;
    for frame in 1..70 {
        t.step(if frame == 39 { jump } else { default() }, 0.01);
        if frame == 39 {
            assert!(t.state.velocity.y < 0.);
        }
        if frame > 40 && t.state.velocity.y > 1.5 {
            second = true;
        }
    }
    assert!(second);
    // Drop from an elevated ledge and press within/outside the grace window.
    for (frames, succeeds) in [(6, true), (12, false)] {
        let mut t = Trial::new();
        let pos = t.walker.at() + Vec3::Y * 0.35;
        let s = &mut t.walker.space;
        s.world.bodies[s.player].set_translation(pos, true);
        for _ in 0..frames {
            t.step(default(), 0.01);
        }
        assert!(!t.state.grounded);
        t.step(jump, 0.01);
        assert_eq!(t.state.velocity.y > 0., succeeds);
    }
}
