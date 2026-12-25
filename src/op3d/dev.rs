//! Practice cases have isolated funds. Only the explicit clinic controls
//! below can change the career parked behind a test case.
use super::{
    AMBER, CHARCOAL, Clinic, Mode, Rig, Room3d, Rooms, Station, TEAL, Workspace,
    carry::DevAction,
    cases::{self, CaseDef, REGISTRY},
    patients::PATIENTS,
    procedure::Phase,
    scene::TablePlacement,
    tools, ui, viewport,
};
use bevy::prelude::*;

pub(super) const MIN_BLOOD: f32 = 0.10;
pub(super) const MAX_BLOOD: f32 = 4.;
const TEST_CREDIT: i32 = 500;
const CASE_WIDTH: f32 = 344.;
const NAME_WIDTH: f32 = 168.;
const CELL: f32 = 36.;
const NAMES: f32 = GAP + CASE_WIDTH + GAP;
const GRID: f32 = NAMES + NAME_WIDTH;
const WIDTH: f32 = GRID + CELL * REGISTRY.len() as f32 + GAP;
const GAP: f32 = 16.;
const TOP: f32 = 48.;
const ROW: f32 = 32.;
const ROWS: usize = if PATIENTS.len() > REGISTRY.len() {
    PATIENTS.len()
} else {
    REGISTRY.len()
};
const ACTIONS: f32 = TOP + ROW * ROWS as f32 + 8.;
const DELIVERY: f32 = ACTIONS + 80.;
const CARRY_ACTIONS: &[(DevAction, &str)] = &[
    (DevAction::SpawnSed, "SPAWN SED-X CRATE OUTSIDE"),
    (DevAction::SpawnCoag, "SPAWN COAG-V CRATE OUTSIDE"),
    (DevAction::ToggleShelves, "TOGGLE SECRET SHELVES"),
];
const TRACK: f32 = DELIVERY + 86.;
const HEIGHT: f32 = TRACK + 32.;
const INK: Color = Color::srgb_u8(232, 230, 220);
const CONTROL: Color = Color::srgb_u8(40, 54, 55);

#[derive(Resource)]
pub(super) struct DevTuneSettings {
    pub blood_amount: f32,
    dragging: bool,
}

impl Default for DevTuneSettings {
    fn default() -> Self {
        Self {
            blood_amount: 1.,
            dragging: false,
        }
    }
}

impl DevTuneSettings {
    fn drag(&mut self, fraction: f32) {
        if !fraction.is_finite() {
            return;
        }
        self.dragging = true;
        let value = MIN_BLOOD + fraction.clamp(0., 1.) * (MAX_BLOOD - MIN_BLOOD);
        self.blood_amount = (value * 100.).round() / 100.;
    }

    fn release(&mut self) -> Option<f32> {
        std::mem::take(&mut self.dragging).then_some(self.blood_amount)
    }
}

#[derive(Resource, Default)]
pub(super) struct Panel {
    pub(super) carry_request: Option<DevAction>,
    open: bool,
    consumed: bool,
    hover: Option<Action>,
    parked: Option<Box<Workspace>>,
    origin: Option<(Rig, ui::MenuState)>,
    funds: i32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Close,
    Case(usize),
    Intake(usize),
    Pair(usize, usize),
    Guide,
    Jump,
    Credit,
    FundClinic,
    Revive,
    ResetOverdue,
    Carry(usize),
    Reset,
    Slider,
    Readout,
    Fill,
}

impl Action {
    fn rect(self) -> Rect {
        let w = WIDTH - GAP * 2.;
        let half = (w - 8.) * 0.5;
        let (x, y, width, h) = match self {
            Self::Close => (GAP, 8., CASE_WIDTH, 32.),
            Self::Guide => (NAMES, 8., WIDTH - NAMES - GAP, 32.),
            Self::Case(i) => (GAP, TOP + i as f32 * ROW, CASE_WIDTH, ROW - 4.),
            Self::Intake(i) => (NAMES, TOP + i as f32 * ROW, NAME_WIDTH - 4., ROW - 4.),
            Self::Pair(i, j) => (
                GRID + j as f32 * CELL,
                TOP + i as f32 * ROW,
                CELL - 4.,
                ROW - 4.,
            ),
            Self::Jump => (GAP, ACTIONS, half, ROW),
            Self::Reset => (GAP + half + 8., ACTIONS, half, ROW),
            Self::Credit => (GAP, ACTIONS + 40., 148., ROW),
            Self::FundClinic => (GAP + 156., ACTIONS + 40., 160., ROW),
            Self::Revive => (GAP + 324., ACTIONS + 40., 240., ROW),
            Self::ResetOverdue => (GAP + 572., ACTIONS + 40., w - 572., ROW),
            Self::Carry(i) => {
                let pitch = (w + 8.) / CARRY_ACTIONS.len() as f32;
                (GAP + pitch * i as f32, DELIVERY, pitch - 8., ROW)
            }
            Self::Readout => (GAP, DELIVERY + 40., w, ROW),
            Self::Slider => (GAP, TRACK - 10., w, 24.),
            Self::Fill => (GAP, TRACK - 3., w, 10.),
        };
        Rect::new(x, y, x + width, y + h)
    }
    fn hit(point: Vec2) -> Option<Self> {
        if point.x < GAP || point.x > WIDTH - GAP {
            return None;
        }
        if (TOP..ACTIONS).contains(&point.y) {
            let i = ((point.y - TOP) / ROW) as usize;
            let a = if point.x < NAMES && i < REGISTRY.len() {
                Self::Case(i)
            } else if i >= PATIENTS.len() {
                return None;
            } else if point.x < GRID {
                Self::Intake(i)
            } else {
                let col = ((point.x - GRID) / CELL) as usize;
                if col >= REGISTRY.len() {
                    return None;
                }
                Self::Pair(i, col)
            };
            return a.rect().contains(point).then_some(a);
        }
        [
            Self::Close,
            Self::Jump,
            Self::Credit,
            Self::FundClinic,
            Self::Revive,
            Self::ResetOverdue,
            Self::Reset,
            Self::Slider,
        ]
        .into_iter()
        .chain((0..CARRY_ACTIONS.len()).map(Self::Carry))
        .find(|a| a.rect().contains(point))
    }
}

#[derive(Component)]
pub(super) struct Sheet;

pub(super) fn spawn(commands: &mut Commands, parent: Entity) {
    if !super::DEV_TEST_TOOLS_ENABLED {
        return;
    }
    let root = commands
        .spawn((
            ChildOf(parent),
            Sheet,
            GlobalZIndex(100),
            BackgroundColor(CHARCOAL),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                right: px(GAP),
                top: px(GAP),
                width: px(WIDTH),
                height: px(HEIGHT),
                ..default()
            },
        ))
        .id();
    let mut row = |action: Action, label: String| {
        let r = action.rect();
        let plain = matches!(
            action,
            Action::Close | Action::Readout | Action::Fill | Action::Guide
        );
        commands.spawn((
            ChildOf(root),
            action,
            Text::new(label),
            TextFont::from_font_size(FontSize::Px(if action == Action::Close {
                17.
            } else {
                14.
            })),
            TextColor(INK),
            BackgroundColor(if plain { CHARCOAL } else { CONTROL }),
            BorderColor::all(TEAL),
            Node {
                position_type: PositionType::Absolute,
                left: px(r.min.x),
                top: px(r.min.y),
                width: px(r.width()),
                height: px(r.height()),
                align_items: AlignItems::Center,
                border: UiRect::left(px(if plain { 0. } else { 4. })),
                padding: UiRect::left(px(if plain { 0. } else { 8. })),
                ..default()
            },
        ));
    };
    row(Action::Close, "DEV TEST MODE             F9  CLOSE".into());
    for (i, d) in REGISTRY.iter().enumerate() {
        let suffix = if d.steps.is_empty() {
            "PREP ONLY"
        } else {
            match d.rarity {
                cases::Rarity::Rare => "RARE",
                cases::Rarity::Uncommon => "UNCOMMON",
                cases::Rarity::Common => "COMMON",
            }
        };
        row(
            Action::Case(i),
            format!("{}   {}  /  {suffix}", i + 1, d.label),
        );
    }
    row(
        Action::Guide,
        "NAME   /   EXAM                 NUMBER   /   OPEN IN OP".into(),
    );
    for (i, p) in PATIENTS.iter().enumerate() {
        row(Action::Intake(i), p.display_role_debug.into());
        for j in 0..REGISTRY.len() {
            row(Action::Pair(i, j), (j + 1).to_string());
        }
    }
    row(Action::Jump, "JUMP TO OP".into());
    row(Action::Reset, "RESET STATE".into());
    row(Action::Credit, format!("+${TEST_CREDIT} TEST CASH"));
    row(Action::FundClinic, format!("+${TEST_CREDIT} CLINIC"));
    row(Action::Revive, "CLEAR SUSPICION / REVIVE".into());
    row(Action::ResetOverdue, "RESET OVERDUE".into());
    for (i, &(_, label)) in CARRY_ACTIONS.iter().enumerate() {
        row(Action::Carry(i), label.into());
    }
    row(Action::Readout, String::with_capacity(48));
    row(Action::Slider, String::new());
    row(Action::Fill, String::new());
}

// Park the entire live workspace, including the original physics worlds. No
// day, seat, patient, tool purchase or paid invoice leaves this sandbox.
fn jump(
    work: &mut Workspace,
    panel: &mut Panel,
    def: &'static CaseDef,
    person: super::patients::CharacterProfile,
    room: Room3d,
) {
    let seed = work.case.record.seed;
    let zone = if def.site().regions.contains(&work.case.zone()) {
        work.case.zone()
    } else {
        def.site().regions[seed as usize % def.site().regions.len()]
    };
    let mut demo = Workspace {
        case: cases::Case::from_def(seed, def, zone),
        preview: Some(crate::career::Career::new(false)),
        test_cash: Some(panel.funds),
        notice: (def.label, 1.5),
        ..default()
    };
    demo.case.record.character = person;
    if room == Room3d::Op {
        demo.case.practice = true;
        demo.case.exam.vitals.xray(zone);
        demo.case.exam.located = true;
        let plan = &mut demo.case.plan;
        plan.located = true;
        if !def.steps.is_empty() {
            while !plan.done() && plan.current().phase == Phase::Prep {
                plan.finish();
            }
        }
    }
    demo.loaned.extend_from_slice(&tools::CATALOG);
    let mut old = std::mem::replace(work, demo);
    if panel.parked.is_none() {
        old.bench.release();
        old.exam_bench.release();
        panel.parked = Some(Box::new(old));
    }
}

fn adjust_clinic(
    action: Action,
    work: &mut Workspace,
    game: &mut crate::game::Game,
    hub: &mut super::clinic_hub::ClinicState,
) {
    let c = work.preview.as_mut().unwrap_or(&mut game.c);
    if !c.survival.active {
        return;
    }
    let mut replace = false;
    match action {
        Action::Revive => {
            let down = c.survival.shutdown.take().is_some();
            c.heat = 0;
            if down {
                c.survival.rent_overdue_warnings = 0;
                c.survival.arrears = 0;
                // The last invoice may have revoked the license before rent.
                c.close_clinic_day();
                replace = !c.day_complete();
            }
        }
        Action::ResetOverdue => {
            c.survival.rent_overdue_warnings = 0;
            c.survival.arrears = 0;
        }
        // Explicit test grants do not count as patient revenue.
        Action::FundClinic => c.cash = c.cash.saturating_add(TEST_CREDIT),
        _ => return,
    }
    hub.sync_balance(c);
    if work.preview.is_none() {
        game.save();
    }
    if replace {
        let preview = work.preview.take();
        *work = Workspace::default();
        work.enter(game);
        if preview.is_some() {
            work.preview = preview;
        }
        *hub = default();
        hub.arrive(work, game);
    }
}

impl Panel {
    pub(super) fn blocking(&self) -> bool { self.open || self.consumed }
}

pub(super) fn unblocked(panel: Res<Panel>) -> bool {
    !panel.open && !panel.consumed
}

#[allow(clippy::too_many_arguments)]
pub(super) fn input(
    mut commands: Commands,
    mut panel: ResMut<Panel>,
    mut tune: ResMut<DevTuneSettings>,
    mut work: ResMut<Workspace>,
    mut mode: ResMut<Mode>,
    mut rig: ResMut<Rig>,
    mut rooms: ResMut<Rooms>,
    mut clinic: ResMut<Clinic>,
    mut hub: ResMut<super::clinic_hub::ClinicState>,
    table: Res<TablePlacement>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    if !super::DEV_TEST_TOOLS_ENABLED || !mode.active() || !mode.loaded || clinic.smoke {
        return;
    }
    panel.consumed = false;
    let toggle = window.focused
        && keys.just_pressed(KeyCode::F9)
        && !keys.pressed(KeyCode::ShiftLeft)
        && !keys.pressed(KeyCode::ShiftRight);
    let click = window.focused && mouse.just_pressed(MouseButton::Left);
    let escape = window.focused && keys.just_pressed(KeyCode::Escape);
    if toggle || (panel.open && escape) {
        panel.open = !panel.open;
        panel.consumed = true;
        work.case.plan.stitches_mut().cancel();
        work.case.plan.incision.cancel();
        work.case.plan.drop_forceps();
    }
    if panel.open {
        let viewport = viewport(window.size());
        let scale = ui::scale(viewport.size());
        let pos = window.cursor_position().map(|p| {
            (p - viewport.min) / scale - vec2(viewport.width() / scale - WIDTH - GAP, GAP)
        });
        panel.hover = pos.and_then(Action::hit);
        if click && let Some(action) = panel.hover {
            match action {
                Action::Case(_)
                | Action::Pair(..)
                | Action::Intake(_)
                | Action::Jump
                | Action::Reset => {
                    let def = match action {
                        Action::Case(i) | Action::Pair(_, i) => &REGISTRY[i],
                        _ => work.case.def,
                    };
                    let person = match action {
                        Action::Pair(i, _) | Action::Intake(i) => &PATIENTS[i],
                        _ => work.case.record.character,
                    };
                    let room = if matches!(action, Action::Intake(_)) {
                        Room3d::Exam
                    } else {
                        Room3d::Op
                    };
                    if action == Action::Reset {
                        panel.funds = 0;
                    }
                    if panel.parked.is_none() {
                        panel.origin = Some((std::mem::take(&mut *rig), mode.menu));
                    }
                    jump(&mut work, &mut panel, def, person, room);
                    mode.menu = ui::MenuState::Hidden;
                    rig.enter(room);
                    rig.go(
                        if room == Room3d::Exam {
                            Station::Clipboard
                        } else {
                            Station::Patient
                        },
                        &table,
                    );
                    rooms.show(&mut commands, Some(room));
                    panel.open = false;
                    panel.consumed = true;
                }
                Action::Credit => {
                    panel.funds = panel.funds.saturating_add(TEST_CREDIT);
                    if work.test_cash.is_some() {
                        work.test_cash = Some(panel.funds);
                    }
                }
                Action::Revive | Action::ResetOverdue | Action::FundClinic => {
                    let live = panel.parked.as_deref_mut().unwrap_or(&mut work);
                    adjust_clinic(action, live, &mut clinic.game, &mut hub);
                }
                Action::Carry(i) => panel.carry_request = Some(CARRY_ACTIONS[i].0),
                Action::Close => {
                    panel.open = false;
                    panel.consumed = true;
                }
                _ => {}
            }
        }
        if let Some(p) = pos
            && (tune.dragging || (click && panel.hover == Some(Action::Slider)))
        {
            let r = Action::Slider.rect();
            tune.drag((p.x - r.min.x) / r.width());
        }
    } else if panel.parked.is_some() && !panel.consumed && window.focused {
        let back = escape && !rig.zoomed() && rig.locked()
            || click && ui::button_at(&window, &rig, &work.case) == Some(ui::Button::Back)
            || rig
                .pending
                .is_some_and(|door| !(rig.room == Room3d::Exam && door == Station::OpDoor))
            || keys.just_pressed(KeyCode::F7);
        if back {
            *work = *panel.parked.take().unwrap();
            work.case.rebuild = true;
            if let Some((origin, menu)) = panel.origin.take() {
                *rig = origin;
                mode.menu = menu;
            }
            rooms.show(&mut commands, Some(rig.room));
            panel.consumed = true;
        }
    }
    if (!window.focused || !panel.open || !mouse.pressed(MouseButton::Left))
        && let Some(value) = tune.release()
    {
        println!("[DEV] blood_amount = {:.2}", value);
        info!("[DEV] blood_amount = {:.2}", value);
    }
    if work.case.plan.loss.visual_amount != tune.blood_amount {
        work.case.plan.loss.visual_amount = tune.blood_amount;
    }
}

pub(super) fn render(
    panel: Res<Panel>,
    tune: Res<DevTuneSettings>,
    work: Res<Workspace>,
    mut root: Query<&mut Node, With<Sheet>>,
    mut rows: Query<(&Action, &mut Node, &mut BackgroundColor, &mut Text), Without<Sheet>>,
    mut last: Local<Option<(i32, u32)>>,
) {
    let Ok(mut sheet) = root.single_mut() else {
        return;
    };
    let display = if panel.open {
        Display::Flex
    } else {
        Display::None
    };
    if sheet.display != display {
        sheet.display = display;
    }
    if !panel.open {
        return;
    }
    let funds = panel.funds
        - if work.test_cash.is_some() {
            work.case.plan.blade_fee()
        } else {
            0
        };
    let key = Some((funds, tune.blood_amount.to_bits()));
    for (&action, mut node, mut color, mut label) in &mut rows {
        let mut buf = [0; 48];
        let caption = match action {
            Action::Readout if *last != key => Some(super::displays::caption(
                &mut buf,
                format_args!("BLOOD AMOUNT  {:.2} X    TEST ${funds}", tune.blood_amount),
            )),
            _ => None,
        };
        if let Some(value) = caption {
            label.0.clear();
            label.0.push_str(value);
        }
        let fill = match action {
            Action::Fill => {
                let fraction = (tune.blood_amount - MIN_BLOOD) / (MAX_BLOOD - MIN_BLOOD);
                let width = px((fraction * action.rect().width()).max(4.));
                if node.width != width {
                    node.width = width;
                }
                AMBER
            }
            Action::Readout | Action::Guide => CHARCOAL,
            Action::Intake(i) if work.case.record.character.id == PATIENTS[i].id => TEAL,
            _ if panel.hover == Some(action) => TEAL,
            Action::Close => CHARCOAL,
            _ => CONTROL,
        };
        color.set_if_neq(BackgroundColor(fill));
    }
    *last = key;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_clinic_controls_restore_a_blocked_day_and_leave_test_cash_alone() {
        use crate::economy::{SHUTDOWN_SUSPICION_LIMIT, Shutdown};
        let mut game = crate::game::Game::new(None);
        let mut work = Workspace::default();
        let mut hub = super::super::clinic_hub::ClinicState::default();
        work.new_clinic(&mut game);
        game.c.cases = 1;
        game.c.survival.arrears = 17;
        game.c.survival.rent_overdue_warnings = 1;
        game.c.heat = SHUTDOWN_SUSPICION_LIMIT;
        game.c.check_license();
        hub.arrive(&mut work, &mut game);
        assert!(hub.day_complete());
        let before = game.c.cash;
        for action in [Action::ResetOverdue, Action::FundClinic, Action::Revive] {
            assert_eq!(Action::hit(action.rect().center()), Some(action));
            adjust_clinic(action, &mut work, &mut game, &mut hub);
        }
        assert!(work.test_cash.is_none());
        assert_eq!(
            (game.c.cash, game.c.heat, game.c.cases),
            (before + TEST_CREDIT, 0, 1)
        );
        assert_eq!(
            (
                game.c.survival.arrears,
                game.c.survival.rent_overdue_warnings
            ),
            (0, 0)
        );
        assert!(!hub.day_complete());
        assert_eq!(game.checkpoint.as_ref(), Some(&game.c));
        game.c.cases = crate::career::PATIENTS_PER_DAY as i32;
        game.c.survival.shutdown = Some(Shutdown::LicenseRevoked);
        adjust_clinic(Action::Revive, &mut work, &mut game, &mut hub);
        assert!(hub.day_complete() && game.c.survival.ledger.closed);
        let once = game.c.clone();
        adjust_clinic(Action::Revive, &mut work, &mut game, &mut hub);
        assert_eq!(game.c, once);
    }

    #[test]
    fn f9_input_jumps_funds_tunes_and_restores_the_original_workspace() {
        if !super::super::DEV_TEST_TOOLS_ENABLED {
            return;
        }
        let (mut app, seed) = cases::tests::field_app();
        let root = app.world_mut().spawn_empty().id();
        spawn(&mut app.world_mut().commands(), root);
        app.init_resource::<Panel>()
            .init_resource::<DevTuneSettings>()
            .insert_resource(Mode {
                active: true,
                loaded: true,
                menu: ui::MenuState::Main,
                ..default()
            })
            .add_systems(PreUpdate, input)
            .add_systems(Update, render);
        let toggle = |app: &mut App| {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::F9);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
        };
        let click = |app: &mut App, action: Action| {
            let world = app.world_mut();
            let mut window = world.query::<&mut Window>().single_mut(world).unwrap();
            let scale = ui::scale(window.size());
            let p = vec2(window.width() / scale - WIDTH - GAP, GAP) + action.rect().center();
            window.set_cursor_position(Some(p * scale));
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .reset_all();
            app.update();
        };
        toggle(&mut app);
        assert!(app.world().resource::<Panel>().open);
        for (i, &(request, _)) in CARRY_ACTIONS.iter().enumerate() {
            click(&mut app, Action::Carry(i));
            let mut panel = app.world_mut().resource_mut::<Panel>();
            assert_eq!(panel.carry_request.take(), Some(request));
            assert!(panel.open && panel.parked.is_none());
            assert_eq!(panel.funds, 0);
        }
        click(&mut app, Action::Credit);
        let row = REGISTRY
            .iter()
            .position(|d| !d.site().profile.hazards.is_empty())
            .unwrap();
        let initial = app.world().resource::<Workspace>().case.record.character.id;
        let alternate = PATIENTS.iter().position(|p| p.id != initial).unwrap();
        click(&mut app, Action::Intake(alternate));
        assert_eq!(
            app.world().resource::<Workspace>().case.record.character.id,
            PATIENTS[alternate].id
        );
        assert!(app.world().resource::<Rig>().room == Room3d::Exam);
        toggle(&mut app);
        click(&mut app, Action::Pair(alternate, row));
        assert!(app.world().resource::<Rig>().room == Room3d::Op);
        assert_eq!(
            app.world().resource::<Workspace>().case.record.character.id,
            PATIENTS[alternate].id
        );
        toggle(&mut app);
        click(&mut app, Action::Case(row));
        let work = app.world().resource::<Workspace>();
        assert!(work.case.plan.cutting() && work.case.show_film() && !work.case.rebuild);
        assert!(work.bench.has(tools::PRECISION.tool) && work.bench.has(tools::CHEAP.tool));
        assert_eq!(work.test_cash, Some(TEST_CREDIT));
        assert!(!app.world().resource::<Panel>().open);
        {
            let mut work = app.world_mut().resource_mut::<Workspace>();
            let plan = &mut work.case.plan;
            let anatomy = &plan.spec.anatomy;
            let z = anatomy.hazards[0].center.z;
            let h = anatomy.half.x;
            plan.choose_blade(tools::PRECISION.tool);
            for _ in 0..2 {
                plan.use_field(Some(vec2(-h, z)), true, true, 0.016, TEST_CREDIT);
                plan.use_field(Some(vec2(h, z)), false, true, 0.016, TEST_CREDIT);
                plan.use_field(None, false, false, 0.016, TEST_CREDIT);
            }
            assert!(plan.interrupted() && plan.blade_fee() == tools::PRECISION.use_cost);
        }
        toggle(&mut app);
        click(&mut app, Action::Slider);
        assert_eq!(
            app.world()
                .resource::<Workspace>()
                .case
                .plan
                .loss
                .visual_amount,
            2.05
        );
        assert!(!app.world().resource::<DevTuneSettings>().dragging);
        click(&mut app, Action::Reset);
        let reset = app.world().resource::<Workspace>();
        assert_eq!(reset.test_cash, Some(0));
        assert!(reset.case.plan.summary.complications.is_empty() && !reset.case.plan.interrupted());
        assert_eq!(reset.case.plan.blade_fee(), 0);
        app.world_mut().resource_mut::<Rig>().pending = Some(Station::ExamDoor);
        app.update();
        let work = app.world().resource::<Workspace>();
        assert_eq!(work.test_cash, None);
        assert_eq!(work.case.record.seed, seed);
        assert_eq!(work.case.record.character.id, initial);
        assert!(app.world().resource::<Mode>().menu == ui::MenuState::Main);
    }

    #[test]
    fn drag_is_bounded_and_only_the_release_edge_reports() {
        let mut tune = DevTuneSettings::default();
        assert_eq!(tune.blood_amount, 1.);
        assert_eq!(tune.release(), None);
        tune.drag(-2.);
        assert_eq!(tune.blood_amount, MIN_BLOOD);
        tune.drag(0.5);
        assert_eq!(tune.blood_amount, 2.05);
        tune.drag(3.);
        tune.drag(f32::NAN);
        assert_eq!(tune.release(), Some(MAX_BLOOD));
        assert_eq!(tune.release(), None);
        tune.drag(0.);
        assert_eq!(tune.release(), Some(MIN_BLOOD));
    }

    #[test]
    fn each_character_case_cell_is_clickable_and_isolated() {
        let mut work = Workspace::default();
        let mut panel = Panel::default();
        for (i, p) in PATIENTS.iter().enumerate() {
            let name = Action::Intake(i);
            assert!(Action::hit(name.rect().center()) == Some(name));
            for (j, d) in REGISTRY.iter().enumerate() {
                let cell = Action::Pair(i, j);
                assert!(Action::hit(cell.rect().center()) == Some(cell));
                work.case.plan.summary.cut.trauma = 4.;
                jump(&mut work, &mut panel, d, p, Room3d::Op);
                assert!(std::ptr::eq(work.case.def, d));
                assert_eq!(work.case.record.character.id, p.id);
                assert!(work.case.plan.patient_line(&p.dialogue).is_none());
                assert!(work.case.record.receipt.is_none() && !work.case.plan.summary.incident());
            }
        }
        assert!(HEIGHT + GAP * 2. <= 496. && WIDTH + GAP * 2. <= 1144.);
    }

    #[test]
    fn every_case_button_rebuilds_an_isolated_procedure() {
        let mut work = Workspace::default();
        let mut panel = Panel::default();
        let original = work.case.record.seed;
        for (i, def) in REGISTRY.iter().enumerate() {
            let at = Action::Case(i).rect().center();
            assert!(Action::hit(at) == Some(Action::Case(i)));
            work.case.plan.summary.fees = 35;
            work.case.plan.summary.cut.trauma = 7.;
            work.case.plan.incision.mark = 1.;
            let person = work.case.record.character;
            jump(&mut work, &mut panel, def, person, Room3d::Op);
            assert!(std::ptr::eq(work.case.def, def));
            assert!(work.case.active(Room3d::Op) && work.case.rebuild);
            assert_eq!(work.test_cash, Some(panel.funds));
            let plan = &work.case.plan;
            assert_eq!(plan.current().phase == Phase::Prep, def.steps.is_empty());
            assert!(plan.located && !plan.interrupted() && plan.summary.complications.is_empty());
            assert!(plan.summary.used.is_empty() && plan.summary.shortcuts.closure.is_none());
            assert_eq!(
                (
                    plan.blade_fee(),
                    plan.summary.cut.trauma,
                    plan.incision.mark,
                    plan.closure.count()
                ),
                (0, 0., 0., 0)
            );
            panel.funds += TEST_CREDIT;
        }
        let live = panel.parked.unwrap();
        assert_eq!(live.case.record.seed, original);
        assert_eq!(live.test_cash, None);
        assert_eq!(live.case.plan.blade_fee(), 35);
    }
}
