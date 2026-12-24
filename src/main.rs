//! GRYZOR 3D: JUNGLE STRIKE
//! Remake 3D hommage à Gryzor / Contra (Amstrad CPC 6128), en Rust + Bevy 0.20.
//! Deux moteurs de rendu au choix : Ray Tracing temps réel (Bevy Solari, Vulkan RT)
//! ou rasterisation haute qualité (TAA + SSAO + SSR + ombres cascadées + bloom).

mod assets;
mod audio;
mod combat;
mod enemies;
mod fx;
mod level;
mod logic;
mod player;
mod render;
mod rig;
mod ui;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::{PresentMode, WindowMode, WindowResolution},
};

pub const LEVEL_END_X: f32 = 213.4;
pub const PLAYER_MIN_X: f32 = 1.6;
pub const BOSS_TRIGGER_X: f32 = 181.0;
pub const BOSS_X: f32 = 202.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeArg {
    Auto,
    Rt,
    Raster,
}

#[derive(Resource, Clone, Debug)]
pub struct Cli {
    pub mode: ModeArg,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    pub scene: String,
    pub autoplay: bool,
    pub bench: Option<f32>,
    pub shot: Option<String>,
    pub shot_at: f32,
    pub exit_after: Option<f32>,
    pub mute: bool,
    pub god: bool,
    pub quality: String,
    pub offscreen: Option<(u32, u32)>,
}

impl Default for Cli {
    fn default() -> Self {
        Self {
            mode: ModeArg::Raster,
            width: 1280,
            height: 720,
            fullscreen: false,
            scene: "title".into(),
            autoplay: false,
            bench: None,
            shot: None,
            shot_at: 4.0,
            exit_after: None,
            mute: false,
            god: false,
            quality: "medium".into(),
            offscreen: None,
        }
    }
}

pub fn parse_cli() -> Cli {
    let mut c = Cli::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--rt" => c.mode = ModeArg::Rt,
            "--auto" => c.mode = ModeArg::Auto,
            "--no-rt" | "--raster" => c.mode = ModeArg::Raster,
            "--fullscreen" => c.fullscreen = true,
            "--autoplay" => c.autoplay = true,
            "--mute" => c.mute = true,
            "--god" | "--invincible" => c.god = true,
            "--quality" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    c.quality = v.clone();
                }
            }
            "--offscreen" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    let p: Vec<&str> = v.split(['x', 'X']).collect();
                    if p.len() == 2 {
                        c.offscreen = Some((p[0].parse().unwrap_or(3840), p[1].parse().unwrap_or(2160)));
                    }
                }
            }
            "--res" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    let p: Vec<&str> = v.split(['x', 'X']).collect();
                    if p.len() == 2 {
                        c.width = p[0].parse().unwrap_or(1280);
                        c.height = p[1].parse().unwrap_or(720);
                    }
                }
            }
            "--scene" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    c.scene = v.clone();
                }
            }
            "--bench" => {
                i += 1;
                c.bench = Some(args.get(i).and_then(|v| v.parse().ok()).unwrap_or(10.0));
                c.autoplay = true;
            }
            "--shot" => {
                i += 1;
                c.shot = args.get(i).cloned();
            }
            "--shot-at" => {
                i += 1;
                c.shot_at = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(4.0);
            }
            "--exit-after" => {
                i += 1;
                c.exit_after = args.get(i).and_then(|v| v.parse().ok());
            }
            other => eprintln!("[gryzor-3d] argument ignoré: {other}"),
        }
        i += 1;
    }
    c
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, States)]
pub enum GameState {
    #[default]
    Title,
    Playing,
    Paused,
    GameOver,
    Victory,
    Cracktro,
}

#[derive(Resource)]
pub struct Game {
    pub run_active: bool,
    pub lives: u32,
    pub score: u32,
    pub hi_score: u32,
    pub checkpoint: f32,
    pub stage: u8,
    pub boss_active: bool,
    pub boss_hp: f32,
    pub boss_max: f32,
    pub boss_dying: f32,
    pub boss_dead: bool,
    pub pod_done: [bool; 5],
    pub banner: String,
    pub banner_t: f32,
    pub shake: f32,
    pub respawn_t: f32,
    pub rt_enabled: bool,
    pub rt_supported: bool,
    pub autoplay: bool,
    pub god: bool,
    pub cheat: bool,
    pub fps: f32,
    pub play_time: f32,
    pub kills: u32,
    pub checkpoint_title: String,
    pub last_weapon: player::WeaponKind,
    pub screen_flash: f32,
    pub screen_flash_color: Color,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            run_active: false,
            lives: 3,
            score: 0,
            hi_score: 0,
            checkpoint: 8.0,
            stage: 1,
            boss_active: false,
            boss_hp: 0.0,
            boss_max: 90.0,
            boss_dying: 0.0,
            boss_dead: false,
            pod_done: [false; 5],
            banner: String::new(),
            banner_t: 0.0,
            shake: 0.0,
            respawn_t: 0.0,
            rt_enabled: false,
            rt_supported: false,
            autoplay: false,
            god: false,
            cheat: false,
            fps: 0.0,
            play_time: 0.0,
            kills: 0,
            checkpoint_title: String::new(),
            last_weapon: player::WeaponKind::Rifle,
            screen_flash: 0.0,
            screen_flash_color: Color::WHITE,
        }
    }
}

impl Game {
    pub fn banner(&mut self, text: impl Into<String>, t: f32) {
        self.banner = text.into();
        self.banner_t = t;
    }
    pub fn add_score(&mut self, pts: u32) {
        self.score += pts;
        if self.score > self.hi_score {
            self.hi_score = self.score;
        }
    }
    pub fn flash(&mut self, color: Color, amount: f32) {
        self.screen_flash_color = color;
        self.screen_flash = self.screen_flash.max(amount);
    }
}

#[derive(Resource, Default)]
pub struct SfxQueue {
    pub items: Vec<(&'static str, f32)>,
}

impl SfxQueue {
    pub fn push(&mut self, name: &'static str, gain: f32) {
        if self.items.len() < 12 {
            self.items.push((name, gain));
        }
    }
}

#[derive(Resource, Default)]
pub struct AutoPilot {
    pub t: f32,
    pub jump_t: f32,
    pub dir_t: f32,
}

#[derive(Resource, Default)]
pub struct BenchState {
    pub elapsed: f32,
    pub frames: u32,
    pub min_dt: f32,
    pub max_dt: f32,
    pub next_log: f32,
    pub done: bool,
}

#[derive(Resource, Default)]
pub struct ShotState {
    pub fired: bool,
    pub exit_t: f32,
}

#[derive(Resource, Default)]
pub struct ExitTimer(pub Option<f32>);

#[derive(Resource)]
pub struct StartInScene(pub bool);

impl StartInScene {
    pub fn target(&self, cli: &Cli) -> GameState {
        if cli.scene == "cracktro" {
            GameState::Cracktro
        } else {
            GameState::Playing
        }
    }
}

/// Résout le dossier `assets` au lancement, quel que soit le mode de distribution :
/// variable `GRYZOR_ASSETS`, AppImage (`$APPDIR/usr/share/gryzor-3d/assets`), dossier de l'exécutable
/// (`<exe>/assets`, `<exe>/../share/gryzor-3d/assets`, `<exe>/../../share/gryzor-3d/assets`),
/// dossier courant (`./assets`), puis chemin de compilation (`CARGO_MANIFEST_DIR/assets`).
fn resolve_assets_dir() -> String {
    let has_assets = |p: &std::path::Path| p.join("models").is_dir() && p.join("textures").is_dir() && p.join("audio").is_dir();
    if let Ok(p) = std::env::var("GRYZOR_ASSETS") {
        let p = std::path::PathBuf::from(p);
        if has_assets(&p) {
            return p.to_string_lossy().into_owned();
        }
    }
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(appdir) = std::env::var("APPDIR") {
        candidates.push(std::path::PathBuf::from(appdir).join("usr/share/gryzor-3d/assets"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets"));
            candidates.push(dir.join("../share/gryzor-3d/assets"));
            candidates.push(dir.join("../../share/gryzor-3d/assets"));
            candidates.push(dir.join("../../../share/gryzor-3d/assets"));
        }
    }
    candidates.push(std::path::PathBuf::from("assets"));
    candidates.push(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets"));
    for c in candidates {
        if has_assets(&c) {
            let resolved = c.canonicalize().unwrap_or(c);
            return resolved.to_string_lossy().into_owned();
        }
    }
    format!("{}/assets", env!("CARGO_MANIFEST_DIR"))
}

fn main() {
    let mut cli = parse_cli();
    eprintln!("[gryzor-3d] assets : {}", resolve_assets_dir());
    if let Some((w, h)) = cli.offscreen {
        // Le rendu hors-écran se fait dans une texture de taille w×h ; la fenêtre ne sert qu'à l'événementiel.
        cli.width = w;
        cli.height = h;
    }
    let bench_mode = cli.bench.is_some();
    let window_res = if cli.offscreen.is_some() { WindowResolution::new(960, 540) } else { WindowResolution::new(cli.width, cli.height) };
    let mut window = Window {
        title: "GRYZOR 3D — Jungle Strike (Rust · Bevy · Vulkan)".into(),
        resolution: window_res,
        present_mode: if bench_mode { PresentMode::AutoNoVsync } else { PresentMode::AutoVsync },
        mode: if cli.fullscreen { WindowMode::BorderlessFullscreen(MonitorSelection::Primary) } else { WindowMode::Windowed },
        ..default()
    };
    if cli.fullscreen {
        window.resolution = WindowResolution::default();
    }

    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window),
                ..default()
            })
            .set(AssetPlugin {
                file_path: resolve_assets_dir(),
                ..default()
            }),
        bevy::solari::prelude::SolariPlugins,
        bevy::ui_render::prelude::UiMaterialPlugin::<ui::PlasmaMaterial>::default(),
    ))
    .insert_resource(cli.clone())
    .init_state::<GameState>()
    .init_resource::<Game>()
    .init_resource::<SfxQueue>()
    .init_resource::<AutoPilot>()
    .init_resource::<BenchState>()
    .init_resource::<ShotState>()
    .insert_resource(ExitTimer(cli.exit_after))
    .add_systems(
        Startup,
        (
            assets::load_assets,
            render::setup_render,
            level::build_level,
            render::setup_sky_and_water,
            audio::setup_audio,
            ui::setup_hud,
            logic::startup_title_scene,
        )
            .chain(),
    )
    .add_systems(OnEnter(GameState::Title), (logic::enter_title_scene, ui::enter_title).chain())
    .add_systems(OnExit(GameState::Title), ui::exit_title)
    .add_systems(OnEnter(GameState::Playing), (logic::enter_playing, ui::enter_playing).chain())
    .add_systems(OnEnter(GameState::Paused), ui::enter_paused)
    .add_systems(OnExit(GameState::Paused), ui::exit_paused)
    .add_systems(OnEnter(GameState::GameOver), ui::enter_gameover)
    .add_systems(OnEnter(GameState::Victory), ui::enter_victory)
    .add_systems(OnExit(GameState::GameOver), ui::exit_end)
    .add_systems(OnExit(GameState::Victory), ui::exit_end)
    .add_systems(OnEnter(GameState::Cracktro), ui::enter_cracktro)
    .add_systems(OnExit(GameState::Cracktro), ui::exit_cracktro)
    .add_systems(
        Update,
        (
            (render::toggle_render_mode, render::apply_render_mode).chain(),
            ui::hotkeys,
            ui::toggle_cheat,
            ui::menu_input,
            audio::play_sfx,
            ui::visibility_sync,
            ui::fps_update,
            ui::about_button.run_if(in_state(GameState::Title)),
            ui::cracktro_anim.run_if(in_state(GameState::Cracktro)),
            render::camera_system.run_if(in_state(GameState::Title)),
            cold_start,
            bench_system,
            screenshot_system,
            exit_system,
        ),
    )
    .add_systems(
        Update,
        (
            player::input_and_move,
            enemies::enemy_ai,
            combat::combat_system,
            logic::logic_system,
            fx::particles_update,
            rig::animate_all,
            render::water_and_fx_anim,
            render::camera_system,
            ui::hud_update,
        )
            .chain()
            .run_if(in_state(GameState::Playing)),
    );

    if cli.scene != "title" {
        app.insert_resource(StartInScene(true));
    }
    app.run();
}

/// Permet `--scene xxx` : démarre directement en jeu (après le chargement des assets).
fn cold_start(
    mut done: Local<bool>,
    start: Option<Res<StartInScene>>,
    cli: Res<Cli>,
    mut next: ResMut<NextState<GameState>>,
    time: Res<Time<Real>>,
    mut t: Local<f32>,
) {
    if *done {
        return;
    }
    if start.is_none() {
        *done = true;
        return;
    }
    *t += time.delta_secs();
    if *t > 0.05 {
        *done = true;
        let target = start.as_ref().map(|s| s.target(&cli)).unwrap_or(GameState::Playing);
        next.set(target);
    }
}

fn bench_system(
    cli: Res<Cli>,
    time: Res<Time<Real>>,
    state: Res<State<GameState>>,
    mut bench: ResMut<BenchState>,
    game: Res<Game>,
    mut exit: ResMut<ExitTimer>,
) {
    let Some(limit) = cli.bench else { return };
    if bench.done || *state.get() != GameState::Playing {
        return;
    }
    let dt = time.delta_secs_f64() as f32;
    if dt <= 0.0 {
        return;
    }
    if bench.frames == 0 {
        bench.min_dt = dt;
        bench.max_dt = dt;
    }
    bench.elapsed += dt;
    bench.frames += 1;
    bench.min_dt = bench.min_dt.min(dt);
    bench.max_dt = bench.max_dt.max(dt);
    if bench.elapsed >= bench.next_log {
        bench.next_log += 2.0;
        let fps = bench.frames as f32 / bench.elapsed;
        println!(
            "[BENCH] t={:.1}s  fps_moyen={:.1}  pire_frame={:.1}ms  mode={}  res={}x{}  scene={}  score={}  vie={}",
            bench.elapsed,
            fps,
            bench.max_dt * 1000.0,
            if game.rt_enabled { "RT/Solari" } else { "Raster" },
            cli.width,
            cli.height,
            cli.scene,
            game.score,
            game.lives
        );
    }
    if bench.elapsed >= limit {
        bench.done = true;
        let fps = bench.frames as f32 / bench.elapsed;
        println!(
            "[BENCH_RESULT] frames={} duree={:.2}s fps_moyen={:.2} pire_frame={:.1}ms mode={} res={}x{} scene={} score={} ennemis={}",
            bench.frames,
            bench.elapsed,
            fps,
            bench.max_dt * 1000.0,
            if game.rt_enabled { "RT/Solari" } else { "Raster" },
            cli.width,
            cli.height,
            cli.scene,
            game.score,
            game.kills
        );
        exit.0 = Some(0.08);
    }
}

fn screenshot_system(
    cli: Res<Cli>,
    offscreen: Option<Res<render::OffscreenTarget>>,
    time: Res<Time<Real>>,
    mut shot: ResMut<ShotState>,
    mut exit: ResMut<ExitTimer>,
    mut commands: Commands,
) {
    let Some(path) = &cli.shot else { return };
    if !shot.fired {
        shot.exit_t += time.delta_secs();
        if shot.exit_t >= cli.shot_at {
            shot.fired = true;
            shot.exit_t = 0.0;
            let path = path.clone();
            println!("[SHOT] capture -> {path} (t={:.1}s)", cli.shot_at);
            if let Some(off) = offscreen.as_ref().and_then(|o| o.0.clone()) {
                commands.spawn(Screenshot::image(off)).observe(save_to_disk(path));
            } else {
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
            }
        }
    } else {
        shot.exit_t += time.delta_secs();
        if shot.exit_t > 1.5 && exit.0.is_none() {
            exit.0 = Some(0.1);
        }
    }
}

fn exit_system(time: Res<Time<Real>>, mut exit: ResMut<ExitTimer>, mut commands: Commands) {
    if let Some(t) = exit.0.as_mut() {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            exit.0 = None;
            commands.write_message(AppExit::Success);
        }
    }
}
