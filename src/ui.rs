//! Interface : HUD, écran titre, pause, game over, victoire, FPS, saisie des menus.
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::ui_render::prelude::{MaterialNode, UiMaterial};

use crate::assets::{ui_font, ui_font_mono, ui_font_ready};
use crate::player::Player;
use crate::{Cli, Game, GameState};

#[derive(Component)]
pub struct HudRoot;
#[derive(Component)]
pub struct TitleRoot;
#[derive(Component)]
pub struct PauseRoot;
#[derive(Component)]
pub struct EndRoot;
#[derive(Component)]
pub struct BossRoot;
#[derive(Component)]
pub struct BossFill;
#[derive(Component)]
pub struct FlashOverlay;
#[derive(Component)]
pub struct TitlePrompt;
#[derive(Component)]
pub struct AboutButton;
#[derive(Component)]
pub struct CracktroRoot;
#[derive(Component)]
pub struct Star {
    x: f32,
    y: f32,
    z: f32,
    speed: f32,
}
#[derive(Component)]
pub struct RasterBar {
    col: usize,
    idx: usize,
}
#[derive(Component)]
pub struct LogoBob;
#[derive(Component)]
pub struct CracktroLogo;
#[derive(Component)]
pub struct CracktroSlide;
#[derive(Component)]
pub struct CracktroPrompt;
/// Matériau UI du plasma plein écran de la cracktro (shader `assets/shaders/plasma.wesl`).
#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct PlasmaMaterial {
    #[uniform(0)]
    pub params: Vec4,
}

impl UiMaterial for PlasmaMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/plasma.wesl".into()
    }
}

#[derive(Component)]
pub struct CoreLogo {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Component)]
pub struct VectorBall {
    pub group: u8,
    pub idx: usize,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Component)]
pub struct HStar {
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub len: f32,
    pub layer: u8,
    pub phase: f32,
}
#[derive(Component)]
pub struct SineChar {
    pub line: usize,
    pub slot: usize,
    pub last_idx: usize,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudText {
    Lives,
    Score,
    Weapon,
    Stage,
    Banner,
    BossName,
    Fps,
    TitleTech,
    EndScore,
    EndRecord,
    EndStats,
    PauseScore,
}

const GOLD: Color = Color::srgb(1.0, 0.83, 0.45);
const CREAM: Color = Color::srgb(1.0, 0.95, 0.86);
const CYAN: Color = Color::srgb(0.55, 0.92, 1.0);
const RED: Color = Color::srgb(1.0, 0.36, 0.28);

fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: ui_font().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::new(1.5, 2.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.8),
        },
    )
}

fn dyn_label(text: impl Into<String>, size: f32, color: Color, kind: HudText) -> impl Bundle {
    (
        kind,
        Text::new(text),
        TextFont {
            font: ui_font().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextShadow {
            offset: Vec2::new(1.5, 2.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.8),
        },
    )
}

fn label_center(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font: ui_font().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextLayout::justify(Justify::Center),
        TextShadow {
            offset: Vec2::new(2.0, 3.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.85),
        },
    )
}

fn dyn_label_center(text: impl Into<String>, size: f32, color: Color, kind: HudText) -> impl Bundle {
    (
        kind,
        Text::new(text),
        TextFont {
            font: ui_font().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        TextLayout::justify(Justify::Center),
        TextShadow {
            offset: Vec2::new(2.0, 3.0),
            color: Color::srgba(0.0, 0.0, 0.0, 0.85),
        },
    )
}

/// HUD créé une seule fois au démarrage, affiché uniquement en jeu / pause.
pub fn setup_hud(mut commands: Commands) {
    commands.spawn((
        HudRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            display: Display::None,
            ..default()
        },
        children![
            (
                FlashOverlay,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(24),
                    top: px(16),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                },
                children![
                    dyn_label("VIES  ×3", 32.0, CREAM, HudText::Lives),
                    dyn_label("SCORE  000000", 24.0, GOLD, HudText::Score),
                    dyn_label("ARME  FUSIL D'ASSAUT", 19.0, CYAN, HudText::Weapon),
                    dyn_label("SECTEUR 1 — JUNGLE", 17.0, Color::srgba(1.0, 0.95, 0.86, 0.8), HudText::Stage),
                ],
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    right: px(22),
                    top: px(16),
                    ..default()
                },
                children![dyn_label("75 IPS  •  RAY TRACING", 17.0, Color::srgba(0.85, 1.0, 1.0, 0.92), HudText::Fps)],
            ),
            (
                BossRoot,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(25),
                    top: px(16),
                    width: percent(50),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(5),
                    display: Display::None,
                    ..default()
                },
                children![
                    dyn_label_center("MÉCHA MARAIS-9", 25.0, RED, HudText::BossName),
                    (
                        Node {
                            width: percent(100),
                            height: px(18),
                            border: UiRect::all(px(2)),
                            border_radius: BorderRadius::all(px(6)),
                            ..default()
                        },
                        BorderColor::all(GOLD),
                        BackgroundColor(Color::srgba(0.05, 0.02, 0.02, 0.75)),
                        children![(
                            BossFill,
                            Node {
                                width: percent(100),
                                height: percent(100),
                                border_radius: BorderRadius::all(px(4)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.95, 0.22, 0.16)),
                        )],
                    ),
                ],
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: percent(20),
                    left: px(0),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![dyn_label_center("", 48.0, GOLD, HudText::Banner)],
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(12),
                    left: px(20),
                    ..default()
                },
                children![label(
                    "ZQSD / FLÈCHES : courir & viser  •  ESPACE : sauter  •  X : tirer  •  BAS : s'accroupir  •  P : pause  •  F1 : RT / Raster  •  F8 : cheat",
                    15.0,
                    Color::srgba(1.0, 0.96, 0.88, 0.72),
                )],
            ),
        ],
    ));
}

pub fn enter_playing() {}

// ---------------------------------------------------------------- ÉCRAN TITRE
pub fn enter_title(mut commands: Commands) {
    if !ui_font_ready() {
        return;
    }
    spawn_title_ui(&mut commands);
}

pub fn spawn_title_ui(commands: &mut Commands) {
    commands.spawn((
        TitleRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(6),
            ..default()
        },
        children![
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(8),
                    padding: UiRect::axes(px(56), px(26)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(18)),
                    ..default()
                },
                BorderColor::all(Color::srgba(1.0, 0.82, 0.45, 0.55)),
                BackgroundColor(Color::srgba(0.015, 0.03, 0.045, 0.62)),
                children![
                    label_center("GRYZOR", 118.0, GOLD),
                    label_center("3D  —  JUNGLE  STRIKE", 38.0, CYAN),
                    label_center("Hommage 3D au légendaire Gryzor / Contra (Amstrad CPC 6128, 1987)", 19.0, CREAM),
                    (
                        Node {
                            width: px(640),
                            height: px(2),
                            margin: UiRect::vertical(px(8)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1.0, 0.82, 0.45, 0.55)),
                    ),
                    (
                        TitlePrompt,
                        label_center("APPUYEZ SUR ENTRÉE OU ESPACE POUR COMMENCER", 28.0, Color::srgb(1.0, 0.93, 0.62)),
                    ),
                    label_center("ZQSD / WASD / FLÈCHES : courir, viser, s'accroupir   •   ESPACE ou K : sauter   •   X ou J : tirer", 19.0, CREAM),
                    label_center("P ou ÉCHAP : pause   •   F1 : basculer Rasterisation / Ray Tracing", 19.0, CREAM),
                    label_center("F2 ou bouton ABOUT : cracktro de présentation   •   F8 : mode cheat (en jeu)", 19.0, Color::srgba(1.0, 0.82, 0.45, 0.95)),
                    dyn_label_center("", 18.0, Color::srgba(0.78, 0.95, 1.0, 0.9), HudText::TitleTech),
                ],
            ),
            (
                AboutButton,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(34),
                    bottom: px(48),
                    width: px(350),
                    height: px(64),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                BorderColor::all(Color::srgba(1.0, 0.82, 0.45, 0.75)),
                BackgroundColor(Color::srgba(0.03, 0.05, 0.08, 0.8)),
                children![(label_center("★  ABOUT · CRACKTRO  ★", 23.0, GOLD),)],
            ),
        ],
    ));
}

pub fn exit_title(mut commands: Commands, root: Query<Entity, With<TitleRoot>>) {
    for e in &root {
        commands.entity(e).despawn();
    }
}

// ---------------------------------------------------------------- PAUSE
pub fn enter_paused(mut commands: Commands, game: Res<Game>) {
    commands.spawn((
        PauseRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(14),
            ..default()
        },
        BackgroundColor(Color::srgba(0.01, 0.02, 0.035, 0.62)),
        children![
            label_center("PAUSE", 96.0, GOLD),
            dyn_label_center(format!("SCORE  {:06}   •   VIES  ×{}", game.score, game.lives), 26.0, CREAM, HudText::PauseScore),
            label_center("P ou ÉCHAP : reprendre", 26.0, CYAN),
            label_center("Q : abandonner et revenir à l'écran titre", 22.0, Color::srgba(1.0, 0.95, 0.86, 0.8)),
        ],
    ));
}

pub fn exit_paused(mut commands: Commands, root: Query<Entity, With<PauseRoot>>) {
    for e in &root {
        commands.entity(e).despawn();
    }
}

// ---------------------------------------------------------------- GAME OVER / VICTOIRE
pub fn enter_gameover(mut commands: Commands, game: Res<Game>) {
    commands.spawn((
        EndRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(14),
            ..default()
        },
        BackgroundColor(Color::srgba(0.06, 0.005, 0.005, 0.66)),
        children![
            label_center("GAME OVER", 108.0, RED),
            label_center("Le Mécha Marais-9 règne toujours sur la jungle…", 26.0, CREAM),
            dyn_label_center(format!("SCORE  {:06}", game.score), 40.0, GOLD, HudText::EndScore),
            dyn_label_center(format!("RECORD  {:06}", game.hi_score), 26.0, CYAN, HudText::EndRecord),
            label_center("ENTRÉE ou R : recommencer", 28.0, Color::srgb(1.0, 0.93, 0.62)),
            label_center("ÉCHAP : écran titre", 22.0, Color::srgba(1.0, 0.95, 0.86, 0.8)),
        ],
    ));
}

pub fn enter_victory(mut commands: Commands, game: Res<Game>) {
    let mins = (game.play_time / 60.0) as u32;
    let secs = (game.play_time % 60.0) as u32;
    commands.spawn((
        EndRoot,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(12),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.025, 0.01, 0.58)),
        children![
            label_center("MISSION ACCOMPLIE !", 92.0, GOLD),
            label_center("Le Mécha Marais-9 est réduit en pièces. La jungle est libre.", 26.0, CYAN),
            dyn_label_center(format!("SCORE  {:06}", game.score), 42.0, CREAM, HudText::EndScore),
            dyn_label_center(format!("RECORD  {:06}", game.hi_score), 26.0, GOLD, HudText::EndRecord),
            dyn_label_center(
                format!("Temps {:02}:{:02}   •   Vies restantes ×{}   •   Ennemis détruits : {}", mins, secs, game.lives, game.kills),
                22.0,
                Color::srgba(1.0, 0.95, 0.86, 0.9),
                HudText::EndStats
            ),
            label_center("ENTRÉE ou R : rejouer", 28.0, Color::srgb(1.0, 0.93, 0.62)),
            label_center("ÉCHAP : écran titre", 22.0, Color::srgba(1.0, 0.95, 0.86, 0.8)),
        ],
    ));
}

pub fn exit_end(mut commands: Commands, root: Query<Entity, With<EndRoot>>) {
    for e in &root {
        commands.entity(e).despawn();
    }
}

// ---------------------------------------------------------------- SYNCHRO VISIBILITÉ
pub fn visibility_sync(state: Res<State<GameState>>, mut hud: Query<&mut Node, With<HudRoot>>) {
    let show = matches!(state.get(), GameState::Playing | GameState::Paused);
    if let Ok(mut n) = hud.single_mut() {
        let want = if show { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
}

// ---------------------------------------------------------------- HOTKEYS / MENUS
pub fn hotkeys(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
) {
    let pause = keys.just_pressed(KeyCode::KeyP) || keys.just_pressed(KeyCode::Escape);
    match state.get() {
        GameState::Playing if pause => {
            next.set(GameState::Paused);
        }
        GameState::Paused if pause => {
            next.set(GameState::Playing);
        }
        GameState::Paused if keys.just_pressed(KeyCode::KeyQ) => {
            next.set(GameState::Title);
        }
        _ => {}
    }
}

/// Mode cheat (touche F8) : invincibilité, vies infinies, cadence de tir doublée,
/// dégâts +1 et projectiles 25 % plus rapides. Actif dans tous les états, conservé entre les parties.
pub fn toggle_cheat(keys: Res<ButtonInput<KeyCode>>, mut game: ResMut<Game>) {
    if keys.just_pressed(KeyCode::F8) {
        game.cheat = !game.cheat;
        if game.cheat {
            game.lives = game.lives.max(3); // refait le plein de vies
            game.banner("MODE CHEAT ACTIVÉ : INVINCIBLE + TIR SURPUISSANT", 3.2);
        } else {
            game.banner("MODE CHEAT DÉSACTIVÉ", 2.0);
        }
        info!("CHEAT F8: {}", if game.cheat { "activé (invincible, vies ∞, tir x2 dégâts +1)" } else { "désactivé" });
    }
}

pub fn menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mut game: ResMut<Game>,
) {
    let start = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyX) || keys.just_pressed(KeyCode::KeyJ);
    match state.get() {
        GameState::Title => {
            if start {
                game.run_active = false;
                next.set(GameState::Playing);
            }
        }
        GameState::Cracktro => {
            let back = keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::Space)
                || keys.just_pressed(KeyCode::F2);
            if back {
                next.set(GameState::Title);
            }
        }
        GameState::GameOver | GameState::Victory => {
            let restart = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::Space);
            if restart {
                game.run_active = false;
                next.set(GameState::Playing);
            } else if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyT) {
                game.run_active = false;
                next.set(GameState::Title);
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- HUD dynamique
pub fn hud_update(
    game: Res<Game>,
    player: Query<&Player>,
    mut texts: Query<(&mut Text, &mut TextColor, &HudText), Without<TitlePrompt>>,
    mut boss_root: Query<&mut Node, (With<BossRoot>, Without<HudRoot>)>,
    mut boss_fill: Query<&mut Node, (With<BossFill>, Without<BossRoot>, Without<HudRoot>)>,
    mut flash: Query<&mut BackgroundColor, With<FlashOverlay>>,
) {
    let weapon = player.single().map(|p| p.weapon).unwrap_or(crate::player::WeaponKind::Rifle);
    for (mut text, mut color, kind) in &mut texts {
        match kind {
            HudText::Lives => {
                if game.cheat {
                    **text = "VIES  ×∞   [CHEAT]".to_string();
                } else {
                    **text = format!("VIES  ×{}", game.lives);
                }
            }
            HudText::Score => {
                **text = format!("SCORE  {:06}", game.score);
            }
            HudText::Weapon => {
                **text = format!("ARME  {}", weapon.name());
            }
            HudText::Stage => {
                **text = game.checkpoint_title.clone();
            }
            HudText::Banner => {
                if game.banner_t > 0.0 {
                    **text = game.banner.clone();
                    let a = (game.banner_t / 0.45).clamp(0.0, 1.0);
                    color.0 = Color::srgba(1.0, 0.85, 0.48, a);
                } else if !text.is_empty() {
                    **text = String::new();
                }
            }
            HudText::BossName => {
                if game.boss_active && !game.boss_dead && game.boss_hp <= game.boss_max * 0.5 {
                    **text = "MÉCHA MARAIS-9  —  PHASE 2".to_string();
                } else {
                    **text = "MÉCHA MARAIS-9".to_string();
                }
            }
            HudText::PauseScore => {
                if game.cheat {
                    **text = format!("SCORE  {:06}   •   VIES  ×∞   •   MODE CHEAT", game.score);
                } else {
                    **text = format!("SCORE  {:06}   •   VIES  ×{}", game.score, game.lives);
                }
            }
            HudText::EndScore => {
                **text = format!("SCORE  {:06}", game.score);
            }
            HudText::EndRecord => {
                **text = format!("RECORD  {:06}", game.hi_score);
            }
            _ => {}
        }
    }
    if let Ok(mut n) = boss_root.single_mut() {
        let show = game.boss_active && !game.boss_dead;
        n.display = if show { Display::Flex } else { Display::None };
    }
    if let Ok(mut n) = boss_fill.single_mut() {
        let pct = if game.boss_max > 0.0 { (game.boss_hp / game.boss_max).clamp(0.0, 1.0) } else { 0.0 };
        n.width = percent(pct * 100.0);
    }
    if let Ok(mut bg) = flash.single_mut() {
        bg.0 = game.screen_flash_color.with_alpha(game.screen_flash.clamp(0.0, 0.85));
    }
}

pub fn fps_update(
    time: Res<Time<Real>>,
    cli: Res<Cli>,
    mut game: ResMut<Game>,
    mut acc: Local<f32>,
    mut texts: Query<(&mut Text, &HudText), Without<TitlePrompt>>,
    mut prompt: Query<&mut TextColor, With<TitlePrompt>>,
    mut t: Local<f32>,
) {
    let dt = time.delta_secs_f64() as f32;
    if dt > 0.0 {
        let fps = 1.0 / dt;
        game.fps = if game.fps <= 1.0 { fps } else { game.fps * 0.92 + fps * 0.08 };
    }
    *t += dt;
    *acc += dt;
    if *acc >= 0.25 {
        *acc = 0.0;
        let mode_txt = if game.rt_enabled { "RAY TRACING (Solari)" } else { "RASTERISATION HQ" };
        for (mut text, kind) in &mut texts {
            match kind {
                HudText::Fps => {
                    let cheat = if game.cheat { "  •  CHEAT F8" } else { "" };
                    **text = format!("{:.0} IPS  •  {}  •  {}×{}{}", game.fps, if game.rt_enabled { "RAY TRACING" } else { "RASTER HQ" }, cli.width, cli.height, cheat);
                }
                HudText::TitleTech => {
                    let cheat = if game.cheat { "  •  CHEAT F8 : ACTIVÉ" } else { "" };
                    **text = format!("Rendu : {mode_txt}  •  {:.0} IPS  •  {}×{}{}\nRust · Bevy 0.20 · wgpu (Vulkan) · 53 modèles 3D Blender · 100 % procédural", game.fps, cli.width, cli.height, cheat);
                }
                _ => {}
            }
        }
    }
    if let Ok(mut c) = prompt.single_mut() {
        let a = 0.45 + 0.55 * ((*t * 4.0).sin() * 0.5 + 0.5);
        c.0 = Color::srgba(1.0, 0.93, 0.62, a);
    }
}


// ================================================================ BOUTON ABOUT + CRACKTRO
/// Bouton « ABOUT · CRACKTRO » de l'écran titre : clic souris (sur sa zone fixe en bas à droite)
/// ou touche F2. Change de couleur au survol.
pub fn about_button(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mut btn: Query<(&mut BackgroundColor, &mut BorderColor), With<AboutButton>>,
) {
    if *state.get() != GameState::Title {
        return;
    }
    let w = window.width();
    let h = window.height();
    // Même rectangle que le Node du bouton : right 34, bottom 48, width 350, height 64
    let (x0, y0, x1, y1) = (w - 384.0, h - 112.0, w - 34.0, h - 48.0);
    let hovered = window
        .cursor_position()
        .map(|c| c.x >= x0 && c.x <= x1 && c.y >= y0 && c.y <= y1)
        .unwrap_or(false);
    if let Ok((mut bg, mut bc)) = btn.single_mut() {
        bg.0 = if hovered { Color::srgba(0.32, 0.17, 0.05, 0.94) } else { Color::srgba(0.03, 0.05, 0.08, 0.8) };
        bc.set_all(if hovered { Color::srgb(1.0, 0.95, 0.7) } else { Color::srgba(1.0, 0.82, 0.45, 0.75) });
    }
    let clicked = hovered && mouse.just_pressed(MouseButton::Left);
    if clicked || keys.just_pressed(KeyCode::F2) {
        info!("ABOUT: ouverture de la cracktro (clic={clicked}, F2={})", keys.just_pressed(KeyCode::F2));
        next.set(GameState::Cracktro);
    }
}

fn hsv_to_color(h: f32, s: f32, v: f32) -> Color {
    let h = ((h % 1.0) + 1.0) % 1.0;
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    let (r, g, b) = match (i as i32) % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    Color::srgb(r, g, b)
}

const SINE_LINE1: &str = "◆ GRYZOR 3D — JUNGLE STRIKE ◆ HOMMAGE 3D À GRYZOR / CONTRA (AMSTRAD CPC 6128, 1987) ◆ 100 % RUST · BEVY 0.20 · WGPU / VULKAN · RASTERISATION HAUTE QUALITÉ PAR DÉFAUT + RAY TRACING TEMPS RÉEL SOLARI [F1] ◆ 53 MODÈLES 3D GÉNÉRÉS SOUS BLENDER · 21 TEXTURES · 18 SONS · AUCUN ASSET EXTERNE ◆ 215 MÈTRES · 4 SECTEURS · 5 ARMES · 13 SOLDATS · 6 TOURELLES · 13 DRONES · 1 BOSS ◆ JOUEZ, AMUSEZ-VOUS, ET PRENEZ UN POD ◆ ";

const SINE_LINE2: &str = "★ GREETZ : RAZOR 1911 · CORE · FAIRLIGHT · ANDROMEDA · TRIAD · SCOOPEX · PARADOX · CHROME · CNCD · FARBRAUSCH · POUET.NET ★ RESPECT AUX PIONNIERS DU CPC 6128, DE L'AMIGA ET DE L'ATARI ST ★ HOMMAGE AMICAL SANS AUCUNE AFFILIATION ★ QUE LA JUNGLE RESTE LIBRE ★ ";

/// Pas horizontal d'un caractère du sine scroller (DejaVu Sans Mono Bold, 30 px → avance 0,602 em ≈ 18,06 px).
const SINE_SPACING: f32 = 18.06;
const SINE_FONT: f32 = 30.0;
/// Hauteur de la zone de défilement, en pourcentage de la hauteur de la fenêtre.
const ZONE_PCT: f32 = 0.25;

const CRACKTRO_SLIDES: &[&str] = &[
    "▶  CODE : RUST 1.100 · BEVY 0.20.1 · WGPU 30 / VULKAN",
    "▶  RENDU PAR DÉFAUT : RASTERISATION HQ (TAA · SSAO · OMBRES · BLOOM)",
    "▶  RAY TRACING TEMPS RÉEL SOLARI (ReSTIR · GI · OMBRES) : TOUCHE F1",
    "▶  ASSETS : 53 MODÈLES 3D GÉNÉRÉS SOUS BLENDER 5.2 · 21 TEXTURES · 18 SONS WAV",
    "▶  NIVEAU : 215 M · 4 SECTEURS · 5 ARMES · 13 SOLDATS · 6 TOURELLES · 13 DRONES",
    "▶  BOSS : MÉCHA MARAIS-9 · 90 PV · 2 PHASES · RENFORTS · 10 000 POINTS",
    "▶  100 % PROCÉDURAL · AUCUN ASSET EXTERNE · 3 VIES · CHECKPOINTS · 0 SAVE",
    "▶  CRACKTRO : HOMMAGE AMICAL À LA SCÈNE DÉMO — RAZOR 1911 · CORE · FAIRLIGHT",
    "▶  APPUYEZ SUR ÉCHAP · ENTRÉE · ESPACE (OU F2) POUR REVENIR AU MENU",
];

/// Écran « About » : cracktro de présentation façon Razor / CORE / Fairlight —
/// champ d'étoiles pseudo-3D, barres raster arc-en-ciel, logo rebondissant, diapositives de crédits,
/// et zone de scrolling avec deux lignes de texte **sinusoïdales** (lettre par lettre, police monospace)
/// qui ondulent et défilent vers la gauche devant un **starfield horizontal** (traînées lumineuses en 3 couches).
/// S'y ajoutent un fond **plasma** (shader UI), des **vectorballs** (cube et tore de boules 3D) et un logo
/// **CORE** texturé qui rebondit sur les bords.
pub fn enter_cracktro(
    mut commands: Commands,
    window: Single<&Window>,
    asset_server: Res<AssetServer>,
    mut plasma_mats: ResMut<Assets<PlasmaMaterial>>,
) {
    let win_w = window.width().max(640.0);
    let win_h = window.height().max(360.0);
    let root = commands
        .spawn((
            CracktroRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.008, 0.008, 0.022)),
        ))
        .id();

    // ---- plasma plein écran (fond animé par shader UI)
    commands.spawn((
        ChildOf(root),
        MaterialNode(plasma_mats.add(PlasmaMaterial { params: Vec4::new(0.0, win_w / win_h, 0.0, 0.0) })),
        ZIndex(-3000),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
    ));

    // ---- champ d'étoiles (pseudo-3D, jaillissent du centre)
    let mut seed: u32 = 0x5EED_C0DE;
    let mut next_rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed & 0x00FF_FFFF) as f32 / 0x0100_0000 as f32
    };
    for _ in 0..90 {
        let x = next_rnd() * 2.0 - 1.0;
        let y = next_rnd() * 2.0 - 1.0;
        let z = 0.06 + next_rnd() * 0.94;
        let speed = 0.22 + next_rnd() * 0.5;
        commands.spawn((
            ChildOf(root),
            Star { x, y, z, speed },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: px(2),
                height: px(2),
                ..default()
            },
            BackgroundColor(Color::srgba(0.85, 0.92, 1.0, 0.8)),
        ));
    }

    // ---- barres raster latérales (deux colonnes de barres arc-en-ciel animées)
    for col in 0..2 {
        let mut col_node = Node {
            position_type: PositionType::Absolute,
            top: percent(15),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        };
        if col == 0 {
            col_node.left = px(18);
            col_node.align_items = AlignItems::FlexStart;
        } else {
            col_node.right = px(18);
            col_node.align_items = AlignItems::FlexEnd;
        }
        let col_e = commands.spawn((ChildOf(root), col_node)).id();
        for idx in 0..20 {
            commands.spawn((
                ChildOf(col_e),
                RasterBar { col, idx },
                Node {
                    width: px(120),
                    height: px(11),
                    ..default()
                },
                BackgroundColor(hsv_to_color(idx as f32 * 0.035, 0.95, 1.0)),
            ));
        }
    }

    // ---- logo « CORE » texturé (assets/textures/logo_core.png) qui rebondit sur les bords
    let lh = (win_h * 0.105).clamp(56.0, 130.0);
    let lw = lh * (560.0 / 210.0);
    let lx0 = win_w * 0.58;
    let ly0 = win_h * 0.16;
    let spd = win_h / 720.0;
    commands.spawn((
        ChildOf(root),
        CoreLogo { x: lx0, y: ly0, vx: 88.0 * spd, vy: 64.0 * spd, w: lw, h: lh },
        Node {
            position_type: PositionType::Absolute,
            left: px(lx0),
            top: px(ly0),
            width: px(lw),
            height: px(lh),
            ..default()
        },
        ImageNode::new(asset_server.load("textures/logo_core.png")),
    ));

    // ---- vectorballs : cube 3×3×3 (27 boules) à gauche + tore 5 lobes (44 boules) à droite
    let ball_img: Handle<Image> = asset_server.load("textures/ball.png");
    for group in 0..2u8 {
        let count = if group == 0 { 27 } else { 44 };
        for idx in 0..count {
            let (bx, by, bz) = if group == 0 {
                let i = idx as i32;
                (
                    ((i % 3) as f32 - 1.0) * 1.55,
                    (((i / 3) % 3) as f32 - 1.0) * 1.55,
                    ((i / 9) as f32 - 1.0) * 1.55,
                )
            } else {
                let a = idx as f32 / count as f32 * std::f32::consts::TAU;
                let rr = 2.15 + 0.85 * (a * 5.0).cos();
                (rr * a.cos() * 0.72, 0.85 * (a * 5.0).sin() * 1.0, rr * a.sin() * 0.72)
            };
            commands.spawn((
                ChildOf(root),
                VectorBall { group, idx, x: bx, y: by, z: bz },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(8),
                    height: px(8),
                    ..default()
                },
                ImageNode::new(ball_img.clone()),
                ZIndex(-2000),
            ));
        }
    }

    // ---- bandeau haut
    commands.spawn((
        ChildOf(root),
        Node {
            position_type: PositionType::Absolute,
            top: px(10),
            left: px(0),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![label_center(
            "◆ ◆ ◆  G R Y Z O R   3 D   ·   C R A C K T R O   P R É S E N T A T I O N  ◆ ◆ ◆",
            21.0,
            Color::srgba(1.0, 0.82, 0.45, 0.9)
        )],
    ));

    // ---- logo qui rebondit
    commands.spawn((
        ChildOf(root),
        LogoBob,
        Node {
            position_type: PositionType::Absolute,
            top: percent(6),
            left: px(0),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(0),
            ..default()
        },
        children![
            (
                CracktroLogo,
                Text::new("GRYZOR"),
                TextFont {
                    font: ui_font().into(),
                    font_size: FontSize::Px(160.0),
                    ..default()
                },
                TextColor(GOLD),
                TextLayout::justify(Justify::Center),
                TextShadow {
                    offset: Vec2::new(6.0, 7.0),
                    color: Color::srgba(0.9, 0.25, 0.05, 0.65),
                },
            ),
            label_center("— 3 D —   J U N G L E   S T R I K E", 44.0, CYAN),
            label_center("présente par les studios de la jungle · une production 100 % Rust", 20.0, Color::srgba(1.0, 0.95, 0.86, 0.75)),
        ],
    ));

    // ---- diapositives (crédits / fonctionnalités) + invite
    commands.spawn((
        ChildOf(root),
        Node {
            position_type: PositionType::Absolute,
            top: percent(44),
            left: px(0),
            width: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(9),
            ..default()
        },
        children![
            (
                CracktroSlide,
                Text::new(""),
                TextFont {
                    font: ui_font().into(),
                    font_size: FontSize::Px(24.0),
                    ..default()
                },
                TextColor(GOLD),
                TextLayout::justify(Justify::Center),
                TextShadow {
                    offset: Vec2::new(2.0, 3.0),
                    color: Color::srgba(0.0, 0.0, 0.0, 0.85),
                },
            ),
            label_center("100 % RUST  ·  100 % PROCÉDURAL  ·  0 ASSET EXTERNE  ·  0 LICENCE À PAYER", 22.0, Color::srgba(0.72, 0.95, 1.0, 0.9)),
            label_center("CODE · GRAPHISMES · TEXTURES · MUSIQUE · BRUITAGES : GÉNÉRÉS PAR SCRIPT", 20.0, Color::srgba(1.0, 0.95, 0.86, 0.7)),
            (
                CracktroPrompt,
                label_center("★  APPUYEZ SUR ÉCHAP / ENTRÉE POUR REVENIR AU MENU  ★", 24.0, Color::srgb(1.0, 0.93, 0.62)),
            ),
        ],
    ));

    // ---- zone de scrolling sinusoïdal (starfield horizontal derrière le texte)
    let zone = commands
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(18),
                left: px(0),
                width: percent(100),
                height: percent(ZONE_PCT * 100.0),
                overflow: Overflow::clip(),
                border: UiRect::vertical(px(2)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.55, 0.92, 1.0, 0.45)),
            BackgroundColor(Color::srgba(0.0, 0.01, 0.035, 0.30)),
        ))
        .id();

    // starfield horizontal derrière les textes : traînées lumineuses qui filent vers la gauche
    // (3 couches de profondeur : lointaine lente et discrète, proche rapide et longue)
    let mut hseed: u32 = 0xC0FF_EE11;
    let mut hrnd = || {
        hseed ^= hseed << 13;
        hseed ^= hseed >> 17;
        hseed ^= hseed << 5;
        (hseed & 0x00FF_FFFF) as f32 / 0x0100_0000 as f32
    };
    for layer in 0..3u8 {
        let count = match layer {
            0 => 40,
            1 => 32,
            _ => 24,
        };
        for _ in 0..count {
            let t01 = hrnd();
            let (speed, len) = match layer {
                0 => (22.0 + t01 * 34.0, 5.0 + hrnd() * 6.0),
                1 => (60.0 + t01 * 55.0, 10.0 + hrnd() * 13.0),
                _ => (120.0 + t01 * 110.0, 19.0 + hrnd() * 26.0),
            };
            let x = hrnd() * (win_w + 160.0) - 40.0;
            let y = 0.05 + hrnd() * 0.90;
            let phase = hrnd() * 6.28;
            let height = match layer { 0 => 2.0, 1 => 2.5, _ => 3.5 };
            commands.spawn((
                ChildOf(zone),
                HStar { x, y, speed, len, layer, phase },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x),
                    top: px(0),
                    width: px(len),
                    height: px(height),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.85, 0.92, 1.0, 0.6)),
            ));
        }
    }

    // deux lignes de texte sinusoïdal, une entité UI par caractère (police monospace → pas constant)
    let nslots = (win_w / SINE_SPACING).ceil() as usize + 3;
    for line in 0..2 {
        for slot in 0..nslots {
            commands.spawn((
                ChildOf(zone),
                SineChar { line, slot, last_idx: usize::MAX },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    ..default()
                },
                Text::new(" "),
                TextFont {
                    font: ui_font_mono().into(),
                    font_size: FontSize::Px(SINE_FONT),
                    ..default()
                },
                TextColor(GOLD),
                TextShadow {
                    offset: Vec2::new(2.0, 2.5),
                    color: Color::srgba(0.0, 0.0, 0.0, 0.95),
                },
            ));
        }
    }
}

pub fn exit_cracktro(mut commands: Commands, root: Query<Entity, With<CracktroRoot>>) {
    for e in &root {
        commands.entity(e).despawn();
    }
}

/// Anime la cracktro : étoiles, barres raster, logo, diapositives,
/// sine scrollers (lettres suivant une sinusoïde, défilant vers la gauche) et invite clignotante.
#[allow(clippy::too_many_arguments)]
pub fn cracktro_anim(
    time: Res<Time<Real>>,
    window: Single<&Window>,
    mut plasma_mats: ResMut<Assets<PlasmaMaterial>>,
    plasma_q: Query<&MaterialNode<PlasmaMaterial>>,
    mut stars: Query<
        (&mut Star, &mut Node, &mut BackgroundColor),
        (Without<RasterBar>, Without<LogoBob>, Without<SineChar>, Without<HStar>, Without<CoreLogo>, Without<VectorBall>),
    >,
    mut bars: Query<
        (&RasterBar, &mut Node, &mut BackgroundColor),
        (Without<Star>, Without<LogoBob>, Without<SineChar>, Without<HStar>, Without<CoreLogo>, Without<VectorBall>),
    >,
    mut hstars: Query<
        (&mut HStar, &mut Node, &mut BackgroundColor),
        (Without<Star>, Without<RasterBar>, Without<LogoBob>, Without<SineChar>, Without<CoreLogo>, Without<VectorBall>),
    >,
    mut core_logo: Query<
        (&mut CoreLogo, &mut Node),
        (Without<Star>, Without<RasterBar>, Without<SineChar>, Without<HStar>, Without<LogoBob>, Without<VectorBall>),
    >,
    mut vectorballs: Query<
        (&mut VectorBall, &mut Node, &mut ImageNode, &mut ZIndex),
        (Without<Star>, Without<RasterBar>, Without<SineChar>, Without<HStar>, Without<LogoBob>, Without<CoreLogo>),
    >,
    mut logo_bob: Query<&mut Node, (With<LogoBob>, Without<Star>, Without<RasterBar>, Without<SineChar>, Without<HStar>, Without<CoreLogo>, Without<VectorBall>)>,
    mut logo_color: Query<&mut TextColor, (With<CracktroLogo>, Without<CracktroSlide>, Without<CracktroPrompt>, Without<SineChar>)>,
    mut slides: Query<(&mut Text, &mut TextColor), (With<CracktroSlide>, Without<CracktroPrompt>, Without<CracktroLogo>, Without<SineChar>)>,
    mut prompt: Query<&mut TextColor, (With<CracktroPrompt>, Without<CracktroSlide>, Without<CracktroLogo>, Without<SineChar>)>,
    mut sine_chars: Query<
        (&mut SineChar, &mut Node, &mut Text, &mut TextColor),
        (Without<CracktroLogo>, Without<CracktroSlide>, Without<CracktroPrompt>, Without<Star>, Without<RasterBar>, Without<LogoBob>, Without<HStar>, Without<CoreLogo>, Without<VectorBall>),
    >,
    mut slide_idx: Local<usize>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.1);
    let w = window.width();
    let h = window.height();

    // ---- étoiles
    for (mut star, mut node, mut bg) in &mut stars {
        star.z -= dt * star.speed;
        if star.z <= 0.07 {
            star.z += 0.95 + fx_rnd() * 0.15;
            star.x = fx_rnd() * 2.0 - 1.0;
            star.y = fx_rnd() * 2.0 - 1.0;
        }
        let k = 1.0 / star.z;
        let sx = w * 0.5 + star.x * w * 0.52 * k;
        let sy = h * 0.5 + star.y * h * 0.52 * k;
        node.left = px(sx);
        node.top = px(sy);
        let s = (2.2 * k).clamp(1.0, 9.0);
        node.width = px(s);
        node.height = px(s);
        let tw = 0.5 + 0.5 * (t * 5.0 + star.x * 17.0 + star.y * 9.0).sin();
        let a = ((1.0 - star.z) * 0.9 + 0.1).clamp(0.0, 1.0);
        bg.0 = Color::srgba(0.80 + 0.20 * tw, 0.86 + 0.14 * (1.0 - tw), 1.0, a);
    }

    // ---- barres raster latérales arc-en-ciel
    for (bar, mut node, mut bg) in &mut bars {
        let i = bar.idx as f32;
        let side = bar.col as f32;
        let wave = (t * 2.1 + i * 0.44 + side * 2.2).sin() * 0.5 + 0.5;
        let width = 70.0 + 150.0 * wave + 28.0 * (t * 6.0 + i * 0.9 + side * 1.3).sin();
        node.width = px(width.clamp(36.0, 300.0));
        let hue = (t * 0.14 + i * 0.032 + side * 0.42).rem_euclid(1.0);
        bg.0 = hsv_to_color(hue, 0.92, 1.0);
    }

    // ---- plasma : avance le temps et le ratio dans le matériau UI
    let aspect = w / h.max(1.0);
    if let Ok(node) = plasma_q.single() {
        if let Some(mut mat) = plasma_mats.get_mut(&node.0) {
            mat.params = Vec4::new(t, aspect, 0.0, 0.0);
        }
    }

    // ---- logo « CORE » : rebondit sur les bords de l'écran (style logo qui rebondit)
    for (mut logo, mut node) in &mut core_logo {
        logo.x += logo.vx * dt;
        logo.y += logo.vy * dt;
        let max_x = (w - logo.w - 8.0).max(8.0);
        let max_y = (h - logo.h - 8.0).max(8.0);
        if logo.x < 8.0 {
            logo.x = 8.0;
            logo.vx = logo.vx.abs();
        } else if logo.x > max_x {
            logo.x = max_x;
            logo.vx = -logo.vx.abs();
        }
        if logo.y < 8.0 {
            logo.y = 8.0;
            logo.vy = logo.vy.abs();
        } else if logo.y > max_y {
            logo.y = max_y;
            logo.vy = -logo.vy.abs();
        }
        let pulse = 1.0 + 0.035 * (t * 3.2).sin();
        let ww = logo.w * pulse;
        let hh = logo.h * pulse;
        node.left = px(logo.x + (logo.w - ww) * 0.5);
        node.top = px(logo.y + (logo.h - hh) * 0.5);
        node.width = px(ww);
        node.height = px(hh);
    }

    // ---- vectorballs : deux objets 3D de boules qui tournent et rebondissent (gauche : cube, droite : tore)
    let radius_px = 0.078 * w.min(h);
    for (ball, mut node, mut img, mut z) in &mut vectorballs {
        let g = ball.group as f32;
        let (cx, cy) = if ball.group == 0 {
            (w * 0.105, h * 0.615)
        } else {
            (w * 0.895, h * 0.615)
        };
        let bounce = -(t * 2.1 + g * 1.9).sin().abs() * radius_px * 0.30;
        // rotation Y puis X
        let (sa, ca) = (t * (0.9 + 0.3 * g)).sin_cos();
        let x1 = ball.x * ca + ball.z * sa;
        let z1 = -ball.x * sa + ball.z * ca;
        let ang_x = (t * 0.7).sin() * 0.55 + t * 0.42 + g * 1.3;
        let (sb, cb) = ang_x.sin_cos();
        let y2 = ball.y * cb - z1 * sb;
        let z2 = ball.y * sb + z1 * cb;
        let persp = 1.0 / (4.2 - z2 * 0.95);
        let k = radius_px * persp * 2.00;
        let sx = cx + x1 * k;
        let sy = cy + bounce - y2 * k;
        let base = if ball.group == 0 { 0.30 } else { 0.27 };
        let size = (radius_px * base * persp * 2.6).clamp(4.0, 34.0);
        node.left = px(sx - size * 0.5);
        node.top = px(sy - size * 0.5);
        node.width = px(size);
        node.height = px(size);
        let depth = ((persp - 0.155) / 0.42).clamp(0.0, 1.0);
        let hue = (t * 0.24 + ball.idx as f32 * 0.055 + g * 0.5).rem_euclid(1.0);
        let c = hsv_to_color(hue, 0.82, 1.0).to_srgba();
        let sh = 0.62 + 0.38 * depth;
        img.color = Color::srgba(c.red * sh, c.green * sh, c.blue * sh, 0.95);
        // tri de profondeur relatif aux autres boules, mais toujours sous les textes (ZIndex < 0)
        z.0 = -2500 + (persp * 2000.0) as i32;
    }

    // ---- logo : rebond + couleur pulsée
    if let Ok(mut node) = logo_bob.single_mut() {
        node.top = px(h * 0.04 + (t * 2.6).sin() * 10.0);
    }
    if let Ok(mut col) = logo_color.single_mut() {
        col.0 = hsv_to_color(0.105 + 0.045 * (t * 2.4).sin(), 0.55, 1.0);
    }

    // ---- diapositives (rotation toutes les 2,6 s avec fondu)
    let idx = ((t / 2.6) as usize) % CRACKTRO_SLIDES.len();
    let phase = (t % 2.6) / 2.6;
    let alpha = ((phase / 0.12).min(1.0) * ((1.0 - phase) / 0.18).clamp(0.0, 1.0)).clamp(0.0, 1.0);
    if let Ok((mut text, mut col)) = slides.single_mut() {
        if *slide_idx != idx {
            *slide_idx = idx;
            **text = CRACKTRO_SLIDES[idx].to_string();
        }
        let base = match idx % 5 {
            0 => Color::srgb(1.0, 0.85, 0.45),
            1 => Color::srgb(0.55, 0.93, 1.0),
            2 => Color::srgb(1.0, 0.96, 0.86),
            3 => Color::srgb(1.0, 0.62, 0.38),
            _ => Color::srgb(0.62, 1.0, 0.68),
        };
        col.0 = base.with_alpha(alpha.max(0.15));
    }

    // ---- starfield horizontal de la zone de scrolling (traînées filant vers la gauche)
    let zh0 = (h * ZONE_PCT).max(80.0);
    for (mut hs, mut node, mut bg) in &mut hstars {
        hs.x -= hs.speed * dt;
        if hs.x + hs.len < 0.0 {
            hs.x += w + hs.len + 36.0;
            hs.y = 0.05 + fx_rnd() * 0.90;
            hs.phase = fx_rnd() * 6.28;
        }
        let height = match hs.layer { 0 => 2.0, 1 => 2.5, _ => 3.5 };
        node.left = px(hs.x);
        node.top = px(hs.y * zh0 - height * 0.5);
        node.width = px(hs.len);
        node.height = px(height);
        let tw = 0.72 + 0.28 * (t * (2.2 + hs.layer as f32 * 1.3) + hs.phase).sin();
        let a = ((0.36 + 0.24 * hs.layer as f32) * tw + 0.14).clamp(0.12, 0.97);
        let col = match hs.layer {
            0 => Color::srgba(0.70, 0.82, 1.0, a),
            1 => Color::srgba(0.86, 0.95, 1.0, a),
            _ => Color::srgba(1.0, 0.94, 0.86, a),
        };
        bg.0 = col;
    }

    // ---- sine scrollers : chaque lettre ondule sur une sinusoïde et défile vers la gauche
    let zh = (h * ZONE_PCT).max(80.0);
    for (mut sc, mut node, mut text, mut color) in &mut sine_chars {
        let chars = if sc.line == 0 { SINE_LINE1 } else { SINE_LINE2 };
        let msg: Vec<char> = chars.chars().collect();
        let len = msg.len();
        let (speed, amp, base_y, freq, phase_line, hue_line) = if sc.line == 0 {
            (128.0f32, 25.0f32, zh * 0.30, 4.2f32, 0.0f32, 0.0f32)
        } else {
            (92.0f32, 21.0f32, zh * 0.72, 3.6f32, 2.1f32, 0.5f32)
        };
        let amp = amp.min(zh * 0.16);
        let scroll = t * speed;
        let base = (scroll / SINE_SPACING) as usize;
        let frac = scroll - base as f32 * SINE_SPACING;
        let i = sc.slot;
        let ci = (base + i) % len;
        // défilement vers la gauche, sans à-coup (la case récupère le glyphe voisin toutes les 18 px)
        let x = -SINE_SPACING + (i as f32) * SINE_SPACING - frac;
        let wave_phase = (i as f32) * 0.44 - (frac / SINE_SPACING) * 0.44 + t * freq + phase_line;
        let y = base_y + amp * wave_phase.sin() - SINE_FONT * 0.5;
        node.left = px(x);
        node.top = px(y);
        if sc.last_idx != ci {
            sc.last_idx = ci;
            let ch = msg[ci];
            if ch == ' ' {
                **text = String::new();
            } else {
                let mut b = [0u8; 4];
                **text = ch.encode_utf8(&mut b).to_string();
            }
        }
        // couleur arc-en-ciel qui glisse le long de la vague (lisible grâce à l'ombre portée)
        let hue = (t * 0.26 + (i as f32) * 0.036 - (frac / SINE_SPACING) * 0.036 + hue_line).rem_euclid(1.0);
        color.0 = hsv_to_color(hue, 0.50, 1.0);
    }

    // ---- invite clignotante
    if let Ok(mut col) = prompt.single_mut() {
        let a = 0.35 + 0.65 * ((t * 5.0).sin() * 0.5 + 0.5);
        col.0 = Color::srgba(1.0, 0.93, 0.62, a);
    }
}

fn fx_rnd() -> f32 {
    crate::fx::rnd()
}
