use bevy::prelude::*;

use super::{AMBER, CHARCOAL, Clinic, OpRoot, Room3d, TEAL, Workspace, camera::{Rig, Station},
    tools::{CATALOG, ToolId, ToolTier}};

const MARGIN: f32 = 16.;
const GAP: f32 = 8.;
const HEIGHT: f32 = 32.;
const BACK_WIDTH: f32 = 72.;
const INK: Color = Color::srgb_u8(231, 236, 234);
const CELL_W: f32 = 152.;
const CELL_H: f32 = 56.;
const GUTTER: f32 = 4.;

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuState { #[default] Hidden, Main, Settings }

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuAction { Enter(Room3d), Settings, Window, Back }

impl MenuState {
    fn actions(self) -> &'static [MenuAction] {
        use MenuAction::*;
        match self {
            Self::Hidden => &[],
            Self::Main => &[Enter(Room3d::Office), Enter(Room3d::Op), Settings],
            Self::Settings => &[Window, Back],
        }
    }
}

const INSET: f32 = 24.;
const ROW_WIDTH: f32 = 216.;
const ROW_HEIGHT: f32 = 40.;
const STACK: f32 = ROW_HEIGHT * 3. + GAP * 2.;

pub(super) fn menu_hit(window: &Window, state: MenuState) -> Option<MenuAction> {
    let p = window.cursor_position()? - vec2(INSET, window.height() - INSET - STACK);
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
    mode: Res<super::Mode>, clinic: Res<Clinic>, window: Single<&Window>,
    mut layers: Query<(&Layer, &mut Node)>,
    mut rows: Query<(&MenuRow, &mut Text, &mut BackgroundColor, &mut Node), Without<Layer>>,
) {
    let open = mode.menu != MenuState::Hidden;
    for (layer, mut node) in &mut layers {
        let display = if layer.menu == open { Display::Flex } else { Display::None };
        if node.display != display { node.display = display; }
    }
    if !open { return; }
    let hot = menu_hit(&window, mode.menu);
    for (row, mut text, mut bg, mut node) in &mut rows {
        let Some(&action) = mode.menu.actions().get(row.0) else {
            if node.display != Display::None { node.display = Display::None; }
            continue;
        };
        if node.display != Display::Flex { node.display = Display::Flex; }
        let label = match action {
            MenuAction::Enter(Room3d::Office) => "OFFICE ROOM",
            MenuAction::Enter(Room3d::Op) => "OP ROOM",
            MenuAction::Settings => "SETTINGS",
            MenuAction::Window if clinic.game.prefs.fullscreen => "WINDOW: FULLSCREEN",
            MenuAction::Window => "WINDOW: WINDOWED",
            MenuAction::Back => "BACK",
        };
        if text.0 != label { text.0 = label.into(); }
        bg.set_if_neq(BackgroundColor(if Some(action) == hot { TEAL } else { CHARCOAL }));
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Button {
    Back,
    Overview,
    Office,
    Next,
}

impl Button {
    fn visible(self, rig: &Rig, done: bool) -> bool {
        match self {
            Self::Back => true,
            Self::Overview => rig.zoomed(),
            Self::Office => rig.room == Room3d::Op && !rig.zoomed(),
            Self::Next => done && rig.room == Room3d::Op && rig.locked(),
        }
    }

    fn rect(self) -> Rect {
        let (left, width) = match self {
            Self::Back => (MARGIN, BACK_WIDTH),
            Self::Overview | Self::Office => (MARGIN + BACK_WIDTH + GAP, 104.),
            Self::Next => (MARGIN + BACK_WIDTH + GAP * 2. + 104., 136.),
        };
        Rect::new(left, MARGIN, left + width, MARGIN + HEIGHT)
    }
}

#[derive(Component)]
pub(super) enum Field {
    Hint,
    Cash,
    Price(ToolId),
    Risk(ToolId),
}

#[derive(Component)]
pub(super) struct Offer(usize);

fn cell(size: Vec2, i: usize) -> Rect {
    let right = size.x - MARGIN - (1 - i % 2) as f32 * (CELL_W + GUTTER);
    let top = (size.y * 0.5 - 2. * (CELL_H + GUTTER)).max(64.)
        + (i / 2) as f32 * (CELL_H + GUTTER);
    Rect::new(right - CELL_W, top, right, top + CELL_H)
}

pub(super) fn offer_at(size: Vec2, cursor: Option<Vec2>) -> Option<ToolId> {
    let point = cursor?;
    CATALOG.into_iter().enumerate()
        .find_map(|(i, id)| cell(size, i).contains(point).then_some(id))
}

pub(super) fn button_at(cursor: Option<Vec2>, rig: &Rig, done: bool) -> Option<Button> {
    let point = cursor?;
    [Button::Back, Button::Overview, Button::Office, Button::Next].into_iter()
        .find(|b| b.visible(rig, done) && b.rect().contains(point))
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

pub(super) fn spawn(commands: &mut Commands, display: Entity, image: Handle<Image>, images: &mut Assets<Image>) {
    let font = TextFont::from_font_size(FontSize::Px(14.));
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
            width: px(ROW_WIDTH), height: px(STACK), ..default()
        },
    )).id();
    commands.spawn((
        ChildOf(stack), Text::new("MINOR\nCOMPLICATIONS"), TextColor(INK),
        TextFont::from_font_size(FontSize::Px(32.)),
        Node { position_type: PositionType::Absolute, left: px(0), bottom: px(STACK + MARGIN),
            width: px(320), ..default() },
    ));
    for i in 0..3 {
        commands.spawn((
            ChildOf(stack), MenuRow(i), Text::new(""), font.clone(), TextColor(INK),
            BackgroundColor(CHARCOAL),
            Node {
                position_type: PositionType::Absolute, top: px(i as f32 * (ROW_HEIGHT + GAP)),
                left: px(0), width: px(ROW_WIDTH), height: px(ROW_HEIGHT),
                padding: UiRect::axes(px(MARGIN), px(12)), ..default()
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
    for (button, label) in [(Button::Back, "BACK"), (Button::Overview, "OVERVIEW"),
        (Button::Office, "OFFICE"), (Button::Next, "NEXT PATIENT")] {
        let rect = button.rect();
        commands.spawn((
            ChildOf(root),
            button,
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
            children![(Text::new(label), font.clone(), TextColor(INK))],
        ));
    }
    commands.spawn((
        ChildOf(root),
        Field::Hint,
        Node { margin: UiRect::bottom(px(MARGIN)), ..default() },
        Text::new(""),
        font.clone(),
        TextColor(INK),
    ));
    #[cfg(debug_assertions)]
    commands.spawn((
        ChildOf(root), Fps, Text::new(""), TextFont::from_font_size(FontSize::Px(12.)), TextColor(INK),
        Node { position_type: PositionType::Absolute, top: px(MARGIN), right: px(MARGIN),
            padding: UiRect::axes(px(GAP), px(4)), ..default() },
        BackgroundColor(CHARCOAL),
    ));
    commands.spawn((
        ChildOf(root), Field::Cash, Text::new(""), font.clone(), TextColor(INK),
        children![currency.clone()],
        Node { position_type: PositionType::Absolute, top: px(MARGIN),
            right: px(if cfg!(debug_assertions) { 176. } else { MARGIN }),
            padding: UiRect::axes(px(12), px(GAP)), ..default() },
        BackgroundColor(CHARCOAL),
    ));
    let small = TextFont::from_font_size(FontSize::Px(12.));
    for (i, id) in CATALOG.into_iter().enumerate() {
        let rect = cell(Vec2::ZERO, i);
        let button = commands.spawn((
            ChildOf(root), Offer(i), Visibility::Hidden, BackgroundColor(CHARCOAL),
            Node {
                position_type: PositionType::Absolute,
                right: px(-rect.max.x), width: px(CELL_W), height: px(CELL_H),
                padding: UiRect::all(px(GAP)), ..default()
            },
        )).id();
        commands.spawn((ChildOf(button), Text::new(id.name()), font.clone(), TextColor(INK)));
        commands.spawn((
            ChildOf(button), Field::Price(id), Text::new(""), small.clone(), TextColor(INK),
            children![currency.clone()],
            Node { position_type: PositionType::Absolute, left: px(GAP), bottom: px(GAP), ..default() },
        ));
        commands.spawn((
            ChildOf(button), Field::Risk(id), Text::new(""), small.clone(), TextColor(INK),
            Node { position_type: PositionType::Absolute, right: px(GAP), bottom: px(GAP), ..default() },
        ));
    }
}

pub(super) fn update(
    rig: Res<Rig>,
    work: Res<Workspace>,
    clinic: Res<Clinic>,
    window: Single<&Window>,
    mut buttons: Query<(&Button, &mut Visibility, &mut BackgroundColor)>,
    mut offers: Query<(&Offer, &mut Node, &mut Visibility, &mut BackgroundColor), Without<Button>>,
    mut fields: Query<(&Field, &mut Text, &mut Node, &mut TextColor), Without<Offer>>,
) {
    let hot = button_at(window.cursor_position(), &rig, work.case.done());
    for (&button, mut visibility, mut bg) in &mut buttons {
        let visible = button.visible(&rig, work.case.done());
        visibility.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
        bg.set_if_neq(BackgroundColor(if Some(button) == hot { TEAL } else { CHARCOAL }));
    }
    let prep = rig.station == Station::PrepTable && rig.locked();
    let c = work.career(&clinic.game);
    let open = prep && work.order.is_some();
    let hovered = offer_at(window.size(), window.cursor_position());
    for (offer, mut node, mut visibility, mut bg) in &mut offers {
        visibility.set_if_neq(if open { Visibility::Inherited } else { Visibility::Hidden });
        if !open { continue; }
        let i = offer.0;
        let top = px(cell(window.size(), i).min.y);
        if node.top != top { node.top = top; }
        let color = if hovered == Some(CATALOG[i]) { TEAL }
            else if work.bench.has(CATALOG[i]) { Color::srgb_u8(22, 62, 53) }
            else if i % 2 == 0 { CHARCOAL } else { Color::srgb_u8(34, 37, 42) };
        bg.set_if_neq(BackgroundColor(color));
    }
    for (field, mut text, mut node, mut color) in &mut fields {
        let value = match *field {
            Field::Hint => {
                let hint = if work.notice.1 > 0. { work.notice.0 }
                    else { rig.hover.map_or(work.hint, Station::label) };
                if text.0 != hint { text.0 = hint.into(); }
                continue;
            }
            Field::Cash => {
                let display = if prep { Display::Flex } else { Display::None };
                if node.display != display { node.display = display; }
                if !prep { continue; }
                let prefix = if work.preview.is_some() { "PREVIEW" } else { "CASH" };
                format!("{prefix}   {} ", c.cash)
            }
            Field::Price(id) => {
                if !open { continue; }
                format!("{} ", id.quote(c).cost)
            }
            Field::Risk(id) => {
                if !open { continue; }
                let tool = id.quote(c);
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
pub(super) fn fps(time: Res<Time<Real>>, mut label: Single<&mut Text, With<Fps>>,
    mut sample: Local<(u32, f32)>) {
    sample.0 += 1;
    sample.1 += time.delta_secs();
    if sample.1 >= 0.5 {
        let hz = sample.0 as f32 / sample.1;
        label.0 = format!("{hz:.0} FPS / {:.1} MS", 1000. / hz);
        *sample = (0, 0.);
    }
}
