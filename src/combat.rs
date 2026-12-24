//! Combat : balles (joueur/ennemis), collisions, dégâts, pickups d'armes.
use bevy::prelude::*;
use bevy::solari::prelude::RaytracingMesh3d;

use crate::assets::{spawn_glb, BulletMat, FxAssets, FxColor, GameAssets, RtCapable};
use crate::enemies::{Enemy, EnemyKind};
use crate::fx;
use crate::level::Level;
use crate::player::{damage_player, Player, WeaponKind};
use crate::rig::Dynamic;
use crate::{Game, SfxQueue};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Team {
    Player,
    Enemy,
}

#[derive(Component)]
pub struct Bullet {
    pub vel: Vec2,
    pub life: f32,
    pub damage: i32,
    pub team: Team,
    pub pierce: u8,
    pub last_hit: Option<Entity>,
    pub radius: f32,
}

#[derive(Component)]
pub struct Pickup {
    pub weapon: WeaponKind,
    pub vy: f32,
    pub life: f32,
    pub age: f32,
    pub settled: bool,
    pub y_base: f32,
}

pub fn bullet_rot(dir: Vec2) -> Quat {
    Quat::from_rotation_z((-dir.x).atan2(dir.y))
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_bullet(
    commands: &mut Commands,
    fx: &FxAssets,
    pos: Vec2,
    dir: Vec2,
    speed: f32,
    damage: i32,
    team: Team,
    mat: BulletMat,
    pierce: u8,
    scale: f32,
) -> Entity {
    let d = dir.normalize_or_zero();
    if d == Vec2::ZERO {
        return Entity::PLACEHOLDER;
    }
    let vel = d * speed;
    let long = if mat == BulletMat::Laser { 1.55 } else { 1.0 };
    let tf = Transform::from_xyz(pos.x, pos.y, 0.35)
        .with_rotation(bullet_rot(d))
        .with_scale(Vec3::new(scale, scale, scale * long));
    let mut e = commands.spawn((
        Dynamic,
        Bullet {
            vel,
            life: 1.35,
            damage,
            team,
            pierce,
            last_hit: None,
            radius: 0.15 * scale,
        },
        Mesh3d(fx.bullet_mesh.clone()),
        MeshMaterial3d(fx.bullets[&mat].clone()),
        tf,
        Visibility::default(),
        Name::new("Bullet"),
    ));
    if fx.rt {
        e.insert(RaytracingMesh3d(fx.bullet_mesh.clone()));
    }
    e.id()
}

pub fn spawn_pickup(commands: &mut Commands, assets: &GameAssets, fx: &FxAssets, pos: Vec3, weapon: WeaponKind) {
    let key = match weapon {
        WeaponKind::Machine => "token_M",
        WeaponKind::Spread => "token_S",
        WeaponKind::Laser => "token_L",
        _ => "token_R",
    };
    let root = commands
        .spawn((
            Dynamic,
            Pickup {
                weapon,
                vy: 2.2,
                life: 18.0,
                age: 0.0,
                settled: false,
                y_base: pos.y,
            },
            Transform::from_translation(pos),
            Visibility::default(),
            Name::new("Pickup"),
        ))
        .id();
    spawn_glb(commands, assets, key, Transform::IDENTITY, Some(root), "token_model");
    fx::spawn_powerup_burst(commands, fx, pos);
}

fn aabb_overlap(b: &(f32, f32, f32, f32), x: f32, y: f32, r: f32) -> bool {
    x + r >= b.0 && x - r <= b.1 && y + r >= b.2 && y - r <= b.3
}

pub fn combat_system(
    time: Res<Time>,
    level: Res<Level>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<SfxQueue>,
    assets: Res<GameAssets>,
    fx_assets: Res<FxAssets>,
    _rt: Option<Res<RtCapable>>,
    mut commands: Commands,
    mut bullets_q: Query<(Entity, &mut Bullet, &mut Transform), (Without<Enemy>, Without<Player>, Without<Pickup>)>,
    mut enemies_q: Query<(Entity, &mut Enemy, &Transform), (With<Enemy>, Without<Bullet>, Without<Player>, Without<Pickup>)>,
    mut player_q: Query<(&mut Player, &Transform), (With<Player>, Without<Enemy>, Without<Bullet>, Without<Pickup>)>,
    mut pickups_q: Query<(Entity, &mut Pickup, &mut Transform), (Without<Enemy>, Without<Bullet>, Without<Player>)>,
) {
    let dt = time.delta_secs().min(1.0 / 20.0);
    let mut player_hitbox: Option<(f32, f32, f32, f32)> = None;
    let mut player_pos = Vec3::ZERO;
    for (p, tf) in &player_q {
        if p.alive && game.respawn_t <= 0.0 {
            player_hitbox = Some(p.hitbox(tf.translation));
        }
        player_pos = tf.translation;
    }

    // ---------------- BALLES
    let mut bullets_to_despawn: Vec<Entity> = Vec::new();
    for (be, mut b, mut btf) in &mut bullets_q {
        b.life -= dt;
        let pos = Vec2::new(btf.translation.x, btf.translation.y);
        let new_pos = pos + b.vel * dt;
        let mut remove = b.life <= 0.0 || new_pos.x < -8.0 || new_pos.x > 235.0 || new_pos.y > 26.0 || new_pos.y < -6.0;

        // collision avec le décor horizontal
        if !remove {
            if let Some(top) = level.top_below(new_pos.x, new_pos.y + 0.4) {
                if new_pos.y <= top + 0.04 {
                    remove = true;
                    let col = if b.team == Team::Player { FxColor::Yellow } else { FxColor::Orange };
                    fx::spawn_impact(&mut commands, &fx_assets, Vec2::new(new_pos.x, top + 0.06), col);
                }
            }
        }

        if !remove && b.team == Team::Player {
            // test des ennemis
            for (ee, mut enemy, etf) in &mut enemies_q {
                if enemy.dead || enemy.hp <= 0 || b.last_hit == Some(ee) {
                    continue;
                }
                if enemy.kind == EnemyKind::Boss && !game.boss_active {
                    continue;
                }
                if !enemy.active && enemy.kind != EnemyKind::Boss {
                    // les ennemis non réveillés ne sont pas touchables (hors écran de toute façon)
                    continue;
                }
                let bb = enemy.aabb(etf.translation);
                if aabb_overlap(&bb, new_pos.x, new_pos.y, b.radius + 0.06) {
                    enemy.hp -= b.damage;
                    b.last_hit = Some(ee);
                    let col = match enemy.kind {
                        EnemyKind::Boss => FxColor::Orange,
                        EnemyKind::Pod => FxColor::Cyan,
                        _ => FxColor::Red,
                    };
                    let c = Vec2::new(etf.translation.x, etf.translation.y + enemy.center_height());
                    fx::spawn_impact(&mut commands, &fx_assets, Vec2::new(new_pos.x, new_pos.y), col);
                    if enemy.kind == EnemyKind::Boss {
                        sfx.push("boss_hit", 0.6);
                        game.boss_hp = enemy.hp.max(0) as f32;
                    } else if b.damage >= 2 {
                        sfx.push("hit", 0.8);
                    }
                    if enemy.hp <= 0 && !enemy.dead {
                        enemy.dead = true;
                        game.add_score(enemy.score);
                        game.kills += 1;
                        match enemy.kind {
                            EnemyKind::Pod => {
                                let wp = WeaponKind::from_letter(enemy.pod_weapon);
                                fx::spawn_powerup_burst(&mut commands, &fx_assets, Vec3::new(c.x, c.y, 0.6));
                                spawn_pickup(&mut commands, &assets, &fx_assets, Vec3::new(c.x, c.y, 0.6), wp);
                                sfx.push("pod", 0.9);
                                commands.entity(ee).despawn();
                            }
                            EnemyKind::Boss => {
                                // géré par logic_system (séquence de mort)
                            }
                            _ => {
                                let scale = match enemy.kind {
                                    EnemyKind::Soldier => 1.0,
                                    EnemyKind::Drone => 1.1,
                                    EnemyKind::Turret => 1.5,
                                    _ => 1.0,
                                };
                                fx::spawn_explosion(&mut commands, &fx_assets, Vec3::new(c.x, c.y, 0.5), scale);
                                sfx.push("explosion", 0.9);
                                sfx.push("enemy_die", 0.7);
                                game.shake = game.shake.max(0.18 * scale);
                                commands.entity(ee).despawn();
                            }
                        }
                    }
                    if b.pierce == 0 {
                        remove = true;
                        break;
                    } else {
                        b.pierce -= 1;
                        if b.pierce == 0 {
                            remove = true;
                            break;
                        }
                    }
                }
            }
        } else if !remove && b.team == Team::Enemy {
            if let Some(hb) = player_hitbox {
                if aabb_overlap(&hb, new_pos.x, new_pos.y, b.radius) {
                    remove = true;
                    for (mut p, _) in &mut player_q {
                        if damage_player(&mut p, &mut game, &mut sfx) {
                            fx::spawn_impact(&mut commands, &fx_assets, new_pos, FxColor::Red);
                        }
                    }
                }
            }
        }

        if remove {
            bullets_to_despawn.push(be);
        } else {
            btf.translation.x = new_pos.x;
            btf.translation.y = new_pos.y;
        }
    }
    for e in bullets_to_despawn {
        commands.entity(e).despawn();
    }

    // ---------------- PICKUPS
    let can_collect = player_hitbox.is_some();
    for (pe, mut pk, mut ptf) in &mut pickups_q {
        pk.life -= dt;
        pk.age += dt;
        if pk.life <= 0.0 {
            commands.entity(pe).despawn();
            continue;
        }
        if !pk.settled {
            pk.vy -= 8.0 * dt;
            let y = ptf.translation.y + pk.vy * dt;
            if pk.vy <= 0.0 {
                if let Some(top) = level.landing(ptf.translation.x, ptf.translation.y, y) {
                    ptf.translation.y = top + 1.15;
                    pk.settled = true;
                    pk.vy = 0.0;
                } else {
                    ptf.translation.y = y;
                }
            } else {
                ptf.translation.y = y;
            }
            if ptf.translation.y < -2.0 {
                commands.entity(pe).despawn();
                continue;
            }
        } else {
            pk.y_base = ptf.translation.y;
        }
        let base_y = pk.y_base.max(ptf.translation.y);
        ptf.translation.y = base_y + (pk.age * 3.2).sin() * 0.10;
        ptf.rotation = Quat::from_rotation_y((pk.age * 2.6).sin() * 0.65);
        let s = 1.0 + (pk.age * 5.0).sin() * 0.05;
        ptf.scale = Vec3::splat(s);

        if can_collect {
            let dx = (player_pos.x - ptf.translation.x).abs();
            let dy_ok = ptf.translation.y > player_pos.y - 0.2 && ptf.translation.y < player_pos.y + 2.3;
            if dx < 0.85 && dy_ok {
                for (mut p, _) in &mut player_q {
                    p.weapon = pk.weapon;
                    p.invuln = p.invuln.max(0.4);
                    game.last_weapon = pk.weapon;
                }
                game.add_score(50);
                game.banner(format!("ARME : {}", pk.weapon.name()), 2.0);
                sfx.push("powerup", 1.0);
                let col = match pk.weapon {
                    WeaponKind::Machine => FxColor::Yellow,
                    WeaponKind::Spread => FxColor::Orange,
                    WeaponKind::Laser => FxColor::Cyan,
                    _ => FxColor::Green,
                };
                fx::spawn_pickup_burst(&mut commands, &fx_assets, ptf.translation, col);
                commands.entity(pe).despawn();
                break;
            }
        }
    }
}
