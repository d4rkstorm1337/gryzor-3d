//! Logique de partie : démarrage/reset, checkpoints, pods, déclenchement et mort du boss, respawn.
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

use crate::assets::{FxAssets, FxColor, GameAssets};
use crate::enemies::{spawn_drone, spawn_pod, spawn_roster, spawn_soldier, Enemy};
use crate::fx;
use crate::level::{CHECKPOINTS, POD_TRIGGERS};
use crate::player::{teleport_player, Player, WeaponKind};
use crate::render::CamRig;
use crate::rig::{spawn_hero_rig, BossRig, Dynamic};
use crate::{Cli, Game, GameState, SfxQueue, BOSS_TRIGGER_X};

/// Prépare une petite scène vivante derrière l'écran titre.
fn build_title_scene(commands: &mut Commands, assets: &GameAssets, dyn_q: &Query<Entity, With<Dynamic>>, cam: &mut CamRig) {
    for e in dyn_q {
        commands.entity(e).despawn();
    }
    spawn_hero_rig(commands, assets, Vec3::new(13.0, 0.0, 0.0));
    spawn_soldier(commands, assets, 18.5, 0.0);
    spawn_soldier(commands, assets, 22.5, 0.0);
    spawn_drone(commands, assets, 19.5, 5.0);
    cam.title_t = 0.0;
    cam.snap = true;
}

/// Appelé au démarrage (après le chargement des assets) pour la scène de titre.
pub fn startup_title_scene(
    mut commands: Commands,
    assets: Res<GameAssets>,
    dyn_q: Query<Entity, With<Dynamic>>,
    mut cam: ResMut<CamRig>,
) {
    build_title_scene(&mut commands, &assets, &dyn_q, &mut cam);
    crate::ui::spawn_title_ui(&mut commands);
}

/// Appelé à chaque entrée dans l'état Title (retour depuis GameOver/Victory…).
pub fn enter_title_scene(
    mut commands: Commands,
    assets: Option<Res<GameAssets>>,
    dyn_q: Query<Entity, With<Dynamic>>,
    cam: Option<ResMut<CamRig>>,
) {
    let (Some(assets), Some(mut cam)) = (assets, cam) else { return };
    build_title_scene(&mut commands, &assets, &dyn_q, &mut cam);
}

pub fn enter_playing(
    mut commands: Commands,
    assets: Res<GameAssets>,
    cli: Res<Cli>,
    mut game: ResMut<Game>,
    dyn_q: Query<Entity, With<Dynamic>>,
    mut cam: ResMut<CamRig>,
) {
    if game.run_active {
        // simple reprise après pause
        return;
    }
    for e in &dyn_q {
        commands.entity(e).despawn();
    }
    game.run_active = true;
    game.lives = 3;
    game.score = 0;
    game.stage = 1;
    game.checkpoint = 8.0;
    game.boss_active = false;
    game.boss_hp = game.boss_max;
    game.boss_dying = 0.0;
    game.boss_dead = false;
    game.pod_done = [false; 5];
    game.respawn_t = 0.0;
    game.play_time = 0.0;
    game.kills = 0;
    game.shake = 0.0;
    game.screen_flash = 0.0;
    game.last_weapon = WeaponKind::Rifle;
    game.checkpoint_title = CHECKPOINTS[0].1.to_string();
    game.banner(CHECKPOINTS[0].1, 3.0);

    spawn_roster(&mut commands, &assets);

    // point de départ selon la scène demandée (outil de démo / benchmark)
    let (sx, sy) = match cli.scene.as_str() {
        "bridge" => (41.0, 0.0),
        "gap" | "waterfall" => (114.0, 0.27),
        "ruins" => (86.0, 0.0),
        "arena" => (184.0, 0.0),
        "boss" => (187.0, 0.0),
        _ => (8.0, 0.0),
    };
    let (sx, sy) = if cli.scene == "waterfall" { (120.1, 1.06) } else { (sx, sy) };
    spawn_hero_rig(&mut commands, &assets, Vec3::new(sx, sy, 0.0));

    // checkpoints et pods déjà franchis
    let mut cp = CHECKPOINTS[0];
    for (cx, title) in CHECKPOINTS {
        if sx >= *cx - 0.3 && *cx >= cp.0 {
            cp = (*cx, title);
        }
    }
    if sx > CHECKPOINTS[1].0 {
        game.checkpoint = cp.0;
        game.checkpoint_title = cp.1.to_string();
    }
    if cp.0 > 8.0 {
        game.banner(cp.1, 3.0);
    }
    for (i, (tx, _)) in POD_TRIGGERS.iter().enumerate() {
        if sx > tx + 1.5 {
            game.pod_done[i] = true;
        }
    }
    if cli.scene == "arena" || cli.scene == "boss" {
        game.checkpoint = CHECKPOINTS[3].0;
        game.checkpoint_title = CHECKPOINTS[3].1.to_string();
    }
    cam.snap = true;
    if cli.scene == "boss" {
        game.boss_active = true;
        game.boss_hp = game.boss_max;
        game.banner("ALERTE : MÉCHA MARAIS-9", 3.0);
    }
}

pub fn logic_system(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<SfxQueue>,
    assets: Res<GameAssets>,
    fx_assets: Res<FxAssets>,
    mut next: ResMut<NextState<GameState>>,
    mut commands: Commands,
    mut mist_t: Local<f32>,
    mut boom_t: Local<f32>,
    mut player_q: Query<(&mut Player, &mut Transform), (With<Player>, Without<Enemy>)>,
    boss_q: Query<(Entity, &Enemy, &Transform), (With<BossRig>, Without<Player>)>,
    mut bull_q: Query<(Entity, &crate::combat::Bullet), Without<Player>>,
) {
    let dt = time.delta_secs().min(1.0 / 20.0);
    let Ok((mut p, mut ptf)) = player_q.single_mut() else { return };
    let px = ptf.translation.x;
    let py = ptf.translation.y;

    game.play_time += dt;
    game.banner_t = (game.banner_t - dt).max(0.0);
    game.shake = (game.shake - dt * 1.9).max(0.0);
    game.screen_flash = (game.screen_flash - dt * 2.4).max(0.0);

    // ---------------- checkpoints
    for (cx, title) in CHECKPOINTS {
        if px >= *cx - 0.25 && *cx > game.checkpoint + 0.01 && p.alive {
            game.checkpoint = *cx;
            game.checkpoint_title = title.to_string();
            game.banner(*title, 2.6);
            sfx.push("bonus", 0.6);
            game.add_score(200);
            info!("CHECKPOINT x={cx} — {title}");
        }
    }

    // ---------------- pods de power-up
    for (i, (tx, letter)) in POD_TRIGGERS.iter().enumerate() {
        if !game.pod_done[i] && px > *tx && p.alive {
            game.pod_done[i] = true;
            let pod_x = px + 13.5;
            spawn_pod(&mut commands, &assets, pod_x, 5.2, *letter);
            game.banner("POD DE RAVITAILLEMENT EN APPROCHE !", 2.2);
            sfx.push("bonus", 0.7);
        }
    }

    // ---------------- déclenchement du boss
    if !game.boss_active && !game.boss_dead && px > BOSS_TRIGGER_X && p.alive {
        game.boss_active = true;
        game.boss_hp = game.boss_max;
        game.stage = 4;
        game.banner("ALERTE : MÉCHA MARAIS-9", 3.2);
        sfx.push("boss_alarm", 1.0);
        game.shake = 1.1;
        game.flash(Color::srgba(1.0, 0.45, 0.1, 1.0), 0.3);
        info!("BOSS: déclenchement arène (x={px:.1})");
    }

    // ---------------- mort du boss
    if game.boss_active && !game.boss_dead {
        let boss_info = boss_q.single().ok().map(|(e, en, tf)| (e, en.hp, tf.translation));
        if let Some((be, bhp, bpos)) = boss_info {
            if bhp <= 0 && game.boss_dying <= 0.0 {
                game.boss_dying = 1.7;
                *boom_t = 0.0;
                info!("BOSS: détruit — séquence finale");
                game.boss_hp = 0.0;
                sfx.push("boss_die", 1.0);
                sfx.push("explosion", 1.0);
                game.shake = 1.2;
                // les balles ennemies restantes s'évaporent
                for (be2, b) in &mut bull_q {
                    if b.team == crate::combat::Team::Enemy {
                        commands.entity(be2).despawn();
                    }
                }
            }
            if game.boss_dying > 0.0 {
                game.boss_dying -= dt;
                *boom_t += dt;
                if *boom_t > 0.13 {
                    *boom_t = 0.0;
                    let off = Vec3::new(fx::rnd_range(-1.8, 1.8), fx::rnd_range(0.9, 5.0), fx::rnd_range(-0.6, 0.8));
                    fx::spawn_explosion(&mut commands, &fx_assets, bpos + off, fx::rnd_range(0.8, 1.5));
                    sfx.push("explosion", 0.6);
                    game.shake = game.shake.max(0.55);
                }
                if game.boss_dying <= 0.0 {
                    game.boss_dead = true;
                    fx::spawn_explosion(&mut commands, &fx_assets, bpos + Vec3::new(0.0, 2.4, 0.5), 2.8);
                    game.shake = 1.5;
                    game.flash(Color::srgba(1.0, 0.9, 0.7, 1.0), 0.7);
                    game.stage = 5;
                    let bonus = 10_000 + (game.lives as u32) * 500;
                    game.add_score(bonus);
                    sfx.push("victory", 1.0);
                    commands.entity(be).despawn();
                    info!("VICTOIRE: score={} vies={} temps={:.1}s", game.score, game.lives, game.play_time);
                    next.set(GameState::Victory);
                    return;
                }
            }
        }
    }

    // ---------------- respawn / game over
    if game.respawn_t > 0.0 {
        game.respawn_t -= dt;
        if game.respawn_t <= 0.0 {
            if game.lives == 0 && !game.cheat {
                let hi = game.hi_score;
                let score = game.score;
                info!("GAME OVER — score {score} (record {hi})");
                sfx.push("game_over", 1.0);
                next.set(GameState::GameOver);
                return;
            }
            let cx = game.checkpoint;
            teleport_player(&mut p, &mut ptf, cx, 0.0, 2.8);
            p.weapon = WeaponKind::Rifle;
            p.fire_cd = 0.0;
            let lives = game.lives;
            if game.cheat {
                game.banner("MODE CHEAT — VIES INFINIES", 2.0);
            } else {
                game.banner(format!("VIES RESTANTES : {lives}"), 2.0);
            }
            sfx.push("powerup", 0.6);
            // nettoyage des balles ennemies proches
            for (be2, b) in &mut bull_q {
                if b.team == crate::combat::Team::Enemy {
                    commands.entity(be2).despawn();
                }
            }
        }
    }

    // ---------------- brume de cascade
    if px > 96.0 && px < 150.0 {
        *mist_t += dt;
        if *mist_t > 0.10 {
            *mist_t = 0.0;
            let pos = Vec3::new(126.5 + fx::rnd_range(-1.6, 1.6), 1.4 + fx::rnd_range(-0.1, 0.5), -10.8 + fx::rnd_range(-0.2, 0.4));
            fx::spawn_particle(
                &mut commands,
                &fx_assets,
                pos,
                FxColor::Smoke,
                Vec3::new(fx::rnd_range(-0.5, 0.5), fx::rnd_range(1.0, 2.4), 0.0),
                fx::rnd_range(1.2, 1.9),
                1.0,
                3.2,
                -0.5,
                0.5,
                fx::rnd() * 6.28,
                0.2,
            );
        }
    }
    let _ = (py, FRAC_PI_2);
}
