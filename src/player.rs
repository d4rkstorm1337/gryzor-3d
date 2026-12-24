//! Joueur : entrées clavier (ZQSD / WASD / flèches), physique de plateforme, armes et tir.
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use crate::assets::{BulletMat, FxAssets, FxColor};
use crate::combat::{spawn_bullet, Team};
use crate::fx;
use crate::level::Level;
use crate::rig::{facing_rot, hero_aim_dir, hero_muzzle_world};
use crate::{AutoPilot, Cli, Game, SfxQueue, LEVEL_END_X, PLAYER_MIN_X};

pub const RUN_SPEED: f32 = 6.8;
pub const JUMP_VEL: f32 = 9.6;
pub const GRAVITY: f32 = 26.0;
pub const PLAYER_HALF_W: f32 = 0.34;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeaponKind {
    Rifle,
    Machine,
    Spread,
    Laser,
    Rapid,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponStats {
    pub cooldown: f32,
    pub damage: i32,
    pub speed: f32,
    pub count: u32,
    pub spread: f32,
    pub pierce: u8,
    pub bullet_mat: BulletMat,
    pub sfx: &'static str,
    pub bullet_scale: f32,
    pub color: FxColor,
}

impl WeaponKind {
    pub fn from_letter(c: char) -> Self {
        match c {
            'M' => WeaponKind::Machine,
            'S' => WeaponKind::Spread,
            'L' => WeaponKind::Laser,
            'R' => WeaponKind::Rapid,
            _ => WeaponKind::Rifle,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            WeaponKind::Rifle => "FUSIL D'ASSAUT",
            WeaponKind::Machine => "MITRAILLEUSE",
            WeaponKind::Spread => "TIR DISPERSÉ",
            WeaponKind::Laser => "LASER PERFORANT",
            WeaponKind::Rapid => "TIR RAPIDE",
        }
    }
    pub fn letter(self) -> char {
        match self {
            WeaponKind::Rifle => 'R',
            WeaponKind::Machine => 'M',
            WeaponKind::Spread => 'S',
            WeaponKind::Laser => 'L',
            WeaponKind::Rapid => 'R',
        }
    }
    pub fn stats(self) -> WeaponStats {
        match self {
            WeaponKind::Rifle => WeaponStats {
                cooldown: 0.155,
                damage: 1,
                speed: 34.0,
                count: 1,
                spread: 0.0,
                pierce: 0,
                bullet_mat: BulletMat::Rifle,
                sfx: "shoot_rifle",
                bullet_scale: 1.0,
                color: FxColor::Yellow,
            },
            WeaponKind::Machine => WeaponStats {
                cooldown: 0.075,
                damage: 1,
                speed: 36.0,
                count: 1,
                spread: 0.035,
                pierce: 0,
                bullet_mat: BulletMat::Machine,
                sfx: "shoot_rifle",
                bullet_scale: 0.95,
                color: FxColor::Orange,
            },
            WeaponKind::Spread => WeaponStats {
                cooldown: 0.23,
                damage: 1,
                speed: 30.0,
                count: 5,
                spread: 0.26,
                pierce: 0,
                bullet_mat: BulletMat::Spread,
                sfx: "shoot_spread",
                bullet_scale: 1.1,
                color: FxColor::Orange,
            },
            WeaponKind::Laser => WeaponStats {
                cooldown: 0.26,
                damage: 2,
                speed: 56.0,
                count: 1,
                spread: 0.0,
                pierce: 2,
                bullet_mat: BulletMat::Laser,
                sfx: "shoot_laser",
                bullet_scale: 1.75,
                color: FxColor::Cyan,
            },
            WeaponKind::Rapid => WeaponStats {
                cooldown: 0.048,
                damage: 1,
                speed: 40.0,
                count: 1,
                spread: 0.03,
                pierce: 0,
                bullet_mat: BulletMat::Rapid,
                sfx: "shoot_rifle",
                bullet_scale: 0.85,
                color: FxColor::Green,
            },
        }
    }
}

#[derive(Component)]
pub struct Player {
    pub vel: Vec2,
    pub on_ground: bool,
    pub facing: f32,
    pub aim: f32,
    pub prone: bool,
    pub weapon: WeaponKind,
    pub fire_cd: f32,
    pub invuln: f32,
    pub alive: bool,
    pub run_phase: f32,
    pub muzzle_t: f32,
    pub coyote: f32,
    pub died_t: f32,
    pub shots_fired: u32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            vel: Vec2::ZERO,
            on_ground: true,
            facing: 1.0,
            aim: -FRAC_PI_2,
            prone: false,
            weapon: WeaponKind::Rifle,
            fire_cd: 0.0,
            invuln: 1.2,
            alive: true,
            run_phase: 0.0,
            muzzle_t: 0.0,
            coyote: 0.0,
            died_t: 0.0,
            shots_fired: 0,
        }
    }
}

impl Player {
    /// Rectangle de collision (x_min, x_max, y_min, y_max)
    pub fn hitbox(&self, pos: Vec3) -> (f32, f32, f32, f32) {
        if self.prone {
            (pos.x - 0.45, pos.x + 0.45, pos.y, pos.y + 0.95)
        } else {
            (pos.x - PLAYER_HALF_W, pos.x + PLAYER_HALF_W, pos.y, pos.y + 1.85)
        }
    }
}

/// Inflige des dégâts au joueur (si vulnérable). Retourne true si touché.
pub fn damage_player(p: &mut Player, game: &mut Game, sfx: &mut SfxQueue) -> bool {
    if !p.alive || p.invuln > 0.0 || game.respawn_t > 0.0 || game.god || game.cheat {
        return false;
    }
    p.alive = false;
    p.died_t = 0.0;
    p.vel = Vec2::ZERO;
    p.prone = false;
    p.invuln = 0.0;
    game.lives = game.lives.saturating_sub(1);
    game.respawn_t = if game.lives == 0 { 2.1 } else { 1.5 };
    game.shake = game.shake.max(0.7);
    game.flash(Color::srgba(1.0, 0.12, 0.08, 1.0), 0.42);
    sfx.push("player_die", 1.0);
    true
}

pub fn input_and_move(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    _cli: Res<Cli>,
    level: Res<Level>,
    mut game: ResMut<Game>,
    mut sfx: ResMut<SfxQueue>,
    mut auto: ResMut<AutoPilot>,
    fx_assets: Res<FxAssets>,
    mut commands: Commands,
    mut q: Query<(&mut Player, &mut Transform, &mut Visibility), With<Player>>,
) {
    let dt = time.delta_secs().min(1.0 / 20.0);
    let Ok((mut p, mut tf, mut vis)) = q.single_mut() else { return };

    p.fire_cd -= dt;
    p.muzzle_t = (p.muzzle_t - dt).max(0.0);
    if p.invuln > 0.0 {
        p.invuln -= dt;
    }
    if game.god || game.cheat {
        p.invuln = 0.0;
    }

    // Mort : animation + on attend la réapparition (gérée par logic_system)
    if !p.alive {
        p.died_t += dt;
        *vis = Visibility::Inherited;
        return;
    }

    // ---------- entrées
    let mut left = keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::KeyQ);
    let mut right = keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD);
    let mut up = keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::KeyZ);
    let mut down = keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS);
    let mut jump_pressed = keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyK);
    let mut fire = keys.pressed(KeyCode::KeyX) || keys.pressed(KeyCode::KeyJ);

    if game.autoplay {
        auto.t += dt;
        auto.jump_t += dt;
        let max_x = if game.boss_active { 198.0 } else { 211.0 };
        if tf.translation.x > max_x {
            auto.dir_t = -1.0;
        } else if tf.translation.x < max_x - 4.0 {
            auto.dir_t = 1.0;
        }
        right = auto.dir_t >= 0.0;
        left = auto.dir_t < 0.0;
        fire = true;
        up = false;
        down = false;
        if auto.jump_t > 1.05 {
            auto.jump_t = 0.0;
            jump_pressed = true;
        }
        // saute aussi quand un trou approche
        if p.on_ground {
            let ahead = tf.translation.x + 0.9 * p.facing;
            if level.top_at(ahead).is_none() && auto.jump_t > 0.35 {
                jump_pressed = true;
                auto.jump_t = 0.0;
            }
        }
    }

    // ---------- visée / posture
    let moving_input = (right as i32 - left as i32) as f32;
    let mut aim = -FRAC_PI_2;
    let mut prone = false;
    if up {
        aim = if moving_input != 0.0 { -3.0 * FRAC_PI_4 } else { -PI };
    } else if down {
        if p.on_ground {
            prone = true;
        } else {
            aim = if moving_input != 0.0 { -FRAC_PI_4 } else { 0.0 };
        }
    }
    p.aim = aim;
    p.prone = prone;

    if moving_input != 0.0 && !prone {
        p.facing = moving_input.signum();
    }

    // ---------- déplacement horizontal
    let target_vx = if prone { 0.0 } else { moving_input * RUN_SPEED };
    let accel = if p.on_ground { 75.0 } else { 48.0 };
    let dv = target_vx - p.vel.x;
    let max_dv = accel * dt;
    p.vel.x += dv.clamp(-max_dv, max_dv);
    let mut x = tf.translation.x + p.vel.x * dt;
    if game.boss_active && !game.boss_dead {
        x = x.clamp(184.2, 200.5);
    } else {
        x = x.clamp(PLAYER_MIN_X, LEVEL_END_X - 0.4);
    }
    let prev_y = tf.translation.y;
    let mut y = prev_y;

    // ---------- saut / gravité / plateformes
    let mut jumped = false;
    if jump_pressed && (p.on_ground || p.coyote > 0.0) && game.respawn_t <= 0.0 {
        p.vel.y = JUMP_VEL;
        p.on_ground = false;
        p.coyote = 0.0;
        jumped = true;
        p.prone = false;
        sfx.push("jump", 0.7);
    }
    if jumped {
        p.vel.y -= GRAVITY * dt;
        y = prev_y + p.vel.y * dt;
        p.run_phase = 0.0;
    } else if p.on_ground {
        // vérifie qu'on a toujours du sol sous les pieds
        match level.top_below(x, prev_y + 0.06) {
            Some(top) if (top - prev_y).abs() <= 0.08 => {
                y = top;
                p.vel.y = 0.0;
            }
            _ => {
                p.on_ground = false;
                p.coyote = 0.1;
                p.vel.y = 0.0;
                if level.top_below(x, prev_y + 0.06).is_none() {
                    p.coyote = 0.1;
                }
            }
        }
    }
    if !p.on_ground && !jumped {
        p.coyote = (p.coyote - dt).max(0.0);
        p.vel.y = (p.vel.y - GRAVITY * dt).max(-26.0);
        let new_y = prev_y + p.vel.y * dt;
        if p.vel.y <= 0.0 {
            if let Some(top) = level.landing(x, prev_y, new_y) {
                y = top;
                p.vel.y = 0.0;
                p.on_ground = true;
                p.coyote = 0.0;
                if game.shake < 0.05 {
                    game.shake = 0.05;
                }
            } else {
                y = new_y;
            }
        } else {
            y = new_y;
        }
    }

    tf.translation.x = x;
    tf.translation.y = y;
    tf.translation.z = 0.0;
    tf.rotation = facing_rot(p.facing);

    // animation de course
    let running = p.on_ground && p.vel.x.abs() > 0.5 && !p.prone;
    if running {
        p.run_phase += dt * 10.5 * (p.vel.x.abs() / RUN_SPEED);
    } else {
        p.run_phase = 0.0;
    }

    // chute dans l'eau / le vide
    if y < -2.15 && game.respawn_t <= 0.0 {
        let hit = crate::level::WATER_Y;
        fx::spawn_splash(&mut commands, &fx_assets, Vec3::new(x, hit + 0.1, 0.4), 1.0);
        game.shake = game.shake.max(0.3);
        if game.cheat || game.god {
            // mode cheat / invincible : pas de mort, on est ramené au checkpoint
            let cx = game.checkpoint;
            teleport_player(&mut p, &mut tf, cx, 0.0, 0.6);
            game.banner("TÉLÉPORTÉ AU CHECKPOINT (CHEAT)", 1.4);
            return;
        }
        if damage_player(&mut p, &mut game, &mut sfx) {
            // l'animation de chute commence au-dessus de l'eau
            tf.translation.y = prev_y.min(-1.2);
            p.died_t = 0.5;
            return;
        }
    }

    // clignotement d'invulnérabilité
    if p.invuln > 0.0 && !game.god && !game.cheat {
        *vis = if ((p.invuln * 16.0) as i32) % 2 == 0 { Visibility::Hidden } else { Visibility::Inherited };
    } else {
        *vis = Visibility::Inherited;
    }

    // ---------- tir
    if fire && p.fire_cd <= 0.0 && game.respawn_t <= 0.0 {
        let st = p.weapon.stats();
        let cheat = game.cheat;
        // mode cheat : cadence doublée, dégâts +1, projectiles 25 % plus rapides
        p.fire_cd = st.cooldown * if cheat { 0.5 } else { 1.0 };
        let bullet_damage = st.damage + if cheat { 1 } else { 0 };
        let bullet_speed = st.speed * if cheat { 1.25 } else { 1.0 };
        p.muzzle_t = 0.08;
        p.shots_fired += 1;
        let muzzle = hero_muzzle_world(&tf, p.aim, p.prone);
        let base_dir = hero_aim_dir(p.facing, p.aim).normalize_or_zero();
        let base_angle = base_dir.y.atan2(base_dir.x);
        for i in 0..st.count {
            let off = if st.count > 1 {
                -st.spread + 2.0 * st.spread * (i as f32) / ((st.count - 1) as f32)
            } else {
                // léger imprécision pour certaines armes
                if st.spread > 0.0 {
                    ((i as f32 * 7.13 + p.shots_fired as f32 * 3.7).sin()) * st.spread
                } else {
                    0.0
                }
            };
            let a = base_angle + off;
            let dir = Vec2::new(a.cos(), a.sin());
            spawn_bullet(
                &mut commands,
                &fx_assets,
                Vec2::new(muzzle.x, muzzle.y),
                dir,
                bullet_speed,
                bullet_damage,
                Team::Player,
                st.bullet_mat,
                st.pierce,
                st.bullet_scale,
            );
        }
        fx::spawn_muzzle(&mut commands, &fx_assets, muzzle, base_dir, st.color);
        sfx.push(st.sfx, 0.85);
        if p.weapon == WeaponKind::Spread {
            game.shake = game.shake.max(0.06);
        }
    }
}

/// Téléporte le joueur (checkpoint / respawn / scène de démo) sans réinitialiser ses vies.
pub fn teleport_player(p: &mut Player, tf: &mut Transform, x: f32, y: f32, invuln: f32) {
    p.vel = Vec2::ZERO;
    p.on_ground = true;
    p.prone = false;
    p.alive = true;
    p.died_t = 0.0;
    p.invuln = invuln;
    p.aim = -FRAC_PI_2;
    p.facing = 1.0;
    p.run_phase = 0.0;
    tf.translation = Vec3::new(x, y, 0.0);
    tf.rotation = facing_rot(1.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_stats_are_consistent() {
        assert!(WeaponKind::Machine.stats().cooldown < WeaponKind::Rifle.stats().cooldown);
        assert!(WeaponKind::Rapid.stats().cooldown < WeaponKind::Machine.stats().cooldown);
        assert_eq!(WeaponKind::Spread.stats().count, 5);
        assert_eq!(WeaponKind::Laser.stats().pierce, 2);
        assert_eq!(WeaponKind::Laser.stats().damage, 2);
        assert_eq!(WeaponKind::from_letter('S'), WeaponKind::Spread);
        assert_eq!(WeaponKind::from_letter('M'), WeaponKind::Machine);
        assert_eq!(WeaponKind::from_letter('L'), WeaponKind::Laser);
        assert_eq!(WeaponKind::from_letter('?'), WeaponKind::Rifle);
        for w in [WeaponKind::Rifle, WeaponKind::Machine, WeaponKind::Spread, WeaponKind::Laser, WeaponKind::Rapid] {
            let st = w.stats();
            assert!(st.cooldown > 0.0 && st.speed > 0.0 && st.count >= 1 && st.damage >= 1);
            assert!(!w.name().is_empty());
        }
    }

    #[test]
    fn damage_rules() {
        let mut game = Game::default();
        let mut sfx = SfxQueue::default();
        let mut p = Player::default();
        p.invuln = 0.0;
        // invulnérable : rien ne se passe
        p.invuln = 1.0;
        assert!(!damage_player(&mut p, &mut game, &mut sfx));
        assert_eq!(game.lives, 3);
        // god mode : rien ne se passe
        p.invuln = 0.0;
        game.god = true;
        assert!(!damage_player(&mut p, &mut game, &mut sfx));
        // touché : une vie perdue, respawn programmé
        game.god = false;
        assert!(damage_player(&mut p, &mut game, &mut sfx));
        assert_eq!(game.lives, 2);
        assert!(!p.alive);
        assert!(game.respawn_t > 0.0);
        // pas de double mort pendant l'animation
        assert!(!damage_player(&mut p, &mut game, &mut sfx));
        // mode cheat : aucune touche
        let mut pc = Player::default();
        pc.invuln = 0.0;
        let mut gc = Game::default();
        gc.cheat = true;
        assert!(!damage_player(&mut pc, &mut gc, &mut sfx));
        assert!(pc.alive);
        assert_eq!(gc.lives, 3);
        // dernière vie : délai plus long avant Game Over
        let mut p2 = Player::default();
        p2.invuln = 0.0;
        let mut g2 = Game::default();
        g2.lives = 1;
        assert!(damage_player(&mut p2, &mut g2, &mut sfx));
        assert_eq!(g2.lives, 0);
        assert!(g2.respawn_t > 1.9);
    }

    #[test]
    fn hitbox_changes_when_prone() {
        let mut p = Player::default();
        let pos = Vec3::new(3.0, 1.0, 0.0);
        let (_, _, y0, y1) = p.hitbox(pos);
        assert!((y1 - y0 - 1.85).abs() < 1e-4);
        p.prone = true;
        let (_, _, y0, y1) = p.hitbox(pos);
        assert!((y1 - y0 - 0.95).abs() < 1e-4);
    }
}
