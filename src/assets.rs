//! Chargement des assets (modèles Blender, textures, audio) et composants d'effets.
use bevy::{
    audio::AudioSource,
    mesh::Indices,
    prelude::*,
    solari::prelude::RaytracingMesh3d,
    world_serialization::{WorldAsset, WorldInstanceReady},
};
use std::collections::HashMap;
use std::sync::OnceLock;

static UI_FONT: OnceLock<Handle<Font>> = OnceLock::new();
static UI_FONT_MONO: OnceLock<Handle<Font>> = OnceLock::new();

/// Police UI (DejaVu Sans Bold, supporte les accents français et symboles).
pub fn ui_font() -> Handle<Font> {
    UI_FONT.get().cloned().unwrap_or_default()
}

/// Police monospace (DejaVu Sans Mono Bold) pour les sine scrollers de la cracktro.
pub fn ui_font_mono() -> Handle<Font> {
    UI_FONT_MONO.get().cloned().unwrap_or_default()
}

pub fn ui_font_ready() -> bool {
    UI_FONT.get().is_some() && UI_FONT_MONO.get().is_some()
}

pub const MODEL_NAMES: &[&str] = &[
    // héros
    "hero_torso", "hero_head", "hero_arm", "hero_leg", "hero_rifle",
    // soldat
    "soldier_torso", "soldier_head", "soldier_arm", "soldier_leg",
    // machines
    "turret_base", "turret_gun", "drone_body", "drone_rotor", "boss_body", "boss_cannon", "boss_arm", "boss_leg", "pod",
    "token_M", "token_S", "token_L", "token_R",
    // décor
    "ground_block_a", "ground_block_b", "ground_edge", "platform_a", "platform_b", "bridge_segment",
    "palm_a", "palm_b", "fern", "bush", "rock_a", "rock_b", "log", "ruin_column", "ruin_arch", "temple_wall",
    "gate_tower", "totem", "statue", "crate", "barrel", "barrier", "lantern",
    "cliff_a", "cliff_b", "giant_tree_a", "giant_tree_b", "canopy_fg", "vine_hang", "leaf_fg", "waterfall_rock",
];

#[derive(Resource)]
pub struct GameAssets {
    pub models: HashMap<&'static str, Handle<WorldAsset>>,
}

impl GameAssets {
    pub fn m(&self, key: &str) -> Handle<WorldAsset> {
        self.models
            .get(key)
            .unwrap_or_else(|| panic!("modèle inconnu: {key}"))
            .clone()
    }
}

#[derive(Resource)]
pub struct AudioAssets {
    pub music: Handle<AudioSource>,
    pub sfx: HashMap<&'static str, Handle<AudioSource>>,
}

impl AudioAssets {
    pub fn s(&self, key: &str) -> Option<Handle<AudioSource>> {
        self.sfx.get(key).cloned()
    }
}

#[derive(Resource)]
pub struct RtCapable(pub bool);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FxColor {
    Orange,
    Yellow,
    Red,
    Cyan,
    White,
    Green,
    Blue,
    Smoke,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BulletMat {
    Rifle,
    Machine,
    Spread,
    Laser,
    Rapid,
    Enemy,
    Boss,
    Pickup,
}

#[derive(Resource)]
pub struct FxAssets {
    pub rt: bool,
    pub quad: Handle<Mesh>,
    pub glow: HashMap<FxColor, Handle<StandardMaterial>>,
    pub bullet_mesh: Handle<Mesh>,
    pub bullets: HashMap<BulletMat, Handle<StandardMaterial>>,
}

impl FxAssets {
    pub fn glow_mat(&self, c: FxColor) -> Handle<StandardMaterial> {
        self.glow[&c].clone()
    }
}

pub fn load_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    render_device: Option<Res<bevy::render::renderer::RenderDevice>>,
    cli: Res<crate::Cli>,
    mut game: ResMut<crate::Game>,
) {
    let _ = UI_FONT.set(asset_server.load("fonts/DejaVuSans-Bold.ttf"));
    let _ = UI_FONT_MONO.set(asset_server.load("fonts/DejaVuSansMono-Bold.ttf"));
    let mut models = HashMap::new();
    for name in MODEL_NAMES {
        let handle: Handle<WorldAsset> =
            asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{name}.glb")));
        models.insert(*name, handle);
    }
    commands.insert_resource(GameAssets { models });

    let mut sfx = HashMap::new();
    for name in [
        "shoot_rifle", "shoot_spread", "shoot_laser", "enemy_shoot", "jump", "hit", "explosion", "enemy_die",
        "powerup", "pod", "player_die", "boss_alarm", "boss_hit", "boss_die", "victory", "game_over", "bonus",
    ] {
        sfx.insert(name, asset_server.load(format!("audio/{name}.wav")));
    }
    commands.insert_resource(AudioAssets {
        music: asset_server.load("audio/music_jungle.wav"),
        sfx,
    });

    // Détection du support ray tracing (Vulkan ray query + bindings)
    let rt_supported = match &render_device {
        Some(dev) => dev
            .features()
            .contains(bevy::solari::prelude::SolariPlugins::required_wgpu_features()),
        None => false,
    };
    let rt_enabled = match cli.mode {
        crate::ModeArg::Rt => rt_supported,
        crate::ModeArg::Raster => false,
        crate::ModeArg::Auto => rt_supported,
    };
    if cli.mode == crate::ModeArg::Rt && !rt_supported {
        warn!("Ray tracing demandé mais non supporté par ce GPU/pilote : bascule en rasterisation.");
    }
    info!("RAY TRACING: support={rt_supported} actif={rt_enabled}");
    commands.insert_resource(RtCapable(rt_supported));
    commands.insert_resource(crate::render::RenderModeState {
        rt: rt_enabled,
        initialized: false,
    });
    game.rt_supported = rt_supported;
    game.rt_enabled = rt_enabled;
    game.autoplay = cli.autoplay;
    game.god = cli.god;

    // ---- effets (sprites de particules, balles)
    let quad = meshes.add(quad_mesh());
    let glow_tex: Handle<Image> = asset_server.load("textures/glow.png");
    let smoke_tex: Handle<Image> = asset_server.load("textures/smoke.png");
    let _ = &mut images;
    let mut glow = HashMap::new();
    let specs = [
        (FxColor::Orange, LinearRgba::rgb(1900.0, 700.0, 130.0), false),
        (FxColor::Yellow, LinearRgba::rgb(1900.0, 1000.0, 190.0), false),
        (FxColor::Red, LinearRgba::rgb(2000.0, 240.0, 90.0), false),
        (FxColor::Cyan, LinearRgba::rgb(220.0, 1200.0, 2000.0), false),
        (FxColor::White, LinearRgba::rgb(1700.0, 1500.0, 1250.0), false),
        (FxColor::Green, LinearRgba::rgb(600.0, 1900.0, 280.0), false),
        (FxColor::Blue, LinearRgba::rgb(300.0, 700.0, 2000.0), false),
        (FxColor::Smoke, LinearRgba::rgb(520.0, 470.0, 420.0), true),
    ];
    for (c, color, smoke) in specs {
        let tex = if smoke { smoke_tex.clone() } else { glow_tex.clone() };
        let m = materials.add(StandardMaterial {
            base_color: Color::linear_rgba(color.red, color.green, color.blue, if smoke { 0.55 } else { 1.0 }),
            base_color_texture: Some(tex),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            perceptual_roughness: 1.0,
            ..default()
        });
        glow.insert(c, m);
    }

    let bullet_mesh = meshes.add(
        Cuboid::new(0.11, 0.11, 0.62)
            .mesh()
            .build()
            .with_generated_tangents()
            .unwrap_or_else(|_| Cuboid::new(0.11, 0.11, 0.62).mesh().build()),
    );
    let mut bullets = HashMap::new();
    let bspecs = [
        (BulletMat::Rifle, LinearRgba::rgb(3200.0, 1850.0, 380.0)),
        (BulletMat::Machine, LinearRgba::rgb(3700.0, 1500.0, 260.0)),
        (BulletMat::Spread, LinearRgba::rgb(3700.0, 760.0, 130.0)),
        (BulletMat::Laser, LinearRgba::rgb(260.0, 2200.0, 3700.0)),
        (BulletMat::Rapid, LinearRgba::rgb(1500.0, 3700.0, 380.0)),
        (BulletMat::Enemy, LinearRgba::rgb(3900.0, 380.0, 130.0)),
        (BulletMat::Boss, LinearRgba::rgb(4200.0, 1150.0, 130.0)),
        (BulletMat::Pickup, LinearRgba::rgb(3700.0, 3000.0, 760.0)),
    ];
    for (k, e) in bspecs {
        let m = materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.06, 0.05),
            emissive: e,
            perceptual_roughness: 0.35,
            ..default()
        });
        bullets.insert(k, m);
    }
    commands.insert_resource(FxAssets {
        rt: rt_supported,
        quad,
        glow,
        bullet_mesh,
        bullets,
    });
}

fn quad_mesh() -> Mesh {
    // Quad dans le plan XY, centré, UV standard (haut = v 0)
    let positions = vec![
        [-0.5, -0.5, 0.0],
        [0.5, -0.5, 0.0],
        [0.5, 0.5, 0.0],
        [-0.5, 0.5, 0.0],
    ];
    let uvs = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let normals = vec![[0.0, 0.0, 1.0]; 4];
    let indices = vec![0u32, 1, 2, 0, 2, 3];
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Fait apparaître un modèle GLB (scène) avec transformation, parent optionnel, et observe son chargement
/// pour l'enregistrer auprès du ray tracing si le GPU le supporte.
pub fn spawn_glb(
    commands: &mut Commands,
    assets: &GameAssets,
    key: &str,
    tf: Transform,
    parent: Option<Entity>,
    name: &'static str,
) -> Entity {
    let mut e = commands.spawn((
        tf,
        Visibility::default(),
        Name::new(name),
        WorldAssetRoot(assets.m(key)),
    ));
    if let Some(p) = parent {
        e.insert(ChildOf(p));
    }
    let id = e.id();
    e.observe(on_scene_ready);
    id
}

/// Observateur : quand une scène GLB est instanciée, ajoute RaytracingMesh3d aux maillages
/// et s'assure que les tangentes/UV/index sont compatibles Solari.
pub fn on_scene_ready(
    scene_ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    mesh_query: Query<&Mesh3d>,
    rt: Option<Res<RtCapable>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    if !rt.map(|r| r.0).unwrap_or(false) {
        return;
    }
    let mut stack: Vec<Entity> = Vec::new();
    if let Ok(ch) = children.get(scene_ready.entity) {
        stack.extend(ch.iter());
    }
    let descendants = children.iter_descendants(scene_ready.entity);
    let mut targets: Vec<Entity> = descendants.collect();
    targets.extend(stack);
    for descendant in targets {
        if let Ok(Mesh3d(handle)) = mesh_query.get(descendant) {
            if let Some(mut mesh) = meshes.get_mut(handle) {
                if !mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT) {
                    let _ = mesh.generate_tangents();
                }
                if !mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0) {
                    let n = mesh.count_vertices();
                    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; n]);
                }
                if mesh.contains_attribute(Mesh::ATTRIBUTE_UV_1) {
                    mesh.remove_attribute(Mesh::ATTRIBUTE_UV_1);
                }
                if let Some(indices) = mesh.indices_mut() {
                    if let Indices::U16(_) = indices {
                        *indices = Indices::U32(indices.iter().map(|i| i as u32).collect());
                    }
                }
            }
            commands.entity(descendant).insert(RaytracingMesh3d(handle.clone()));
        }
    }
}
