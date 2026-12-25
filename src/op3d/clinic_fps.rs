//! Local movement and presentation only. Admissions remain in ClinicState::visit.
use super::{
    CHARCOAL, Clinic, Mode, OpCamera, Rig, Room3d, Workspace,
    carry::{self, CarryState},
    clinic_hub::{ClinicState, PATIENTS_PER_DAY, Target},
    clinic_world::{self as world, ClinicSpace, InteractableKind as Hit},
    dev,
    workstation::{self, ChairPart, DeskRig},
};
use crate::economy::{OwnedUpgrades, SHUTDOWN_SUSPICION_LIMIT, UPGRADES};
use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};
use bevy_rapier3d::prelude::{
    CharacterLength, Collider, KinematicCharacterController, KinematicCharacterControllerOutput,
    RigidBody,
};
use std::fmt::Write;

pub(super) use super::movement::PlayerMovementState;
use super::movement::{CameraMotion, Drive, Motor, Stances, TUNE};
pub(super) const RADIUS: f32 = TUNE.radius;
const START_PITCH: f32 = -0.115;
const INK: Color = Color::srgb_u8(232, 230, 220);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum CameraControlMode {
    FirstPersonRoam,
    SeatedAtDesk,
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
    Terminal,
}

// SCALABILITY: a future local view sends only Target commands to the shared
// admission system. No camera, cursor or look state is serialized in a career.
#[derive(Resource, Default)]
pub(super) struct LocalView {
    mode: CameraControlMode,
    desk: DeskRig,
    overlay: Overlay,
    focus: Option<Hit>,
    sale_request: bool,
    skip_delta: bool,
    toggle: Option<usize>,
    blend: Option<(Transform, f32, f32)>,
    session: Option<(u32, i32)>,
}
impl LocalView {
    pub(super) fn os_visible(&self) -> bool {
        self.mode == CameraControlMode::SeatedAtDesk && self.desk.at_monitor()
    }

    pub(super) fn workday_active(&self) -> bool {
        self.mode != CameraControlMode::UiOverlay
    }

    pub(super) fn take_sale_request(&mut self) -> bool {
        std::mem::take(&mut self.sale_request)
            && self.show_body()
            && self.focus == Some(Hit::StreetBuyer)
    }

    pub(super) fn chair_tuck(&self) -> Option<f32> {
        self.desk.active().then(|| self.desk.tuck())
    }
    pub(super) fn show_body(&self) -> bool {
        self.mode == CameraControlMode::FirstPersonRoam && !self.gliding()
    }

    pub fn gliding(&self) -> bool {
        self.blend.is_some()
    }
    pub fn terminal(&self) -> bool {
        self.overlay == Overlay::Terminal
    }
    pub fn close_terminal(&mut self) {
        self.overlay = Overlay::Closed;
    }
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
        } else if hub && self.desk.active() {
            SeatedAtDesk
        } else if hub {
            FirstPersonRoam
        } else {
            StationLocked
        };
        let locked = matches!(next, FirstPersonRoam | SeatedAtDesk);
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
        if !matches!(
            self.mode,
            CameraControlMode::FirstPersonRoam | CameraControlMode::SeatedAtDesk
        ) || !delta.is_finite()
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
    hand: Option<Res<CarryState>>,
    lens: Query<(&Transform, &Projection), (With<Camera3d>, With<OpCamera>)>,
) {
    if view.gliding() || !mode.playing() || !window.focused || work.test_cash.is_some() {
        return;
    }
    if rig.room != Room3d::ClinicHub {
        return;
    }
    if hub.day_complete() {
        view.overlay = Overlay::Closed;
        return;
    }
    if view.desk.active() {
        if keys.any_just_pressed([KeyCode::Space, KeyCode::KeyS, KeyCode::Escape]) {
            view.desk.exit();
        }
        // The seated lens and its monitor own all navigation keys.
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
        }
        return;
    }
    if view.gliding() || !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    if view.overlay != Overlay::Closed {
        view.overlay = Overlay::Closed;
        return;
    }
    if view.mode != CameraControlMode::FirstPersonRoam {
        return;
    }
    if hand.as_deref().is_some_and(CarryState::rack_targeted) {
        return;
    }
    match view.focus {
        Some(Hit::ExamineOrOperatePatient(Target::Exam)) if !hub.admitted() => {
            hub.pending = Some(Target::Next)
        }
        Some(Hit::ExamineOrOperatePatient(t)) => hub.pending = Some(t),
        Some(Hit::ClinicLedger) => view.overlay = Overlay::Ledger,
        Some(Hit::SupplyShelf) => view.overlay = Overlay::Supply,
        Some(Hit::SitAtDesk) => {
            if hand.as_deref().is_some_and(CarryState::carrying) {
                hub.report("HANDS FULL / DROP FIRST");
            } else if let Ok((pose, Projection::Perspective(lens))) = lens.single() {
                view.desk.enter(*pose, lens.fov);
                view.desk.return_to(stand_pose(), TUNE.fov);
            }
        }
        Some(Hit::StreetBuyer) => view.sale_request = true,
        Some(Hit::OfficePc) => view.overlay = Overlay::Terminal,
        Some(Hit::Door(i, _)) => view.toggle = Some(i),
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
    camera: Query<(&Transform, &Projection), With<Camera3d>>,
) {
    let (window, options) = &mut *window;
    let hub_room = rig.room == Room3d::ClinicHub;
    if !mode.playing() || (hub_room && hub.day_complete()) {
        view.overlay = Overlay::Closed;
        // A fresh preview may reuse the previous seed and day.
        view.session = None;
        view.toggle = None;
    }
    if !hub_room || !mode.playing() || hub.day_complete() {
        view.desk = default();
    }
    let previous = view.mode;
    let before = (options.grab_mode, options.visible);
    view.bypass_change_detection().transition(
        window.focused,
        mode.playing(),
        panel.blocking(),
        hub_room,
        hub.day_complete(),
        options.bypass_change_detection(),
    );
    use CameraControlMode::*;
    if view.mode == UiOverlay || !mode.playing() || panel.blocking() {
        view.blend = None;
    } else if matches!(
        (previous, view.mode),
        (FirstPersonRoam, StationLocked) | (StationLocked, FirstPersonRoam)
    ) && let Ok((pose, Projection::Perspective(lens))) = camera.single()
    {
        view.blend = Some((*pose, lens.fov, 0.));
    }
    if before != (options.grab_mode, options.visible) {
        options.set_changed();
    }
}

// The walker is parked for this short lens move. No camera-driven motion ever
// feeds back into the player body. F9 and focus changes cancel the blend.
pub(super) fn handoff(
    mut view: ResMut<LocalView>,
    time: Res<Time>,
    mut lens: Single<(&mut Transform, &mut Projection), (With<Camera3d>, With<OpCamera>)>,
) {
    let Some((from, fov, elapsed)) = view.blend else {
        return;
    };
    let t = (elapsed + time.delta_secs() / 0.32).min(1.);
    if t >= 1. {
        view.blend = None;
        return;
    }
    view.blend = Some((from, fov, t));
    let a = t * t * (3. - 2. * t);
    let (to, projection) = &mut *lens;
    to.translation = from.translation.lerp(to.translation, a);
    to.rotation = from.rotation.slerp(to.rotation, a);
    if let Projection::Perspective(l) = &mut **projection {
        l.fov = fov.lerp(l.fov, a);
    }
}
pub(super) fn stable(view: Res<LocalView>) -> bool {
    !view.gliding()
}

#[derive(Component)]
pub(super) struct FirstPersonController {
    space: Box<ClinicSpace>,
    parked: bool,
    // Walker aim before station glides. Cargo never queries the shared cameras.
    pub(super) roam_pose: Transform,
    yaw: f32,
    pitch: f32,
    shapes: Stances,
    lens: CameraMotion,
}
fn center(foot: Vec3) -> Vec3 {
    foot + Vec3::Y * (TUNE.standing * 0.5 + TUNE.gap)
}
fn capsule() -> Collider {
    super::movement::capsule(TUNE.standing)
}
fn motor() -> KinematicCharacterController {
    KinematicCharacterController {
        offset: CharacterLength::Absolute(TUNE.gap),
        slide: true,
        snap_to_ground: Some(CharacterLength::Absolute(TUNE.snap)),
        autostep: None,
        apply_impulse_to_dynamic_bodies: false,
        ..default()
    }
}
pub(super) fn spawn(commands: &mut Commands) -> Entity {
    let shape = capsule();
    let kind = RigidBody::KinematicPositionBased;
    commands
        .spawn((
            Name::new("Clinic walker"),
            kind,
            FirstPersonController::new(default(), world::SPAWN, kind, &shape),
            shape,
            Visibility::Inherited,
            bevy_rapier3d::prelude::CollisionGroups::from(world::WALKER),
            PlayerMovementState::default(),
            motor(),
            KinematicCharacterControllerOutput::default(),
            Transform::from_translation(center(world::SPAWN)),
        ))
        .id()
}

impl FirstPersonController {
    pub(super) fn clinic_space(&self) -> &ClinicSpace {
        &self.space
    }

    fn new(owned: OwnedUpgrades, foot: Vec3, kind: RigidBody, shape: &Collider) -> Self {
        Self {
            space: Box::new(ClinicSpace::build(owned, center(foot), kind, shape)),
            parked: false,
            roam_pose: Transform::IDENTITY,
            yaw: 0.,
            pitch: START_PITCH,
            shapes: default(),
            lens: default(),
        }
    }
    fn at(&self) -> Vec3 {
        self.space.world.bodies[self.space.player].translation()
    }
    fn look(&mut self, delta: Vec2) {
        use std::f32::consts::{PI, TAU};
        self.yaw = (self.yaw - delta.x * TUNE.sensitivity + PI).rem_euclid(TAU) - PI;
        self.pitch = (self.pitch - delta.y * TUNE.sensitivity).clamp(-TUNE.pitch, TUNE.pitch);
    }
    fn advance(
        &mut self,
        dt: f32,
        drive: Drive,
        state: &mut PlayerMovementState,
        shape: &mut Collider,
        kcc: &KinematicCharacterController,
        out: &mut KinematicCharacterControllerOutput,
    ) {
        let yaw = Quat::from_rotation_y(self.yaw);
        let mut motor = Motor {
            space: &mut self.space,
            shapes: &self.shapes,
            shape,
            kcc,
            out,
        };
        let impact = motor.advance(state, drive, yaw, dt);
        self.lens.update(state, yaw, drive.brisk, impact, dt);
    }
}

// Inside the open aisle, clear of the fully extended casters and either desk
// return. A fixed exit avoids restoring a mid-hop or crouched approach.
pub(super) const STAND: Vec3 = Vec3::new(4.27, 0., 5.85);
const DESK_YAW: f32 = 0.;
const DESK_PITCH: f32 = -0.46;
fn stand_pose() -> Transform {
    Transform::from_translation(STAND + Vec3::Y * TUNE.eye)
        .with_rotation(Quat::from_rotation_y(DESK_YAW) * Quat::from_rotation_x(DESK_PITCH))
}

impl FirstPersonController {
    fn park(&mut self, seated: bool, state: &mut PlayerMovementState, shape: &mut Collider) {
        self.parked = seated;
        self.yaw = DESK_YAW;
        self.pitch = DESK_PITCH;
        self.lens = default();
        if state.height != TUNE.standing {
            shape.clone_from(&self.shapes.standing);
            self.space.world.colliders[self.space.capsule].set_shape(shape.raw.clone());
        }
        *state = PlayerMovementState {
            body_yaw: self.yaw,
            grounded: true,
            ..default()
        };
        let at = center(if seated { workstation::SEAT } else { STAND });
        let b = &mut self.space.world.bodies[self.space.player];
        b.set_translation(at, true);
        b.set_next_kinematic_translation(at);
        self.roam_pose = stand_pose();
    }
}

pub(super) fn chair(
    view: Res<LocalView>,
    hand: Res<CarryState>,
    mut parts: Query<(&ChairPart, &mut Transform)>,
) {
    let base = hand.chair_base();
    for (part, mut pose) in &mut parts {
        let mut next = Transform::from_translation(base);
        if matches!(part, ChairPart::Seat) {
            let pivot = Vec3::Y * 0.46;
            next.rotation = view.desk.swivel();
            next.translation += pivot - next.rotation * pivot;
        }
        pose.set_if_neq(next);
    }
}

pub(super) fn walk(
    mut view: ResMut<LocalView>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    hub: Res<ClinicState>,
    mut work: ResMut<Workspace>,
    clinic: Res<Clinic>,
    time: Res<Time>,
    motion: Res<AccumulatedMouseMotion>,
    mut doors: ResMut<super::hospital_doors::HospitalDoors>,
    street: Option<Res<super::street::StreetVisit>>,
    hand: Option<Res<CarryState>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Single<
        (
            &mut FirstPersonController,
            &RigidBody,
            &mut Collider,
            &mut PlayerMovementState,
            &mut KinematicCharacterController,
            &mut KinematicCharacterControllerOutput,
            &mut Transform,
        ),
        Without<Camera3d>,
    >,
    mut camera: Single<(&mut Transform, &mut Projection), (With<Camera3d>, With<OpCamera>)>,
) {
    let (walker, kind, shape, state, k, out, body) = &mut *player;
    k.translation = None;
    if walker.parked && !view.desk.active() {
        // Interrupted by a developer jump or a change of visit.
        walker.park(false, state, shape);
        body.translation = walker.at();
    }
    if !mode.playing() || rig.room != Room3d::ClinicHub || hub.day_complete() {
        state.pause();
        walker.lens = default();
        return;
    }
    let career = work.career(&clinic.game);
    let key = Some((career.seed, career.day));
    let owned = carry::equipment(hub.owned(), hand.as_deref());
    if view.session != key {
        **shape = capsule();
        **state = default();
        **walker = FirstPersonController::new(owned, world::SPAWN, **kind, shape);
        **out = default();
        if let Some(hand) = hand.as_deref() {
            hand.reset_clear_doors(&mut doors);
        } else {
            *doors = default();
        }
        view.session = key;
        view.desk = default();
        view.skip_delta = true;
    } else if walker.space.owned != owned {
        // Installing equipment must not move the PC user or reset the doors.
        walker.space = Box::new(ClinicSpace::build(owned, walker.at(), **kind, shape));
    }
    let position = walker.at();
    if let Some(i) = view.toggle.take() {
        doors.toggle(i, position);
    }
    if view.mode == CameraControlMode::FirstPersonRoam {
        if let Some(hand) = hand.as_deref() {
            hand.guard_doors(&mut doors);
        }
        doors.tick(time.delta_secs().min(0.05), position);
    }
    if view.gliding() {
        walker.space.clear_return(&mut work, position);
    }
    walker.space.sync(&doors, &work);
    if view.desk.active() {
        if !walker.parked {
            walker.park(true, state, shape);
            **out = default();
            body.set_if_neq(
                Transform::from_translation(walker.at())
                    .with_rotation(Quat::from_rotation_y(DESK_YAW)),
            );
        }
        if view.mode == CameraControlMode::SeatedAtDesk {
            let delta = view.motion(motion.delta);
            let (pose, fov) = view.desk.tick(time.delta_secs(), delta, &keys);
            if !view.desk.active() {
                walker.park(false, state, shape);
                body.translation = walker.at();
                view.skip_delta = true;
            }
            set_lens(&mut camera, pose, fov);
        }
        return;
    }
    let roaming = view.show_body();
    if roaming {
        walker.look(view.motion(motion.delta));
        let axis = |a, b| u8::from(keys.pressed(a)) as f32 - u8::from(keys.pressed(b)) as f32;
        let input = vec2(
            axis(KeyCode::KeyD, KeyCode::KeyA),
            axis(KeyCode::KeyS, KeyCode::KeyW),
        );
        let brisk = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let crouch = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::KeyC]);
        let hop = keys.just_pressed(KeyCode::Space);
        walker.advance(
            time.delta_secs().min(0.1),
            Drive {
                axis: input,
                brisk,
                crouch,
                hop,
            },
            state,
            shape,
            k,
            out,
        );
        k.translation = Some(out.desired_translation);
    } else {
        state.pause();
        walker.lens = default();
    }
    let yaw = Quat::from_rotation_y(walker.yaw);
    body.set_if_neq(Transform::from_translation(walker.at()).with_rotation(yaw));
    let lens = &walker.lens;
    let eye = body.translation
        + yaw
            * vec3(
                lens.bob.x,
                state.eye - state.height * 0.5 - TUNE.gap + lens.bob.y + lens.dip,
                0.,
            );
    let pose = Transform::from_translation(eye).with_rotation(
        yaw * Quat::from_rotation_x(walker.pitch) * Quat::from_rotation_z(lens.roll),
    );
    let fov = TUNE.fov + lens.boost;
    walker.roam_pose = pose;
    if roaming {
        let ray = Ray3d::new(eye, pose.forward());
        let base = hand
            .as_deref()
            .map_or(workstation::CHAIR, CarryState::chair_base);
        view.focus = if street.as_ref().is_some_and(|visit| visit.targeted(ray))
            && !hand.as_deref().is_some_and(CarryState::rack_targeted)
        {
            Some(Hit::StreetBuyer)
        } else if world::chair_target(ray, base) {
            Some(Hit::SitAtDesk)
        } else {
            world::pick(ray, &hub, &doors)
        };
    }
    set_lens(&mut camera, pose, fov);
}

fn set_lens(camera: &mut (Mut<Transform>, Mut<Projection>), pose: Transform, fov: f32) {
    let (transform, projection) = camera;
    transform.set_if_neq(pose);
    if let Projection::Perspective(p) = projection.bypass_change_detection()
        && (p.fov != fov || p.near != TUNE.near)
    {
        p.fov = fov;
        p.near = TUNE.near;
        projection.set_changed();
    }
}

#[derive(Component, Clone, Copy)]
pub(super) enum Readout {
    Dot,
    Notice,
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
    super::clinic_waiting::hud(commands, parent);
    super::street::hud(commands, parent);
    for (field, size) in [
        (Readout::Dot, 16.),
        (Readout::Notice, 16.),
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
            Readout::Notice => {
                node.left = px(20.);
                node.top = px(104.);
            }
            Readout::Prompt => {
                node.bottom = px(10.);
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
        Option<usize>,
        bool,
        u64,
        usize,
        OwnedUpgrades,
        (u32, u32, i32, i32, i32, bool),
        bool,
        bool,
        carry::Prompt,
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
    hand: Res<CarryState>,
) {
    let inside =
        mode.playing() && rig.room == Room3d::ClinicHub && !hub.day_complete() && !panel.blocking();
    let roaming = inside && view.show_body();
    let overlay = if inside && !view.terminal() {
        view.overlay
    } else {
        Overlay::Closed
    };
    let desk = (inside && view.mode == CameraControlMode::SeatedAtDesk && !view.os_visible())
        .then(|| view.desk.focus());
    if !roaming && desk.is_none() && overlay == Overlay::Closed && cache.last.is_none() {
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
    let new = (roaming || desk.is_some() || overlay != Overlay::Closed).then_some((
        overlay,
        view.focus,
        desk,
        hand.carrying(),
        work.case.record.seed,
        hub.revision,
        owned,
        ledger,
        has_notice,
        admitted,
        hand.prompt,
    ));
    if new == cache.last {
        return;
    }
    cache.last = new;
    let (day, done, cash, due, heat, overdue) = ledger;
    for (line, mut node, text) in &mut labels {
        let visible = match line {
            Readout::Panel => overlay != Overlay::Closed,
            Readout::Notice => roaming && has_notice,
            Readout::Prompt => roaming || desk.is_some(),
            Readout::Dot => roaming,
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
            Readout::Notice => s.push_str(hub.notice(0.)),
            Readout::Prompt if desk.is_some() => {
                s.push_str(match desk {
                    Some(0) => "Q / E  CHANGE VIEW     SPACE  STAND UP",
                    Some(1) => "1 PC  /  [2] DESK  /  3 PRINTER  /  [SPACE] STAND UP",
                    _ => "1 PC  /  2 DESK  /  [3] PRINTER  /  [SPACE] STAND UP",
                });
            }
            Readout::Prompt
                if view.focus != Some(Hit::StreetBuyer) && hand.prompt.write(s, view.focus) => {}
            Readout::Prompt => match view.focus {
                Some(Hit::ExamineOrOperatePatient(t)) => match t {
                    Target::Op if !admitted => {
                        s.push_str("[E] OP PRACTICE   /   ADMIT PATIENTS IN DIAGNOSE")
                    }
                    Target::Op if !work.case.exam.submitted => {
                        s.push_str("FINISH REFERRAL IN DIAGNOSE")
                    }
                    Target::Op if !work.case.active(Room3d::Op) => s.push_str("TREAT IN DIAGNOSE"),
                    Target::Exam if admitted && work.case.active(Room3d::Op) => {
                        s.push_str("REFERRED   /   USE THE TABLE IN OP")
                    }
                    Target::Op => s.push_str("[E] OPERATE"),
                    Target::Seat(_) if admitted => s.push_str("CURRENT CHART OPEN"),
                    _ => {
                        if let Some((first, last, [opening, clue])) = hub.intake(t) {
                            let _ = writeln!(s, "{first} {last}    /    {opening}\n{clue}");
                        }
                        s.push_str(if matches!(t, Target::Seat(_)) {
                            "[E] ADMIT TO DIAGNOSE"
                        } else {
                            "[E] EXAMINE"
                        });
                    }
                },
                Some(Hit::StreetBuyer) => super::street::prompt(s, hand.street_offer()),
                Some(Hit::SupplyShelf) => s.push_str("[E] SUPPLY SHELF"),
                Some(Hit::ClinicLedger) => s.push_str("[E] CLINIC LEDGER"),
                Some(Hit::OfficePc) => s.push_str("[E] CLINIC ACCOUNTS"),
                Some(Hit::SitAtDesk) => s.push_str(if hand.carrying() {
                    "HANDS FULL / DROP FIRST"
                } else {
                    "[E] SIT AT DESK"
                }),
                Some(Hit::Door(i, open)) => {
                    let _ = write!(
                        s,
                        "[E] {}   /   {}",
                        if open { "CLOSE" } else { "OPEN" },
                        super::hospital_doors::PORTALS[i].name
                    );
                }
                None => s.push_str("WASD  WALK    SHIFT  SPRINT    E  INTERACT    ESC  PAUSE"),
            },
            Readout::Panel => match overlay {
                Overlay::Pause => {
                    s.push_str("CLINIC PAUSED\n\nWASD    WALK     SHIFT    SPRINT\nCTRL/C  CROUCH   SPACE    HOP\nE       INTERACT / RACK / SCOOP\nF       GRAB / TAKE / DROP BOX    RMB  TOSS\nHOLD F OR G    DROP STACK\nR       OPEN / CLOSE    LMB  STOCK / POUR\n\nESC     RESUME\nM       MAIN MENU");
                }
                Overlay::Supply => {
                    s.push_str("SUPPLY SHELF\n\nSTOCK ACCESS — STEP 2\n\nESC  CLOSE")
                }
                Overlay::Ledger => {
                    let _ = write!(
                        s,
                        "CLINIC LEDGER                  DAY {day}\n\nCASH  ${cash}       RENT DUE  ${due}\nHEAT  {heat}/{SHUTDOWN_SUSPICION_LIMIT}        TREATED  {done}/{PATIENTS_PER_DAY}\n"
                    );
                    if overdue {
                        s.push_str("FINAL NOTICE  /  ARREARS INCLUDED\n");
                    }
                    s.push_str("\nEQUIPMENT  /  OFFICE PC OR DAY END\n");
                    for u in UPGRADES {
                        if owned.has(u) {
                            let _ = writeln!(s, "OWNED    {}", u.name);
                        } else {
                            let _ = writeln!(s, "${:<7} {}", u.price, u.name);
                        }
                    }
                    s.push_str("\nESC  CLOSE");
                }
                Overlay::Closed | Overlay::Terminal => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{camera, cases, ui};
    use super::*;
    #[test]
    fn capsule_meets_each_closed_leaf_then_walks_through_and_stays_inside_fence() {
        use super::super::hospital_doors::{HospitalDoors, PORTALS};
        let mut shape = capsule();
        let mut state = PlayerMovementState::default();
        let k = motor();
        let work = Workspace::default();
        for (i, d) in PORTALS.iter().enumerate() {
            let axis = if d.along_z {
                Vec3::X
            } else if d.center.z > 8. {
                Vec3::Z
            } else {
                Vec3::NEG_Z
            };
            let start = d.center - axis * 1.1;
            let mut f = FirstPersonController::new(
                default(),
                start,
                RigidBody::KinematicPositionBased,
                &shape,
            );
            let mut out = default();
            let mut doors = HospitalDoors::default();
            let mut push = |walker: &mut FirstPersonController, frames: usize| {
                for _ in 0..frames {
                    walker.advance(
                        1. / 60.,
                        Drive {
                            axis: axis.xz(),
                            ..default()
                        },
                        &mut state,
                        &mut shape,
                        &k,
                        &mut out,
                    );
                }
            };
            push(&mut f, 26);
            assert!(
                (f.at() - d.center).dot(axis) < -RADIUS,
                "closed {i} {:?}",
                f.at()
            );
            doors.toggle(i, f.at());
            doors.tick(0.65, f.at());
            f.space.sync(&doors, &work);
            push(&mut f, 14);
            assert!(
                (f.at() - d.center).dot(axis) > 0.42,
                "open {i} {:?}",
                f.at()
            );
            doors.tick(10., f.at());
            assert_eq!(doors.amount(i), 1.);
            doors.toggle(i, d.center);
            assert!(doors.0[i].open);
            doors.toggle(i, f.at());
            assert!(!doors.0[i].open);
            doors.tick(0.1, d.center);
            assert!(doors.0[i].open);
            if i == super::super::hospital_doors::STREET {
                push(&mut f, 140);
                assert!((14.10..14.16).contains(&f.at().z));
            }
        }
    }

    #[test]
    fn capsule_grounds_slides_and_stops_at_the_table_at_multiple_frame_rates() {
        for hz in [30, 60, 144] {
            let mut shape = capsule();
            let mut state = PlayerMovementState::default();
            let k = motor();
            let mut out = default();
            let mut f = FirstPersonController::new(
                default(),
                vec3(-0.49, 0.15, 2.50),
                RigidBody::KinematicPositionBased,
                &shape,
            );
            let dt = 1. / hz as f32;
            for _ in 0..hz {
                f.advance(dt, default(), &mut state, &mut shape, &k, &mut out);
                assert_eq!(f.lens.bob, Vec2::ZERO);
            }
            assert!(
                out.grounded && (f.at().y - center(Vec3::ZERO).y).abs() < 0.015,
                "{:?}",
                f.at()
            );
            let mut moved = false;
            for _ in 0..hz * 2 {
                f.advance(
                    dt,
                    Drive {
                        axis: Vec2::NEG_Y,
                        ..default()
                    },
                    &mut state,
                    &mut shape,
                    &k,
                    &mut out,
                );
                moved |= f.lens.bob.length() > 0.;
            }
            let front = 0.38 + RADIUS;
            assert!(
                moved && out.grounded && (front..front + 0.04).contains(&f.at().z),
                "{:?}",
                f.at()
            );
            for _ in 0..hz / 5 {
                f.advance(
                    dt,
                    Drive {
                        axis: vec2(1., -1.),
                        brisk: true,
                        ..default()
                    },
                    &mut state,
                    &mut shape,
                    &k,
                    &mut out,
                );
            }
            assert!(
                f.at().x > -0.40 && f.at().z >= front - 0.002,
                "{:?}",
                f.at()
            );
            for _ in 0..hz * 2 {
                f.advance(
                    dt,
                    Drive {
                        axis: Vec2::X,
                        brisk: true,
                        ..default()
                    },
                    &mut state,
                    &mut shape,
                    &k,
                    &mut out,
                );
            }
            assert!(
                f.at().x > -0.4
                    && f.at().xz().distance(super::super::layout::STOOL.xz())
                        >= 0.327 + RADIUS - 0.005
                    && f.at().x < 0.1
                    && out.grounded,
                "{:?}",
                f.at()
            );
            f.look(Vec2::Y * 9000.);
            assert_eq!(f.pitch, -TUNE.pitch);
            f.look(Vec2::NEG_Y * 9000.);
            assert_eq!(f.pitch, TUNE.pitch);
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
        assert_eq!(
            c.visible,
            !matches!(
                mode,
                CameraControlMode::FirstPersonRoam | CameraControlMode::SeatedAtDesk
            )
        );
        assert_eq!(c.grab_mode == CursorGrabMode::Locked, !c.visible);
        let result = (mode, *transform, p.fov, p.near);
        let visible = w
            .query_filtered::<&Visibility, With<super::super::doctor_body::DoctorBodyRig>>()
            .single(w)
            .unwrap();
        assert_eq!(
            *visible == Visibility::Inherited,
            mode == CameraControlMode::FirstPersonRoam
        );
        if mode != CameraControlMode::FirstPersonRoam {
            let lens = &w.query::<&FirstPersonController>().single(w).unwrap().lens;
            assert_eq!(
                (lens.bob, lens.roll, lens.dip, lens.boost),
                (Vec2::ZERO, 0., 0., 0.)
            );
        }
        result
    }

    #[test]
    fn one_camera_restores_station_lens_and_focus_with_f9_and_escape() {
        use CameraControlMode::*;
        let (mut app, _) = cases::tests::field_app();
        let player = spawn(&mut app.world_mut().commands());
        super::super::doctor_body::spawn(
            &mut app.world_mut().commands(),
            player,
            &mut default(),
            &mut default(),
        );
        app.world_mut().spawn((
            Camera3d::default(),
            OpCamera,
            camera::overview(vec2(1280., 720.)),
        ));
        app.init_resource::<LocalView>()
            .init_resource::<super::super::hospital_doors::HospitalDoors>()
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
                (
                    dev::input,
                    actions.run_if(dev::unblocked),
                    super::super::terminal::input.run_if(dev::unblocked),
                    cursor,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    walk,
                    super::super::doctor_body::animate,
                    camera::navigate,
                    handoff,
                )
                    .chain(),
            );
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(0.35));
        app.world_mut().resource_mut::<Rig>().enter(Room3d::Op);
        app.update();
        let station = view_state(&mut app);
        assert_eq!(station.0, StationLocked);
        app.world_mut()
            .resource_mut::<Rig>()
            .enter(Room3d::ClinicHub);
        app.update();
        // Finish the return glide and let the KCC settle on the new slab.
        app.update();
        let start = view_state(&mut app);
        assert_eq!(start.0, FirstPersonRoam);
        assert_eq!(start.2, TUNE.fov);
        assert!(start.3 >= 0.05 && station.3 >= 0.05);
        assert!((start.1.translation.y - TUNE.eye).abs() < 0.001);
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
            (Hit::OfficePc, Overlay::Terminal),
        ] {
            app.world_mut().resource_mut::<LocalView>().focus = Some(target);
            key(&mut app, KeyCode::KeyE);
            assert_eq!(app.world().resource::<LocalView>().overlay, overlay);
            assert_eq!(view_state(&mut app).0, UiOverlay);
            if overlay == Overlay::Terminal {
                use super::super::terminal::Line;
                let click = |app: &mut App, line: Line| {
                    let w = app.world_mut();
                    let mut window = w.query::<&mut Window>().single_mut(w).unwrap();
                    let bounds = super::super::viewport(window.size());
                    let size = vec2(
                        Line::Close.rect().max.x + 16.,
                        Line::Services.rect().min.y + 46.,
                    );
                    let p = bounds.center()
                        + (line.rect().center() - size * 0.5) * ui::scale(bounds.size());
                    window.set_cursor_position(Some(p));
                    w.resource_mut::<ButtonInput<MouseButton>>()
                        .press(MouseButton::Left);
                    app.update();
                    app.world_mut()
                        .resource_mut::<ButtonInput<MouseButton>>()
                        .reset_all();
                };
                let mut c = crate::career::Career::new(false);
                c.begin_survival();
                c.cash = 250;
                app.world_mut().resource_mut::<Workspace>().preview = Some(c);
                click(&mut app, Line::Item(0));
                click(&mut app, Line::Item(0));
                let hub = app.world().resource::<ClinicState>();
                assert_eq!(hub.ledger().2, 250 - UPGRADES[0].price);
                assert!(hub.owned().has(&UPGRADES[0]));
                click(&mut app, Line::Close);
            } else {
                key(&mut app, KeyCode::Escape);
            }
            assert_eq!(view_state(&mut app), start);
        }
        {
            let w = app.world_mut();
            let mut player = w
                .query::<&mut FirstPersonController>()
                .single_mut(w)
                .unwrap();
            player.lens.roll = 0.01;
            player.lens.bob = Vec2::splat(0.01);
            player.lens.boost = TUNE.boost;
            player.lens.dip = -TUNE.dip;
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
        // Use the real lens ray and chair target, then exercise the same
        // input routing as doors, focus loss and the paused interface.
        {
            let w = app.world_mut();
            let mut walker = w
                .query::<&mut FirstPersonController>()
                .single_mut(w)
                .unwrap();
            let id = walker.space.player;
            let at = center(STAND);
            walker.space.world.bodies[id].set_translation(at, true);
            walker.space.world.bodies[id].set_next_kinematic_translation(at);
            walker.yaw = DESK_YAW;
            walker.pitch = -0.84;
            w.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::ZERO;
        }
        app.update();
        assert_eq!(
            app.world().resource::<LocalView>().focus,
            Some(Hit::SitAtDesk)
        );
        for exit in [KeyCode::Space, KeyCode::KeyS, KeyCode::Escape] {
            key(&mut app, KeyCode::KeyE);
            let seated = view_state(&mut app);
            assert_eq!(seated.0, SeatedAtDesk);
            assert!((seated.1.translation.y - 1.10).abs() < 0.001);
            if super::super::DEV_TEST_TOOLS_ENABLED {
                key(&mut app, KeyCode::F9);
                assert_eq!(view_state(&mut app).0, UiOverlay);
                key(&mut app, KeyCode::F9);
                app.update();
                assert_eq!(view_state(&mut app), seated);
            }
            for (keycode, index) in [(KeyCode::KeyE, 1), (KeyCode::Digit3, 2), (KeyCode::KeyQ, 1)] {
                key(&mut app, keycode);
                assert_eq!(app.world().resource::<LocalView>().desk.focus(), index);
            }
            let w = app.world_mut();
            let walker = w.query::<&FirstPersonController>().single(w).unwrap();
            assert_eq!(walker.at(), center(workstation::SEAT));
            w.query::<&mut Window>().single_mut(w).unwrap().focused = false;
            app.update();
            let frozen = view_state(&mut app);
            assert_eq!(frozen.0, UiOverlay);
            let w = app.world_mut();
            w.query::<&mut Window>().single_mut(w).unwrap().focused = true;
            w.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::splat(3000.);
            app.update();
            // Spring roll may settle on resume, the aim must not turn.
            assert!((*view_state(&mut app).1.forward()).abs_diff_eq(*frozen.1.forward(), 1e-5));
            app.world_mut()
                .resource_mut::<AccumulatedMouseMotion>()
                .delta = Vec2::ZERO;
            key(&mut app, exit);
            app.update();
            let back = view_state(&mut app);
            assert_eq!(back.0, FirstPersonRoam);
            assert!((back.1.translation - stand_pose().translation).length() < 0.001);
            assert_eq!(back.2, TUNE.fov);
            assert_eq!(app.world().resource::<LocalView>().overlay, Overlay::Closed);
            let w = app.world_mut();
            w.query::<&mut FirstPersonController>()
                .single_mut(w)
                .unwrap()
                .pitch = -0.84;
            app.update();
        }
        app.world_mut().resource_mut::<Rig>().enter(Room3d::Exam);
        app.update();
        assert_eq!(view_state(&mut app).0, StationLocked);
        app.world_mut().resource_mut::<Rig>().enter(Room3d::Op);
        app.update();
        assert_eq!(view_state(&mut app), station);
    }
}

#[cfg(test)]
#[path = "movement_tests.rs"]
mod movement_tests;
