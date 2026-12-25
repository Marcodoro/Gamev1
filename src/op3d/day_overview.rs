//! Native matte day sheet. Input is exclusive until the next queue is ready.
use super::{CHARCOAL, ClinicState, Interaction, Mode, PATIENTS_PER_DAY, Rig, Room3d, TEAL};
use bevy::prelude::*;
use std::fmt::Write;

#[derive(Component)]
pub(in crate::op3d) struct Sheet;
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(in crate::op3d) enum Line {
    Title,
    Patients,
    Shortcuts,
    Complications,
    CashChange,
    HeatChange,
    Cash,
    Heat,
    Start,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_fresh_button_press_can_request_rollover() {
        let (_, mut work, mut hub) = super::super::tests::clinic();
        let c = work.preview.as_mut().unwrap();
        c.cases = PATIENTS_PER_DAY as i32;
        hub.day = super::super::DayCycleState::read(c);
        let mut rig = Rig::default();
        rig.enter(Room3d::ClinicHub);
        let mut app = App::new();
        app.insert_resource(hub)
            .insert_resource(rig)
            .insert_resource(Mode {
                active: true,
                loaded: true,
                ..default()
            })
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, update);
        let world = app.world_mut();
        let parent = world.spawn_empty().id();
        spawn(&mut world.commands(), parent);
        world.spawn(Window {
            focused: true,
            ..default()
        });
        world.flush();
        let mut button = world.query_filtered::<&mut Interaction, With<Line>>();
        *button.single_mut(world).unwrap() = Interaction::Pressed;
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(!app.world().resource::<ClinicState>().start_requested);
        let world = app.world_mut();
        let mut lines = world.query::<(&Line, &Text)>();
        assert!(lines.iter(world).any(|(l, t)| *l == Line::Patients
            && t.0 == format!("{PATIENTS_PER_DAY}/{PATIENTS_PER_DAY}")));
        assert!(
            lines
                .iter(world)
                .any(|(l, t)| *l == Line::Start && t.0 == "START DAY 2")
        );
        world.resource_mut::<ButtonInput<MouseButton>>().reset_all();
        app.update();
        assert!(!app.world().resource::<ClinicState>().start_requested);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<ClinicState>().start_requested);
    }
}

pub(super) fn spawn(commands: &mut Commands, parent: Entity) {
    use Line::*;
    let root = commands
        .spawn((
            ChildOf(parent),
            Sheet,
            GlobalZIndex(40),
            BackgroundColor(CHARCOAL),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: px(8.),
                ..default()
            },
        ))
        .id();
    let ink = TextColor(Color::srgb_u8(232, 230, 220));
    let font = TextFont::from_font_size(FontSize::Px(16.));
    for (line, name) in [
        (Title, ""),
        (Patients, "PATIENTS TREATED"),
        (Shortcuts, "SHORTCUTS TAKEN"),
        (Complications, "COMPLICATIONS"),
        (CashChange, "NET CASH TODAY"),
        (HeatChange, "SUSPICION TODAY"),
        (Cash, "TOTAL CASH"),
        (Heat, "TOTAL SUSPICION"),
        (Start, ""),
    ] {
        let row = commands
            .spawn((
                ChildOf(root),
                Node {
                    width: px(440.),
                    height: px(if name.is_empty() { 48. } else { 32. }),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border: UiRect::top(px(if matches!(line, Cash | Patients) {
                        1.
                    } else {
                        0.
                    })),
                    ..default()
                },
                BorderColor::all(Color::srgb_u8(63, 80, 81)),
            ))
            .id();
        if !name.is_empty() {
            commands.spawn((ChildOf(row), Text::new(name), font.clone(), ink));
        }
        let mut item = commands.spawn((
            ChildOf(row),
            line,
            Text::new(String::with_capacity(48)),
            if line == Title {
                TextFont::from_font_size(FontSize::Px(24.))
            } else {
                font.clone()
            },
            ink,
        ));
        if line == Start {
            item.insert((
                Interaction::None,
                BackgroundColor(TEAL),
                BorderColor::all(TEAL),
                Node {
                    width: percent(100),
                    height: px(44.),
                    border: UiRect::left(px(4.)),
                    padding: UiRect::axes(px(16.), px(10.)),
                    ..default()
                },
            ));
        }
    }
}

pub(in crate::op3d) fn update(
    mut hub: ResMut<ClinicState>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    window: Single<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut sheet: Single<&mut Node, With<Sheet>>,
    mut labels: Query<(&Line, &mut Text)>,
    mut button: Single<(&Interaction, &mut BackgroundColor), With<Line>>,
) {
    let day = hub.day;
    let show = mode.playing() && rig.room == Room3d::ClinicHub && day.complete();
    let display = if show { Display::Flex } else { Display::None };
    let entered = sheet.display != display;
    if entered {
        sheet.display = display;
    }
    if !show {
        return;
    }
    let (hit, fill) = &mut *button;
    fill.set_if_neq(BackgroundColor(if **hit == Interaction::None {
        TEAL
    } else {
        Color::srgb_u8(55, 123, 107)
    }));
    if !entered {
        if window.focused && **hit == Interaction::Pressed && mouse.just_pressed(MouseButton::Left)
        {
            hub.start_requested = true;
        }
        return;
    }
    let d = day.totals;
    for (line, mut text) in &mut labels {
        let out = &mut text.0;
        out.clear();
        let _ = match line {
            Line::Title => write!(out, "DAY {} COMPLETE", day.day_number),
            Line::Patients => write!(out, "{}/{}", day.patients_completed_today, PATIENTS_PER_DAY),
            Line::Shortcuts => write!(out, "{}", d.daily_shortcuts_taken),
            Line::Complications => write!(out, "{}", d.daily_complications_count),
            Line::CashChange => write!(out, "{:+} EUR", d.daily_cash_delta),
            Line::HeatChange => write!(out, "{:+}", d.daily_suspicion_delta),
            Line::Cash => write!(out, "{} EUR", hub.cash),
            Line::Heat => write!(out, "{}", hub.suspicion),
            Line::Start => write!(out, "START DAY {}", day.day_number + 1),
        };
    }
}
