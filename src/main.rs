#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(debug_assertions)]
mod debug_drag;
mod career;
mod clinic;
mod coach;
mod game;
mod instruments;
mod night;
mod op3d;
mod options;
mod pc;
mod pixel;
mod progress;
mod props;
mod room;
mod rooms;
mod shift;
mod sound;
mod station;
mod stock;
mod storeroom;
mod story;
mod table;
#[cfg(test)]
mod tests;
mod theatre;
mod view;
mod ward;

use bevy::{
    asset::RenderAssetUsages,
    audio::AddAudioSource,
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{Extent3d, TextureDimension, TextureFormat},
        settings::{Backends, RenderCreation, WgpuSettings},
    },
    window::{MonitorSelection, PresentMode, WindowMode, WindowResolution},
};
use game::Game;
use pixel::{Canvas, H, W};
use sound::Cue;

#[derive(Resource)]
struct Clinic {
    game: Game,
    image: Handle<Image>,
    muted: bool,
    frames: u32,
    loading: Option<std::thread::JoinHandle<Game>>,
    reveal: f32,
    previous: game::Page,
    sweep: f32,
    hover: Option<usize>,
    hover_delay: f32,
    smoke: bool,
}

fn main() -> AppExit {
    // The local Intel UHD 620 driver exits during Vulkan device creation.
    // Prefer DX12 on Windows while keeping WGPU_BACKEND available for other setups.
    let mut gpu = WgpuSettings::default();
    if cfg!(windows) && std::env::var_os("WGPU_BACKEND").is_none() {
        gpu.backends = Some(Backends::DX12);
    }
    let mut plugins = DefaultPlugins.build();
    #[cfg(debug_assertions)]
    if std::env::var_os("BEVY_ASSET_ROOT").is_none()
        && std::env::var_os("CARGO_MANIFEST_DIR").is_none()
        && std::env::current_exe().is_ok_and(|exe| {
            !exe.with_file_name("assets").join("models/OPSaal.glb").is_file()
        })
    {
        // A directly launched target/debug executable has no Cargo asset root.
        plugins = plugins.set(AssetPlugin {
            file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
            ..default()
        });
    }
    App::new()
        .insert_resource(ClearColor(Color::srgb_u8(16, 28, 41)))
        .add_plugins(
            plugins
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(gpu)),
                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Complications   /   St. Klemm".into(),
                        resolution: WindowResolution::new(1280, 720)
                            .with_scale_factor_override(1.0),
                        present_mode: PresentMode::AutoVsync,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_audio_source::<Cue>()
        .add_plugins(op3d::OpRoomPlugin)
        .add_systems(Startup, setup)
        .add_systems(Last, |time: Res<Time<Real>>, mut samples: Local<Vec<f32>>, mut elapsed: Local<f32>| {
            *elapsed += time.delta_secs();
            samples.push(time.delta_secs()*1000.);
            if *elapsed >= 1. {
                samples.sort_by(f32::total_cmp);
                println!("FPS {:.1} median {:.1}ms p95 {:.1}ms", samples.len() as f32 / *elapsed, samples[samples.len()/2], samples[samples.len()*95/100]);
                *elapsed = 0.;
                samples.clear();
            }
        })
        .add_systems(Update, (play, beeps, smoke_test).chain())
        .run()
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((Camera2d, op3d::GameCamera));
    let image = images.add(Image::new_fill(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[16, 28, 41, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    ));
    commands.spawn(Sprite::from_image(image.clone()));
    let smoke = std::env::args().any(|a| a == "--smoke-test");
    let path = std::env::current_exe()
        .map(|p| p.with_file_name("st-klemm.sav"))
        .unwrap_or_else(|_| "st-klemm.sav".into());
    commands.insert_resource(Clinic {
        game: Game::new(None),
        loading: Some(std::thread::spawn(move || {
            Game::launch((!smoke).then_some(path))
        })),
        reveal: 1.,
        previous: game::Page::Start,
        sweep: 0.,
        hover: None,
        hover_delay: 0.,
        image,
        muted: false,
        frames: 0,
        smoke,
    });
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut window: Single<&mut Window>,
    mut sprite: Single<&mut Sprite>,
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: MessageReader<MouseWheel>,
    op: Res<op3d::Mode>,
    mut wait_for_release: Local<bool>,
    mut state: ResMut<Clinic>,
    mut images: ResMut<Assets<Image>>,
) {
    if op.active() || (op.is_changed() && !op.is_added()) {
        if op.is_changed() {
            state.game.release_input();
            state.hover = None;
        }
        *wait_for_release = true;
        wheel.clear();
        return;
    }
    if *wait_for_release {
        if mouse.any_pressed([MouseButton::Left, MouseButton::Right]) {
            wheel.clear();
            return;
        }
        *wait_for_release = false;
    }
    let size = Vec2::new(W as f32, H as f32);
    let viewport = Vec2::new(window.width(), window.height());
    sprite.custom_size = Some(viewport.max(Vec2::ONE));
    if let Some(loader) = &state.loading {
        let ready = loader.is_finished();
        if ready {
            state.game = state.loading.take().unwrap().join().expect("load clinic");
        }
        let mut image = images.get_mut(&state.image).unwrap();
        view::loading(
            &mut Canvas::new(image.data.as_mut().unwrap()),
            time.elapsed_secs(),
            if ready { 2 } else { 1 },
            0,
        );
        return;
    }
    let pointer = window
        .cursor_position()
        .map(|p| p * size / viewport.max(Vec2::ONE));
    let p = pointer.unwrap_or(Vec2::splat(-100.));
    let mut clicked = mouse.just_pressed(MouseButton::Left);
    let key = |key| keys.just_pressed(key);
    #[cfg(debug_assertions)]
    let (debug_block, debug_static) = {
        let g = &mut state.game;
        if key(KeyCode::F9) {
            g.release_input();
            g.debug.toggle();
        }
        if key(KeyCode::F10) { g.debug.toggle_overlay(); }
        if key(KeyCode::F11) { g.debug.toggle_slow_mo(); }
        let slot = std::path::Path::new("debug_slot.txt");
        if key(KeyCode::F5) {
            match g.c.save(slot) {
                Ok(()) => println!("DEBUG saved {}", slot.display()),
                Err(e) => println!("DEBUG save error: {e}"),
            }
        }
        if key(KeyCode::F8) {
            if let Some(c) = crate::career::Career::load(slot) {
                g.debug_load(c);
                println!("DEBUG loaded {}", slot.display());
            } else {
                println!("DEBUG load missing or invalid: {}", slot.display());
            }
        }
        g.sync_debug_free();
        let view = view::debug_view(g);
        let loose = g.debug.active && g.free_room() && !g.settings && !g.help
            && g.scene().is_some_and(|s| s.held().is_some() || s.hover(p).is_some());
        let static_hit = if !loose || g.debug.dragging() {
            g.debug.update(view, p, clicked, pointer.is_some() && mouse.pressed(MouseButton::Left))
        } else { false };
        if g.debug.active {
            if key(KeyCode::KeyT) {
                g.debug.toggle_telemetry();
                g.sync_debug_free();
            }
            if key(KeyCode::KeyC) { g.c.cash += 500; println!("DEBUG cash={}", g.c.cash); }
            if key(KeyCode::KeyV) { g.c.progress.stars += 1; println!("DEBUG stars={}", g.c.progress.stars); }
            if key(KeyCode::KeyU) { g.c.heat = (g.c.heat + 20).min(100); println!("DEBUG heat={}", g.c.heat); }
            if key(KeyCode::KeyJ) { g.c.complaints += 1; println!("DEBUG complaints={}", g.c.complaints); }
            if key(KeyCode::KeyX) {
                if let Some(l) = &mut g.c.stock.slots[0] { l.until = g.c.day - 1; }
                g.debug_refresh_storage();
                println!("DEBUG slot0={:?}", g.c.stock.slots[0].as_ref().map(|l| l.until));
            }
            if key(KeyCode::KeyL) {
                if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
                    for level in &mut g.c.levels { *level = (*level).max(1); }
                    println!("DEBUG levels={:?}", g.c.levels);
                } else {
                    g.c.rack = !g.c.rack;
                    g.debug_refresh_storage();
                    println!("DEBUG rack={}", g.c.rack);
                }
            }
            let step = if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) { 5 } else { 1 };
            let dx = (key(KeyCode::ArrowRight) as i32 - key(KeyCode::ArrowLeft) as i32) * step;
            let dy = (key(KeyCode::ArrowDown) as i32 - key(KeyCode::ArrowUp) as i32) * step;
            if dx != 0 || dy != 0 { g.debug.nudge(dx, dy); }
            if key(KeyCode::KeyP) { g.debug.print_all(); }
            if key(KeyCode::Backspace) { g.debug.reset(); }
        }
        (loose || static_hit, static_hit)
    };
    #[cfg(debug_assertions)]
    let key = |code| !debug_block && key(code);
    if key(KeyCode::KeyM) {
        state.muted = !state.muted;
    }
    if !state.smoke && !window.focused {
        state.game.release_input();
        return;
    }
    let digit = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
    ]
    .into_iter()
    .position(key)
    .map(|i| i + 1);
    // Quiet mechanical detents only when moving onto a new action.
    let hover = view::hit(&state.game, p);
    state.hover_delay = (state.hover_delay - time.delta_secs()).max(0.);
    if hover != state.hover
        && !clicked
        && hover.is_some()
        && state.hover_delay == 0.
        && !mouse.pressed(MouseButton::Left)
    {
        state.game.effects.push((401, 0.42));
        state.hover_delay = 0.105;
    }
    state.hover = hover;
    let select = digit
        .filter(|_| {
            state.game.settings
                || !matches!(state.game.page, game::Page::Computer | game::Page::Market)
        })
        .or_else(|| clicked.then_some(hover).flatten());
    #[cfg(debug_assertions)]
    let select = select.filter(|_| !debug_block);
    #[cfg(debug_assertions)]
    if debug_static { clicked = false; }
    if key(KeyCode::Escape) {
        state.game.escape();
        clicked = false;
    } else if state.game.settings {
        if key(KeyCode::F2) {
            state.game.choose(9);
        } else if let Some(n) = select {
            if n == 1 || n == 5 || (11..=16).contains(&n) {
                state.muted = false;
            }
            state.game.choose(n);
        }
        clicked = false;
    } else if state.game.help {
        if key(KeyCode::KeyH) || clicked {
            state.game.choose(10);
        }
        clicked = false;
    } else if key(KeyCode::F2) {
        state.game.choose(9);
    } else if key(KeyCode::KeyH) {
        state.game.choose(10);
    } else if key(KeyCode::F1) {
        state.game.tutorial();
    } else if key(KeyCode::Tab) && !state.game.paused {
        state.game.choose(7);
    } else if key(KeyCode::KeyR) {
        state.game.recover_tool();
    } else if let Some(n) = select {
        state.game.choose(n);
        clicked = false;
    }
    let mode = if state.game.prefs.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
    for scroll in wheel.read() {
        #[cfg(debug_assertions)]
        if state.game.debug.active { continue; }
        if !state.game.paused && !state.game.settings && !state.game.help {
            let lines = match scroll.unit {
                MouseScrollUnit::Line => scroll.y,
                MouseScrollUnit::Pixel => scroll.y / 38.,
            };
            state.game.scroll(-lines.clamp(-3., 3.) * 0.087266);
        }
    }
    let turn = keys.pressed(KeyCode::KeyE) as i32 - keys.pressed(KeyCode::KeyQ) as i32;
    let cursor = view::world_cursor(&state.game, p);
    let down = pointer.is_some() && mouse.pressed(MouseButton::Left);
    #[cfg(debug_assertions)]
    let down = down && !debug_static;
    state.game.tick(
        time.delta_secs(),
        table::Hand {
            cursor,
            clicked,
            down,
            pinch: mouse.pressed(MouseButton::Right) || keys.pressed(KeyCode::Space),
            turn: turn as f32,
        },
    );
    // The title is interactive immediately. Only the reveal uses the loading art.
    if mouse.just_pressed(MouseButton::Left)
        || keys.get_just_pressed().next().is_some()
        || state.game.page != game::Page::Title
    {
        state.reveal = 0.;
    }
    let dt = time.delta_secs().min(0.06);
    state.reveal = (state.reveal - dt * 2.7).max(0.);
    if state.game.page != state.previous {
        if state.game.sound == 420 {
            state.game.sound = if matches!(
                state.game.page,
                game::Page::Projects | game::Page::Ledger | game::Page::Report | game::Page::Build
            ) {
                403
            } else {
                402
            };
        }
        state.previous = state.game.page;
        state.sweep = 1.;
    }
    state.sweep = (state.sweep - dt * 4.).max(0.);
    let mut image = images.get_mut(&state.image).unwrap();
    let mut surface = Canvas::new(image.data.as_mut().unwrap());
    view::draw(
        &mut surface,
        &state.game,
        p,
        time.elapsed_secs(),
        state.muted,
    );
    if state.reveal > 0. {
        view::loading(
            &mut surface,
            time.elapsed_secs(),
            3,
            ((1. - state.reveal).powi(2) * 646.) as i32,
        );
    }
    if state.sweep > 0. {
        let x = ((1. - state.sweep) * 680.) as i32;
        surface.r(x - 40, 0, 40, 2, pixel::MINT);
    }
}

fn smoke_test(
    mut state: ResMut<Clinic>,
    mut exit: MessageWriter<AppExit>,
    images: Res<Assets<Image>>,
) {
    if state.smoke && state.loading.is_none() {
        state.frames += 1;
        match state.frames {
            2 | 4 => state.game.choose(9),
            5 => state.game.choose(1),
            6 => state.game.choose(5),
            8 | 10 => state.game.choose(10),
            12 => state.game.tutorial(),
            14 => state.game.choose(6),
            17 | 20 | 44 => state.game.choose(1),
            29 | 31 => state.game.escape(),
            // Click the clinic PC, orders, buy film, close both layers,
            // enter the side door and prepare the order for the first file.
            n => {
                let click = match n {
                    22 => Some((531., 281.)),
                    24 => Some((64., 140.)),
                    26 => Some((458., 253.)),
                    33 => Some((36., 148.)),
                    36 => Some((471., 166.)),
                    39 => Some((550., 331.)),
                    42 => Some((54., 70.)),
                    _ => None,
                };
                if let Some((x, y)) = click
                    && let Some(action) = view::hit(&state.game, Vec2::new(x, y))
                {
                    state.game.choose(action);
                }
            }
        }
        if state.frames == 50 {
            // Read the exact texture submitted to Bevy without depending on GPU readback.
            let frame = images
                .get(&state.image)
                .unwrap()
                .clone()
                .try_into_dynamic()
                .unwrap();
            let ok = state.game.page == game::Page::Work
                && state.game.c.story.is_some()
                && state.game.c.stock.spent == 14
                && state.game.c.stock.packed == Some(1)
                && state.game.table.as_ref().is_some_and(|b| b.film)
                && std::fs::create_dir_all("target").is_ok()
                && frame.save("target/window.png").is_ok();
            exit.write(if ok {
                AppExit::Success
            } else {
                AppExit::error()
            });
        }
    }
}

fn beeps(mut state: ResMut<Clinic>, mut sounds: ResMut<Assets<Cue>>, mut commands: Commands) {
    let tone = std::mem::take(&mut state.game.sound);
    let effects = std::mem::take(&mut state.game.effects);
    let gain = state.game.prefs.volume as f32 / 4.;
    if state.muted || gain == 0. {
        return;
    }
    for (tone, volume) in effects
        .into_iter()
        .chain([(tone, 1.)])
        .filter(|(t, _)| *t != 0)
    {
        commands.spawn((
            AudioPlayer(sounds.add(Cue(tone, volume * gain))),
            PlaybackSettings::DESPAWN,
        ));
    }
}
