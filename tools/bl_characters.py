"""Génère les personnages, ennemis, boss et véhicules (GLB) avec Blender."""
import bpy
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bl_common import *  # noqa
import bl_common as C

R = math.radians


# ============================================================ HÉROS
def rifle(P, prefix="hero"):
    g = []
    g.append(box((0, -0.04, 0.03), (0.075, 0.44, 0.14), P["gunmetal"], bevel=0.02))
    g.append(box((0, -0.06, 0.105), (0.062, 0.36, 0.05), P["metal_dark"], bevel=0.012))
    g.append(cyl((0, -0.26, 0.035), (0, -0.74, 0.035), 0.024, P["gunmetal"]))
    g.append(box((0, -0.44, 0.03), (0.092, 0.30, 0.112), P["olive"], bevel=0.025))
    for y in (-0.37, -0.44, -0.51):
        g.append(box((0, y, 0.03), (0.098, 0.035, 0.034), P["metal_dark"], bevel=0.008))
    g.append(cyl((0, -0.70, 0.035), (0, -0.82, 0.035), 0.038, P["gunmetal"]))
    g.append(box((0, -0.80, 0.035), (0.088, 0.11, 0.088), P["gunmetal"], bevel=0.02))
    g.append(box((0, -0.12, -0.10), (0.056, 0.10, 0.22), P["gunmetal"], rot=(R(-18), 0, 0), bevel=0.015))
    g.append(box((0, 0.06, -0.085), (0.056, 0.075, 0.15), P["metal_dark"], rot=(R(20), 0, 0), bevel=0.015))
    g.append(box((0, 0.29, 0.03), (0.066, 0.30, 0.12), P["olive"], bevel=0.02))
    g.append(box((0, 0.455, 0.02), (0.078, 0.05, 0.16), P["metal_dark"], bevel=0.015))
    g.append(box((0, 0.27, 0.10), (0.052, 0.18, 0.045), P["metal_dark"], bevel=0.012))
    # lunette
    g.append(cyl((0, -0.21, 0.185), (0, 0.03, 0.185), 0.034, P["gunmetal"]))
    g.append(cyl((0, -0.222, 0.185), (0, -0.21, 0.185), 0.030, P["em_green"]))
    g.append(box((0, -0.16, 0.135), (0.03, 0.04, 0.06), P["metal_dark"]))
    g.append(box((0, -0.03, 0.135), (0.03, 0.04, 0.06), P["metal_dark"]))
    return g


def build_hero(P):
    # ---- torse (origine : bassin)
    t = []
    t.append(box((0, 0, 0.05), (0.42, 0.32, 0.26), P["camo_hero"], bevel=0.08, uv=2))
    t.append(box((0, 0, 0.195), (0.46, 0.35, 0.085), P["belt"], bevel=0.03))
    t.append(box((0, -0.178, 0.195), (0.10, 0.04, 0.085), P["gold"], bevel=0.015))
    for sx in (-1, 1):
        t.append(box((0.18 * sx, -0.155, 0.105), (0.10, 0.085, 0.13), P["belt"], bevel=0.025))
        t.append(box((0.225 * sx, 0.0, 0.12), (0.07, 0.15, 0.13), P["belt"], bevel=0.02))
    t.append(box((0, 0, 0.31), (0.36, 0.27, 0.22), P["skin"], bevel=0.09, segs=3, smooth=True))
    t.append(box((0, -0.01, 0.515), (0.58, 0.38, 0.34), P["skin"], bevel=0.13, segs=3, smooth=True))
    t.append(box((0, 0.0, 0.635), (0.46, 0.32, 0.10), P["skin"], bevel=0.08, segs=3, smooth=True))
    for sx in (-1, 1):
        t.append(sphere((0.145 * sx, -0.165, 0.545), (0.165, 0.085, 0.125), P["skin"]))
        for z in (0.40, 0.325, 0.25):
            t.append(sphere((0.07 * sx, -0.15, z), (0.062, 0.04, 0.052), P["skin"]))
    t.append(sphere((0, 0.03, 0.67), (0.29, 0.17, 0.095), P["skin"]))
    t.append(cyl((0, 0.01, 0.66), (0, 0.01, 0.80), 0.11, P["skin"]))
    # bandoulière + pochettes
    t.append(box((0.0, -0.215, 0.46), (0.10, 0.055, 0.80), P["belt"], rot=(0, 0.62, 0), bevel=0.018, smooth=False))
    t.append(box((0.0, 0.20, 0.46), (0.10, 0.055, 0.80), P["belt"], rot=(0, 0.62, 0), bevel=0.018))
    for (x, y, z) in ((0.135, -0.235, 0.655), (0.0, -0.25, 0.46), (-0.13, -0.215, 0.27)):
        t.append(box((x, y, z), (0.105, 0.075, 0.14), P["olive_dark"], rot=(0, 0.62, 0), bevel=0.03))
    t.append(box((0.0, -0.222, 0.585), (0.06, 0.02, 0.045), P["gold"], rot=(0, 0.62, 0), bevel=0.01))
    export("hero_torso", t)

    # ---- tête (origine : base du cou)
    h = []
    h.append(cyl((0, 0, -0.03), (0, 0, 0.10), 0.10, P["skin"]))
    h.append(sphere((0, 0, 0.225), (0.195, 0.205, 0.215), P["skin"]))
    h.append(sphere((0, -0.015, 0.135), (0.155, 0.175, 0.125), P["skin"]))
    h.append(sphere((0, -0.10, 0.085), (0.08, 0.08, 0.06), P["skin"]))
    h.append(sphere((0, -0.205, 0.225), (0.036, 0.05, 0.05), P["skin"]))
    for sx in (-1, 1):
        h.append(sphere((0.195 * sx, 0.01, 0.235), (0.04, 0.06, 0.075), P["skin"]))
        h.append(sphere((0.078 * sx, -0.185, 0.275), (0.05, 0.024, 0.034), P["eye_white"]))
        h.append(sphere((0.075 * sx, -0.203, 0.273), (0.02, 0.014, 0.022), P["hair"]))
        h.append(box((0.08 * sx, -0.198, 0.322), (0.10, 0.036, 0.03), P["hair"], rot=(0, 0.28 * sx, 0), bevel=0.012))
        h.append(box((0.177 * sx, -0.03, 0.27), (0.035, 0.09, 0.12), P["hair"], bevel=0.012))
    h.append(box((0, -0.19, 0.135), (0.085, 0.03, 0.022), P["red_dark"], bevel=0.006))
    h.append(sphere((0, 0.085, 0.33), (0.185, 0.16, 0.145), P["hair"]))
    h.append(sphere((0, 0.05, 0.405), (0.135, 0.15, 0.10), P["hair"]))
    h.append(sphere((0.095, 0.09, 0.39), (0.08, 0.11, 0.08), P["hair"]))
    h.append(sphere((-0.095, 0.09, 0.39), (0.08, 0.11, 0.08), P["hair"]))
    h.append(sphere((0, 0.14, 0.365), (0.10, 0.095, 0.095), P["hair"]))
    # bandana rouge
    h.append(torus((0, 0, 0.37), 0.195, 0.052, P["red"], scale=(1.03, 1.08, 1.35)))
    h.append(box((0, -0.212, 0.37), (0.20, 0.045, 0.085), P["red"], bevel=0.02))
    h.append(sphere((0, 0.228, 0.385), (0.075, 0.07, 0.07), P["red"]))
    h.append(box((0.06, 0.33, 0.31), (0.085, 0.27, 0.028), P["red"], rot=(0.65, 0, 0.28)))
    h.append(box((-0.05, 0.34, 0.235), (0.075, 0.30, 0.028), P["red"], rot=(0.98, 0, -0.22)))
    export("hero_head", h)

    # ---- bras (origine : épaule, pendant vers -Z)
    a = []
    a.append(sphere((0, 0, -0.02), (0.165, 0.155, 0.155), P["skin"]))
    a.append(sphere((0, 0, -0.19), (0.126, 0.13, 0.195), P["skin"]))
    a.append(cyl((0, 0, -0.105), (0, 0, -0.145), 0.133, P["red"]))
    a.append(sphere((0, 0.012, -0.35), (0.105, 0.105, 0.10), P["skin"]))
    a.append(sphere((0, 0, -0.49), (0.118, 0.125, 0.165), P["skin"]))
    a.append(cyl((0, 0, -0.60), (0, 0, -0.665), 0.10, P["glove"]))
    a.append(sphere((0, -0.015, -0.70), (0.10, 0.115, 0.105), P["glove"]))
    export("hero_arm", a)

    # ---- jambe (origine : hanche)
    l = []
    l.append(sphere((0, 0, -0.19), (0.165, 0.178, 0.255), P["camo_hero"]))
    for sx in (-1, 1):
        l.append(box((0.135 * sx, -0.02, -0.215), (0.075, 0.165, 0.17), P["camo_hero"], bevel=0.03, uv=2))
    l.append(sphere((0, -0.015, -0.42), (0.14, 0.15, 0.135), P["camo_hero"]))
    l.append(box((0, -0.13, -0.42), (0.19, 0.085, 0.17), P["glove"], bevel=0.045))
    l.append(sphere((0, 0.01, -0.585), (0.133, 0.145, 0.20), P["camo_hero"]))
    l.append(cyl((0, 0, -0.70), (0, 0, -0.80), 0.135, P["boot"]))
    l.append(box((0, -0.06, -0.80), (0.22, 0.34, 0.17), P["boot"], bevel=0.06))
    l.append(sphere((0, -0.20, -0.81), (0.115, 0.09, 0.075), P["boot"]))
    l.append(box((0, -0.06, -0.855), (0.235, 0.36, 0.05), P["belt"], bevel=0.02))
    export("hero_leg", l)

    export("hero_rifle", rifle(P))


# ============================================================ SOLDAT ENNEMI
def build_soldier(P):
    # torse
    t = []
    t.append(box((0, 0, 0.05), (0.44, 0.33, 0.26), P["camo_enemy"], bevel=0.07, uv=2))
    t.append(box((0, 0, 0.19), (0.47, 0.36, 0.085), P["belt"], bevel=0.03))
    t.append(box((0, -0.182, 0.19), (0.11, 0.04, 0.09), P["metal_light"], bevel=0.015))
    t.append(box((0, 0, 0.33), (0.40, 0.29, 0.24), P["camo_enemy"], bevel=0.09, segs=2, smooth=True))
    t.append(box((0, -0.005, 0.52), (0.56, 0.38, 0.34), P["olive"], bevel=0.11, segs=2, smooth=False))
    # gilet tactique + plaques
    t.append(box((0, -0.185, 0.52), (0.42, 0.09, 0.30), P["olive_dark"], bevel=0.04))
    t.append(box((0, -0.225, 0.55), (0.30, 0.05, 0.20), P["metal_dark"], bevel=0.03))
    for sx in (-1, 1):
        t.append(box((0.145 * sx, -0.245, 0.40), (0.11, 0.07, 0.13), P["olive_dark"], bevel=0.03))
        t.append(box((0.20 * sx, -0.12, 0.68), (0.09, 0.18, 0.06), P["olive_dark"], rot=(0, 0, 0.35 * sx), bevel=0.02))
    t.append(box((0, 0.24, 0.50), (0.42, 0.22, 0.40), P["olive_dark"], bevel=0.07))
    t.append(cyl((-0.23, 0.25, 0.74), (0.23, 0.25, 0.74), 0.09, P["red_dark"], verts=12))
    t.append(cyl((0.16, 0.28, 0.70), (0.18, 0.30, 1.05), 0.014, P["metal_dark"]))
    t.append(sphere((0.18, 0.30, 1.06), 0.03, P["em_red"]))
    t.append(cyl((0, 0.02, 0.66), (0, 0.02, 0.80), 0.115, P["olive_dark"]))
    t.append(torus((0, 0.02, 0.72), 0.125, 0.035, P["olive_dark"]))
    export("soldier_torso", t)

    # tête casquée + masque à gaz
    h = []
    h.append(cyl((0, 0, -0.03), (0, 0, 0.10), 0.10, P["olive_dark"]))
    h.append(sphere((0, 0, 0.22), (0.195, 0.205, 0.215), P["olive_dark"]))
    h.append(sphere((0, 0.01, 0.35), (0.235, 0.245, 0.15), P["olive"]))
    h.append(torus((0, 0.01, 0.30), 0.215, 0.035, P["metal_dark"], scale=(1.0, 1.03, 1.0)))
    h.append(sphere((0, -0.185, 0.20), (0.105, 0.10, 0.085), P["metal_dark"]))
    h.append(cyl((0, -0.20, 0.18), (0, -0.34, 0.15), 0.075, P["metal_dark"]))
    h.append(cyl((0, -0.34, 0.15), (0, -0.37, 0.145), 0.058, P["metal_light"], verts=12))
    for sx in (-1, 1):
        h.append(cyl((0.105 * sx, -0.17, 0.15), (0.19 * sx, -0.25, 0.10), 0.062, P["olive_dark"], verts=12))
        h.append(cyl((0.19 * sx, -0.25, 0.10), (0.205 * sx, -0.27, 0.088), 0.05, P["metal_light"], verts=12))
        # lunettes rouges
        h.append(sphere((0.078 * sx, -0.188, 0.285), (0.052, 0.028, 0.038), P["em_red"]))
    h.append(box((0, -0.19, 0.325), (0.24, 0.07, 0.06), P["metal_dark"], bevel=0.02))
    h.append(sphere((0, 0.20, 0.22), (0.12, 0.08, 0.12), P["olive_dark"]))
    export("soldier_head", h)

    # bras
    a = []
    a.append(sphere((0, 0, -0.02), (0.165, 0.155, 0.155), P["olive"]))
    a.append(sphere((0, 0, -0.19), (0.13, 0.135, 0.195), P["olive"]))
    a.append(cyl((0, 0, -0.12), (0, 0, -0.175), 0.142, P["red"]))
    a.append(sphere((0, 0.012, -0.35), (0.108, 0.108, 0.10), P["olive_dark"]))
    a.append(sphere((0, 0, -0.49), (0.12, 0.128, 0.165), P["olive"]))
    a.append(cyl((0, 0, -0.60), (0, 0, -0.665), 0.102, P["glove"]))
    a.append(sphere((0, -0.015, -0.70), (0.10, 0.115, 0.105), P["glove"]))
    export("soldier_arm", a)

    # jambe
    l = []
    l.append(sphere((0, 0, -0.19), (0.168, 0.18, 0.255), P["camo_enemy"]))
    l.append(sphere((0, -0.015, -0.42), (0.142, 0.152, 0.135), P["camo_enemy"]))
    l.append(box((0, -0.13, -0.42), (0.185, 0.085, 0.17), P["metal_dark"], bevel=0.045))
    l.append(sphere((0, 0.01, -0.585), (0.134, 0.146, 0.20), P["camo_enemy"]))
    l.append(cyl((0, 0, -0.70), (0, 0, -0.80), 0.136, P["boot"]))
    l.append(box((0, -0.06, -0.80), (0.22, 0.34, 0.17), P["boot"], bevel=0.06))
    l.append(sphere((0, -0.20, -0.81), (0.115, 0.09, 0.075), P["boot"]))
    l.append(box((0, -0.06, -0.855), (0.235, 0.36, 0.05), P["belt"], bevel=0.02))
    export("soldier_leg", l)


# ============================================================ TOURELLE
def build_turret(P):
    b = []
    for ang in (0, 120, 240):
        a = math.radians(ang + 30)
        fx, fy = 0.78 * math.cos(a), 0.78 * math.sin(a)
        b.append(cyl((0.12 * math.cos(a), 0.12 * math.sin(a), 0.62), (fx, fy, 0.07), 0.055, P["metal_dark"], r2=0.07))
        b.append(box((fx, fy, 0.045), (0.24, 0.24, 0.09), P["metal_dark"], rot=(0, 0, a), bevel=0.03))
        b.append(cyl((0.28 * math.cos(a), 0.28 * math.sin(a), 0.42), (0.62 * math.cos(a), 0.62 * math.sin(a), 0.16), 0.03, P["metal_light"], verts=8))
    b.append(cyl((0, 0, 0.45), (0, 0, 0.78), 0.17, P["metal"]))
    b.append(torus((0, 0, 0.78), 0.19, 0.05, P["metal_dark"]))
    b.append(cyl((0, 0, 0.70), (0, 0, 1.15), 0.095, P["metal"]))
    for ang in (0, 120, 240):
        a = math.radians(ang)
        b.append(box((0.27 * math.cos(a), 0.27 * math.sin(a), 0.70), (0.30, 0.07, 0.30), P["olive"], rot=(0, 0, a + math.pi / 2), bevel=0.025))
    b.append(box((0.24, 0.16, 0.96), (0.18, 0.30, 0.28), P["olive_dark"], bevel=0.04))
    for i in range(4):
        b.append(box((0.335, 0.05 + i * 0.055, 1.02), (0.02, 0.03, 0.07), P["gold"]))
    export("turret_base", b)

    g = []
    g.append(box((0, 0.0, 0.0), (0.50, 0.52, 0.34), P["metal"], bevel=0.07))
    g.append(box((0, -0.26, 0.02), (0.64, 0.07, 0.46), P["olive"], bevel=0.04))
    g.append(box((0, 0.22, 0.0), (0.34, 0.22, 0.30), P["olive_dark"], bevel=0.05))
    for sx in (-1, 1):
        g.append(cyl((0.11 * sx, -0.28, 0.0), (0.11 * sx, -1.06, 0.0), 0.048, P["metal_dark"]))
        g.append(box((0.11 * sx, -1.06, 0.0), (0.13, 0.13, 0.13), P["metal"], bevel=0.025))
        g.append(cyl((0.11 * sx, -1.11, 0.0), (0.11 * sx, -1.14, 0.0), 0.036, P["metal_dark"]))
    g.append(sphere((0, -0.30, 0.12), (0.075, 0.04, 0.055), P["em_red"]))
    g.append(box((0, -0.30, 0.12), (0.20, 0.05, 0.035), P["metal_dark"]))
    g.append(box((0, 0.04, 0.20), (0.34, 0.42, 0.13), P["olive_dark"], bevel=0.04))
    g.append(cyl((-0.2, 0.05, 0.18), (0.2, 0.05, 0.18), 0.04, P["gold"], verts=10))
    g.append(cyl((0, 0.0, -0.16), (0, 0.0, -0.26), 0.09, P["metal_dark"]))
    export("turret_gun", g)


# ============================================================ DRONE
def build_drone(P):
    d = []
    d.append(sphere((0, 0, 0), (0.56, 0.44, 0.34), P["metal"]))
    d.append(box((0, -0.28, 0.0), (0.62, 0.16, 0.30), P["olive"], bevel=0.06))
    d.append(sphere((0, -0.40, 0.01), (0.18, 0.07, 0.12), P["metal_dark"]))
    d.append(sphere((0, -0.445, 0.01), (0.12, 0.045, 0.085), P["em_red"]))
    d.append(box((0, 0.28, 0.0), (0.36, 0.24, 0.26), P["metal_dark"], bevel=0.06))
    # pods latéraux + tuyères
    for sx in (-1, 1):
        d.append(cyl((0.52 * sx, -0.26, -0.05), (0.52 * sx, 0.30, -0.05), 0.15, P["olive_dark"], verts=14))
        d.append(cyl((0.52 * sx, 0.30, -0.05), (0.52 * sx, 0.36, -0.05), 0.11, P["em_orange"], verts=14))
        d.append(cyl((0.52 * sx, -0.31, -0.05), (0.52 * sx, -0.30, -0.05), 0.12, P["metal_dark"], verts=14))
        # carénage de rotor
        d.append(torus((0.43 * sx, 0.0, 0.34), 0.25, 0.045, P["metal_dark"], scale=(1, 1, 1.5)))
        d.append(cyl((0.43 * sx, 0.0, 0.30), (0.43 * sx, 0.0, 0.42), 0.035, P["metal"]))
        d.append(cyl((0.30 * sx, 0.0, 0.20), (0.43 * sx, 0.0, 0.27), 0.035, P["metal_dark"], verts=8))
        d.append(box((0.52 * sx, -0.08, 0.06), (0.05, 0.30, 0.05), P["hazard"]))
    d.append(box((0, 0.14, 0.34), (0.05, 0.36, 0.26), P["olive_dark"], rot=(0.25, 0, 0), bevel=0.02))
    d.append(cyl((-0.18, 0.10, 0.30), (-0.26, 0.16, 0.72), 0.018, P["metal_dark"], verts=8))
    d.append(sphere((-0.27, 0.165, 0.74), 0.035, P["em_red"]))
    d.append(sphere((0, -0.10, -0.33), (0.10, 0.14, 0.07), P["metal_dark"]))
    export("drone_body", d)

    r = []
    r.append(cyl((0, 0, -0.03), (0, 0, 0.03), 0.06, P["metal_dark"], verts=10))
    for k in range(2):
        r.append(box((0, 0, 0), (0.88, 0.12, 0.022), P["metal"], rot=(0.18, 0, k * math.pi / 2 + 0.4), bevel=0.01))
    export("drone_rotor", r)


# ============================================================ BOSS (MARAIS-9)
def build_boss(P):
    b = []
    b.append(box((0, 0, 0.05), (1.55, 1.05, 0.55), P["metal_dark"], bevel=0.16))
    b.append(cyl((0, 0, 0.25), (0, 0, 0.45), 0.55, P["metal"], verts=18))
    b.append(box((0, 0, 1.0), (2.15, 1.35, 1.30), P["olive"], bevel=0.24, segs=3))
    b.append(box((0, -0.68, 1.02), (1.70, 0.20, 1.02), P["metal"], bevel=0.10))
    b.append(box((0.0, 0.68, 1.0), (1.35, 0.34, 0.95), P["metal"], bevel=0.12))
    for i in range(3):
        b.append(box((-0.35 + i * 0.35, 0.86, 1.0), (0.12, 0.05, 0.62), P["metal_dark"], bevel=0.02))
    # réacteur
    b.append(torus((0, -0.80, 1.0), 0.37, 0.11, P["metal_dark"], rot=(math.pi / 2, 0, 0)))
    b.append(torus((0, -0.90, 1.0), 0.30, 0.04, P["em_cyan"], rot=(math.pi / 2, 0, 0)))
    b.append(sphere((0, -0.84, 1.0), (0.27, 0.13, 0.27), P["em_cyan"]))
    for sx in (-1, 1):
        b.append(sphere((0.66 * sx, -0.80, 1.36), 0.055, P["metal_light"]))
        b.append(sphere((0.66 * sx, -0.80, 0.68), 0.055, P["metal_light"]))
    # tête / cockpit
    b.append(box((0, -0.22, 1.86), (0.95, 0.82, 0.55), P["metal"], bevel=0.13))
    b.append(box((0, -0.64, 1.88), (0.72, 0.10, 0.15), P["em_red"], bevel=0.03))
    b.append(box((0, -0.58, 2.01), (1.00, 0.22, 0.17), P["olive_dark"], bevel=0.05))
    b.append(cyl((-0.36, 0.02, 2.12), (-0.44, 0.06, 2.72), 0.028, P["metal_dark"], verts=8))
    b.append(sphere((-0.445, 0.06, 2.75), 0.05, P["em_red"]))
    b.append(cyl((0.36, 0.02, 2.12), (0.40, 0.04, 2.55), 0.028, P["metal_dark"], verts=8))
    # épaules
    for sx in (-1, 1):
        b.append(sphere((1.18 * sx, 0.0, 1.22), (0.44, 0.44, 0.44), P["metal_dark"]))
    # pod de missiles (épaule gauche, x>0)
    b.append(box((0.92, 0.10, 1.80), (0.86, 0.92, 0.50), P["olive_dark"], bevel=0.10))
    for ix, x in enumerate((0.68, 0.92, 1.16)):
        for z in (1.72, 1.90):
            b.append(cyl((x, -0.36, z), (x, -0.30, z), 0.085, P["metal_dark"], verts=12))
            b.append(cyl((x, -0.375, z), (x, -0.36, z), 0.064, P["em_orange"], verts=12))
    # cheminées
    for sx in (-1, 1):
        b.append(cyl((0.55 * sx, 0.52, 1.45), (0.62 * sx, 0.72, 2.18), 0.13, P["metal_dark"], verts=12))
        b.append(cyl((0.62 * sx, 0.72, 2.18), (0.63 * sx, 0.73, 2.24), 0.10, P["em_orange"], verts=12))
    # bandes hazard + rivets
    for sx in (-1, 1):
        b.append(box((0.42 * sx, -0.60, 0.32), (0.50, 0.06, 0.12), P["hazard"], bevel=0.02))
    for x in (-0.72, -0.36, 0.0, 0.36, 0.72):
        b.append(sphere((x, -0.79, 0.58), 0.045, P["metal_light"]))
    # végétation accrochée
    for (x, y, z, s) in ((-0.85, -0.2, 1.62, 0.28), (0.55, 0.35, 1.72, 0.24), (-0.35, -0.55, 1.52, 0.18), (0.9, -0.1, 2.02, 0.2)):
        b.append(sphere((x, y, z), (s, s * 0.8, s * 0.6), P["leaf_dark"], segs=10, rings=6))
        b.append(sphere((x + 0.08, y - 0.05, z + 0.06), (s * 0.6, s * 0.55, s * 0.4), P["leaf"]))
    export("boss_body", b)

    # canon rotatif (origine épaule droite x=-1.18)
    c = []
    c.append(box((0, 0.02, 0.0), (0.64, 0.86, 0.64), P["metal"], bevel=0.12))
    c.append(box((0, 0.18, 0.38), (0.66, 0.60, 0.18), P["olive"], bevel=0.06))
    c.append(box((0, 0.26, -0.40), (0.58, 0.66, 0.40), P["olive_dark"], bevel=0.10))
    for i in range(3):
        ang = math.radians(90 + i * 120)
        ox, oz = 0.125 * math.cos(ang), 0.125 * math.sin(ang)
        c.append(cyl((ox, -0.34, oz), (ox, -1.90, oz), 0.082, P["gunmetal"], verts=14))
        c.append(cyl((ox, -1.90, oz), (ox, -2.02, oz), 0.10, P["metal_dark"], verts=14))
        c.append(cyl((ox, -2.02, oz), (ox, -2.035, oz), 0.07, P["metal_dark"], verts=14))
    for y in (-0.75, -1.35):
        c.append(box((0, y, 0), (0.50, 0.13, 0.50), P["metal_dark"], bevel=0.045))
        c.append(torus((0, y, 0), 0.27, 0.045, P["metal"], rot=(math.pi / 2, 0, 0), nseg=6, mseg=14))
    c.append(box((0, 0.0, -0.42), (0.15, 0.5, 0.12), P["hazard"], bevel=0.02))
    export("boss_cannon", c)

    # bras gauche (pince)
    a = []
    a.append(sphere((0, 0, 0), (0.36, 0.36, 0.36), P["metal_dark"]))
    a.append(box((0, 0.0, -0.42), (0.52, 0.58, 0.85), P["metal"], bevel=0.12))
    a.append(sphere((0, -0.05, -0.92), (0.38, 0.42, 0.36), P["metal_dark"]))
    a.append(box((0, -0.10, -1.32), (0.66, 0.70, 0.72), P["olive"], bevel=0.14))
    for sx in (-1, 1):
        a.append(cone((0.22 * sx, -0.28, -1.92), 0.13, 0.025, 0.58, P["metal_dark"], rot=(math.pi, 0, 0), verts=10))
        a.append(box((0.22 * sx, -0.02, -1.70), (0.10, 0.10, 0.36), P["metal_light"], bevel=0.03))
    a.append(cone((0, -0.48, -1.82), 0.11, 0.02, 0.42, P["metal_dark"], rot=(math.pi + 0.25, 0, 0), verts=10))
    a.append(box((0, -0.46, -1.28), (0.34, 0.06, 0.22), P["em_orange"], bevel=0.03))
    a.append(box((0.345, -0.10, -1.32), (0.05, 0.36, 0.26), P["hazard"], bevel=0.02))
    a.append(box((-0.345, -0.10, -1.32), (0.05, 0.36, 0.26), P["hazard"], bevel=0.02))
    export("boss_arm", a)

    # jambe (origine hanche)
    l = []
    l.append(sphere((0, 0, 0), (0.42, 0.42, 0.42), P["metal_dark"]))
    l.append(cyl((0, 0, -0.05), (0, -0.52, -0.92), 0.30, P["metal"], r2=0.25, verts=12))
    l.append(box((0, -0.26, -0.48), (0.50, 0.62, 0.72), P["olive"], rot=(R(-29), 0, 0), bevel=0.12))
    l.append(box((0, -0.42, -0.62), (0.36, 0.10, 0.42), P["hazard"], rot=(R(-29), 0, 0), bevel=0.03))
    l.append(sphere((0, -0.52, -0.92), (0.31, 0.31, 0.31), P["metal_dark"]))
    l.append(sphere((0, -0.68, -0.92), (0.18, 0.16, 0.18), P["metal_light"]))
    l.append(cyl((0, -0.52, -0.95), (0, 0.20, -1.92), 0.23, P["metal"], r2=0.20, verts=12))
    l.append(box((0, -0.16, -1.44), (0.44, 0.56, 0.64), P["olive"], rot=(R(38), 0, 0), bevel=0.10))
    for sx in (-1, 1):
        l.append(cyl((0.30 * sx, -0.36, -0.98), (0.30 * sx, 0.10, -1.74), 0.055, P["metal_light"], verts=10))
        l.append(sphere((0.30 * sx, -0.36, -0.98), 0.075, P["metal_dark"]))
        l.append(sphere((0.30 * sx, 0.10, -1.74), 0.075, P["metal_dark"]))
    l.append(sphere((0, 0.22, -1.94), (0.34, 0.34, 0.34), P["metal_dark"]))
    l.append(box((0, 0.02, -2.10), (0.80, 1.12, 0.30), P["metal_dark"], bevel=0.09))
    l.append(box((0, -0.28, -2.22), (0.70, 0.52, 0.16), P["olive"], bevel=0.05))
    l.append(box((0, 0.46, -2.19), (0.74, 0.24, 0.18), P["hazard"], bevel=0.04))
    for sx in (-1, 1):
        l.append(cone((0.28 * sx, -0.62, -2.16), 0.12, 0.03, 0.36, P["metal_light"], rot=(R(100), 0, 0), verts=8))
    l.append(box((0, 0.1, -1.98), (0.5, 0.9, 0.14), P["metal"], bevel=0.05))
    export("boss_leg", l)


# ============================================================ POD & TOKENS
def build_pod(P):
    d = []
    d.append(cyl((0, 0, -0.34), (0, 0, 0.34), 0.27, P["metal"], verts=16))
    d.append(sphere((0, 0, 0.34), (0.27, 0.27, 0.16), P["metal_dark"]))
    d.append(sphere((0, 0, -0.34), (0.27, 0.27, 0.16), P["metal_dark"]))
    d.append(torus((0, 0, 0.14), 0.275, 0.035, P["em_cyan"]))
    d.append(torus((0, 0, -0.14), 0.275, 0.035, P["em_cyan"]))
    d.append(cyl((0, 0, -0.12), (0, 0, 0.12), 0.255, P["metal_dark"], verts=16))
    d.append(box((0, -0.27, 0.0), (0.16, 0.06, 0.34), P["olive"], bevel=0.02))
    d.append(sphere((0, -0.31, 0.15), (0.055, 0.035, 0.055), P["em_red"]))
    for ang in (0, 120, 240):
        a = math.radians(ang)
        d.append(box((0.30 * math.cos(a), 0.30 * math.sin(a), 0.38), (0.18, 0.04, 0.22), P["metal_dark"], rot=(0, 0, a + math.pi / 2), bevel=0.02))
    d.append(cyl((0.05, 0.05, 0.42), (0.08, 0.08, 0.66), 0.015, P["metal_light"], verts=8))
    d.append(sphere((0.08, 0.08, 0.68), 0.03, P["em_red"]))
    export("pod", d)


def build_tokens(P):
    for letter, col, emis in (("M", "#8a6a1a", "#ffe36e"), ("S", "#8a3a22", "#ff7a59"), ("L", "#1a5a6e", "#6ef2ff"), ("R", "#3a6a1a", "#b6ff6e")):
        m = bpy.data.materials.new(f"M_Token_{letter}")
        m.use_nodes = True
        nt = m.node_tree
        b = nt.nodes.get("Principled BSDF")
        img = bpy.data.images.load(os.path.join(TEX, f"sign_{letter}.png"), check_existing=True)
        tn = nt.nodes.new("ShaderNodeTexImage")
        tn.image = img
        nt.links.new(tn.outputs["Color"], b.inputs["Base Color"])
        nt.links.new(tn.outputs["Color"], b.inputs["Emission Color"])
        b.inputs["Emission Strength"].default_value = 1800.0
        b.inputs["Roughness"].default_value = 0.4
        o = []
        o.append(box((0, 0.0, 0), (0.56, 0.10, 0.56), m, bevel=0.07))
        o.append(box((0, 0.075, 0), (0.66, 0.06, 0.66), P["metal_dark"], bevel=0.06))
        export(f"token_{letter}", o)


def main():
    reset_scene()
    P = make_palette()
    build_hero(P)
    build_soldier(P)
    build_turret(P)
    build_drone(P)
    build_boss(P)
    build_pod(P)
    build_tokens(P)
    print("[DONE] personnages/véhicules")


if __name__ == "__main__":
    main()
