use bevy::prelude::*;
use crate::{game::{Game, Page}, pc::Desktop};
use super::{Workspace, camera::Station};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Room3d {
    #[default]
    Op,
    Office,
    Exam,
}

pub(super) struct Room {
    pub kind: Room3d,
    pub root: Entity,
    pub lights: Entity,
}

#[derive(Resource)]
pub(super) struct Rooms {
    rooms: [Room; 3],
    current: Option<Room3d>,
}

impl Rooms {
    pub fn spawn(commands: &mut Commands) -> Self {
        let rooms = [Room3d::Op, Room3d::Office, Room3d::Exam].map(|kind| {
            let root = commands.spawn((Transform::default(), Visibility::Hidden)).id();
            let lights = commands.spawn((ChildOf(root), Transform::default(), Visibility::Hidden)).id();
            Room { kind, root, lights }
        });
        Self { rooms, current: None }
    }

    pub fn get(&self, kind: Room3d) -> &Room {
        self.rooms.iter().find(|room| room.kind == kind).unwrap()
    }

    pub fn show(&mut self, commands: &mut Commands, selected: Option<Room3d>) {
        if self.current == selected { return; }
        for room in &self.rooms {
            if Some(room.kind) != self.current && Some(room.kind) != selected { continue; }
            let visible = if Some(room.kind) == selected { Visibility::Inherited } else { Visibility::Hidden };
            commands.entity(room.root).insert(visible);
            commands.entity(room.lights).insert(visible);
        }
        self.current = selected;
    }
}

// Reuse the actual PC and storage pages. A preview or interrupted case must
// never write the title screen's sample funds or a half-played case to disk.
pub(super) enum Panel {
    Parked(Box<Game>),
    Desk { page: Page, pc: Desktop, paused: bool, settings: bool, help: bool },
}

impl Panel {
    pub fn open(game: &mut Game, work: &Workspace, target: Station) -> Self {
        game.release_input();
        let parked = if work.preview.is_none() && !game.training() && matches!(game.page,
            Page::Desk | Page::Computer | Page::Office | Page::Lobby | Page::Storage | Page::Projects | Page::Ledger)
        {
            Self::Desk {
                page: game.page, pc: std::mem::take(&mut game.pc),
                paused: std::mem::take(&mut game.paused),
                settings: std::mem::take(&mut game.settings),
                help: std::mem::take(&mut game.help),
            }
        } else {
            let mut visit = Game::new(None);
            visit.c = work.career(game).clone();
            visit.prefs = game.prefs.clone();
            Self::Parked(Box::new(std::mem::replace(game, visit)))
        };
        if target == Station::Storage {
            game.open_storage();
        } else {
            game.page = Page::Computer;
        }
        parked
    }

    pub fn close(self, game: &mut Game, work: &mut Workspace) {
        game.release_input();
        match self {
            Self::Parked(original) => {
                if let Some(preview) = &mut work.preview {
                    *preview = game.c.clone();
                }
                *game = *original;
            }
            Self::Desk { page, pc, paused, settings, help } => {
                game.page = page;
                game.pc = pc;
                game.paused = paused;
                game.settings = settings;
                game.help = help;
                if page == Page::Storage { game.refresh_storage(); }
            }
        }
        work.enter(game);
    }
}

// Room-local fill, outside the shadow budget. Visibility follows just the
// lights parent, exactly like the shadowed ceiling pools.
pub(super) fn bounce(commands: &mut Commands, parent: Entity, position: Vec3, intensity: f32) {
    commands.spawn((ChildOf(parent), PointLight {
        color: Color::srgb_u8(206,221,229), intensity, range: 3.8, ..default()
    }, Transform::from_translation(position)));
}
