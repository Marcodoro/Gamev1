//! Read-only, keyboard-driven native display over the seated monitor.
//! Standing purchases stay in terminal.rs. Neither view owns a second ledger.
use super::{
    AMBER, CHARCOAL, TEAL,
    clinic_fps::LocalView,
    clinic_hub::{ClinicState, PATIENTS_PER_DAY, Target},
    clinic_world::SEATS,
    onboarding::{RUST, heat_color},
};
use crate::economy::{
    AUDIT_COOLDOWN, AUDIT_SUSPICION_THRESHOLD, BOARD_AUDIT_FINE, SHUTDOWN_SUSPICION_LIMIT,
};
use bevy::prelude::*;
use std::fmt::Write;

const W: f32 = 776.;
const ROWS: usize = SEATS.len() + 2;
const H: f32 = 168. + ROWS as f32 * 40.;
const INK: Color = Color::srgb_u8(232, 230, 220);
const SAGE: Color = Color::srgb_u8(159, 197, 171);

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Finance,
    Probation,
    Patients,
}

const NAV: [(Page, KeyCode, &str); 3] = [
    (Page::Finance, KeyCode::Digit1, "[1] FINANCIAL SUMMARY"),
    (Page::Probation, KeyCode::Digit2, "[2] PROBATION & HEAT"),
    (Page::Patients, KeyCode::Digit3, "[3] PATIENT MANIFEST"),
];

impl Page {
    fn navigate(self, keys: &ButtonInput<KeyCode>) -> Self {
        NAV.into_iter()
            .find(|(_, key, _)| keys.just_pressed(*key))
            .map_or(self, |(page, _, _)| page)
    }
}

type NamePair = (&'static str, &'static str);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Snapshot {
    page: Page,
    day: u32,
    done: u32,
    cash: i32,
    due: i32,
    heat: i32,
    arrears: i32,
    active: Option<NamePair>,
    seats: [Option<NamePair>; SEATS.len()],
}

impl Snapshot {
    fn read(hub: &ClinicState, page: Page) -> Self {
        let (day, done, cash, due, heat, _) = hub.ledger();
        Self {
            page,
            day,
            done,
            cash,
            due,
            heat,
            arrears: hub.arrears(),
            active: hub.active_name(),
            seats: std::array::from_fn(|i| {
                hub.intake(Target::Seat(i))
                    .map(|(first, last, _)| (first, last))
            }),
        }
    }

    fn row(&self, index: usize, s: &mut String) -> Color {
        use Page::*;
        let mut color = INK;
        let _ = match (self.page, index) {
            (Finance, 0) => {
                color = if self.cash >= self.due { SAGE } else { AMBER };
                write!(s, "CURRENT FUNDS       ${}", self.cash)
            }
            (Finance, 1) => write!(
                s,
                "RENT DUE            ${}   [DUE DAY {}]",
                self.due, self.day
            ),
            (Finance, 2) if self.arrears > 0 => {
                color = RUST;
                write!(
                    s,
                    "FINAL NOTICE        ${} OVERDUE / INCLUDED IN RENT",
                    self.arrears
                )
            }
            (Finance, 2) => write!(s, "OVERDUE RENT        $0"),
            (Finance, 3) | (Probation, 0) => {
                color = heat_color(self.heat);
                let state = if self.heat >= AUDIT_SUSPICION_THRESHOLD {
                    "AUDIT DUE"
                } else {
                    "BELOW AUDIT"
                };
                write!(
                    s,
                    "BOARD HEAT          {} / {SHUTDOWN_SUSPICION_LIMIT}   {state}   [AUDIT AT {AUDIT_SUSPICION_THRESHOLD}]",
                    self.heat
                )
            }
            (Probation, 1) => write!(
                s,
                "COUNTY INSPECTION   AT SHIFT END IF HEAT IS {AUDIT_SUSPICION_THRESHOLD} OR HIGHER"
            ),
            (Probation, 2) => {
                color = AMBER;
                write!(
                    s,
                    "AUDIT FINE          ${BOARD_AUDIT_FINE} BEFORE RENT / HEAT FALLS BY {AUDIT_COOLDOWN}"
                )
            }
            (Probation, 3) => {
                color = RUST;
                write!(
                    s,
                    "LICENSE REVOKED     IMMEDIATELY AT {SHUTDOWN_SUSPICION_LIMIT} HEAT"
                )
            }
            (Patients, 0) => match self.active {
                Some((first, last)) => {
                    color = SAGE;
                    write!(s, "OPEN CHART          {first} {last}")
                }
                None => write!(s, "OPEN CHART          NONE"),
            },
            (Patients, i) if i <= self.seats.len() => match self.seats[i - 1] {
                Some((first, last)) => write!(s, "WAITING   /   {i:02}    {first} {last}"),
                None => write!(s, "SEAT      /   {i:02}    VACANT"),
            },
            _ => write!(
                s,
                "SHIFT PROGRESS      {} / {PATIENTS_PER_DAY} VISITS COMPLETED",
                self.done
            ),
        };
        s.make_ascii_uppercase();
        color
    }
}

#[derive(Component)]
pub(super) struct Screen;

#[derive(Component)]
pub(super) enum Line {
    Header,
    Notice,
    Tab(usize),
    Row(usize),
    Controls,
}

impl Line {
    fn rect(&self) -> (f32, f32, f32, f32) {
        let tab = (W - 48.) / NAV.len() as f32;
        match *self {
            Self::Header => (24., 16., 352., 24.),
            Self::Notice => (384., 20., W - 408., 16.),
            Self::Tab(i) => (24. + i as f32 * tab, 64., tab, 16.),
            Self::Row(i) => (24., 116. + i as f32 * 40., W - 48., 20.),
            Self::Controls => (24., H - 48., W - 48., 16.),
        }
    }
}

pub(super) fn spawn(commands: &mut Commands, parent: Entity) {
    let frame = commands
        .spawn((
            ChildOf(parent),
            Screen,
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
    for line in [Line::Header, Line::Notice, Line::Controls]
        .into_iter()
        .chain((0..NAV.len()).map(Line::Tab))
        .chain((0..ROWS).map(Line::Row))
    {
        let (x, y, w, size) = line.rect();
        let tab = matches!(line, Line::Tab(_));
        commands.spawn((
            ChildOf(frame),
            line,
            Text::new(String::with_capacity(96)),
            TextFont::from_font_size(FontSize::Px(size)),
            TextColor(INK),
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            Node {
                position_type: PositionType::Absolute,
                left: px(x),
                top: px(y),
                width: px(w),
                height: px(36.),
                padding: UiRect::axes(px(8.), px(4.)),
                border: UiRect::left(px(if tab { 4. } else { 0. })),
                ..default()
            },
        ));
    }
}

pub(super) fn display(
    view: Res<LocalView>,
    keys: Res<ButtonInput<KeyCode>>,
    hub: Res<ClinicState>,
    mut screen: Single<&mut Node, With<Screen>>,
    mut lines: Query<(
        &Line,
        &mut Text,
        &mut TextColor,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    mut previous: Local<Option<Snapshot>>,
) {
    if !view.os_visible() || hub.day_complete() {
        if previous.take().is_some() {
            screen.display = Display::None;
        }
        return;
    }
    let page = previous
        .as_ref()
        .map_or(Page::default(), |s| s.page)
        .navigate(&keys);
    let status = Snapshot::read(&hub, page);
    if *previous == Some(status) {
        return;
    }
    *previous = Some(status);
    screen.display = Display::Flex;
    for (line, mut text, mut ink, mut bg, mut stripe) in &mut lines {
        let s = &mut text.0;
        s.clear();
        let color = match *line {
            Line::Header => {
                s.push_str("URGENT CARE OS  v0.9b");
                SAGE
            }
            Line::Notice => {
                let _ = write!(s, "[CLINIC PROBATION ACTIVE]  DAY {:02}", status.day);
                AMBER
            }
            Line::Tab(i) => {
                let (tab, _, title) = NAV[i];
                let selected = page == tab;
                s.push_str(title);
                bg.set_if_neq(BackgroundColor(if selected { TEAL } else { Color::NONE }));
                stripe.set_if_neq(BorderColor::all(if selected { SAGE } else { Color::NONE }));
                if selected { INK } else { SAGE }
            }
            Line::Row(i) => status.row(i, s),
            Line::Controls => {
                s.push_str("Q/E  CHANGE VIEW                         SPACE / ESC  STAND UP");
                SAGE
            }
        };
        ink.set_if_neq(TextColor(color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn digits_select_pages_without_consuming_swivel_keys() {
        let mut page = Page::default();
        for (next, key, _) in NAV {
            let mut keys = ButtonInput::default();
            keys.press(key);
            page = page.navigate(&keys);
            assert!(page == next);
            keys.reset_all();
            keys.press(KeyCode::KeyE);
            assert!(page.navigate(&keys) == next);
        }
    }

    #[test]
    fn summary_and_manifest_use_live_numbers_without_counting_a_chart_twice() {
        let mut data = Snapshot::read(&ClinicState::default(), Page::Finance);
        data.arrears = 18;
        data.heat = AUDIT_SUSPICION_THRESHOLD;
        let mut row = String::new();
        assert_eq!(data.row(2, &mut row), RUST);
        assert!(row.contains("$18 OVERDUE"));
        row.clear();
        assert_eq!(data.row(3, &mut row), heat_color(data.heat));
        assert!(row.contains("AUDIT DUE"));
        row.clear();
        data.page = Page::Patients;
        data.active = Some(("Al", "North"));
        data.seats[1] = Some(("Ty", "West"));
        data.row(0, &mut row);
        assert!(row.contains("AL NORTH"));
        row.clear();
        data.row(2, &mut row);
        assert!(row.contains("TY WEST") && !row.contains("AL NORTH"));
    }

    #[test]
    fn native_display_stays_in_the_clinic_viewport() {
        for size in [
            vec2(480., 270.),
            vec2(640., 360.),
            vec2(1280., 720.),
            vec2(1920., 810.),
        ] {
            let area = super::super::viewport(size);
            let scale = super::super::ui::scale(area.size());
            assert!(W * scale <= area.width() && H * scale <= area.height());
        }
    }
}
