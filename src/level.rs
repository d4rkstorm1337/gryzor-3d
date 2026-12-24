//! Données du niveau (plateformes physiques, checkpoints, déclencheurs) et construction du décor 3D.
use bevy::prelude::*;
use std::f32::consts::PI;

use crate::assets::{spawn_glb, GameAssets};

pub const BRIDGE_X0: f32 = 44.0;
pub const BRIDGE_X1: f32 = 70.0;
pub const GAP_X1: f32 = 134.5;
pub const WATER_Y: f32 = -1.55;

/// Checkpoints : (x, titre affiché)
pub const CHECKPOINTS: &[(f32, &str)] = &[
    (8.0, "SECTEUR 1 — JUNGLE"),
    (72.0, "SECTEUR 2 — PONT DE CORDE"),
    (136.2, "SECTEUR 3 — RUINES OUBLIÉES"),
    (181.6, "SECTEUR 4 — ARÈNE DU MARAIS"),
];

/// Pods de power-up : (x déclencheur, lettre de l'arme)
pub const POD_TRIGGERS: &[(f32, char)] = &[
    (11.0, 'S'),
    (72.0, 'M'),
    (136.5, 'L'),
    (157.0, 'R'),
    (176.5, 'M'),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Platform {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
}

impl Platform {
    pub const fn new(x0: f32, x1: f32, y: f32) -> Self {
        Self { x0, x1, y }
    }
    pub fn contains_x(&self, x: f32) -> bool {
        x >= self.x0 && x <= self.x1
    }
}

#[derive(Resource, Clone, Debug)]
pub struct Level {
    pub platforms: Vec<Platform>,
}

impl Level {
    pub fn new() -> Self {
        let mut p = Vec::new();
        // A : jungle (blocs de 8 m centrés en 0,8,16,24,32 → -4..36) + dernier bloc 36..44
        p.push(Platform::new(-4.0, 44.0, 0.0));
        // Pont de corde
        p.push(Platform::new(BRIDGE_X0, BRIDGE_X1, 0.0));
        // B : ruines (70..110)
        p.push(Platform::new(70.0, 110.0, 0.0));
        // C : plates-formes au-dessus de la cascade / du gouffre
        p.push(Platform::new(112.8, 116.4, 0.25));
        p.push(Platform::new(118.7, 121.5, 1.05));
        p.push(Platform::new(123.8, 127.4, 2.00));
        p.push(Platform::new(129.7, 132.5, 1.00));
        // D + arène du boss (134.5..214.5)
        p.push(Platform::new(GAP_X1, 214.5, 0.0));
        Self { platforms: p }
    }

    /// Surface la plus haute sous (ou au niveau de) `y` à la position x.
    pub fn top_below(&self, x: f32, y: f32) -> Option<f32> {
        self.platforms
            .iter()
            .filter(|p| p.contains_x(x) && p.y <= y + 0.02)
            .map(|p| p.y)
            .fold(None, |acc: Option<f32>, v| Some(acc.map_or(v, |a| a.max(v))))
    }

    /// Surface la plus haute à x, quelle que soit sa hauteur.
    pub fn top_at(&self, x: f32) -> Option<f32> {
        self.platforms
            .iter()
            .filter(|p| p.contains_x(x))
            .map(|p| p.y)
            .fold(None, |acc: Option<f32>, v| Some(acc.map_or(v, |a| a.max(v))))
    }

    /// Surface d'atterrissage lors d'une chute : la plus haute sous prev_y traversée par new_y.
    pub fn landing(&self, x: f32, prev_y: f32, new_y: f32) -> Option<f32> {
        self.platforms
            .iter()
            .filter(|p| p.contains_x(x) && prev_y >= p.y - 0.03 && new_y <= p.y)
            .map(|p| p.y)
            .fold(None, |acc: Option<f32>, v| Some(acc.map_or(v, |a| a.max(v))))
    }

    #[allow(dead_code)]
    pub fn is_on_ground(&self, x: f32, y: f32) -> bool {
        self.platforms.iter().any(|p| p.contains_x(x) && (p.y - y).abs() < 0.06)
    }
}

impl Default for Level {
    fn default() -> Self {
        Self::new()
    }
}

pub fn build_level(mut commands: Commands, assets: Res<GameAssets>) {
    let level = Level::new();
    commands.insert_resource(level);

    macro_rules! add {
        ($key:expr, $x:expr, $y:expr, $z:expr, $ry:expr, $sc:expr) => {{
            spawn_glb(
                &mut commands,
                &assets,
                $key,
                Transform::from_xyz($x, $y, $z)
                    .with_rotation(Quat::from_rotation_y($ry))
                    .with_scale(Vec3::splat($sc)),
                None,
                "decor",
            );
        }};
    }

    // ==================== SOL / PONT / PLATEFORMES
    for (i, x) in [0.0f32, 8.0, 16.0, 24.0, 32.0, 40.0].iter().enumerate() {
        let key = if i % 2 == 0 { "ground_block_a" } else { "ground_block_b" };
        add!(key, *x, 0.0, 0.0, 0.0, 1.0);
    }
    for i in 0..13 {
        add!("bridge_segment", 45.0 + i as f32 * 2.0, 0.0, 0.0, 0.0, 1.0);
    }
    for (i, x) in [74.0f32, 82.0, 90.0, 98.0, 106.0].iter().enumerate() {
        let key = if i % 2 == 0 { "ground_block_b" } else { "ground_block_a" };
        add!(key, *x, 0.0, 0.0, 0.0, 1.0);
    }
    // plates-formes du gouffre (échelle x pour coller aux hitbox)
    spawn_glb(&mut commands, &assets, "platform_a", Transform::from_xyz(114.6, 0.25, 0.0).with_rotation(Quat::from_rotation_y(0.05)).with_scale(Vec3::new(0.9, 1.0, 1.0)), None, "decor");
    spawn_glb(&mut commands, &assets, "platform_b", Transform::from_xyz(120.1, 1.05, 0.0).with_rotation(Quat::from_rotation_y(-0.08)).with_scale(Vec3::new(2.8 / 3.0, 1.0, 1.0)), None, "decor");
    spawn_glb(&mut commands, &assets, "platform_a", Transform::from_xyz(125.6, 2.00, 0.0).with_rotation(Quat::from_rotation_y(0.1)).with_scale(Vec3::new(0.9, 1.0, 1.0)), None, "decor");
    spawn_glb(&mut commands, &assets, "platform_b", Transform::from_xyz(131.1, 1.00, 0.0).with_rotation(Quat::from_rotation_y(-0.04)).with_scale(Vec3::new(2.8 / 3.0, 1.0, 1.0)), None, "decor");
    for i in 0..10 {
        let x = 138.5 + i as f32 * 8.0;
        let key = if i % 2 == 0 { "ground_block_a" } else { "ground_block_b" };
        add!(key, x, 0.0, 0.0, 0.0, 1.0);
    }
    // éboulis décoratifs aux extrémités du pont
    add!("ground_edge", 42.2, -0.35, 1.2, 0.0, 0.8);
    add!("ground_edge", 71.8, -0.35, 1.2, PI, 0.8);

    // ==================== SECTEUR A — JUNGLE (0..44)
    add!("palm_a", 3.6, 0.0, -4.2, 0.4, 1.0);
    add!("palm_b", 13.5, 0.0, -4.5, 1.2, 1.0);
    add!("palm_a", 22.0, 0.0, -4.7, 2.1, 0.95);
    add!("palm_b", 31.0, 0.0, -4.4, 0.8, 1.05);
    add!("palm_a", 39.3, 0.0, -5.0, 1.7, 0.92);
    add!("palm_a", 7.2, -0.6, -8.6, 2.6, 1.15);
    add!("palm_b", 17.5, -0.6, -9.0, 4.1, 1.2);
    add!("palm_a", 27.0, -0.6, -8.2, 0.9, 1.1);
    add!("palm_b", 35.5, -0.6, -9.4, 3.3, 1.05);
    add!("cliff_b", 10.0, -1.0, -31.0, 0.0, 0.952);
    add!("cliff_a", 34.0, -1.5, -31.0, 0.0, 0.994);
    add!("giant_tree_a", -1.5, -0.8, -19.2, 0.4, 1.0);
    add!("giant_tree_b", 20.5, -0.8, -22.575, 1.3, 1.1);
    add!("giant_tree_a", 38.5, -0.8, -21.225, 2.2, 0.95);
    add!("giant_tree_b", 27.5, -0.8, -25.0, 0.8, 1.2);
    add!("totem", 13.0, 0.0, -3.5, 0.0, 0.95);
    add!("lantern", 6.2, 0.0, -2.9, 0.0, 1.0);
    add!("lantern", 24.0, 0.0, -2.9, 0.0, 1.0);
    add!("log", 14.5, 0.0, -3.4, 0.25, 1.0);
    add!("crate", 18.6, 0.0, -2.6, 0.3, 1.0);
    add!("barrel", 29.2, 0.0, -2.7, 0.0, 1.0);
    // bord arrière
    add!("fern", 1.0, 0.0, -3.3, 0.4, 1.0);
    add!("bush", 5.0, 0.0, -3.5, 0.3, 1.0);
    add!("rock_a", 8.6, 0.0, -3.5, 0.2, 1.0);
    add!("fern", 11.2, 0.0, -3.4, 1.3, 1.15);
    add!("bush", 16.2, 0.0, -3.5, 1.1, 1.0);
    add!("rock_b", 19.8, 0.0, -3.5, 0.8, 0.7);
    add!("fern", 26.5, 0.0, -3.4, 0.9, 1.0);
    add!("bush", 28.0, 0.0, -3.6, 2.0, 0.9);
    add!("rock_a", 32.8, 0.0, -3.5, 1.5, 0.85);
    add!("fern", 35.4, 0.0, -3.4, 2.4, 1.2);
    add!("bush", 37.6, 0.0, -3.5, 0.6, 1.0);
    // premier plan (devant le plan de jeu)
    add!("rock_a", 9.5, 0.0, 3.0, 0.9, 0.6);
    add!("fern", 16.5, 0.0, 3.1, 0.5, 1.1);
    add!("bush", 25.5, 0.0, 3.2, 2.0, 0.65);
    add!("rock_b", 36.0, 0.0, 3.1, 0.4, 0.42);
    add!("bush", 40.6, 0.0, 3.0, 0.5, 0.55);
    // feuillage de cadrage (proche caméra)
    add!("vine_hang", 14.5, 6.72, 6.8, 0.0, 0.72);
    add!("leaf_fg", 40.5, 5.4, 6.2, 2.9, 0.72);

    // ==================== PONT DE CORDE (44..70)
    add!("ruin_arch", 57.0, -2.2, -11.5, 0.0, 1.25);
    add!("cliff_a", 56.5, -3.0, -29.0, 0.0, 1.366);
    add!("giant_tree_a", 50.0, -2.6, -21.9, 0.5, 0.95);
    add!("giant_tree_b", 63.0, -2.6, -24.6, 1.9, 1.1);
    add!("giant_tree_a", 69.0, -2.0, -20.55, 2.8, 0.9);
    add!("palm_a", 41.2, 0.0, -4.7, 2.2, 1.0);
    add!("palm_b", 72.9, 0.0, -4.6, 0.6, 1.02);
    add!("vine_hang", 62.5, 6.72, 6.8, 0.7, 0.8);
    add!("fern", 43.2, 0.0, -3.4, 0.2, 1.0);

    // ==================== SECTEUR B — RUINES (70..110)
    add!("temple_wall", 90.0, 0.0, -5.4, 0.0, 1.12);
    add!("ruin_arch", 78.0, 0.0, -4.8, 0.0, 1.0);
    add!("ruin_column", 72.4, 0.0, -2.9, 0.0, 1.0);
    add!("ruin_column", 104.6, 0.0, -2.9, 0.0, 0.95);
    add!("ruin_column", 98.2, 0.0, -3.4, 0.3, 0.85);
    add!("ruin_column", 82.4, 0.0, -3.3, 0.2, 0.9);
    add!("totem", 100.2, 0.0, -3.7, 0.0, 0.95);
    add!("lantern", 74.6, 0.0, -2.8, 0.0, 1.0);
    add!("lantern", 86.5, 0.0, -2.8, 0.0, 1.0);
    add!("lantern", 103.4, 0.0, -2.8, 0.0, 1.0);
    add!("crate", 84.6, 0.0, -2.7, 0.2, 1.0);
    add!("crate", 85.9, 0.0, -2.9, -0.4, 1.0);
    add!("barrel", 97.2, 0.0, -2.9, 0.0, 1.0);
    add!("palm_a", 73.2, 0.0, -5.3, 0.5, 1.05);
    add!("palm_b", 81.0, 0.0, -5.9, 1.7, 0.96);
    add!("palm_a", 99.4, 0.0, -6.0, 2.4, 1.1);
    add!("palm_b", 107.4, 0.0, -5.5, 0.9, 1.0);
    add!("giant_tree_b", 76.0, -0.8, -23.25, 0.7, 1.05);
    add!("giant_tree_a", 92.5, -0.8, -25.0, 1.6, 1.15);
    add!("giant_tree_b", 105.0, -0.8, -21.9, 2.7, 0.95);
    add!("cliff_b", 84.0, -1.0, -29.0, 0.0, 1.035);
    add!("cliff_a", 104.0, -1.5, -29.0, 0.0, 0.911);
    add!("fern", 71.5, 0.0, -3.3, 0.4, 1.0);
    add!("bush", 75.5, 0.0, -3.5, 0.3, 1.0);
    add!("rock_a", 79.8, 0.0, -3.5, 0.6, 0.8);
    add!("fern", 83.2, 0.0, -3.4, 1.0, 1.05);
    add!("bush", 87.8, 0.0, -3.5, 1.6, 1.0);
    add!("fern", 90.4, 0.0, -3.4, 2.0, 1.25);
    add!("rock_b", 94.4, 0.0, -3.5, 0.2, 0.6);
    add!("bush", 96.0, 0.0, -3.6, 0.9, 0.95);
    add!("fern", 102.6, 0.0, -3.4, 0.4, 1.05);
    add!("bush", 107.0, 0.0, -3.5, 2.3, 0.9);
    add!("fern", 79.8, 0.0, 3.1, 0.3, 0.95);
    add!("rock_a", 92.0, 0.0, 3.2, 0.7, 0.5);
    add!("bush", 101.0, 0.0, 3.0, 1.0, 0.6);
    add!("vine_hang", 88.0, 6.72, 6.8, 0.0, 0.72);

    // ==================== SECTEUR C — GOUFFRE & CASCADE (110..134.5)
    add!("waterfall_rock", 126.5, -0.6, -14.0, 0.0, 1.0);
    add!("cliff_b", 115.0, -1.5, -32.0, 0.0, 0.994);
    add!("giant_tree_a", 113.0, -2.0, -25.0, 0.9, 1.05);
    add!("giant_tree_b", 133.5, -2.0, -24.6, 2.2, 0.9);
    add!("fern", 111.5, 0.0, 3.1, 0.2, 0.9);
    add!("vine_hang", 121.0, 6.72, 6.8, 0.0, 0.8);

    // ==================== SECTEUR D + ARÈNE (134.5..214.5)
    add!("palm_a", 137.0, 0.0, -4.9, 0.7, 1.05);
    add!("palm_b", 144.5, 0.0, -4.7, 1.9, 0.96);
    add!("palm_a", 152.0, 0.0, -4.9, 0.2, 1.1);
    add!("palm_b", 160.0, 0.0, -4.6, 2.5, 1.0);
    add!("palm_a", 168.0, 0.0, -5.0, 1.1, 0.96);
    add!("palm_b", 175.2, 0.0, -4.9, 0.4, 1.0);
    add!("palm_a", 150.0, -0.6, -9.6, 2.9, 1.2);
    add!("palm_b", 164.5, -0.6, -9.2, 4.4, 1.1);
    add!("palm_a", 185.0, -0.6, -10.2, 0.6, 1.2);
    add!("palm_b", 201.0, -0.6, -11.0, 2.0, 1.3);
    add!("palm_a", 209.5, -0.6, -9.6, 3.5, 1.15);
    add!("temple_wall", 158.0, 0.0, -5.8, 0.0, 1.05);
    add!("temple_wall", 169.0, 0.0, -6.6, 0.0, 0.88);
    add!("ruin_arch", 146.0, 0.0, -4.7, 0.0, 1.05);
    add!("ruin_column", 140.0, 0.0, -2.9, 0.0, 1.0);
    add!("ruin_column", 150.6, 0.0, -3.3, 0.3, 0.9);
    add!("ruin_column", 162.4, 0.0, -3.1, 0.1, 1.0);
    add!("ruin_column", 172.2, 0.0, -3.2, 0.2, 0.85);
    add!("totem", 155.0, 0.0, -3.5, 0.0, 1.0);
    add!("lantern", 137.2, 0.0, -2.8, 0.0, 1.0);
    add!("lantern", 148.5, 0.0, -2.8, 0.0, 1.0);
    add!("lantern", 160.4, 0.0, -2.8, 0.0, 1.0);
    add!("lantern", 172.5, 0.0, -2.8, 0.0, 1.0);
    add!("barrel", 143.0, 0.0, -3.0, 0.0, 1.0);
    add!("crate", 157.0, 0.0, -2.8, 0.4, 1.0);
    add!("crate", 166.5, 0.0, -2.7, -0.2, 0.9);
    add!("barrel", 171.0, 0.0, -2.9, 0.0, 1.0);
    // entrée / arène
    add!("gate_tower", 178.4, 0.0, -5.0, 0.0, 1.02);
    add!("gate_tower", 176.2, 0.0, -9.5, 0.0, 1.35);
    add!("gate_tower", 214.6, 0.0, -4.8, 0.0, 1.05);
    add!("gate_tower", 217.8, 0.0, -4.2, 0.0, 1.2);
    add!("statue", 196.0, -0.2, -6.4, 0.0, 1.35);
    add!("statue", 187.0, -0.2, -7.0, 0.0, 1.08);
    add!("statue", 205.5, -0.2, -7.0, 0.0, 1.12);
    add!("lantern", 182.2, 0.0, -2.9, 0.0, 1.0);
    add!("lantern", 190.4, 0.0, -2.9, 0.0, 1.0);
    add!("lantern", 198.8, 0.0, -2.9, 0.0, 1.0);
    add!("lantern", 207.6, 0.0, -2.9, 0.0, 1.0);
    add!("lantern", 212.4, 0.0, -2.9, 0.0, 1.0);
    add!("barrier", 183.4, 0.0, -2.7, 0.0, 1.0);
    add!("barrier", 208.6, 0.0, -2.7, 0.0, 1.0);
    add!("crate", 211.4, 0.0, -3.0, 0.4, 1.0);
    add!("barrel", 180.4, 0.0, -3.1, 0.0, 1.0);
    add!("barrel", 186.2, 0.0, -3.1, 0.0, 1.0);
    add!("giant_tree_b", 140.0, -0.8, -23.25, 0.4, 1.05);
    add!("giant_tree_a", 153.0, -0.8, -24.6, 1.7, 1.2);
    add!("giant_tree_b", 167.0, -0.8, -21.9, 2.6, 1.0);
    add!("giant_tree_a", 178.0, -0.8, -24.6, 0.9, 1.15);
    add!("giant_tree_b", 192.0, -0.8, -25.0, 2.1, 1.25);
    add!("giant_tree_a", 207.0, -0.8, -24.6, 1.2, 1.15);
    add!("cliff_a", 150.0, -1.2, -31.0, 0.0, 1.035);
    add!("cliff_b", 166.0, -1.0, -31.0, 0.0, 0.952);
    add!("cliff_a", 184.0, -1.5, -29.0, 0.0, 1.076);
    add!("cliff_b", 204.0, -1.2, -29.0, 0.0, 0.994);
    add!("cliff_a", 219.0, -1.2, -32.0, 0.0, 0.994);
    // bord arrière
    add!("fern", 136.5, 0.0, -3.3, 0.4, 1.0);
    add!("bush", 140.2, 0.0, -3.5, 0.3, 1.0);
    add!("rock_a", 143.0, 0.0, -3.5, 0.6, 0.8);
    add!("fern", 145.4, 0.0, -3.4, 1.3, 1.05);
    add!("bush", 149.0, 0.0, -3.5, 1.1, 0.95);
    add!("rock_b", 152.2, 0.0, -3.5, 0.8, 0.6);
    add!("fern", 155.2, 0.0, -3.4, 0.9, 1.25);
    add!("bush", 159.2, 0.0, -3.6, 2.0, 1.0);
    add!("rock_a", 162.2, 0.0, -3.5, 1.5, 0.82);
    add!("fern", 165.4, 0.0, -3.4, 2.4, 1.1);
    add!("bush", 168.6, 0.0, -3.5, 0.6, 0.95);
    add!("rock_a", 171.6, 0.0, -3.5, 0.2, 0.8);
    add!("fern", 174.6, 0.0, -3.4, 1.7, 1.0);
    add!("bush", 183.0, 0.0, -3.5, 0.5, 0.95);
    add!("fern", 188.6, 0.0, -3.4, 1.2, 1.05);
    add!("rock_a", 193.0, 0.0, -3.6, 0.8, 0.7);
    add!("bush", 199.2, 0.0, -3.6, 2.3, 0.95);
    add!("fern", 204.2, 0.0, -3.4, 0.3, 1.15);
    add!("rock_b", 209.0, 0.0, -3.5, 0.4, 0.55);
    add!("bush", 212.4, 0.0, -3.5, 1.0, 0.9);
    add!("fern", 142.0, 0.0, 3.1, 0.3, 0.95);
    add!("rock_a", 151.2, 0.0, 3.2, 0.7, 0.5);
    add!("bush", 161.0, 0.0, 3.0, 1.0, 0.6);
    add!("fern", 170.2, 0.0, 3.1, 1.3, 0.9);
    add!("rock_b", 186.4, 0.0, 3.2, 0.5, 0.4);
    add!("bush", 197.2, 0.0, 3.0, 2.0, 0.55);
    add!("fern", 207.4, 0.0, 3.1, 0.8, 0.8);
    add!("vine_hang", 147.0, 6.72, 6.8, 0.0, 0.75);
    add!("vine_hang", 165.0, 6.72, 6.8, 1.5, 0.78);
    add!("vine_hang", 181.5, 6.72, 6.8, 0.4, 0.7);
    add!("vine_hang", 196.0, 6.72, 6.8, 2.0, 0.72);
    add!("vine_hang", 211.0, 6.72, 6.8, 0.0, 0.72);

    info!("Décor construit ({} modèles sources)", assets.models.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_surfaces_cover_expected_zones() {
        let l = Level::new();
        assert_eq!(l.top_at(0.0), Some(0.0));
        assert_eq!(l.top_at(43.9), Some(0.0));
        assert_eq!(l.top_at(44.5), Some(0.0)); // pont
        assert_eq!(l.top_at(60.0), Some(0.0));
        assert_eq!(l.top_at(72.0), Some(0.0));
        assert_eq!(l.top_at(111.5), None); // gouffre
        assert_eq!(l.top_at(114.0), Some(0.25));
        assert_eq!(l.top_at(120.0), Some(1.05));
        assert_eq!(l.top_at(125.5), Some(2.0));
        assert_eq!(l.top_at(131.0), Some(1.0));
        assert_eq!(l.top_at(133.4), None);
        assert_eq!(l.top_at(135.0), Some(0.0));
        assert_eq!(l.top_at(205.0), Some(0.0));
    }

    #[test]
    fn gap_platforms_are_jumpable() {
        // vitesse 6.8 m/s, saut 9.6 m/s, gravité 26 → portée ~5.0 m, hauteur ~1.77 m
        let l = Level::new();
        let spans = [(112.8f32, 116.4f32, 0.25f32), (118.7, 121.5, 1.05), (123.8, 127.4, 2.0), (129.7, 132.5, 1.0)];
        let mut cur_end = 110.0f32;
        let mut cur_y = 0.0f32;
        for (x0, x1, y) in spans {
            let gap = x0 - cur_end;
            let dh = y - cur_y;
            assert!(gap > 1.8 && gap < 4.5, "trou impraticable: {gap}");
            assert!(dh < 1.6, "marche trop haute: {dh}");
            cur_end = x1;
            cur_y = y;
        }
        let last_gap = GAP_X1 - cur_end;
        assert!(last_gap > 1.5 && last_gap < 4.5, "dernier trou: {last_gap}");
        assert!(l.top_below(120.0, 1.5) == Some(1.05));
        // chaque plateforme est bien à la hauteur attendue
        for (x0, x1, y) in spans {
            let mid = (x0 + x1) * 0.5;
            assert_eq!(l.top_at(mid), Some(y));
        }
    }

    #[test]
    fn landing_detects_platform_top_only_when_falling_through() {
        let l = Level::new();
        assert_eq!(l.landing(114.0, 0.5, 0.1), Some(0.25));
        assert_eq!(l.landing(114.0, 0.2, 0.1), None); // déjà en dessous : on ne remonte pas
        assert_eq!(l.landing(60.0, 0.4, -0.1), Some(0.0));
    }
}
