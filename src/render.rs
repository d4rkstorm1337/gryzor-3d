//! Rendu : caméra, éclairage, ciel, eau, post-traitement, modes RT (Solari) / raster.
use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::{CameraMainTextureUsages, Exposure, Hdr, RenderTarget},
    core_pipeline::tonemapping::Tonemapping,
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    math::Affine2,
    pbr::{DefaultOpaqueRendererMethod, ScreenSpaceAmbientOcclusion, ScreenSpaceReflections},
    post_process::bloom::{Bloom, BloomCompositeMode},
    prelude::*,
    render::render_resource::TextureUsages,
    solari::prelude::SolariLighting,
};

use crate::assets::{FxAssets, FxColor};
use crate::{Cli, Game, GameState};

#[derive(Resource)]
pub struct RenderModeState {
    pub rt: bool,
    pub initialized: bool,
}

#[derive(Component)]
pub struct GameCamera;

#[derive(Resource, Default)]
pub struct OffscreenTarget(pub Option<Handle<Image>>);

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct SkyQuad;

#[derive(Resource)]
pub struct CamRig {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub look_y: f32,
    pub title_t: f32,
    pub shake_t: f32,
    pub snap: bool,
}impl Default for CamRig {
    fn default() -> Self {
        Self {
            x: 10.4,
            y: 4.6,
            z: 12.4,
            look_y: 3.25,
            title_t: 0.0,
            shake_t: 0.0,
            snap: true,
        }
    }
}

#[derive(Resource)]
pub struct WaterHandles {
    pub water_mat: Handle<StandardMaterial>,
    pub waterfall_mat: Handle<StandardMaterial>,
    pub sky_mat: Handle<StandardMaterial>,
    pub ridge_far_mat: Handle<StandardMaterial>,
    pub ridge_near_mat: Handle<StandardMaterial>,
}

fn ridge_mesh(x0: f32, x1: f32, step: f32, base_y: f32, f: impl Fn(f32) -> f32) -> Mesh {
    let n = ((x1 - x0) / step).ceil() as usize;
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity((n + 1) * 2);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity((n + 1) * 2);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity((n + 1) * 2);
    let mut indices: Vec<u32> = Vec::with_capacity(n * 6);
    for i in 0..=n {
        let x = x0 + i as f32 * step;
        let h = f(x).max(1.0);
        positions.push([x, base_y, 0.0]);
        positions.push([x, base_y + h, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([0.0, 0.0]);
        uvs.push([0.0, 1.0]);
        if i < n {
            let b = (i * 2) as u32;
            indices.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
        }
    }
    let mut m = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    m.insert_indices(bevy::mesh::Indices::U32(indices));
    m
}

pub fn setup_render(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    cli: Res<Cli>,
    game: Res<Game>,
) {
    // Cible de rendu : fenêtre, ou texture hors-écran (benchmark 4K/8K indépendant de la taille d'écran).
    let offscreen_handle = cli.offscreen.map(|(w, h)| {
        let mut img = Image::new_target_texture(w, h, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, None);
        img.texture_descriptor.usage |= TextureUsages::COPY_SRC | TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
        images.add(img)
    });
    commands.insert_resource(OffscreenTarget(offscreen_handle.clone()));
    let camera_target = offscreen_handle.clone().map(|h| RenderTarget::Image(h.into()));
    let env = EnvironmentMapLight::hemispherical_gradient(
        &mut images,
        Color::srgb(0.20, 0.44, 0.80),
        Color::srgb(0.72, 0.74, 0.70),
        Color::srgb(0.10, 0.12, 0.09),
    )
    .with_intensity(if game.rt_enabled { 2300.0 } else { 360.0 });

    // Soleil rasant doré venant de la droite/face (heure dorée dans la jungle)
    let sun_rot = Quat::from_euler(EulerRot::YXZ, 0.70, -0.86, 0.0);
    commands.spawn((
        SunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.88, 0.72),
            illuminance: 95_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(sun_rot),
        CascadeShadowConfigBuilder {
            num_cascades: 3,
            minimum_distance: 0.1,
            maximum_distance: 70.0,
            first_cascade_far_bound: 14.0,
            ..default()
        }
        .build(),
    ));
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.52, 0.64, 0.88),
        brightness: 45.0,
        ..default()
    });

    let mut cam_entity = commands.spawn((
        GameCamera,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::srgb(0.02, 0.03, 0.05)),
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 38f32.to_radians(),
            near: 0.1,
            far: 700.0,
            ..default()
        }),
        Hdr,
        Exposure { ev100: 10.2 },
        Msaa::Off,
        Tonemapping::TonyMcMapface,
        Bloom {
            intensity: 0.22,
            low_frequency_boost: 0.65,
            composite_mode: BloomCompositeMode::EnergyConserving,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: Color::srgba(0.58, 0.70, 0.74, 1.0),
            directional_light_color: Color::srgba(1.0, 0.86, 0.64, 1.0),
            directional_light_exponent: 55.0,
            falloff: FogFalloff::Linear { start: 42.0, end: 165.0 },
            ..default()
        },
        env,
        Transform::from_xyz(10.4, 4.6, 12.4).looking_at(Vec3::new(10.4, 3.25, 0.0), Vec3::Y),
    ));
    if let Some(target) = camera_target {
        cam_entity.insert(target);
    }
    commands.init_resource::<CamRig>();
    info!("Rendu initialisé (fenêtre {}x{}, mode demandé: {:?})", cli.width, cli.height, cli.mode);
}

/// Ciel (quad unlit suivant la caméra) + eau (plan PBR animé) + cascade.
pub fn setup_sky_and_water(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    fx: Res<crate::assets::FxAssets>,
    cam_q: Query<Entity, With<GameCamera>>,
) {
    let cam = cam_q.single().expect("caméra");

    let sky_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(1200.0, 1200.0, 1200.0),
        base_color_texture: Some(asset_server.load("textures/sky.png")),
        unlit: true,
        alpha_mode: AlphaMode::Opaque,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    });
    // Quad de ciel : suit la caméra, très loin derrière la scène
    commands.spawn((
        SkyQuad,
        Mesh3d(fx.quad.clone()),
        MeshMaterial3d(sky_mat.clone()),
        Transform::from_xyz(0.0, 51.0, -198.0).with_scale(Vec3::new(560.0, 240.0, 1.0)),
        ChildOf(cam),
    ));

    let water_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.80, 0.86),
        base_color_texture: Some(asset_server.load("textures/water.png")),
        normal_map_texture: Some(asset_server.load("textures/water_normal.png")),
        uv_transform: Affine2::from_scale_angle_translation(Vec2::splat(34.0), 0.0, Vec2::ZERO),
        perceptual_roughness: 0.07,
        metallic: 0.35,
        reflectance: 0.65,
        ..default()
    });
    let water_mesh = meshes.add(
        Plane3d::default()
            .mesh()
            .size(420.0, 30.0)
            .subdivisions(4)
            .build(),
    );
    commands.spawn((
        Mesh3d(water_mesh),
        MeshMaterial3d(water_mat.clone()),
        Transform::from_xyz(105.0, -1.55, -1.0),
    ));

    let waterfall_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(1100.0, 1300.0, 1400.0),
        base_color_texture: Some(asset_server.load("textures/waterfall.png")),
        unlit: true,
        alpha_mode: AlphaMode::Opaque,
        cull_mode: None,
        fog_enabled: false,
        uv_transform: Affine2::from_scale_angle_translation(Vec2::new(1.0, 1.0), 0.0, Vec2::ZERO),
        ..default()
    });
    let fall_mesh = meshes.add(Rectangle::new(2.9, 9.4));
    commands.spawn((
        Mesh3d(fall_mesh),
        MeshMaterial3d(waterfall_mat.clone()),
        Transform::from_xyz(126.5, 6.1, -11.15),
    ));

    // ---- arrière-plan lointain : sol de la vallée + deux crêtes de montagnes
    let valley_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.07, 0.16, 0.12),
        perceptual_roughness: 1.0,
        ..default()
    });
    let valley_mesh = meshes.add(Plane3d::default().mesh().size(520.0, 230.0).subdivisions(2).build());
    commands.spawn((
        Mesh3d(valley_mesh),
        MeshMaterial3d(valley_mat),
        Transform::from_xyz(105.0, -1.9, -104.0),
    ));

    let ridge_far_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(380.0, 480.0, 560.0),
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    });
    let ridge_far = ridge_mesh(-70.0, 290.0, 3.0, -6.0, |x| 27.0 + 8.0 * (x * 0.045 + 0.5).sin() + 4.0 * (x * 0.13 + 1.7).sin().abs() + 2.2 * (x * 0.31).sin());
    commands.spawn((
        Mesh3d(meshes.add(ridge_far)),
        MeshMaterial3d(ridge_far_mat.clone()),
        Transform::from_xyz(0.0, 0.0, -125.0),
        NotShadowCaster,
    ));

    let ridge_near_mat = materials.add(StandardMaterial {
        base_color: Color::linear_rgb(150.0, 230.0, 210.0),
        unlit: true,
        fog_enabled: false,
        cull_mode: None,
        ..default()
    });
    let ridge_near = ridge_mesh(-70.0, 290.0, 2.5, -6.0, |x| 15.0 + 5.0 * (x * 0.075 + 2.0).sin() + 2.4 * (x * 0.21 + 0.4).sin() + 1.2 * (x * 0.5).sin());
    commands.spawn((
        Mesh3d(meshes.add(ridge_near)),
        MeshMaterial3d(ridge_near_mat.clone()),
        Transform::from_xyz(0.0, -1.0, -86.0),
        NotShadowCaster,
    ));

    commands.insert_resource(WaterHandles {
        water_mat,
        waterfall_mat,
        sky_mat,
        ridge_far_mat,
        ridge_near_mat,
    });
}

/// Applique le mode de rendu (RT/Solari ou raster) à la caméra, au soleil et à l'environnement.
#[allow(clippy::too_many_arguments)]
pub fn apply_render_mode(
    mut commands: Commands,
    cli: Res<Cli>,
    mode: Res<RenderModeState>,
    mut last_applied: Local<Option<bool>>,
    game: Res<Game>,
    cam_q: Query<Entity, With<GameCamera>>,
    mut cam_env: Query<&mut EnvironmentMapLight, With<GameCamera>>,
    mut cam_exp: Query<&mut Exposure, With<GameCamera>>,
    mut cam_bloom: Query<&mut Bloom, With<GameCamera>>,
    mut cam_fog: Query<&mut DistanceFog, With<GameCamera>>,
    mut sun_q: Query<&mut DirectionalLight, With<SunLight>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    handles: Option<Res<WaterHandles>>,
    fx: Option<Res<FxAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let _ = &game;
    if *last_applied == Some(mode.rt) {
        return;
    }
    *last_applied = Some(mode.rt);
    let Ok(cam) = cam_q.single() else { return };
    let Ok(mut sun_light) = sun_q.single_mut() else { return };
    if mode.rt {
        let mut e = commands.entity(cam);
        e.remove::<(TemporalAntiAliasing, ScreenSpaceAmbientOcclusion, ScreenSpaceReflections)>();
        let (di, sec, bounces, cache_target, temporal, cache_samples) = match cli.quality.as_str() {
            "low" | "basse" => (8u32, 2u32, 2u32, 24_000u32, 32.0f32, 24u32),
            "high" | "haute" => (24, 8, 3, 90_000, 64.0, 48),
            "ultra" => (32, 12, 4, 120_000, 96.0, 64),
            _ => (16, 4, 2, 60_000, 48.0, 32),
        };
        e.insert((
            SolariLighting {
                restir: true,
                primary_di_samples: di,
                secondary_di_samples: sec,
                max_bounces: bounces,
                world_cache_max_temporal_samples: temporal,
                world_cache_direct_light_sample_count: cache_samples,
                world_cache_max_gi_ray_distance: 60.0,
                world_cache_cell_updates_soft_target: cache_target,
                ..default()
            },
            CameraMainTextureUsages::default().with(TextureUsages::STORAGE_BINDING),
        ));
        sun_light.shadow_maps_enabled = false;
        if let Ok(mut env) = cam_env.single_mut() {
            env.intensity = 2300.0;
        }
        if let Ok(mut ex) = cam_exp.single_mut() {
            ex.ev100 = 10.72;
        }
        if let Ok(mut b) = cam_bloom.single_mut() {
            b.intensity = 0.08;
            b.prefilter.threshold = 4.0;
            b.prefilter.threshold_softness = 0.6;
        }
        if let Ok(mut f) = cam_fog.single_mut() {
            f.color = Color::linear_rgb(120.0, 185.0, 225.0);
            f.directional_light_color = Color::linear_rgb(360.0, 200.0, 105.0);
            f.falloff = FogFalloff::Linear { start: 36.0, end: 150.0 };
        }
        if let Some(fx) = &fx {
            apply_glow_scale(fx, &mut materials, 1.0);
        }
        if let Some(h) = &handles {
            if let Some(mut m) = materials.get_mut(&h.sky_mat) {
                m.base_color = Color::linear_rgb(1200.0, 1200.0, 1200.0);
            }
            if let Some(mut m) = materials.get_mut(&h.waterfall_mat) {
                m.base_color = Color::linear_rgb(1100.0, 1300.0, 1400.0);
            }
            if let Some(mut m) = materials.get_mut(&h.ridge_far_mat) {
                m.base_color = Color::linear_rgb(380.0, 480.0, 560.0);
            }
            if let Some(mut m) = materials.get_mut(&h.ridge_near_mat) {
                m.base_color = Color::linear_rgb(150.0, 230.0, 210.0);
            }
        }
        ambient.brightness = 20.0;
        commands.insert_resource(DefaultOpaqueRendererMethod::deferred());
        info!("MODE RENDU -> RAY TRACING TEMPS RÉEL (Bevy Solari / wgpu Vulkan) qualité={} (DI={di}, rebonds={bounces})", cli.quality);
    } else {
        let mut e = commands.entity(cam);
        e.remove::<SolariLighting>();
        e.remove::<CameraMainTextureUsages>();
        e.insert((TemporalAntiAliasing::default(), ScreenSpaceAmbientOcclusion::default()));
        sun_light.shadow_maps_enabled = true;
        if let Ok(mut env) = cam_env.single_mut() {
            env.intensity = 170.0;
        }
        if let Ok(mut ex) = cam_exp.single_mut() {
            ex.ev100 = 10.8;
        }
        if let Ok(mut b) = cam_bloom.single_mut() {
            b.intensity = 0.04;
            b.prefilter.threshold = 0.8;
            b.prefilter.threshold_softness = 0.5;
        }
        if let Ok(mut f) = cam_fog.single_mut() {
            f.color = Color::linear_rgb(0.24, 0.38, 0.46);
            f.directional_light_color = Color::linear_rgb(0.72, 0.42, 0.22);
            f.falloff = FogFalloff::Linear { start: 40.0, end: 155.0 };
        }
        // En rasterisation, les matériaux "unlit" ne subissent pas l'exposition : on divise leur radiance
        // par le facteur d'exposition (2^9.55 ≈ 724) pour retrouver le même rendu qu'en RT.
        if let Some(fx) = &fx {
            apply_glow_scale(fx, &mut materials, 1.0 / 724.0);
        }
        if let Some(h) = &handles {
            if let Some(mut m) = materials.get_mut(&h.sky_mat) {
                m.base_color = Color::linear_rgb(1.66, 1.66, 1.66);
            }
            if let Some(mut m) = materials.get_mut(&h.waterfall_mat) {
                m.base_color = Color::linear_rgb(1.52, 1.80, 1.93);
            }
            if let Some(mut m) = materials.get_mut(&h.ridge_far_mat) {
                m.base_color = Color::linear_rgb(0.52, 0.66, 0.77);
            }
            if let Some(mut m) = materials.get_mut(&h.ridge_near_mat) {
                m.base_color = Color::linear_rgb(0.21, 0.32, 0.29);
            }
        }
        ambient.brightness = 22.0;
        commands.insert_resource(DefaultOpaqueRendererMethod::forward());
        info!("MODE RENDU -> RASTERISATION HAUTE QUALITÉ (TAA + SSAO + ombres cascadées + bloom)");
    }
}

fn apply_glow_scale(fx: &FxAssets, materials: &mut Assets<StandardMaterial>, scale: f32) {
    let table: [(FxColor, [f32; 3], f32); 8] = [
        (FxColor::Orange, [1900.0, 700.0, 130.0], 1.0),
        (FxColor::Yellow, [1900.0, 1000.0, 190.0], 1.0),
        (FxColor::Red, [2000.0, 240.0, 90.0], 1.0),
        (FxColor::Cyan, [220.0, 1200.0, 2000.0], 1.0),
        (FxColor::White, [1700.0, 1500.0, 1250.0], 1.0),
        (FxColor::Green, [600.0, 1900.0, 280.0], 1.0),
        (FxColor::Blue, [300.0, 700.0, 2000.0], 1.0),
        (FxColor::Smoke, [520.0, 470.0, 420.0], 0.55),
    ];
    for (c, rgb, alpha) in table {
        if let Some(h) = fx.glow.get(&c) {
            if let Some(mut m) = materials.get_mut(h) {
                m.base_color = Color::linear_rgba(rgb[0] * scale, rgb[1] * scale, rgb[2] * scale, alpha);
            }
        }
    }
}

pub fn toggle_render_mode(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut mode: ResMut<RenderModeState>,
    mut game: ResMut<Game>,
    state: Res<State<GameState>>,
    mut last_toggle: Local<f32>,
) {
    let now = time.elapsed_secs();
    if keys.just_pressed(KeyCode::F1) && game.rt_supported && now - *last_toggle > 0.6 {
        *last_toggle = now;
        mode.rt = !mode.rt;
        mode.initialized = true;
        game.rt_enabled = mode.rt;
        let msg = if mode.rt {
            "RAY TRACING ACTIVÉ (Solari)".to_string()
        } else {
            "RASTERISATION HAUTE QUALITÉ".to_string()
        };
        game.banner(msg, 2.2);
        if *state.get() == GameState::Playing {
            // force le rafraîchissement du bandeau HUD
        }
    }
}

/// Caméra : cinématique sur l'écran titre, suit le joueur en jeu, se verrouille sur l'arène du boss.
pub fn camera_system(
    time: Res<Time>,
    state: Res<State<GameState>>,
    game: Res<Game>,
    mut cam: Single<&mut Transform, (With<GameCamera>, Without<crate::player::Player>, Without<crate::rig::BossRig>)>,
    player_q: Query<&Transform, (With<crate::player::Player>, Without<GameCamera>)>,
    boss_q: Query<&Transform, (With<crate::rig::BossRig>, Without<GameCamera>, Without<crate::player::Player>)>,
    mut rig: ResMut<CamRig>,
) {
    let dt = time.delta_secs().min(0.05);
    rig.shake_t += dt;
    let sh = game.shake * 0.35;
    let shake = Vec3::new(
        (rig.shake_t * 47.0).sin() * sh,
        (rig.shake_t * 61.0 + 1.3).sin() * sh * 0.7,
        0.0,
    );

    if *state.get() == GameState::Title {
        rig.title_t += dt;
        let t = rig.title_t;
        let pos = Vec3::new(12.4 + (t * 0.17).sin() * 2.4, 4.7 + (t * 0.29).sin() * 0.25, 13.6 + (t * 0.11).cos() * 0.6);
        let look = Vec3::new(12.6 + (t * 0.13).cos() * 0.8, 2.6, 0.0);
        **cam = Transform::from_translation(pos).looking_at(look, Vec3::Y);
        return;
    }

    let Ok(pt) = player_q.single() else { return };
    let px = pt.translation.x;
    let boss_cam = game.boss_active && !game.boss_dead;
    let bx = boss_q.single().map(|t| t.translation.x).unwrap_or(crate::BOSS_X);
    let (tx, ty, tz, look_y) = if boss_cam {
        (((px + bx) * 0.5 + 0.5).clamp(190.6, 203.0), 5.3, 15.0, 4.0)
    } else {
        ((px + 2.2).clamp(8.4, 207.2), 4.6, 12.4, 3.25)
    };
    if rig.snap {
        rig.x = tx;
        rig.y = ty;
        rig.z = tz;
        rig.look_y = look_y;
        rig.snap = false;
    } else {
        let k = 1.0 - (-dt * 4.5).exp();
        rig.x += (tx - rig.x) * k;
        rig.y += (ty - rig.y) * k;
        rig.z += (tz - rig.z) * k;
        rig.look_y += (look_y - rig.look_y) * k;
    }
    let pos = Vec3::new(rig.x, rig.y, rig.z) + shake;
    let look = Vec3::new(rig.x, rig.look_y, 0.0) + shake * 0.4;
    **cam = Transform::from_translation(pos).looking_at(look, Vec3::Y);
}

/// Anime les UV de l'eau et de la cascade, et fait flotter/briller certains éléments.
pub fn water_and_fx_anim(
    time: Res<Time>,
    handles: Option<Res<WaterHandles>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sun_q: Query<&mut DirectionalLight, With<SunLight>>,
) {
    let Some(h) = handles else { return };
    let t = time.elapsed_secs();
    if let Some(mut m) = materials.get_mut(&h.water_mat) {
        m.uv_transform = Affine2::from_scale_angle_translation(
            Vec2::splat(36.0),
            0.0,
            Vec2::new(t * 0.010, t * 0.016),
        );
    }
    if let Some(mut m) = materials.get_mut(&h.waterfall_mat) {
        m.uv_transform = Affine2::from_scale_angle_translation(Vec2::new(1.0, 1.0), 0.0, Vec2::new(0.0, -t * 0.62));
    }
    // légère respiration de l'intensité du soleil (poussière atmosphérique)
    if let Ok(l) = sun_q.single_mut() {
        let mut l = l;
        l.illuminance = 95_000.0 * (1.0 + 0.03 * (t * 0.7).sin());
    }
}
