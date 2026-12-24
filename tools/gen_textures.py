#!/usr/bin/env python3
"""Génère toutes les textures procédurales (PBR, ciel, particules) — aucun asset externe."""
import os
import numpy as np
from PIL import Image, ImageDraw, ImageFilter

OUT = os.path.join(os.path.dirname(__file__), "..", "assets", "textures")
os.makedirs(OUT, exist_ok=True)
rng = np.random.default_rng(1987)


def periodic_noise(n, period, seed):
    g = np.random.default_rng(seed).random((period, period))
    ys = np.linspace(0, period, n, endpoint=False)
    xs = np.linspace(0, period, n, endpoint=False)
    y0 = np.floor(ys).astype(int) % period
    x0 = np.floor(xs).astype(int) % period
    y1 = (y0 + 1) % period
    x1 = (x0 + 1) % period
    fy = (ys - np.floor(ys))[:, None]
    fx = (xs - np.floor(xs))[None, :]
    fy = fy * fy * (3 - 2 * fy)
    fx = fx * fx * (3 - 2 * fx)
    a = g[y0][:, x0]
    b = g[y0][:, x1]
    c = g[y1][:, x0]
    d = g[y1][:, x1]
    return (a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d * fx) * fy


def fbm(n, seed, octaves=5, base=4, gain=0.5):
    out = np.zeros((n, n))
    amp = 1.0
    tot = 0.0
    p = base
    for o in range(octaves):
        out += amp * periodic_noise(n, min(p, n // 2), seed + o * 17)
        tot += amp
        amp *= gain
        p *= 2
    return out / tot


def norm(a):
    return (a - a.min()) / (a.max() - a.min() + 1e-9)


def lerp(a, b, t):
    t = np.asarray(t)
    if t.ndim == 0:
        return a * (1 - t) + b * t
    if t.ndim == a.ndim - 1:
        t = t[..., None]
    return a * (1 - t) + b * t


def hexc(h):
    h = h.lstrip("#")
    return np.array([int(h[i : i + 2], 16) / 255.0 for i in (0, 2, 4)], dtype=np.float32)


def save(name, arr):
    arr = np.clip(arr, 0, 1)
    img = Image.fromarray((arr[..., :3] * 255).astype(np.uint8)) if arr.ndim == 3 else Image.fromarray((arr * 255).astype(np.uint8), "L")
    img.save(os.path.join(OUT, name))
    print("texture", name, img.size)


def tile_blend(a, px, py):
    """rend une variation périodique en repliant."""
    return (np.roll(a, px, 0) + np.roll(a, py, 1) + np.roll(np.roll(a, px, 0), py, 1) + a) / 4.0


# ---------------------------------------------------------------- ciel golden hour
def make_sky():
    W, H = 2048, 1024
    yy, xx = np.mgrid[0:H, 0:W].astype(np.float32)
    v = yy / (H - 1)  # 0 haut, 1 bas
    stops = [
        (0.00, "#0e2a52"),
        (0.22, "#1d4f7a"),
        (0.42, "#3f8aa3"),
        (0.55, "#8ec6b8"),
        (0.64, "#ffd58f"),
        (0.72, "#ff9e57"),
        (0.82, "#c75a3b"),
        (1.00, "#3a2230"),
    ]
    img = np.zeros((H, W, 3), np.float32)
    for (t0, c0), (t1, c1) in zip(stops[:-1], stops[1:]):
        m = (v >= t0) & (v <= t1)
        k = np.clip((v - t0) / (t1 - t0), 0, 1)
        k = k * k * (3 - 2 * k)
        img[m] = lerp(hexc(c0)[None, None, :].repeat(H, 0).repeat(W, 1), hexc(c1)[None, None, :].repeat(H, 0).repeat(W, 1), k[..., None])[m]
    # soleil
    sx, sy = 0.65 * W, 0.60 * H
    d = np.sqrt((xx - sx) ** 2 + ((yy - sy) * 1.15) ** 2)
    glow = np.exp(-(d / 90.0) ** 2)[..., None]
    halo = np.exp(-(d / 320.0) ** 2)[..., None]
    img += hexc("#fff4d6") * glow * 1.15 + hexc("#ffb35c") * halo * 0.55
    # nuages stylisés (fbm étiré horizontalement)
    base = np.random.default_rng(7)
    n1 = np.zeros((H, W), np.float32)
    n2 = np.zeros((H, W), np.float32)
    for k in range(4):
        ph, pw = 6 * 2**k, 10 * 2**k
        g1 = base.random((ph, pw))
        g2 = base.random((ph, pw))
        for g, acc, per in ((g1, n1, 0.5**k), (g2, n2, 0.5**k)):
            ys = np.linspace(0, ph, H, endpoint=False)
            xs = np.linspace(0, pw, W, endpoint=False)
            y0 = ys.astype(int) % ph
            x0 = xs.astype(int) % pw
            fy = (ys - ys.astype(int))[:, None]
            fx = (xs - xs.astype(int))[None, :]
            fy = fy * fy * (3 - 2 * fy)
            fx = fx * fx * (3 - 2 * fx)
            a = g[y0][:, x0]
            b = g[y0][:, (x0 + 1) % pw]
            c = g[(y0 + 1) % ph][:, x0]
            d2 = g[(y0 + 1) % ph][:, (x0 + 1) % pw]
            acc += per * ((a * (1 - fx) + b * fx) * (1 - fy) + (c * (1 - fx) + d2 * fx) * fy)
    n1 = norm(n1)
    n2 = norm(n2)
    band = np.exp(-((v - 0.50) / 0.16) ** 2)  # bande de nuages à l'horizon
    cloud = np.clip((n1 - 0.46) * 2.6, 0, 1) * band * 1.15
    cloud2 = np.clip((n2 - 0.42) * 2.4, 0, 1) * np.exp(-((v - 0.33) / 0.13) ** 2) * 0.7
    dens = np.clip(cloud + cloud2, 0, 1)[..., None]
    # éclairage des nuages par le soleil : bord chaud, coeur violet-gris
    lit = np.exp(-(d / 520.0) ** 2)[..., None]
    ccol = hexc("#5d4a6e") * (1 - lit) + hexc("#ffd9a0") * lit
    img = img * (1 - dens * 0.8) + ccol * dens * 0.8
    # brume dorée en bas + vignette douce
    hz = np.clip((v - 0.58) / 0.3, 0, 1)[..., None]
    img = img * (1 - hz * 0.35) + hexc("#ffbe7a") * hz * 0.35
    img = np.clip(img, 0, 1) ** 0.95
    save("sky.png", img)


# ---------------------------------------------------------------- textures de matière
def make_ground():
    n = 1024
    a = fbm(n, 11, 5, 4)
    b = fbm(n, 23, 4, 16)
    c = fbm(n, 37, 3, 64)
    soil = lerp(hexc("#2e2318")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#6b4a2c")[None, None, :].repeat(n, 0).repeat(n, 1), norm(b)[..., None])
    moss = lerp(hexc("#1f3b1a")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#5d8f2e")[None, None, :].repeat(n, 0).repeat(n, 1), norm(c)[..., None])
    m = np.clip((a - 0.38) * 3.2, 0, 1)[..., None]
    img = soil * (1 - m) + moss * m
    # petites touches : fleurs rouges/jaunes, cailloux, herbes claires
    mask = c > 0.72
    img[mask] = lerp(img[mask], hexc("#8fbf3c")[None, :].repeat(mask.sum(), 0), 0.75)
    flat = img.reshape(-1, 3)
    for _ in range(900):
        x, y = rng.integers(0, n, 2)
        col = ["#d94b3d", "#f2c14e", "#a8d5ba", "#3a2b1f", "#e8e0c8"][rng.integers(0, 5)]
        flat[(y % n) * n + (x % n)] = hexc(col)
    img = flat.reshape(n, n, 3)
    img = np.array(Image.fromarray((np.clip(img, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.6))) / 255.0
    save("ground.png", img)


def make_rock():
    n = 1024
    a = fbm(n, 51, 5, 4)
    b = fbm(n, 67, 4, 20)
    strata = np.sin((np.linspace(0, 1, n)[:, None] * 13 + a * 4.5) * np.pi * 2) * 0.5 + 0.5
    col = lerp(hexc("#3d342e")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#9a8068")[None, None, :].repeat(n, 0).repeat(n, 1), norm(b * 0.6 + strata * 0.4)[..., None])
    crack = np.abs(fbm(n, 88, 4, 6) - 0.5)
    crack = np.clip(1 - crack * 28, 0, 1)[..., None]
    col = col * (1 - crack * 0.75)
    moss = np.clip((fbm(n, 97, 4, 3) - 0.52) * 5, 0, 1)[..., None] * np.clip((a - 0.3) * 3, 0, 1)[..., None]
    col = col * (1 - moss * 0.7) + lerp(hexc("#2f4d22")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#7ea23c")[None, None, :].repeat(n, 0).repeat(n, 1), norm(b)[..., None]) * moss * 0.7
    save("rock.png", np.array(Image.fromarray((np.clip(col, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.5))) / 255.0)


def make_stone():
    n = 1024
    img = np.zeros((n, n, 3))
    base = np.zeros((n, n))
    bh, bw = n // 4, n // 2
    for row in range(8):
        off = (row % 2) * bw // 2
        for col in range(-1, 3):
            x0 = col * bw + off
            y0 = row * bh
            shade = 0.82 + 0.18 * rng.random()
            tone = hexc("#56635a") * (0.85 + 0.25 * rng.random())
            tone = tone * (0.85 + 0.3 * np.array([rng.random(), rng.random(), rng.random()]))
            for y in range(y0, y0 + bh):
                for x in range(x0 + 2, x0 + bw - 2):
                    if 0 <= y < n:
                        img[y, x % n] = tone * shade
    grit = fbm(n, 123, 5, 8)
    grain = fbm(n, 131, 3, 96)
    col = img * (0.65 + 0.5 * norm(grit)[..., None]) * (0.9 + 0.2 * grain[..., None])
    mossm = np.clip((fbm(n, 141, 4, 5) - 0.5) * 4, 0, 1)[..., None] * np.clip((fbm(n, 151, 3, 24) - 0.38) * 3.5, 0, 1)[..., None]
    mossc = lerp(hexc("#27401e")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#6f9a3a")[None, None, :].repeat(n, 0).repeat(n, 1), norm(grit)[..., None])
    col = col * (1 - mossm * 0.85) + mossc * mossm * 0.85
    # joints sombres
    joint = np.zeros((n, n))
    for row in range(8):
        joint[row * bh : row * bh + 5, :] = 1
        off = (row % 2) * bw // 2
        for cidx in range(4):
            x = (cidx * bw + off) % n
            joint[row * bh : (row + 1) * bh, max(0, x - 3) : x + 4] = 1
    jm = joint[..., None]
    col = col * (1 - 0.65 * jm)
    save("stone.png", np.array(Image.fromarray((np.clip(col, 0, 1) * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(0.4))) / 255.0)


def make_bark():
    n = 512
    x = np.linspace(0, 1, n)[None, :]
    y = np.linspace(0, 1, n)[:, None]
    a = fbm(n, 211, 4, 6)
    rings = 0.5 + 0.5 * np.sin((y * 22 + 0.25 * np.sin(x * 6.28 * 3)) * np.pi * 2)
    rid = fbm(n, 223, 4, 16)
    col = lerp(hexc("#2c1d12")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#9a7448")[None, None, :].repeat(n, 0).repeat(n, 1), norm(rings * 0.45 + rid * 0.55)[..., None])
    col *= (0.6 + 0.6 * norm(a)[..., None])
    green = np.clip((fbm(n, 233, 3, 4) - 0.55) * 4, 0, 1)[..., None]
    col = col * (1 - green * 0.4) + hexc("#486b2a") * green * 0.4
    save("bark.png", np.clip(col, 0, 1))


def make_wood():
    W, H = 1024, 512
    x = np.linspace(0, 1, W)[None, :]
    y = np.linspace(0, 1, H, endpoint=False)[:, None]
    planks = 6
    col = np.zeros((H, W, 3))
    for p in range(planks):
        y0, y1 = p / planks, (p + 1) / planks
        m = (y >= y0) & (y < y1)
        tone = hexc("#7a5230") * (0.75 + 0.4 * rng.random())
        grain = 0.5 + 0.5 * np.sin((x * 38 + 0.6 * np.sin(x * 9 + p * 2.1) + 0.04 * np.sin(y * 9 + p)) * np.pi * 2)
        noise = fbm(512, 300 + p, 3, 8)
        noise = np.kron(noise, np.ones((1, 2)))[:H, :W]
        shade = lerp(hexc("#3c2716")[None, None, :], hexc("#b48a55")[None, None, :], norm(grain * 0.5 + noise * 0.5))
        mb = np.broadcast_to(m, (H, W))
        col[mb] = (tone[None, :] * (0.55 + 0.7 * shade[mb]))
        # bords
        ed = ((y - y0 < 0.006) | (y1 - y < 0.006)) & mb
        col[ed] = col[ed] * 0.35
    # clous
    for p in range(planks):
        for fx in (0.06, 0.94):
            cx, cy = int(fx * W), int(((p + 0.5) / planks) * H)
            col[cy - 4 : cy + 4, cx - 4 : cx + 4] = hexc("#232323")
    save("wood.png", np.clip(col, 0, 1))


def make_metal():
    n = 512
    a = fbm(n, 401, 5, 8)
    streak = fbm(n, 409, 3, 32)
    streak = np.kron(streak[::8, :], np.ones((8, 1)))[:n, :]
    col = lerp(hexc("#1b2026")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#6a7785")[None, None, :].repeat(n, 0).repeat(n, 1), norm(a * 0.5 + streak * 0.5)[..., None])
    # rayures claires
    for _ in range(120):
        x0, y0 = rng.integers(0, n, 2)
        ln = rng.integers(10, 90)
        ang = rng.random() * 0.7 + 0.2
        for t in range(ln):
            xx = int(x0 + np.cos(ang) * t) % n
            yy = int(y0 + np.sin(ang) * t) % n
            col[yy, xx] = np.clip(col[yy, xx] + 0.25, 0, 1)
    rust = np.clip((fbm(n, 419, 4, 6) - 0.58) * 6, 0, 1)[..., None]
    col = col * (1 - rust * 0.8) + hexc("#8a4a24") * rust * 0.8
    save("metal.png", np.clip(col, 0, 1))


def make_camo(name, palette):
    n = 512
    a = fbm(n, 501, 4, 5)
    b = fbm(n, 509, 4, 7)
    c = fbm(n, 517, 4, 9)
    img = np.zeros((n, n, 3))
    img[:] = hexc(palette[0])
    img[a > 0.52] = hexc(palette[1])
    img[b > 0.56] = hexc(palette[2])
    img[(c > 0.58) & (a < 0.45)] = hexc(palette[3])
    weave = (np.sin(np.arange(n)[None, :] * 1.5) * 0.5 + 0.5) * 0.08 + 0.96
    img *= weave[..., None]
    save(name, np.clip(img, 0, 1))


def make_water():
    n = 512
    # hauteur d'eau -> normale (tuilable)
    x = np.linspace(0, 2 * np.pi, n, endpoint=False)
    X, Y = np.meshgrid(x, x)
    h = np.zeros((n, n))
    r = np.random.default_rng(909)
    for k in range(1, 8):
        for _ in range(4):
            kx, ky = r.integers(-k, k + 1), r.integers(-k, k + 1)
            if kx == 0 and ky == 0:
                continue
            h += np.sin(kx * X + ky * Y + r.random() * 6.28) / (k**1.25) * (0.6 + 0.4 * r.random())
    h = norm(h)
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * 6.0
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * 6.0
    nx, ny, nz = -dx, -dy, np.ones_like(h)
    ln = np.sqrt(nx * nx + ny * ny + nz * nz)
    nrm = np.stack([nx / ln, ny / ln, nz / ln], -1) * 0.5 + 0.5
    save("water_normal.png", nrm)
    depth = norm(fbm(n, 911, 4, 4))
    col = lerp(hexc("#062c3a")[None, None, :].repeat(n, 0).repeat(n, 1), hexc("#1b7f8f")[None, None, :].repeat(n, 0).repeat(n, 1), depth[..., None])
    save("water.png", col)


def make_waterfall():
    W, H = 256, 512
    x = np.linspace(0, 1, W)[None, :]
    y = np.linspace(0, 1, H)[:, None]
    n = fbm(512, 1001, 4, 8)[:H, :W]
    n2 = fbm(512, 1009, 3, 32)[:H, :W]
    streaks = 0.5 + 0.5 * np.sin((x * 26 + n * 1.8) * np.pi * 2)
    val = np.clip(streaks * 0.55 + n2 * 0.65 - 0.1, 0, 1)
    col = lerp(hexc("#12455c")[None, None, :].repeat(H, 0).repeat(W, 1), hexc("#e8fbff")[None, None, :].repeat(H, 0).repeat(W, 1), val[..., None] ** 1.3)
    save("waterfall.png", col)


def make_particles():
    n = 128
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32)
    d = np.sqrt((xx - n / 2 + 0.5) ** 2 + (yy - n / 2 + 0.5) ** 2) / (n / 2)
    glow = np.clip(1 - d, 0, 1) ** 2.2
    rgba = np.zeros((n, n, 4))
    rgba[..., :3] = 1.0
    rgba[..., 3] = glow
    Image.fromarray((rgba * 255).astype(np.uint8), "RGBA").save(os.path.join(OUT, "glow.png"))
    # fumée douce
    noise = fbm(128, 1101, 4, 4)
    puff = np.clip(1 - d * 1.15, 0, 1) ** 1.6 * (0.55 + 0.55 * noise)
    sm = np.zeros((n, n, 4))
    sm[..., :3] = 1.0
    sm[..., 3] = np.clip(puff * 1.5, 0, 1)
    Image.fromarray((sm * 255).astype(np.uint8), "RGBA").save(os.path.join(OUT, "smoke.png"))
    print("texture glow/smoke")


def make_sign(name, text, color="#ffffff", glow="#00ffd5"):
    W, H = 256, 256
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    from PIL import ImageFont

    try:
        f = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 190)
    except Exception:
        f = ImageFont.load_default()
    d.rounded_rectangle((18, 18, W - 18, H - 18), 34, fill=(8, 20, 24, 235), outline=(255, 255, 255, 255), width=8)
    bb = d.textbbox((0, 0), text, font=f)
    d.text(((W - (bb[2] - bb[0])) / 2 - bb[0], (H - (bb[3] - bb[1])) / 2 - bb[1]), text, font=f, fill=color)
    img.save(os.path.join(OUT, name))
    print("texture", name)


if __name__ == "__main__":
    make_sky()
    make_ground()
    make_rock()
    make_stone()
    make_bark()
    make_wood()
    make_metal()
    make_camo("camo_blue.png", ["#16324f", "#24507a", "#0f2238", "#3f6f96"])
    make_camo("camo_enemy.png", ["#4a4a2a", "#6b6a3a", "#2f331e", "#8a7a4a"])
    make_camo("camo_hero.png", ["#1c3d5c", "#2a5c86", "#132a42", "#4a7da8"])
    make_water()
    make_waterfall()
    make_particles()
    for letter, col in (("M", "#ffe36e"), ("S", "#ff7a59"), ("L", "#6ef2ff"), ("R", "#b6ff6e")):
        make_sign(f"sign_{letter}.png", letter, col)
