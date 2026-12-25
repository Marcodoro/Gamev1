//! Native, modal instrument for playtesting. No live patient or Career edits.
use super::{
    AMBER, CHARCOAL, Clinic, Mode, Rig, Room3d, Rooms, Station, TEAL, Workspace,
    cases::{self, CaseDef, REGISTRY},
    procedure::Phase,
    scene::TablePlacement,
    tools, ui, viewport,
};
use bevy::prelude::*;

pub(super) const MIN_BLOOD: f32 = 0.10;
pub(super) const MAX_BLOOD: f32 = 4.;
const TEST_CREDIT: i32 = 500;
const WIDTH: f32 = 376.;
const GAP: f32 = 16.;
const TOP: f32 = 48.;
const ROW: f32 = 32.;
const ACTIONS: f32 = TOP + ROW * REGISTRY.len() as f32 + 8.;
const TRACK: f32 = ACTIONS + 126.;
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
    open: bool,
    consumed: bool,
    hover: Option<Action>,
    parked: Option<Box<Workspace>>,
    origin: Option<(Rig, ui::MenuState)>,
    funds: i32,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Close,
    Case(usize),
    Jump,
    Credit,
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
            Self::Close => (GAP, 8., w, 32.),
            Self::Case(i) => (GAP, TOP + i as f32 * ROW, w, ROW - 4.),
            Self::Jump => (GAP, ACTIONS, half, ROW),
            Self::Reset => (GAP + half + 8., ACTIONS, half, ROW),
            Self::Credit => (GAP, ACTIONS + 40., w, ROW),
            Self::Readout => (GAP, ACTIONS + 80., w, ROW),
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
            let a = Self::Case(i);
            return (i < REGISTRY.len() && a.rect().contains(point)).then_some(a);
        }
        [
            Self::Close,
            Self::Jump,
            Self::Credit,
            Self::Reset,
            Self::Slider,
        ]
        .into_iter()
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
        let plain = matches!(action, Action::Close | Action::Readout | Action::Fill);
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
        row(Action::Case(i), format!("{}  /  {suffix}", d.label));
    }
    row(Action::Jump, "JUMP TO OP".into());
    row(Action::Reset, "RESET STATE".into());
    row(Action::Credit, String::with_capacity(48));
    row(Action::Readout, String::with_capacity(48));
    row(Action::Slider, String::new());
    row(Action::Fill, String::new());
}

// Park the entire live workspace, including the original physics worlds. No
// day, seat, patient, tool purchase or paid invoice leaves this sandbox.
fn jump(work: &mut Workspace, panel: &mut Panel, def: &'static CaseDef) {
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
    demo.case.practice = true;
    demo.case.exam.vitals.xray(zone);
    demo.case.exam.located = true;
    demo.case.plan.located = true;
    demo.case.scan_result = false;
    let plan = &mut demo.case.plan;
    if !def.steps.is_empty() {
        while !plan.done() && plan.current().phase == Phase::Prep {
            plan.finish();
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
    clinic: Res<Clinic>,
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
                Action::Case(_) | Action::Jump | Action::Reset => {
                    let def = if let Action::Case(i) = action {
                        &REGISTRY[i]
                    } else {
                        work.case.def
                    };
                    if action == Action::Reset {
                        panel.funds = 0;
                    }
                    if panel.parked.is_none() {
                        panel.origin = Some((std::mem::take(&mut *rig), mode.menu));
                    }
                    jump(&mut work, &mut panel, def);
                    mode.menu = ui::MenuState::Hidden;
                    rig.enter(Room3d::Op);
                    rig.go(Station::Patient, &table);
                    rooms.show(&mut commands, Some(Room3d::Op));
                    panel.open = false;
                    panel.consumed = true;
                }
                Action::Credit => {
                    panel.funds = panel.funds.saturating_add(TEST_CREDIT);
                    if work.test_cash.is_some() {
                        work.test_cash = Some(panel.funds);
                    }
                }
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
            || rig.pending.is_some()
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
            Action::Credit if *last != key => Some(super::displays::caption(
                &mut buf,
                format_args!("+${TEST_CREDIT} TEST CASH      BALANCE ${funds}"),
            )),
            Action::Readout if *last != key => Some(super::displays::caption(
                &mut buf,
                format_args!("BLOOD AMOUNT   {:.2} X", tune.blood_amount),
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
            Action::Readout => CHARCOAL,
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
        click(&mut app, Action::Credit);
        let row = REGISTRY
            .iter()
            .position(|d| !d.site().profile.hazards.is_empty())
            .unwrap();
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
            jump(&mut work, &mut panel, def);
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
