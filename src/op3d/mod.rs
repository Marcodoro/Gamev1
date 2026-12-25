mod style;
mod camera;
mod collection;
mod clinic_hub;
mod clinic_world;
mod clinic_waiting;
mod clinic_decay;
mod clinic_architecture;
mod clinic_fps;
mod carry;
mod onboarding;
mod movement;
mod doctor_body;
mod hospital_doors;
mod office_assets;
mod clinic_os;
mod desk_props;
mod street;
mod workstation;
mod terminal;
mod cases;
mod chart;
mod displays;
mod exam;
mod fx;
mod field;
mod extraction;
mod dev;
mod garment;
mod lighting;
mod layout;
mod mannequin;
mod loss;
mod procedure;
mod office;
mod patient;
mod patients;
mod physics;
mod rooms;
mod rhythm;
mod scene;
mod seam;
mod geometry;
mod tools;
mod ui;

use bevy::{
    camera::{RenderTarget, ShadowLodOrigin, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    image::ImageSampler,
    input::InputSystems,
    light::{DirectionalLightShadowMap, ShadowFilteringMethod, cluster::{ClusterConfig, GlobalClusterSettings}},
    prelude::*,
    ecs::schedule::ScheduleLabel,
    core_pipeline::schedule::{Core3d, RootNonCameraView},
    render::{ExtractSchedule, MainWorld, Render, RenderApp, RenderSystems, camera::{CameraRenderGraph, ExtractedCamera},
        render_resource::{PipelineCache, TextureFormat}},
    window::WindowResized,
};

use crate::{Clinic, career::Career, game::{Game, Page}, stock::Lot};
use camera::{Rig, Station};
use crate::options::SceneResolution;
use physics::Bench;
use rooms::{Panel, Room3d, Rooms};
use tools::{Tool, ToolId};

const TEAL: Color = Color::srgb_u8(0x2a, 0x69, 0x5b);
const AMBER: Color = Color::srgb_u8(0xc9, 0x8b, 0x32);
use style::CHARCOAL;

pub struct OpRoomPlugin;

// Both build profiles use the same gate. Disable before distribution.
pub const DEV_TEST_TOOLS_ENABLED: bool = true;

// Legacy desk testing keeps build funding. Survival careers and 3D clinic
// previews always use a finite wallet. F9 has its own explicit test balance.
const UNLIMITED_CASH: bool = true;

fn fund_build(mut clinic: ResMut<Clinic>) {
    if !UNLIMITED_CASH { return; }
    if clinic.game.c.needs_refill() { clinic.game.c.refill_cash(); }
    if clinic.game.checkpoint.as_ref().is_some_and(Career::needs_refill) {
        clinic.game.checkpoint.as_mut().unwrap().refill_cash();
    }
}

#[derive(Component)]
pub struct GameCamera;

#[derive(Component)]
struct OpCamera;

#[derive(Component)]
struct OpRoot;

#[derive(Resource, Default)]
pub struct Mode {
    active: bool,
    pub(crate) loaded: bool,
    menu: ui::MenuState,
    intro: onboarding::ColdOpen,
    generation: u64,
    hide_fps: bool,
    panel: Option<Panel>,
}

impl Mode {
    fn new_visit(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.intro.begin();
    }

    fn playing(&self) -> bool {
        self.active && self.menu == ui::MenuState::Hidden && !self.intro.active()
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
            .insert_asset("assets/models/OPSaalEXPUPDATED.glb".into(), std::path::Path::new("models/OPSaalEXPUPDATED.glb"),
                &include_bytes!("../../assets/models/OPSaalEXPUPDATED.glb")[..]);
        app.world().resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>()
            .insert_asset("assets/models/BüroEXP.glb".into(), std::path::Path::new("models/BüroEXP.glb"),
                &include_bytes!("../../assets/models/BüroEXP.glb")[..]);
        app.sub_app_mut(RenderApp).init_schedule(ReuseFrame)
            .add_systems(Render, reuse_shadow_views.in_set(RenderSystems::PrepareViews))
            .add_systems(ExtractSchedule,
            |mut main: ResMut<MainWorld>, pipelines: Res<PipelineCache>| {
                let pending = pipelines.waiting_pipelines().count();
                let mut warm = main.resource_mut::<Warmup>();
                warm.finished = pending < warm.pending;
                warm.pending = pending;
            });
        app.init_resource::<Warmup>()
            .init_resource::<clinic_fps::LocalView>()
            .init_resource::<street::StreetVisit>()
            .init_resource::<clinic_waiting::WaitingRoom>()
            .init_resource::<clinic_decay::ClinicConditionState>()
            .init_resource::<hospital_doors::HospitalDoors>()
            .add_message::<carry::CarryJuiceEvent>()
            .init_resource::<dev::Panel>()
            .init_resource::<dev::DevTuneSettings>()
            .init_resource::<Mode>()
            .init_resource::<fx::GoreLevel>()
            .init_resource::<fx::SurfaceStainCanvas>()
            .init_resource::<displays::Buffer>()
            .init_resource::<Rig>()
            .init_resource::<Workspace>()
            .init_resource::<scene::TablePlacement>()
            .insert_resource(DirectionalLightShadowMap { size: lighting::SHADOW_SIZE })
            .add_systems(Startup, setup)
            .add_systems(PreUpdate, (dev::input, onboarding::advance, clinic_fps::actions.run_if(dev::unblocked),
                terminal::input.run_if(dev::unblocked), switch.run_if(dev::unblocked).run_if(clinic_fps::stable), clinic_fps::cursor, fund_build).chain().after(InputSystems))
            .add_systems(Update, (resize, ui::resize))
            .add_systems(Update, carry::prepare.before(clinic_fps::walk))
            .add_systems(Update, ((clinic_fps::walk, street::tick, doctor_body::orient, carry::simulate, clinic_fps::chair, office_assets::blink, carry::present, doctor_body::animate, hospital_doors::animate, lighting::sync_lamp, camera::navigate).chain(),
                (cases::prepare.run_if(playing).run_if(dev::unblocked), station_patients).chain(),
                (interact.run_if(clinic_fps::stable), patient::animate, garment::animate, ui::clipboard.run_if(clinic_fps::stable), ui::accounts, ui::update, ui::panels).chain().run_if(playing).run_if(dev::unblocked).run_if(|rig:Res<Rig>|rig.room!=Room3d::ClinicHub),
                (sync_models, tools::hinge, tools::return_bays, collection::sync, loss::hand).chain().run_if(playing),
                (fx::sync, fx::seam_view, fx::upload).chain().run_if(|rig: Res<Rig>| rig.room==Room3d::Op),
                (clinic_world::refresh,clinic_world::sync_props,clinic_decay::sync,clinic_decay::flicker), (patient::blink.run_if(playing), clinic_waiting::tick, patient::animate_waiting.run_if(playing)).chain(), (clinic_fps::display,street::remark,terminal::display,clinic_os::display,onboarding::display).chain(), clinic_hub::day_overview::update, displays::refresh, ui::menu, ui::feedback, scene::highlight, scene::guard_view, clinic_fps::handoff, cache_view)
                .chain().run_if(|mode: Res<Mode>| mode.active()));
        app.add_systems(Update, lighting::mount_reading_lamp);
        app.add_systems(Update, ui::fps.run_if(playing));
        if DEV_TEST_TOOLS_ENABLED {
            app.add_systems(Update, dev::render.run_if(|mode: Res<Mode>| mode.active()));
        }
        #[cfg(debug_assertions)]
        app.add_systems(Update, scene::adjust_table.before(camera::navigate)
                .run_if(playing));
    }
}

fn playing(mode: Res<Mode>) -> bool { mode.playing() }

const LOW_RES_HEIGHT: u32 = 360;

fn target_size(resolution: SceneResolution, window: &Window) -> UVec2 {
    let physical = window.physical_size().max(UVec2::ONE);
    let height = match resolution {
        SceneResolution::Native => return physical,
        SceneResolution::P360 => LOW_RES_HEIGHT,
        SceneResolution::P270 => 270,
    };
    let width = (physical.x as f32 * height as f32 / physical.y as f32).round();
    UVec2::new(width.max(1.) as u32, height)
}

// The native UI and nearest-sampled canvas share the entire logical window.
fn viewport(window: Vec2) -> Rect {
    Rect::from_corners(Vec2::ZERO, window.max(Vec2::ONE))
}

fn canvas(size: UVec2) -> Image {
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None);
    image.sampler = ImageSampler::nearest();
    image
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, window: Single<&Window>, mut images: ResMut<Assets<Image>>,
    mut clusters: ResMut<GlobalClusterSettings>,
    mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    // A small CPU grid bins the fixed pools instead of shading every room per pixel.
    clusters.gpu_clustering = None;
    let rooms = Rooms::spawn(&mut commands);
    lighting::spawn(&mut commands, &rooms);
    let mut cache=style::MeshCache::new(&assets);
    let patient = patient::Kit::new(&mut cache,&mut meshes, &mut materials);
    let fx=fx::Kit::new(&mut cache,&mut meshes,&mut materials,&mut images,&patient);
    tools::furnish(&mut commands, &rooms, &mut cache, &fx, &mut meshes, &mut materials);
    collection::spawn(&mut commands,rooms.get(Room3d::Op).root,&fx);
    tools::scalpel(&mut commands,rooms.get(Room3d::Op).root,&fx);
    let work_cube=fx.rounded.clone();
    let hub=clinic_hub::ClinicState::default();
    clinic_world::spawn(&mut commands,rooms.get(Room3d::ClinicHub).root,&mut meshes,&mut materials);
    clinic_decay::spawn(&mut commands,rooms.get(Room3d::ClinicHub).root,&mut meshes,&mut materials);
    carry::spawn(&mut commands,rooms.get(Room3d::ClinicHub).root,&mut meshes,&mut materials);
    street::spawn(&mut commands,rooms.get(Room3d::ClinicHub).root,&mut meshes,&mut materials);
    office_assets::build(&mut commands,rooms.get(Room3d::ClinicHub).root,&assets,&mut meshes,&mut materials);
    let walker=clinic_fps::spawn(&mut commands);
    doctor_body::spawn(&mut commands,walker,&mut meshes,&mut materials);
    commands.insert_resource(hub);
    commands.insert_resource(fx);
    commands.insert_resource(patient);
    loss::spawn(&mut commands,rooms.get(Room3d::Op).root,work_cube,&mut materials);
    office::spawn(&mut commands, rooms.get(Room3d::Office), &mut meshes, &mut materials, &mut images);
    let vitals = exam::spawn(&mut commands, rooms.get(Room3d::Exam),
        &mut meshes, &mut materials, &mut images);
    commands.insert_resource(rooms);
    let target = images.add(canvas(target_size(SceneResolution::default(), &window)));
    commands.spawn((
        OpCamera,
        Camera3d::default(),
        ClusterConfig::XYZ { dimensions: UVec3::new(8,5,6), z_config: default(), dynamic_resizing:false },
        bevy::render::view::NoIndirectDrawing,
        ShadowLodOrigin,
        Camera { order: -1, is_active: false, clear_color:ClearColorConfig::Custom(lighting::SKY), ..default() },
        RenderTarget::Image(target.clone().into()),
        Msaa::Off,
        bevy::core_pipeline::prepass::DepthPrepass,
        RenderLayers::layer(0),
        Tonemapping::None,
        DebandDither::Disabled,
        ShadowFilteringMethod::Hardware2x2,
        lighting::ambient(),
        camera::overview(viewport(window.size()).size()),
    ));

    // Only the UI image and its three labels belong to this window camera.
    let display = commands.spawn((
        OpCamera,
        Camera2d,
        Camera { is_active: false, ..default() },
        RenderLayers::layer(1),
        Msaa::Off,
    )).id();
    ui::spawn(&mut commands, display, target, vitals, &mut images);
}

fn resize(
    clinic: Res<Clinic>, window: Single<&Window>, mut previous: Local<UVec2>,
    target: Single<&RenderTarget, (With<OpCamera>, With<Camera3d>)>,
    mut images: ResMut<Assets<Image>>,
) {
    let size = target_size(clinic.game.prefs.resolution, &window);
    if *previous == size { return; }
    *previous = size;
    let RenderTarget::Image(target) = *target else { return };
    if images.get(&target.handle).is_some_and(|image| image.size() != size) {
        *images.get_mut(&target.handle).unwrap() = canvas(size);
    }
}

// Keep the offscreen view registered while in 3D. Sleeping it between
// redraws drops ViewVisibility from the lights and invalidates their clusters.
// An empty *draw schedule* retains the last image, the camera and its light
// visibility. Camera::is_active is reserved for the classic/3D mode switch.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct ReuseFrame;

// In Bevy 0.20 spots are auxiliary root views with their own Core3d schedule.
// Skip those draws only when every 3D camera reuses the already shaded image.
// prepare_lights supplies a fresh Core3d root at CreateViews on every real draw.
fn reuse_shadow_views(cameras: Query<&ExtractedCamera>,
    mut shadows: Query<&mut RootNonCameraView, With<bevy::pbr::ShadowView>>) {
    let reuse = ReuseFrame.intern();
    if cameras.iter().any(|c| c.schedule == reuse) && !cameras.iter().any(|c| c.schedule == Core3d.intern()) {
        for mut root in &mut shadows {
            if root.0 == Core3d.intern() { root.0 = reuse; }
        }
    }
}

#[derive(Resource, Default)]
struct Warmup {
    pending: usize,
    finished: bool,
    ready: bool,
    settled: u8,
}

#[expect(clippy::too_many_arguments, clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
fn cache_view(
    mut lens: Single<(&mut CameraRenderGraph, Ref<Transform>, Ref<Projection>),
        (With<OpCamera>, With<Camera3d>)>,
    mode: Res<Mode>, rig: Res<Rig>, mut warm: ResMut<Warmup>, time: Res<Time<Real>>,
    mut previous: Local<Option<Room3d>>, mut settle: Local<u8>,
    table: Query<(), With<scene::Table>>,
    screens: Query<(), (Changed<displays::Screen>, With<Mesh3d>)>,
    dirty: Query<(), (
        Or<(With<scene::Highlight>, With<tools::Model>, With<tools::DrawerModel>, With<scene::Table>,
            With<scene::PropModel>, With<exam::Leg>, With<patient::PatientRoot>, With<patient::Motion>, With<fx::Layer>, With<loss::Glove>, With<fx::Seated>, With<tools::ReturnBay>, With<hospital_doors::Panel>, With<clinic_world::ClinicPropAnchor>,Or<(With<doctor_body::DoctorPart>,With<doctor_body::DoctorBodyRig>,With<lighting::LampBounce>,With<clinic_decay::Detail>, With<carry::CarryableProp>, With<carry::SlotCue>, With<carry::Flap>, With<carry::MedicamentProp>, With<carry::CradlePad>, With<workstation::ChairPart>, With<office_assets::StandbyCursor>,With<street::Part>)>)>,
        Or<(Changed<Transform>, Changed<Visibility>, Changed<MeshMaterial3d<StandardMaterial>>, Changed<fx::Layer>)>,
    )>,
    mut resized: MessageReader<WindowResized>,
) {
    if !warm.ready {
        warm.settled = if warm.pending != 0 || table.is_empty() { 0 } else { warm.settled+1 };
        warm.ready = warm.settled >= 4 || time.elapsed_secs() >= 20.;
    }
    let resized = resized.read().last().is_some();
    // Pending shaders do not change the image. Redraw as their pipelines become available.
    if warm.finished || !warm.ready || resized || mode.is_changed() || *previous != Some(rig.room) {
        *settle = 4;
        *previous = Some(rig.room);
    }
    let draw = *settle > 0 || lens.1.is_changed() || lens.2.is_changed()
        || !screens.is_empty() || !dirty.is_empty();
    let graph = if draw { CameraRenderGraph::new(Core3d) } else { CameraRenderGraph::new(ReuseFrame) };
    if lens.0.0 != graph.0 { *lens.0 = graph; }
    *settle = settle.saturating_sub(1);
}

// PreUpdate decides who owns the entire frame, including the edge that exits the room.
#[expect(clippy::too_many_arguments, clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
fn switch(
    mut commands: Commands,
    assets: Res<AssetServer>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut mode: ResMut<Mode>, warm: Res<Warmup>,
    mut gore: ResMut<fx::GoreLevel>,
    mut work: ResMut<Workspace>,
    mut clinic: ResMut<Clinic>,
    mut rooms: ResMut<Rooms>,
    mut hub: ResMut<clinic_hub::ClinicState>,
    mut rig: ResMut<Rig>,
    mut cameras: Query<(&mut Camera, Has<OpCamera>), Or<(With<GameCamera>, With<OpCamera>)>>,
    mut roots: Query<&mut Visibility, With<OpRoot>>,
) {
    use ui::{MenuAction, MenuState};
    if clinic.smoke { return; }
    if mode.active() && window.focused && keys.just_pressed(KeyCode::F9)
        && (!DEV_TEST_TOOLS_ENABLED || keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight)) {
        // Also invalidate a sleeping title screen when replacing the target.
        mode.set_changed();
        let pref = &mut clinic.game.prefs.resolution;
        *pref =
            if *pref == SceneResolution::Native { SceneResolution::P360 } else { SceneResolution::Native };
    }
    let toggle = cfg!(debug_assertions) && keys.just_pressed(KeyCode::F7);
    let click = mouse.just_pressed(MouseButton::Left);
    let escape = keys.just_pressed(KeyCode::Escape);
    let back = mode.playing() && rig.room != Room3d::ClinicHub && ((escape && !rig.zoomed() && rig.locked())
        || (click && ui::button_at(&window, &rig, &work.case) == Some(ui::Button::Back)));
    if !mode.loaded {
        if let Some(loader) = &clinic.loading {
            if !loader.is_finished() { return; }
            clinic.game = clinic.loading.take().unwrap().join().expect("load clinic");
        }
        rooms.mount_op(&mut commands, &assets);
        mode.loaded = true;
        mode.active = true;
        mode.menu = ui::title(&clinic.game);
        work.enter(&clinic.game);
    } else if !window.focused || mode.intro.active() {
        return;
    } else if mode.playing() && work.test_cash.is_none()
        && (hub.day_complete() || work.career(&clinic.game).survival.shutdown.is_some()) {
        if rig.room != Room3d::ClinicHub {
            // Posting the last receipt makes its report visible. Leave it on
            // screen until the player acknowledges it, even in close-up.
            if work.career(&clinic.game).survival.shutdown.is_none()
                && work.case.record.receipt.is_some() && work.case.active(rig.room) && !back && !escape {
                return;
            }
            work.leave_room(rig.room);
            hub.arrive(&mut work,&mut clinic.game);
            rig.enter(Room3d::ClinicHub);
            rooms.show(&mut commands,Some(rig.room));
        } else if hub.start_requested {
            let restart = hub.shut_down();
            hub.start_day(&mut work,&mut clinic.game);
            if restart { mode.new_visit(); }
        } else if let Some(id) = hub.purchase_requested.take() {
            hub.buy(id,&mut work,&mut clinic.game);
        }
        return;
    } else if mode.in_panel() {
        if !toggle && clinic.game.c.survival.shutdown.is_none()
            && matches!(clinic.game.page, Page::Computer | Page::Storage | Page::Market) {
            return;
        }
        mode.panel.take().unwrap().close(&mut clinic.game, &mut work);
        mode.active = !toggle;
        rig.enter(Room3d::Office);
    } else if toggle && mode.active {
        mode.active = false;
        mode.menu = MenuState::Hidden;
        work.leave_room(rig.room);
    } else if toggle {
        mode.active = true;
        *rig = Rig::default();
        work.enter(&clinic.game);
    } else if back || (mode.playing() && rig.room==Room3d::ClinicHub && hub.pending==Some(clinic_hub::Target::Menu)) {
        work.leave_room(rig.room);
        if rig.room==Room3d::ClinicHub {
            hub.pending=None;
            rig.enter(Room3d::Op);
            mode.menu=ui::title(&clinic.game);
        } else {
            hub.arrive(&mut work,&mut clinic.game);
            rig.enter(Room3d::ClinicHub);
        }
    } else if mode.menu != MenuState::Hidden {
        if !warm.ready { return; }
        let action = if escape && matches!(mode.menu, MenuState::Settings | MenuState::ConfirmRestart) {
            Some(MenuAction::Back)
        } else if click {
            ui::menu_hit(&window, mode.menu)
        } else { None };
        match action {
            Some(MenuAction::Enter(room)) => {
                if work.preview.is_some() && clinic.game.checkpoint.is_none() {
                    work.new_clinic(&mut clinic.game);
                    mode.new_visit();
                    *hub = default();
                }
                hub.arrive(&mut work,&mut clinic.game);
                rig.enter(room);
                mode.menu = MenuState::Hidden;
            }
            Some(MenuAction::NewGame) => mode.menu = MenuState::ConfirmRestart,
            Some(MenuAction::Restart) => {
                // Only a confirmed clinic replacement can leave preview.
                if clinic.game.checkpoint.as_ref().is_some_and(|c| c.survival.active) {
                    work.preview = None;
                } else {
                    mode.menu = ui::title(&clinic.game);
                    return;
                }
                work.new_clinic(&mut clinic.game);
                *hub = default();
                hub.arrive(&mut work, &mut clinic.game);
                rig.enter(Room3d::ClinicHub);
                mode.menu = MenuState::Hidden;
                mode.new_visit();
            }
            Some(MenuAction::Continue) => {
                let game = &mut clinic.game;
                if let Some(saved) = &game.checkpoint {
                    game.c = saved.clone();
                    game.c.resume_clinic();
                    game.checkpoint = Some(game.c.clone());
                    game.page = if game.c.day_complete() { Page::Report } else { Page::Desk };
                    *hub = default();
                    *work = default();
                }
                work.enter(game);
                hub.arrive(&mut work,game);
                rig.enter(Room3d::ClinicHub);
                mode.menu = MenuState::Hidden;
            }
            Some(MenuAction::Settings) => mode.menu = MenuState::Settings,
            Some(MenuAction::Back) => mode.menu = ui::title(&clinic.game),
            Some(MenuAction::Gore) => gore.toggle(),
            Some(MenuAction::Fps) => mode.hide_fps = !mode.hide_fps,
            Some(MenuAction::Audio) => clinic.muted = !clinic.muted,
            Some(setting @ (MenuAction::Window | MenuAction::Resolution)) => {
                let game = &mut clinic.game;
                if setting == MenuAction::Resolution {
                    game.prefs.resolution = game.prefs.resolution.next();
                    mode.set_changed();
                } else {
                    game.prefs.fullscreen = !game.prefs.fullscreen;
                }
                game.options_error = !game.prefs.save(game.path.as_deref());
            }
            None => return,
        }
    } else if mode.active && rig.room==Room3d::ClinicHub {
        let Some(target)=hub.pending.take() else { return };
        let Some(room)=hub.visit(target,&mut work) else {return};
        if matches!(target,clinic_hub::Target::Seat(_)) {
            hub.report("ADMITTED   /   DIAGNOSE ROOM");
            return;
        }
        rig.enter(room);
    } else if mode.active && let Some(action) = rig.pending.take() {
        if matches!(action, Station::Pc | Station::Storage) {
            work.leave_room(rig.room);
            mode.panel = Some(Panel::open(&mut clinic.game, &work, action));
            mode.active = false;
        } else {
            let action=hub.resolve_door(rig.room,action,&mut work);
            if work.test_cash.is_some() {
                work.through_door(&mut rig, action);
            } else if rig.room==Room3d::Exam && action==Station::OpDoor {
                if !work.refer_to_op(){return;}
                work.leave_room(Room3d::Exam);
                hub.report("CHART SIGNED   /   WALK TO OP");
                rig.enter(Room3d::ClinicHub);
            } else {
                work.leave_room(rig.room);
                hub.arrive(&mut work,&mut clinic.game);
                rig.enter(Room3d::ClinicHub);
            }
            rooms.show(&mut commands, Some(rig.room));
            return;
        }
    } else {
        return;
    }
    rooms.show(&mut commands, mode.active.then_some(rig.room));
    for (mut camera, op) in &mut cameras {
        let enabled = op == mode.active();
        if camera.is_active != enabled { camera.is_active = enabled; }
    }
    for mut visibility in &mut roots {
        visibility.set_if_neq(if mode.active() { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[derive(Resource)]
struct Workspace {
    bench: Bench,
    exam_bench: Bench,
    case: cases::Case,
    session: Option<(bool, bool, u32, i32)>,
    preview: Option<Career>,
    test_cash: Option<i32>,
    issued: Vec<Lot>,
    loaned: Vec<ToolId>,
    drawer: tools::Drawer,
    hover_tool: Option<(ToolId,i32)>,
    hint: &'static str,
    notice: (&'static str, f32),
    cash_flash: (Color, f32),
}

impl Default for Workspace {
    fn default() -> Self {
        Self {
            bench: Bench::new(scene::TablePlacement::default().surface()),
            exam_bench: exam::bench(),
            case: cases::Case::first(0),
            session: None, preview: None, test_cash: None, issued: Vec::new(), loaned: Vec::new(),
            drawer: tools::Drawer::default(), hover_tool: None,
            hint: "", notice: ("", 0.), cash_flash: (CHARCOAL, 0.),
        }
    }
}

impl Workspace {
    fn bench(&self, room: Room3d) -> &Bench {
        if room == Room3d::Exam { &self.exam_bench } else { &self.bench }
    }

    fn bench_mut(&mut self, room: Room3d) -> &mut Bench {
        if room == Room3d::Exam { &mut self.exam_bench } else { &mut self.bench }
    }

    fn leave_room(&mut self, room: Room3d) {
        self.case.plan.stitches_mut().cancel();
        self.case.plan.incision.cancel();
        self.case.plan.drop_forceps();
        let bench = self.bench_mut(room);
        bench.release();
        bench.drop_floor();
        self.drawer = tools::Drawer::default();
        self.notice.1 = 0.;
    }

    fn refer_to_op(&mut self)->bool{
        if let Err(message)=self.case.route(Room3d::Op) {
            self.notice=(message,3.);return false;
        }
        if !self.case.exam.submitted {
            self.return_kit();
            self.case.submit();
            self.bench.clear_patient();
            self.exam_bench.clear_patient();
            self.issue_kit();
        }
        true
    }

    // Only the explicit developer bypass may change rooms without walking.
    fn through_door(&mut self, rig: &mut Rig, door: Station) {
        let room = match door {
            Station::Office => Room3d::Office,
            Station::ExamDoor => Room3d::Exam,
            Station::OpDoor => Room3d::Op,
            _ => return,
        };
        if room==Room3d::Op && rig.room==Room3d::Exam {
            if !self.refer_to_op(){return;}
        } else if room==Room3d::Op {
            self.practice();
        }
        self.leave_room(rig.room);
        rig.enter(room);
    }

    fn new_clinic(&mut self, game: &mut Game) {
        // An incompatible, unrelated desk save stays untouched in preview mode.
        let preview = self.preview.is_some() && game.checkpoint.is_some();
        *self = Self::default();
        if !preview {
            let path = game.path.take();
            let prefs = game.prefs;
            *game = Game::new(None);
            game.path = path;
            game.prefs = prefs;
            game.c = Career::new(false);
            game.c.seed = crate::shift::new_seed();
            game.c.begin_survival();
            game.c.rack = true;
            game.c.stock.slots.fill(None);
            game.page = Page::Desk;
            game.save();
        }
        self.enter(game);
    }

    fn enter(&mut self, game: &Game) {
        // A title-screen visit must never replace a saved hospital.
        let closed = game.page == Page::Report;
        let preview = game.training() || game.parked.is_some() || game.c.paid != 0
            || (game.c.day_complete() && !closed)
            || !matches!(game.page, Page::Desk | Page::Computer | Page::Office | Page::Lobby
                | Page::Storage | Page::Projects | Page::Ledger | Page::Report);
        let key = (preview, game.training(), game.c.seed, game.c.day);
        if self.session != Some(key) {
            *self = Self::default();
            self.session = Some(key);
            let seed = if preview {
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default().as_nanos() as u64
            } else {
                cases::admission(&game.c)
            };
            self.case = cases::Case::first(seed);
            self.preview = preview.then(|| {
                let mut c = Career::new(false);
                c.begin_survival();
                c.rack = true;
                c.stock.slots.fill(None);
                c
            });
        }
        self.drawer = tools::Drawer::default();
        self.notice.1 = 0.;
        let c = self.preview.as_ref().unwrap_or(&game.c);
        self.issued.retain(|lot| lot.until >= c.day && c.stock.slots.contains(&Some(*lot)));
        for id in [ToolId::Swab, ToolId::Wipe, ToolId::Dressing, ToolId::Pad] {
            if !self.loaned.contains(&id) && !self.issued.iter().any(|&lot| ToolId::from_lot(lot) == id)
                && c.packed().map(ToolId::from_lot) != Some(id)
            {
                self.bench.remove(id);
            }
        }
        if let Some(id) = c.packed().map(ToolId::from_lot)
            && !self.bench.has(id)
        {
            let dock = id.dock();
            if !self.bench.free(dock) { self.bench.restock(); }
            self.bench.spawn(id.quote(c),dock);
        }
    }

    fn career<'a>(&'a self, game: &'a Game) -> &'a Career {
        self.preview.as_ref().unwrap_or(&game.c)
    }

    fn practice(&mut self) {
        if self.case.exam.submitted { return; }
        self.case.practice();
        // Keep practice repeatable even when the clinic cannot afford new stock.
        for id in tools::CATALOG {
            if !self.bench.has(id) && !self.loaned.contains(&id) { self.loaned.push(id); }
        }
    }

    fn return_kit(&mut self) {
        self.bench.release();
        self.exam_bench.release();
        for id in std::mem::take(&mut self.loaned) { self.bench_mut(id.room()).remove(id); }
    }

    fn issue_kit(&mut self) {
        // Reserve the signed tools at their physical sources until actually lifted.
        for id in self.case.kit() {
            if !self.bench(id.room()).has(id) && !self.loaned.contains(&id) { self.loaned.push(id); }
        }
    }

    fn take_tool(&mut self, game: &mut Game, id: ToolId) -> Result<(), &'static str> {
        let room = id.room();
        let fresh = !self.bench(room).has(id);
        if fresh {
            let before = self.career(game);
            let funds = (before.cash,before.heat);
            self.purchase(game,id)?;
            let after = self.career(game);
            let delta = (funds.0-after.cash,after.heat-funds.1);
            self.case.record.purchases += delta.0;
            self.case.record.purchase_risk += delta.1;
            self.cash_flash = (TEAL,0.3);
        }
        let stowed = self.bench(room).stowed(id);
        self.bench_mut(room).grab(id);
        if id.scalpel().is_none() && id.tier() != tools::ToolTier::Proper {
            if (fresh || stowed) && let Some(local) = self.drawer.source(id) {
                self.bench_mut(room).lift_from_drawer(local);
            }
            self.drawer.close();
        }
        Ok(())
    }

    // A strip shortcut carries the same physical item as T. Contact still
    // requires a stroke or two matching eyelets on the rendered site.
    fn bring_tool(&mut self, game: &mut Game, id: ToolId, field: bool) -> Result<(), &'static str> {
        let room = id.room();
        self.bench_mut(room).release();
        self.take_tool(game, id)?;
        let bench = self.bench_mut(room);
        if !bench.poses().any(|(t, _, _, side)| t.id == id && side) { bench.transfer(); }
        bench.carry(1.);
        if field && let Some((_, pos, _)) = bench.in_hand() {
            bench.release_clear_of(pos);
            self.case.plan.equip(id);
        }
        Ok(())
    }

    fn can_stash(&self, id: ToolId) -> bool {
        let p = &self.case.plan;
        !p.done()
            && p.current().kind == procedure::Action::Count
            && p.summary.used.contains(&id)
            && !p.summary.shortcuts.dirty(id)
            && self.bench.eligible_return(id)
    }

    fn return_tool(&mut self, id: ToolId, dirty: bool) {
        if dirty && !self.can_stash(id) {
            return;
        }
        if dirty {
            self.drawer.open = true;
            self.bench.toss(id);
            self.case.plan.summary.shortcuts.stash(id);
            self.notice = ("UNWASHED / DRAWER", 1.2);
        } else {
            self.bench.release();
            self.bench.put_back(id);
            self.notice = ("RETURNED FOR CLEANING", 1.2);
        }
        self.case.plan.missing = self.bench.outstanding().count();
    }

    fn settle(&mut self, game: &mut Game) {
        if !self.case.exam.submitted || self.case.record.receipt.is_some() { return; }
        let fees = self.case.fees(game,self.career(game));
        let c = self.preview.as_mut().unwrap_or(&mut game.c);
        if !clinic_hub::resolve_procedure_outcome(&mut self.case,c,fees) { return; }
        if self.preview.is_none() {
            if game.c.day_complete() { game.page = Page::Report; }
            game.save();
        }
    }

    fn advance_day(&mut self, game: &mut Game) {
        let c = self.preview.as_mut().unwrap_or(&mut game.c);
        if !c.day_complete() || c.survival.shutdown.is_some() { return; }
        c.next_day();
        c.assigned = true;
        let day = c.day;
        if self.preview.is_none() {
            game.page = Page::Desk;
            game.save();
            self.enter(game);
        } else if let Some(key) = &mut self.session {
            key.3 = day;
        }
    }

    fn purchase(&mut self, game: &mut Game, id: ToolId) -> Result<(), &'static str> {
        let room = id.room();
        let bench = self.bench(room);
        if bench.has(id) { return Err("ALREADY ISSUED"); }
        let slot = id.dock();
        let i = if room==Room3d::Exam { slot } else {
            std::iter::once(slot).chain(0..8).find(|&i| bench.free(i)).unwrap_or(slot)
        };
        let tool = id.quote(self.career(game));
        if self.loaned.contains(&id) {
            self.bench_mut(room).spawn(tool,i);
            return Ok(());
        }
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
        self.bench_mut(room).spawn(tool, i);
        Ok(())
    }
}

fn plane(ray: Ray3d, y: f32) -> Option<Vec3> {
    let t = (y - ray.origin.y) / ray.direction.y;
    (t.is_finite() && t >= 0.).then(|| ray.get_point(t))
}

// The only candidates are the fixed kit bays and two blade docks, regardless
// of patient geometry, visual effects or the number of entities in the room.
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

#[expect(clippy::too_many_arguments, clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
fn interact(
    mut work: ResMut<Workspace>,
    mut hub: ResMut<clinic_hub::ClinicState>,
    mut rig: ResMut<Rig>,
    mut clinic: ResMut<Clinic>,
    table: Res<scene::TablePlacement>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    sockets: Query<(&patient::PatientRoot, &patient::PatientSockets)>,
    mut legs: Query<&mut Transform, With<exam::Leg>>,
    seam_root:Query<&GlobalTransform,With<fx::SeamRoot>>,
    lens: Single<(&Camera, &GlobalTransform), (With<Camera3d>, With<OpCamera>)>,
) {
    let game = &mut clinic.game;
    let dt = time.delta_secs();
    let patient = rig.station == Station::Patient;
    let room = rig.room;
    let exam = room == Room3d::Exam;
    let tray = if exam { Station::Tray } else { Station::PrepTable };
    let prep = rig.station == tray;
    let click = mouse.just_pressed(MouseButton::Left);
    let mut aim = None;
    let mut turn = 0.;
    work.hint = "";
    work.hover_tool = None;
    if room == Room3d::Office { return; }
    let Some((_, sockets)) = sockets.iter().find(|(root, _)| root.0 == room) else { return };
    work.notice.1 = (work.notice.1 - dt).max(0.);
    work.cash_flash.1 = if prep { (work.cash_flash.1 - dt).max(0.) } else { 0. };
    if prep && rig.locked() && room==Room3d::Op && work.bench.held().is_some_and(|id| work.can_stash(id)) {
        work.drawer.open=true;
    } else if !prep || !rig.locked() {
        work.drawer.close();
        if !rig.locked() && work.notice.0!=work.case.def.label { work.notice.1 = 0.; }
    }
    work.drawer.tick(dt);
    let active = work.case.active(room);
    let case=&mut work.case;
    let p=&case.plan;
    let noisy=p.noisy() || exam && case.exam.vitals.last.is_some_and(|r| r.flag=="DRIFT");
    if case.rhythm.advance(dt,p.pulse,noisy) && active && !case.done() && p.elapsed>0. {
        let danger=p.loss.value>=60. || p.stability<45.;
        game.effects.push(if danger { (1019,if p.loss.value>=85. {0.65} else {0.37}) }
            else { (1018,0.15+p.stress*0.002) });
    }
    if active && work.case.done() {
        work.bench_mut(room).release();
        hub.settle(&mut work,game);
        return;
    }
    let closing=active && !exam && patient && work.case.plan.stitching();
    let cutting=active && !exam && patient && work.case.plan.cutting() && !work.case.plan.interrupted();
    if !closing || !window.focused || !rig.locked() {work.case.plan.stitches_mut().cancel();}
    if !cutting || !window.focused || !rig.locked() {work.case.plan.incision.cancel();}
    if cutting && keys.just_pressed(KeyCode::KeyX) {
        work.case.film_hidden = !work.case.film_hidden;
    }
    let overlay = exam && patient && rig.expanded;
    if exam && patient && !overlay && rig.locked() && click && window.focused {
        match ui::button_at(&window,&rig,&work.case) {
            Some(ui::Button::Shirt) => { work.case.garment.toggle(); return; }
            Some(ui::Button::Spot) => {
                work.case.spot();
                work.notice=("SITE CONFIRMED / OPEN CLIPBOARD",2.);
                return;
            }
            _ => {}
        }
    }
    let over_strip = patient && active && rig.locked() && !overlay;
    let pointer = over_strip.then(|| ui::panel_point(&window,&rig,ui::Overlay::Strip)).flatten();
    if exam && (rig.station==Station::Monitor || overlay) && rig.locked() && click && window.focused
        && let Some(point) = ui::panel_point(&window,&rig,ui::Overlay::Chart) {
        if ui::SCAN.contains(point) {
            let zone = work.case.exam.zone;
            work.case.exam.vitals.xray(zone);
            if work.case.note_scan(zone,cases::XRAY) { work.notice=(cases::EXTRA_SCAN,2.4); }
            game.effects.push((1016,0.25));
        } else if (84..138).contains(&point.y) && !work.case.exam.submitted {
            work.case.exam.zone = exam::ZONES[((point.y-84)/18) as usize];
        }
        return;
    }
    if window.focused && click && let Some(point) = pointer {
        use procedure::Action;
        let step = work.case.plan.current();
        if cutting && ui::PRIMARY.contains(point) && work.case.plan.incision.progress == 0. {
            work.case.plan.clear_mark();
        } else if cutting && work.case.plan.incision.drawing() && ui::AUX.contains(point) {
            work.case.film_hidden = !work.case.film_hidden;
        } else if cutting && !work.case.plan.incision.drawing() && (ui::SITE.contains(point) || ui::AUX.contains(point)) {
            let id = if ui::SITE.contains(point) { tools::CHEAP.tool } else { tools::PRECISION.tool };
            if let Err(message) = work.bring_tool(game, id, true) {
                work.notice = (message, 1.4);
            }
        } else if ui::SITE.contains(point) && step.kind==Action::Verify {
            work.case.scan = exam::ZONES[(work.case.scan as usize+1)%exam::ZONES.len()];
            work.case.scan_result=false;
            work.case.plan.warning="";
        } else if ui::AUX.contains(point) {
            if step.kind==Action::Count && room==Room3d::Op {
                let out = work.bench.outstanding().next();
                if let Some(id) = out && work.can_stash(id) {
                    work.return_tool(id,true);
                    game.effects.push((1013,0.28));
                }
            } else if step.allow_skip {
                let wrong_site = step.kind==Action::Verify && work.case.scan!=work.case.zone();
                if work.case.plan.skip() && wrong_site { work.case.plan.mistake("WRONG SITE / CHECK CHART",16.); }
                work.case.scan_result=false;
            } else if work.case.plan.towel_prompt() {
                work.case.plan.loss.towel();
            }
        } else if ui::PRIMARY.contains(point) {
            match step.kind {
                Action::Verify => {
                    let accessible = work.case.kit().all(|id| work.bench(room).has(id) || work.loaned.contains(&id));
                    work.case.xray(accessible);
                    game.effects.push((1016,0.25));
                }
                Action::Count => {
                    let out = work.bench(room).outstanding().next();
                    if let Some(id) = out {
                        if room==Room3d::Op {
                            work.return_tool(id,false);
                        } else {
                            work.bench_mut(room).release();
                            work.bench_mut(room).put_back(id);
                        }
                        game.effects.push((1013,0.24));
                    }
                    work.case.plan.missing = work.bench(room).outstanding().count();
                    if out.is_none() {
                        work.case.plan.count();
                        if work.case.done() { hub.settle(&mut work, game); }
                    }
                }
                Action::Access if work.case.plan.interrupted() && work.case.plan.stitches().armed => {
                    work.notice = ("JOIN THE TWO MARKED EDGES", 1.2);
                }
                Action::Seal if closing && work.case.plan.closure.armed => {
                    // A complete set already has its own short presentation hold.
                    if !work.case.plan.closure.complete() {
                        match work.case.plan.finish_seal() {
                            Ok(()) => rig.go(Station::Overview, &table),
                            Err(reason) => work.notice = (reason, 1.4),
                        }
                    }
                }
                _ => if let Some(id) = work.case.quick_tool() {
                    match work.bring_tool(game, id, closing) {
                        Ok(()) => game.effects.push((1013,0.28)),
                        Err(message) => work.notice = (message,1.4),
                    }
                }
            }
        }
        return;
    }
    let pinch = room == Room3d::Op && window.focused && mouse.pressed(MouseButton::Right)
        && work.bench.held().is_some_and(|id|id.def().allows(procedure::Action::Extract));
    let carrying = mouse.pressed(MouseButton::Left) || pinch;
    if !window.focused || !(prep || patient) || overlay {
        work.bench_mut(room).release();
    } else if closing || cutting {
        // Use the rendered plane (including breathing) and the displayed camera.
        // Never feed these clicks through to the bench or prop.
        work.bench.carry(1.);
        if let Some((tool,pos,_))=work.bench.in_hand() {
            work.bench.release_clear_of(pos);
            work.case.plan.equip(tool.id);
        }
        if rig.locked() {
            let point=camera::cursor_ray(room,&window,lens.0,lens.1)
                .filter(|_| pointer.is_none() && !(work.case.show_film()
                    && ui::panel_point(&window,&rig,ui::Overlay::Film).is_some()))
                .and_then(|ray|work.case.plan.closure.project(ray,seam_root.single().ok()?));
            if cutting {
                let funds = work.test_cash.unwrap_or(work.career(game).cash);
                work.case.plan.use_field(point, click, mouse.pressed(MouseButton::Left), dt, funds);
                if work.case.plan.accessed {
                    rig.after_access();
                }
            } else {
                let emergency = work.case.plan.interrupted();
                work.case.plan.stitch(point,click,mouse.just_released(MouseButton::Left),dt);
                if emergency && work.case.plan.accessed { rig.after_access(); }
                if work.notice.0==procedure::NEED_PAIRS && work.case.plan.closure.can_finish() {
                    work.notice.1=0.;
                }
            }
        }
    } else if !rig.locked() {
        work.bench_mut(room).carry(rig.progress());
    } else {
        work.bench_mut(room).carry(1.);
        let ray = camera::cursor_ray(room,&window, lens.0, lens.1);
        if let Some((tool, position, _)) = work.bench(room).in_hand() {
            let stash = prep && !exam && work.can_stash(tool.id);
            let over_drawer = stash && ray.and_then(|r| plane(r,physics::PREP.top.y + physics::LIFT))
                .is_some_and(|p| work.drawer.catches(p));
            if stash {
                work.hint = if over_drawer { "RELEASE / DIRTY DRAWER  RISK" } else { "CLEAN RETURN   /   LEFT DRAWER TO SKIP" };
            }
            if !carrying {
                if over_drawer {
                    work.return_tool(tool.id,true);
                } else if patient && !exam {
                    let site=sockets.get(work.case.zone()).world_pos;
                    work.bench.release_clear_of(site);
                } else { work.bench_mut(room).release(); }
            } else if keys.just_pressed(KeyCode::KeyT) {
                work.bench_mut(room).transfer();
                rig.go(if prep { Station::Patient } else { tray }, &table);
            } else {
                if patient && exam && matches!(tool.id,ToolId::Diagnostic(_)) {
                    aim = ray.and_then(|r| exam::aim(r, sockets, tool));
                } else if patient {
                    work.hint = tool.id.name();
                    let socket = sockets.get(work.case.zone());
                    let frame=socket.frame;
                    let surface=socket.world_pos.y+fx::FIELD_HEIGHT;
                    aim=ray.and_then(|r| {
                        let p=plane(r,surface)?;
                        let z=(frame.inverse()*(p-socket.world_pos)).z;
                        let at=plane(r,surface+geometry::facet(z.clamp(-0.04,0.04),socket.half.z))?;
                        Some(at+Vec3::Y*tool.id.def().clearance+frame*Vec3::X*work.case.plan.drift(tool.id))
                    });
                } else {
                    aim = ray.and_then(|r| plane(r, work.bench(room).prep().top.y + physics::LIFT));
                }
                // The narrowing projection already shrinks metres per pixel.
                // Dampen the remaining tip error without changing the endpoints.
                if patient && rig.zoom > 0. {
                    aim = aim.map(|point| position.lerp(point, 1./(1.+rig.zoom*0.32)));
                }
                if !keys.pressed(KeyCode::KeyO) {
                    turn = (keys.pressed(KeyCode::KeyE) as i32 - keys.pressed(KeyCode::KeyQ) as i32) as f32;
                }
            }
        } else if ui::button_at(&window, &rig, &work.case).is_none() && let Some(ray) = ray {
            let bench = work.bench(room);
            let local = Ray3d::new(ray.origin - bench.prep_offset, ray.direction);
            if prep && work.drawer.handle(local) {
                work.hint = if work.drawer.open { "CLOSE DRAWER" } else { "OPEN DRAWER FOR CHEAP TOOLS" };
                if click {
                    work.drawer.open = !work.drawer.open;
                    game.effects.push((1017,0.28));
                }
            } else {
                let found = hit_tool(bench,ray,patient).map(|tool| tool.id)
                    .or_else(|| if prep { work.drawer.pick(local,room,bench) } else { None });
                if let Some(id) = found {
                    let free = bench.has(id) || work.loaned.contains(&id);
                    work.hint = id.name();
                    if prep {
                        let cost = if let Some(spec) = id.scalpel() {
                            work.case.plan.summary.price(spec)
                        } else if free { 0 } else { id.quote(work.career(game)).cost };
                        work.hover_tool = Some((id, cost));
                    }
                    if click {
                        match work.take_tool(game,id) {
                            Ok(()) => {
                                work.notice.1 = 0.;
                                work.hover_tool = None;
                                game.effects.push((1013,0.34));
                            }
                            Err(reason) => {
                                work.notice = (reason,1.1);
                                if reason=="LOW CASH" { work.cash_flash = (AMBER,0.3); }
                            }
                        }
                    }
                } else if prep && let Some(dish)=bench.dish()
                    && let Some(at)=plane(ray,dish.y+0.009)
                    && (at-dish).xz().abs().cmple(vec2(0.094,0.054)).all() {
                    work.hint="NUDGE COLLECTION DISH";
                    if click {work.bench.nudge((dish-at).xz());}
                } else if exam && patient && work.case.garment.hit(ray) {
                    if click { work.case.garment.toggle(); }
                } else if prep {
                    work.hint = if work.drawer.open { "DRAG A TOOL   /   HOLD AND PRESS T TO CARRY" }
                        else { "STERILE TRAY   /   PULL THE LEFT HANDLE FOR CHEAP TOOLS" };
                }
            }
        }
    }
    let impact = work.bench_mut(room).advance(dt, aim, turn);
    let knock = work.bench(room).hard_bump;
    if let Some((id, speed)) = impact {
        let cue = match id {
            ToolId::Diagnostic(_) => 1013,
            ToolId::Forceps | ToolId::Pliers => 1000,
            ToolId::Dressing | ToolId::Pad | ToolId::Tape => 1002,
            _ => 420,
        };
        game.effects.push((cue, (speed * 0.29).clamp(0.10, 0.52)));
    }
    let caster = work.bench(room).caster_sound;
    if let Some((bump, speed)) = caster {
        game.effects.push((if bump { 1015 } else { 1014 }, (speed * 0.20).clamp(0.09, 0.42)));
    }
    let held = if patient && rig.locked() && carrying
        && aim.is_some() && pointer.is_none() && window.focused { work.bench(room).in_hand() } else { None };
    if exam {
        let case = &mut work.case;
        let hint = case.exam.tick(dt, held, sockets, &case.record,
            impact.is_some() || caster.is_some() || knock.is_some(), &mut game.effects);
        let swing = case.exam.swing();
        if let Some(zone)=case.exam.probe_sample && case.note_scan(zone,cases::PROBE) {
            work.notice=(cases::EXTRA_SCAN,2.4);
        }
        for mut pose in &mut legs {
            if pose.rotation != swing { pose.rotation = swing; }
        }
        if !hint.is_empty() { work.hint = hint; }
        if !active {
            if held.is_some_and(|(t,_,_)| !matches!(t.id,ToolId::Diagnostic(_))) {
                if let Err(message) = work.case.route(Room3d::Exam) { work.hint = message; }
                else { work.hint = "SIGN TREAT IN EXAM ON CLIPBOARD"; }
            }
            return;
        }
    }
    if !active { return; }
    let missing = work.bench(room).outstanding().count();
    if work.case.plan.current().kind==procedure::Action::Count {
        let total = work.case.plan.summary.used.len()+work.bench(room).outstanding()
            .filter(|id| !work.case.plan.summary.used.contains(id)).count();
        let p=&mut work.case.plan;
        p.total_out=p.total_out.max(total);
        p.missing=missing;
        if missing>0 { p.spec.steps[p.index].progress=0.; }
    }
    if !window.focused { work.case.plan.drop_forceps(); return; }
    let site = sockets.get(work.case.zone());
    let contact = held.and_then(|(tool,pos,speed)| {
        if aim?.xz().distance(pos.xz())>0.065 && !pinch { return None; }
        let local = site.frame.inverse()*(pos-site.world_pos);
        (local.y.abs()<0.125).then_some(procedure::Contact { id:tool.id,point:local.xz(),speed,pinch })
    });
    let plan = &mut work.case.plan;
    let prev = plan.index;
    let piece = plan.fragment;
    let extracting = room == Room3d::Op && plan.current().kind == procedure::Action::Extract;
    if patient || plan.elapsed > 0. {
        plan.tick(dt.min(0.1), contact, missing, &mut game.effects);
    }
    if closing && plan.dressing {
        rig.go(Station::Overview, &table);
    }
    let released = (extracting && (plan.extracted || plan.fragment != piece))
        .then(|| fx::seated_pose(plan, piece));
    if plan.errors > 0 && plan.warning == "WRONG TOOL / CHECK STEP" {
        work.hint = "! WRONG TOOL";
    }
    if let Some(local) = released {
        work.bench.collect(usize::from(piece), fx::field_frame(site) * local);
    }
    if work.case.plan.index!=prev {
        if work.case.plan.spec.steps[prev].kind==procedure::Action::Clean {
            // End the brush stroke even if the pointer stays down across the step change.
            work.bench_mut(room).release_clear_of(site.world_pos);
        } else {
            rig.bump = 0.24;
        }
        work.notice = if work.case.plan.aborted() { ("ABORTED / UNRESOLVED COMPLICATION", 4.) }
            else { ("STEP COMPLETE",0.75) };
        work.case.scan_result = false;
    }
    if work.case.done() {
        if exam { work.exam_bench.clear_patient(); }
        hub.settle(&mut work,game);
    } else if !rig.zoomed() && work.hint.is_empty() { work.hint = "SELECT PATIENT TO CONTINUE"; }
}

#[expect(clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
fn station_patients(rig:Res<Rig>,work:Res<Workspace>,hub:Res<clinic_hub::ClinicState>,
    mut people:Query<(&patient::PatientRoot,&mut Visibility)>) {
    let visible=if rig.room==Room3d::ClinicHub {
        if hub.admitted() && !work.case.rebuild {
            Some(if work.case.active(Room3d::Op){Room3d::Op}else{Room3d::Exam})
        }else{None}
    }else{Some(rig.room)};
    for (patient,mut v) in &mut people {
        v.set_if_neq(if visible==Some(patient.0){Visibility::Inherited}else{Visibility::Hidden});
    }
}

fn sync_models(
    work: Res<Workspace>, rig: Res<Rig>,
    seam_root:Query<&GlobalTransform,With<fx::SeamRoot>>,
    mut models: Query<(&tools::Model, &mut Visibility, &mut Transform)>,
    mut drawers: Query<(&tools::DrawerModel, &mut Transform), (Without<tools::Model>,Without<scene::PropModel>)>,
    mut props: Query<(&scene::PropModel, &mut Transform), Without<tools::Model>>,
) {
    for (model, mut pose) in &mut props {
        let (p, q) = work.bench(model.1).floor_pose(model.0);
        let rotation = q * Quat::from_rotation_y(layout::PLAN_YAW);
        if pose.translation != p || pose.rotation != rotation {
            pose.translation = p;
            pose.rotation = rotation;
        }
    }
    for (model, mut visibility, mut pose) in &mut models {
        let bench = work.bench(model.0.room());
        if let Some((tool, mut p, mut q, patient)) = bench.poses().find(|(t, ..)| t.id == model.0) {
            let plan = &work.case.plan;
            if patient && rig.station == Station::Patient && plan.focused()
                && ((plan.cutting() && plan.blade_selected && tool.id == plan.blade.tool)
                    || (plan.stitching() && plan.stitches().armed && tool.id.def().allows(procedure::Action::Seal)))
            {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            }
            if patient && rig.locked() && bench.held() == Some(tool.id) {
                let mut tip = p + q*tool.tip();
                if plan.current().kind==procedure::Action::Extract && plan.engaged()
                    && tool.id.def().allows(procedure::Action::Extract)
                    && let Ok(root)=seam_root.single() {
                    let mut seat=fx::seated_pose(plan,plan.fragment);
                    if let Some(grasp) = plan.grip_point() { seat.translation += grasp-plan.displacement(plan.fragment); }
                    let local=plan.closure.site.frame().compute_affine().inverse().transform_point3(seat.translation);
                    tip=root.transform_point(local);
                }
                q *= Quat::from_rotation_x(tool.id.def().pitch-0.28*rig.zoom);
                p = tip - q*tool.tip();
            }
            pose.set_if_neq(Transform::from_translation(p).with_rotation(q));
            visibility.set_if_neq(Visibility::Inherited);
        } else if model.0.room()==Room3d::Op && (work.case.plan.summary.shortcuts.dirty(model.0)
            || model.0.tier()==tools::ToolTier::Cheap && bench.drawer_occupied(model.0)) {
            if let Some((p,q)) = bench.drawer_pose(model.0) && let Some(offset)=work.drawer.offset() {
                pose.set_if_neq(Transform::from_translation(p+offset).with_rotation(q));
                visibility.set_if_neq(Visibility::Inherited);
            } else {
                visibility.set_if_neq(Visibility::Hidden);
            }
        } else if let Some(p) = work.drawer.source(model.0) {
            pose.set_if_neq(Transform::from_translation(p+bench.prep_offset));
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
    for (drawer, mut pose) in &mut drawers {
        let p=if drawer.0==rig.room {work.drawer.position()}else{tools::Drawer::default().position()};
        pose.set_if_neq(Transform::from_translation(p));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stock::Supply;
    use tools::ToolTier;

    #[test]
    fn op_tray_rays_match_the_docks_and_rapier_tools() {
        let mut bench=Bench::new(scene::TablePlacement::default().surface());
        let drawer=tools::Drawer::default();
        let eye=layout::PREP.top+layout::PREP_EYE;
        let ray=|p|Ray3d::new(eye,Dir3::new(p-eye).unwrap());
        for &id in tools::CATALOG.iter().step_by(2) {
            let source=drawer.source(id).unwrap();
            assert!(layout::TRAY.contains(source));
            assert_eq!(drawer.pick(ray(source),Room3d::Op,&bench),Some(id));
            bench.spawn(id.quote(&Career::new(false)),id.dock());
        }
        bench.supply_blades(&Career::new(false));
        for _ in 0..90 { bench.advance(1./120.,None,0.); }
        for (t,p,_,_) in bench.poses(){
            assert_eq!(hit_tool(&bench,ray(p),false).map(|t|t.id),Some(t.id));
            assert!((p.y-t.half.y-layout::TRAY.top.y).abs()<0.004);
        }
    }

    #[test]
    fn drawer_sources_are_reachable_and_charge_only_on_first_lift() {
        let mut game = Game::new(None);
        let mut work = Workspace::default();
        work.enter(&game);
        let starting = work.career(&game).cash;
        for (room,id) in [(Room3d::Op,ToolId::Pliers),
            (Room3d::Exam,ToolId::Diagnostic(exam::DiagToolId::WornProbe))] {
            let from_above = |p| Ray3d::new(p+Vec3::Y,Dir3::NEG_Y);
            assert!(work.drawer.source(id).is_none());
            assert!(work.drawer.handle(from_above(work.drawer.position()-Vec3::X*0.21)));
            let closed = work.drawer.position();
            work.drawer.open=true;
            work.drawer.tick(0.1);
            let midway = work.drawer.position();
            work.drawer.tick(0.5);
            assert!(closed.x>midway.x && midway.x>work.drawer.position().x);
            let ray = from_above(work.drawer.source(id).unwrap());
            assert_eq!(work.drawer.pick(ray,room,work.bench(room)),Some(id));
            let before = work.career(&game).cash;
            let price = id.quote(work.career(&game)).cost;
            work.take_tool(&mut game,id).unwrap();
            assert!(!work.drawer.open);
            let held = work.bench(room).in_hand().unwrap().1 - work.bench(room).prep_offset;
            assert!(held.xz().distance(work.drawer.source(id).unwrap().xz()) < 0.0001);
            work.drawer.tick(0.5);
            assert_eq!(work.drawer.position(),closed);
            assert_eq!(work.drawer.pick(ray,room,work.bench(room)),None);
            work.bench_mut(room).release();
            assert!(work.bench(room).prep().contains(work.bench(room).poses().next().unwrap().1));
            work.take_tool(&mut game,id).unwrap();
            work.bench_mut(room).release();
            assert_eq!(work.career(&game).cash,before-price);
        }
        assert_eq!(game.c.cash,starting);
        work.preview.as_mut().unwrap().cash=0;
        assert_eq!(work.take_tool(&mut game,ToolId::Forceps),Err("LOW CASH"));
        assert!(!work.bench.has(ToolId::Forceps));
    }

    #[test]
    fn purchase_is_atomic_and_does_not_checkpoint_the_patient() {
        let mut game = Game::new(None);
        game.page = Page::Desk;
        game.c.cash = 40;
        game.save();
        game.c.examined = true;
        let mut work = Workspace::default();
        work.enter(&game);
        let price = ToolId::Forceps.quote(&game.c).cost;
        work.purchase(&mut game, ToolId::Forceps).unwrap();
        assert_eq!((game.c.cash, game.c.expenses, game.c.stock.spent), (40 - price, price, price));
        let checkpoint = game.checkpoint.as_ref().unwrap();
        assert_eq!(checkpoint.cash, game.c.cash);
        assert!(!checkpoint.examined);
        let before = game.c.clone();
        assert_eq!(work.purchase(&mut game, ToolId::Swab), Err("LOW CASH"));
        assert_eq!(game.c, before);
        assert!(!work.bench.has(ToolId::Swab));
        let (lot, cost) = game.c.offer_pack(Supply::Film, true);
        work.purchase(&mut game, ToolId::Wipe).unwrap();
        assert_eq!(game.c.stock.slots[1], Some(lot));
        assert_eq!(game.c.cash, before.cash - cost);
        assert!(game.c.heat > before.heat);
        assert_eq!(game.checkpoint.unwrap().stock, game.c.stock);
    }

    #[test]
    fn shortcut_prices_and_risk_follow_the_catalog() {
        let c = Career::new(false);
        for pair in tools::CATALOG.as_chunks::<2>().0 {
            let proper = pair[0].quote(&c);
            let shortcut = pair[1].quote(&c);
            assert_eq!((proper.tier, proper.risk()), (ToolTier::Proper, "RISK: LOW"));
            let expected = (ToolTier::Cheap, 2, "RISK: MED");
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
            (Supply::Film, false, ToolId::Swab), (Supply::Film, true, ToolId::Wipe),
            (Supply::Frost, false, ToolId::Dressing), (Supply::Frost, true, ToolId::Pad),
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
    fn dirty_returns_land_in_the_drawer_and_credit_only_used_tools_once() {
        use chart::{DRAWER_SAVING, DRAWER_SUSPICION};
        let mut game = Game::new(None);
        let mut work = Workspace::default();
        work.practice();
        let id = ToolId::Forceps;
        work.take_tool(&mut game, id).unwrap();
        work.bench.transfer();
        work.bench.carry(1.);
        work.bench.release();
        while work.case.plan.current().kind != procedure::Action::Count {
            work.case.plan.finish();
        }
        assert!(!work.can_stash(id));
        work.case.plan.summary.used.push(id);
        let fees = work.case.fees(&game, work.career(&game));
        let base = work.case.report(fees).0;
        assert!(work.can_stash(id));
        work.bench.grab(id);
        work.bench.transfer();
        work.bench.carry(1.);
        work.drawer.open = true;
        work.drawer.tick(1.);
        assert!(work.drawer.catches(work.drawer.position()));
        assert!(!work.drawer.catches(physics::TRAY.top));
        work.return_tool(id, true);
        work.return_tool(id, true);
        assert!(!work.can_stash(id));
        for _ in 0..60 {
            work.bench.advance(1. / 60., None, 0.);
        }
        let drawer = tools::Drawer::extended();
        let (p, _) = work.bench.drawer_pose(id).unwrap();
        assert!(drawer.contains(p));
        assert!((p.y - drawer.top.y - id.quote(work.career(&game)).half.y).abs() < 0.004);
        assert!(work.bench.outstanding().next().is_none());
        let dirty = work.case.report(fees).0;
        assert_eq!(dirty.net(), base.net() + DRAWER_SAVING);
        assert_eq!(dirty.risk, base.risk + DRAWER_SUSPICION);
        assert_eq!(dirty.shortcuts.dirty_count(), 1);
        assert!(dirty.shortcuts.dirty(id));
        assert!(work.bench.held().is_none());
        assert!(work.bench.drawer_occupied(ToolId::Pliers));
        for tool in [id, ToolId::Pliers] {
            let source = work.drawer.source(tool).unwrap();
            let ray = Ray3d::new(source + Vec3::Y, Dir3::NEG_Y);
            assert_eq!(work.drawer.pick(ray, Room3d::Op, &work.bench), None);
        }

        // The separately issued access tool has its own channel between bays.
        work.case.plan.summary.used.push(ToolId::Scalpel);
        let c = work.career(&game).clone();
        work.bench.supply_blades(&c);
        work.bench.grab(ToolId::Scalpel);
        work.bench.transfer();
        work.bench.carry(1.);
        work.bench.release();
        assert_eq!(work.bench.outstanding().next(), Some(ToolId::Scalpel));
        work.return_tool(ToolId::Scalpel, true);
        for _ in 0..60 {
            work.bench.advance(1. / 60., None, 0.);
        }
        let (blade, _) = work.bench.drawer_pose(ToolId::Scalpel).unwrap();
        assert!(drawer.contains(blade) && blade.y > drawer.top.y);
        assert!(work.bench.outstanding().next().is_none());
        assert_eq!(work.case.report(fees).0.shortcuts.dirty_count(), 2);
        work.bench.clear_patient();
        assert!(work.bench.drawer_pose(id).is_none());
    }

    #[test]
    fn referral_uses_the_quoted_kit_and_posts_once() {
        let mut game = Game::new(None);
        game.page = Page::Desk;
        game.c.assigned = true;
        game.save();
        let mut work = Workspace::default();
        work.enter(&game);
        let seed = (0..100).find(|&n| chart::PatientChart::new(n).age >= 60 && cases::Case::first(n).def.target_room==Room3d::Op).unwrap();
        work.case = cases::Case::first(seed);
        let chart = work.case.record.chart;
        let fees = work.case.fees(&game,&game.c);
        let draft = chart::Decisions { path: chart::Path::Cheap, extra_scan: true,
            reha_referral: true, over_60_joint: true };
        work.case.exam.decisions = draft;
        work.case.exam.kind = work.case.record.true_kind;
        work.case.exam.zone = work.case.record.true_zone;
        work.case.submit();
        let initial = game.c.clone();
        work.issue_kit();
        for id in work.case.kit().collect::<Vec<_>>() {
            assert_ne!(id.tier(), ToolTier::Proper);
            work.take_tool(&mut game,id).unwrap();
            assert!(work.bench.has(id));
            work.bench.release();
        }
        assert_eq!(game.c,initial);
        assert_eq!(work.case.record.chart, chart);
        assert_eq!(work.case.record.decisions, draft);
        let before = game.c.clone();
        work.settle(&mut game);
        assert_eq!(game.c,before);
        while !work.case.plan.done() { work.case.plan.finish(); }
        work.settle(&mut game);
        let reward = (fees.base as f32 * work.case.record.character.behavior.payout_multiplier).round() as i32;
        let gross = reward + fees.extras.iter().map(|e| e.0).sum::<i32>();
        assert_eq!(game.c.cash,before.cash+gross-6);
        assert_eq!((game.c.receipts,game.c.expenses,game.c.stock.spent),(gross,6,6));
        assert_eq!(game.c.heat,(9+12+fees.extras[1].1+46+9)/10);
        assert_eq!(game.checkpoint.as_ref(),Some(&game.c));
        let once = game.c.clone();
        work.case.submit();
        work.settle(&mut game);
        assert_eq!(game.c,once);
        work.return_kit();
        assert_eq!(work.bench.poses().count(),0);
    }

    #[test]
    fn placebo_resolves_in_preview_and_closes_bills_once() {
        let mut game = Game::new(None);
        let untouched = game.c.clone();
        let mut work = Workspace::default();
        work.enter(&game);
        let mut expected = work.career(&game).clone();
        for seed in 0..3 {
            work.case = cases::Case::first(seed);
            work.case.exam.decisions.path = chart::Path::Placebo;
            work.case.submit();
            assert!(work.case.done() && work.case.kit().next().is_none());
            work.settle(&mut game);
            work.settle(&mut game);
            let bill = work.case.record.receipt.unwrap();
            expected.receive(bill.payout);
            expected.spend(1);
            expected.heat += bill.risk;
            expected.complaints += i32::from(bill.complaint);
            expected.cases += 1;
            expected.close_clinic_day();
            assert_eq!(work.career(&game).cash,expected.cash);
            assert_eq!(work.career(&game).heat,expected.heat);
        }
        assert_eq!(work.career(&game).cases,3);
        assert_eq!(game.c,untouched);
        assert!(game.checkpoint.is_none());
    }

    #[test]
    fn live_day_survives_resume_and_advances_after_three_referrals() {
        let mut game = Game::new(None);
        game.page = Page::Desk;
        game.c.assigned = true;
        let mut work = Workspace::default();
        work.enter(&game);
        let mut cash = game.c.cash;
        for slot in 0..3 {
            let seed = cases::admission(&game.c);
            work.case = cases::Case::first(seed);
            work.case.exam.kind = work.case.record.true_kind;
            work.case.exam.zone = work.case.record.true_zone;
            work.case.submit();
            while !work.case.plan.done() { work.case.plan.finish(); }
            cash += work.case.report(work.case.fees(&game,&game.c)).0.net();
            work.settle(&mut game);
            assert_eq!(game.c.cases,slot+1);
            if slot < 2 {
                let mut resumed = Workspace::default();
                resumed.enter(&game);
                assert_ne!(seed,resumed.case.record.seed);
            }
        }
        assert_eq!(game.c.cash,cash-crate::economy::DAILY_RENT_BASE);
        assert_eq!(game.page,Page::Report);
        work.advance_day(&mut game);
        assert_eq!((game.c.day,game.c.cases,game.page),(2,0,Page::Desk));
        assert_eq!(game.checkpoint.as_ref(),Some(&game.c));
    }

    #[test]
    fn canvas_and_pointer_share_the_full_aspect_correct_viewport() {
        for preset in [SceneResolution::Native,SceneResolution::P360,SceneResolution::P270] {
            for window in [vec2(2560.,1440.), vec2(1920.,1200.), vec2(3440.,1440.), vec2(999.,771.)] {
                let rect = viewport(window);
                let win = Window { resolution: bevy::window::WindowResolution::new(window.x as u32,window.y as u32), ..default() };
                let size=target_size(preset,&win);
                match preset {
                    SceneResolution::Native => assert_eq!(size.as_vec2(),rect.size()),
                    SceneResolution::P360 => assert_eq!(size.y,360),
                    SceneResolution::P270 => assert_eq!(size.y,270),
                }
                assert!((rect.width() / rect.height() * size.y as f32 - size.x as f32).abs() <= 0.501);
                for uv in [Vec2::ZERO, vec2(0.13,0.87), Vec2::splat(0.5), vec2(0.999,0.995)] {
                    for dpi in [1., 1.5, 2.] {
                        let p = camera::pointer_pixel(window / dpi, uv * window / dpi, size.as_vec2()).unwrap();
                        assert!(p.distance(uv * size.as_vec2()) < 0.001);
                    }
                }
                assert!(camera::pointer_pixel(window, -Vec2::X, size.as_vec2()).is_none());
                assert!((rect.center() - window*0.5).length() < 1.);
                assert!(rect.max.cmple(window).all());
            }
        }
    }
}
