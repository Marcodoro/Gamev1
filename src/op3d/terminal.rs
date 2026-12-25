//! Physical desk terminal. Rows are keyed by registry index, never upgrade IDs.
use super::{
    AMBER, CHARCOAL, Clinic, Mode, Rig, Room3d, TEAL, Workspace,
    clinic_fps::LocalView,
    clinic_hub::{ClinicState, PATIENTS_PER_DAY},
    dev, ui, viewport,
};
use crate::economy::{SHUTDOWN_SUSPICION_LIMIT, UPGRADES};
use bevy::prelude::*;
use std::fmt::Write;

const W: f32 = 888.;
const ROW: f32 = 54.;
const LIST: f32 = 168.;
const H: f32 = LIST + ROW * UPGRADES.len() as f32 + 48.;
const LIGHT: Color = Color::srgb_u8(232, 230, 220);
const PAPER: Color = Color::srgb_u8(39, 51, 52);

#[derive(Component)]
pub(super) struct Terminal;
#[derive(Component, Copy, Clone, PartialEq, Eq)]
pub(super) enum Line {
    Heading,
    Close,
    Status,
    Intake,
    Item(usize),
    Services,
}
impl Line {
    pub(super) fn rect(self) -> Rect {
        let (x, y, w, h) = match self {
            Self::Heading => (16., 16., W - 168., 36.),
            Self::Close => (W - 136., 16., 120., 36.),
            Self::Status => (16., 56., W - 32., 32.),
            Self::Intake => (16., 92., W - 32., 68.),
            Self::Item(i) => (16., LIST + ROW * i as f32, W - 32., ROW - 6.),
            Self::Services => (16., H - 46., W - 32., 36.),
        };
        Rect::new(x, y, x + w, y + h)
    }
}
fn hit(size: Vec2, point: Vec2) -> Option<Line> {
    let bounds = viewport(size);
    let at = (point - bounds.center()) / ui::scale(bounds.size()) + vec2(W, H) * 0.5;
    if Line::Close.rect().contains(at) {
        return Some(Line::Close);
    }
    let i = ((at.y - LIST) / ROW) as usize;
    (i < UPGRADES.len() && Line::Item(i).rect().contains(at)).then_some(Line::Item(i))
}

pub(super) fn spawn(commands: &mut Commands, parent: Entity) {
    let frame = commands
        .spawn((
            ChildOf(parent),
            Terminal,
            GlobalZIndex(24),
            BackgroundColor(CHARCOAL),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                margin: UiRect::axes(px(-W * 0.5), px(-H * 0.5)),
                width: px(W),
                height: px(H),
                ..default()
            },
        ))
        .id();
    for line in [
        Line::Heading,
        Line::Close,
        Line::Status,
        Line::Intake,
        Line::Services,
    ]
    .into_iter()
    .chain((0..UPGRADES.len()).map(Line::Item))
    {
        let r = line.rect();
        let size = if line == Line::Heading { 20. } else { 16. };
        let action = matches!(line, Line::Close | Line::Item(_));
        commands.spawn((
            ChildOf(frame),
            line,
            Text::new(String::with_capacity(320)),
            TextFont::from_font_size(FontSize::Px(size)),
            TextColor(LIGHT),
            BackgroundColor(Color::NONE),
            BorderColor::all(TEAL),
            Node {
                position_type: PositionType::Absolute,
                left: px(r.min.x),
                top: px(r.min.y),
                width: px(r.width()),
                height: px(r.height()),
                padding: UiRect::axes(px(12.), px(4.)),
                border: UiRect::left(px(if action { 4. } else { 0. })),
                ..default()
            },
        ));
    }
}

#[test]
fn all_equipment_rows_are_reachable_in_the_compact_terminal() {
    for size in [vec2(640., 360.), vec2(1280., 720.), vec2(1920., 810.)] {
        let bounds = viewport(size);
        let scale = ui::scale(bounds.size());
        assert!(W * scale <= bounds.width() && H * scale <= bounds.height());
        for i in 0..UPGRADES.len() {
            let row = Line::Item(i);
            let point = bounds.center() + (row.rect().center() - vec2(W, H) * 0.5) * scale;
            assert!(hit(size, point) == Some(row));
            assert!(row.rect().max.y < Line::Services.rect().min.y);
        }
    }
}
pub(super) fn input(
    window: Single<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut view: ResMut<LocalView>,
    mut hub: ResMut<ClinicState>,
    mut work: ResMut<Workspace>,
    mut clinic: ResMut<Clinic>,
    mode: Res<Mode>,
    rig: Res<Rig>,
) {
    if !view.terminal()
        || !window.focused
        || !mode.playing()
        || rig.room != Room3d::ClinicHub
        || !mouse.just_pressed(MouseButton::Left)
    {
        return;
    }
    match window.cursor_position().and_then(|p| hit(window.size(), p)) {
        Some(Line::Close) => view.close_terminal(),
        Some(Line::Item(i)) => {
            hub.buy(UPGRADES[i].id, &mut work, &mut clinic.game);
        }
        _ => {}
    }
}
pub(super) fn display(
    mode: Res<Mode>,
    rig: Res<Rig>,
    window: Single<&Window>,
    view: Res<LocalView>,
    hub: Res<ClinicState>,
    panel: Res<dev::Panel>,
    mut root: Single<&mut Node, With<Terminal>>,
    mut lines: Query<(&Line, &mut Text, &mut BackgroundColor, &mut TextColor)>,
    mut cache: Local<Option<(usize, Option<Line>)>>,
) {
    if !mode.playing()
        || rig.room != Room3d::ClinicHub
        || hub.day_complete()
        || !view.terminal()
        || panel.blocking()
    {
        if cache.take().is_some() {
            root.display = Display::None;
        }
        return;
    }
    let hover = window.cursor_position().and_then(|p| hit(window.size(), p));
    let key = Some((hub.revision, hover));
    if *cache == key {
        return;
    }
    *cache = key;
    root.display = Display::Flex;
    let (day, done, cash, rent, heat, _) = hub.ledger();
    for (line, mut text, mut bg, mut ink) in &mut lines {
        let s = &mut text.0;
        s.clear();
        let hot = hover == Some(*line);
        let mut fill = Color::NONE;
        let mut color = LIGHT;
        match *line {
            Line::Heading => {
                let _ = write!(s, "CLINIC TERMINAL     /     DAY {day}");
            }
            Line::Close => {
                fill = if hot { TEAL } else { PAPER };
                s.push_str("CLOSE  ESC");
            }
            Line::Status => {
                let _ = write!(
                    s,
                    "CASH ${cash}    RENT DUE TONIGHT ${rent}    HEAT {heat}/{SHUTDOWN_SUSPICION_LIMIT}    PATIENTS {done}/{PATIENTS_PER_DAY}"
                );
            }
            Line::Intake => {
                if let Some((first, last, [a, b])) = hub.waiting_note() {
                    let _ = write!(s, "NEXT IN WAITING   /   {first} {last}\n{a}\n{b}");
                } else {
                    s.push_str("WAITING ROOM EMPTY");
                }
            }
            Line::Item(i) => {
                let u = &UPGRADES[i];
                let owned = hub.owned().has(u);
                fill = if hot && !owned && cash >= u.price {
                    TEAL
                } else {
                    PAPER
                };
                if owned {
                    s.push_str("OWNED        ");
                } else if u.price > cash {
                    color = AMBER;
                    let _ = write!(s, "SHORT ${:<6} ", u.price - cash);
                } else {
                    let _ = write!(s, "BUY ${:<7}  ", u.price);
                }
                let _ = write!(s, "{}\n{}", u.name, u.description);
            }
            // SCALABILITY (Stage 3B): order and stash records can add views here.
            Line::Services => {
                s.push_str("SUPPLY ORDERS  /  OFFLINE          STASH RECORDS  /  OFFLINE")
            }
        }
        bg.set_if_neq(BackgroundColor(fill));
        ink.set_if_neq(TextColor(color));
    }
}
