use bevy::prelude::*;
use bevy::ui::{DeprecatedInteraction as Interaction, FocusPolicy};

use super::{AMBER, CHARCOAL, Clinic, OpRoot, Room3d, TEAL, Workspace, camera::{Rig, Station},
    exam::{self, Kind}, patient::TreatmentZone, tools::{catalog, CATALOG, ToolId, ToolTier}};

const MARGIN: f32 = 16.;
const GAP: f32 = 8.;
const HEIGHT: f32 = 48.;
const UI_SCALE: f32 = 1.12;
const BACK_WIDTH: f32 = 96.;
const NAV_WIDTH: f32 = 136.;
const NEXT_WIDTH: f32 = 164.;
const INK: Color = Color::srgb_u8(232, 230, 220);
const CELL_W: f32 = 184.;
const CELL_H: f32 = 72.;
const GUTTER: f32 = 4.;

// Keep a minimum logical work area for the header, order grid and cue row.
fn scale(size: Vec2) -> f32 {
    (UI_SCALE * (size.x / 1280.).min(size.y / 720.)).clamp(0.9, 3.0)
        .min(size.x / 1024.).min(size.y / 496.).max(0.01)
}

pub(super) fn resize(window: Single<&Window>, mut ui: ResMut<UiScale>) {
    let value = scale(window.size());
    if ui.0 != value { ui.0 = value; }
}

pub(super) fn feedback(
    mut clinic: ResMut<Clinic>, work: Res<Workspace>, rig: Res<Rig>,
    mut controls: Query<(Ref<Interaction>, &mut BackgroundColor, Option<&Offer>),
        Or<(With<MenuRow>, With<Button>, With<Offer>)>>,
) {
    for (state, mut bg, offer) in &mut controls {
        let fill = match *state {
            Interaction::Pressed => {
                if state.is_changed() { clinic.game.effects.push((401, 0.38)); }
                Color::srgb_u8(22, 62, 53)
            }
            Interaction::Hovered => TEAL,
            Interaction::None if offer.is_some_and(|o| work.bench(rig.room).has(catalog(rig.room, o.0))) =>
                Color::srgb_u8(22, 62, 53),
            Interaction::None if offer.is_some_and(|o| o.0 % 2 == 1) => Color::srgb_u8(34, 37, 42),
            Interaction::None => CHARCOAL,
        };
        bg.set_if_neq(BackgroundColor(fill));
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuState { #[default] Hidden, Main, Settings }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuAction { Enter(Room3d), Settings, Window, Audio, Gore, #[cfg(debug_assertions)] Fps, Back }

impl MenuState {
    fn actions(self) -> &'static [MenuAction] {
        use MenuAction::*;
        match self {
            Self::Hidden => &[],
            Self::Main => &[Enter(Room3d::Office), Enter(Room3d::Op), Settings],
            Self::Settings => &[Window, Audio, Gore, #[cfg(debug_assertions)] Fps, Back],
        }
    }
}

const INSET: f32 = 24.;
const ROW_WIDTH: f32 = 272.;
const ROW_HEIGHT: f32 = 56.;
fn stack_height(state: MenuState) -> f32 {
    (ROW_HEIGHT + GAP)*state.actions().len() as f32 - GAP
}

pub(super) fn menu_hit(window: &Window, state: MenuState) -> Option<MenuAction> {
    let s = scale(window.size());
    let p = window.cursor_position()? / s - vec2(INSET, window.height() / s - INSET - stack_height(state));
    state.actions().iter().copied().enumerate().find_map(|(i, action)| {
        let y = i as f32 * (ROW_HEIGHT + GAP);
        Rect::new(0., y, ROW_WIDTH, y + ROW_HEIGHT).contains(p).then_some(action)
    })
}

#[derive(Component)]
pub(super) struct MenuRow(usize);

#[derive(Component)]
pub(super) struct Layer { menu: bool }

pub(super) fn menu(
    mode: Res<super::Mode>, clinic: Res<Clinic>, warm: Res<super::Warmup>, level: Res<super::fx::GoreLevel>,
    mut layers: Query<(&Layer, &mut Node)>,
    mut rows: Query<(&MenuRow, &mut Text, &mut Node), Without<Layer>>,
) {
    let open = mode.menu != MenuState::Hidden;
    for (layer, mut node) in &mut layers {
        if layer.menu && open && node.height != px(stack_height(mode.menu)) {
            node.height = px(stack_height(mode.menu));
        }
        let display = if layer.menu == open { Display::Flex } else { Display::None };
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
            MenuAction::Enter(Room3d::Office) => "OFFICE ROOM",
            MenuAction::Enter(Room3d::Op) => "OP ROOM",
            MenuAction::Enter(Room3d::Exam) => "EXAM ROOM",
            MenuAction::Settings => "SETTINGS",
            MenuAction::Window if clinic.game.prefs.fullscreen => "WINDOW: FULLSCREEN",
            MenuAction::Window => "WINDOW: WINDOWED",
            MenuAction::Audio => if clinic.muted { "AUDIO: OFF" } else { "AUDIO: ON" },
            MenuAction::Gore => if *level == super::fx::GoreLevel::Mild { "GORE FX: MILD" } else { "GORE FX: OFF" },
            #[cfg(debug_assertions)]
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
}

impl Button {
    fn visible(self, rig: &Rig, done: bool) -> bool {
        match self {
            Self::Back => true,
            Self::Overview => rig.zoomed(),
            Self::Office => rig.room != Room3d::Office && !rig.zoomed(),
            Self::Exam => rig.room == Room3d::Op && !rig.zoomed(),
            Self::Next => done && rig.room == Room3d::Op && rig.locked(),
        }
    }

    fn rect(self, zoomed: bool) -> Rect {
        let (left, width) = match self {
            Self::Back => (MARGIN, BACK_WIDTH),
            Self::Overview | Self::Office => (MARGIN + BACK_WIDTH + GAP, NAV_WIDTH),
            Self::Exam => (MARGIN + BACK_WIDTH + GAP * 2. + NAV_WIDTH, NAV_WIDTH),
            Self::Next if zoomed => (MARGIN + BACK_WIDTH + GAP * 2. + NAV_WIDTH, NEXT_WIDTH),
            Self::Next => (MARGIN + BACK_WIDTH + GAP * 3. + NAV_WIDTH * 2., NEXT_WIDTH),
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
    Name(usize),
    Price(usize),
    Risk(usize),
}

#[derive(Component)]
pub(super) struct Keycap;

#[derive(Component)]
pub(super) struct Offer(usize);

fn cell(size: Vec2, i: usize) -> Rect {
    let right = size.x - MARGIN - (1 - i % 2) as f32 * (CELL_W + GUTTER);
    let top = (size.y * 0.5 - 2. * (CELL_H + GUTTER)).max(64.)
        + (i / 2) as f32 * (CELL_H + GUTTER);
    Rect::new(right - CELL_W, top, right, top + CELL_H)
}

pub(super) fn offer_at(room: Room3d, size: Vec2, cursor: Option<Vec2>) -> Option<ToolId> {
    let s = scale(size);
    let point = cursor? / s;
    (0..CATALOG.len()).find_map(|i| cell(size / s, i).contains(point).then(|| catalog(room, i)))
}

pub(super) fn button_at(window: &Window, rig: &Rig, done: bool) -> Option<Button> {
    let point = window.cursor_position()? / scale(window.size());
    [Button::Back, Button::Overview, Button::Office, Button::Exam, Button::Next].into_iter()
        .find(|b| b.visible(rig, done) && b.rect(rig.zoomed()).contains(point))
}

// The built-in font subset has no euro glyph. Keep prices in the same text run.
fn euro(images: &mut Assets<Image>) -> InlineImage {
    use bevy::{asset::RenderAssetUsages, image::ImageSampler,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat}};
    let rows = [0x1e, 0x33, 0x60, 0xfe, 0x60, 0xfc, 0x60, 0x33, 0x1e];
    let pixels = rows.into_iter().flat_map(|row| (0..8).flat_map(move |x| {
        [255, 255, 255, if row & (128 >> x) != 0 { 255 } else { 0 }]
    })).collect();
    let mut image = Image::new(
        Extent3d { width: 8, height: 9, depth_or_array_layers: 1 },
        TextureDimension::D2, pixels, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    InlineImage { image: images.add(image), color: INK, height: Some(9.), ..default() }
}

pub(super) fn spawn(commands: &mut Commands, display: Entity, image: Handle<Image>,
    vitals: Handle<Image>, images: &mut Assets<Image>) {
    let font = TextFont::from_font_size(FontSize::Px(18.));
    let small = TextFont::from_font_size(FontSize::Px(16.));
    let currency = euro(images);
    let backdrop = commands.spawn((
        OpRoot,
        UiTargetCamera(display),
        Visibility::Hidden,
        ImageNode { image_mode: NodeImageMode::Stretch, ..ImageNode::new(image) },
        Node { width: percent(100), height: percent(100), ..default() },
    )).id();
    let stack = commands.spawn((
        ChildOf(backdrop), Layer { menu: true },
        Node {
            position_type: PositionType::Absolute, left: px(INSET), bottom: px(INSET),
            width: px(ROW_WIDTH), height: px(stack_height(MenuState::Main)), ..default()
        },
    )).id();
    commands.spawn((
        ChildOf(stack), Text::new("MINOR\nCOMPLICATIONS"), TextColor(INK),
        TextFont::from_font_size(FontSize::Px(32.)),
        Node { position_type: PositionType::Absolute, left: px(0), bottom: percent(100), margin: UiRect::bottom(px(MARGIN)),
            width: px(320), ..default() },
    ));
    for i in 0..MenuState::Settings.actions().len() {
        commands.spawn((
            ChildOf(stack), MenuRow(i), Interaction::None, Text::new(""), font.clone(), TextColor(INK),
            BackgroundColor(CHARCOAL),
            Node {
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
    commands.spawn((ChildOf(root), VitalsPanel, ImageNode::new(vitals),
        Node { display: Display::None, position_type: PositionType::Absolute,
            right: px(MARGIN), bottom: px(64), width: px(256), height: px(192), ..default() }));
    for (button, label) in [(Button::Back, "BACK"), (Button::Overview, "OVERVIEW"),
        (Button::Office, "OFFICE"), (Button::Exam, "EXAM ROOM"), (Button::Next, "NEXT PATIENT")] {
        let rect = button.rect(false);
        commands.spawn((
            ChildOf(root),
            button, Interaction::None,
            BackgroundColor(CHARCOAL),
            Node {
                position_type: PositionType::Absolute,
                left: px(rect.min.x),
                top: px(rect.min.y),
                width: px(rect.width()),
                height: px(rect.height()),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            children![(Text::new(label), font.clone(), TextColor(INK), FocusPolicy::Pass)],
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
    commands.spawn((ChildOf(cues), Field::Hint, Text::new(""), font.clone(), TextColor(INK),
        Node { padding: UiRect::axes(px(GAP), px(4)), ..default() }));
    for (field, key) in [(Field::Turn,"Q/E"), (Field::Transfer,"T"), (Field::Zoom,"SCROLL"),
        (Field::Close,"Z"), (Field::Exit,"ESC / RMB")] {
        commands.spawn((
            ChildOf(cues), field, Keycap, Text::new(key), small.clone(), TextColor(INK),
            BackgroundColor(Color::srgb_u8(63, 66, 65)),
            Node { padding: UiRect::axes(px(GAP), px(4)), ..default() },
        ));
        commands.spawn((ChildOf(cues), field, Text::new(""), font.clone(), TextColor(INK),
            Node { padding: UiRect::right(px(GAP)), ..default() }));
    }
    #[cfg(debug_assertions)]
    commands.spawn((
        ChildOf(root), Fps, Text::new(""), small.clone(), TextColor(INK),
        Node { position_type: PositionType::Absolute, top: px(MARGIN), right: px(MARGIN),
            padding: UiRect::axes(px(GAP), px(4)), ..default() },
        BackgroundColor(CHARCOAL),
    ));
    commands.spawn((
        ChildOf(root), Field::Cash, Text::new(""), font.clone(), TextColor(INK),
        children![currency.clone()],
        Node { position_type: PositionType::Absolute, top: px(MARGIN),
            right: px(if cfg!(debug_assertions) { 212. } else { MARGIN }),
            padding: UiRect::axes(px(12), px(GAP)), ..default() },
        BackgroundColor(CHARCOAL),
    ));
    for (i, id) in CATALOG.into_iter().enumerate() {
        let rect = cell(Vec2::ZERO, i);
        let button = commands.spawn((
            ChildOf(root), Offer(i), Interaction::None, Visibility::Hidden, BackgroundColor(CHARCOAL),
            Node {
                position_type: PositionType::Absolute,
                right: px(-rect.max.x), width: px(CELL_W), height: px(CELL_H),
                padding: UiRect::all(px(12)), ..default()
            },
        )).id();
        commands.spawn((ChildOf(button), Field::Name(i), Text::new(id.name()), font.clone(), TextColor(INK), FocusPolicy::Pass));
        commands.spawn((
            ChildOf(button), Field::Price(i), Text::new(""), small.clone(), TextColor(INK), FocusPolicy::Pass,
            children![currency.clone()],
            Node { position_type: PositionType::Absolute, left: px(GAP), bottom: px(GAP), ..default() },
        ));
        commands.spawn((
            ChildOf(button), Field::Risk(i), Text::new(""), small.clone(), TextColor(INK), FocusPolicy::Pass,
            Node { position_type: PositionType::Absolute, right: px(GAP), bottom: px(GAP), ..default() },
        ));
    }
}

#[derive(Component)]
pub(super) struct Paper;

#[derive(Component)]
pub(super) struct VitalsPanel;

#[derive(Component, Clone, Copy)]
pub(super) enum Choice { Condition(Kind), Zone(TreatmentZone), Send }

fn spawn_clipboard(commands: &mut Commands, root: Entity, font: &TextFont, small: &TextFont) {
    let layer = commands.spawn((ChildOf(root), Paper, Node {
        display: Display::None, position_type: PositionType::Absolute,
        width: percent(100), height: percent(100),
        justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default()
    })).id();
    let paper = commands.spawn((ChildOf(layer), BackgroundColor(Color::srgb_u8(222,217,197)),
        Node { width: px(424), height: px(264), ..default() })).id();
    for (label, y) in [("CONDITION", 16), ("ZONE", 100)] {
        commands.spawn((ChildOf(paper), Text::new(label), small.clone(), TextColor(CHARCOAL),
            Node { position_type: PositionType::Absolute, left: px(16), top: px(y), ..default() }));
    }
    let mut button = |choice, label: &'static str, left, top, width| {
        commands.spawn((ChildOf(paper), choice, Interaction::None, BackgroundColor(CHARCOAL),
            Node {
                position_type: PositionType::Absolute, left: px(left), top: px(top), width: px(width),
                height: px(HEIGHT), justify_content: JustifyContent::Center,
                align_items: AlignItems::Center, ..default()
            }, children![(Text::new(label), font.clone(), TextColor(INK), FocusPolicy::Pass)]));
    };
    for (i, kind) in exam::KINDS.into_iter().enumerate() {
        button(Choice::Condition(kind), kind.label(), 16. + i as f32 * 100., 40., 92.);
    }
    for (i, zone) in exam::ZONES.into_iter().enumerate() {
        button(Choice::Zone(zone), zone.label(), 16. + i as f32 * 132., 124., 128.);
    }
    button(Choice::Send, "SEND TO OP", 16., 196., 392.);
}

pub(super) fn clipboard(
    mut rig: ResMut<Rig>, mut work: ResMut<Workspace>, mut clinic: ResMut<Clinic>,
    mut paper: Single<&mut Node, With<Paper>>,
    mut panel: Single<&mut Node, (With<VitalsPanel>, Without<Paper>)>,
    mut choices: Query<(&Choice, &Interaction, &mut BackgroundColor)>,
    mouse: Res<ButtonInput<MouseButton>>, window: Single<&Window>,
) {
    let exam = rig.room == Room3d::Exam && rig.locked();
    let open = exam && rig.station == Station::Clipboard;
    let visible = |show| if show { Display::Flex } else { Display::None };
    let monitor = visible(exam && rig.station == Station::Patient);
    if panel.display != monitor { panel.display = monitor; }
    if paper.display != visible(open) { paper.display = visible(open); }
    if !open { return; }
    let draft = &mut work.case.exam;
    if window.focused && mouse.just_pressed(MouseButton::Left) {
        for (choice, state, _) in &choices {
            if *state != Interaction::Pressed { continue; }
            match *choice {
                Choice::Condition(kind) => draft.kind = kind,
                Choice::Zone(zone) => draft.zone = zone,
                Choice::Send => rig.pending = Some(Station::OpDoor),
            }
            clinic.game.effects.push((401, 0.32));
        }
    }
    for (choice, state, mut bg) in &mut choices {
        let active = match *choice {
            Choice::Condition(kind) => draft.kind == kind,
            Choice::Zone(zone) => draft.zone == zone,
            Choice::Send => true,
        };
        let fill = if *state != Interaction::None { Color::srgb_u8(22,62,53) }
            else if active { TEAL } else { CHARCOAL };
        bg.set_if_neq(BackgroundColor(fill));
    }
}

pub(super) fn update(
    rig: Res<Rig>,
    work: Res<Workspace>,
    clinic: Res<Clinic>,
    window: Single<&Window>,
    mut cash: Local<Option<(bool, i32)>>, mut prices: Local<[Option<i32>; 8]>,
    mut buttons: Query<(&Button, &mut Visibility, &mut Node)>,
    mut offers: Query<(&Offer, &mut Node, &mut Visibility), Without<Button>>,
    mut fields: Query<(&Field, &mut Text, &mut Node, &mut TextColor, Option<&mut BackgroundColor>, Has<Keycap>), (Without<Offer>, Without<Button>)>,
) {
    let mut end = MARGIN;
    for (&button, mut visibility, mut node) in &mut buttons {
        let visible = button.visible(&rig, work.case.done());
        if visible {
            let rect = button.rect(rig.zoomed());
            if node.left != px(rect.min.x) { node.left = px(rect.min.x); }
            end = end.max(rect.max.x);
        }
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
    }
    let prep = matches!(rig.station, Station::PrepTable | Station::Tray) && rig.locked();
    let c = work.career(&clinic.game);
    let open = prep && work.order.is_some();
    let size = window.size() / scale(window.size());
    for (offer, mut node, mut visibility) in &mut offers {
        visibility.set_if_neq(if open { Visibility::Inherited } else { Visibility::Hidden });
        if !open { continue; }
        let i = offer.0;
        let top = px(cell(size, i).min.y);
        if node.top != top { node.top = top; }
    }
    let carrying = rig.locked() && work.bench(rig.room).held().is_some();
    let hint = if work.notice.1 > 0. { work.notice.0 }
        else { rig.hover.map_or(work.hint, Station::label) };
    for (field, mut text, mut node, mut color, bg, keycap) in &mut fields {
        let value = match *field {
            Field::Station => {
                if node.left != px(end + GAP) { node.left = px(end + GAP); }
                let room = match rig.room { Room3d::Op => "OP", Room3d::Office => "OFFICE", Room3d::Exam => "EXAM" };
                if !text.0.starts_with(room) || !text.0.ends_with(rig.station.label()) {
                    text.0 = format!("{room} // {}", rig.station.label());
                }
                continue;
            }
            Field::Turn | Field::Transfer | Field::Zoom | Field::Close | Field::Exit => {
                let patient = rig.station == Station::Patient;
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
                color.set_if_neq(TextColor(if hint == "LOW CASH" { AMBER } else { INK }));
                if text.0 != hint { text.0 = hint.into(); }
                continue;
            }
            Field::Cash => {
                let display = if prep { Display::Flex } else { Display::None };
                if node.display != display { node.display = display; }
                if !prep { continue; }
                if let Some(mut bg) = bg {
                    let fill = if work.cash_flash.1 > 0. { work.cash_flash.0 } else { CHARCOAL };
                    bg.set_if_neq(BackgroundColor(fill));
                }
                let value = Some((work.preview.is_some(), c.cash));
                if *cash == value { continue; }
                *cash = value;
                let prefix = if work.preview.is_some() { "PREVIEW" } else { "CASH" };
                format!("{prefix}   {} ", c.cash)
            }
            Field::Name(i) => {
                if !open { continue; }
                let name = catalog(rig.room, i).name();
                if text.0 != name { text.0 = name.into(); }
                continue;
            }
            Field::Price(i) => {
                if !open { continue; }
                let cost = catalog(rig.room, i).quote(c).cost;
                if prices[i] == Some(cost) { continue; }
                prices[i] = Some(cost);
                format!("{cost} ")
            }
            Field::Risk(i) => {
                if !open { continue; }
                let tool = catalog(rig.room, i).quote(c);
                let risk = tool.risk();
                color.set_if_neq(TextColor(if tool.tier == ToolTier::Proper { INK } else { AMBER }));
                if text.0 != risk { text.0 = risk.into(); }
                continue;
            }
        };
        if text.0 != value { text.0 = value; }
    }
}

#[cfg(debug_assertions)]
#[derive(Component)]
pub(super) struct Fps;

#[cfg(debug_assertions)]
pub(super) fn fps(time: Res<Time<Real>>, mode: Res<super::Mode>,
    mut label: Single<(&mut Text, &mut Visibility), With<Fps>>,
    mut sample: Local<(u32, f32)>) {
    label.1.set_if_neq(if mode.hide_fps { Visibility::Hidden } else { Visibility::Inherited });
    if mode.hide_fps { return; }
    sample.0 += 1;
    sample.1 += time.delta_secs();
    if sample.1 >= 0.5 {
        let hz = sample.0 as f32 / sample.1;
        let value = format!("{hz:.0} FPS / {:.1} MS", 1000. / hz);
        if label.0.0 != value { label.0.0 = value; }
        *sample = (0, 0.);
    }
}
