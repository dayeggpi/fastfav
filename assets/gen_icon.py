"""Generates assets/icon.ico: a star with an upward arrow.
Run once (or whenever the icon design changes): python assets/gen_icon.py
"""
import math
from PIL import Image, ImageDraw

SIZE = 256
CX, CY = SIZE / 2, SIZE / 2

STAR_FILL = (255, 179, 0, 255)     # amber
STAR_OUTLINE = (120, 74, 0, 255)   # dark amber outline for contrast
ARROW_FILL = (255, 255, 255, 255)  # white


def star_points(cx, cy, outer_r, inner_r, n=5, rotation=-90):
    pts = []
    for i in range(n * 2):
        r = outer_r if i % 2 == 0 else inner_r
        angle = math.radians(rotation + i * (360 / (n * 2)))
        pts.append((cx + r * math.cos(angle), cy + r * math.sin(angle)))
    return pts


def arrow_points(cx, cy, w, h, shaft_w, shaft_h):
    # upward arrow: triangle head + rectangle shaft, drawn as one polygon
    half_w = w / 2
    half_shaft = shaft_w / 2
    top = cy - h / 2
    head_base = top + h - shaft_h - (h - shaft_h)  # base of triangle head
    head_base = top + (h - shaft_h)
    bottom = cy + h / 2
    return [
        (cx, top),                          # tip
        (cx + half_w, head_base),           # right wing
        (cx + half_shaft, head_base),       # right shaft top
        (cx + half_shaft, bottom),          # right shaft bottom
        (cx - half_shaft, bottom),          # left shaft bottom
        (cx - half_shaft, head_base),       # left shaft top
        (cx - half_w, head_base),           # left wing
    ]


img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
draw = ImageDraw.Draw(img)

pts = star_points(CX, CY, outer_r=118, inner_r=46)
draw.polygon(pts, fill=STAR_FILL, outline=STAR_OUTLINE, width=8)

apts = arrow_points(CX, CY + 6, w=76, h=104, shaft_w=30, shaft_h=64)
draw.polygon(apts, fill=ARROW_FILL)

sizes = [256, 128, 64, 48, 40, 32, 24, 20, 16]
img.save("assets/icon.ico", sizes=[(s, s) for s in sizes])
img.resize((256, 256), Image.LANCZOS).save("assets/icon_preview.png")
print("wrote assets/icon.ico")
