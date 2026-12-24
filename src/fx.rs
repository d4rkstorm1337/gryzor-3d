//! Particules (sprites additifs, fumée), explosions, flashs de bouche, éclaboussures.
use bevy::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::assets::{FxAssets, FxColor};
use crate::rig::Dynamic;

static RNG_STATE: AtomicU32 = AtomicU32::new(0x9E37_79B9);

pub fn rnd() -> f32 {
    let mut x = RNG_STATE.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    RNG_STATE.store(x, Ordering::Relaxed);
    (x & 0x00FF_FFFF) as f32 / 0x0100_0000 as f32
}

pub fn rnd_range(a: f32, b: f32) -> f32 {
    a + (b - a) * rnd()
}

#[derive(Component)]
pub struct Particle {
    pub vel: Vec3,
    pub life: f32,
    pub max_life: f32,
    pub gravity: f32,
    pub drag: f32,
    pub size0: f32,
    pub size1: f32,
    pub rot: f32,
    pub rot_speed: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_particle(
    commands: &mut Commands,
    fx: &FxAssets,
    pos: Vec3,
    color: FxColor,
    vel: Vec3,
    life: f32,
    size0: f32,
    size1: f32,
    gravity: f32,
    drag: f32,
    rot: f32,
    rot_speed: f32,
) {
    commands.spawn((
        Dynamic,
        Particle {
            vel,
            life,
            max_life: life,
            gravity,
            drag,
            size0,
            size1,
            rot,
            rot_speed,
        },
        Mesh3d(fx.quad.clone()),
        MeshMaterial3d(fx.glow_mat(color)),
        Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_z(rot))
            .with_scale(Vec3::new(size0.max(0.001), size0.max(0.001), 1.0)),
    ));
}

pub fn spawn_muzzle(commands: &mut Commands, fx: &FxAssets, pos: Vec3, dir: Vec2, color: FxColor) {
    let p = Vec3::new(pos.x + dir.x * 0.18, pos.y + dir.y * 0.18, 0.55);
    spawn_particle(commands, fx, p, color, Vec3::new(dir.x * 2.0, dir.y * 2.0, 0.0), 0.055, 0.55, 1.0, 0.0, 0.0, rnd() * 6.28, 0.0);
    spawn_particle(commands, fx, p, FxColor::White, Vec3::ZERO, 0.04, 0.3, 0.5, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..2 {
        let v = Vec3::new(dir.x * rnd_range(3.0, 7.0) + rnd_range(-1.5, 1.5), dir.y * rnd_range(3.0, 7.0) + rnd_range(-1.0, 1.5), 0.0);
        spawn_particle(commands, fx, p, color, v, rnd_range(0.12, 0.22), 0.32, 0.08, 6.0, 1.0, rnd() * 6.0, 0.0);
    }
}

pub fn spawn_sparks(commands: &mut Commands, fx: &FxAssets, pos: Vec2, color: FxColor, count: usize, speed: f32, scale: f32) {
    for i in 0..count {
        let a = if count > 1 { (i as f32 / count as f32) * 6.28 + rnd() * 0.8 } else { rnd() * 6.28 };
        let sp = speed * rnd_range(0.35, 1.0);
        let v = Vec3::new(a.cos() * sp, a.sin() * sp, rnd_range(-0.5, 1.0));
        spawn_particle(
            commands,
            fx,
            Vec3::new(pos.x, pos.y, 0.6),
            color,
            v,
            rnd_range(0.18, 0.42),
            0.36 * scale,
            0.08,
            9.0,
            1.5,
            rnd() * 6.28,
            rnd_range(-4.0, 4.0),
        );
    }
}

pub fn spawn_impact(commands: &mut Commands, fx: &FxAssets, pos: Vec2, color: FxColor) {
    spawn_particle(commands, fx, Vec3::new(pos.x, pos.y, 0.55), FxColor::White, Vec3::ZERO, 0.06, 0.32, 0.62, 0.0, 0.0, 0.0, 0.0);
    spawn_sparks(commands, fx, pos, color, 4, 5.0, 0.7);
}

pub fn spawn_splash(commands: &mut Commands, fx: &FxAssets, pos: Vec3, scale: f32) {
    spawn_particle(commands, fx, pos + Vec3::new(0.0, 0.0, 0.6), FxColor::Cyan, Vec3::ZERO, 0.3, 1.6 * scale, 2.6 * scale, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..12 {
        let v = Vec3::new(rnd_range(-3.5, 3.5) * scale, rnd_range(3.0, 9.0) * scale, rnd_range(0.0, 0.8));
        spawn_particle(commands, fx, pos + Vec3::new(rnd_range(-0.6, 0.6), 0.0, 0.7), FxColor::White, v, rnd_range(0.45, 0.9), 0.32 * scale, 0.08, 17.0, 0.5, rnd() * 6.0, 0.0);
    }
}

pub fn spawn_explosion(commands: &mut Commands, fx: &FxAssets, pos: Vec3, scale: f32) {
    // cœur lumineux
    spawn_particle(commands, fx, pos + Vec3::new(0.0, 0.0, 0.8), FxColor::Orange, Vec3::new(0.0, 0.6, 0.0), 0.22, 2.6 * scale, 4.4 * scale, 0.0, 0.0, rnd() * 6.28, 0.0);
    spawn_particle(commands, fx, pos + Vec3::new(0.0, 0.0, 0.9), FxColor::Yellow, Vec3::ZERO, 0.12, 1.8 * scale, 2.8 * scale, 0.0, 0.0, rnd() * 6.28, 0.0);
    // étincelles
    let n = (14.0 * scale).clamp(8.0, 30.0) as usize;
    for _ in 0..n {
        let a = rnd() * 6.28;
        let sp = rnd_range(2.5, 9.5) * scale;
        let v = Vec3::new(a.cos() * sp, a.sin() * sp + 2.0 * scale, rnd_range(-1.0, 2.0));
        let col = match (rnd() * 3.0) as u32 {
            0 => FxColor::Orange,
            1 => FxColor::Yellow,
            _ => FxColor::Red,
        };
        spawn_particle(commands, fx, pos + Vec3::new(0.0, 0.0, 0.7), col, v, rnd_range(0.35, 0.9), 0.55 * scale, 0.08, 10.0, 1.8, rnd() * 6.28, rnd_range(-5.0, 5.0));
    }
    // fumée
    let ns = (5.0 * scale).clamp(3.0, 9.0) as usize;
    for _ in 0..ns {
        let v = Vec3::new(rnd_range(-1.4, 1.4) * scale, rnd_range(1.0, 2.8) * scale, rnd_range(-0.2, 0.6));
        spawn_particle(
            commands,
            fx,
            pos + Vec3::new(rnd_range(-0.4, 0.4) * scale, rnd_range(-0.2, 0.4) * scale, rnd_range(0.1, 0.6)),
            FxColor::Smoke,
            v,
            rnd_range(0.8, 1.4),
            0.9 * scale,
            2.1 * scale,
            -0.6,
            1.2,
            rnd() * 6.28,
            rnd_range(-0.6, 0.6),
        );
    }
    // éclats sombres
    for _ in 0..(4.0 * scale).clamp(2.0, 10.0) as usize {
        let a = rnd() * 6.28;
        let sp = rnd_range(3.0, 8.0) * scale;
        let v = Vec3::new(a.cos() * sp, a.sin() * sp + 3.0, rnd_range(0.1, 1.0));
        spawn_particle(commands, fx, pos + Vec3::new(0.0, 0.0, 0.75), FxColor::Red, v, rnd_range(0.5, 1.0), 0.24 * scale, 0.06, 16.0, 0.8, rnd() * 6.28, rnd_range(-8.0, 8.0));
    }
}

pub fn spawn_powerup_burst(commands: &mut Commands, fx: &FxAssets, pos: Vec3) {
    spawn_particle(commands, fx, pos, FxColor::Cyan, Vec3::ZERO, 0.35, 1.4, 3.2, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..10 {
        let a = rnd() * 6.28;
        let sp = rnd_range(2.0, 5.5);
        spawn_particle(commands, fx, pos, FxColor::Yellow, Vec3::new(a.cos() * sp, a.sin() * sp, 0.0), rnd_range(0.3, 0.6), 0.35, 0.06, 2.0, 1.5, rnd() * 6.0, 0.0);
    }
}

pub fn spawn_pickup_burst(commands: &mut Commands, fx: &FxAssets, pos: Vec3, color: FxColor) {
    spawn_particle(commands, fx, pos, color, Vec3::ZERO, 0.3, 1.0, 2.4, 0.0, 0.0, 0.0, 0.0);
    for _ in 0..8 {
        let a = rnd() * 6.28;
        let sp = rnd_range(1.5, 4.0);
        spawn_particle(commands, fx, pos, color, Vec3::new(a.cos() * sp, a.sin() * sp, 0.0), rnd_range(0.25, 0.5), 0.3, 0.05, -1.0, 1.0, rnd() * 6.0, 0.0);
    }
}

pub fn particles_update(
    time: Res<Time>,
    mut commands: Commands,
    mut q: Query<(Entity, &mut Particle, &mut Transform)>,
) {
    let dt = time.delta_secs().min(1.0 / 20.0);
    for (e, mut p, mut tf) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        let t = 1.0 - (p.life / p.max_life).clamp(0.0, 1.0); // 0 → 1
        p.vel.y -= p.gravity * dt;
        let drag = (1.0 - p.drag * dt).clamp(0.0, 1.0);
        p.vel *= drag;
        tf.translation += p.vel * dt;
        p.rot += p.rot_speed * dt;
        let size = p.size0 + (p.size1 - p.size0) * t;
        let env = if t > 0.72 { ((1.0 - t) / 0.28).clamp(0.0, 1.0) } else { 1.0 };
        let s = (size * env).max(0.001);
        tf.scale = Vec3::new(s, s, 1.0);
        tf.rotation = Quat::from_rotation_z(p.rot);
    }
}
