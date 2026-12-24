//! Rigs articulés (squelettes rigides animés par code) pour le héros, les ennemis, le boss, les tourelles, drones et pods.
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

use crate::assets::{spawn_glb, GameAssets};
use crate::enemies::Enemy;
use crate::player::Player;
use crate::Game;

pub const HIP_H: f32 = 0.88;
pub const SHOULDER_Y: f32 = 0.59;
pub const SHOULDER_X: f32 = 0.38;
pub const HEAD_LOCAL_Y: f32 = 0.73;
pub const ARM_LEN: f32 = 0.68;
pub const GUN_MUZZLE_LOCAL: Vec3 = Vec3::new(0.0, 0.035, 0.88);
pub const TURRET_PIVOT_Y: f32 = 1.15;
pub const BOSS_BODY_Y: f32 = 2.25;
pub const BOSS_CANNON_MUZZLE_Z: f32 = 2.05;

/// Marqueur des entités de gameplay (détruites à chaque nouvelle partie).
#[derive(Component)]
pub struct Dynamic;

#[derive(Component, Clone)]
pub struct HeroRig {
    pub torso: Entity,
    pub head: Entity,
    pub arm_r: Entity,
    pub arm_l: Entity,
    pub leg_r: Entity,
    pub leg_l: Entity,
    pub gun: Entity,
}

#[derive(Component)]
pub struct SoldierRig {
    pub torso: Entity,
    pub head: Entity,
    pub arm_r: Entity,
    pub arm_l: Entity,
    pub leg_r: Entity,
    pub leg_l: Entity,
    pub gun: Entity,
    pub aim: f32,
    pub phase: f32,
    pub moving: bool,
}

#[derive(Component)]
pub struct TurretRig {
    pub gun: Entity,
    pub aim_yaw: f32,
    pub aim_pitch: f32,
}

#[derive(Component)]
pub struct DroneRig {
    pub body: Entity,
    pub rotor_l: Entity,
    pub rotor_r: Entity,
}

#[derive(Component)]
pub struct BossRig {
    pub body: Entity,
    pub leg_l: Entity,
    pub leg_r: Entity,
    pub cannon: Entity,
    pub arm: Entity,
    pub aim_pitch: f32,
    pub walk: f32,
    pub moving: bool,
}

#[derive(Component)]
pub struct PodRig {
    pub model: Entity,
}

pub fn facing_rot(facing: f32) -> Quat {
    Quat::from_rotation_y(if facing >= 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 })
}

/// Pose du héros : (y torse, position locale de la main droite dans la racine, rotation du fusil dans la racine)
pub fn hero_pose(aim: f32, prone: bool, bob: f32) -> (f32, Vec3, Quat) {
    let torso_y = if prone { 0.36 } else { HIP_H + bob };
    let z_off = if prone { 0.22 } else { 0.0 };
    let hand = Vec3::new(
        -SHOULDER_X,
        SHOULDER_Y - ARM_LEN * aim.cos() + torso_y,
        z_off - ARM_LEN * aim.sin(),
    );
    (torso_y, hand, Quat::from_rotation_x(aim + FRAC_PI_2))
}

/// Position monde du canon du héros (pour faire apparaître balles et flash).
pub fn hero_muzzle_world(root: &Transform, aim: f32, prone: bool) -> Vec3 {
    let (_, hand, gun_rot) = hero_pose(aim, prone, 0.0);
    root.transform_point(hand + gun_rot * GUN_MUZZLE_LOCAL)
}

/// Direction monde de tir du héros (vecteur unitaire X/Y).
pub fn hero_aim_dir(facing: f32, aim: f32) -> Vec2 {
    // direction locale du canon = gun_rot * +Z ; le root tourne de ±90° autour de Y
    // locale : (0, -sin(aim+π/2), cos(aim+π/2)) = (0, -cos(aim), -sin(aim))
    let ly = -aim.cos();
    let lz = -aim.sin();
    Vec2::new(facing * lz, ly)
}

pub fn spawn_hero_rig(commands: &mut Commands, assets: &GameAssets, pos: Vec3) -> (Entity, HeroRig) {
    let root = commands
        .spawn((
            Player::default(),
            Dynamic,
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
            Visibility::default(),
            Name::new("HeroRoot"),
        ))
        .id();
    let torso = spawn_glb(commands, assets, "hero_torso", Transform::from_xyz(0.0, HIP_H, 0.0), Some(root), "hero_torso");
    let head = spawn_glb(commands, assets, "hero_head", Transform::from_xyz(0.0, HEAD_LOCAL_Y, 0.0), Some(torso), "hero_head");
    let arm_r = spawn_glb(commands, assets, "hero_arm", Transform::from_xyz(-SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)), Some(torso), "hero_arm_r");
    let arm_l = spawn_glb(commands, assets, "hero_arm", Transform::from_xyz(SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)), Some(torso), "hero_arm_l");
    let leg_r = spawn_glb(commands, assets, "hero_leg", Transform::from_xyz(-0.16, HIP_H, 0.0), Some(root), "hero_leg_r");
    let leg_l = spawn_glb(commands, assets, "hero_leg", Transform::from_xyz(0.16, HIP_H, 0.0), Some(root), "hero_leg_l");
    let (_, hand, gun_rot) = hero_pose(-FRAC_PI_2, false, 0.0);
    let gun = spawn_glb(commands, assets, "hero_rifle", Transform::from_translation(hand).with_rotation(gun_rot), Some(root), "hero_rifle");
    let rig = HeroRig { torso, head, arm_r, arm_l, leg_r, leg_l, gun };
    commands.entity(root).insert(rig.clone());
    (root, rig)
}

pub fn spawn_soldier_rig(commands: &mut Commands, assets: &GameAssets, pos: Vec3, facing: f32) -> (Entity, SoldierRig) {
    let root = commands
        .spawn((
            Transform::from_translation(pos).with_rotation(facing_rot(facing)),
            Visibility::default(),
            Dynamic,
            Name::new("SoldierRoot"),
        ))
        .id();
    let torso = spawn_glb(commands, assets, "soldier_torso", Transform::from_xyz(0.0, HIP_H, 0.0), Some(root), "soldier_torso");
    let head = spawn_glb(commands, assets, "soldier_head", Transform::from_xyz(0.0, HEAD_LOCAL_Y, 0.0), Some(torso), "soldier_head");
    let arm_r = spawn_glb(commands, assets, "soldier_arm", Transform::from_xyz(-SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)), Some(torso), "soldier_arm_r");
    let arm_l = spawn_glb(commands, assets, "soldier_arm", Transform::from_xyz(SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)), Some(torso), "soldier_arm_l");
    let leg_r = spawn_glb(commands, assets, "soldier_leg", Transform::from_xyz(-0.16, HIP_H, 0.0), Some(root), "soldier_leg_r");
    let leg_l = spawn_glb(commands, assets, "soldier_leg", Transform::from_xyz(0.16, HIP_H, 0.0), Some(root), "soldier_leg_l");
    let (_, hand, gun_rot) = hero_pose(-FRAC_PI_2, false, 0.0);
    let gun = spawn_glb(commands, assets, "hero_rifle", Transform::from_translation(hand).with_rotation(gun_rot), Some(root), "soldier_rifle");
    let rig = SoldierRig {
        torso,
        head,
        arm_r,
        arm_l,
        leg_r,
        leg_l,
        gun,
        aim: -FRAC_PI_2,
        phase: 0.0,
        moving: false,
    };
    commands.entity(root).insert(rig);
    (root, SoldierRig { torso, head, arm_r, arm_l, leg_r, leg_l, gun, aim: -FRAC_PI_2, phase: 0.0, moving: false })
}

pub fn spawn_turret_rig(commands: &mut Commands, assets: &GameAssets, pos: Vec3) -> (Entity, TurretRig) {
    let root = commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::default(),
            Dynamic,
            Name::new("TurretRoot"),
        ))
        .id();
    spawn_glb(commands, assets, "turret_base", Transform::IDENTITY, Some(root), "turret_base");
    let gun = spawn_glb(commands, assets, "turret_gun", Transform::from_xyz(0.0, TURRET_PIVOT_Y, 0.0), Some(root), "turret_gun");
    // le canon de la tourelle pointe vers +Z : on oriente la base vers +X par défaut via yaw=π/2
    let rig = TurretRig { gun, aim_yaw: FRAC_PI_2, aim_pitch: 0.0 };
    commands.entity(root).insert(rig);
    (root, TurretRig { gun, aim_yaw: FRAC_PI_2, aim_pitch: 0.0 })
}

pub fn spawn_drone_rig(commands: &mut Commands, assets: &GameAssets, pos: Vec3, facing: f32) -> (Entity, DroneRig) {
    let root = commands
        .spawn((
            Transform::from_translation(pos).with_rotation(facing_rot(facing)),
            Visibility::default(),
            Dynamic,
            Name::new("DroneRoot"),
        ))
        .id();
    let body = spawn_glb(commands, assets, "drone_body", Transform::IDENTITY, Some(root), "drone_body");
    let rotor_l = spawn_glb(commands, assets, "drone_rotor", Transform::from_xyz(0.43, 0.37, 0.0), Some(body), "drone_rotor_l");
    let rotor_r = spawn_glb(commands, assets, "drone_rotor", Transform::from_xyz(-0.43, 0.37, 0.0), Some(body), "drone_rotor_r");
    let rig = DroneRig { body, rotor_l, rotor_r };
    commands.entity(root).insert(rig);
    (root, DroneRig { body, rotor_l, rotor_r })
}

pub fn spawn_boss_rig(commands: &mut Commands, assets: &GameAssets, pos: Vec3) -> (Entity, BossRig) {
    let root = commands
        .spawn((
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(-FRAC_PI_2)),
            Visibility::default(),
            Dynamic,
            Name::new("BossRoot"),
        ))
        .id();
    let body = spawn_glb(commands, assets, "boss_body", Transform::from_xyz(0.0, BOSS_BODY_Y, 0.0), Some(root), "boss_body");
    let leg_l = spawn_glb(commands, assets, "boss_leg", Transform::from_xyz(0.82, BOSS_BODY_Y - 0.12, 0.0), Some(root), "boss_leg_l");
    let leg_r = spawn_glb(commands, assets, "boss_leg", Transform::from_xyz(-0.82, BOSS_BODY_Y - 0.12, 0.0), Some(root), "boss_leg_r");
    let cannon = spawn_glb(commands, assets, "boss_cannon", Transform::from_xyz(1.22, BOSS_BODY_Y + 1.22, 0.0), Some(root), "boss_cannon");
    let arm = spawn_glb(commands, assets, "boss_arm", Transform::from_xyz(-1.22, BOSS_BODY_Y + 1.22, 0.0), Some(root), "boss_arm");
    let rig = BossRig { body, leg_l, leg_r, cannon, arm, aim_pitch: 0.1, walk: 0.6, moving: false };
    commands.entity(root).insert(rig);
    (root, BossRig { body, leg_l, leg_r, cannon, arm, aim_pitch: 0.1, walk: 0.6, moving: false })
}

pub fn spawn_pod_rig(commands: &mut Commands, assets: &GameAssets, pos: Vec3) -> (Entity, PodRig) {
    let root = commands.spawn((Transform::from_translation(pos), Visibility::default(), Dynamic, Name::new("PodRoot"))).id();
    let model = spawn_glb(commands, assets, "pod", Transform::IDENTITY, Some(root), "pod_model");
    let rig = PodRig { model };
    commands.entity(root).insert(rig);
    (root, PodRig { model })
}

fn animate_hero(
    parts: &mut Query<&mut Transform, (Without<Player>, Without<Enemy>)>,
    p: &Player,
    rig: &HeroRig,
    tsec: f32,
) {
        let set = |parts: &mut Query<&mut Transform, (Without<Player>, Without<Enemy>)>, e: Entity, tf: Transform| {
            if let Ok(mut t) = parts.get_mut(e) {
                *t = tf;
            }
        };
        if !p.alive {
            // chute héroïque : bascule vers l'arrière
            let k = (p.died_t * 2.2).clamp(0.0, 1.0);
            let ang = 1.45 * k;
            let tors = Transform::from_xyz(0.0, HIP_H - 0.42 * k, -0.25 * k).with_rotation(Quat::from_rotation_x(ang));
            set(parts, rig.torso, tors);
            set(parts, rig.head, Transform::from_xyz(0.0, HEAD_LOCAL_Y, 0.0).with_rotation(Quat::from_rotation_x(-0.5 * k)));
            set(parts, rig.arm_r, Transform::from_xyz(-SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_euler(EulerRot::XYZ, -0.3, 0.0, 1.2 * k)));
            set(parts, rig.arm_l, Transform::from_xyz(SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.2, 0.0, -1.0 * k)));
            set(parts, rig.leg_r, Transform::from_xyz(-0.16, HIP_H, 0.0).with_rotation(Quat::from_rotation_x(-0.35 * k)));
            set(parts, rig.leg_l, Transform::from_xyz(0.16, HIP_H, 0.0).with_rotation(Quat::from_rotation_x(0.4 * k)));
            set(parts, rig.gun, Transform::from_xyz(-0.55, 0.35 + 0.2 * k, 0.3).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.3, 0.4, 1.2 * k)));
            return;
        }
        let speed = p.vel.x.abs();
        let running = p.on_ground && speed > 0.4 && !p.prone;
        let air = !p.on_ground;
        let bob = if running {
            (p.run_phase * 2.0).sin().abs() * 0.055
        } else {
            (tsec * 2.2).sin() * 0.014
        };
        let (torso_y, hand, gun_rot) = hero_pose(p.aim, p.prone, bob);
        let torso_off = if p.prone { Vec3::new(0.0, torso_y, 0.22) } else { Vec3::new(0.0, torso_y, 0.0) };
        let torso_rot = if p.prone {
            Quat::from_rotation_x(1.18)
        } else if air {
            Quat::from_rotation_x(0.10 + (p.vel.y * 0.012).clamp(-0.18, 0.18))
        } else if running {
            Quat::from_euler(EulerRot::XYZ, 0.15, 0.0, (p.run_phase).sin() * 0.05)
        } else {
            Quat::from_rotation_x(0.02)
        };
        set(parts, rig.torso, Transform::from_translation(torso_off).with_rotation(torso_rot));
        // tête : contre-incline pour garder le regard vers l'avant
        let head_rot = if p.prone { Quat::from_rotation_x(-0.85) } else { Quat::from_rotation_x(-torso_rot.to_euler(EulerRot::XYZ).0 * 0.8) };
        set(parts, rig.head, Transform::from_xyz(0.0, HEAD_LOCAL_Y, 0.0).with_rotation(head_rot));

        let arm_r_rot = Quat::from_rotation_x(p.aim);
        let arm_l_rot = Quat::from_rotation_y(-0.55).mul_quat(Quat::from_rotation_x(p.aim + 0.04));
        set(parts, rig.arm_r, Transform::from_xyz(-SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(arm_r_rot));
        set(parts, rig.arm_l, Transform::from_xyz(SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(arm_l_rot));

        let (leg_r_rot, leg_l_rot) = if p.prone {
            (Quat::from_rotation_x(1.35), Quat::from_rotation_x(1.42))
        } else if air {
            (Quat::from_rotation_x(-0.62), Quat::from_rotation_x(0.38))
        } else if running {
            let s = (p.run_phase).sin();
            (Quat::from_rotation_x(s * 0.88), Quat::from_rotation_x(-s * 0.88))
        } else {
            (Quat::IDENTITY, Quat::IDENTITY)
        };
        set(parts, rig.leg_r, Transform::from_xyz(-0.16, HIP_H, 0.0).with_rotation(leg_r_rot));
        set(parts, rig.leg_l, Transform::from_xyz(0.16, HIP_H, 0.0).with_rotation(leg_l_rot));

        let recoil = if p.muzzle_t > 0.0 { -(p.muzzle_t / 0.08) * 0.07 } else { 0.0 };
        let gun_pos = hand + gun_rot * Vec3::new(0.0, 0.0, recoil);
        set(parts, rig.gun, Transform::from_translation(gun_pos).with_rotation(gun_rot));
}

/// Anime toutes les articulations à partir de l'état de jeu (100 % procédural, aucune donnée d'animation externe).
pub fn animate_all(
    time: Res<Time>,
    game: Res<Game>,
    mut parts: Query<&mut Transform, (Without<Player>, Without<Enemy>)>,
    hero_q: Query<(&Player, &HeroRig), With<Player>>,
    soldier_q: Query<(&SoldierRig, &Enemy)>,
    turret_q: Query<(&TurretRig, &Enemy)>,
    drone_q: Query<(&DroneRig, &Enemy)>,
    boss_q: Query<(&BossRig, &Enemy)>,
    pod_q: Query<(&PodRig, &Enemy)>,
) {
    let dt = time.delta_secs();
    let tsec = time.elapsed_secs();

    // ---------------- HÉROS
    if let Ok((p, rig)) = hero_q.single() {
        animate_hero(&mut parts, p, rig, tsec);
    }

    // ---------------- SOLDATS
    for (rig, enemy) in &soldier_q {
        let set = |parts: &mut Query<&mut Transform, (Without<Player>, Without<Enemy>)>, e: Entity, tf: Transform| {
            if let Ok(mut t) = parts.get_mut(e) {
                *t = tf;
            }
        };
        let bob = if rig.moving && enemy.active { (rig.phase * 2.0).sin().abs() * 0.05 } else { (tsec * 1.8 + enemy.home.x).sin() * 0.012 };
        let torso_y = HIP_H + bob;
        let torso_rot = if rig.moving && enemy.active {
            Quat::from_euler(EulerRot::XYZ, 0.13, 0.0, rig.phase.sin() * 0.045)
        } else {
            Quat::from_rotation_x(0.03)
        };
        set(&mut parts, rig.torso, Transform::from_xyz(0.0, torso_y, 0.0).with_rotation(torso_rot));
        set(&mut parts, rig.head, Transform::from_xyz(0.0, HEAD_LOCAL_Y, 0.0).with_rotation(Quat::from_rotation_x(-0.06)));
        let aim = if enemy.active { rig.aim } else { -FRAC_PI_2 - 0.5 };
        set(&mut parts, rig.arm_r, Transform::from_xyz(-SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_rotation_x(aim)));
        set(
            &mut parts,
            rig.arm_l,
            Transform::from_xyz(SHOULDER_X, SHOULDER_Y, 0.0).with_rotation(Quat::from_rotation_y(-0.55).mul_quat(Quat::from_rotation_x(aim + 0.05))),
        );
        let hand = Vec3::new(-SHOULDER_X, SHOULDER_Y - ARM_LEN * aim.cos() + torso_y, -ARM_LEN * aim.sin());
        let gun_rot = Quat::from_rotation_x(aim + FRAC_PI_2);
        set(&mut parts, rig.gun, Transform::from_translation(hand).with_rotation(gun_rot));
        let (lr, ll) = if rig.moving && enemy.active {
            let s = rig.phase.sin();
            (Quat::from_rotation_x(s * 0.8), Quat::from_rotation_x(-s * 0.8))
        } else {
            (Quat::IDENTITY, Quat::IDENTITY)
        };
        set(&mut parts, rig.leg_r, Transform::from_xyz(-0.16, HIP_H, 0.0).with_rotation(lr));
        set(&mut parts, rig.leg_l, Transform::from_xyz(0.16, HIP_H, 0.0).with_rotation(ll));
    }

    // ---------------- TOURELLES
    for (rig, _enemy) in &turret_q {
        if let Ok(mut t) = parts.get_mut(rig.gun) {
            t.translation = Vec3::new(0.0, TURRET_PIVOT_Y, 0.0);
            t.rotation = Quat::from_rotation_y(rig.aim_yaw).mul_quat(Quat::from_rotation_x(rig.aim_pitch));
        }
    }

    // ---------------- DRONES
    for (rig, _enemy) in &drone_q {
        let ang = tsec * 46.0;
        if let Ok(mut t) = parts.get_mut(rig.rotor_l) {
            t.translation = Vec3::new(0.43, 0.37, 0.0);
            t.rotation = Quat::from_rotation_y(ang);
        }
        if let Ok(mut t) = parts.get_mut(rig.rotor_r) {
            t.translation = Vec3::new(-0.43, 0.37, 0.0);
            t.rotation = Quat::from_rotation_y(-ang);
        }
        if let Ok(mut t) = parts.get_mut(rig.body) {
            t.rotation = Quat::from_rotation_z((tsec * 2.4 + _enemy.home.x).sin() * 0.06);
        }
    }

    // ---------------- BOSS
    for (rig, enemy) in &boss_q {
        let set = |parts: &mut Query<&mut Transform, (Without<Player>, Without<Enemy>)>, e: Entity, tf: Transform| {
            if let Ok(mut t) = parts.get_mut(e) {
                *t = tf;
            }
        };
        if game.boss_dead {
            continue;
        }
        let dying = game.boss_dying > 0.0;
        if enemy.hp <= 0 && !dying {
            continue;
        }
        if dying {
            let k = (1.5 - game.boss_dying).clamp(0.0, 1.5);
            let jitter = Vec3::new((tsec * 53.0).sin() * 0.08, (tsec * 41.0).sin() * 0.05, 0.0) * k;
            set(
                &mut parts,
                rig.body,
                Transform::from_translation(Vec3::new(0.0, BOSS_BODY_Y - 0.25 * k, 0.0) + jitter).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.35 * k, 0.0, 0.28 * k)),
            );
            set(&mut parts, rig.cannon, Transform::from_xyz(1.22, BOSS_BODY_Y + 1.22 - 0.2 * k, 0.0).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.5 * k, 0.0, 0.3 * k)));
            set(&mut parts, rig.arm, Transform::from_xyz(-1.22, BOSS_BODY_Y + 1.22 - 0.1 * k, 0.0).with_rotation(Quat::from_rotation_x(0.4 * k)));
            set(&mut parts, rig.leg_l, Transform::from_xyz(0.82, BOSS_BODY_Y - 0.12, 0.0).with_rotation(Quat::from_rotation_x((0.6 * k).min(0.9))));
            set(&mut parts, rig.leg_r, Transform::from_xyz(-0.82, BOSS_BODY_Y - 0.12, 0.0).with_rotation(Quat::from_rotation_x((-0.3 * k).max(-0.5))));
            continue;
        }
        let bob = (rig.walk * 2.0).sin() * 0.05;
        set(&mut parts, rig.body, Transform::from_xyz(0.0, BOSS_BODY_Y + bob, 0.0).with_rotation(Quat::from_rotation_x(0.03 + bob * 0.3)));
        let swing = if rig.moving { (rig.walk).sin() * 0.32 } else { 0.0 };
        set(&mut parts, rig.leg_l, Transform::from_xyz(0.82, BOSS_BODY_Y - 0.12, 0.0).with_rotation(Quat::from_rotation_x(swing)));
        set(&mut parts, rig.leg_r, Transform::from_xyz(-0.82, BOSS_BODY_Y - 0.12, 0.0).with_rotation(Quat::from_rotation_x(-swing)));
        set(
            &mut parts,
            rig.cannon,
            Transform::from_xyz(1.22, BOSS_BODY_Y + 1.22, 0.0).with_rotation(Quat::from_rotation_x(rig.aim_pitch)),
        );
        let arm_sway = (tsec * 1.6).sin() * 0.10;
        set(
            &mut parts,
            rig.arm,
            Transform::from_xyz(-1.22, BOSS_BODY_Y + 1.22, 0.0).with_rotation(Quat::from_rotation_x(-0.25 + arm_sway)),
        );
    }

    // ---------------- PODS
    for (rig, _enemy) in &pod_q {
        if let Ok(mut t) = parts.get_mut(rig.model) {
            t.rotation = Quat::from_rotation_y(tsec * 2.6);
        }
    }
    let _ = (dt, PI);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn hero_aim_directions_are_correct() {
        // face à droite
        assert!(close(hero_aim_dir(1.0, -FRAC_PI_2), Vec2::new(1.0, 0.0)));
        assert!(close(hero_aim_dir(1.0, -PI), Vec2::new(0.0, 1.0)));
        assert!(close(hero_aim_dir(1.0, 0.0), Vec2::new(0.0, -1.0)));
        assert!(close(hero_aim_dir(1.0, -3.0 * PI / 4.0), Vec2::new(0.7071, 0.7071)));
        assert!(close(hero_aim_dir(1.0, -PI / 4.0), Vec2::new(0.7071, -0.7071)));
        // face à gauche
        assert!(close(hero_aim_dir(-1.0, -FRAC_PI_2), Vec2::new(-1.0, 0.0)));
        assert!(close(hero_aim_dir(-1.0, -3.0 * PI / 4.0), Vec2::new(-0.7071, 0.7071)));
    }

    #[test]
    fn gun_rotates_with_aim() {
        let (_, _, rot) = hero_pose(-FRAC_PI_2, false, 0.0);
        let fwd = rot * Vec3::Z;
        assert!((fwd - Vec3::Z).length() < 1e-4);
        let (_, _, rot_up) = hero_pose(-PI, false, 0.0);
        let up = rot_up * Vec3::Z;
        assert!((up.y - 1.0).abs() < 1e-4);
        let (_, _, rot_down) = hero_pose(0.0, false, 0.0);
        let down = rot_down * Vec3::Z;
        assert!((down.y + 1.0).abs() < 1e-4);
    }
}
