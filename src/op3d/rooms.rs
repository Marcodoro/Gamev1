use bevy::prelude::*;
use crate::{game::{Game, Page}, pc::Desktop};
use super::{Workspace, camera::Station};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Room3d {
    #[default]
    Op,
    Office,
    Exam,
    ClinicHub,
}

impl Room3d {
    pub const fn offset(self)->Vec3 {
        match self {Self::Exam=>super::clinic_world::EXAM,_=>Vec3::ZERO}
    }
    pub fn local_ray(self, mut ray:Ray3d)->Ray3d {ray.origin-=self.offset();ray}
}

pub(super) struct Room {
    pub kind: Room3d,
    pub root: Entity,
}

#[derive(Resource)]
pub(super) struct Rooms {
    rooms: [Room; 4],
    pub current: Option<Room3d>,
}

impl Rooms {
    pub fn spawn(commands: &mut Commands) -> Self {
        let rooms = [Room3d::Op, Room3d::Office, Room3d::Exam, Room3d::ClinicHub].map(|kind| {
            let root = commands.spawn((Transform::from_translation(kind.offset()), Visibility::Hidden)).id();
            Room { kind, root }
        });
        Self { rooms, current: None }
    }

    pub fn mount_op(&self, commands: &mut Commands, assets: &AssetServer) {
        super::scene::spawn(commands, assets, self.get(Room3d::Op));
    }

    pub fn get(&self, kind: Room3d) -> &Room {
        self.rooms.iter().find(|room| room.kind == kind).unwrap()
    }

    pub fn show(&mut self, commands: &mut Commands, selected: Option<Room3d>) {
        if self.current == selected { return; }
        for room in &self.rooms {
            // The operator changes control modes. The hospital never swaps sets.
            let show=selected.is_some_and(|r| (r==Room3d::Office)==(room.kind==Room3d::Office));
            commands.entity(room.root).insert(if show{Visibility::Inherited}else{Visibility::Hidden});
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
            visit.prefs = game.prefs;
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
