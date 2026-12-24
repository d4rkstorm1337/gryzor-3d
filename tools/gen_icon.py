#!/usr/bin/env python3
"""Génère l'icône 512x512 du jeu (assets/icon.png) : coucher de soleil jungle + logo GRYZOR 3D."""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "icon.png"
FONT_BOLD = "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf"
S = 512


def lerp(a, b, k):
    return tuple(int(a[i] + (b[i] - a[i]) * k) for i in range(3))


def draw_text_gradient(img, xy, text, font, top_col, bot_col):
    """Texte rempli d'un dégradé vertical (top_col -> bot_col), avec contour sombre."""
    d = ImageDraw.Draw(img, "RGBA")
    bb = d.textbbox((0, 0), text, font=font)
    w, h = bb[2] - bb[0], bb[3] - bb[1]
    layer = Image.new("L", (S, S), 0)
    ImageDraw.Draw(layer).text(xy, text, font=font, fill=255)
    # contour
    outline = Image.new("L", (S, S), 0)
    od = ImageDraw.Draw(outline)
    for dx in range(-4, 5):
        for dy in range(-4, 5):
            if dx * dx + dy * dy <= 18:
                od.text((xy[0] + dx, xy[1] + dy), text, font=font, fill=255)
    img.paste((58, 18, 8), (0, 0), outline)
    # remplissage dégradé
    fill = Image.new("RGB", (S, S), top_col)
    fp = fill.load()
    for y in range(S):
        k = max(0.0, min(1.0, (y - (xy[1] + bb[1])) / max(1, h)))
        c = lerp(top_col, bot_col, k)
        for x in range(w + 20):
            if 0 <= x < S:
                fp[x, y] = c
    img.paste(fill, (0, 0), layer)


def main():
    img = Image.new("RGB", (S, S), (10, 28, 60))
    px = img.load()
    stops = [
        (0.00, (10, 30, 62)),
        (0.30, (28, 78, 118)),
        (0.52, (70, 140, 160)),
        (0.66, (255, 190, 120)),
        (0.78, (255, 130, 70)),
        (0.90, (70, 32, 42)),
        (1.00, (16, 14, 24)),
    ]
    for y in range(S):
        t = y / (S - 1)
        col = (16, 14, 24)
        for (t0, c0), (t1, c1) in zip(stops[:-1], stops[1:]):
            if t0 <= t <= t1:
                k = (t - t0) / (t1 - t0)
                k = k * k * (3 - 2 * k)
                col = lerp(c0, c1, k)
                break
        for x in range(S):
            px[x, y] = col

    # halo solaire (additif)
    sun = Image.new("RGB", (S, S), (0, 0, 0))
    sd = ImageDraw.Draw(sun)
    cx, cy = 350, 318
    for r, c in ((160, (60, 34, 10)), (100, (150, 95, 40)), (56, (255, 230, 180))):
        sd.ellipse((cx - r, cy - r, cx + r, cy + r), fill=c)
    sun = sun.filter(ImageFilter.GaussianBlur(20))
    base = img.load()
    sp = sun.load()
    for y in range(S):
        for x in range(S):
            b = base[x, y]
            s = sp[x, y]
            base[x, y] = (min(255, b[0] + s[0]), min(255, b[1] + s[1]), min(255, b[2] + s[2]))
    img = img.filter(ImageFilter.GaussianBlur(1.0))

    d = ImageDraw.Draw(img, "RGBA")

    # montagnes lointaines
    ridge = [(0, 420)]
    for x in range(0, S + 17, 16):
        h = 58 + 32 * math.sin(x * 0.022 + 1.0) + 16 * math.sin(x * 0.06 + 2.1)
        ridge.append((x, 372 - h))
    ridge += [(S, 430)]
    d.polygon(ridge, fill=(26, 64, 70, 255))

    # colline de jungle
    hill = [(0, 470)]
    for x in range(0, S + 17, 16):
        h = 24 + 11 * math.sin(x * 0.035 + 2.2) + 5 * math.sin(x * 0.11)
        hill.append((x, 452 - h))
    hill += [(S, 480)]
    d.polygon(hill, fill=(11, 32, 23, 255))

    # palmiers silhouettes
    def palm(x0, y0, h, lean=0.0):
        pts = []
        for i in range(13):
            t = i / 12
            pts.append((x0 + lean * 34 * t * t, y0 - h * t))
        for i in range(len(pts) - 1):
            w = max(2, int(7 - i * 0.45))
            d.line([pts[i], pts[i + 1]], fill=(7, 17, 13, 255), width=w)
        tx, ty = pts[-1]
        for k in range(9):
            a = -math.pi * 0.96 + k * (math.pi * 0.92 / 8)
            L = 44 + 8 * math.sin(k * 1.7)
            ex, ey = tx + math.cos(a) * L, ty + math.sin(a) * L * 0.55 + 20
            mx, my = tx + math.cos(a) * L * 0.5, ty + math.sin(a) * L * 0.5 - 12
            d.line([(tx, ty), (mx, my), (ex, ey)], fill=(7, 20, 15, 255), width=7)
            for j in range(1, 7):
                t = j / 6
                bx = (1 - t) ** 2 * tx + 2 * (1 - t) * t * mx + t * t * ex
                by = (1 - t) ** 2 * ty + 2 * (1 - t) * t * my + t * t * ey
                for sgn in (-1, 1):
                    d.line([(bx, by), (bx + math.cos(a + sgn) * 13, by + 9 + sgn * 2)], fill=(9, 26, 17, 255), width=3)

    palm(50, 452, 152, 0.5)
    palm(470, 456, 136, -0.4)
    palm(108, 452, 88, 0.3)

    # bandeau rouge (clin d'œil au bandana)
    d.rectangle((0, 44, S, 68), fill=(179, 38, 30, 238))
    d.rectangle((0, 68, S, 74), fill=(92, 16, 12, 255))
    d.polygon([(S - 80, 44), (S, 44), (S - 30, 74), (S - 56, 74)], fill=(122, 22, 16, 255))
    d.polygon([(80, 44), (0, 44), (30, 74), (56, 74)], fill=(122, 22, 16, 255))

    # logo GRYZOR (dégradé or -> orange)
    txt = "GRYZOR"
    size = 112
    font_big = ImageFont.truetype(FONT_BOLD, size)
    bb = d.textbbox((0, 0), txt, font=font_big)
    tw = bb[2] - bb[0]
    if tw > 446:
        size = int(size * 446 / tw)
        font_big = ImageFont.truetype(FONT_BOLD, size)
        bb = d.textbbox((0, 0), txt, font=font_big)
        tw = bb[2] - bb[0]
    th = bb[3] - bb[1]
    tx, ty = (S - tw) // 2 - bb[0], 178 - th // 2 - bb[1]
    # ombre portée
    shade = Image.new("L", (S, S), 0)
    ImageDraw.Draw(shade).text((tx + 6, ty + 7), txt, font=font_big, fill=150)
    img.paste((40, 12, 6), (0, 0), shade)
    draw_text_gradient(img, (tx, ty), txt, font_big, (255, 240, 175), (255, 150, 40))

    # sous-titres
    d = ImageDraw.Draw(img, "RGBA")
    font_mid = ImageFont.truetype(FONT_BOLD, 40)
    sub = "3D · JUNGLE STRIKE"
    bb = d.textbbox((0, 0), sub, font=font_mid)
    sx, sy = (S - (bb[2] - bb[0])) // 2 - bb[0], 330
    d.text((sx + 3, sy + 4), sub, font=font_mid, fill=(0, 0, 0, 220))
    d.text((sx, sy), sub, font=font_mid, fill=(120, 235, 255, 255))

    font_small = ImageFont.truetype(FONT_BOLD, 20)
    small = "RUST · BEVY · VULKAN · SOLARI RT"
    bb = d.textbbox((0, 0), small, font=font_small)
    sx, sy = (S - (bb[2] - bb[0])) // 2 - bb[0], 398
    d.text((sx + 2, sy + 2), small, font=font_small, fill=(0, 0, 0, 220))
    d.text((sx, sy), small, font=font_small, fill=(255, 236, 190, 255))

    # cadre doré
    d.rectangle((0, 0, S - 1, S - 1), outline=(255, 200, 110, 255), width=8)
    d.rectangle((9, 9, S - 10, S - 10), outline=(60, 30, 10, 255), width=2)

    img.save(OUT)
    print("icône :", OUT, img.size)


if __name__ == "__main__":
    main()
