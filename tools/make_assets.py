#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real dark UI: blue #4da3ff accent, guide-by-problem hero
(three problem cards on the left, numbered steps on the right).
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = (77, 163, 255)      # #4da3ff
ACCENT2 = (43, 125, 224)     # #2b7de0


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    p = "/usr/share/fonts/truetype/dejavu/" + name
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 16, 31))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(4 + int(8 * y / H), 16 + int(20 * y / H), 31 + int(34 * y / H)))
    d.ellipse([760, -240, 1320, 300], fill=ACCENT + (52,))
    d.ellipse([-220, 460, 360, 940], fill=ACCENT2 + (42,))
    # top bar
    d.rounded_rectangle([48, 36, 520, 92], 28, fill=(255, 255, 255, 16), outline=ACCENT + (110,))
    d.text((72, 50), "ARA 1091 · Sanitation Guide", font=font(25, True), fill=(234, 244, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=ACCENT if i == 0 else (255, 255, 255, 18))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(3, 24, 46) if i == 0 else (207, 230, 255))
    d.text((52, 116), "Guide by problem", font=font(32, True), fill=(234, 244, 255))
    # hero panel
    d.rounded_rectangle([48, 172, 1152, 700], 32, fill=(255, 255, 255, 13), outline=ACCENT + (90,), width=2)
    active = int(t * 3) % 3
    problems = [("WATER", "no water / low pressure"),
                ("SEWAGE", "overflow / backflow"),
                ("DRAINAGE", "flooded street / grate")]
    for i, (lab, desc) in enumerate(problems):
        y = 204 + i * 132
        on = i == active
        d.rounded_rectangle([80, y, 430, y + 112], 22,
                            fill=ACCENT + (58,) if on else (255, 255, 255, 12),
                            outline=ACCENT + (255,) if on else ACCENT + (80,), width=3 if on else 2)
        d.ellipse([104, y + 26, 130, y + 52], fill=ACCENT)
        d.text((146, y + 20), lab, font=font(27, True), fill=(255, 255, 255))
        d.text((106, y + 66), desc, font=font(19), fill=(169, 200, 232))
    # numbered steps for the active problem
    steps = [
        ["Check meter + neighbor tap", "Store safe drinking water", "Boil if cloudy / odd smell", "Note the protocol number"],
        ["Avoid contact, wash well", "Keep children and pets away", "Never open manholes", "Note the protocol number"],
        ["Clear grate surface safely", "Move belongings up high", "Never walk in floodwater", "Note the protocol number"],
    ][active]
    d.text((478, 196), "First steps", font=font(25, True), fill=(234, 244, 255))
    for i, s in enumerate(steps):
        y = 240 + i * 84
        d.rounded_rectangle([478, y, 1120, y + 68], 16, fill=(255, 255, 255, 14))
        d.ellipse([496, y + 15, 534, y + 53], fill=ACCENT)
        d.text((508, y + 23), str(i + 1), font=font(22, True), fill=(3, 24, 46))
        d.text((556, y + 21), s, font=font(23), fill=(234, 244, 255))
    # when-to-call callout
    d.rounded_rectangle([478, 584, 1120, 672], 18, fill=(245, 158, 11, 34), outline=(245, 158, 11, 220), width=2)
    d.text((502, 600), "When to call the utility / authority", font=font(22, True), fill=(251, 191, 36))
    d.text((502, 634), "call now · protocol number · deadline", font=font(20), fill=(254, 243, 199))
    # animated wave along the bottom of the hero
    pts = [(80 + i * 4, 668 + 10 * math.sin(i / 6 + t * 6.28)) for i in range(88)]
    d.line(pts, fill=ACCENT + (200,), width=5)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.1).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 12) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=220, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
