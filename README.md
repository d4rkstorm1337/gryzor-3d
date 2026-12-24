# GRYZOR 3D — JUNGLE STRIKE

Remake 3D hommage à **Gryzor / Contra** (Amstrad CPC 6128, 1987), écrit en **Rust** avec **Bevy 0.20.1** (wgpu 30 → **Vulkan**).
Run & gun en vue latérale 3D : course, saut, visée 8 directions, position accroupie, 5 armes, soldats, tourelles, drones, pods de ravitaillement et un boss mécanique en deux phases : **MÉCHA MARAIS-9**.

![Jungle — rasterisation](docs/screenshots/jungle_raster.png)

| Ray tracing temps réel (Bevy Solari) | Rasterisation haute qualité |
|---|---|
| ![Boss — RT](docs/screenshots/boss_rt.png) | ![Boss — raster](docs/screenshots/boss_raster.png) |
| ![Titre — RT](docs/screenshots/title_rt.png) | ![Titre — raster](docs/screenshots/title_raster.png) |
| ![Ruines — RT](docs/screenshots/ruins_rt.png) | ![Cascade — raster](docs/screenshots/waterfall_raster.png) |

Autres captures : `docs/screenshots/cracktro_raster.png` (cracktro « About »), `jungle_rt.png`, `bridge_raster.png`, `ultrawide_jungle_raster.png` (3440×1440) et `8k_jungle_raster_offscreen.png` (7680×2160, rendu hors-écran réel).

---

## 1. Lancer le jeu

Prérequis : Linux avec Vulkan (pilote NVIDIA récent pour le ray tracing), `cargo` ≥ 1.85, bibliothèques de dev Bevy (`libasound2-dev libudev-dev libx11-dev libxkbcommon-dev`).

```bash
cargo run --release
# ou, pour un lancement direct sans reconstruction :
./target/release/gryzor-3d
# ou les paquets distribuables (voir § 9) :
./dist/GRYZOR-3D-x86_64.AppImage
./dist/GRYZOR-3D-windows-x64/GRYZOR-3D.exe
```

Les assets sont cherchés dans `<dossier du projet>/assets` (chemin absolu calculé à la compilation via `CARGO_MANIFEST_DIR`) : le binaire peut être lancé depuis n'importe quel dossier.

Le jeu démarre par défaut en **Rasterisation HQ** (propre, très rapide, compatible avec tous les GPU Vulkan).
Le **Ray Tracing temps réel (Bevy Solari)** est disponible :
- à chaud avec **F1** (bascule Rasterisation HQ ↔ Ray Tracing) si le GPU supporte Vulkan ray tracing
  (`EXPERIMENTAL_RAY_QUERY`, bindings arrays…), ou
- au lancement avec `--rt` (ray tracing forcé si supporté) ou `--auto` (ray tracing si supporté, sinon raster).

### Commandes

| Action | Touches |
|---|---|
| Courir | ← / → ou **Q / D** (AZERTY) ou **A / D** (QWERTY) |
| Viser en haut / en diagonale | ↑ (ou **Z / W**) + ← / → |
| S'accroupir (au sol) / viser vers le bas (en l'air) | ↓ (ou **S**) |
| Sauter | **Espace** ou **K** |
| Tirer (maintenir pour le tir automatique) | **X** ou **J** |
| Pause / reprendre | **P** ou **Échap** |
| Basculer Rasterisation HQ ↔ Ray Tracing (à chaud) | **F1** |
| Activer / désactiver le **mode cheat** | **F8** |
| Ouvrir la **cracktro « About »** (écran titre) | **F2** ou **clic** sur le bouton **★ ABOUT · CRACKTRO ★** (en bas à droite) |
| Recommencer (Game Over / Victoire) | **Entrée**, **Espace** ou **R** |
| Retour à l'écran titre (pause / fin) | **Q** (en pause), **Échap** ou **T** (en fin de partie) |

### Armes (pods volants à abattre, puis bonus à ramasser)

| Lettre | Arme | Cadence | Dégâts | Particularité |
|---|---|---|---|---|
| — | Fusil d'assaut | 0,155 s | 1 | arme de départ |
| **M** | Mitrailleuse | 0,075 s | 1 | cadence élevée |
| **S** | Tir dispersé | 0,23 s | 1 × 5 | éventail de 5 projectiles |
| **L** | Laser perforant | 0,26 s | 2 | traverse jusqu'à 3 ennemis |
| **R** | Tir rapide | 0,048 s | 1 | déluge de balles |

Une touche = une vie (`×3` au départ), respawn au dernier checkpoint avec 2,8 s d'invulnérabilité, arme remise au fusil.

### Mode cheat (touche F8)

**F8** active/désactive à tout moment un mode cheat (conservé d'une partie à l'autre, visible dans le HUD et le journal) :
- **invincibilité** : aucune balle, collision ou chute ne tue le joueur (si le héros tombe dans le vide/l'eau, il est téléporté au checkpoint avec une brève bannière « TÉLÉPORTÉ AU CHECKPOINT (CHEAT) ») ;
- **vies infinies** : le compteur affiche `VIES ×∞ [CHEAT]` et ne descend plus (le plein de 3 vies est refait à l'activation) ;
- **tir surpuissant** : cadence de tir **×2**, dégâts **+1** par projectile et balles **25 % plus rapides**, avec toutes les armes ;
- indicateur **`CHEAT F8`** en haut à droite du HUD, dans l'écran titre/pause, et bannières « MODE CHEAT ACTIVÉ / DÉSACTIVÉ ».

Effet immédiat, cumulable avec `--god` (invincibilité seule, sans les bonus de tir). `F8` fonctionne aussi depuis l'écran titre et la cracktro.

### Déroulé du niveau (≈ 215 m)

1. **Jungle** (0–44 m) : soldats, drones, tourelle, premier pod « S ».
2. **Pont de corde** (44–70 m) au-dessus de la rivière, arche de ruine en arrière-plan, drones.
3. **Ruines oubliées** (70–110 m) : mur de temple à glyphes lumineux, totem, soldats, tourelle, pod « M ».
4. **Gouffre & cascade** (110–134,5 m) : 4 plates-formes flottantes au-dessus de l'eau, cascade animée, drones, pod « L ».
5. **Ruines hautes** (134,5–180 m) : temple, colonnes, soldats, tourelles, drones, pods « R » et « M ».
6. **Arène du Marais** (180–214 m) : statues de jaguar, tours-lanternes, boss **MÉCHA MARAIS-9** (90 PV, 2 phases : éventail 3 tirs puis 5 tirs + renforts toutes les 8 s), séquence d'explosions et écran de victoire.

Checkpoints automatiques à 8 m, 72 m, 136,2 m et 181,6 m.

---

## 2. Options en ligne de commande

```
gryzor-3d [--no-rt | --rt | --auto] [--quality low|medium|high|ultra] [--res 1920x1080]
          [--fullscreen] [--scene title|cracktro|start|bridge|waterfall|ruins|arena|boss]
          [--autoplay] [--god] [--mute] [--offscreen 7680x2160]
          [--shot fichier.png --shot-at secondes] [--exit-after secondes]
          [--bench secondes]
```

- `--no-rt` (défaut) : rasterisation HQ ; `--rt` : force le ray tracing (si supporté) ; `--auto` : ray tracing si supporté, sinon raster.
- `--quality` : budget du ray tracing Solari (voir § 4) ; défaut `medium`.
- `--scene` : `title` (défaut) lance l'écran titre ; `cracktro` ouvre directement la cracktro « About » ; les autres valeurs (`start`, `bridge`, `waterfall`, `ruins`, `arena`, `boss`) démarrent directement en jeu à un endroit du niveau (outil de démo/capture).
- `--autoplay` : pilote automatique (avance, saute, tire) — utilisé pour les captures et le benchmark.
- `--god` : invulnérabilité (démonstration/benchmark).
- `--shot` : capture d'écran PNG de la fenêtre à `--shot-at` secondes puis quitte.
- `--bench N` : mode benchmark (sans vsync) ; journale les IPS moyens et le pire temps de frame toutes les 2 s puis affiche `BENCH_RESULT` et quitte.
- `--offscreen WxH` : rend la caméra 3D dans une texture hors-écran de W×H pixels (indépendamment de la taille de l'écran, la fenêtre reste 960×540) ; utile pour benchmarker/capturer en 4K/8K sur un écran plus petit (`--shot` capture alors la texture hors-écran ; le HUD reste sur la fenêtre).

Exemples :

```bash
# Captures (les nôtres ont été faites ainsi)
./target/release/gryzor-3d --scene boss --god --autoplay --quality high --res 1920x1080 \
    --shot docs/screenshots/boss_rt.png --shot-at 7
./target/release/gryzor-3d --scene boss --no-rt --god --autoplay --res 1920x1080 \
    --shot docs/screenshots/boss_raster.png --shot-at 5

# Benchmark 1080p
./target/release/gryzor-3d --scene boss --god --autoplay --bench 10 --res 1920x1080 --rt --quality high
./target/release/gryzor-3d --scene start --god --autoplay --bench 10 --res 1920x1080 --no-rt

# Cracktro « About » (capture directe)
./target/release/gryzor-3d --scene cracktro --res 1920x1080 --shot docs/screenshots/cracktro_raster.png --shot-at 6

# Benchmark 8K réel hors-écran (7680×2160)
./target/release/gryzor-3d --scene start --god --autoplay --bench 12 --offscreen 7680x2160 --no-rt
./target/release/gryzor-3d --scene start --god --autoplay --bench 14 --offscreen 7680x2160 --quality low

# Capture 8K réelle (PNG 7680×2160)
./target/release/gryzor-3d --scene start --god --autoplay --offscreen 7680x2160 --no-rt \
    --shot /tmp/jungle_8k.png --shot-at 5
```

---

## 3. Assets : tout est généré par des scripts (Blender 5.2 + Python)

Aucun asset externe n'est utilisé : ni sprite, ni modèle, ni son, ni police « jeu vidéo ». Les seules ressources tierces sont des polices système libres (DejaVu Sans Bold, DejaVu Sans et DejaVu Sans Mono Bold, licence Bitstream Vera) copiées dans `assets/fonts/` pour l'interface et le sine scroller de la cracktro.

| Dossier | Contenu | Générateur |
|---|---|---|
| `assets/models/` | **53 modèles GLB** (PBR, matériaux + textures intégrés) | `tools/bl_characters.py`, `tools/bl_env.py` (Blender headless, API `bpy`) via `tools/bl_common.py` |
| `assets/textures/` | **19 textures** PNG procédurales (ciel coucher de soleil, herbe/mousse, roche, pierre de temple, écorce, bois, métal, camouflages, eau + normale, cascade, glow/fumée, panneaux M/S/L/R) | `tools/gen_textures.py` (numpy + PIL) |
| `assets/audio/` | **18 WAV** : 28,7 s de musique bouclée (134 BPM, basse, arpèges, nappe, batterie, mélodie + écho) et 17 bruitages synthétisés | `tools/gen_audio.py` (numpy) |

Régénérer :

```bash
python3 tools/gen_textures.py
python3 tools/gen_audio.py
blender -b --python tools/bl_characters.py
blender -b --python tools/bl_env.py
```

### Personnages & machines (rigides, animés par code)

Chaque personnage est un **rig articulé** fait de pièces GLB séparées (origine au pivot d'articulation) assemblées et animées en Rust : respiration, cycle de course, saut, position accroupie, mort, visée 8 directions avec recul d'arme, tourelles qui pivotent, drones à rotors, boss à 4 parties (corps, canon rotatif, bras-pince, jambes) et pods.

- **Héros** : `hero_torso`, `hero_head`, `hero_arm`, `hero_leg`, `hero_rifle` — bandana rouge, torse musclé, pantalon cargo bleu, rangers, fusil d'assaut (lunette, chargeur, crosse).
- **Soldat ennemi** : `soldier_*` — casque, masque à gaz à filtres, lunettes rouges émissives, gilet tactique, sac + antenne, brassard rouge.
- **Tourelle** : `turret_base` + `turret_gun` (affût à 3 pieds, bouclier, double canon, œil rouge).
- **Drone** : `drone_body` + `drone_rotor` ×2 (pod blindé, deux réacteurs à tuyères orange, œil rouge, antenne).
- **Boss MÉCHA MARAIS-9** : `boss_body` (réacteur cyan, cockpit, pod de missiles, cheminées, végétation accrochée), `boss_cannon` (canon rotatif triple), `boss_arm` (pince), `boss_leg`.
- **Pod** : capsule métallique à anneaux cyan ; **jetons** `token_M/S/L/R` (panneaux émissifs).

### Décor

Blocs de jungle et de ruines (herbe/mousse + roche + lierre), plateformes de pierre suspendues, segments de pont de corde, palmiers (2 variantes, feuilles composées d'une nervure + folioles), fougères, buissons, rochers, troncs, colonnes brisées, arches et murs de temple à glyphes émissifs, tours-lanternes, totems, statues de jaguar, caisses, barrages, tonneaux, lanternes, falaises, arbres géants, lianes, feuillages de cadrage, rocher de cascade. L'arrière-plan lointain (sol de vallée, deux crêtes de montagnes, ciel) est construit en Rust.

---

## 3 bis. Bouton « ABOUT » et cracktro de présentation

Sur l'écran titre, un bouton **★ ABOUT · CRACKTRO ★** est affiché en bas à droite (survol doré, clic souris) ;
la touche **F2** fait la même chose. Il ouvre un écran « About » qui est une **cracktro** dans l'esprit des
intros de la scène démo (Razor 1911, CORE, Fairlight, Andromeda, Scoopex…) :

- **champ d'étoiles pseudo-3D** : 90 étoiles jaillissent du centre et défilent en perspective ;
- **barres raster arc-en-ciel** : deux colonnes de 26 barres dont la largeur ondule et dont les couleurs défilent (effet « copper bars ») ;
- **logo géant** « GRYZOR » qui rebondit (sinus) avec couleur pulsée or/orange et ombre colorée ;
- **diapositives de crédits** tournant toutes les 2,6 s avec fondu : code, rendu (raster HQ par défaut + ray tracing F1), assets, contenu du niveau, boss, 100 % procédural, greetz à la scène démo ;
- **zone de scrolling sinusoïdal sur starfield horizontal** : en bas de l'écran, une zone dédiée (fond étoilé, sans raster)
  contient d'abord un **starfield horizontal** — 96 traînées lumineuses réparties en 3 couches de profondeur
  (lointaine lente 22–56 px/s, intermédiaire 60–115 px/s, proche rapide 120–230 px/s, longueurs et teintes différentes)
  qui filent horizontalement vers la gauche et scintillent — puis, par-dessus, **deux lignes de texte sinusoïdal**
  (police monospace DejaVu Sans Mono Bold, une entité UI par caractère) dont chaque lettre ondule sur une sinusoïde
  (amplitude 21–25 px, fréquences et phases différentes) tout en défilant vers la gauche à 128 px/s et 92 px/s.
  Les lettres sont colorées en arc-en-ciel glissant avec ombre portée ;
- **invite clignotante** « APPUYEZ SUR ÉCHAP / ENTRÉE POUR REVENIR AU MENU ».

Le tout est construit uniquement avec des nœuds UI Bevy animés par code (aucune image externe), en 100 % procédural.
Retour au menu : **Échap**, **Entrée**, **Espace** ou **F2**. La musique du jeu continue pendant la cracktro.
C'est un hommage amical à la scène démo, sans aucune affiliation avec les groupes cités.

Capture : `docs/screenshots/cracktro_raster.png` (ou `--scene cracktro --shot ...`).

---

## 4. Rendu : Ray Tracing temps réel et Rasterisation haute qualité

### 4.1 Ray Tracing — Bevy Solari (wgpu / Vulkan RT), activé par `--rt`/`--auto` ou F1

- Accélération matérielle **Vulkan** via wgpu 30 : `RaytracingMesh3d` sur chaque maillage (personnages, décor, boss, balles, pods), construction BLAS/TLAS, `EXPERIMENTAL_RAY_QUERY`.
- **Éclairage global temps réel** : `SolariLighting` sur la caméra avec **ReSTIR**, échantillonnage direct primaire/secondaire, rebonds multiples, cache mondial (world cache) pour l'éclairage indirect, ombres et reflets raytracés, objets émissifs (glyphes, lanternes, réacteurs, yeux, balles, explosions) qui éclairent réellement la scène.
- **Soleil** directionnel doré 95 000 lux + **EnvironmentMapLight** hémisphérique (ciel bleu / horizon chaud / sol sombre) pour l'ambiance.
- La caméra reçoit `SolariLighting` + `CameraMainTextureUsages::STORAGE_BINDING`, `Msaa::Off`, `Hdr`, `Bloom`, `Tonemapping::TonyMcMapface`, `Exposure`, `DistanceFog`.
- Observateur `WorldInstanceReady` : à l'instanciation de chaque GLB, le jeu ajoute `RaytracingMesh3d` aux maillages descendants, génère les tangentes manquantes et convertit les indices U16 en U32 (exigences Solari).

**Budgets `--quality`** (`DI` = échantillons directs primaires, `rebonds` = rebonds max, `cache` = cellules du world cache mises à jour par frame) :

| Qualité | DI | DI secondaires | Rebonds | Cache/frame | Échantillons cache | Historique |
|---|---|---|---|---|---|---|
| `low` | 8 | 2 | 2 | 24 000 | 24 | 32 |
| `medium` (défaut) | 16 | 4 | 2 | 60 000 | 32 | 48 |
| `high` | 24 | 8 | 3 | 90 000 | 48 | 64 |
| `ultra` | 32 | 12 | 4 | 120 000 | 64 | 96 |

**Honnêteté technique** : le débruitage de Solari est normalement assuré par **DLSS Ray Reconstruction** (NVIDIA). DLSS n'est pas activé ici (SDK propriétaire non embarqué, feature Bevy `dlss` indisponible) ; le mode RT présente donc un **grain visible** (bruit Monte-Carlo résiduel), surtout sur les surfaces peu éclairées, atténué par ReSTIR et par `--quality high/ultra`. C'est un vrai rendu raytracé (pas du SSR déguisé), avec les limites de l'API expérimentale `bevy_solari` 0.20.1.

### 4.2 Rasterisation haute qualité (mode par défaut)

- **TAA** (Temporal Anti-Aliasing), **SSAO**, **ombres directionnelles cascadées** (3 cascades, 70 m), **Bloom** HDR, tonemapping TonyMcMapface, brouillard de distance, ciel/reliefs unlit et eau PBR à normale animée.
- Rendu 100 % propre et très rapide (largement au-dessus de 60 IPS en 1080p, voir § 5).
- Un problème spécifique a dû être résolu : Bevy Solari force globalement `DefaultOpaqueRendererMethod::Deferred`. En rasterisation, la caméra n'a pas de passe différée ; le mode bascule donc la ressource en `Forward` pour éviter un panic du prépass.

### 4.3 Bascule à chaud (F1)

`F1` échange à l'exécution `SolariLighting` ↔ `(TAA, SSAO)`, active/désactive les shadow maps du soleil, ajuste l'exposition (`ev100` 10,72 en RT / 10,8 en raster), la brume, le bloom et les matériaux *unlit* (le ciel, la cascade, les crêtes, les particules non éclairées et les sprites de glow sont recalibrés car les matériaux unlit ne subissent pas la même exposition selon le chemin de rendu). Un anti-rebond de 0,6 s évite les doubles appuis rapides. Le jeu démarre en rasterisation HQ ; F1 permet de passer en RT (et inversement) sans redémarrer.

### 4.4 Post-traitement, caméra et effets

- Caméra perspective FOV 38°, cadrage latéral avec lissage exponentiel, décalage vers l'avant, zoom-arrière automatique dans l'arène du boss pour cadrer le héros et le Mécha, secousses d'écran, flash plein écran, fondu du bandeau.
- Particules : sprites additifs (flash de bouche, étincelles, explosions multi-couches, éclats, poussière), fumée, éclaboussures, brume de cascade.
- Eau : plan PBR à carte normale et UV animés ; cascade : quad scrollant.

---

## 5. Performances mesurées

Machine de test : **AMD Ryzen 5 5600X (6 cœurs), 62 Go RAM, NVIDIA RTX 3070 8 Go (pilote 615.71.09, Vulkan 1.4.351, ray tracing supporté)**, X11. Binaire **`--release`** (`lto = "thin"`), mode `--bench` **sans vsync**, `--autoplay --god`.

Les benchmarks RT ci-dessous ont été relevés avec `--rt` (le mode par défaut étant la rasterisation HQ). Attention : les IPS « moyens » affichés par `BENCH_RESULT` incluent les 2–3 premières secondes (chargement progressif des 53 scènes GLB, compilation des pipelines, démarrage du world cache Solari) qui sont beaucoup plus rapides. Le tableau donne donc les **IPS en régime établi** (débit de la dernière plage de 2 s une fois la scène complète et le cache Solari actifs), seuls chiffres représentatifs du jeu réel.

| Mode | Scène / résolution | Qualité | Régime établi (IPS) | Moyenne `BENCH_RESULT` (démarrage inclus) | Pire frame |
|---|---|---|---|---|---|
| **Ray Tracing (Solari)** (`--rt`) | `boss` — 1920×1080 | `high` (DI 24, 3 rebonds) | **≈ 60** | 106 | 345 ms (1ʳᵉ frame) |
| **Ray Tracing (Solari)** (`--rt`) | `boss` — 1920×1080 | `medium` (défaut RT, DI 16, 2 rebonds) | **≈ 101** | 152 | 345 ms |
| **Ray Tracing (Solari)** (`--rt`) | `boss` — 1920×1080 | `low` (DI 8, 2 rebonds) | **≈ 110** | 135 | 345 ms |
| **Ray Tracing (Solari)** (`--rt`) | `start` — 1920×1080 (jungle → ruines) | `high` | **≈ 85–92** | 123 | ~400 ms |
| **Rasterisation HQ** (défaut) | `start` — 1920×1080 | — | **≈ 300–320** | 304 | 340 ms |
| **Rasterisation HQ** (défaut) | `start` — **7680×2160 hors-écran** | — | **≈ 60–72** | 113 | 340 ms |
| **Ray Tracing (Solari)** (`--rt`) | `start` — **7680×2160 hors-écran** | `low` | **≈ 12–19** | 104 | 404 ms |

- Le 8K a été mesuré par **rendu hors-écran réel dans une texture 7680×2160** (`--offscreen 7680x2160`), car le serveur X11 de la machine clampe une fenêtre à la taille de l'écran (2560×1440 ici). Une capture PNG 7680×2160 issue de ce mode a été vérifiée (dimensions et contenu).
- Hors démarrage, aucune chute de frame notable n'a été observée ; les pires frames listées sont celles du chargement initial.
- En jeu avec vsync, l'affichage se cale sur la fréquence de l'écran (60–75 IPS selon la scène/écran).
- En mode RT, la montée en charge est progressive : le cache mondial Solari se remplit pendant ~2–3 s, d'où des IPS très élevés au tout début du benchmark.

### Objectifs matériels demandés — ce qui est vérifié et ce qui ne l'est pas

| Cible | Statut |
|---|---|
| 60 IPS en 1080p sur RTX 2080 Ti ou mieux | **Atteint sur RTX 3070** : ≈ 101 IPS en RT `medium` (défaut du mode RT) et ≈ 300 IPS en raster (mode par défaut) en 1080p ; ≈ 60 IPS même en RT `high` dans l'arène du boss. La RTX 3070 est proche (voire supérieure en RT) d'une 2080 Ti : l'objectif 60 IPS 1080p est donc très largement couvert, en RT comme en raster. Non mesuré sur 2080 Ti physiquement. |
| Bonnes performances sur RTX 3090 ou supérieure | **Attendu** (≈ 1,5–2× la 3070 en RT, bien plus en raster). Non mesuré physiquement. |
| 30 IPS en 7680×2160 sur RTX 4090 | **Très large en raster** : la 3070 tient déjà ≈ 60–72 IPS en 8K réel en raster ; une 4090 fera mieux. **En RT** : la 3070 tient ≈ 12–19 IPS en 8K à `low` ; une 4090 (≈ 2,5–3,5× la 3070 en RT) devrait donc se situer autour de **30–65 IPS** à `low`, ce qui rend l'objectif crédible, mais **non vérifié physiquement** (aucune 4090 ni écran 8K ici). Commande conseillée pour ce cas : `--offscreen 7680x2160 --quality low --rt` (ou `--fullscreen --res 7680x2160` sur une installation 8K), et `--no-rt` pour une marge maximale. |

## 6. Architecture du code

```
src/
  main.rs      CLI, App Bevy, états (Title/Playing/Paused/GameOver/Victory/Cracktro), ressources Game/SfxQueue,
               benchmarking, captures automatiques, sortie.
  assets.rs    Chargement des 53 GLB, 18 WAV, matériaux d'effets ; observateur WorldInstanceReady
               qui enregistre les maillages auprès de Solari (tangentes, indices U32, RaytracingMesh3d).
  render.rs    Caméra, soleil, environnement, ciel, eau, cascade, montagnes, fog, bloom, exposition,
               modes RT/Raster et bascule F1, animation de l'eau/cascade, caméra cinématique/tracking/boss.
  level.rs     Plateformes physiques (Level), checkpoints, pods, construction du décor (≈ 220 instances GLB placées),
               tests unitaires de faisabilité du niveau.
  rig.rs       Rigs articulés (héros, soldats, tourelles, drones, boss, pods), poses, animation procédurale
               de toutes les articulations, tests des directions de visée.
  player.rs    Entrées clavier + pilote auto, physique de plateforme (saut, coyote time, plates-formes
               traversables par le bas), armes et tir, mort/respawn, tests.
  enemies.rs   IA soldats/tourelles/drones/pods, boss 2 phases (éventail, renforts), tirs ennemis, collisions,
               spawn du roster.
  combat.rs    Balles joueur/ennemis, collisions, dégâts, perforation laser, pickups d'armes, tests.
  logic.rs     Début de partie/reset, scène du titre, checkpoints, déclencheurs de pods, arène du boss,
               séquence de mort du boss, respawn/Game Over, brume de cascade.
  fx.rs        Système de particules (pool d'entités éphémères), explosions, flashs, éclaboussures.
  audio.rs     Musique en boucle + file de bruitages avec anti-spam.
  ui.rs        HUD (vies, score, arme, secteur, barre de boss, bandeau, flash), écran titre + bouton ABOUT,
               cracktro animée (étoiles, barres raster latérales, logo, diapositives, zone de sine scrollers), pause,
               Game Over, victoire, FPS/mode, saisie des menus, bascule de visibilité.
tools/
  gen_textures.py, gen_audio.py, bl_common.py, bl_characters.py, bl_env.py
assets/        models/ (53 GLB), textures/ (19 PNG), audio/ (18 WAV), fonts/ (3 TTF : DejaVu Sans Bold, DejaVu Sans, DejaVu Sans Mono Bold)
docs/screenshots/  captures 1080p et ultralarge
```

### Boucle de jeu (ordre des systèmes en état `Playing`)

`input_and_move` → `enemy_ai` → `combat_system` → `logic_system` → `particles_update` → `animate_all` → `water_and_fx_anim` → `camera_system` → `hud_update` (chaîne ordonnée ; les entités dynamiques sont marquées `Dynamic` et détruites/régénérées à chaque nouvelle partie).

### Tests

```bash
cargo test
# 10 tests : level_surfaces_cover_expected_zones, gap_platforms_are_jumpable,
# landing_detects_platform_top_only_when_falling_through, hero_aim_directions_are_correct,
# gun_rotates_with_aim, weapon_stats_are_consistent, damage_rules, hitbox_changes_when_prone,
# enemy_stats_and_hitboxes, angle_wrapping
```

Vérifié également par exécution réelle : partie complète en pilote automatique (checkpoints 72 → 136,2 → 181,6, déclenchement du boss, destruction, écran de victoire à ~52 s), Game Over (3 morts), pause, bascule F1 RT → raster → RT à chaud, captures 1080p modes RT et raster.

---

## 7. Limites connues & remarques

- **Grain en mode RT** : pas de débruitage DLSS RR (voir § 4.1) ; utiliser `--quality high/ultra` ou `--no-rt` pour une image parfaitement lisse.
- **Performances 2080 Ti / 3090 / 4090 / 8K** : non mesurées physiquement (voir tableau § 5) ; les chiffres 3070 sont réels et reproductibles avec `--bench`.
- **Boss / équilibrage** : difficile sans prendre de dégâts ; le mode `--god` n'existe que pour les démos/benchmarks. Le boss tire des éventails et appelle des renforts en phase 2 ; les collisions du boss avec le décor sont volontairement simples (arène plate).
- **Pas de sauvegarde persistante** : le record (`hi_score`) est conservé en mémoire de session.
- **Pas de manette** : clavier uniquement (ZQSD/WASD/flèches).
- **Cracktro** : c'est une animation UI 2D (étoiles, barres, textes), volontairement dans le style « cracktro » des années 80-90 ; les noms de groupes cités le sont en hommage/greetz, sans lien ni partenariat. Le bouton ABOUT est cliquable à la souris (zone fixe en bas à droite de l'écran titre) et accessible par F2 ; pas de navigation manette.
- **Assets générés** : les modèles Blender sont volontairement stylisés « low-poly chunky avec biseaux » (pas de sculptures organiques ni de textures 4K) ; les scripts sont fournis pour les régénérer/modifier.
- **Licence / propriété intellectuelle** : Gryzor est une marque de Konami. Ce projet est un hommage non commercial ; aucun code, graphisme, niveau ou son d'origine n'est réutilisé. Tous les assets 3D, textures, musiques et bruitages sont générés par les scripts de `tools/`. Polices : DejaVu (licence libre Bitstream Vera).

## 8. Publier / mettre à jour sur GitHub

Le script `tools/publish_github.py` (adapté du script `publish_github.py` des autres projets) crée le dépôt s'il n'existe pas, commite, configure le remote `origin` et pousse la branche `main` :

```bash
python3 tools/publish_github.py                 # dépôt privé d4rkstorm1337/gryzor-3d (token demandé en saisie invisible)
python3 tools/publish_github.py --release       # + release GitHub v0.1.0 avec l'AppImage Linux et le zip Windows en assets
python3 tools/publish_github.py --make-public   # dépôt public (ou passage en public d'un dépôt privé existant)
python3 tools/publish_github.py --release --make-public   # tout en public
python3 tools/publish_github.py --repo mon-nom --owner mon-compte
python3 tools/publish_github.py --dry-run       # test local sans réseau ni token
GITHUB_TOKEN=ghp_xxx python3 tools/publish_github.py --non-interactive
```

- Il faut un **Personal Access Token** GitHub (classic, case `repo` cochée), **pas** le mot de passe du compte. Le token est lu via `GITHUB_TOKEN` / `GH_TOKEN` ou demandé en saisie masquée (`getpass`, rien ne s'affiche quand tu colles) ; il n'est jamais affiché, écrit sur disque ni passé dans les arguments de git (AskPass temporaire).
- Le script vérifie que le token appartient au compte cible (`--owner`, défaut `d4rkstorm1337`) et indique la commande à relancer sinon.
- Pas de force push : si le dépôt distant contient déjà des commits, le script s'arrête et propose `git pull --rebase origin main`.
- Avec `--release` : après le push de `main`, le script crée (ou met à jour) la release GitHub du tag `--tag` (défaut `v0.1.0`), rédige les notes (contenu, vérifications, SHA-256) et y téléverse `dist/GRYZOR-3D-x86_64.AppImage` (≈ 65 Mo) et `dist/GRYZOR-3D-windows-x64.zip` (≈ 59 Mo) ; un asset de même nom déjà présent est remplacé. Options : `--tag`, `--release-name`.
- `.gitignore` exclut `/target`, `/dist`, `__pycache__/` et `*.pyc` : les binaires ne sont pas dans l'historique git mais dans les assets de la release ; le dépôt local pèse ≈ 100 Mo (assets 52 Mo + captures 58 Mo, dont la capture 8K de 18 Mo).

## 9. Compiler les paquets distribuables (AppImage Linux / .exe Windows)

Deux scripts produisent les binaires prêts à distribuer dans `dist/` (ignoré par git, à joindre à une release GitHub) :

```bash
./tools/build_appimage.sh     # -> dist/GRYZOR-3D-x86_64.AppImage
./tools/build_windows.sh      # -> dist/GRYZOR-3D-windows-x64/GRYZOR-3D.exe + assets/ + LISEZMOI.txt + zip
```

### AppImage Linux (`dist/GRYZOR-3D-x86_64.AppImage`, ≈ 65 Mo)

- Construite par `tools/build_appimage.sh` : `cargo build --release`, binaire `strip`-é, AppDir avec
  `usr/bin/gryzor-3d`, `usr/share/gryzor-3d/assets`, `usr/lib` (bibliothèques non système : asound, udev,
  wayland-client, ffi, gcc_s — glibc, pilotes et loader Vulkan restent ceux du système), `AppRun`,
  `.desktop` et icône 512×512.
- `appimagetool` est récupéré/extrait automatiquement dans `~/.cache/gryzor-3d-appimage` (réutilise un cache
  existant s'il y en a un).
- Prérequis d'exécution : Linux x86_64 avec pilote Vulkan. Si FUSE n'est pas installé :
  `./GRYZOR-3D-x86_64.AppImage --appimage-extract-and-run`.
- Testé via `--appimage-extract-and-run` depuis un autre dossier que le projet : assets résolus via
  `$APPDIR/usr/share/gryzor-3d/assets`, rendu raster par défaut, capture 1280×720 OK (0 erreur).

### Windows x64 (`dist/GRYZOR-3D-windows-x64/GRYZOR-3D.exe` + `GRYZOR-3D-windows-x64.zip`)

- Construit par `tools/build_windows.sh` avec **cargo-xwin** (cible `x86_64-pc-windows-msvc`, en-têtes/bibliothèques
  MSVC téléchargées dans `~/.cache/cargo-xwin`), CRT lié statiquement (`-C target-feature=+crt-static`) :
  aucun runtime VC++ à installer.
- Prérequis de build : `cargo-xwin`, `clang`, `lld-link`, `llvm-lib`, `llvm-rc`, `zip`.
- Le paquet contient `GRYZOR-3D.exe`, le dossier `assets/` (à laisser à côté de l'exe) et `LISEZMOI.txt`
  (touches, options, prérequis). Prérequis joueur : Windows 10/11 64 bits avec pilote Vulkan à jour.
  Le jeu démarre en rasterisation HQ ; F1 tente le ray tracing si le GPU/driver l'expose.
- L'icône 512×512 (`assets/icon.png`) est générée par `tools/gen_icon.py` (utilisée pour l'AppImage et le `.desktop`).
- Tailles obtenues : `GRYZOR-3D.exe` ≈ 64 Mo (PE32+ x86-64, CRT statique), dossier complet 117 Mo (102 fichiers),
  archive `GRYZOR-3D-windows-x64.zip` ≈ 60 Mo.
- **Testé sous Wine 11.19** (Vulkan NVIDIA, RTX 3070) depuis le dossier du paquet : lancement, résolution des assets
  à côté de l'exe, rendu raster HQ par défaut, capture 1280×720 OK (0 erreur). Non testé sur un Windows natif
  (pilote Vulkan Windows requis).

### Résolution des assets au lancement

Le binaire cherche le dossier `assets` dans cet ordre : `$GRYZOR_ASSETS` (défini par l'`AppRun` de l'AppImage),
`$APPDIR/usr/share/gryzor-3d/assets`, `<dossier de l'exe>/assets` (paquet Windows), `<exe>/../share/gryzor-3d/assets`,
`<exe>/../../share/gryzor-3d/assets`, `./assets`, puis `CARGO_MANIFEST_DIR/assets` (développement `cargo run`).
Le chemin retenu est affiché au lancement (`[gryzor-3d] assets : ...`).

## 10. Crédits

- Moteur : [Bevy](https://bevy.org) 0.20.1 (MIT/Apache-2.0), wgpu 30 (Vulkan), `bevy_solari` 0.20.1.
- Outils : Blender 5.2 LTS (headless), Python 3 / numpy / Pillow, Rust 1.100.
- Inspiration : *Gryzor* / *Contra* (Konami, 1987) sur Amstrad CPC 6128.
