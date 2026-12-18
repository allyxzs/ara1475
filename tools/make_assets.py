#!/usr/bin/env python3
"""Generate logo.svg, print.png and demo.gif (PIL only, offline, deterministic)."""
import math
import os
import random
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#fcd34d"
ACCENT2 = "#f59e0b"


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def star_ball(d, cx, cy, r_max, t=0.0, seed=1475, n=1400, exponent=1.7):
    rng = random.Random(seed)
    for rr, alpha in [(r_max, 26), (r_max * 0.7, 34), (r_max * 0.42, 44)]:
        d.ellipse([cx - rr, cy - rr, cx + rr, cy + rr], fill=hx(ACCENT2) + (alpha,))
    for _ in range(n):
        r = r_max * (rng.random() ** exponent)
        a = rng.random() * 2 * math.pi + t * (1.2 - r / r_max)
        x, y = cx + r * math.cos(a), cy + r * math.sin(a) * 0.96
        s = rng.random()
        rad = 2.6 if s > 0.97 else 1.8 if s > 0.85 else 1.1
        col = (255, 255, 255, 240) if s > 0.9 else (253, 230, 138, 230) if s > 0.55 \
            else hx(ACCENT) + (170,)
        d.ellipse([x - rad, y - rad, x + rad, y + rad], fill=col)
    # dashed half-light ring
    for i in range(48):
        a0 = i * 2 * math.pi / 48
        if i % 2 == 0:
            x0 = cx + r_max * 0.55 * math.cos(a0)
            y0 = cy + r_max * 0.55 * math.sin(a0) * 0.96
            a1 = a0 + 2 * math.pi / 48
            x1 = cx + r_max * 0.55 * math.cos(a1)
            y1 = cy + r_max * 0.55 * math.sin(a1) * 0.96
            d.line([(x0, y0), (x1, y1)], fill=hx(ACCENT) + (110,), width=2)


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (10, 8, 3))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(10 + int(8 * y / H), 8 + int(6 * y / H), 3 + int(4 * y / H)))
    d.ellipse([820, -260, 1360, 280], fill=hx(ACCENT) + (42,))
    d.ellipse([-220, 460, 300, 980], fill=hx(ACCENT2) + (34,))
    # top pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 16), outline=hx(ACCENT) + (90,))
    d.text((72, 50), "ARA 1475 · Globular Cluster Explorer", font=font(25, True), fill=(254, 243, 199))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(69, 26, 3) if i == 0 else (253, 230, 138))
    # hero card with dense star ball
    d.rounded_rectangle([48, 130, 660, 700], 32, fill=(255, 255, 255, 14), outline=hx(ACCENT) + (80,), width=2)
    d.text((80, 156), "Omega Centauri · class VIII", font=font(28, True), fill=(255, 255, 255))
    star_ball(d, 354, 440, 215, t=t)
    d.text((80, 664), "15.8 kly · 4 million solar masses", font=font(21, True), fill=hx(ACCENT))
    # side stat cards
    cards = [("ESCAPE VELOCITY", "70.1 km/s"), ("MEAN DENSITY", "1,392 Msun/pc3"),
             ("LINEAR DIAMETER", "51.2 pc"), ("NEAREST · M4", "7.2 kly")]
    for i, (lab, val) in enumerate(cards):
        y = 130 + i * 146
        d.rounded_rectangle([700, y, 1152, y + 128], 28, fill=(255, 255, 255, 16),
                            outline=(255, 255, 255, 45))
        d.text((732, y + 20), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((732, y + 54), val, font=font(40, True), fill=(255, 255, 255))
    return img


def logo_svg():
    rng = random.Random(1475)
    parts = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240" role="img" '
             'aria-label="ARA 1475 logo">',
             '<rect width="240" height="240" rx="52" fill="#0a0803"/>',
             '<circle cx="120" cy="120" r="96" fill="#f59e0b" opacity="0.14"/>',
             '<circle cx="120" cy="120" r="58" fill="#fcd34d" opacity="0.16"/>']
    for _ in range(260):
        r = 96 * (rng.random() ** 1.7)
        a = rng.random() * 2 * math.pi
        x, y = 120 + r * math.cos(a), 120 + r * math.sin(a) * 0.96
        s = rng.random()
        rad = 2.4 if s > 0.95 else 1.6 if s > 0.8 else 1.0
        col = "#ffffff" if s > 0.9 else "#fde68a" if s > 0.55 else "#fcd34d"
        parts.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{rad}" fill="{col}"/>')
    parts.append('<circle cx="120" cy="120" r="53" fill="none" stroke="#fcd34d" '
                 'stroke-width="2" stroke-dasharray="4 7" opacity="0.55"/></svg>')
    return "\n".join(parts) + "\n"


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    with open(os.path.join(ROOT, "assets", "logo.svg"), "w") as f:
        f.write(logo_svg())
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
