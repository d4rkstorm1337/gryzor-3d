"""Génère le décor 3D (jungle, ruines, temple, props) en GLB via Blender."""
import bpy
import math
import os
import random
import sys
from mathutils import Matrix, Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bl_common import *  # noqa
import bl_common as C

R = math.radians


def mbox(size, mat, M, bevel=0.0, uv=1.0):
    o = box((0, 0, 0), size, mat, bevel=bevel, uv=uv)
    o.matrix_world = M @ o.matrix_world
    return o


def mcyl(p1, p2, r1, mat, r2=None, verts=8):
    o = cyl(p1, p2, r1, mat, r2=r2, verts=verts)
    return o


def frond(objs, origin, heading, length, width, lift, droop, mats, pairs=11, thick=0.022):
    """Palme composée d'un rachis et de paires de folioles."""
    Rz = Matrix.Rotation(heading, 4, "Z")
    Rz3 = Rz.to_3x3()
    org = Vector(origin)

    def spine(t):
        x = length * t * math.cos(min(lift, 0.9) * 0.4)
        z = length * (math.sin(lift) * t - droop * t * t)
        return Vector((x, 0.0, z))

    for i in range(5):
        a = spine(i / 5)
        b = spine((i + 1) / 5)
        objs.append(cyl(org + Rz3 @ a, org + Rz3 @ b, 0.055 - 0.008 * i, mats[2], r2=0.05 - 0.008 * (i + 1), verts=6))
    for i in range(pairs):
        t = 0.10 + 0.88 * (i / max(1, pairs - 1))
        p = spine(t)
        slope = math.sin(lift) - 2.0 * droop * t
        alpha = math.atan(slope)
        ll = width * 0.55 * (math.sin(math.pi * (0.12 + 0.8 * t)) ** 0.8) + 0.10
        fan = 1.02 - 0.38 * t
        for side in (1, -1):
            base = org + Rz3 @ p
            Mm = Matrix.Translation(base) @ Rz @ Matrix.Rotation(-alpha, 4, "Y") @ Matrix.Rotation(side * fan, 4, "Z")
            objs.append(mbox((ll * 0.72, 0.105, thick), mats[0], Mm @ Matrix.Translation((ll * 0.36, 0, 0)), bevel=0.01))
            objs.append(mbox((ll * 0.34, 0.058, thick * 0.9), mats[1], Mm @ Matrix.Translation((ll * 0.84, 0, 0)), bevel=0.008))


# ------------------------------------------------------------ SOL / PLATEFORMES
def ground_block(name, w=8.0, d=8.0, h=3.0, seed=0, variant=0):
    rnd = random.Random(seed)
    o = []
    o.append(box((0, 0, -h / 2 - 0.12), (w, d, h), C.P["rock"], bevel=0.26, segs=2, uv=3.0))
    o.append(box((0, 0, -0.12), (w + 0.16, d + 0.12, 0.26), C.P["ground"], bevel=0.11, segs=2, uv=2.6))
    # pierres et touffes sur les bords
    for i in range(4):
        x = rnd.uniform(-w / 2 + 0.6, w / 2 - 0.6)
        y = rnd.choice((-d / 2 + 0.35, d / 2 - 0.35))
        s = rnd.uniform(0.16, 0.34)
        o.append(ico((x, y, 0.02), (s * 1.4, s, s * 0.8), C.P["rock"], subdiv=1, noise=0.2, seed=seed + i))
    # lierre sur la façade avant
    for k in range(3 + variant):
        x = rnd.uniform(-w / 2 + 0.5, w / 2 - 0.5)
        y = -d / 2 - 0.04
        L = rnd.uniform(0.9, 2.1)
        top = -0.15
        prev = (x, y, top)
        for j in range(4):
            nx = x + rnd.uniform(-0.18, 0.18)
            ny = y - 0.04 - 0.02 * j
            nz = top - L * (j + 1) / 4
            o.append(cyl(prev, (nx, ny, nz), 0.035 - 0.005 * j, C.P["leaf_dark"], verts=5))
            if j >= 1:
                o.append(sphere((nx + rnd.uniform(-0.12, 0.12), ny - 0.02, nz), (0.18, 0.07, 0.12), C.P["leaf"] if j % 2 else C.P["leaf_dark"], segs=8, rings=5))
            prev = (nx, ny, nz)
    # bosquet sur l'arrière du bloc
    for k in range(2 + variant):
        bx = rnd.uniform(-w / 2 + 0.7, w / 2 - 0.7)
        by = d / 2 - rnd.uniform(0.5, 1.1)
        o.append(sphere((bx, by, 0.26), (0.42, 0.34, 0.30), C.P["leaf_dark"] if k % 2 else C.P["leaf"], segs=10, rings=6))
        o.append(sphere((bx + 0.2, by - 0.12, 0.36), (0.28, 0.24, 0.22), C.P["leaf_bright"], segs=8, rings=5))
    export(name, o)


def ground_edge(name):
    o = []
    o.append(box((-1.0, 0, -1.62), (4.2, 8.0, 3.0), C.P["rock"], bevel=0.3, segs=2, uv=2.4))
    o.append(ico((1.35, 0, -1.5), (1.6, 3.9, 2.2), C.P["rock"], subdiv=2, noise=0.22, seed=5))
    o.append(ico((2.1, 0.6, -2.3), (1.0, 3.2, 1.4), C.P["rock"], subdiv=2, noise=0.22, seed=7))
    o.append(box((-1.0, 0, -0.12), (4.35, 8.12, 0.26), C.P["ground"], bevel=0.11, segs=2, uv=1.6))
    o.append(ico((-1.2, 0.4, 0.05), (1.3, 1.8, 0.22), C.P["ground"], subdiv=2, noise=0.12, seed=9))
    for k in range(3):
        x = -2.6 + k * 0.9
        L = 1.2 + k * 0.5
        o.append(cyl((x, -4.02, -0.15), (x + 0.1, -4.08, -0.15 - L), 0.04, C.P["leaf_dark"], verts=5))
        o.append(sphere((x + 0.1, -4.1, -0.15 - L), (0.2, 0.08, 0.14), C.P["leaf"], segs=8, rings=5))
    export(name, o)


def platform(name, w=4.0, d=3.0, kind=0):
    o = []
    o.append(box((0, 0, -0.20), (w, d, 0.38), C.P["stone"], bevel=0.12, segs=2, uv=1.6))
    o.append(box((0, 0, -0.01), (w - 0.12, d - 0.10, 0.10), C.P["ground"], bevel=0.09, segs=2, uv=1.25))
    o.append(ico((0, 0.1, -0.62), (w * 0.35, d * 0.32, 0.48), C.P["rock"], subdiv=2, noise=0.25, seed=11 + kind))
    o.append(ico(((kind - 0.5) * 0.6, -0.1, -0.5), (w * 0.2, d * 0.2, 0.36), C.P["rock"], subdiv=1, noise=0.22, seed=21 + kind))
    # racines / lianes sous la plateforme
    for k in range(4):
        x = -w / 2 + 0.35 + k * (w - 0.7) / 3
        y = 0.2 if k % 2 == 0 else -0.3
        L = 0.8 + (k % 3) * 0.45
        o.append(cyl((x, y, -0.45), (x + 0.1, y - 0.05, -0.45 - L), 0.05, C.P["leaf_dark"], r2=0.02, verts=5))
        o.append(sphere((x + 0.1, y - 0.05, -0.5 - L), (0.16, 0.08, 0.13), C.P["leaf"], segs=8, rings=5))
    # petites plantes sur le dessus, côté arrière
    for k in range(2):
        bx = (-0.32 + 0.6 * k) * w
        by = d / 2 - 0.32
        for j in range(4):
            hd = R(200 + j * 45 + k * 30)
            frond(o, (bx, by, 0.04), hd, 0.55, 0.24, 0.85, 1.15, (C.P["leaf_bright"], C.P["leaf"], C.P["leaf_dark"]), pairs=4, thick=0.018)
    o.append(sphere((w * 0.25, d * 0.22, 0.10), (0.22, 0.18, 0.14), C.P["leaf_dark"], segs=8, rings=5))
    export(name, o)


def bridge_segment(name="bridge_segment"):
    rnd = random.Random(77)
    o = []
    for i in range(4):
        x = -0.82 + i * 0.548
        o.append(box((x, rnd.uniform(-0.04, 0.04), rnd.uniform(-0.012, 0.006)), (0.42, 2.62, 0.10), C.P["wood"], rot=(0, 0, rnd.uniform(-0.035, 0.035)), bevel=0.025, uv=1.0))
    for x in (-0.95, 0.95):
        o.append(box((x, 0, -0.14), (0.18, 2.95, 0.18), C.P["wood"], bevel=0.03, uv=1.0))
    for sy in (-1, 1):
        y = 1.34 * sy
        for sx in (-1, 1):
            o.append(cyl((0.98 * sx, y, -0.08), (0.98 * sx, y, 0.95), 0.075, C.P["wood"], r2=0.06, verts=8))
            o.append(sphere((0.98 * sx, y, 1.0), (0.10, 0.10, 0.08), C.P["wood"], segs=8, rings=5))
            o.append(torus((0.98 * sx, y, 0.78), 0.085, 0.028, C.P["rope"], nseg=6, mseg=10))
        o.append(cyl((-1.15, y, 0.88), (1.15, y, 0.88), 0.038, C.P["rope"], verts=7))
        o.append(cyl((-1.15, y, 0.45), (1.15, y, 0.45), 0.032, C.P["rope"], verts=7))
    # lianes accrochées aux poteaux
    for sx in (-1, 1):
        o.append(cyl((0.98 * sx, -1.34, 0.92), (0.96 * sx, -1.36, 0.15), 0.03, C.P["leaf_dark"], verts=5))
        o.append(sphere((0.96 * sx, -1.37, 0.12), (0.16, 0.07, 0.12), C.P["leaf"], segs=8, rings=5))
    export(name, o)


# ------------------------------------------------------------ VÉGÉTATION
def palm(name, height=7.2, bend=0.9, fronds=10, seed=1, style=0):
    rnd = random.Random(seed)
    o = []
    nseg = 8
    pts = []
    for i in range(nseg + 1):
        t = i / nseg
        pts.append(Vector((bend * t * t, bend * 0.28 * math.sin(t * 2.4), height * t)))
    # bulge de base
    o.append(cyl((0, 0, 0), (pts[0].x + 0.02, pts[0].y, 0.7), 0.48, C.P["bark"], r2=0.30, verts=10))
    for i in range(nseg):
        r1 = 0.28 - 0.10 * (i / nseg)
        r2 = 0.28 - 0.10 * ((i + 1) / nseg)
        o.append(cyl(pts[i], pts[i + 1], r1, C.P["bark"], r2=r2, verts=10))
        o.append(torus(pts[i] + Vector((0, 0, 0.03)), r1 * 1.04, 0.035, C.P["bark"], scale=(1, 1, 0.9), nseg=5, mseg=10))
    top = pts[-1]
    o.append(sphere(top, (0.36, 0.36, 0.42), C.P["leaf_dark"], segs=12, rings=7))
    for k in range(4):
        a = k * 1.57 + rnd.uniform(-0.3, 0.3)
        o.append(sphere(top + Vector((0.27 * math.cos(a), 0.27 * math.sin(a), -0.28)), (0.19, 0.19, 0.20), C.P["coconut"], segs=10, rings=6))
    mats = (C.P["leaf"], C.P["leaf_bright"], C.P["leaf_dark"])
    mats2 = (C.P["leaf_bright"], C.P["leaf"], C.P["leaf_dark"])
    mats3 = (C.P["leaf_dark"], C.P["leaf"], C.P["leaf_dark"])
    for k in range(fronds):
        hd = k * (2 * math.pi / fronds) + rnd.uniform(-0.16, 0.16)
        L = rnd.uniform(3.0, 3.9) * (0.85 if style == 1 else 1.0)
        lift = rnd.uniform(0.45, 0.8)
        droop = rnd.uniform(0.72, 1.02)
        mm = mats if k % 3 == 0 else (mats2 if k % 3 == 1 else mats3)
        frond(o, top + Vector((0, 0, 0.18)), hd, L, rnd.uniform(1.0, 1.3), lift, droop, mm, pairs=11)
    if style == 1:
        # palmes sèches pendantes
        for k in range(2):
            frond(o, top + Vector((0, 0, 0.05)), rnd.uniform(0, 6.28), 2.6, 0.8, 0.15, 1.9, (C.P["leaf_dry"], C.P["leaf_dry"], C.P["bark"]), pairs=9)
    # liane le long du tronc
    for k in range(2):
        a0 = rnd.uniform(0, 6.28)
        prev = None
        for j in range(5):
            t = 0.25 + 0.15 * j
            idx = min(nseg, int(t * nseg))
            p = pts[idx] + Vector((0.3 * math.cos(a0 + j * 0.5), 0.3 * math.sin(a0 + j * 0.5), 0.1))
            if prev is not None:
                o.append(cyl(prev, p, 0.03, C.P["leaf_dark"], verts=5))
                o.append(sphere(p, (0.16, 0.1, 0.12), C.P["leaf"] if j % 2 else C.P["leaf_dark"], segs=8, rings=5))
            prev = p
    export(name, o)


def fern(name, s=1.0, seed=3):
    rnd = random.Random(seed)
    o = []
    for k in range(8):
        hd = k * (2 * math.pi / 8) + rnd.uniform(-0.2, 0.2)
        frond(o, (rnd.uniform(-0.1, 0.1), rnd.uniform(-0.1, 0.1), 0.03), hd, rnd.uniform(0.85, 1.15) * s, rnd.uniform(0.42, 0.58) * s, rnd.uniform(0.75, 1.05), rnd.uniform(1.0, 1.35), (C.P["leaf_bright"], C.P["leaf"], C.P["leaf_dark"]), pairs=6, thick=0.02)
    export(name, o)


def bush(name, s=1.0, seed=4, flowers=True):
    rnd = random.Random(seed)
    o = []
    mats = [C.P["leaf_dark"], C.P["leaf"], C.P["leaf_bright"]]
    for k in range(8):
        a = rnd.uniform(0, 6.28)
        r = rnd.uniform(0.05, 0.55) * s
        sz = rnd.uniform(0.38, 0.72) * s
        c = Vector((r * math.cos(a), r * math.sin(a) * 0.7, sz * 0.65))
        o.append(ico(c, (sz, sz * 0.9, sz * 0.78), mats[k % 3], subdiv=2, noise=0.16, seed=seed * 10 + k))
    if flowers:
        for k in range(6):
            a = rnd.uniform(0, 6.28)
            r = rnd.uniform(0.25, 0.6) * s
            o.append(sphere((r * math.cos(a), r * math.sin(a) * 0.6, rnd.uniform(0.55, 0.95) * s), 0.075 * s, C.P["flower"] if k % 2 else C.P["flower_y"], segs=8, rings=5))
    export(name, o)


def rock(name, seed=5, s=1.0, moss=True):
    rnd = random.Random(seed)
    o = []
    o.append(ico((0, 0, 0.42 * s), (1.25 * s, 0.95 * s, 0.72 * s), C.P["rock"], subdiv=2, noise=0.24, seed=seed))
    o.append(ico((0.85 * s, 0.25 * s, 0.22 * s), (0.62 * s, 0.55 * s, 0.42 * s), C.P["rock"], subdiv=2, noise=0.24, seed=seed + 1))
    o.append(ico((-0.75 * s, -0.32 * s, 0.16 * s), (0.48 * s, 0.42 * s, 0.32 * s), C.P["rock"], subdiv=1, noise=0.22, seed=seed + 2))
    if moss:
        o.append(ico((-0.15 * s, 0.12 * s, 0.92 * s), (0.78 * s, 0.6 * s, 0.20 * s), C.P["leaf_dark"], subdiv=2, noise=0.22, seed=seed + 3))
        o.append(ico((0.55 * s, 0.3 * s, 0.62 * s), (0.42 * s, 0.36 * s, 0.16 * s), C.P["leaf"], subdiv=1, noise=0.2, seed=seed + 4))
    export(name, o)


def log(name="log"):
    o = []
    o.append(cyl((-1.3, 0, 0.36), (1.3, 0, 0.36), 0.36, C.P["bark"], r2=0.31, verts=14))
    for sx, rr in ((-1, 0.36), (1, 0.31)):
        o.append(cyl((1.3 * sx - 0.03 * sx, 0, 0.36), (1.3 * sx + 0.03 * sx, 0, 0.36), rr * 0.86, C.P["wood"], verts=14))
        o.append(torus((1.3 * sx, 0, 0.36), rr * 0.55, 0.03, C.P["bark"], rot=(0, math.pi / 2, 0), nseg=5, mseg=12))
    o.append(ico((0.1, 0.05, 0.62), (1.0, 0.34, 0.20), C.P["leaf_dark"], subdiv=2, noise=0.2, seed=31))
    o.append(ico((0.5, -0.12, 0.68), (0.45, 0.28, 0.14), C.P["ground"], subdiv=2, noise=0.2, seed=32))
    for k in range(3):
        x = -0.6 + k * 0.5
        o.append(sphere((x, 0.36, 0.74), (0.16, 0.10, 0.08), C.P["flower_y"] if k % 2 else C.P["leaf_bright"], segs=8, rings=5))
    export(name, o)


# ------------------------------------------------------------ RUINES / TEMPLE
def column_parts(o, x, y, h, r=0.42):
    o.append(box((x, y, 0.18), (1.3, 1.3, 0.36), C.P["stone"], bevel=0.08, uv=1.2))
    o.append(box((x, y, 0.44), (1.05, 1.05, 0.16), C.P["stone"], bevel=0.06, uv=1.0))
    o.append(torus((x, y, 0.56), r * 0.98, 0.085, C.P["stone"], nseg=6, mseg=16))
    o.append(cyl((x, y, 0.6), (x, y, h), r, C.P["stone"], r2=r * 0.88, verts=14))
    for k in range(4):
        a = k * 1.5708 + 0.4
        o.append(cyl((x + r * 0.99 * math.cos(a), y + r * 0.99 * math.sin(a), 0.72), (x + r * 0.88 * math.cos(a), y + r * 0.88 * math.sin(a), h - 0.12), 0.06, C.P["stone"], verts=6))
    o.append(box((x, y, h + 0.12), (1.15, 1.15, 0.24), C.P["stone"], bevel=0.08, uv=0.9))
    o.append(box((x, y, h + 0.34), (1.4, 1.4, 0.24), C.P["stone"], bevel=0.09, uv=1.0))


def vine(o, top, length, seed, r=0.035, leaves=True):
    rnd = random.Random(seed)
    p = Vector(top)
    for j in range(5):
        q = p + Vector((rnd.uniform(-0.16, 0.16), rnd.uniform(-0.06, 0.06), -length / 5))
        o.append(cyl(p, q, r * (1 - j * 0.1), C.P["leaf_dark"], r2=r * (0.9 - j * 0.1), verts=5))
        if leaves:
            o.append(sphere(q + Vector((0, -0.02, 0)), (0.17, 0.08, 0.13), C.P["leaf"] if j % 2 else C.P["leaf_dark"], segs=8, rings=5))
        p = q


def ruin_column(name="ruin_column"):
    o = []
    column_parts(o, 0, 0, 4.0)
    o.append(ico((0.12, 0.08, 4.65), (0.45, 0.4, 0.32), C.P["stone"], subdiv=1, noise=0.25, seed=41))
    o.append(ico((-0.35, -0.3, 0.5), (0.42, 0.36, 0.30), C.P["leaf_dark"], subdiv=2, noise=0.2, seed=42))
    o.append(ico((0.35, 0.28, 3.9), (0.4, 0.34, 0.3), C.P["leaf"], subdiv=2, noise=0.2, seed=43))
    vine(o, (0.38, -0.42, 4.1), 1.8, 44)
    vine(o, (-0.4, 0.35, 4.3), 2.4, 45)
    export(name, o)


def ruin_arch(name="ruin_arch"):
    o = []
    column_parts(o, -2.3, 0, 4.6, r=0.5)
    column_parts(o, 2.3, 0, 4.6, r=0.5)
    o.append(box((0, 0, 5.42), (6.1, 1.35, 0.95), C.P["stone"], bevel=0.14, uv=2.2))
    o.append(box((0, 0, 6.05), (6.6, 1.65, 0.34), C.P["stone"], bevel=0.12, uv=2.4))
    o.append(ico((0.4, 0, 6.35), (0.9, 0.7, 0.42), C.P["stone"], subdiv=2, noise=0.25, seed=51))
    for i in range(7):
        o.append(box((-1.8 + i * 0.6, -0.70, 5.42), (0.36, 0.06, 0.30) if i % 2 else (0.20, 0.06, 0.52), C.P["em_cyan"], rot=(0, 0, 0), bevel=0.02))
    for (x, y, z, s) in ((-2.3, -0.3, 4.55, 0.5), (2.2, 0.25, 5.85, 0.55), (-0.6, 0.2, 6.3, 0.4), (2.6, -0.35, 0.45, 0.5)):
        o.append(ico((x, y, z), (s, s * 0.85, s * 0.6), C.P["leaf_dark"], subdiv=2, noise=0.22, seed=55 + int(x * 3)))
    vine(o, (-2.85, -0.5, 5.1), 2.6, 61)
    vine(o, (1.4, -0.72, 5.0), 1.9, 62)
    vine(o, (2.6, 0.4, 5.0), 2.2, 63)
    export(name, o)


def temple_wall(name="temple_wall"):
    o = []
    o.append(box((0, 0, 2.75), (7.6, 1.6, 5.5), C.P["stone"], bevel=0.16, uv=2.6))
    for i in range(4):
        o.append(box((-2.85 + i * 1.9, 0, 5.72), (1.05, 1.7, 0.62), C.P["stone"], bevel=0.12, uv=0.8))
    for sx in (-1, 1):
        o.append(box((3.25 * sx, -0.25, 2.3), (0.95, 2.15, 4.6), C.P["stone"], bevel=0.14, uv=1.6))
    # niche centrale + glyphes lumineux
    o.append(box((0, -0.82, 2.55), (1.9, 0.14, 3.3), C.P["metal_dark"], bevel=0.05))
    for sx in (-1, 1):
        o.append(sphere((0.46 * sx, -0.93, 2.95), (0.14, 0.06, 0.20), C.P["em_cyan"]))
        o.append(box((0, -0.93, 2.35), (0.95, 0.05, 0.10), C.P["em_cyan"], bevel=0.02))
        o.append(box((0, -0.93, 2.05), (0.55, 0.05, 0.10), C.P["em_cyan"], bevel=0.02))
    for i, x in enumerate((-2.2, -1.7, 1.7, 2.2)):
        for k in range(3):
            o.append(box((x, -0.83, 1.4 + k * 0.95), (0.20, 0.06, 0.52) if (i + k) % 2 else (0.5, 0.06, 0.18), C.P["em_cyan"], bevel=0.02))
    for (x, y, z, s) in ((-3.3, -0.3, 5.65, 0.6), (2.6, -0.2, 6.0, 0.5), (0.8, 0.2, 6.05, 0.45), (-1.4, -0.4, 5.9, 0.42), (3.2, -0.4, 0.6, 0.55), (-3.3, 0.1, 1.2, 0.4)):
        o.append(ico((x, y, z), (s * 1.2, s, s * 0.65), C.P["leaf_dark"] if int(x * 7) % 2 else C.P["leaf"], subdiv=2, noise=0.24, seed=71 + int(x * 5)))
    for k in range(4):
        vine(o, (-3.0 + k * 1.7, -0.86, 5.2 + (k % 2) * 0.4), 1.6 + (k % 3) * 0.6, 80 + k)
    export(name, o)


def gate_tower(name="gate_tower"):
    o = []
    o.append(box((0, 0, 4.3), (2.2, 2.5, 8.6), C.P["stone"], bevel=0.18, uv=2.4))
    o.append(box((0, 0, 0.45), (2.85, 3.1, 0.9), C.P["stone"], bevel=0.14, uv=1.2))
    o.append(box((0, 0, 8.95), (2.75, 3.0, 0.62), C.P["stone"], bevel=0.14, uv=1.0))
    o.append(box((0, 0, 9.5), (1.5, 1.7, 0.55), C.P["stone"], bevel=0.12, uv=0.8))
    o.append(torus((0, 0, 9.95), 0.9, 0.16, C.P["metal_dark"], nseg=6, mseg=16))
    o.append(sphere((0, 0, 10.05), (0.72, 0.72, 0.42), C.P["em_orange"], segs=14, rings=8))
    o.append(sphere((0, 0, 10.45), (0.5, 0.5, 0.28), C.P["em_yellow"], segs=10, rings=6))
    for k in range(4):
        o.append(box((0, -1.28, 1.6 + k * 1.55), (0.5, 0.07, 0.42) if k % 2 else (0.9, 0.07, 0.22), C.P["em_cyan"], bevel=0.025))
    for sx in (-1, 1):
        o.append(box((1.02 * sx, -1.27, 5.4), (0.16, 0.07, 3.2), C.P["em_cyan"], bevel=0.03))
    for (x, y, z, s) in ((-1.1, -0.4, 8.9, 0.55), (1.0, 0.3, 9.2, 0.45), (1.2, -0.4, 1.0, 0.5), (-1.35, 0.4, 3.3, 0.45), (0.4, 0.6, 9.75, 0.4)):
        o.append(ico((x, y, z), (s * 1.15, s, s * 0.6), C.P["leaf_dark"] if int(x * 9) % 2 else C.P["leaf"], subdiv=2, noise=0.22, seed=91 + int(x * 11)))
    for k in range(3):
        vine(o, (-1.0 + k * 0.9, -1.3, 8.7), 1.8 + k * 0.5, 95 + k)
    export(name, o)


def totem(name="totem"):
    o = []
    o.append(box((0, 0, 0.3), (1.25, 0.95, 0.6), C.P["stone"], bevel=0.1, uv=0.8))
    z = 0.6
    wood = C.P["belt"]
    for k in range(3):
        hh = 0.92
        o.append(box((0, 0, z + hh / 2), (0.95 - k * 0.05, 0.78, hh), wood if k % 2 == 0 else C.P["stone"], bevel=0.10, uv=1.0))
        # visage
        for sx in (-1, 1):
            o.append(sphere((0.25 * sx, -0.40, z + 0.62), (0.11, 0.05, 0.09), C.P["em_orange"]))
            o.append(box((0.25 * sx, -0.42, z + 0.76), (0.28, 0.06, 0.08), C.P["stone"], rot=(0, -0.3 * sx, 0), bevel=0.02))
            o.append(cone((0.25 * sx, -0.44, z + 0.5), 0.05, 0.01, 0.16, C.P["metal_light"], rot=(math.pi, 0, 0), verts=6, smooth=False))
        o.append(box((0, -0.42, z + 0.22), (0.46, 0.08, 0.16), C.P["metal_dark"], bevel=0.03))
        for sx in (-1, 1):
            o.append(box((0.36 * sx, 0, z + 0.48), (0.10, 0.5, 0.55), C.P["stone"], bevel=0.04))
        z += hh
    # ailes et coiffe
    for sx in (-1, 1):
        o.append(box((0.95 * sx, 0.0, z - 0.35), (1.15, 0.14, 0.42), wood, rot=(0, -0.45 * sx, 0), bevel=0.05))
        o.append(box((1.25 * sx, 0.0, z - 0.05), (0.65, 0.12, 0.26), C.P["leaf_dark"], rot=(0, -0.75 * sx, 0), bevel=0.04))
    o.append(cone((0, 0, z + 0.4), 0.58, 0.05, 0.85, C.P["stone"], verts=8, smooth=False))
    o.append(sphere((0, 0, z + 0.8), 0.13, C.P["em_red"]))
    for (x, y, s) in ((0.45, 0.3, 0.28), (-0.5, 0.2, 0.3)):
        o.append(ico((x, y, 2.3), (s, s, s * 0.6), C.P["leaf_dark"], subdiv=1, noise=0.2, seed=101))
    export(name, o)


def statue(name="statue"):
    o = []
    o.append(box((0, 0, 0.55), (2.3, 2.0, 1.1), C.P["stone"], bevel=0.14, uv=1.6))
    o.append(box((0, 0, 1.2), (1.9, 1.7, 0.3), C.P["stone"], bevel=0.1, uv=1.0))
    # tête de jaguar
    o.append(sphere((0, 0.05, 2.55), (1.12, 1.18, 0.98), C.P["stone"], segs=20, rings=12))
    o.append(box((0, -0.85, 2.35), (1.15, 0.85, 0.72), C.P["stone"], bevel=0.22, segs=2, uv=1.6))
    o.append(sphere((0, -1.22, 2.48), (0.42, 0.26, 0.26), C.P["metal_dark"]))
    for sx in (-1, 1):
        o.append(cone((0.66 * sx, 0.05, 3.42), 0.42, 0.06, 0.62, C.P["stone"], rot=(0.1 * sx, 0.22 * sx, 0), verts=8, smooth=False))
        o.append(cone((0.42 * sx, -1.14, 2.12), 0.11, 0.015, 0.42, C.P["metal_light"], rot=(math.pi, 0, 0), verts=7, smooth=False))
        o.append(torus((0.48 * sx, -0.86, 2.82), 0.25, 0.07, C.P["stone"], rot=(math.pi / 2, 0, 0), nseg=5, mseg=12))
        o.append(sphere((0.48 * sx, -0.92, 2.82), (0.15, 0.09, 0.12), C.P["em_orange"]))
        o.append(box((0.5 * sx, -0.98, 3.02), (0.62, 0.18, 0.20), C.P["stone"], rot=(0, -0.3 * sx, 0), bevel=0.06))
        o.append(box((0.95 * sx, -0.3, 2.5), (0.25, 1.4, 0.6), C.P["stone"], bevel=0.1))
    o.append(box((0, -0.86, 1.68), (1.5, 0.12, 0.28), C.P["em_cyan"], bevel=0.04))
    for k in range(5):
        o.append(box((-0.6 + k * 0.3, -0.93, 1.68), (0.08, 0.14, 0.34), C.P["stone"]))
    for (x, y, z, s) in ((-0.7, 0.2, 3.25, 0.5), (0.8, 0.1, 3.2, 0.42), (0.2, -0.5, 3.45, 0.34), (-1.1, -0.3, 0.95, 0.4)):
        o.append(ico((x, y, z), (s * 1.2, s, s * 0.6), C.P["leaf_dark"] if int(x * 8) % 2 else C.P["leaf"], subdiv=2, noise=0.22, seed=111 + int(x * 13)))
    vine(o, (-0.9, -0.9, 1.2), 0.9, 120)
    export(name, o)


# ------------------------------------------------------------ PROPS
def crate(name="crate"):
    o = []
    s = 1.16
    o.append(box((0, 0, s / 2), (s, s, s), C.P["wood"], bevel=0.06, uv=1.4))
    for sx in (-1, 1):
        for sy in (-1, 1):
            o.append(box((0.55 * sx, 0.55 * sy, s / 2), (0.10, 0.10, s + 0.02), C.P["metal_dark"], bevel=0.02))
    for sz in (0.10, s - 0.10):
        for sy in (-1, 1):
            o.append(box((0, 0.59 * sy, sz), (s + 0.03, 0.05, 0.10), C.P["metal_dark"], bevel=0.015))
        for sx in (-1, 1):
            o.append(box((0.59 * sx, 0, sz), (0.05, s + 0.03, 0.10), C.P["metal_dark"], bevel=0.015))
    o.append(box((0, -0.60, s / 2), (0.62, 0.04, 0.30), C.P["hazard"], rot=(0, 0.62, 0), bevel=0.015))
    export(name, o)


def barrel(name="barrel"):
    o = []
    o.append(cyl((0, 0, 0), (0, 0, 1.1), 0.42, C.P["barrel_red"], verts=18))
    o.append(cyl((0, 0, 0.06), (0, 0, 0.13), 0.44, C.P["metal_dark"], verts=18))
    o.append(cyl((0, 0, 0.54), (0, 0, 0.61), 0.44, C.P["metal_dark"], verts=18))
    o.append(cyl((0, 0, 1.0), (0, 0, 1.08), 0.44, C.P["metal_dark"], verts=18))
    o.append(cyl((0, 0, 0.70), (0, 0, 0.92), 0.427, C.P["hazard"], verts=18))
    o.append(cyl((0, 0, 1.085), (0, 0, 1.12), 0.36, C.P["metal"], verts=18))
    for k in range(3):
        a = k * 2.09
        o.append(box((0.36 * math.cos(a), 0.36 * math.sin(a), 0.81), (0.14, 0.05, 0.17), C.P["metal_dark"], rot=(0, 0, a + math.pi / 2), bevel=0.015))
    o.append(cyl((0.16, -0.08, 1.11), (0.20, -0.10, 1.24), 0.07, C.P["metal_dark"], verts=10))
    export(name, o)


def barrier(name="barrier"):
    o = []
    o.append(box((0, 0, 0.32), (2.4, 0.75, 0.64), C.P["stone"], bevel=0.10, uv=1.8))
    o.append(box((0, 0.0, 0.82), (1.85, 0.68, 0.42), C.P["stone"], bevel=0.09, uv=1.4))
    for sx in (-1, 1):
        o.append(box((1.0 * sx, 0, 0.45), (0.40, 0.85, 0.9), C.P["stone"], bevel=0.08, uv=1.0))
        o.append(box((0.92 * sx, -0.44, 0.84), (0.10, 0.08, 1.1), C.P["metal_dark"], bevel=0.02))
        o.append(sphere((0.92 * sx, -0.50, 1.42), 0.06, C.P["metal_light"]))
    for k in range(3):
        o.append(sphere((-0.62 + k * 0.62, 0.28, 1.10), (0.34, 0.26, 0.20), C.P["olive"], segs=10, rings=6))
    for k in range(3):
        o.append(box((-0.5 + k * 0.5, -0.38, 0.45), (0.14, 0.05, 0.14), C.P["hazard"], rot=(0, 0.78, 0), bevel=0.01))
    export(name, o)


def lantern(name="lantern"):
    o = []
    o.append(box((0, 0, 0.14), (0.5, 0.5, 0.28), C.P["stone"], bevel=0.08, uv=0.8))
    o.append(cyl((0, 0, 0.25), (0, 0, 2.7), 0.10, C.P["wood"], r2=0.075, verts=8))
    o.append(cyl((0, 0, 2.62), (0.62, 0, 2.62), 0.055, C.P["wood"], verts=8))
    o.append(cyl((0.60, 0, 2.62), (0.60, 0, 2.30), 0.022, C.P["metal_dark"], verts=6))
    o.append(box((0.60, 0, 2.12), (0.30, 0.30, 0.06), C.P["metal_dark"], bevel=0.03))
    o.append(sphere((0.60, 0, 1.96), (0.15, 0.15, 0.20), C.P["em_orange"], segs=12, rings=8))
    o.append(sphere((0.60, 0, 1.96), (0.085, 0.085, 0.13), C.P["em_yellow"], segs=10, rings=6))
    o.append(box((0.60, 0, 1.80), (0.30, 0.30, 0.05), C.P["metal_dark"], bevel=0.025))
    for k in range(4):
        a = k * 1.57 + 0.78
        o.append(cyl((0.60 + 0.14 * math.cos(a), 0.14 * math.sin(a), 1.84), (0.60 + 0.14 * math.cos(a), 0.14 * math.sin(a), 2.10), 0.018, C.P["metal_dark"], verts=6))
    vine(o, (0, 0, 2.6), 1.4, 131)
    export(name, o)


# ------------------------------------------------------------ ARRIÈRE-PLAN
def cliff(name="cliff", w=15.0, d=7.0, h=14.0, seed=1):
    rnd = random.Random(seed)
    o = []
    o.append(box((0, 0, h / 2), (w, d, h), C.P["rock"], bevel=0.9, segs=3, uv=4.0))
    for sx in (-1, 1):
        o.append(box((sx * (w / 2 - 0.4), rnd.uniform(-0.5, 0.5), h * 0.42), (w * 0.26, d * 0.85, h * 0.84), C.P["rock"], bevel=0.6, segs=2, uv=3.0))
        o.append(ico((sx * (w / 2 + 0.4), 0.3, h * 0.24), (w * 0.2, d * 0.42, h * 0.26), C.P["rock"], subdiv=2, noise=0.22, seed=seed + int(sx)))
    o.append(box((0, 0, h + 0.15), (w * 0.86, d * 0.9, 0.6), C.P["ground"], bevel=0.3, segs=2, uv=3.2))
    for k in range(6):
        x = rnd.uniform(-w * 0.38, w * 0.38)
        z = rnd.uniform(0.25, h * 0.75)
        sx = rnd.uniform(1.0, 2.0)
        o.append(ico((x, -d / 2 - 0.15, z), (sx, 0.9, sx * 0.8), C.P["rock"], subdiv=2, noise=0.25, seed=seed * 5 + k))
    for k in range(8):
        x = rnd.uniform(-w * 0.4, w * 0.4)
        top = h + 0.3
        L = rnd.uniform(2.0, 5.0)
        vine(o, (x, -d / 2 - 0.1, top), L, seed * 9 + k, r=0.05)
    for k in range(5):
        x = rnd.uniform(-w * 0.36, w * 0.36)
        o.append(ico((x, rnd.uniform(-1, 0), h + 0.5), (rnd.uniform(0.8, 1.4), rnd.uniform(0.7, 1.1), rnd.uniform(0.5, 0.8)), C.P["leaf_dark"] if k % 2 else C.P["leaf"], subdiv=2, noise=0.22, seed=seed * 13 + k))
    export(name, o)


def giant_tree(name="giant_tree", height=17.0, seed=2):
    rnd = random.Random(seed)
    o = []
    o.append(cyl((0, 0, 0), (0.6, 0.3, height * 0.72), 1.55, C.P["bark"], r2=0.85, verts=14))
    o.append(cyl((0.6, 0.3, height * 0.72), (1.0, 0.5, height * 0.95), 0.85, C.P["bark"], r2=0.45, verts=12))
    for k in range(7):
        a = k * (2 * math.pi / 7) + rnd.uniform(-0.2, 0.2)
        o.append(cyl((1.1 * math.cos(a), 1.1 * math.sin(a), 1.6), (3.4 * math.cos(a), 3.4 * math.sin(a), 0.0), 0.55, C.P["bark"], r2=0.16, verts=8))
    for k in range(6):
        z = 2.0 + k * 2.2
        r = 1.5 - 0.11 * k
        o.append(torus((0.02 * k, 0.01 * k, z), r * 1.0, 0.13, C.P["bark"], scale=(1, 1, 0.7), nseg=5, mseg=14))
    # branches
    for k in range(5):
        a = k * 1.26 + rnd.uniform(-0.3, 0.3)
        z0 = height * rnd.uniform(0.58, 0.78)
        L = rnd.uniform(4.0, 6.5)
        p0 = Vector((0.7, 0.35, z0))
        p1 = p0 + Vector((L * math.cos(a), L * math.sin(a), L * 0.35))
        o.append(cyl(p0, p1, 0.42, C.P["bark"], r2=0.16, verts=8))
    # canopée
    mats = [C.P["leaf_dark"], C.P["leaf"], C.P["leaf_bright"], C.P["leaf_dark"]]
    for k in range(15):
        a = rnd.uniform(0, 6.28)
        r = rnd.uniform(0.5, 5.2)
        z = height * rnd.uniform(0.78, 1.08)
        s = rnd.uniform(1.8, 3.2)
        o.append(ico((0.7 + r * math.cos(a), 0.4 + r * math.sin(a), z), (s * 1.15, s, s * 0.72), mats[k % 4], subdiv=2, noise=0.22, seed=seed * 17 + k))
    for k in range(5):
        a = rnd.uniform(0, 6.28)
        r = rnd.uniform(2.0, 4.6)
        vine(o, (r * math.cos(a), r * math.sin(a), height * 0.82), rnd.uniform(3.0, 6.0), seed * 23 + k, r=0.055)
    export(name, o)


def canopy_fg(name="canopy_fg", seed=6):
    rnd = random.Random(seed)
    o = []
    mats = [C.P["leaf_dark"], C.P["leaf"], C.P["leaf_dark"], C.P["leaf_bright"]]
    for k in range(7):
        o.append(ico((rnd.uniform(-1.6, 1.6), rnd.uniform(-0.8, 0.8), rnd.uniform(-0.7, 0.9)), (rnd.uniform(0.9, 1.5), rnd.uniform(0.7, 1.1), rnd.uniform(0.5, 0.8)), mats[k % 4], subdiv=2, noise=0.26, seed=seed * 3 + k))
    for k in range(5):
        x = rnd.uniform(-1.4, 1.4)
        vine(o, (x, rnd.uniform(-0.4, 0.4), -0.3), rnd.uniform(1.6, 3.4), seed * 7 + k, r=0.045)
    export(name, o)


def vine_hang(name="vine_hang", seed=7):
    rnd = random.Random(seed)
    o = []
    for k in range(6):
        x = -1.1 + k * 0.44 + rnd.uniform(-0.1, 0.1)
        y = rnd.uniform(-0.25, 0.25)
        vine(o, (x, y, 0), rnd.uniform(2.8, 5.2), seed * 11 + k, r=0.045)
        o.append(sphere((x, y, 0.12), (0.2, 0.2, 0.16), C.P["leaf_dark"], segs=8, rings=5))
    export(name, o)


def leaf_fg(name="leaf_fg", seed=8):
    rnd = random.Random(seed)
    o = []
    for k in range(5):
        hd = -0.7 + k * 0.35 + rnd.uniform(-0.1, 0.1)
        frond(o, (rnd.uniform(-0.3, 0.3), rnd.uniform(-0.2, 0.2), 0), hd, rnd.uniform(2.2, 2.8), rnd.uniform(0.85, 1.1), rnd.uniform(0.45, 0.8), rnd.uniform(1.25, 1.55), (C.P["leaf_dark"], C.P["leaf"], C.P["leaf_dark"]), pairs=12, thick=0.03)
    export(name, o)


def waterfall_rock(name="waterfall_rock", seed=12):
    o = []
    o.append(box((0, 0, 5.5), (11.0, 5.0, 11.0), C.P["rock"], bevel=0.7, segs=3, uv=3.5))
    for sx in (-1, 1):
        o.append(box((4.4 * sx, -0.6, 3.4), (4.2, 4.2, 6.8), C.P["rock"], bevel=0.6, segs=2, uv=2.6))
        o.append(ico((5.6 * sx, -0.5, 1.3), (1.6, 1.8, 1.5), C.P["rock"], subdiv=2, noise=0.24, seed=seed + int(sx) * 2))
    o.append(box((0, 0.6, 11.15), (11.4, 5.0, 0.6), C.P["ground"], bevel=0.3, segs=2, uv=3.0))
    # encadrement de la cascade (lévriers rocheux)
    for sx in (-1, 1):
        for k in range(3):
            o.append(ico((2.3 * sx, -2.4, 1.6 + k * 2.6), (1.2, 1.1, 1.6), C.P["rock"], subdiv=2, noise=0.26, seed=seed * 3 + k + int(sx) * 5))
    for k in range(5):
        vine(o, (-3.6 + k * 1.8, -2.55, 10.6), 2.2 + (k % 3) * 1.2, seed * 5 + k, r=0.055)
    for (x, y, z, s) in ((-4.2, -1, 11.5, 0.9), (3.8, -0.4, 11.6, 0.8), (0.2, 1.5, 11.7, 0.9), (-1.8, -2.2, 1.0, 0.85)):
        o.append(ico((x, y, z), (s * 1.3, s, s * 0.65), C.P["leaf_dark"] if int(x * 5) % 2 else C.P["leaf"], subdiv=2, noise=0.22, seed=seed * 7 + int(x * 9)))
    export(name, o)


def main():
    reset_scene()
    C.P = make_palette()
    ground_block("ground_block_a", seed=1, variant=0)
    ground_block("ground_block_b", seed=2, variant=1)
    ground_edge("ground_edge")
    platform("platform_a", 4.0, 3.0, 0)
    platform("platform_b", 3.0, 2.4, 1)
    bridge_segment()
    palm("palm_a", height=7.4, bend=0.9, fronds=11, seed=1, style=0)
    palm("palm_b", height=6.2, bend=-1.2, fronds=9, seed=2, style=1)
    fern("fern", 1.0, 3)
    bush("bush", 1.0, 4)
    rock("rock_a", seed=5)
    rock("rock_b", seed=9, s=1.35, moss=False)
    log()
    ruin_column()
    ruin_arch()
    temple_wall()
    gate_tower()
    totem()
    statue()
    crate()
    barrel()
    barrier()
    lantern()
    cliff("cliff_a", 15.0, 7.0, 14.0, 1)
    cliff("cliff_b", 11.0, 6.0, 9.5, 2)
    giant_tree("giant_tree_a", 17.0, 2)
    giant_tree("giant_tree_b", 13.0, 5)
    canopy_fg()
    vine_hang()
    leaf_fg()
    waterfall_rock()
    print("[DONE] décor")


if __name__ == "__main__":
    main()
