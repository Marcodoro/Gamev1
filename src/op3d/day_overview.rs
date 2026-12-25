//! Native matte day sheet. Input is exclusive until the next queue is ready.
use super::{CHARCOAL, ClinicState, Interaction, Mode, PATIENTS_PER_DAY, Rig, Room3d, TEAL};
use crate::economy::{self, SHUTDOWN_SUSPICION_LIMIT, Shutdown, UPGRADES};
use bevy::prelude::*;
use std::fmt::Write;

const INK: Color = Color::srgb_u8(232, 230, 220);
const MUTED: Color = Color::srgb_u8(163, 176, 171);
const CONTROL: Color = Color::srgb_u8(40, 54, 55);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(in crate::op3d) enum Line {
    Title,
    Patients,
    Shortcuts,
    Complications,
    Gross,
    Tools,
    Sutures,
    Fine,
    Rent,
    Upgrades,
    CashChange,
    HeatChange,
    Cash,
    Heat,
    Due,
    Start,
    Notice,
    Reason,
    Days,
    Count,
}

#[derive(Component)]
pub(in crate::op3d) enum Block {
    Sheet,
    Shop,
    Row(Line),
}

#[derive(Component)]
pub(in crate::op3d) struct Purchase(usize);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_a_fresh_button_press_can_request_rollover() {
        let (_, mut work, mut hub) = super::super::tests::clinic();
        let c = work.preview.as_mut().unwrap();
        c.cases = PATIENTS_PER_DAY as i32;
        hub.day = super::super::DayCycleState::read(c);
        use super::super::super::onboarding::ActiveGoalStep as Goal;
        let field = super::super::super::Workspace::default();
        assert_eq!(Goal::current(&hub,&field,Room3d::ClinicHub),Some(Goal::NextDay));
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

        // A live F9 balance change refreshes the same sheet without re-entry.
        let world = app.world_mut();
        *button.single_mut(world).unwrap() = Interaction::None;
        c.cash = 500;
        c.close_clinic_day();
        world.resource_mut::<ClinicState>().sync_balance(c);
        let mut buys = world.query::<(&Purchase, &mut Interaction)>();
        for (u, mut hit) in buys.iter_mut(world) {
            if u.0 == 0 {
                *hit = Interaction::Pressed;
            }
        }
        app.update();
        assert_eq!(
            app.world().resource::<ClinicState>().purchase_requested,
            Some(UPGRADES[0].id)
        );
        assert!(c.buy_upgrade(UPGRADES[0].id));
        app.world_mut()
            .resource_mut::<ClinicState>()
            .sync_balance(c);
        app.update();
        let world = app.world_mut();
        let mut labels = world.query::<(&Purchase, &Text)>();
        assert!(
            labels
                .iter(world)
                .any(|(u, t)| u.0 == 0 && t.0.starts_with("OWNED"))
        );
        for (reason, name) in [
            (Shutdown::Foreclosed, "FORECLOSED"),
            (Shutdown::LicenseRevoked, "LICENSE REVOKED"),
        ] {
            c.survival.shutdown = Some(reason);
            app.world_mut()
                .resource_mut::<ClinicState>()
                .sync_balance(c);
            app.update();
            assert_eq!(Goal::current(app.world().resource::<ClinicState>(),&field,Room3d::ClinicHub),Some(Goal::Restart));
            assert!(
                lines
                    .iter(app.world())
                    .any(|(l, t)| *l == Line::Reason && t.0 == name)
            );
            assert!(
                lines
                    .iter(app.world())
                    .any(|(l, t)| *l == Line::Start && t.0 == "NEW GAME")
            );
            let world = app.world_mut();
            let mut blocks = world.query::<(&Block, &Node)>();
            assert!(
                blocks
                    .iter(world)
                    .any(|(b, n)| matches!(b, Block::Shop) && n.display == Display::None)
            );
        }
    }
}

pub(in crate::op3d) fn spawn(commands: &mut Commands, parent: Entity) {
    use Line::*;
    let root = commands
        .spawn((
            ChildOf(parent),
            Block::Sheet,
            GlobalZIndex(40),
            BackgroundColor(CHARCOAL),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(64.),
                ..default()
            },
        ))
        .id();
    let column = Node {
        width: px(454.),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    let left = commands.spawn((ChildOf(root), column.clone())).id();
    let font = TextFont::from_font_size(FontSize::Px(16.));
    for (line, name) in [
        (Title, ""),
        (Reason, ""),
        (Days, "DAYS SURVIVED"),
        (Count, "UPGRADES UNLOCKED"),
        (Patients, "PATIENTS TREATED"),
        (Shortcuts, "SHORTCUTS"),
        (Complications, "COMPLICATIONS"),
        (Gross, "PROCEDURE PAY"),
        (Tools, "TOOLS"),
        (Sutures, "SUTURES"),
        (Fine, "BOARD FINE"),
        (Rent, "RENT PAID"),
        (Upgrades, "UPGRADES"),
        (CashChange, "NET CASH TODAY"),
        (HeatChange, "HEAT CHANGE"),
        (Cash, "CASH"),
        (Heat, "HEAT"),
        (Due, "RENT DUE TOMORROW"),
        (Start, ""),
    ] {
        let row = commands
            .spawn((
                ChildOf(left),
                Block::Row(line),
                Node {
                    width: percent(100),
                    height: px(if name.is_empty() { 50. } else { 26. }),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border: UiRect::top(px(if matches!(line, Gross | CashChange | Cash) {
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
            commands.spawn((
                ChildOf(row),
                Text::new(name),
                font.clone(),
                TextColor(MUTED),
            ));
        }
        let mut item = commands.spawn((
            ChildOf(row),
            line,
            Text::new(String::with_capacity(64)),
            if line == Title {
                TextFont::from_font_size(FontSize::Px(24.))
            } else {
                font.clone()
            },
            TextColor(if line == Reason {
                crate::op3d::AMBER
            } else {
                INK
            }),
        ));
        if line == Start {
            item.insert((
                Interaction::None,
                BackgroundColor(TEAL),
                BorderColor::all(INK),
                Node {
                    border: UiRect::left(px(4.)),
                    width: percent(100),
                    height: px(42.),
                    padding: UiRect::axes(px(16.), px(10.)),
                    ..default()
                },
            ));
        }
    }

    let right = commands
        .spawn((
            ChildOf(root),
            Block::Shop,
            Node {
                row_gap: px(10.),
                ..column
            },
        ))
        .id();
    commands.spawn((
        ChildOf(right),
        Text::new("CLINIC UPGRADES"),
        TextFont::from_font_size(FontSize::Px(21.)),
        TextColor(INK),
    ));
    commands.spawn((
        ChildOf(right),
        Text::new("Permanent for this clinic. Buy after rent."),
        font.clone(),
        TextColor(MUTED),
    ));
    for (i, _) in UPGRADES.iter().enumerate() {
        commands.spawn((
            ChildOf(right),
            Purchase(i),
            Interaction::None,
            Text::new(String::with_capacity(144)),
            font.clone(),
            TextColor(INK),
            BackgroundColor(CONTROL),
            BorderColor::all(TEAL),
            Node {
                border: UiRect::left(px(4.)),
                width: percent(100),
                height: px(64.),
                padding: UiRect::axes(px(12.), px(11.)),
                ..default()
            },
        ));
    }
    commands.spawn((
        ChildOf(right),
        Line::Notice,
        Text::new(String::with_capacity(128)),
        font,
        TextColor(crate::op3d::AMBER),
        Node {
            width: percent(100),
            height: px(60.),
            ..default()
        },
    ));
}

pub(in crate::op3d) fn update(
    mut hub: ResMut<ClinicState>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    window: Single<&Window>,
    mouse: Res<ButtonInput<MouseButton>>,
    panel: Option<Res<super::super::dev::Panel>>,
    mut blocks: Query<(&Block, &mut Node)>,
    mut labels: Query<(&Line, &mut Text)>,
    mut button: Single<(&Interaction, &mut BackgroundColor), With<Line>>,
    mut buys: Query<
        (
            &Purchase,
            &Interaction,
            &mut BackgroundColor,
            &mut Text,
            &mut TextColor,
        ),
        Without<Line>,
    >,
    mut last: Local<Option<(usize, i32, i32, u32)>>,
) {
    let day = hub.day;
    let s = day.survival;
    let lost = s.shutdown.is_some();
    let show = mode.playing() && rig.room == Room3d::ClinicHub && hub.day_complete();
    let entered = last.is_none();
    let key = Some((hub.revision, hub.cash, hub.suspicion, day.day_number));
    if !show && entered {
        return;
    }
    if !show || *last != key {
        for (block, mut node) in &mut blocks {
            let on = match block {
                Block::Sheet => show,
                Block::Shop => !lost,
                Block::Row(line) => match line {
                    Line::Title | Line::Start | Line::Cash | Line::Heat => true,
                    Line::Reason | Line::Days | Line::Count => lost,
                    _ => !lost,
                },
            };
            let display = if on { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
    }
    if !show {
        *last = None;
        return;
    }
    let fresh = !entered && window.focused && !panel.is_some_and(|p|p.blocking()) && mouse.just_pressed(MouseButton::Left);
    let (hit, fill) = &mut *button;
    fill.set_if_neq(BackgroundColor(if **hit == Interaction::None {
        TEAL
    } else {
        Color::srgb_u8(55, 123, 107)
    }));
    if fresh && **hit == Interaction::Pressed {
        hub.start_requested = true;
    }
    if !lost {
        for (index, hit, mut fill, mut text, mut color) in &mut buys {
            let u = &UPGRADES[index.0];
            let owned = s.owned_upgrades.has(u);
            let available = !owned && hub.cash >= u.price;
            if fresh && available && *hit == Interaction::Pressed {
                hub.purchase_requested = Some(u.id);
            }
            fill.set_if_neq(BackgroundColor(if available && *hit != Interaction::None {
                TEAL
            } else if owned {
                CHARCOAL
            } else {
                CONTROL
            }));
            if *last != key {
                color.set_if_neq(TextColor(if available { INK } else { MUTED }));
                let out = &mut text.0;
                out.clear();
                let _ = if owned {
                    write!(out, "OWNED     {}", u.name)
                } else if available {
                    write!(out, "BUY  ${}     {}", u.price, u.name)
                } else {
                    write!(
                        out,
                        "${}  SHORT ${}  {}",
                        u.price,
                        u.price - hub.cash,
                        u.name
                    )
                };
                let _ = write!(out, "\n{}", u.description);
            }
        }
    }
    if *last == key {
        return;
    }
    *last = key;
    let d = day.totals;
    let l = s.ledger;
    for (line, mut text) in &mut labels {
        let out = &mut text.0;
        out.clear();
        let _ = match line {
            Line::Title if lost => write!(out, "CLINIC SHUT DOWN"),
            Line::Title => write!(out, "DAY {} COMPLETE", day.day_number),
            Line::Reason => write!(
                out,
                "{}",
                match s.shutdown {
                    Some(Shutdown::Foreclosed) => "FORECLOSED",
                    Some(Shutdown::LicenseRevoked) => "LICENSE REVOKED",
                    None => "",
                }
            ),
            Line::Days => write!(out, "{}", day.day_number.saturating_sub(1)),
            Line::Count => write!(out, "{}", s.owned_upgrades.count()),
            Line::Patients => write!(out, "{}/{}", day.patients_completed_today, PATIENTS_PER_DAY),
            Line::Shortcuts => write!(out, "{}", d.daily_shortcuts_taken),
            Line::Complications => write!(out, "{}", d.daily_complications_count),
            Line::Gross => write!(out, "+${}", l.gross),
            Line::Tools => write!(out, "-${}", l.tools),
            Line::Sutures => write!(out, "{} pairs     -${}", l.suture_pairs, l.sutures),
            Line::Fine => write!(out, "-${}", l.fine),
            Line::Rent => write!(out, "-${}", l.rent_paid),
            Line::Upgrades => write!(out, "-${}", l.investments),
            Line::CashChange => write!(out, "${:+}", d.daily_cash_delta),
            Line::HeatChange => write!(out, "{:+}", d.daily_suspicion_delta),
            Line::Cash => write!(out, "${}", hub.cash),
            Line::Heat => write!(out, "{} / {SHUTDOWN_SUSPICION_LIMIT}", hub.suspicion),
            Line::Due => write!(
                out,
                "${}",
                economy::rent(day.day_number as i32 + 1) + s.arrears
            ),
            Line::Notice => {
                if l.fine > 0 {
                    let _ = writeln!(
                        out,
                        "BOARD AUDIT: FINED ${}     HEAT -{}",
                        l.fine,
                        economy::AUDIT_COOLDOWN
                    );
                }
                if s.rent_overdue_warnings > 0 {
                    write!(
                        out,
                        "FINAL NOTICE: RENT UNPAID — PAY OR FORECLOSE\n${} added to tomorrow's rent.",
                        s.arrears
                    )
                } else {
                    write!(
                        out,
                        "Board audit at {} heat. License revoked at {}.",
                        economy::AUDIT_SUSPICION_THRESHOLD,
                        SHUTDOWN_SUSPICION_LIMIT
                    )
                }
            }
            Line::Start if lost => write!(out, "{}", super::super::onboarding::ActiveGoalStep::Restart.label()),
            Line::Start => write!(out, "{} {}", super::super::onboarding::ActiveGoalStep::NextDay.label(), day.day_number + 1),
        };
    }
}
