"""Draws the Mirage app icon: a sunset over a horizon with a shimmering reflection,
on a glassy rounded tile. Outputs a 1024px PNG plus a multi-size .ico."""
import math
import sys

import cairocffi as cairo
from PIL import Image

OUT = sys.argv[1]
S = 1024


def squircle(ctx, x, y, w, h, n=5.0, steps=400):
    """Superellipse |x|^n + |y|^n = 1 (Apple-like continuous corners)."""
    cx, cy, a, b = x + w / 2, y + h / 2, w / 2, h / 2
    for i in range(steps + 1):
        t = 2 * math.pi * i / steps
        c, s = math.cos(t), math.sin(t)
        px = cx + a * math.copysign(abs(c) ** (2 / n), c)
        py = cy + b * math.copysign(abs(s) ** (2 / n), s)
        if i == 0:
            ctx.move_to(px, py)
        else:
            ctx.line_to(px, py)
    ctx.close_path()


surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, S, S)
ctx = cairo.Context(surf)

M = 100  # macOS-style margin
T0, T1 = M, S - M
W = T1 - T0
HORIZON = T0 + W * 0.60

# Drop shadow under the tile.
for i in range(24, 0, -1):
    ctx.save()
    squircle(ctx, T0 - i * 0.4, T0 + 14 + i * 0.6, W + i * 0.8, W + i * 0.4)
    ctx.set_source_rgba(0, 0, 0, 0.012)
    ctx.fill()
    ctx.restore()

squircle(ctx, T0, T0, W, W)
ctx.save()
ctx.clip()

# Sky: deep indigo -> violet -> hot pink at the horizon.
sky = cairo.LinearGradient(0, T0, 0, HORIZON)
sky.add_color_stop_rgb(0.00, 0.08, 0.06, 0.25)
sky.add_color_stop_rgb(0.45, 0.30, 0.15, 0.62)
sky.add_color_stop_rgb(0.85, 0.85, 0.32, 0.62)
sky.add_color_stop_rgb(1.00, 1.00, 0.55, 0.55)
ctx.rectangle(T0, T0, W, HORIZON - T0)
ctx.set_source(sky)
ctx.fill()

# Stars.
import random
random.seed(7)
for _ in range(26):
    sx = T0 + random.random() * W
    sy = T0 + random.random() * (HORIZON - T0) * 0.55
    r = random.choice([2.2, 3.0, 3.8])
    ctx.arc(sx, sy, r, 0, 2 * math.pi)
    ctx.set_source_rgba(1, 1, 1, random.uniform(0.35, 0.85))
    ctx.fill()

# Ground / water: dark violet getting deeper toward the bottom.
ground = cairo.LinearGradient(0, HORIZON, 0, T1)
ground.add_color_stop_rgb(0.0, 0.30, 0.10, 0.42)
ground.add_color_stop_rgb(1.0, 0.07, 0.04, 0.18)
ctx.rectangle(T0, HORIZON, W, T1 - HORIZON)
ctx.set_source(ground)
ctx.fill()

# Sun glow.
cx, R = S / 2, W * 0.25
glow = cairo.RadialGradient(cx, HORIZON, R * 0.6, cx, HORIZON, R * 2.0)
glow.add_color_stop_rgba(0, 1.0, 0.65, 0.45, 0.55)
glow.add_color_stop_rgba(1, 1.0, 0.45, 0.55, 0.0)
ctx.rectangle(T0, T0, W, HORIZON - T0)
ctx.set_source(glow)
ctx.fill()


def sun_gradient(top, bottom):
    g = cairo.LinearGradient(0, top, 0, bottom)
    g.add_color_stop_rgb(0.0, 1.00, 0.93, 0.55)
    g.add_color_stop_rgb(0.55, 1.00, 0.62, 0.36)
    g.add_color_stop_rgb(1.0, 1.00, 0.35, 0.50)
    return g


# Sun: upper half with retro gaps that widen toward the horizon, drawn in its own
# layer so the gaps only cut the sun.
ctx.push_group()
ctx.arc(cx, HORIZON, R, math.pi, 2 * math.pi)
ctx.close_path()
ctx.set_source(sun_gradient(HORIZON - R, HORIZON))
ctx.fill()
gaps = [(0.30, 0.020), (0.48, 0.032), (0.64, 0.045), (0.79, 0.060), (0.92, 0.075)]
ctx.set_operator(cairo.OPERATOR_DEST_OUT)
for pos, h in gaps:
    y = HORIZON - R + R * pos
    ctx.rectangle(cx - R - 4, y, 2 * R + 8, R * h)
    ctx.set_source_rgba(0, 0, 0, 1)
    ctx.fill()
ctx.set_operator(cairo.OPERATOR_OVER)
ctx.pop_group_to_source()
ctx.paint()

# The mirage: a rippling reflection of the sun below the horizon.
bands = 9
for i in range(bands):
    t = i / bands
    y = HORIZON + 10 + i * (R * 0.11)
    half = R * (0.95 - t * 0.55) * (1 + 0.06 * math.sin(i * 1.7))
    shift = 10 * math.sin(i * 1.3)
    h = R * 0.055 * (1 - t * 0.4)
    ctx.save()
    ctx.translate(cx + shift, y + h / 2)
    ctx.scale(1, 1)
    r = h / 2
    ctx.move_to(-half + r, -r)
    ctx.line_to(half - r, -r)
    ctx.arc(half - r, 0, r, -math.pi / 2, math.pi / 2)
    ctx.line_to(-half + r, r)
    ctx.arc(-half + r, 0, r, math.pi / 2, 3 * math.pi / 2)
    ctx.close_path()
    g = cairo.LinearGradient(-half, 0, half, 0)
    a = 0.85 * (1 - t) ** 1.3
    g.add_color_stop_rgba(0.0, 1.0, 0.45, 0.55, 0)
    g.add_color_stop_rgba(0.5, 1.0, 0.75, 0.50, a)
    g.add_color_stop_rgba(1.0, 1.0, 0.45, 0.55, 0)
    ctx.set_source(g)
    ctx.fill()
    ctx.restore()

# Horizon line glow.
hl = cairo.LinearGradient(T0, 0, T1, 0)
hl.add_color_stop_rgba(0.0, 1, 0.8, 0.9, 0.0)
hl.add_color_stop_rgba(0.5, 1, 0.85, 0.8, 0.9)
hl.add_color_stop_rgba(1.0, 1, 0.8, 0.9, 0.0)
ctx.rectangle(T0, HORIZON - 2, W, 4)
ctx.set_source(hl)
ctx.fill()

# Glass sheen across the top.
sheen = cairo.LinearGradient(0, T0, 0, T0 + W * 0.5)
sheen.add_color_stop_rgba(0, 1, 1, 1, 0.22)
sheen.add_color_stop_rgba(1, 1, 1, 1, 0.0)
ctx.rectangle(T0, T0, W, W * 0.5)
ctx.set_source(sheen)
ctx.fill()

ctx.restore()

# Hairline rim.
squircle(ctx, T0 + 1.5, T0 + 1.5, W - 3, W - 3)
ctx.set_line_width(3)
ctx.set_source_rgba(1, 1, 1, 0.18)
ctx.stroke()

surf.write_to_png(OUT + ".png")

img = Image.open(OUT + ".png").convert("RGBA")
sizes = [(16, 16), (20, 20), (24, 24), (32, 32), (40, 40), (48, 48), (64, 64), (128, 128), (256, 256)]
img.save(OUT + ".ico", sizes=sizes)
img.resize((256, 256), Image.LANCZOS).save(OUT + "-256.png")
print("ok")
