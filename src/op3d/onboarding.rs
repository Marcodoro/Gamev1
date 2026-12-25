//! The opening notice and the two-line roaming HUD share one set of ink stamps.
//! These are local presentation only. Admission and money still belong to ClinicState.
use super::{
    CHARCOAL, Mode, Rig, Room3d, Workspace,
    clinic_fps::LocalView,
    clinic_hub::{ClinicState, PATIENTS_PER_DAY},
    dev,
};
use crate::economy::{AUDIT_SUSPICION_THRESHOLD, SHUTDOWN_SUSPICION_LIMIT};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::fmt::Write;

const SAGE: Color = Color::srgb_u8(159, 197, 171);
const AMBER: Color = Color::srgb_u8(215, 164, 83);
pub(super) const RUST: Color = Color::srgb_u8(218, 117, 99);
const PAPER: Color = Color::srgb_u8(232, 230, 220);
const CRITICAL: i32 = SHUTDOWN_SUSPICION_LIMIT - 2;
const BEAT_SECONDS: f32 = 4.;

#[derive(Default, Copy, Clone, PartialEq, Eq, Debug)]
pub(super) enum Beat {
    Notice,
    Terms,
    #[default]
    Off,
}

#[derive(Default)]
pub(super) struct ColdOpen {
    beat: Beat,
    elapsed: f32,
}
impl ColdOpen {
    pub fn begin(&mut self) {
        *self = Self {
            beat: Beat::Notice,
            elapsed: 0.,
        };
    }
    pub fn active(&self) -> bool {
        self.beat != Beat::Off
    }
    fn tick(&mut self, dt: f32, skip: bool) {
        self.elapsed += dt;
        if skip || self.elapsed >= BEAT_SECONDS {
            self.beat = match self.beat {
                Beat::Notice if !skip => Beat::Terms,
                _ => Beat::Off,
            };
            self.elapsed = 0.;
        }
    }
}

// Runs after F9 and before the menu consumes New Game. The initiating click
// cannot skip the opening. A dismissal cannot also jump or activate a station.
pub(super) fn advance(
    mut mode: ResMut<Mode>,
    panel: Res<dev::Panel>,
    window: Single<&Window>,
    time: Res<Time>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
) {
    if !mode.intro.active() {
        return;
    }
    if panel.blocking() {
        mode.intro = default();
        return;
    }
    if !window.focused {
        return;
    }
    let skip =
        keys.clear_just_pressed(KeyCode::Space) | mouse.clear_just_pressed(MouseButton::Left);
    let intro = &mut mode.bypass_change_detection().intro;
    let before = intro.beat;
    intro.tick(time.delta_secs(), skip);
    if before != intro.beat {
        mode.set_changed();
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ActiveGoalStep {
    Check,
    Diagnose,
    Operate,
    Sign,
    NextDay,
    Restart,
}
impl ActiveGoalStep {
    // No second quest log. A signed receipt takes priority over the day sheet
    // while the player is still looking at that last patient's chart.
    pub fn current(hub: &ClinicState, work: &Workspace, room: Room3d) -> Option<Self> {
        if work.test_cash.is_some() {
            return None;
        }
        if room != Room3d::ClinicHub {
            return (work.case.record.receipt.is_some()
                && work.case.active(room)
                && work.case.done())
            .then_some(Self::Sign);
        }
        Some(if hub.shut_down() {
            Self::Restart
        } else if hub.day_complete() {
            Self::NextDay
        } else if !hub.admitted() {
            Self::Check
        } else if work.case.active(Room3d::Op) {
            Self::Operate
        } else {
            Self::Diagnose
        })
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Check => "CHECK PATIENT",
            Self::Diagnose => "ENTER DIAGNOSE",
            Self::Operate => "USE OP TABLE",
            Self::Sign => "SIGN REPORT",
            Self::NextDay => "START DAY",
            Self::Restart => "NEW GAME",
        }
    }
}

fn rent_color(cash: i32, due: i32, late: bool) -> Color {
    if late {
        RUST
    } else if cash >= due {
        SAGE
    } else {
        AMBER
    }
}
pub(super) fn heat_color(heat: i32) -> Color {
    if heat >= CRITICAL {
        RUST
    } else if heat >= AUDIT_SUSPICION_THRESHOLD {
        AMBER
    } else {
        SAGE
    }
}

// Each mask is nine scan lines. Bake once at startup and tint the alpha mask
// with ImageNode.color. No platform font symbols or per-pixel ECS entities.
type Stamp = [u16; 9];
const BILL: Stamp = [0, 511, 257, 413, 297, 413, 257, 511, 0];
const HEAT: Stamp = [16, 24, 28, 92, 126, 255, 231, 102, 60];
const PERSON: Stamp = [56, 124, 124, 56, 0, 124, 254, 511, 511];
const CHART: Stamp = [56, 238, 130, 186, 130, 186, 130, 130, 254];
const ALERT: Stamp = [124, 254, 495, 495, 495, 511, 495, 254, 124];

fn stamp(images: &mut Assets<Image>, rows: Stamp, color: Color) -> ImageNode {
    let mut pixels = Vec::with_capacity(rows.len() * rows.len() * 4);
    for row in rows {
        for shift in (0..rows.len()).rev() {
            pixels.extend_from_slice(&[
                255,
                255,
                255,
                if row & (1 << shift) != 0 { 255 } else { 0 },
            ]);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: rows.len() as u32,
            height: rows.len() as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    ImageNode {
        color,
        ..ImageNode::new(images.add(image))
    }
}
#[derive(Component, Copy, Clone)]
pub(super) enum Element {
    Opening(Beat),
    Strip,
    Day,
    Bill,
    Heat,
    Count,
    Goal,
}

fn label(commands: &mut Commands, parent: Entity, text: &str, size: f32, color: Color) {
    commands.spawn((
        ChildOf(parent),
        Text::new(text),
        TextFont::from_font_size(FontSize::Px(size)),
        TextColor(color),
    ));
}

fn opening(commands: &mut Commands, parent: Entity, images: &mut Assets<Image>, beat: Beat) {
    let terms;
    let (mark, ink, title, line) = match beat {
        Beat::Notice => (
            ALERT,
            RUST,
            "PROBATION NOTICE — CLINIC #4B",
            "License under review. Back-rent overdue. No clean hospital will touch you.",
        ),
        Beat::Terms => (BILL, AMBER, "TERMS OF PROBATION", {
            terms = format!(
                "{PATIENTS_PER_DAY} patients a day. Pay rent or foreclose. Keep Board Heat under {SHUTDOWN_SUSPICION_LIMIT}."
            );
            terms.as_str()
        }),
        Beat::Off => return,
    };
    let sheet = commands
        .spawn((
            Element::Opening(beat),
            ChildOf(parent),
            GlobalZIndex(48),
            BackgroundColor(CHARCOAL),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .id();
    let form = commands
        .spawn((
            ChildOf(sheet),
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(20.),
                width: px(952.),
                ..default()
            },
        ))
        .id();
    let top = commands
        .spawn((
            ChildOf(form),
            Node {
                column_gap: px(20.),
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    commands.spawn((
        ChildOf(top),
        stamp(images, mark, ink),
        Node {
            width: px(45.),
            height: px(45.),
            ..default()
        },
    ));
    label(commands, top, title, 34., ink);
    let rule = commands
        .spawn((
            ChildOf(form),
            Node {
                height: px(4.),
                width: percent(100),
                column_gap: px(8.),
                ..default()
            },
        ))
        .id();
    for b in [Beat::Notice, Beat::Terms] {
        commands.spawn((
            ChildOf(rule),
            BackgroundColor(if beat == b {
                ink
            } else {
                Color::srgb_u8(59, 69, 67)
            }),
            Node {
                flex_grow: 1.,
                ..default()
            },
        ));
    }
    label(commands, form, line, 21., PAPER);
    let foot = commands
        .spawn((
            ChildOf(sheet),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(32.),
                right: px(32.),
                ..default()
            },
        ))
        .id();
    label(commands, foot, "SPACE / CLICK   SKIP", 16., PAPER);
}

pub(super) fn spawn(commands: &mut Commands, parent: Entity, images: &mut Assets<Image>) {
    for beat in [Beat::Notice, Beat::Terms] {
        opening(commands, parent, images, beat);
    }
    let strip = commands
        .spawn((
            ChildOf(parent),
            Element::Strip,
            GlobalZIndex(22),
            BackgroundColor(CHARCOAL),
            Node {
                position_type: PositionType::Absolute,
                left: px(20.),
                top: px(20.),
                display: Display::None,
                flex_direction: FlexDirection::Column,
                row_gap: px(8.),
                padding: UiRect::axes(px(16.), px(10.)),
                ..default()
            },
        ))
        .id();
    let top = commands
        .spawn((
            ChildOf(strip),
            Node {
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    let next = commands
        .spawn((
            ChildOf(strip),
            Node {
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    use Element::*;
    for (row, key, icon) in [
        (top, Day, None),
        (top, Bill, Some(BILL)),
        (top, Heat, Some(HEAT)),
        (top, Count, Some(PERSON)),
        (next, Goal, Some(CHART)),
    ] {
        if let Some(mask) = icon {
            commands.spawn((
                ChildOf(row),
                key,
                stamp(images, mask, PAPER),
                Node {
                    width: px(18.),
                    height: px(18.),
                    margin: UiRect {
                        left: px(if row == top { 20. } else { 0. }),
                        right: px(8.),
                        ..default()
                    },
                    ..default()
                },
            ));
        }
        let size = if row == next { 19. } else { 16. };
        commands.spawn((
            ChildOf(row),
            key,
            Text::new(String::with_capacity(80)),
            TextFont::from_font_size(FontSize::Px(size)),
            TextColor(PAPER),
        ));
    }
}

type Ledger = (u32, u32, i32, i32, i32, bool);
#[derive(Default, PartialEq)]
pub(super) struct Snapshot(Beat, Option<(Ledger, ActiveGoalStep)>);
pub(super) fn display(
    mode: Res<Mode>,
    view: Res<LocalView>,
    rig: Res<Rig>,
    hub: Res<ClinicState>,
    work: Res<Workspace>,
    mut last: Local<Snapshot>,
    mut elements: Query<(
        &Element,
        &mut Node,
        Option<(&mut Text, &mut TextColor)>,
        Option<&mut ImageNode>,
    )>,
) {
    let status = if mode.playing()
        && view.show_body()
        && !hub.day_complete()
        && rig.room == Room3d::ClinicHub
    {
        ActiveGoalStep::current(&hub, &work, rig.room).map(|step| (hub.ledger(), step))
    } else {
        None
    };
    let now = Snapshot(mode.intro.beat, status);
    if *last == now {
        return;
    }
    *last = now;
    use Element::*;
    for (&element, mut node, text, icon) in &mut elements {
        let visible = match element {
            Opening(b) => Some(b == last.0),
            Strip => Some(status.is_some()),
            _ => None,
        };
        if let Some(show) = visible {
            node.display = if show { Display::Flex } else { Display::None };
            continue;
        }
        let Some(((day, n, cash, due, heat, late), step)) = status else {
            continue;
        };
        let tone = match element {
            Bill => rent_color(cash, due, late),
            Heat => heat_color(heat),
            Goal if icon.is_some() => SAGE,
            _ => PAPER,
        };
        if let Some(mut stamp) = icon {
            stamp.color = tone;
        }
        let Some((mut text, mut color)) = text else {
            continue;
        };
        color.0 = tone;
        let s = &mut text.0;
        s.clear();
        let _ = match element {
            Day => write!(s, "DAY {day:02}"),
            Bill => write!(
                s,
                "CASH ${cash} / RENT ${due}{}",
                if late { "  FINAL NOTICE" } else { "" }
            ),
            Heat => write!(s, "HEAT {heat}/{SHUTDOWN_SUSPICION_LIMIT}"),
            Count => write!(s, "PATIENTS {n}/{PATIENTS_PER_DAY}"),
            Goal => write!(s, "NEXT: {}", step.label()),
            _ => continue,
        };
    }
}
#[cfg(test)]
mod tests {
    use super::super::{Warmup, cases, clinic_fps, switch, ui};
    use super::*;
    use bevy::window::{CursorGrabMode, CursorOptions};
    #[test]
    fn coverage_and_heat_boundaries() {
        assert_eq!(rent_color(99, 100, false), AMBER);
        assert_eq!(rent_color(100, 100, false), SAGE);
        assert_eq!(rent_color(110, 100, true), RUST);
        for heat in 0..=SHUTDOWN_SUSPICION_LIMIT {
            assert_eq!(
                heat_color(heat),
                match heat {
                    0..=5 => SAGE,
                    6..=7 => AMBER,
                    _ => RUST,
                }
            );
        }
    }

    #[test]
    fn both_beats_expire_or_skip() {
        let mut intro = ColdOpen::default();
        for skip in [false, true] {
            intro.begin();
            assert_eq!(intro.beat, Beat::Notice);
            intro.tick(BEAT_SECONDS, false);
            assert_eq!(intro.beat, Beat::Terms);
            intro.tick(if skip { 0. } else { BEAT_SECONDS }, skip);
            assert!(!intro.active());
        }
    }

    #[test]
    fn new_game_consumes_click_then_skip_locks_cursor_without_hopping() {
        let (mut app, _) = cases::tests::field_app();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_resource::<LocalView>()
            .init_resource::<dev::Panel>()
            .init_resource::<dev::DevTuneSettings>()
            .insert_resource(Warmup {
                ready: true,
                ..default()
            })
            .insert_resource(Mode {
                active: true,
                loaded: true,
                menu: ui::MenuState::Main,
                ..default()
            })
            .insert_resource(Workspace {
                preview: Some(crate::career::Career::new(false)),
                ..default()
            })
            .add_systems(
                PreUpdate,
                (
                    dev::input,
                    advance,
                    switch.run_if(dev::unblocked),
                    clinic_fps::cursor,
                )
                    .chain(),
            );
        let w = app.world_mut();
        let mut window = w.query::<&mut Window>().single_mut(w).unwrap();
        let rect = super::super::viewport(window.size());
        let at = rect.min
            + vec2(80., rect.height() / ui::scale(rect.size()) - 120.) * ui::scale(rect.size());
        window.set_cursor_position(Some(at));
        assert!(matches!(
            ui::menu_hit(&window, ui::MenuState::Main),
            Some(ui::MenuAction::Enter(_))
        ));
        w.resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert_eq!(app.world().resource::<Mode>().intro.beat, Beat::Notice);
        assert_eq!(app.world().resource::<Rig>().room, Room3d::ClinicHub);
        let cursor = |w: &mut World| w.query::<&CursorOptions>().single(w).unwrap().grab_mode;
        assert_eq!(cursor(app.world_mut()), CursorGrabMode::None);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        assert!(app.world().resource::<Mode>().playing());
        assert_eq!(cursor(app.world_mut()), CursorGrabMode::Locked);
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .just_pressed(KeyCode::Space)
        );
        app.world_mut().resource_mut::<Mode>().intro.begin();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<Mode>().playing());
        if super::super::DEV_TEST_TOOLS_ENABLED {
            app.world_mut().resource_mut::<Mode>().intro.begin();
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .reset_all();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::F9);
            app.update();
            assert!(!app.world().resource::<Mode>().intro.active());
            assert!(app.world().resource::<dev::Panel>().blocking());
            assert_eq!(cursor(app.world_mut()), CursorGrabMode::None);
        }
    }
}
