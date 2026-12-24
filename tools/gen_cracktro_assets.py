#!/usr/bin/env python3
"""Génère les textures de la cracktro : balle vectorielle (ball.png) et logo « CORE » texturé (logo_core.png)."""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
TEX = ROOT / "assets" / "textures"
FONT_BOLD = "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf"
FONT_OBLIQUE = "/usr/share/fonts/TTF/DejaVuSans-BoldOblique.ttf"


def make_ball():
    n = 64
    img = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    px = img.load()
    # lumière venue du haut-gauche
    lx, ly, lz = -0.45, -0.55, 0.70
    ll = math.sqrt(lx * lx + ly * ly + lz * lz)
    lx, ly, lz = lx / ll, ly / ll, lz / ll
    for y in range(n):
        for x in range(n):
            u = (x + 0.5) / n * 2 - 1
            v = (y + 0.5) / n * 2 - 1
            r2 = u * u + v * v
            if r2 > 1.0:
                continue
            r = math.sqrt(r2)
            z = math.sqrt(1.0 - r2)
            diff = max(0.0, u * lx + v * ly + z * lz)
            # reflet spéculaire (Blinn-Phong simplifié)
            hx, hy, hz = lx, ly, lz + 1.0
            hl = math.sqrt(hx * hx + hy * hy + hz * hz)
            spec = max(0.0, (u * hx + v * hy + z * hz) / hl) ** 28
            rim = max(0.0, 1.0 - z) ** 2.2 * 0.35
            shade = 0.22 + 0.70 * diff + 0.95 * spec + rim
            c = int(max(0, min(255, 255 * shade)))
            a = int(max(0.0, min(1.0, (1.0 - r) * n * 0.5)) * 255)
            px[x, y] = (c, c, c, a)
    # petit halo extérieur
    glow = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    gd.ellipse((4, 4, n - 5, n - 5), outline=(255, 255, 255, 70), width=2)
    glow = glow.filter(ImageFilter.GaussianBlur(2.0))
    out = Image.alpha_composite(glow, img)
    out.save(TEX / "ball.png")
    print("texture ball.png", out.size)


def make_core_logo():
    W, H = 560, 210
    # ---- texture du visage des lettres : cuivre/or + lignes de balayage + reflet diagonal
    face = Image.new("RGB", (W, H), (0, 0, 0))
    fp = face.load()
    for y in range(H):
        t = y / (H - 1)
        # dégradé cuivre -> or clair -> orange brûlé
        if t < 0.45:
            k = t / 0.45
            c = (int(255 * (0.80 + 0.20 * k)), int(150 * (0.80 + 0.55 * k)), int(40 * (0.8 + 1.6 * k)))
        else:
            k = (t - 0.45) / 0.55
            c = (int(255 * (1.0 - 0.20 * k)), int(232 - 95 * k), int(104 - 60 * k))
        for x in range(W):
            stripe = 0.88 + 0.12 * math.sin((y + x * 0.18) * 0.62)
            # bande de reflet diagonale
            d = abs((x + y * 1.5) - W * 0.62 - 40)
            shine = max(0.0, 1.0 - d / 46.0) ** 2
            # fines rayures horizontales (texture « métal brossé »)
            brush = 0.94 + 0.06 * math.sin(y * 2.4 + math.sin(x * 0.05) * 2.0)
            v = stripe * brush
            r = min(255, int(c[0] * v + 110 * shine))
            g = min(255, int(c[1] * v + 100 * shine))
            b = min(255, int(c[2] * v + 90 * shine))
            fp[x, y] = (r, g, b)

    # ---- masque des lettres « CORE » (oblique, grasse)
    font = ImageFont.truetype(FONT_OBLIQUE, 172)
    txt = "CORE"
    mask = Image.new("L", (W, H), 0)
    md = ImageDraw.Draw(mask)
    bb = md.textbbox((0, 0), txt, font=font)
    tw, th = bb[2] - bb[0], bb[3] - bb[1]
    tx = (W - tw) // 2 - bb[0] - 6
    ty = (H - th) // 2 - bb[1] - 2
    md.text((tx, ty), txt, font=font, fill=255)

    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    # halo extérieur orange
    halo = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    hd = ImageDraw.Draw(halo)
    hd.text((tx, ty), txt, font=font, fill=(255, 110, 30, 190))
    halo = halo.filter(ImageFilter.GaussianBlur(9))
    out = Image.alpha_composite(out, halo)
    # extrusion 3D (dérive vers le bas-droite)
    ext = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    ed = ImageDraw.Draw(ext)
    for k in range(9, 0, -1):
        col = (int(70 - k * 2), int(24 + k), int(40 + k * 2), 255)
        ed.text((tx + k * 1.2, ty + k * 1.5), txt, font=font, fill=col)
    out = Image.alpha_composite(out, ext)
    # contour sombre
    outline = mask.filter(ImageFilter.MaxFilter(7))
    dark = Image.new("RGBA", (W, H), (24, 8, 28, 255))
    out.paste(dark, (0, 0), outline)
    # face texturée
    out.paste(face.convert("RGBA"), (0, 0), mask)
    # liseré clair en haut des lettres (biseau)
    inner = mask.filter(ImageFilter.MinFilter(3))
    top_edge = Image.new("L", (W, H), 0)
    tp = top_edge.load()
    mp = inner.load()
    for y in range(1, H):
        for x in range(W):
            if mp[x, y] == 0 and mp[x, y - 1] > 0:
                tp[x, y] = 255
    out.paste((255, 250, 220, 235), (0, 0), top_edge)
    out.save(TEX / "logo_core.png")
    print("texture logo_core.png", out.size)


if __name__ == "__main__":
    TEX.mkdir(parents=True, exist_ok=True)
    make_ball()
    make_core_logo()
