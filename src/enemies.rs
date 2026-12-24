//! Ennemis : soldats, tourelles, drones, pods de ravitaillement et boss « MARAIS-9 ».
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

use crate::assets::{BulletMat, FxAssets, FxColor, GameAssets};
use crate::combat::{spawn_bullet, Team};
use crate::fx;
use crate::level::Level;
use crate::player::{damage_player, Player};
use crate::rig::{
    facing_rot, hero_pose, spawn_boss_rig, spawn_drone_rig, spawn_pod_rig, spawn_soldier_rig, spawn_turret_rig,
    BossRig, DroneRig, PodRig, SoldierRig, TurretRig, BOSS_BODY_Y, BOSS_CANNON_MUZZLE_Z, GUN_MUZZLE_LOCAL,
    SHOULDER_Y, TURRET_PIVOT_Y,
};
use crate::{Game, SfxQueue, BOSS_X};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Soldier,
    Turret,
    Drone,
    Boss,
    Pod,
}

#[derive(Component)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub hp: i32,
    pub max_hp: i32,
    pub active: bool,
    pub dead: bool,
    pub home: Vec2,
    pub ground_y: f32,
    pub facing: f32,
    pub fire_cd: f32,
    pub burst: u8,
    pub burst_cd: f32,
    pub special_cd: f32,
    pub phase: f32,
    pub score: u32,
    pub pod_weapon: char,
    pub hover_y: f32,
    pub contact_cd: f32,
}

impl Enemy {
    pub fn aabb(&self, pos: Vec3) -> (f32, f32, f32, f32) {
        let (x, y) = (pos.x, pos.y);
        match self.kind {
            EnemyKind::Soldier => (x - 0.38, x + 0.38, y, y + 1.95),
            EnemyKind::Turret => (x - 0.62, x + 0.62, y, y + 1.75),
            EnemyKind::Drone => (x - 0.68, x + 0.68, y - 0.52, y + 0.55),
            EnemyKind::Boss => (x - 2.0, x + 2.0, y, y + 5.3),
            EnemyKind::Pod => (x - 0.55, x + 0.55, y - 0.65, y + 0.65),
        }
    }
    pub fn center_height(&self) -> f32 {
        match self.kind {
            EnemyKind::Soldier => 1.0,
            EnemyKind::Turret => 0.9,
            EnemyKind::Drone => 0.0,
            EnemyKind::Boss => 2.3,
            EnemyKind::Pod => 0.0,
        }
    }
}

fn base_enemy(kind: EnemyKind, x: f32, y: f32) -> Enemy {
    let (hp, score) = match kind {
        EnemyKind::Soldier => (2, 100),
        EnemyKind::Turret => (5, 300),
        EnemyKind::Drone => (2, 200),
        EnemyKind::Boss => (90, 10000),
        EnemyKind::Pod => (1, 50),
    };
    Enemy {
        kind,
        hp,
        max_hp: hp,
        active: false,
        dead: false,
        home: Vec2::new(x, y),
        ground_y: y,
        facing: -1.0,
        fire_cd: 0.8 + (x * 0.37).sin().abs() * 0.8,
        burst: 0,
        burst_cd: 0.0,
        special_cd: 6.0,
        phase: x * 0.7,
        score,
        pod_weapon: 'S',
        hover_y: y,
        contact_cd: 0.0,
    }
}

pub fn spawn_soldier(commands: &mut Commands, assets: &GameAssets, x: f32, y: f32) -> Entity {
    let (root, _rig) = spawn_soldier_rig(commands, assets, Vec3::new(x, y, 0.0), -1.0);
    commands.entity(root).insert(base_enemy(EnemyKind::Soldier, x, y));
    root
}

pub fn spawn_turret(commands: &mut Commands, assets: &GameAssets, x: f32, y: f32) -> Entity {
    let (root, _rig) = spawn_turret_rig(commands, assets, Vec3::new(x, y, 0.0));
    commands.entity(root).insert(base_enemy(EnemyKind::Turret, x, y));
    root
}

pub fn spawn_drone(commands: &mut Commands, assets: &GameAssets, x: f32, y: f32) -> Entity {
    let (root, _rig) = spawn_drone_rig(commands, assets, Vec3::new(x, y, 0.0), -1.0);
    let mut e = base_enemy(EnemyKind::Drone, x, y);
    e.hover_y = y;
    e.active = false;
    commands.entity(root).insert(e);
    root
}

pub fn spawn_pod(commands: &mut Commands, assets: &GameAssets, x: f32, y: f32, weapon: char) -> Entity {
    let (root, _rig) = spawn_pod_rig(commands, assets, Vec3::new(x, y, 0.0));
    let mut e = base_enemy(EnemyKind::Pod, x, y);
    e.pod_weapon = weapon;
    e.active = true;
    e.score = 50;
    commands.entity(root).insert(e);
    root
}

pub fn spawn_boss(commands: &mut Commands, assets: &GameAssets) -> Entity {
    let (root, _rig) = spawn_boss_rig(commands, assets, Vec3::new(BOSS_X, 0.0, 0.0));
    let mut e = base_enemy(EnemyKind::Boss, BOSS_X, 0.0);
    e.active = false;
    commands.entity(root).insert(e);
    root
}

/// Roster initial du niveau (les pods arrivent par déclencheurs, le boss est déjà en place).
pub fn spawn_roster(commands: &mut Commands, assets: &GameAssets) {
    // soldats
    for x in [18.0f32, 26.5, 33.5, 75.5, 83.0, 92.5, 102.0, 107.0, 141.0, 149.2, 158.0, 166.5, 171.5] {
        spawn_soldier(commands, assets, x, 0.0);
    }
    // tourelles
    for x in [30.6f32, 79.6, 96.6, 145.0, 162.0, 173.2] {
        spawn_turret(commands, assets, x, 0.0);
    }
    // drones
    for (x, y) in [
        (24.0f32, 4.7f32),
        (36.5, 5.5),
        (52.0, 4.9),
        (62.0, 5.7),
        (68.0, 4.5),
        (88.0, 5.2),
        (100.5, 4.6),
        (118.5, 5.1),
        (126.0, 5.7),
        (140.0, 5.0),
        (152.0, 4.7),
        (163.0, 5.5),
        (172.0, 4.9),
    ] {
        spawn_drone(commands, assets, x, y);
    }
    spawn_boss(commands, assets);
}

fn angle_delta(a: f32, b: f32) -> f32 {
    let mut d = (b - a) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    }
    if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    d
}

pub fn enemy_ai(
    time: Res<Time>,
    level: Res<Level>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<SfxQueue>,
    fx_assets: Res<FxAssets>,
    assets: Res<GameAssets>,
    mut commands: Commands,
    mut player_q: Query<(&mut Player, &Transform), (With<Player>, Without<Enemy>)>,
    mut enemies_q: Query<
        (
            Entity,
            &mut Enemy,
            &mut Transform,
            Option<&mut SoldierRig>,
            Option<&mut TurretRig>,
            Option<&mut BossRig>,
            Option<&mut PodRig>,
            Option<&mut DroneRig>,
        ),
        With<Enemy>,
    >,
) {
    let dt = time.delta_secs().min(1.0 / 20.0);
    let tsec = time.elapsed_secs();

    // position / boîte du joueur
    let mut player_pos = Vec3::new(8.0, 0.0, 0.0);
    let mut player_alive = false;
    let mut player_hb = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for (p, tf) in &player_q {
        player_pos = tf.translation;
        player_alive = p.alive && game.respawn_t <= 0.0;
        player_hb = p.hitbox(tf.translation);
    }
    let target = Vec2::new(player_pos.x, player_pos.y + 1.05);

    let mut kills_this_frame: Vec<Entity> = Vec::new();

    for (entity, mut enemy, mut tf, mut soldier, mut turret, mut boss, _pod, _drone) in &mut enemies_q {
        if enemy.dead || enemy.hp <= 0 {
            continue;
        }
        enemy.contact_cd = (enemy.contact_cd - dt).max(0.0);
        let dx_to_player = player_pos.x - tf.translation.x;

        match enemy.kind {
            EnemyKind::Pod => {
                // traversée rapide de l'écran vers la gauche
                let nx = tf.translation.x - 6.3 * dt;
                enemy.home.x = nx;
                tf.translation.x = nx;
                tf.translation.y = enemy.hover_y + (tsec * 2.4 + enemy.phase).sin() * 0.38;
                if nx < player_pos.x - 13.5 {
                    kills_this_frame.push(entity);
                }
            }
            EnemyKind::Soldier => {
                if !enemy.active {
                    if player_pos.x > enemy.home.x - 13.0 && player_pos.x < enemy.home.x + 24.0 {
                        enemy.active = true;
                    } else {
                        continue;
                    }
                }
                let rig = soldier.as_deref_mut();
                let speed = 1.9;
                let x = tf.translation.x;
                let dir_to_player = dx_to_player.signum();
                let want_move = dx_to_player.abs() > 6.0;
                let mut nx = x;
                if want_move {
                    let step = dir_to_player * speed * dt;
                    let cand = x + step;
                    let in_range = (cand - enemy.home.x).abs() < 6.5;
                    let on_ground = level.top_below(cand, enemy.ground_y + 0.1) == Some(enemy.ground_y);
                    if in_range && on_ground {
                        nx = cand;
                    }
                }
                enemy.facing = if nx != x { dir_to_player } else { dir_to_player };
                tf.translation.x = nx;
                tf.translation.y = enemy.ground_y;
                tf.rotation = facing_rot(enemy.facing);
                if let Some(rig) = rig {
                    if want_move && nx != x {
                        rig.moving = true;
                        rig.phase += dt * 9.0;
                    } else {
                        rig.moving = false;
                    }
                    // visée vers le joueur
                    let chest = Vec2::new(player_pos.x, player_pos.y + 1.05);
                    let origin = Vec2::new(nx, enemy.ground_y + 0.88 + SHOULDER_Y);
                    let mut d = (chest - origin).normalize_or_zero();
                    if d == Vec2::ZERO {
                        d = Vec2::new(enemy.facing, 0.0);
                    }
                    let lz = enemy.facing * d.x;
                    let ly = d.y;
                    let aim = (-lz).atan2(-ly);
                    rig.aim = aim;
                    enemy.fire_cd -= dt;
                    if enemy.fire_cd <= 0.0 && dx_to_player.abs() < 15.0 && player_alive {
                        enemy.fire_cd = 1.55 + fx::rnd() * 0.8;
                        let (_, hand, gun_rot) = hero_pose(aim, false, 0.0);
                        let muzzle = tf.transform_point(hand + gun_rot * GUN_MUZZLE_LOCAL);
                        let tgt = Vec2::new(target.x, target.y) + Vec2::new(fx::rnd_range(-0.25, 0.25), fx::rnd_range(-0.2, 0.2));
                        let dir = (tgt - Vec2::new(muzzle.x, muzzle.y)).normalize_or_zero();
                        spawn_bullet(&mut commands, &fx_assets, Vec2::new(muzzle.x, muzzle.y), dir, 11.5, 1, Team::Enemy, BulletMat::Enemy, 0, 1.0);
                        fx::spawn_muzzle(&mut commands, &fx_assets, muzzle, dir, FxColor::Red);
                        sfx.push("enemy_shoot", 0.7);
                    }
                }
                // contact
                if player_alive && enemy.contact_cd <= 0.0 {
                    let b = enemy.aabb(tf.translation);
                    if player_hb.0 < b.1 && player_hb.1 > b.0 && player_hb.2 < b.3 && player_hb.3 > b.2 {
                        for (mut p, _) in &mut player_q {
                            if damage_player(&mut p, &mut game, &mut sfx) {
                                enemy.contact_cd = 1.0;
                            }
                        }
                    }
                }
            }
            EnemyKind::Turret => {
                if !enemy.active {
                    if dx_to_player.abs() < 18.0 && dx_to_player.abs() > 0.1 {
                        enemy.active = true;
                    } else {
                        continue;
                    }
                }
                if let Some(rig) = turret.as_deref_mut() {
                    let pivot = Vec2::new(tf.translation.x, tf.translation.y + TURRET_PIVOT_Y);
                    let chest = Vec2::new(player_pos.x, player_pos.y + 1.0);
                    let d = chest - pivot;
                    let yaw_target = if d.x >= 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
                    let pitch_target = (-d.y).atan2(d.x.abs()).clamp(-1.1, 0.9);
                    let k = (dt * 4.5).min(1.0);
                    rig.aim_yaw += angle_delta(rig.aim_yaw, yaw_target) * k;
                    rig.aim_pitch += (pitch_target - rig.aim_pitch) * k;

                    enemy.fire_cd -= dt;
                    if enemy.fire_cd <= 0.0 && d.length() < 19.0 && player_alive {
                        enemy.burst = 3;
                        enemy.burst_cd = 0.0;
                        enemy.fire_cd = 2.7;
                    }
                    if enemy.burst > 0 {
                        enemy.burst_cd -= dt;
                        if enemy.burst_cd <= 0.0 {
                            enemy.burst -= 1;
                            enemy.burst_cd = 0.14;
                            let rot = Quat::from_rotation_y(rig.aim_yaw).mul_quat(Quat::from_rotation_x(rig.aim_pitch));
                            let dir3 = rot * Vec3::Z;
                            let muzzle = Vec3::new(tf.translation.x, tf.translation.y + TURRET_PIVOT_Y, 0.0) + dir3 * 1.2;
                            let tgt = Vec2::new(target.x, target.y) + Vec2::new(fx::rnd_range(-0.35, 0.35), fx::rnd_range(-0.25, 0.25));
                            let dir = (tgt - Vec2::new(muzzle.x, muzzle.y)).normalize_or_zero();
                            spawn_bullet(&mut commands, &fx_assets, Vec2::new(muzzle.x, muzzle.y), dir, 13.5, 1, Team::Enemy, BulletMat::Enemy, 0, 1.05);
                            fx::spawn_muzzle(&mut commands, &fx_assets, muzzle, dir, FxColor::Orange);
                            sfx.push("enemy_shoot", 0.8);
                        }
                    }
                }
                if player_alive && enemy.contact_cd <= 0.0 {
                    let b = enemy.aabb(tf.translation);
                    if player_hb.0 < b.1 && player_hb.1 > b.0 && player_hb.2 < b.3 && player_hb.3 > b.2 {
                        for (mut p, _) in &mut player_q {
                            if damage_player(&mut p, &mut game, &mut sfx) {
                                enemy.contact_cd = 1.0;
                            }
                        }
                    }
                }
            }
            EnemyKind::Drone => {
                if !enemy.active {
                    if player_pos.x > enemy.home.x - 13.5 && player_pos.x < enemy.home.x + 22.0 {
                        enemy.active = true;
                    } else {
                        continue;
                    }
                }
                // poursuite horizontale douce autour de sa zone
                let desired = (player_pos.x + 3.0).clamp(enemy.home.x - 4.5, enemy.home.x + 4.5);
                let nx = tf.translation.x + (desired - tf.translation.x).clamp(-1.7 * dt, 1.7 * dt);
                let y = enemy.hover_y + (tsec * 2.3 + enemy.phase).sin() * 0.42;
                tf.translation = Vec3::new(nx, y, 0.0);
                let face = if dx_to_player >= 0.0 { 1.0 } else { -1.0 };
                enemy.facing = face;
                tf.rotation = facing_rot(face);
                enemy.fire_cd -= dt;
                if enemy.fire_cd <= 0.0 && dx_to_player.abs() < 15.0 && player_alive {
                    enemy.fire_cd = 1.9 + fx::rnd() * 0.9;
                    let muzzle = Vec3::new(nx, y - 0.35, 0.0);
                    let tgt = Vec2::new(target.x, target.y) + Vec2::new(fx::rnd_range(-0.3, 0.3), fx::rnd_range(-0.2, 0.2));
                    let dir = (tgt - Vec2::new(muzzle.x, muzzle.y)).normalize_or_zero();
                    spawn_bullet(&mut commands, &fx_assets, Vec2::new(muzzle.x, muzzle.y), dir, 10.5, 1, Team::Enemy, BulletMat::Enemy, 0, 1.0);
                    fx::spawn_muzzle(&mut commands, &fx_assets, muzzle, dir, FxColor::Red);
                    sfx.push("enemy_shoot", 0.6);
                }
                if player_alive && enemy.contact_cd <= 0.0 {
                    let b = enemy.aabb(tf.translation);
                    if player_hb.0 < b.1 && player_hb.1 > b.0 && player_hb.2 < b.3 && player_hb.3 > b.2 {
                        for (mut p, _) in &mut player_q {
                            if damage_player(&mut p, &mut game, &mut sfx) {
                                enemy.contact_cd = 1.0;
                            }
                        }
                    }
                }
            }
            EnemyKind::Boss => {
                if !game.boss_active || game.boss_dead {
                    continue;
                }
                if game.boss_dying > 0.0 {
                    // la séquence de mort est pilotée par logic_system
                    continue;
                }
                enemy.active = true;
                let phase2 = enemy.hp <= enemy.max_hp / 2;
                let face = if dx_to_player >= 0.0 { 1.0 } else { -1.0 };
                enemy.facing = face;
                tf.rotation = facing_rot(face);
                // déplacement lent vers le joueur
                let speed = if phase2 { 1.25 } else { 0.8 };
                let desired_x = (player_pos.x + 6.0).clamp(198.8, 203.6);
                let nx = tf.translation.x + (desired_x - tf.translation.x).clamp(-speed * dt, speed * dt);
                let moved = (nx - tf.translation.x).abs() > 0.02 * dt * 60.0 * 0.0 + 0.0005;
                tf.translation.x = nx;
                tf.translation.y = 0.0;
                if let Some(rig) = boss.as_deref_mut() {
                    rig.moving = moved && (desired_x - nx).abs() > 0.05;
                    rig.walk += dt * if phase2 { 4.2 } else { 2.6 } * if rig.moving { 1.0 } else { 0.35 };
                    // cible de visée du canon
                    let mount_local = Vec3::new(1.22, BOSS_BODY_Y + 1.22, 0.0);
                    let mount_world = tf.transform_point(mount_local);
                    let dx_w = target.x - mount_world.x;
                    let dy_w = target.y - mount_world.y;
                    let pitch_target = (-dy_w).atan2((face * dx_w).max(0.1)).clamp(-0.75, 0.75);
                    rig.aim_pitch += (pitch_target - rig.aim_pitch) * (dt * 3.0).min(1.0);

                    enemy.fire_cd -= dt;
                    if enemy.fire_cd <= 0.0 && player_alive {
                        enemy.burst = if phase2 { 5 } else { 3 };
                        enemy.burst_cd = 0.0;
                        enemy.fire_cd = if phase2 { 1.65 } else { 2.35 };
                    }
                    if enemy.burst > 0 {
                        enemy.burst_cd -= dt;
                        if enemy.burst_cd <= 0.0 {
                            let idx = if phase2 { enemy.burst.saturating_sub(1) as f32 } else { enemy.burst.saturating_sub(1) as f32 };
                            let total = if phase2 { 5.0 } else { 3.0 };
                            let span = if phase2 { 0.62 } else { 0.42 };
                            let off = -span * 0.5 + span * (idx / (total - 1.0));
                            enemy.burst -= 1;
                            enemy.burst_cd = 0.17;
                            let rot = Quat::from_rotation_x(rig.aim_pitch);
                            let muzzle_local = mount_local + rot * Vec3::new(0.0, 0.0, BOSS_CANNON_MUZZLE_Z);
                            let muzzle_world = tf.transform_point(muzzle_local);
                            let base = (target - Vec2::new(muzzle_world.x, muzzle_world.y)).normalize_or_zero();
                            let a = base.y.atan2(base.x) + off;
                            let dir = Vec2::new(a.cos(), a.sin());
                            spawn_bullet(&mut commands, &fx_assets, Vec2::new(muzzle_world.x, muzzle_world.y), dir, if phase2 { 13.0 } else { 12.0 }, 1, Team::Enemy, BulletMat::Boss, 0, 1.35);
                            fx::spawn_muzzle(&mut commands, &fx_assets, muzzle_world, dir, FxColor::Orange);
                            sfx.push("enemy_shoot", 0.9);
                            game.shake = game.shake.max(0.08);
                        }
                    }
                    // phase 2 : renforts périodiques
                    if phase2 {
                        enemy.special_cd -= dt;
                        if enemy.special_cd <= 0.0 {
                            enemy.special_cd = 8.0;
                            for (sx, sf) in [(183.0f32, 1.0f32), (210.0, -1.0)] {
                                let (root, _) = spawn_soldier_rig(&mut commands, &assets, Vec3::new(sx, 0.0, 0.0), sf);
                                let mut e = base_enemy(EnemyKind::Soldier, sx, 0.0);
                                e.active = true;
                                e.home = Vec2::new(sx + sf * 4.0, 0.0);
                                commands.entity(root).insert(e);
                                fx::spawn_explosion(&mut commands, &fx_assets, Vec3::new(sx, 1.0, 0.3), 0.5);
                            }
                            sfx.push("boss_alarm", 0.6);
                        }
                    }
                }
                if player_alive && enemy.contact_cd <= 0.0 {
                    let b = enemy.aabb(tf.translation);
                    if player_hb.0 < b.1 && player_hb.1 > b.0 && player_hb.2 < b.3 - 0.6 && player_hb.3 > b.2 {
                        for (mut p, _) in &mut player_q {
                            if damage_player(&mut p, &mut game, &mut sfx) {
                                enemy.contact_cd = 1.0;
                            }
                        }
                    }
                }
            }
        }
    }

    for e in kills_this_frame {
        // pod sorti de l'écran sans être détruit
        commands.entity(e).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enemy_stats_and_hitboxes() {
        let boss = base_enemy(EnemyKind::Boss, 200.0, 0.0);
        assert_eq!(boss.hp, 90);
        assert!(boss.hp / 2 == 45);
        let (x0, x1, y0, y1) = boss.aabb(Vec3::new(200.0, 0.0, 0.0));
        assert!(x1 - x0 > 3.5 && y1 - y0 > 4.5);
        let s = base_enemy(EnemyKind::Soldier, 10.0, 0.0);
        assert_eq!(s.hp, 2);
        assert!(s.score == 100);
        let pod = base_enemy(EnemyKind::Pod, 0.0, 5.0);
        assert_eq!(pod.hp, 1);
        let (x0, x1, _, _) = pod.aabb(Vec3::new(0.0, 5.0, 0.0));
        assert_eq!((x1 - x0) > 0.9, true);
    }

    #[test]
    fn angle_wrapping() {
        let d = angle_delta(3.0, -3.0);
        assert!(d > 0.0 && d < 0.5);
        assert!((angle_delta(0.5, 0.5)).abs() < 1e-6);
    }
}
