//! Presentation clocks follow actual seat identity, never queue index alone.
//! A single shared cooldown keeps three impatient visitors from talking over each other.
use super::{
    CHARCOAL, Mode, Rig, Room3d,
    clinic_fps::{FirstPersonController, LocalView},
    clinic_hub::{ClinicState, Target},
    clinic_world::SEATS,
    dev,
    patients::CharacterProfile,
};
use bevy::prelude::*;
use std::fmt::Write;

const LIFE: f32 = 3.5;
type Visitor = (u64, CharacterProfile);
#[derive(Default, Copy, Clone)]
struct Wait {
    person: Option<Visitor>,
    seconds: f32,
    next_line: usize,
}
#[derive(Resource, Default)]
pub(super) struct WaitingRoom {
    seats: [Wait; SEATS.len()],
    generation: u64,
    cooldown: f32,
    next: usize,
    speaking: Option<(usize, f32)>,
}
impl WaitingRoom {
    pub fn seconds(&self, seat: usize) -> f32 {
        self.seats[seat].seconds
    }
    pub fn profile(&self, seat: usize) -> Option<CharacterProfile> {
        self.seats[seat].person.map(|(_, p)| p)
    }
    fn advance(
        &mut self,
        generation: u64,
        people: [Option<Visitor>; SEATS.len()],
        dt: f32,
        audible: bool,
    ) -> Option<(usize, &'static str)> {
        if generation != self.generation {
            *self = Self {
                generation,
                ..default()
            };
        }
        let mut occupied = false;
        for (i, (seat, person)) in self.seats.iter_mut().zip(people).enumerate() {
            let key = |v: Option<Visitor>| v.map(|(seed, p)| (seed, p.id));
            if key(seat.person) != key(person) {
                if self.speaking.is_some_and(|(index, _)| index == i) {
                    self.speaking = None;
                }
                *seat = Wait {
                    person,
                    ..default()
                };
            }
            if person.is_some() {
                seat.seconds += dt;
                occupied = true;
            }
        }
        if !audible || !occupied {
            self.speaking = None;
            if !occupied {
                self.cooldown = 0.;
            }
            return None;
        }
        if let Some((_, life)) = &mut self.speaking {
            *life -= dt;
            if *life <= 0. {
                self.speaking = None;
            }
        }
        self.cooldown = (self.cooldown - dt).max(0.);
        if self.cooldown > 0. {
            return None;
        }
        for offset in 0..SEATS.len() {
            let i = (self.next + offset) % SEATS.len();
            let seat = &mut self.seats[i];
            let Some((seed, person)) = seat.person else {
                continue;
            };
            let stagger = (seed.wrapping_add(i as u64 * 3) % 7) as f32;
            if seat.seconds < 22. + stagger {
                continue;
            }
            let lines = person.dialogue.waiting_lines;
            let line = lines[seat.next_line];
            seat.next_line = (seat.next_line + 1) % lines.len();
            self.next = (i + 1) % SEATS.len();
            self.speaking = Some((i, LIFE));
            self.cooldown = 26. + stagger - (seat.seconds / 20.).min(6.);
            return Some((i, line));
        }
        None
    }
}

#[derive(Component)]
pub(super) struct Remark;

pub(super) fn hud(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        ChildOf(parent),
        Remark,
        GlobalZIndex(22),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(152.),
            left: px(20.),
            max_width: percent(85.),
            padding: UiRect::axes(px(12.), px(7.)),
            ..default()
        },
        Text::new(String::with_capacity(144)),
        TextFont::from_font_size(FontSize::Px(16.)),
        TextColor::default(),
        BackgroundColor(CHARCOAL),
        bevy::ui::FocusPolicy::Pass,
    ));
}

pub(super) fn tick(
    mut room: ResMut<WaitingRoom>,
    mode: Res<Mode>,
    rig: Res<Rig>,
    hub: Res<ClinicState>,
    panel: Res<dev::Panel>,
    time: Res<Time>,
    view: Res<LocalView>,
    player: Single<&Transform, With<FirstPersonController>>,
    mut chip: Single<(&mut Node, &mut Text, &mut TextColor, &mut BackgroundColor), With<Remark>>,
) {
    let roaming = mode.playing()
        && rig.room == Room3d::ClinicHub
        && view.show_body()
        && !panel.blocking()
        && !hub.day_complete();
    let p = player.translation;
    let nearby = roaming && (-9.2..2.65).contains(&p.x) && (3.16..9.16).contains(&p.z);
    let dt = if roaming { time.delta_secs() } else { 0. };
    let (node, text, ink, paper) = &mut *chip;
    if let Some((i, line)) = room.advance(
        mode.generation,
        std::array::from_fn(|i| hub.seated(i)),
        dt,
        nearby,
    ) && let Some((first, _, _)) = hub.intake(Target::Seat(i))
    {
        text.0.clear();
        let _ = write!(text.0, "{first}    /    {line}");
    }
    let display = if let Some((_, life)) = room.speaking {
        let opacity = (life / 0.55).min(1.);
        ink.set_if_neq(TextColor(Color::srgb_u8(232, 230, 220).with_alpha(opacity)));
        paper.set_if_neq(BackgroundColor(CHARCOAL.with_alpha(opacity)));
        Display::Flex
    } else {
        Display::None
    };
    if node.display != display {
        node.display = display;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_speaker_at_a_time_replacement_overlay_and_new_game() {
        let mut room = WaitingRoom::default();
        let mut people =
            std::array::from_fn(|i| Some((i as u64, super::super::patients::seeded(i as u64))));
        assert!(room.advance(0, people, 19., true).is_none());
        assert_eq!(room.advance(0, people, 4., true).unwrap().0, 0);
        let first = room.cooldown;
        assert!((20. ..32.).contains(&first));
        assert!(room.advance(0, people, 1., false).is_none());
        assert!(room.speaking.is_none());
        assert!(room.advance(0, people, first - 1., true).is_none());
        assert_eq!(room.advance(0, people, 1.1, true).unwrap().0, 1);
        people[1] = None;
        room.advance(0, people, 0., true);
        assert!(room.speaking.is_none() && room.profile(1).is_none());
        assert_eq!(room.seconds(1), 0.);
        assert!(room.advance(1, people, 0., true).is_none());
        assert_eq!(room.seconds(0), 0.);
        people[2] = None;
        room.advance(1, people, 140., true);
        assert!(room.cooldown < first);
        room.advance(1, people, LIFE, true);
        assert!(room.speaking.is_none());
    }

    #[test]
    fn actual_chip_disappears_on_focus_loss_and_station_handoff() {
        use crate::op3d::{Workspace, clinic_fps};
        let mut game = crate::game::Game::new(None);
        let mut work = Workspace::default();
        work.enter(&game);
        let mut hub = ClinicState::default();
        hub.arrive(&mut work, &mut game);
        let mut rig = Rig::default();
        rig.enter(Room3d::ClinicHub);
        let mut app = App::new();
        app.insert_resource(hub)
            .insert_resource(rig)
            .init_resource::<dev::Panel>()
            .init_resource::<LocalView>()
            .init_resource::<WaitingRoom>()
            .insert_resource(Mode {
                active: true,
                loaded: true,
                ..default()
            })
            .init_resource::<Time>()
            .add_systems(PreUpdate, clinic_fps::cursor)
            .add_systems(Update, tick);
        let w = app.world_mut();
        let root = w.spawn_empty().id();
        let window = w
            .spawn(Window {
                focused: true,
                ..default()
            })
            .id();
        clinic_fps::spawn(&mut w.commands());
        hud(&mut w.commands(), root);
        w.flush();
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(31));
        let visible = |app: &mut App| {
            app.update();
            let w = app.world_mut();
            let (node, label) = w
                .query_filtered::<(&Node, &Text), With<Remark>>()
                .single(w)
                .unwrap();
            node.display != Display::None && !label.0.is_empty()
        };
        assert!(visible(&mut app));
        app.world_mut().get_mut::<Window>(window).unwrap().focused = false;
        assert!(!visible(&mut app));
        app.world_mut().get_mut::<Window>(window).unwrap().focused = true;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(33));
        assert!(visible(&mut app));
        for room in [Room3d::Exam, Room3d::Op] {
            app.world_mut().resource_mut::<Rig>().enter(room);
            assert!(!visible(&mut app));
        }
    }
}
