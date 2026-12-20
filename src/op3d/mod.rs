mod camera;
mod cases;
mod office;
mod patient;
mod physics;
mod rooms;
mod scene;
mod tools;
mod ui;

use bevy::{
    camera::{RenderTarget, ShadowLodOrigin, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    image::ImageSampler,
    input::InputSystems,
    light::{DirectionalLightShadowMap, ShadowFilteringMethod, cluster::{ClusterConfig, GlobalClusterSettings}},
    prelude::*,
    render::{ExtractSchedule, MainWorld, RenderApp, render_resource::{PipelineCache, TextureFormat}},
    window::WindowResized,
};

use crate::{Clinic, career::Career, game::{Game, Page}, stock::Lot};
use camera::{Rig, Station};
use physics::Bench;
use rooms::{Panel, Room3d, Rooms};
use tools::{Tool, ToolId};

const HEIGHT: u32 = 270;
const TEAL: Color = Color::srgb_u8(0x2a, 0x69, 0x5b);
const AMBER: Color = Color::srgb_u8(0xc9, 0x8b, 0x32);
const CHARCOAL: Color = Color::srgb_u8(0x17, 0x19, 0x1c);

pub struct OpRoomPlugin;

#[derive(Component)]
pub struct GameCamera;

#[derive(Component)]
struct OpCamera;

#[derive(Component)]
struct OpRoot;

#[derive(Default, Resource)]
struct Compiling(bool);

#[derive(Resource, Default)]
pub struct Mode {
    active: bool,
    pub(crate) loaded: bool,
    menu: ui::MenuState,
    panel: Option<Panel>,
}

impl Mode {
    fn playing(&self) -> bool {
        self.active && self.menu == ui::MenuState::Hidden
    }

    pub fn active(&self) -> bool {
        self.active
    }

    pub fn in_panel(&self) -> bool {
        self.panel.is_some()
    }
}

impl Plugin for OpRoomPlugin {
    fn build(&self, app: &mut App) {
        app.world().resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>()
            .insert_asset("assets/models/OPSaal.glb".into(), std::path::Path::new("models/OPSaal.glb"),
                &include_bytes!("../../assets/models/OPSaal.glb")[..]);
        app.sub_app_mut(RenderApp).add_systems(ExtractSchedule,
            |mut main: ResMut<MainWorld>, pipelines: Res<PipelineCache>| {
                main.resource_mut::<Compiling>().0 = pipelines.waiting_pipelines().next().is_some();
            });
        app.init_resource::<Compiling>()
            .init_resource::<Mode>()
            .init_resource::<Rig>()
            .init_resource::<Workspace>()
            .init_resource::<scene::TablePlacement>()
            .insert_resource(DirectionalLightShadowMap { size: 512 })
            .add_systems(Startup, setup)
            .add_systems(PreUpdate, switch.after(InputSystems))
            .add_systems(Update, (resize, ui::resize))
            .add_systems(Update, (camera::navigate,
                (cases::prepare, interact, sync_models, ui::update).chain().run_if(playing),
                cases::refresh, ui::menu, ui::feedback, scene::highlight, cache_view)
                .chain().run_if(|mode: Res<Mode>| mode.active()));
        #[cfg(debug_assertions)]
        app.add_systems(Update, ui::fps.run_if(playing))
            .add_systems(Update, scene::adjust_table.before(camera::navigate)
                .run_if(playing));
    }
}

fn playing(mode: Res<Mode>) -> bool { mode.playing() }

fn target_size(window: Vec2) -> UVec2 {
    let width = (window.x * HEIGHT as f32 / window.y.max(1.)).round();
    UVec2::new(width.max(1.) as u32, HEIGHT)
}

fn canvas(size: UVec2) -> Image {
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    image
}

fn setup(mut commands: Commands, window: Single<&Window>, mut images: ResMut<Assets<Image>>,
    mut clusters: ResMut<GlobalClusterSettings>,
    mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // At most three lights per view. Give every pixel the same small light list.
    clusters.gpu_clustering = None;
    let rooms = Rooms::spawn(&mut commands);
    office::spawn(&mut commands, rooms.get(Room3d::Office), &mut meshes, &mut materials);
    commands.insert_resource(rooms);
    let target = images.add(canvas(target_size(window.size())));
    commands.spawn((
        OpCamera,
        Camera3d::default(),
        ClusterConfig::Single,
        bevy::render::view::NoIndirectDrawing,
        ShadowLodOrigin,
        Camera { order: -1, is_active: false, ..default() },
        RenderTarget::Image(target.clone().into()),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        ShadowFilteringMethod::Hardware2x2,
        AmbientLight {
            color: Color::srgb_u8(204, 216, 225),
            brightness: 475.,
            ..default()
        },
        camera::overview(window.size()),
    ));

    // Only the UI image and its three labels belong to this window camera.
    let display = commands.spawn((
        OpCamera,
        Camera2d,
        Camera { is_active: false, ..default() },
        RenderLayers::layer(1),
        Msaa::Off,
    )).id();
    ui::spawn(&mut commands, display, target, &mut images);
}

fn resize(
    mut events: MessageReader<WindowResized>,
    window: Single<&Window>,
    target: Single<&RenderTarget, (With<OpCamera>, With<Camera3d>)>,
    mut images: ResMut<Assets<Image>>,
) {
    if events.read().last().is_none() || window.width() < 1. || window.height() < 1. {
        return;
    }
    let RenderTarget::Image(target) = *target else { return };
    let size = target_size(window.size());
    if images.get(&target.handle).is_some_and(|image| image.size() != size) {
        *images.get_mut(&target.handle).unwrap() = canvas(size);
    }
}

// Keep presenting the last image at window rate. Only the expensive shadow and
// geometry pass can sleep. Picking uses the last rendered camera projection.
fn cache_view(
    mut lens: Single<(&mut Camera, Ref<Transform>), (With<OpCamera>, With<Camera3d>)>,
    mode: Res<Mode>,
    mut resized: MessageReader<WindowResized>,
    compiling: Res<Compiling>,
    screens: Query<(), Changed<cases::Screen>>,
    dirty: Query<(), (
        Or<(With<Mesh3d>, With<tools::Model>, With<tools::Mark>, With<scene::Table>, With<scene::PropModel>)>,
        Or<(Changed<Transform>, Changed<Visibility>, Changed<MeshMaterial3d<StandardMaterial>>)>,
    )>,
    mut frames: Local<u32>,
) {
    let resize = resized.read().last().is_some();
    if compiling.0 || resize || mode.is_changed() || lens.1.is_changed()
        || !dirty.is_empty() || !screens.is_empty() {
        // Let asynchronous extraction, compilation and the shadow pass catch up.
        *frames = 8;
    }
    if lens.0.is_active != (*frames > 0) {
        lens.0.is_active = *frames > 0;
    }
    *frames = frames.saturating_sub(1);
}

// PreUpdate decides who owns the entire frame, including the edge that exits the room.
fn switch(
    mut commands: Commands,
    assets: Res<AssetServer>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut mode: ResMut<Mode>,
    mut work: ResMut<Workspace>,
    mut clinic: ResMut<Clinic>,
    rooms: Res<Rooms>,
    mut rig: ResMut<Rig>,
    mut cameras: Query<(&mut Camera, Has<OpCamera>), Or<(With<GameCamera>, With<OpCamera>)>>,
    mut roots: Query<&mut Visibility, With<OpRoot>>,
) {
    use ui::{MenuAction, MenuState};
    if clinic.smoke { return; }
    let toggle = cfg!(debug_assertions) && keys.just_pressed(KeyCode::F7);
    let click = mouse.just_pressed(MouseButton::Left);
    let escape = keys.just_pressed(KeyCode::Escape);
    let back = mode.playing() && ((escape && !rig.zoomed() && rig.locked())
        || (click && ui::button_at(&window, &rig, work.case.done()) == Some(ui::Button::Back)));
    if !mode.loaded {
        if let Some(loader) = &clinic.loading {
            if !loader.is_finished() { return; }
            clinic.game = clinic.loading.take().unwrap().join().expect("load clinic");
        }
        scene::spawn(&mut commands, &assets, rooms.get(Room3d::Op));
        mode.loaded = true;
        mode.active = true;
        mode.menu = MenuState::Main;
        work.enter(&clinic.game);
    } else if !window.focused {
        return;
    } else if mode.in_panel() {
        if !toggle && matches!(clinic.game.page, Page::Computer | Page::Storage | Page::Market) {
            return;
        }
        mode.panel.take().unwrap().close(&mut clinic.game, &mut work);
        mode.active = !toggle;
        rig.enter(Room3d::Office);
    } else if toggle && mode.active {
        mode.active = false;
        mode.menu = MenuState::Hidden;
        work.bench.release();
        work.bench.drop_floor();
    } else if toggle {
        mode.active = true;
        *rig = Rig::default();
        work.enter(&clinic.game);
    } else if back {
        work.bench.release();
        work.bench.drop_floor();
        rig.enter(Room3d::Op);
        mode.menu = MenuState::Main;
    } else if mode.menu != MenuState::Hidden {
        let action = if escape && mode.menu == MenuState::Settings {
            Some(MenuAction::Back)
        } else if click {
            ui::menu_hit(&window, mode.menu)
        } else { None };
        match action {
            Some(MenuAction::Enter(room)) => {
                rig.enter(room);
                mode.menu = MenuState::Hidden;
            }
            Some(MenuAction::Settings) => mode.menu = MenuState::Settings,
            Some(MenuAction::Back) => mode.menu = MenuState::Main,
            Some(MenuAction::Window) => {
                let game = &mut clinic.game;
                game.prefs.fullscreen = !game.prefs.fullscreen;
                game.options_error = !game.prefs.save(game.path.as_deref());
            }
            None => return,
        }
    } else if mode.active && let Some(action) = rig.pending.take() {
        work.bench.drop_floor();
        match action {
            Station::OpDoor => rig.enter(Room3d::Op),
            Station::Office => rig.enter(Room3d::Office),
            Station::Pc | Station::Storage => {
                mode.panel = Some(Panel::open(&mut clinic.game, &work, action));
                mode.active = false;
            }
            _ => return,
        }
    } else {
        return;
    }
    rooms.show(&mut commands, mode.active.then_some(rig.room));
    for (mut camera, op) in &mut cameras {
        camera.is_active = op == mode.active();
    }
    for mut visibility in &mut roots {
        *visibility = if mode.active() { Visibility::Inherited } else { Visibility::Hidden };
    }
}

#[derive(Resource)]
struct Workspace {
    bench: Bench,
    case: cases::Case,
    session: Option<(bool, bool, u32, i32)>,
    preview: Option<Career>,
    issued: Vec<Lot>,
    order: Option<usize>,
    hint: &'static str,
    notice: (&'static str, f32),
    cash_flash: (Color, f32),
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            bench: Bench::new(scene::TablePlacement::default().surface()),
            case: cases::Case::new(0, 0),
            session: None, preview: None, issued: Vec::new(), order: None,
            hint: "", notice: ("", 0.), cash_flash: (CHARCOAL, 0.),
        }
    }
}

impl Workspace {
    fn enter(&mut self, game: &Game) {
        // A title-screen visit must never replace a saved hospital.
        let preview = game.training() || matches!(game.page, Page::Title | Page::Start | Page::Replace
            | Page::Letter | Page::Ending | Page::Tutorial | Page::Graduated);
        let key = (preview, game.training(), game.c.seed, game.c.day);
        if self.session != Some(key) {
            *self = Self::default();
            self.session = Some(key);
            let seed = if preview {
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default().as_nanos() as u64
            } else {
                ((game.c.seed as u64) << 32) ^ (game.c.day as u64).wrapping_mul(65537) ^ game.c.cases as u64
            };
            self.case = cases::Case::first(seed);
            self.preview = preview.then(|| {
                let mut c = Career::new(false);
                c.rack = true;
                c.stock.slots.fill(None);
                c
            });
        }
        self.order = None;
        self.notice.1 = 0.;
        let c = self.preview.as_ref().unwrap_or(&game.c);
        self.issued.retain(|lot| lot.until >= c.day && c.stock.slots.contains(&Some(*lot)));
        for id in [ToolId::Film, ToolId::ShadyFilm, ToolId::Cryo, ToolId::Ice] {
            if !self.issued.iter().any(|&lot| ToolId::from_lot(lot) == id)
                && c.packed().map(ToolId::from_lot) != Some(id)
            {
                self.bench.remove(id);
            }
        }
        if let Some(id) = c.packed().map(ToolId::from_lot)
            && !self.bench.has(id)
        {
            // Reserve a marked position even when every dock was occupied last visit.
            if !(0..4).any(|i| self.bench.free(i)) {
                let others: Vec<_> = self.bench.poses().map(|(tool, ..)| tool).collect();
                self.bench = Bench::new(scene::TablePlacement::default().surface());
                self.case.rebuild = true;
                for (i, tool) in others.into_iter().enumerate() {
                    self.bench.spawn(tool, i + 1);
                }
            }
            if let Some(i) = (0..4).find(|&i| self.bench.free(i)) {
                self.bench.spawn(id.quote(c), i);
            }
        }
    }

    fn career<'a>(&'a self, game: &'a Game) -> &'a Career {
        self.preview.as_ref().unwrap_or(&game.c)
    }

    fn purchase(&mut self, game: &mut Game, id: ToolId) -> Result<(), &'static str> {
        if self.bench.has(id) { return Err("ALREADY ISSUED"); }
        let i = self.order.filter(|&i| self.bench.free(i))
            .or_else(|| (0..8).find(|&i| self.bench.free(i))).ok_or("CLEAR TRAY")?;
        let tool = id.quote(self.career(game));
        if let Some(preview) = &mut self.preview {
            tool.buy(preview)?;
        } else {
            // Persist only the transaction. Saving the live Game here could checkpoint
            // an unfinished 2D diagnosis or change the reservation under a patient.
            let mut checkpoint = game.checkpoint.clone();
            if let Some(saved) = &mut checkpoint {
                tool.buy(saved)?;
            }
            tool.buy(&mut game.c)?;
            if let Some(saved) = checkpoint {
                if let Some(path) = &game.path {
                    game.save_error = saved.save(path).is_err();
                }
                game.checkpoint = Some(saved);
            }
            if tool.lot.is_some() && game.page == Page::Storage {
                game.refresh_storage();
            }
        }
        if let Some(lot) = tool.lot {
            self.issued.push(lot);
        }
        self.bench.spawn(tool, i);
        self.order = None;
        Ok(())
    }
}

fn plane(ray: Ray3d, y: f32) -> Option<Vec3> {
    let t = (y - ray.origin.y) / ray.direction.y;
    (t.is_finite() && t >= 0.).then(|| ray.get_point(t))
}

fn hit_tool(bench: &Bench, ray: Ray3d, patient: bool) -> Option<Tool> {
    bench.poses().filter(|(_, _, _, side)| *side == patient)
        .filter_map(|(tool, pos, rotation, _)| {
            let inv = rotation.inverse();
            let local = Ray3d::new(inv * (ray.origin - pos), inv * ray.direction);
            let bounds = Aabb3d::new(Vec3::ZERO, tool.half + Vec3::splat(0.005));
            RayCast3d::from_ray(local, 10.).aabb_intersection_at(&bounds).map(|d| (tool, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|pair| pair.0)
}

fn interact(
    mut work: ResMut<Workspace>,
    mut rig: ResMut<Rig>,
    mut clinic: ResMut<Clinic>,
    table: Res<scene::TablePlacement>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    sockets: Query<&patient::PatientSockets>,
    lens: Single<(&Camera, &GlobalTransform), (With<Camera3d>, With<OpCamera>)>,
) {
    let game = &mut clinic.game;
    let dt = time.delta_secs();
    let patient = rig.station == Station::Patient;
    let prep = rig.station == Station::PrepTable;
    let click = mouse.just_pressed(MouseButton::Left);
    let mut aim = None;
    let mut turn = 0.;
    work.hint = "";
    if rig.room != Room3d::Op { return; }
    let Ok(sockets) = sockets.single() else { return };
    work.notice.1 = (work.notice.1 - dt).max(0.);
    work.cash_flash.1 = if prep { (work.cash_flash.1 - dt).max(0.) } else { 0. };
    work.bench.fit_patient(table.surface());
    if !prep || !rig.locked() {
        work.order = None;
        if !rig.locked() || !patient { work.notice.1 = 0.; }
    }
    if !window.focused || !(prep || patient) {
        work.bench.release();
    } else if !rig.locked() {
        work.bench.carry(rig.progress());
    } else {
        work.bench.carry(1.);
        let cursor = window.cursor_position();
        let ray = camera::cursor_ray(&window, lens.0, lens.1);
        if let Some((tool, position, _)) = work.bench.in_hand() {
            if !mouse.pressed(MouseButton::Left) {
                work.bench.release();
            } else if keys.just_pressed(KeyCode::KeyT) {
                work.bench.transfer();
                rig.go(if prep { Station::Patient } else { Station::PrepTable }, &table);
            } else {
                if patient {
                    work.hint = work.case.hint(Some(tool.id));
                    let socket = sockets.get(work.case.zone());
                    let right = Quat::from_rotation_y(table.surface().yaw) * Vec3::X;
                    aim = ray.and_then(|r| plane(r, socket.world_pos.y + tool.half.y + 0.015))
                        .map(|goal| work.case.steer(tool.id, position, goal, right));
                } else {
                    aim = ray.and_then(|r| plane(r, physics::PREP.top.y + physics::LIFT));
                }
                if !keys.pressed(KeyCode::KeyO) {
                    turn = (keys.pressed(KeyCode::KeyE) as i32 - keys.pressed(KeyCode::KeyQ) as i32) as f32;
                }
            }
        } else if work.order.is_some()
            && let Some(id) = ui::offer_at(window.size(), cursor)
        {
            let tool = id.quote(work.career(game));
            work.hint = if work.bench.has(id) { "ALREADY ISSUED" }
                else if let Some(reason) = tool.blocked(work.career(game)) { reason }
                else if tool.lot.is_some_and(|lot| lot.shady) { "NIGHT STOCK   /   HEAT" }
                else { id.name() };
            if click {
                match work.purchase(game, id) {
                    Ok(()) => {
                        work.notice = (id.name(), 0.85);
                        work.cash_flash = (TEAL, 0.3);
                    }
                    Err(reason) => {
                        work.notice = (reason, 1.1);
                        if reason == "LOW CASH" { work.cash_flash = (AMBER, 0.3); }
                    }
                }
            }
        } else if ui::button_at(&window, &rig, work.case.done()).is_none() && let Some(ray) = ray {
            if let Some(tool) = hit_tool(&work.bench, ray, patient) {
                work.hint = tool.id.name();
                if click {
                    work.order = None;
                    work.notice.1 = 0.;
                    work.bench.grab(tool.id);
                    game.effects.push((1013, 0.34));
                }
            } else if prep {
                let slip = plane(ray, physics::SLIP.top.y).is_some_and(|p| physics::SLIP.contains(p));
                let mark = plane(ray, physics::TRAY.top.y).and_then(|p| {
                    (0..4).find(|&i| work.bench.free(i) && physics::slot(i).distance(p) <= 0.059)
                });
                if slip || mark.is_some() { work.hint = "ORDER"; }
                if click {
                    if slip || mark.is_some() { game.effects.push((401, 0.38)); }
                    work.order = match work.order {
                        None if slip => Some(0),
                        Some(_) if slip || work.order == mark => None,
                        _ => mark,
                    };
                    work.notice.1 = 0.;
                }
            }
        }
    }
    if let Some((id, speed)) = work.bench.advance(dt, aim, turn) {
        let cue = match id {
            ToolId::Clamp | ToolId::Pliers => 1000,
            ToolId::Cryo | ToolId::Ice | ToolId::Glue => 1002,
            _ => 420,
        };
        game.effects.push((cue, (speed * 0.29).clamp(0.10, 0.52)));
    }
    if let Some((bump, speed)) = work.bench.caster_sound {
        game.effects.push((if bump { 1015 } else { 1014 }, (speed * 0.20).clamp(0.09, 0.42)));
    }
    let held = if patient && rig.locked() && mouse.pressed(MouseButton::Left)
        && aim.is_some() && window.focused { work.bench.in_hand() } else { None };
    if work.case.tick(dt.min(0.05), held, sockets, table.surface().yaw, &mut game.effects) {
        rig.bump = 0.24;
        work.notice = (if work.case.done() { work.case.record.case_kind } else { "STEP COMPLETE" }, 0.75);
    }
    if work.hint.is_empty() && rig.locked() && rig.zoomed() && work.bench.held().is_none() {
        work.hint = work.case.hint(None);
    }
}

fn sync_models(
    work: Res<Workspace>,
    mut models: Query<(&tools::Model, &mut Visibility, &mut Transform)>,
    mut marks: Query<(&tools::Mark, &mut Visibility), Without<tools::Model>>,
    mut props: Query<(&scene::PropModel, &mut Transform), Without<tools::Model>>,
) {
    for (model, mut pose) in &mut props {
        let (p, q) = work.bench.floor_pose(model.0);
        let rotation = q * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        if pose.translation != p || pose.rotation != rotation {
            pose.translation = p;
            pose.rotation = rotation;
        }
    }
    for (model, mut visibility, mut pose) in &mut models {
        if let Some((_, p, q, _)) = work.bench.poses().find(|(t, ..)| t.id == model.0) {
            pose.set_if_neq(Transform::from_translation(p).with_rotation(q));
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
    for (mark, mut visibility) in &mut marks {
        visibility.set_if_neq(if work.bench.free(mark.0) { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stock::Supply;
    use tools::ToolTier;

    #[test]
    fn purchase_is_atomic_and_does_not_checkpoint_the_patient() {
        let mut game = Game::new(None);
        game.page = Page::Desk;
        game.c.cash = 40;
        game.save();
        game.c.examined = true;
        let mut work = Workspace::default();
        work.enter(&game);
        let price = ToolId::Clamp.quote(&game.c).cost;
        work.purchase(&mut game, ToolId::Clamp).unwrap();
        assert_eq!((game.c.cash, game.c.expenses, game.c.stock.spent), (40 - price, price, price));
        let checkpoint = game.checkpoint.as_ref().unwrap();
        assert_eq!(checkpoint.cash, game.c.cash);
        assert!(!checkpoint.examined);
        let before = game.c.clone();
        assert_eq!(work.purchase(&mut game, ToolId::Film), Err("LOW CASH"));
        assert_eq!(game.c, before);
        assert!(!work.bench.has(ToolId::Film));
        let (lot, cost) = game.c.offer_pack(Supply::Film, true);
        work.purchase(&mut game, ToolId::ShadyFilm).unwrap();
        assert_eq!(game.c.stock.slots[1], Some(lot));
        assert_eq!(game.c.cash, before.cash - cost);
        assert!(game.c.heat > before.heat);
        assert_eq!(game.checkpoint.unwrap().stock, game.c.stock);
    }

    #[test]
    fn shortcut_prices_and_risk_follow_the_catalog() {
        let c = Career::new(false);
        for pair in tools::CATALOG.chunks_exact(2) {
            let proper = pair[0].quote(&c);
            let shortcut = pair[1].quote(&c);
            assert_eq!((proper.tier, proper.risk()), (ToolTier::Proper, "RISK: LOW"));
            let expected = if shortcut.id == ToolId::ShadyFilm {
                (ToolTier::Shady, 3, "RISK: HIGH")
            } else {
                (ToolTier::Cheap, 2, "RISK: MED")
            };
            assert_eq!((shortcut.tier, shortcut.risk_weight, shortcut.risk()), expected);
            assert!(proper.cost > shortcut.cost && shortcut.handling.friction < proper.handling.friction);
            if let Some(lot) = shortcut.lot {
                assert_eq!(shortcut.cost, c.offer_pack(lot.kind, lot.shady).1);
            }
        }
    }

    #[test]
    fn packed_stock_tracks_lot_tier_without_recharging() {
        let mut game = Game::new(None);
        game.page = Page::Storage;
        let mut work = Workspace::default();
        for (kind, shady, id) in [
            (Supply::Film, false, ToolId::Film), (Supply::Film, true, ToolId::ShadyFilm),
            (Supply::Frost, false, ToolId::Cryo), (Supply::Frost, true, ToolId::Ice),
        ] {
            game.c.stock.slots[0] = Some(game.c.offer_pack(kind, shady).0);
            game.c.stock.packed = Some(0);
            let before = game.c.clone();
            work.enter(&game);
            work.enter(&game);
            assert_eq!(work.bench.poses().count(), 1);
            assert!(work.bench.has(id));
            assert_eq!(before, game.c);
        }
        game.c.day += 1;
        work.enter(&game);
        assert_eq!(work.bench.poses().count(), 0);
    }

    #[test]
    fn target_tracks_window_aspect() {
        for (x, y, width) in [(1280, 720, 480), (1920, 1200, 432), (3440, 1440, 645)] {
            assert_eq!(target_size(Vec2::new(x as f32, y as f32)), UVec2::new(width, 270));
        }
    }
}
