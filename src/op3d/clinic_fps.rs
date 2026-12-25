//! Local movement and presentation only. Admissions remain in ClinicState::visit.
use super::{
    CHARCOAL, Clinic, Mode, OpCamera, Rig, Room3d, Workspace,
    clinic_hub::{ClinicState, PATIENTS_PER_DAY, Target},
    clinic_world::{self as world, ClinicSpace, InteractableKind as Hit},
    dev, ui,
};
use crate::economy::{OwnedUpgrades, SHUTDOWN_SUSPICION_LIMIT, UPGRADES};
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::{
    prelude::{
        CharacterAutostep, CharacterLength, Collider, KinematicCharacterController,
        KinematicCharacterControllerOutput, RigidBody,
    },
    rapier::{control, prelude::QueryFilter},
};
use std::fmt::Write;

pub(super) const RADIUS: f32 = 0.35;
const HEIGHT: f32 = 1.80;
const EYE: f32 = 1.65;
const GAP: f32 = 0.012;
const WALK: f32 = 4.25;
const BRISK: f32 = 6.;
const PITCH: f32 = 78f32.to_radians();
const FOV: f32 = 70f32.to_radians();
const START_PITCH: f32 = -0.115;
const SENSITIVITY: f32 = 0.0024;
const INK: Color = Color::srgb_u8(232, 230, 220);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum CameraControlMode {
    FirstPersonRoam,
    StationLocked,
    #[default]
    UiOverlay,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Overlay {
    #[default]
    Closed,
    Pause,
    Ledger,
    Supply,
}

// SCALABILITY: a future local view sends only Target commands to the shared
// admission system. No camera, cursor or look state is serialized in a career.
#[derive(Resource, Default)]
pub(super) struct LocalView {
    mode: CameraControlMode,
    overlay: Overlay,
    focus: Option<Hit>,
    skip_delta: bool,
    return_to_bay: bool,
    session: Option<(u32, i32)>,
}
impl LocalView {
    fn transition(
        &mut self,
        focused: bool,
        playing: bool,
        blocked: bool,
        hub: bool,
        finished: bool,
        cursor: &mut CursorOptions,
    ) {
        use CameraControlMode::*;
        let next = if !focused
            || !playing
            || blocked
            || (hub && (finished || self.overlay != Overlay::Closed))
        {
            UiOverlay
        } else if hub {
            FirstPersonRoam
        } else {
            StationLocked
        };
        let locked = next == FirstPersonRoam;
        if !locked || self.mode != next {
            self.skip_delta = true;
            self.focus = None;
        }
        self.mode = next;
        let grab = if locked {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
        if cursor.grab_mode != grab {
            cursor.grab_mode = grab;
        }
        if cursor.visible == locked {
            cursor.visible = !locked;
        }
    }
    fn motion(&mut self, delta: Vec2) -> Vec2 {
        if self.mode != CameraControlMode::FirstPersonRoam
            || !delta.is_finite()
            || delta == Vec2::ZERO
            || std::mem::take(&mut self.skip_delta)
        {
            Vec2::ZERO
        } else {
            delta
        }
    }
}

pub(super) fn actions(
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    work: Res<Workspace>,
    mut view: ResMut<LocalView>,
    mut hub: ResMut<ClinicState>,
) {
    if !mode.playing() || !window.focused || work.test_cash.is_some() {
        return;
    }
    if rig.room != Room3d::ClinicHub {
        if work.case.record.receipt.is_some() {
            view.return_to_bay = true;
        }
        return;
    }
    if hub.day_complete() {
        view.overlay = Overlay::Closed;
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        view.overlay = if view.overlay == Overlay::Closed {
            Overlay::Pause
        } else {
            Overlay::Closed
        };
        return;
    }
    if view.overlay == Overlay::Pause {
        if keys.just_pressed(KeyCode::KeyM) {
            hub.pending = Some(Target::Menu);
            view.overlay = Overlay::Closed;
        } else if keys.just_pressed(KeyCode::KeyP) && !hub.admitted() {
            hub.pending = Some(Target::Op);
            view.overlay = Overlay::Closed;
        }
        return;
    }
    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    if view.overlay != Overlay::Closed {
        view.overlay = Overlay::Closed;
        return;
    }
    if view.mode != CameraControlMode::FirstPersonRoam {
        return;
    }
    match view.focus {
        Some(Hit::ExamineOrOperatePatient(t)) => hub.pending = Some(t),
        Some(Hit::ClinicLedger) => view.overlay = Overlay::Ledger,
        Some(Hit::SupplyShelf) => view.overlay = Overlay::Supply,
        Some(Hit::LockedEntrance) => hub.pending = Some(Target::Street),
        None => {}
    }
}

// This must run even on a consumed F9 edge or when the desk takes the window.
pub(super) fn cursor(
    mut view: ResMut<LocalView>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    hub: Res<ClinicState>,
    panel: Res<dev::Panel>,
    mut window: Single<(&Window, &mut CursorOptions)>,
) {
    let (window, options) = &mut *window;
    let hub_room = rig.room == Room3d::ClinicHub;
    if mode.menu != ui::MenuState::Hidden || (hub_room && hub.day_complete()) {
        view.overlay = Overlay::Closed;
        // A fresh preview may reuse the previous seed and day.
        view.session = None;
        view.return_to_bay = false;
    }
    let before = (options.grab_mode, options.visible);
    view.bypass_change_detection().transition(
        window.focused,
        mode.playing(),
        panel.blocking(),
        hub_room,
        hub.day_complete(),
        options.bypass_change_detection(),
    );
    if before != (options.grab_mode, options.visible) {
        options.set_changed();
    }
}

#[derive(Component)]
pub(super) struct FirstPersonController {
    space: Box<ClinicSpace>,
    yaw: f32,
    pitch: f32,
    speed: Vec3,
    fall: f32,
    stride: f32,
}
fn center(foot: Vec3) -> Vec3 {
    foot + Vec3::Y * (HEIGHT * 0.5 + GAP)
}
fn capsule() -> Collider {
    Collider::capsule_y(HEIGHT * 0.5 - RADIUS, RADIUS)
}
fn motor() -> KinematicCharacterController {
    KinematicCharacterController {
        offset: CharacterLength::Absolute(GAP),
        slide: true,
        snap_to_ground: Some(CharacterLength::Absolute(0.14)),
        autostep: Some(CharacterAutostep {
            max_height: CharacterLength::Absolute(0.12),
            min_width: CharacterLength::Absolute(0.25),
            include_dynamic_bodies: false,
        }),
        apply_impulse_to_dynamic_bodies: false,
        ..default()
    }
}
pub(super) fn spawn(commands: &mut Commands) {
    let shape = capsule();
    let kind = RigidBody::KinematicPositionBased;
    commands.spawn((
        Name::new("Clinic walker"),
        kind,
        FirstPersonController::new(default(), world::SPAWN, kind, &shape),
        shape,
        motor(),
        KinematicCharacterControllerOutput::default(),
        Transform::from_translation(center(world::SPAWN)),
    ));
}

impl FirstPersonController {
    fn new(owned: OwnedUpgrades, foot: Vec3, kind: RigidBody, shape: &Collider) -> Self {
        Self {
            space: Box::new(ClinicSpace::build(owned, center(foot), kind, shape)),
            yaw: if foot == world::RETURN {
                std::f32::consts::PI
            } else {
                0.
            },
            pitch: START_PITCH,
            speed: Vec3::ZERO,
            fall: 0.,
            stride: 0.,
        }
    }
    fn at(&self) -> Vec3 {
        self.space.world.bodies[self.space.player].translation()
    }
    fn look(&mut self, delta: Vec2) {
        self.yaw = (self.yaw - delta.x * SENSITIVITY).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch - delta.y * SENSITIVITY).clamp(-PITCH, PITCH);
    }
    // Use Rapier's actual move_shape with a borrowed capsule. The stock ECS
    // bridge clones the shape on every movement. Fixed-only queries also
    // isolate this character from every instrument and dynamic body.
    fn advance(
        &mut self,
        dt: f32,
        input: Vec2,
        brisk: bool,
        shape: &Collider,
        k: &KinematicCharacterController,
        out: &mut KinematicCharacterControllerOutput,
    ) -> f32 {
        if dt <= 0. {
            return 0.;
        }
        let speed = if brisk { BRISK } else { WALK };
        let wish = Quat::from_rotation_y(self.yaw)
            * vec3(input.x, 0., input.y).normalize_or_zero()
            * speed;
        self.speed = self.speed.lerp(wish, 1. - (-24. * dt).exp());
        if self.speed.length_squared() < 0.0001 {
            self.speed = Vec3::ZERO;
        }
        // Ground contact is predictive. Keep integrating down to the actual floor gap.
        if self.speed == Vec3::ZERO && out.grounded && self.at().y <= HEIGHT * 0.5 + GAP + 0.001 {
            self.stride = 0.;
            out.desired_translation = Vec3::ZERO;
            out.effective_translation = Vec3::ZERO;
            return 0.;
        }
        self.fall = if out.grounded {
            -0.20
        } else {
            (self.fall - 9.81 * dt).max(-12.)
        };
        let desired = (self.speed + Vec3::Y * self.fall) * dt;
        let solver = control::KinematicCharacterController {
            up: k.up,
            offset: k.offset,
            slide: k.slide,
            autostep: k.autostep,
            max_slope_climb_angle: k.max_slope_climb_angle,
            min_slope_slide_angle: k.min_slope_slide_angle,
            snap_to_ground: k.snap_to_ground,
            normal_nudge_factor: k.normal_nudge_factor,
        };
        let space = &mut *self.space;
        let body = &space.world.bodies[space.player];
        let movement = solver.move_shape(
            dt,
            &space
                .world
                .query_pipeline_with_filter(QueryFilter::only_fixed()),
            &*shape.raw,
            body.position(),
            desired,
            |_| {},
        );
        let next = body.translation() + movement.translation;
        space.world.bodies[space.player].set_next_kinematic_translation(next);
        space.world.integration_parameters.dt = dt;
        space.world.step();
        out.desired_translation = desired;
        out.effective_translation = movement.translation;
        out.grounded = movement.grounded;
        if out.grounded {
            self.fall = 0.;
        }
        let travel = movement.translation.xz().length();
        if out.grounded && input != Vec2::ZERO && travel > 0.0001 {
            self.stride = (self.stride + travel * 4.4).rem_euclid(std::f32::consts::TAU);
            0.012 * self.stride.sin() * (travel / (dt * WALK)).min(1.)
        } else {
            self.stride = 0.;
            0.
        }
    }
}

pub(super) fn walk(
    mut view: ResMut<LocalView>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    hub: Res<ClinicState>,
    work: Res<Workspace>,
    clinic: Res<Clinic>,
    time: Res<Time>,
    motion: Res<AccumulatedMouseMotion>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Single<
        (
            &mut FirstPersonController,
            &RigidBody,
            &Collider,
            &KinematicCharacterController,
            &mut KinematicCharacterControllerOutput,
            &mut Transform,
        ),
        Without<Camera3d>,
    >,
    mut camera: Single<(&mut Transform, &mut Projection), (With<Camera3d>, With<OpCamera>)>,
) {
    let (walker, kind, shape, k, out, body) = &mut *player;
    if !mode.playing() || rig.room != Room3d::ClinicHub || hub.day_complete() {
        walker.speed = Vec3::ZERO;
        return;
    }
    let career = work.career(&clinic.game);
    let key = Some((career.seed, career.day));
    if view.session != key || view.return_to_bay || walker.space.owned != hub.owned() {
        let foot = if view.session == key && view.return_to_bay {
            world::RETURN
        } else {
            world::SPAWN
        };
        if walker.space.owned != hub.owned() {
            **walker = FirstPersonController::new(hub.owned(), foot, **kind, shape);
        } else {
            let space = &mut *walker.space;
            space.world.bodies[space.player].set_translation(center(foot), true);
            walker.speed = Vec3::ZERO;
            walker.stride = 0.;
            walker.fall = 0.;
            walker.yaw = if foot == world::RETURN {
                std::f32::consts::PI
            } else {
                0.
            };
            walker.pitch = START_PITCH;
        }
        **out = default();
        view.session = key;
        view.return_to_bay = false;
        view.skip_delta = true;
    }
    let mut bob = 0.;
    let roaming = view.mode == CameraControlMode::FirstPersonRoam;
    if roaming {
        walker.look(view.motion(motion.delta));
        let axis = |a, b| u8::from(keys.pressed(a)) as f32 - u8::from(keys.pressed(b)) as f32;
        let input = vec2(
            axis(KeyCode::KeyD, KeyCode::KeyA),
            axis(KeyCode::KeyS, KeyCode::KeyW),
        );
        let brisk = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        bob = walker.advance(time.delta_secs().min(0.05), input, brisk, shape, k, out);
    } else {
        walker.speed = Vec3::ZERO;
        walker.stride = 0.;
    }
    let yaw = Quat::from_rotation_y(walker.yaw);
    body.set_if_neq(Transform::from_translation(walker.at()).with_rotation(yaw));
    let eye = body.translation + Vec3::Y * (EYE - HEIGHT * 0.5 - GAP + bob);
    let pose =
        Transform::from_translation(eye).with_rotation(yaw * Quat::from_rotation_x(walker.pitch));
    if roaming {
        view.focus = world::pick(Ray3d::new(eye, pose.forward()), &hub);
    }
    let (transform, projection) = &mut *camera;
    transform.set_if_neq(pose);
    if let Projection::Perspective(p) = projection.bypass_change_detection()
        && (p.fov != FOV || p.near != 0.035)
    {
        p.fov = FOV;
        p.near = 0.035;
        projection.set_changed();
    }
}

#[derive(Component, Clone, Copy)]
pub(super) enum Readout {
    Dot,
    Status,
    Prompt,
    Panel,
}
pub(super) fn hud(commands: &mut Commands, parent: Entity) {
    let parent = commands
        .spawn((
            ChildOf(parent),
            bevy::ui::FocusPolicy::Pass,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    for (field, size) in [
        (Readout::Dot, 16.),
        (Readout::Status, 16.),
        (Readout::Prompt, 18.),
        (Readout::Panel, 18.),
    ] {
        let mut node = Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            padding: UiRect::axes(px(14.), px(8.)),
            ..default()
        };
        match field {
            Readout::Dot => {
                node.left = percent(50);
                node.top = percent(50);
                node.width = px(6.);
                node.height = px(6.);
                node.padding = UiRect::ZERO;
                node.margin = UiRect::all(px(-3.));
                node.border = UiRect::all(px(1.));
                node.border_radius = BorderRadius::MAX;
            }
            Readout::Status => {
                node.left = px(20.);
                node.top = px(20.);
            }
            Readout::Prompt => {
                node.bottom = px(26.);
                node.justify_self = JustifySelf::Center;
            }
            Readout::Panel => {
                node.justify_self = JustifySelf::Center;
                node.align_self = AlignSelf::Center;
                node.padding = UiRect::all(px(24.));
                node.width = px(576.);
            }
        }
        let mut item = commands.spawn((
            ChildOf(parent),
            field,
            node,
            GlobalZIndex(22),
            BackgroundColor(if matches!(field, Readout::Dot) {
                INK
            } else {
                CHARCOAL
            }),
            BorderColor::all(CHARCOAL),
        ));
        if !matches!(field, Readout::Dot) {
            item.insert((
                Text::new(String::with_capacity(640)),
                TextFont::from_font_size(FontSize::Px(size)),
                TextColor(INK),
            ));
        }
    }
}

#[derive(Default)]
pub(super) struct Labels {
    last: Option<(
        Overlay,
        Option<Hit>,
        u64,
        usize,
        OwnedUpgrades,
        (u32, u32, i32, i32, i32, bool),
        bool,
        bool,
    )>,
}
pub(super) fn display(
    view: Res<LocalView>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    work: Res<Workspace>,
    mut hub: ResMut<ClinicState>,
    time: Res<Time>,
    mut labels: Query<(&Readout, &mut Node, Option<&mut Text>)>,
    mut cache: Local<Labels>,
    panel: Res<dev::Panel>,
) {
    let inside =
        mode.playing() && rig.room == Room3d::ClinicHub && !hub.day_complete() && !panel.blocking();
    let roaming = inside && view.mode == CameraControlMode::FirstPersonRoam;
    let overlay = if inside {
        view.overlay
    } else {
        Overlay::Closed
    };
    if !roaming && overlay == Overlay::Closed && cache.last.is_none() {
        return;
    }
    let ledger = hub.ledger();
    let owned = hub.owned();
    let admitted = hub.admitted();
    let notice = if roaming {
        hub.notice(time.delta_secs())
    } else {
        ""
    };
    let has_notice = !notice.is_empty();
    let new = (roaming || overlay != Overlay::Closed).then_some((
        overlay,
        view.focus,
        work.case.record.seed,
        hub.revision,
        owned,
        ledger,
        has_notice,
        admitted,
    ));
    if new == cache.last {
        return;
    }
    cache.last = new;
    let (day, done, cash, due, heat, overdue) = ledger;
    for (line, mut node, text) in &mut labels {
        let visible = match line {
            Readout::Panel => overlay != Overlay::Closed,
            _ => roaming,
        };
        let layout = if visible {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != layout {
            node.display = layout;
        }
        if !visible {
            continue;
        }
        let Some(mut text) = text else { continue };
        let s = &mut text.0;
        s.clear();
        match line {
            Readout::Dot => {}
            Readout::Status => {
                let _ = write!(
                    s,
                    "DAY {day}   {done}/{PATIENTS_PER_DAY}     CASH: ${cash}   |   RENT DUE: ${due}   |   HEAT: {heat}/{SHUTDOWN_SUSPICION_LIMIT}"
                );
                if overdue {
                    s.push_str("   FINAL NOTICE");
                }
                if has_notice {
                    s.push('\n');
                    s.push_str(hub.notice(0.));
                }
            }
            Readout::Prompt => match view.focus {
                Some(Hit::ExamineOrOperatePatient(t)) => {
                    if admitted && matches!(t, Target::Seat(_)) {
                        s.push_str("PATIENT IN TREATMENT   /   RESUME AT THE OP TABLE");
                    } else {
                        if let Some((first, last, [opening, clue])) = hub.intake(t) {
                            let _ = writeln!(s, "{first} {last}    /    {opening}\n{clue}");
                        }
                        s.push_str("[E] EXAMINE / OPERATE");
                    }
                }
                Some(Hit::SupplyShelf) => s.push_str("[E] SUPPLY SHELF"),
                Some(Hit::ClinicLedger) => s.push_str("[E] CLINIC LEDGER"),
                Some(Hit::LockedEntrance) => s.push_str("STREET ENTRANCE   /   LOCKED"),
                None if admitted => s.push_str("CURRENT CHART   /   [E] AT THE OP TABLE TO RESUME"),
                None => s.push_str("WASD  WALK     E  INTERACT     ESC  PAUSE"),
            },
            Readout::Panel => match overlay {
                Overlay::Pause => {
                    s.push_str("CLINIC PAUSED\n\nWASD    WALK     SHIFT    BRISK WALK\nE       INTERACT\n\nESC     RESUME\nM       MAIN MENU");
                    if !admitted {
                        s.push_str("\nP       OP PRACTICE");
                    }
                }
                Overlay::Supply => {
                    s.push_str("SUPPLY SHELF\n\nSTOCK ACCESS — STAGE 3B\n\nESC  CLOSE")
                }
                Overlay::Ledger => {
                    let _ = write!(
                        s,
                        "CLINIC LEDGER                  DAY {day}\n\nCASH  ${cash}       RENT DUE  ${due}\nHEAT  {heat}/{SHUTDOWN_SUSPICION_LIMIT}        TREATED  {done}/{PATIENTS_PER_DAY}\n"
                    );
                    if overdue {
                        s.push_str("FINAL NOTICE  /  ARREARS INCLUDED\n");
                    }
                    s.push_str("\nEQUIPMENT  /  BUY AFTER RENT\n");
                    for u in UPGRADES {
                        if owned.has(u) {
                            let _ = writeln!(s, "OWNED    {}", u.name);
                        } else {
                            let _ = writeln!(s, "${:<7} {}", u.price, u.name);
                        }
                    }
                    s.push_str("\nESC  CLOSE");
                }
                Overlay::Closed => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{camera, cases};
    use super::*;
    #[test]
    fn capsule_grounds_slides_and_stops_at_the_table_at_multiple_frame_rates() {
        for hz in [30, 60, 144] {
            let shape = capsule();
            let k = motor();
            let mut out = default();
            let mut f = FirstPersonController::new(
                default(),
                world::SPAWN + Vec3::Y * 0.15,
                RigidBody::KinematicPositionBased,
                &shape,
            );
            let dt = 1. / hz as f32;
            for _ in 0..hz {
                assert_eq!(f.advance(dt, Vec2::ZERO, false, &shape, &k, &mut out), 0.);
            }
            assert!(
                out.grounded && (f.at().y - center(Vec3::ZERO).y).abs() < 0.015,
                "{:?}",
                f.at()
            );
            let mut moved = false;
            for _ in 0..hz * 2 {
                moved |= f
                    .advance(dt, Vec2::NEG_Y, false, &shape, &k, &mut out)
                    .abs()
                    > 0.;
            }
            let front = world::TABLE.max.z + RADIUS;
            assert!(
                moved && out.grounded && (front..front + 0.04).contains(&f.at().z),
                "{:?}",
                f.at()
            );
            for _ in 0..hz / 5 {
                f.advance(dt, vec2(1., -1.), true, &shape, &k, &mut out);
            }
            assert!(f.at().x > 0.42 && f.at().z >= front - 0.002, "{:?}", f.at());
            for _ in 0..hz * 2 {
                f.advance(dt, Vec2::X, true, &shape, &k, &mut out);
            }
            assert!(
                f.at().x > 3.7 && f.at().x <= 4.25 - RADIUS && out.grounded,
                "{:?}",
                f.at()
            );
            f.look(Vec2::Y * 9000.);
            assert_eq!(f.pitch, -PITCH);
            f.look(Vec2::NEG_Y * 9000.);
            assert_eq!(f.pitch, PITCH);
        }
    }

    #[test]
    fn overlays_focus_and_end_of_day_release_the_cursor_and_drop_warps() {
        let mut v = LocalView::default();
        let mut options = CursorOptions::default();
        for (focus, playing, blocked, hub, end, overlay) in [
            (false, true, false, true, false, Overlay::Closed),
            (true, false, false, true, false, Overlay::Closed),
            (true, true, true, true, false, Overlay::Closed),
            (true, true, false, true, true, Overlay::Closed),
            (true, true, false, true, false, Overlay::Pause),
            (true, true, false, true, false, Overlay::Supply),
            (true, true, false, true, false, Overlay::Ledger),
        ] {
            v.overlay = overlay;
            v.transition(focus, playing, blocked, hub, end, &mut options);
            assert!(options.visible && options.grab_mode == CursorGrabMode::None);
            assert_eq!(v.mode, CameraControlMode::UiOverlay);
            assert_eq!(v.motion(Vec2::ONE), Vec2::ZERO);
            v.overlay = Overlay::Closed;
            v.transition(true, true, false, true, false, &mut options);
            assert!(!options.visible && options.grab_mode == CursorGrabMode::Locked);
            assert_eq!(v.motion(Vec2::ZERO), Vec2::ZERO);
            assert_eq!(v.motion(Vec2::splat(9000.)), Vec2::ZERO);
            assert_eq!(v.motion(Vec2::ONE), Vec2::ONE);
        }
    }

    fn view_state(app: &mut App) -> (CameraControlMode, Transform, f32, f32) {
        let w = app.world_mut();
        let mut q = w.query_filtered::<&CursorOptions, With<Window>>();
        let mut camera = w.query_filtered::<(&Camera, &Transform, &Projection), With<Camera3d>>();
        let mut active = camera.iter(w).filter(|(c, _, _)| c.is_active);
        let (_, transform, Projection::Perspective(p)) = active.next().unwrap() else {
            panic!("perspective expected")
        };
        assert!(active.next().is_none());
        let mode = w.resource::<LocalView>().mode;
        let c = q.single(w).unwrap();
        assert_eq!(c.visible, mode != CameraControlMode::FirstPersonRoam);
        assert_eq!(c.grab_mode == CursorGrabMode::Locked, !c.visible);
        (mode, *transform, p.fov, p.near)
    }

    #[test]
    fn one_camera_restores_station_lens_and_focus_with_f9_and_escape() {
        use CameraControlMode::*;
        let (mut app, _) = cases::tests::field_app();
        spawn(&mut app.world_mut().commands());
        app.world_mut().spawn((
            Camera3d::default(),
            OpCamera,
            camera::overview(vec2(1280., 720.)),
        ));
        app.init_resource::<LocalView>()
            .init_resource::<dev::Panel>()
            .init_resource::<dev::DevTuneSettings>()
            .init_resource::<AccumulatedMouseMotion>()
            .insert_resource(Mode {
                active: true,
                loaded: true,
                menu: ui::MenuState::Hidden,
                ..default()
            })
            .add_systems(
                PreUpdate,
                (dev::input, actions.run_if(dev::unblocked), cursor).chain(),
            )
            .add_systems(Update, (walk, camera::navigate).chain());
        app.world_mut().resource_mut::<Rig>().enter(Room3d::Op);
        app.update();
        let station = view_state(&mut app);
        assert_eq!(station.0, StationLocked);
        app.world_mut()
            .resource_mut::<Rig>()
            .enter(Room3d::ClinicHub);
        app.update();
        let start = view_state(&mut app);
        assert_eq!(start.0, FirstPersonRoam);
        assert_eq!(start.2, FOV);
        assert!((start.1.translation.y - EYE).abs() < 0.001);
        let key = |a: &mut App, k: KeyCode| {
            a.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(k);
            a.update();
            a.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
        };
        for (target, overlay) in [
            (Hit::ClinicLedger, Overlay::Ledger),
            (Hit::SupplyShelf, Overlay::Supply),
        ] {
            app.world_mut().resource_mut::<LocalView>().focus = Some(target);
            key(&mut app, KeyCode::KeyE);
            assert_eq!(app.world().resource::<LocalView>().overlay, overlay);
            assert_eq!(view_state(&mut app).0, UiOverlay);
            key(&mut app, KeyCode::Escape);
            assert_eq!(view_state(&mut app), start);
        }
        key(&mut app, KeyCode::Escape);
        assert_eq!(view_state(&mut app).0, UiOverlay);
        key(&mut app, KeyCode::Escape);
        if super::super::DEV_TEST_TOOLS_ENABLED {
            key(&mut app, KeyCode::F9);
            assert_eq!(view_state(&mut app).0, UiOverlay);
            key(&mut app, KeyCode::F9);
            app.update();
            assert_eq!(view_state(&mut app), start);
        }
        for focused in [false, true] {
            let w = app.world_mut();
            w.query::<&mut Window>().single_mut(w).unwrap().focused = focused;
            w.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::splat(3000.);
            app.update();
            let state = view_state(&mut app);
            assert_eq!(state.0, if focused { FirstPersonRoam } else { UiOverlay });
            assert_eq!(state.1, start.1);
        }
        app.world_mut().resource_mut::<Rig>().enter(Room3d::Exam);
        app.update();
        assert_eq!(view_state(&mut app).0, StationLocked);
        app.world_mut().resource_mut::<Rig>().enter(Room3d::Op);
        app.update();
        assert_eq!(view_state(&mut app), station);
    }
}
