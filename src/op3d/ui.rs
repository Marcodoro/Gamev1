use bevy::prelude::*;
use bevy::ui::{DeprecatedInteraction as Interaction, FocusPolicy};

use super::{AMBER, CHARCOAL, Clinic, OpRoot, Room3d, TEAL, Workspace, camera::{Rig, Station},
    chart::{Fees, Path}, viewport, exam, patient::TreatmentZone, tools::ToolTier};

const MARGIN: f32 = 16.;
const GAP: f32 = 8.;
const HEIGHT: f32 = 48.;
const UI_SCALE: f32 = 1.12;
const BACK_WIDTH: f32 = 96.;
const NAV_WIDTH: f32 = 136.;
const NEXT_WIDTH: f32 = 164.;
const CONTROL: Color = Color::srgb_u8(40,54,55);
const INK: Color = Color::srgb_u8(232, 230, 220);
// Keep the work area wide enough for the chart and cue row.
pub(super) fn scale(size: Vec2) -> f32 {
    (UI_SCALE * (size.x / 1280.).min(size.y / 720.)).clamp(0.9, 3.0)
        .min(size.x / 1144.).min(size.y / 496.).max(0.01)
}

pub(super) fn resize(window: Single<&Window>, mut ui: ResMut<UiScale>,
    mut backdrop: Single<&mut Node, With<OpRoot>>, mut previous: Local<Vec2>) {
    let window = window.size();
    if *previous == window { return; }
    *previous = window;
    let bounds = viewport(window);
    let value = scale(bounds.size());
    if ui.0 != value { ui.0 = value; }
    backdrop.left = px(bounds.min.x / value);
    backdrop.top = px(bounds.min.y / value);
    backdrop.width = px(bounds.width() / value);
    backdrop.height = px(bounds.height() / value);
}

#[expect(clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn feedback(
    mut clinic: ResMut<Clinic>,
    mut controls: Query<(Ref<Interaction>, &mut BackgroundColor), Or<(With<MenuRow>,With<Button>)>>,
) {
    for (state, mut bg) in &mut controls {
        if !state.is_changed() { continue; }
        let fill = match *state {
            Interaction::Pressed => {
                clinic.game.effects.push((401, 0.38));
                Color::srgb_u8(22, 62, 53)
            }
            Interaction::Hovered => TEAL,
            Interaction::None => CONTROL,
        };
        bg.set_if_neq(BackgroundColor(fill));
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuState { #[default] Hidden, Main, Saved, Legacy, Running, ConfirmRestart, Settings }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuAction { Continue, NewGame, Restart, Enter(Room3d), Settings, Window, Audio, Gore, Resolution, Fps, Back }

pub(super) fn title(game: &crate::game::Game) -> MenuState {
    use crate::game::Page;
    if matches!(game.page, Page::Title | Page::Start)
        && game.checkpoint.as_ref().is_some_and(|c| c.assigned && c.paid == 0
            && (c.survival.active || (!c.lost() && c.ending().is_none()))) {
        if game.checkpoint.as_ref().is_some_and(|c| c.survival.active) {
            MenuState::Saved
        } else {
            MenuState::Legacy
        }
    } else if game.c.survival.active && matches!(game.page, Page::Desk | Page::Report) {
        MenuState::Running
    } else { MenuState::Main }
}

impl MenuState {
    fn actions(self) -> &'static [MenuAction] {
        use MenuAction::*;
        match self {
            Self::Hidden => &[],
            Self::Saved => &[Continue, NewGame, Settings],
            Self::Legacy => &[Continue, Settings],
            Self::Running => &[Enter(Room3d::ClinicHub), NewGame, Settings],
            // Back occupies the old New Game row, including on a double click.
            Self::ConfirmRestart => &[Back, Restart],
            Self::Main => &[Enter(Room3d::ClinicHub), Settings],
            Self::Settings => &[Window, Audio, Gore, Resolution, Fps, Back],
        }
    }
}

#[test]
fn play_opens_the_clinic_floor() {
    assert!(matches!(MenuState::Main.actions().first(),Some(MenuAction::Enter(Room3d::ClinicHub))));
    assert!(matches!(MenuState::Saved.actions().first(),Some(MenuAction::Continue)));
    assert!(matches!(MenuState::ConfirmRestart.actions(), [MenuAction::Back,MenuAction::Restart]));
    let mut game=crate::game::Game::new(None);
    game.c.assigned=true;
    game.save();
    assert!(title(&game)==MenuState::Legacy);
    assert!(!title(&game).actions().contains(&MenuAction::NewGame));
    game.c.begin_survival();
    game.save();
    assert!(title(&game).actions().contains(&MenuAction::NewGame));
}

const INSET: f32 = 24.;
const ROW_WIDTH: f32 = 272.;
const ROW_HEIGHT: f32 = 56.;
fn stack_height(state: MenuState) -> f32 {
    (ROW_HEIGHT + GAP)*state.actions().len() as f32 - GAP
}

pub(super) fn menu_hit(window: &Window, state: MenuState) -> Option<MenuAction> {
    let bounds = viewport(window.size());
    let s = scale(bounds.size());
    let p = (window.cursor_position()? - bounds.min) / s
        - vec2(INSET, bounds.height() / s - INSET - stack_height(state));
    state.actions().iter().copied().enumerate().find_map(|(i, action)| {
        let y = i as f32 * (ROW_HEIGHT + GAP);
        Rect::new(0., y, ROW_WIDTH, y + ROW_HEIGHT).contains(p).then_some(action)
    })
}

#[derive(Component)]
pub(super) struct MenuRow(usize);

#[derive(Component)]
pub(super) struct Layer { menu: bool }

#[derive(Component)]
pub(super) struct TitleStack;

pub(super) fn menu(
    rig: Res<Rig>, mode: Res<super::Mode>, clinic: Res<Clinic>, warm: Res<super::Warmup>, level: Res<super::fx::GoreLevel>,
    transition:Option<Res<super::clinic_fps::LocalView>>,
    mut layers: Query<(&Layer, &mut Node,Has<TitleStack>)>,
    mut rows: Query<(&MenuRow, &mut Text, &mut Node), Without<Layer>>,
) {
    let open = mode.menu != MenuState::Hidden;
    for (layer, mut node,stack) in &mut layers {
        if stack && open && node.height != px(stack_height(mode.menu)) {
            node.height = px(stack_height(mode.menu));
        }
        let display = if layer.menu == open && (open || rig.room!=Room3d::ClinicHub && !transition.as_ref().is_some_and(|v|v.gliding())) { Display::Flex } else { Display::None };
        if node.display != display { node.display = display; }
    }
    if !open { return; }
    for (row, mut text, mut node) in &mut rows {
        if !warm.ready {
            let display = if row.0==0 { Display::Flex } else { Display::None };
            if node.display != display { node.display = display; }
            if row.0==0 && text.0 != "LOADING" { text.0 = "LOADING".into(); }
            continue;
        }
        let Some(&action) = mode.menu.actions().get(row.0) else {
            if node.display != Display::None { node.display = Display::None; }
            continue;
        };
        if node.display != Display::Flex { node.display = Display::Flex; }
        let label = match action {
            MenuAction::Continue => "CONTINUE CLINIC",
            MenuAction::NewGame => "NEW GAME",
            MenuAction::Restart => "REPLACE SAVE",
            MenuAction::Back if mode.menu == MenuState::ConfirmRestart => "KEEP CLINIC",
            MenuAction::Enter(Room3d::ClinicHub) if clinic.game.checkpoint.is_none() => "NEW GAME",
            MenuAction::Enter(Room3d::ClinicHub) => "PLAY CLINIC",
            MenuAction::Enter(Room3d::Office) => "OFFICE ROOM",
            MenuAction::Enter(Room3d::Op) => "OP ROOM",
            MenuAction::Enter(Room3d::Exam) => "EXAM ROOM",
            MenuAction::Settings => "SETTINGS",
            MenuAction::Window if clinic.game.prefs.fullscreen => "WINDOW: FULLSCREEN",
            MenuAction::Window => "WINDOW: WINDOWED",
            MenuAction::Audio => if clinic.muted { "AUDIO: OFF" } else { "AUDIO: ON" },
            MenuAction::Gore => if *level == super::fx::GoreLevel::Mild { "LOSS FX: MILD" } else { "LOSS FX: OFF" },
            MenuAction::Resolution => match clinic.game.prefs.resolution {
                super::SceneResolution::Native => "RES: NATIVE",
                super::SceneResolution::P360 => "RES: 360P",
                super::SceneResolution::P270 => "RES: 270P",
            },
            MenuAction::Fps => if mode.hide_fps { "FPS: OFF" } else { "FPS: ON" },
            MenuAction::Back => "BACK",
        };
        if text.0 != label { text.0 = label.into(); }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Button {
    Back,
    Overview,
    Office,
    Exam,
    Next,
    Chart,
    Shirt,
    Spot,
}

impl Button {
    fn visible(self, rig: &Rig, case:&super::cases::Case) -> bool {
        let done=case.done();
        if done && case.record.receipt.is_some() && case.active(rig.room) { return self == Self::Back; }
        match self {
            Self::Back => true,
            Self::Overview => rig.zoomed(),
            Self::Office | Self::Exam => false, // Physical doors take over navigation.
            Self::Next => done && !case.exam.submitted && rig.room != Room3d::Office && rig.locked(),
            Self::Shirt | Self::Spot => !done && rig.room==Room3d::Exam && rig.station==Station::Patient
                && !rig.expanded && (self==Self::Shirt || case.visible() && !case.spotted && !case.exam.submitted),
            Self::Chart => !done && (rig.station==Station::Monitor || rig.room==Room3d::Exam && rig.station==Station::Patient),
        }
    }

    fn rect(self, zoomed: bool) -> Rect {
        let back = if zoomed { BACK_WIDTH } else { 208. };
        let (left, width) = match self {
            Self::Back => (MARGIN, back),
            Self::Overview | Self::Office => (MARGIN + back + GAP, NAV_WIDTH),
            Self::Exam => (MARGIN + back + GAP * 2. + NAV_WIDTH, NAV_WIDTH),
            Self::Shirt => (408.,168.),
            Self::Spot => (584.,184.),
            Self::Chart => (MARGIN + back + GAP * 2. + NAV_WIDTH, NAV_WIDTH),
            Self::Next if zoomed => (MARGIN + back + GAP * 2. + NAV_WIDTH, NEXT_WIDTH),
            Self::Next => (MARGIN + back + GAP * 3. + NAV_WIDTH * 2., NEXT_WIDTH),
        };
        Rect::new(left, MARGIN, left + width, MARGIN + HEIGHT)
    }
}

#[derive(Component, Clone, Copy)]
pub(super) enum Field {
    Hint,
    Station,
    Turn,
    Transfer,
    Zoom,
    Close,
    Exit,
    Cash,
    Price,
    Tier,
}

#[derive(Component)]
pub(super) struct Keycap;

pub(super) fn button_at(window: &Window, rig: &Rig, case:&super::cases::Case) -> Option<Button> {
    if rig.room==Room3d::ClinicHub {return None;}
    let bounds = viewport(window.size());
    let point = (window.cursor_position()? - bounds.min) / scale(bounds.size());
    [Button::Back, Button::Overview, Button::Office, Button::Exam, Button::Next, Button::Chart,Button::Shirt,Button::Spot].into_iter()
        .find(|b| b.visible(rig, case) && b.rect(rig.zoomed() && case.record.receipt.is_none()).contains(point))
}


// Compile-time input. Only the canonical heading is scanned, once at UI creation.
fn menu_version() -> &'static str {
    include_str!("../../docs/OP3D_PROGRESS.md")
        .lines()
        .next()
        .and_then(|line| line.split_once("Minor_Complications"))
        .and_then(|(_, suffix)| suffix.split_whitespace().next())
        .expect("OP3D_PROGRESS.md must name the game version in its heading")
}

#[test]
fn version_matches_the_handover_heading() {
    let v = menu_version();
    let mut parts = v.strip_prefix('v').unwrap().split('.');
    assert!((0..4).all(|_| parts.next().unwrap().parse::<u16>().is_ok()) && parts.next().is_none());
    assert!(
        include_str!("../../docs/OP3D_PROGRESS.md")
            .lines()
            .next()
            .unwrap()
            .contains(&format!("Minor_Complications{v} "))
    );
}

pub(super) fn spawn(commands: &mut Commands, display: Entity, image: Handle<Image>,
    vitals: Handle<Image>, images: &mut Assets<Image>) {
    let font = TextFont::from_font_size(FontSize::Px(18.));
    let small = TextFont::from_font_size(FontSize::Px(16.));
    let backdrop = commands.spawn((
        OpRoot,
        UiTargetCamera(display),
        Visibility::Hidden,
        ImageNode { image_mode: NodeImageMode::Stretch, ..ImageNode::new(image) },
        Node { position_type: PositionType::Absolute, ..default() },
    )).id();
    super::clinic_hub::day_overview::spawn(commands,backdrop);
    super::clinic_fps::hud(commands,backdrop);
    super::onboarding::spawn(commands,backdrop,images);
    super::terminal::spawn(commands,backdrop);
    super::clinic_os::spawn(commands,backdrop);
    super::dev::spawn(commands,backdrop);
    let stack = commands.spawn((
        ChildOf(backdrop), TitleStack, Layer { menu: true },
        Node {
            position_type: PositionType::Absolute, left: px(INSET), bottom: px(INSET),
            width: px(ROW_WIDTH), height: px(stack_height(MenuState::Main)), ..default()
        },
    )).id();
    commands.spawn((
        ChildOf(stack), Text::new("MINOR\nCOMPLICATIONS"), TextColor(INK), BackgroundColor(CHARCOAL),
        TextFont::from_font_size(FontSize::Px(32.)),
        Node { position_type: PositionType::Absolute, left: px(0), bottom: percent(100), margin: UiRect::bottom(px(MARGIN)),
            width: px(ROW_WIDTH), padding: UiRect::axes(px(16),px(8)), ..default() },
    ));
    // A separate menu layer keeps the version pinned to the physical viewport.
    commands.spawn((
        ChildOf(backdrop),
        Layer { menu: true },
        Text::new(menu_version()),
        small.clone(),
        TextColor(Color::srgb_u8(174, 184, 179)),
        BackgroundColor(CHARCOAL),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(INSET),
            right: px(INSET),
            padding: UiRect::axes(px(12), px(6)),
            ..default()
        },
    ));
    for i in 0..MenuState::Settings.actions().len() {
        commands.spawn((
            ChildOf(stack), MenuRow(i), Interaction::None, Text::new(""), font.clone(), TextColor(INK),
            BackgroundColor(CONTROL),BorderColor::all(TEAL),
            Node { border: UiRect::left(px(4)),
                position_type: PositionType::Absolute, top: px(i as f32 * (ROW_HEIGHT + GAP)),
                left: px(0), width: px(ROW_WIDTH), height: px(ROW_HEIGHT),
                padding: UiRect::axes(px(16), px(12)), align_items: AlignItems::Center, ..default()
            },
        ));
    }
    let root = commands.spawn((
        ChildOf(backdrop), Layer { menu: false },
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
    )).id();
    spawn_clipboard(commands, root, &font, &small);
    let account = commands.spawn((ChildOf(root), Ledger, BackgroundColor(CHARCOAL), Node {
        position_type: PositionType::Absolute, top: px(16), right: px(112),
        flex_direction: FlexDirection::Column, padding: UiRect::axes(px(8),px(4)), ..default()
    })).id();
    for field in [Balance::Cash, Balance::Due] {
        commands.spawn((ChildOf(account),field,Text::new(String::with_capacity(64)),small.clone(),TextColor(INK)));
    }
    spawn_panels(commands,root,vitals,images);
    for (button, label) in [(Button::Back, "BACK"), (Button::Overview, "OVERVIEW"),
        (Button::Office, "OFFICE"), (Button::Exam, "EXAM ROOM"), (Button::Next, "NEXT PATIENT"),(Button::Chart,"EXPANDED"),
        (Button::Shirt,"LIFT SHIRT"),(Button::Spot,"CONFIRM FINDING")] {
        let rect = button.rect(false);
        commands.spawn((
            ChildOf(root),
            button, Interaction::None,
            BackgroundColor(CONTROL),BorderColor::all(TEAL),
            Node { border: UiRect::left(px(4)),
                position_type: PositionType::Absolute,
                left: px(rect.min.x),
                top: px(rect.min.y),
                width: px(rect.width()),
                height: px(rect.height()),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            children![(Text::new(label), font.clone(), TextColor(INK), FocusPolicy::Pass, Caption(button))],
        ));
    }
    commands.spawn((
        ChildOf(root), Field::Station, Text::new(""), small.clone(),
        TextColor(INK), BackgroundColor(CHARCOAL),
        Node { position_type: PositionType::Absolute, top: px(MARGIN + GAP),
            padding: UiRect::axes(px(GAP), px(4)), ..default() },
    ));
    let cues = commands.spawn((ChildOf(root), BackgroundColor(CHARCOAL), Node {
        margin: UiRect::bottom(px(MARGIN)), align_items: AlignItems::Center,
        column_gap: px(GAP), ..default()
    })).id();
    commands.spawn((ChildOf(cues), Field::Hint, Text::new(String::with_capacity(128)), font.clone(), TextColor(INK),
        Node { padding: UiRect::axes(px(GAP), px(4)), ..default() }));
    commands.spawn((ChildOf(cues),Field::Price,Text::new(""),font.clone(),TextColor(INK),
        Node { display: Display::None, ..default() }));
    commands.spawn((ChildOf(cues),Field::Tier,Text::new(""),small.clone(),TextColor(INK),
        BackgroundColor(TEAL),Node { display: Display::None, padding: UiRect::axes(px(8),px(4)), ..default() }));
    for (field, key) in [(Field::Turn,"Q/E"), (Field::Transfer,"T"), (Field::Zoom,"SCROLL"),
        (Field::Close,"Z"), (Field::Exit,"ESC")] {
        commands.spawn((
            ChildOf(cues), field, Keycap, Text::new(key), small.clone(), TextColor(INK),
            BackgroundColor(Color::srgb_u8(63, 66, 65)),
            Node { padding: UiRect::axes(px(GAP), px(4)), ..default() },
        ));
        commands.spawn((ChildOf(cues), field, Text::new(""), font.clone(), TextColor(INK),
            Node { padding: UiRect::right(px(GAP)), ..default() }));
    }
    commands.spawn((
        ChildOf(root), Fps, Text::new(""), small.clone(), TextColor(INK),
        Node { position_type: PositionType::Absolute, top: px(MARGIN), right: px(MARGIN),
            padding: UiRect::axes(px(GAP), px(4)), ..default() },
        BackgroundColor(CHARCOAL),
    ));
    commands.spawn((
        ChildOf(root), Field::Cash, Text::new(""), font.clone(), TextColor(INK),
        Node { position_type: PositionType::Absolute, top: px(MARGIN),
            right: px(212),
            padding: UiRect::axes(px(12), px(GAP)), ..default() },
        BackgroundColor(CHARCOAL),
    ));
}

#[derive(Component)]
pub(super) struct Paper;

#[derive(Component)]
pub(super) struct Caption(Button);

pub(super) const MONITOR_ZOOM: f32 = 1.10;
pub(super) const WIDE: (u32,u32) = (384,120);
pub(super) const STRIP: (u32,u32) = (384,48);
pub(super) const REPORT: (u32,u32) = (360,232);
pub(super) const TRAY_LIST: (u32,u32) = (140,184);

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Overlay { Chart, Wide, Strip, Report, Film, Tray }

fn spawn_panels(commands: &mut Commands, root: Entity, vitals: Handle<Image>, images: &mut Assets<Image>) {
    use super::displays::{hud,Display as Face};

    for (panel,image) in [
        (Overlay::Chart,vitals),
        (Overlay::Wide,hud(commands,root,images,Face::Wide,WIDE)),
        (Overlay::Film,hud(commands,root,images,Face::Scan,(160,120))),
        (Overlay::Strip,hud(commands,root,images,Face::Strip,STRIP)),
        (Overlay::Report,hud(commands,root,images,Face::Report,REPORT)),
        (Overlay::Tray,hud(commands,root,images,Face::Tray,TRAY_LIST)),
    ] {
        let entity = commands.spawn((ChildOf(root),panel, ImageNode { image_mode: NodeImageMode::Stretch, ..ImageNode::new(image) },
            Node { display: Display::None, overflow: Overflow::clip(), position_type: PositionType::Absolute, ..default() })).id();
        if matches!(panel,Overlay::Chart|Overlay::Wide) {
            let (display,size,top,height)=if panel==Overlay::Wide {
                (Face::WideWave,(WIDE.0,36),20.,WIDE.1 as f32)
            } else { (Face::Wave,(224,20),19.,168.) };
            let wave=hud(commands,root,images,display,size);
            commands.spawn((ChildOf(entity),ImageNode { image_mode: NodeImageMode::Stretch, ..ImageNode::new(wave.clone()) },Node {
                position_type: PositionType::Absolute, left: px(0), top: percent(top*100./height),
                width: percent(100.),height: percent(size.1 as f32*100./height), ..default()
            }));
        }
    }
}

fn extent(window: &Window) -> Vec2 {
    let size = viewport(window.size()).size();
    size/scale(size)
}

fn panel_rect(kind: Overlay, size: Vec2, rig: &Rig) -> Rect {
    let (w,h) = match kind {
        Overlay::Wide => {
            // The fitted widescreen spans the two authored mounts.
            let zoom=if rig.expanded {MONITOR_ZOOM} else {1.};
            // Match camera::View::fov. Ultrawide windows expose more of
            // the room without stretching the 384 × 120 monitor overlay.
            let projected_height = size.y.min(size.x / 1.60);
            let dims=vec2(1.50,0.472)*projected_height*zoom;
            return Rect::from_center_size(size*0.5,dims);
        }
        Overlay::Strip => STRIP, Overlay::Report => REPORT, Overlay::Film => (160,120),
        Overlay::Tray => TRAY_LIST, Overlay::Chart => (224,168),
    };
    let factor: f32 = match kind {
        Overlay::Wide => unreachable!("wide panel returns its projected rectangle above"),
        Overlay::Chart if rig.expanded => 2.95,
        Overlay::Chart if rig.station==Station::Monitor => 2.25,
        Overlay::Chart => 1.65,
        Overlay::Strip => 1.68, Overlay::Film => 1.30, Overlay::Tray => 1.75, Overlay::Report => 2.10,
    };
    let dims = (vec2(w as f32,h as f32)*factor.min((size.y-144.)/h as f32)).round();
    let at = match kind {
        Overlay::Chart if rig.expanded || rig.station==Station::Monitor => (size-dims)*0.5,
        Overlay::Report => (size-dims)*0.5,
        Overlay::Strip => vec2(264.,MARGIN),
        Overlay::Film => vec2(MARGIN,112.),
        _ => vec2(size.x-dims.x-MARGIN,(size.y-dims.y)*0.5),
    };
    Rect::from_corners(at,at+dims)
}

pub(super) fn panels(window: Single<&Window>, rig: Res<Rig>, work: Res<Workspace>,
    hub: Res<super::clinic_hub::ClinicState>,
    mut overlays: Query<(&Overlay,&mut Node)>, mut labels: Query<(&Caption,&mut Text)>) {
    let active = work.case.active(rig.room);
    let patient = rig.station==Station::Patient;
    let done = work.case.done();
    for (&kind,mut node) in &mut overlays {
        let show = rig.locked() && match kind {
            Overlay::Report => done && active,
            Overlay::Wide => !done && rig.station==Station::Monitor && rig.room==Room3d::Op,
            Overlay::Chart => !done && rig.room==Room3d::Exam && (rig.station==Station::Monitor || patient && (rig.expanded || work.exam_bench.held().is_some())),
            Overlay::Strip => !done && active && patient && !(rig.room==Room3d::Exam && rig.expanded),
            Overlay::Film => !done && (active && patient && work.case.show_film() && !rig.expanded
                || rig.room == Room3d::Exam && (rig.station == Station::Monitor || rig.expanded)
                    && work.case.exam.vitals.scanned().is_some()),
            Overlay::Tray => !done && matches!(rig.station,Station::PrepTable|Station::Tray),
        };
        let display = if show { Display::Flex } else { Display::None };
        if node.display!=display { node.display=display; }
        if !show { continue; }
        let rect = panel_rect(kind,extent(&window),&rig);
        if node.width!=px(rect.width()) || node.height!=px(rect.height()) || node.left!=px(rect.min.x) || node.top!=px(rect.min.y) {
            node.left=px(rect.min.x);
            node.top=px(rect.min.y);
            node.width=px(rect.width());
            node.height=px(rect.height());
        }
    }
    for (label,mut text) in &mut labels {
        let value = match label.0 {
            Button::Back if super::onboarding::ActiveGoalStep::current(&hub,&work,rig.room)
                == Some(super::onboarding::ActiveGoalStep::Sign) => super::onboarding::ActiveGoalStep::Sign.label(),
            Button::Back if hub.day_complete() && work.test_cash.is_none() => "TOTALS",
            Button::Back => if rig.zoomed() { "CLINIC" } else { "RETURN TO CLINIC" },
            Button::Chart => if rig.expanded { "COMPACT" } else { "EXPANDED" },
            Button::Shirt => if work.case.garment.raising { "REPLACE SHIRT" } else { "LIFT SHIRT" },
            _ => continue,
        };
        if text.0!=value { text.0=value.into(); }
    }
}

pub(super) fn panel_point(window: &Window,rig: &Rig,kind: Overlay) -> Option<IVec2> {
    let bounds = viewport(window.size());
    let p = (window.cursor_position()? - bounds.min)/scale(bounds.size());
    let rect = panel_rect(kind,extent(window),rig);
    let native = if kind==Overlay::Strip { vec2(STRIP.0 as f32,STRIP.1 as f32) } else { vec2(224.,168.) };
    rect.contains(p).then_some(((p-rect.min)/rect.size()*native).as_ivec2())
}

pub(super) const PRIMARY: IRect = IRect { min: IVec2::new(248,8), max: IVec2::new(376,40) };
pub(super) const AUX: IRect = IRect { min: IVec2::new(96,24), max: IVec2::new(240,44) };
pub(super) const SITE: IRect = IRect { min: IVec2::new(96,4), max: IVec2::new(240,22) };
pub(super) const SCAN: IRect = IRect { min: IVec2::new(8,144), max: IVec2::new(216,164) };

#[derive(Component, Clone, Copy)]
pub(super) enum Choice { Ask(usize), Zone(TreatmentZone), Kit(Path), Extra(usize), Treat, Send }

#[derive(Component, Clone, Copy)]
pub(super) enum Entry {
    CaseTitle, Guidance, Patient, Insurance, Answer(usize), KitRisk, Toggle(usize), Bonus(usize), Risk(usize), Total, Intake, Send,
}

fn at(x: i32, y: i32) -> Node {
    Node { position_type: PositionType::Absolute, left: px(x), top: px(y), ..default() }
}

fn spawn_clipboard(commands: &mut Commands, root: Entity, font: &TextFont, small: &TextFont) {
    let layer = commands.spawn((ChildOf(root), Paper, Node {
        display: Display::None, position_type: PositionType::Absolute,
        width: percent(100), height: percent(100),
        justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default()
    })).id();
    let paper = commands.spawn((ChildOf(layer), BackgroundColor(INK),
        Node { width: px(1056), height: px(488), ..default() })).id();
    let bar = |c: &mut Commands, y, h| c.spawn((ChildOf(paper), BackgroundColor(CHARCOAL),
        Node { width: px(1056), height: px(h), ..at(0,y) })).id();
    let header = bar(commands,0,48);
    let footer = bar(commands,424,64);
    commands.spawn((ChildOf(header),Entry::Patient,Text::new(""),font.clone(),TextColor(INK),at(24,12)));
    commands.spawn((ChildOf(header),Entry::Insurance,Text::new(""),small.clone(),TextColor(INK),at(584,4)));
    for (x,y,label) in [(584,64,"TREATMENT"),(584,164,"OPTIONAL SERVICES"),(584,340,"TREATMENT SITE")] {
        commands.spawn((ChildOf(paper), Text::new(label),small.clone(),TextColor(CHARCOAL),at(x,y)));
    }
    let button = |c: &mut Commands, parent, choice, x,y,w| c.spawn((ChildOf(parent), choice,
        Interaction::None, BackgroundColor(CONTROL),BorderColor::all(TEAL),
        Node { border: UiRect::left(px(4)), width: px(w), height: px(40), justify_content: JustifyContent::Center,
            align_items: AlignItems::Center, ..at(x,y) })).id();
    let label = |c: &mut Commands, parent, text: &'static str| {
        c.spawn((ChildOf(parent), Text::new(text),small.clone(),TextColor(INK), FocusPolicy::Pass));
    };
    for (i,prompt) in super::chart::QUESTIONS.into_iter().enumerate() {
        let y = 64 + i as i32*88;
        let b = button(commands,paper,Choice::Ask(i),24,y,536);
        commands.spawn((ChildOf(b),Text::new(prompt),font.clone(),TextColor(INK),FocusPolicy::Pass,at(12,8)));
        commands.spawn((ChildOf(paper),Entry::Answer(i),Text::new(""),small.clone(),TextColor(CHARCOAL),
            Node { width: px(512), ..at(36,y+44) }));
    }
    commands.spawn((ChildOf(paper),Entry::CaseTitle,Text::new(""),font.clone(),TextColor(CHARCOAL),at(24,344)));
    commands.spawn((ChildOf(paper),Entry::Guidance,Text::new(""),
        small.clone(),TextColor(INK),BackgroundColor(CHARCOAL),
        Node { padding:UiRect::axes(px(8),px(4)), ..at(24,372) }));
    for (i,zone) in exam::ZONES.into_iter().enumerate() {
        let b = button(commands,paper,Choice::Zone(zone),584+i as i32*152,368,144);
        label(commands,b,zone.label());
    }
    for (i,path) in Path::ALL.into_iter().enumerate() {
        let b = button(commands,paper,Choice::Kit(path),584+i as i32*152,88,144);
        commands.spawn((ChildOf(b),Text::new(format!("{} -${}",["PROPER","CHEAP","PLACEBO"][i],path.cost())),
            small.clone(),TextColor(INK),FocusPolicy::Pass));
    }
    commands.spawn((ChildOf(paper),Entry::KitRisk,Text::new(""),small.clone(),TextColor(CHARCOAL),at(584,132)));
    for (i,name) in ["EXTRA SCAN","REHAB REFERRAL","OVER-60 JOINT"].into_iter().enumerate() {
        let y = 192+i as i32*48;
        let b = button(commands,paper,Choice::Extra(i),584,y,448);
        commands.spawn((ChildOf(b),Text::new(name),small.clone(),TextColor(INK),FocusPolicy::Pass,at(12,8)));
        commands.spawn((ChildOf(b),Entry::Toggle(i),Text::new(""),small.clone(),TextColor(INK),
            FocusPolicy::Pass,at(156,8)));
        commands.spawn((ChildOf(b),Entry::Bonus(i),Text::new(""),small.clone(),TextColor(INK),
            FocusPolicy::Pass,at(200,8)));
        commands.spawn((ChildOf(b),Entry::Risk(i),Text::new(""),small.clone(),TextColor(AMBER),
            BackgroundColor(CHARCOAL),FocusPolicy::Pass,
            Node { padding: UiRect::axes(px(8),px(4)), ..at(284,4) }));
    }
    commands.spawn((ChildOf(footer),Entry::Total,Text::new(""),font.clone(),TextColor(INK),
        at(24,20)));
    commands.spawn((ChildOf(footer),Entry::Intake,Text::new(""),small.clone(),TextColor(INK),
        Node { width:px(400), ..at(204,12) }));
    let treat = button(commands,footer,Choice::Treat,620,12,200);
    label(commands,treat,"TREAT IN EXAM");
    let send = button(commands,footer,Choice::Send,828,12,204);
    commands.spawn((ChildOf(send),Entry::Send,Text::new(""),font.clone(),TextColor(INK),FocusPolicy::Pass));
}

type ClipboardState = (u64, &'static str, Fees, super::chart::Decisions, [bool;3], &'static str, &'static str, TreatmentZone, i32, bool, (i32,i32,i32,i32));
#[expect(clippy::too_many_arguments, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn clipboard(
    mut rig: ResMut<Rig>, mut work: ResMut<Workspace>, mut clinic: ResMut<Clinic>,
    mut paper: Single<&mut Node, With<Paper>>,
    table: Res<super::scene::TablePlacement>,
    mut choices: Query<(&Choice, &Interaction, &mut BackgroundColor, &mut Node),
        Without<Paper>>,
    mut entries: Query<(&Entry, &mut Text)>,
    mouse: Res<ButtonInput<MouseButton>>, window: Single<&Window>,
    mut previous: Local<Option<ClipboardState>>,
) {
    let exam = rig.room == Room3d::Exam && rig.locked();
    let open = exam && rig.station == Station::Clipboard;
    let visible = |show| if show { Display::Flex } else { Display::None };
    if paper.display != visible(open) { paper.display = visible(open); }
    if !open { return; }
    let chart = work.case.record.chart;
    let paid = work.case.record.receipt.is_some();
    let locked = work.case.exam.submitted;
    let mut route = None;
    let draft = &mut work.case.exam;
    if window.focused && mouse.just_pressed(MouseButton::Left) {
        for (choice,state,_,_) in &choices {
            if *state != Interaction::Pressed { continue; }
            match *choice {
                Choice::Send => route = Some(Room3d::Op),
                Choice::Treat => route = Some(Room3d::Exam),
                Choice::Ask(i) => draft.asked[i] = true,
                _ if paid || locked => continue,
                Choice::Zone(zone) => draft.zone = zone,
                Choice::Kit(path) => draft.decisions.path = path,
                Choice::Extra(i) => {
                    let d = &mut draft.decisions;
                    match i {
                        0 => d.extra_scan = !d.extra_scan,
                        1 => d.reha_referral = !d.reha_referral,
                        2 if chart.age >= 60 => d.over_60_joint = !d.over_60_joint,
                        _ => continue,
                    }
                }
            }
            clinic.game.effects.push((401, 0.32));
            break;
        }
    }
    let d = draft.decisions;
    let asked = draft.asked;
    let blocker = work.case.op_blocker();
    let draft = &work.case.exam;
    for (choice,state,mut bg,mut node) in &mut choices {
        let display = visible(match choice {
            Choice::Extra(2) => chart.age>=60,
            Choice::Treat => super::cases::REGISTRY.iter().any(|d| d.target_room==Room3d::Exam && d.weight>0 && !d.steps.is_empty()),
            _ => true,
        });
        if node.display != display { node.display = display; }
        let active = match *choice {
            Choice::Ask(i) => draft.asked[i],
            Choice::Zone(zone) => draft.zone == zone,
            Choice::Kit(path) => d.path == path,
            Choice::Extra(i) => [d.extra_scan,d.reha_referral,d.over_60_joint][i],
            Choice::Send | Choice::Treat => true,
        };
        let blocked = matches!(choice, Choice::Send) && blocker.is_some();
        let fill = if !blocked && (active || *state != Interaction::None) { TEAL } else { CONTROL };
        bg.set_if_neq(BackgroundColor(fill));
    }
    if let Some(room) = route {
        if let Err(reason) = work.case.route(room) {
            // Prerequisites stay visible on the clipboard and clear immediately when corrected.
            if blocker != Some(reason) { work.notice = (reason,3.); }
        } else if room==Room3d::Op {
            rig.pending = Some(Station::OpDoor);
        } else {
            if !locked {
                work.return_kit();
                work.case.submit();
                work.exam_bench.clear_patient();
                work.issue_kit();
            }
            rig.go(Station::Patient,&table);
        }
    }
    let c = work.career(&clinic.game);
    let fees = work.case.fees(&clinic.game,c);
    let bill = work.case.record.receipt.unwrap_or_else(|| {
        let mut patient_fees = fees;
        if d.path != Path::Placebo { patient_fees.base = work.case.record.character.behavior.payout(fees.base); }
        let mut bill = d.quote(chart,patient_fees);
        if d.path != Path::Placebo && work.case.def.steps.iter().any(|s|s.kind==super::procedure::Action::Seal) {
            let plan = &work.case.plan;
            bill.supplies += plan.closure.site.profile.closure.pairs as i32 * plan.summary.modifiers.thread_price();
        }
        work.case.scan_charges(&mut bill);
        if work.case.wrong_room { bill.supplies += 28; bill.risk += 2; }
        bill
    });
    let person = work.case.record.character;
    let guidance = blocker.unwrap_or_else(|| {
        if work.case.exam.submitted { "CHART SIGNED" }
        else if work.case.spotted || work.case.exam.located { "VERIFY SITE AND SEND TO OP" }
        else { work.case.guidance() }
    });
    let due = c.survival.due(c.day);
    let price = work.case.plan.summary.modifiers.thread_price();
    let key = (work.case.record.seed, guidance, fees, d, asked, person.id, work.case.def.label, work.case.zone(), bill.net(), paid, (c.cash,due,c.heat,price));
    if *previous == Some(key) { return; }
    *previous = Some(key);
    for (entry,mut text) in &mut entries {
        let value = match *entry {
            Entry::CaseTitle => work.case.def.label.into(),
            Entry::Guidance => guidance.into(),
            Entry::Patient => format!("{} {}   /   AGE {}   /   #{}",chart.name.0,chart.name.1,chart.age,chart.id),
            Entry::Insurance => format!("CASH: ${} | RENT DUE: ${due} | HEAT: {}/{}\n{}   /   THREAD ${price} PER PAIR",c.cash,c.heat,crate::economy::SHUTDOWN_SUSPICION_LIMIT,chart.insurance),
            Entry::Answer(i) => if asked[i] { chart.answers[i] } else { "Click to ask." }.to_owned(),
            Entry::KitRisk if d.path == Path::Placebo => "PATIENT MAY REFUSE".into(),
            Entry::KitRisk if d.path==Path::Cheap => "LEFT DRAWER   /   UNSTERILE KIT".into(),
            Entry::KitRisk => "STERILE TRAY   /   NO ADDED RISK".into(),
            Entry::Toggle(i) => if [d.extra_scan,d.reha_referral,d.over_60_joint][i] { "ON" } else { "OFF" }.to_owned(),
            Entry::Bonus(i) => format!("+${}",fees.extras[i].0),
            Entry::Risk(i) => if fees.extras[i].1>0 { "REVIEW RISK" } else { "STANDARD" }.into(),
            Entry::Total => format!("{} ${:+}",if paid { "NET" } else { "EST." },bill.net()-work.case.record.purchases),
            Entry::Intake => {
                let [opening, clue] = person.dialogue.intake_lines;
                format!("{opening}\n{clue}")
            }
            Entry::Send => if blocker.is_some() { "SEND TO OP LOCKED" }
                else if locked { "WALK TO OP" } else { "REFER TO OP" }.to_owned(),
        };
        if text.0 != value { text.0 = value; }
    }
}

#[derive(Component)]
pub(super) struct Ledger;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Balance { Cash, Due }

type LedgerState = (i32,i32,i32,bool);
pub(super) fn accounts(work: Res<Workspace>, clinic: Res<Clinic>, rig: Res<Rig>,
    mut ledger: Single<&mut Node, With<Ledger>>,
    mut fields: Query<(&Balance, &mut Text)>,
    mut previous: Local<Option<LedgerState>>) {
    let c = work.career(&clinic.game);
    let show = rig.room != Room3d::Op && rig.station != Station::Clipboard && !work.case.done();
    let visible = |v| if v { Display::Flex } else { Display::None };
    if ledger.display != visible(show) { ledger.display = visible(show); }
    let due = c.survival.due(c.day);
    let preview = work.preview.is_some();
    let key = (c.cash,due,c.heat,preview);
    if *previous == Some(key) { return; }
    *previous = Some(key);
    for (field,mut text) in &mut fields {
        use std::fmt::Write;
        text.0.clear();
        let _ = match *field {
            Balance::Cash => write!(text.0,"CASH: ${} | HEAT: {}/{}",c.cash,c.heat,crate::economy::SHUTDOWN_SUSPICION_LIMIT),
            Balance::Due => write!(text.0,"RENT DUE: ${due}"),
        };
    }
}

#[expect(clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn update(
    rig: Res<Rig>,
    work: Res<Workspace>,
    clinic: Res<Clinic>,
    mut cash: Local<Option<(bool,i32)>>, mut price: Local<Option<i32>>,
    mut buttons: Query<(&Button, &mut Visibility, &mut Node)>,
    mut fields: Query<(&Field, &mut Text, &mut Node, &mut TextColor, Option<&mut BackgroundColor>, Has<Keycap>), Without<Button>>,
) {
    let mut end = MARGIN;
    for (&button, mut visibility, mut node) in &mut buttons {
        let visible = button.visible(&rig, &work.case);
        if visible {
            let rect = button.rect(rig.zoomed() && work.case.record.receipt.is_none());
            if node.left != px(rect.min.x) { node.left = px(rect.min.x); }
            if node.width != px(rect.width()) { node.width=px(rect.width()); }
            end = end.max(rect.max.x);
        }
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
    }
    let prep = matches!(rig.station, Station::PrepTable | Station::Tray) && rig.locked();
    let c = work.career(&clinic.game);
    let hover = work.hover_tool.filter(|_| prep && work.notice.1==0.);
    let carrying = rig.locked() && work.bench(rig.room).held().is_some();
    let p = &work.case.plan;
    let mut line = [0; 48];
    let op = rig.room == Room3d::Op;
    let script = &work.case.record.character.dialogue;
    let hint = if op && p.insufficient && rig.station == Station::Patient {
            super::displays::caption(&mut line, format_args!("Insufficient cash (${}) — use Cheap Scalpel", p.blade.use_cost))
        }
        else if let Some(line) = p.patient_line(script).filter(|_| op) { line }
        else if work.notice.1 > 0. { work.notice.0 }
        else if rig.room==Room3d::Exam && rig.station==Station::Overview && rig.hover.is_none()
            && !work.case.exam.submitted { script.intake_lines[1] }
        else if op && work.test_cash.is_some() && rig.station==Station::Patient && !carrying
            && !work.case.done() && !p.blade_selected && !p.engaged() && p.incision.mark == 0.
            && p.summary.used.is_empty() { script.intake_lines[1] }
        else if rig.room==Room3d::Exam && rig.station==Station::Patient && !carrying && !rig.expanded
            && !work.case.exam.submitted && !work.case.spotted && !work.case.exam.located { work.case.guidance() }
        else if rig.station==Station::Overview && rig.room==Room3d::Op && work.case.plan.dressing
            && work.case.plan.current().kind==super::procedure::Action::Seal { "SELECT PATIENT TO DRESS" }
        else if rig.station==Station::Overview && rig.hover.is_none() && !work.case.exam.submitted && rig.room!=Room3d::Office {
            "F6   NEXT CASE"
        } else { rig.hover.map_or(work.hint, Station::label) };
    for (field, mut text, mut node, mut color, bg, keycap) in &mut fields {
        let value = match *field {
            Field::Station => {
                let show = !(rig.room==Room3d::Op && rig.station==Station::Patient && !work.case.done());
                let display = if show {Display::Flex} else {Display::None};
                if node.display!=display { node.display=display; }
                if !show { continue; }
                if node.left != px(end + GAP) { node.left = px(end + GAP); }
                let room = match rig.room { Room3d::Op => "OP", Room3d::Office => "OFFICE", Room3d::Exam => "EXAM", Room3d::ClinicHub => "CLINIC" };
                if !rig.zoomed() && rig.room!=Room3d::Op {
                    if text.0!=room {text.0=room.into();}
                } else if !text.0.starts_with(room) || !text.0.ends_with(rig.station.label()) {
                    text.0 = format!("{room} // {}", rig.station.label());
                }
                continue;
            }
            Field::Turn | Field::Transfer | Field::Zoom | Field::Close | Field::Exit => {
                let patient = rig.station == Station::Patient && !(rig.room==Room3d::Op && work.case.plan.focused());
                let (visible, verb) = match *field {
                    Field::Turn => (carrying, "TURN"),
                    Field::Transfer => (carrying, if prep { "TO PATIENT" }
                        else if rig.room==Room3d::Exam { "TO TRAY" } else { "TO PREP" }),
                    Field::Zoom => (patient, "ZOOM"),
                    Field::Close => (patient, if rig.zoom > 0.5 { "FULL" } else { "CLOSE" }),
                    _ => (rig.zoomed() && !carrying, "BACK"),
                };
                let display = if visible && rig.locked() { Display::Flex } else { Display::None };
                if node.display != display { node.display = display; }
                if !keycap && visible && text.0 != verb { text.0 = verb.into(); }
                continue;
            }
            Field::Hint => {
                let display = if hint.is_empty() { Display::None } else { Display::Flex };
                if node.display != display { node.display = display; }
                color.set_if_neq(TextColor(if op && p.interrupted() { super::onboarding::RUST } else if hint==super::cases::EXTRA_SCAN || hint == "LOW CASH" || p.insufficient || hint.starts_with("TRANSFER") || hint.starts_with("EXAM ONLY") { AMBER } else { INK }));
                if text.0 != hint { text.0.clear(); text.0.push_str(hint); }
                continue;
            }
            Field::Cash => {
                let display = if prep && op { Display::Flex } else { Display::None };
                if node.display != display { node.display = display; }
                if !prep { continue; }
                if let Some(mut bg) = bg {
                    let fill = if work.cash_flash.1 > 0. { work.cash_flash.0 } else { CHARCOAL };
                    bg.set_if_neq(BackgroundColor(fill));
                }
                let balance = work.test_cash.unwrap_or(c.cash);
                let available = if work.case.record.receipt.is_some() { balance } else { balance - p.blade_fee() };
                let value = Some((work.preview.is_some(), available));
                if *cash == value { continue; }
                *cash = value;
                let prefix = if work.preview.is_some() { "PREVIEW" } else { "CASH" };
                format!("{prefix}   ${available}")
            }
            Field::Price | Field::Tier => {
                let display = if hover.is_some() { Display::Flex } else { Display::None };
                if node.display != display { node.display = display; }
                let Some((id,cost)) = hover else { continue };
                if matches!(field, Field::Price) {
                    if *price == Some(cost) { continue; }
                    *price = Some(cost);
                    format!("${cost}")
                } else {
                    let proper = id.tier() == ToolTier::Proper;
                    let label = if id.scalpel().is_some() {
                        if !proper { "DEEP / RISK" } else if cost == 0 { "FINE / PAID" } else { "FINE / FIRST CUT" }
                    } else if proper { "PROPER" } else if id.quote(c).risk_weight==3 {
                        "CHEAP / HIGH RISK"
                    } else { "CHEAP / RISK" };
                    if let Some(mut bg) = bg {
                        bg.set_if_neq(BackgroundColor(if proper { TEAL } else { CHARCOAL }));
                    }
                    color.set_if_neq(TextColor(if proper { INK } else { AMBER }));
                    if text.0 != label { text.0 = label.into(); }
                    continue;
                }
            }
        };
        if text.0 != value { text.0 = value; }
    }
}

#[derive(Component)]
pub(super) struct Fps;

pub(super) fn fps(time: Res<Time<Real>>, mode: Res<super::Mode>, rig: Res<Rig>,
    mut label: Single<(&mut Text, &mut Visibility), With<Fps>>,
    mut sample: Local<(u32, f32)>) {
    let hidden = mode.hide_fps || rig.station == Station::Clipboard;
    label.1.set_if_neq(if hidden { Visibility::Hidden } else { Visibility::Inherited });
    if hidden { return; }
    sample.0 += 1;
    sample.1 += time.delta_secs();
    if sample.1 >= 0.5 {
        let hz = sample.0 as f32 / sample.1;
        use std::fmt::Write;
        label.0.0.clear();
        let _=write!(label.0.0,"{hz:.0} FPS\n{:.1} MS",1000./hz);
        *sample = (0, 0.);
    }
}
