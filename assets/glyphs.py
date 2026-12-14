"""Mirage icon library: original glyph masks (white on transparent, 256 px) plus the
tile shape mask. The app colours and composes them at runtime.

Usage: python3 glyphs.py OUT_DIR
"""
import math
import os
import sys

import cairocffi as cairo

OUT = sys.argv[1]
S = 256
os.makedirs(OUT, exist_ok=True)

GLYPHS = {}


def glyph(name):
    def deco(fn):
        GLYPHS[name] = fn
        return fn
    return deco


def rrect(c, x, y, w, h, r):
    r = min(r, w / 2, h / 2)
    c.new_sub_path()
    c.arc(x + w - r, y + r, r, -math.pi / 2, 0)
    c.arc(x + w - r, y + h - r, r, 0, math.pi / 2)
    c.arc(x + r, y + h - r, r, math.pi / 2, math.pi)
    c.arc(x + r, y + r, r, math.pi, 3 * math.pi / 2)
    c.close_path()


def cut(c):
    """Subsequent fills erase instead of paint."""
    c.set_operator(cairo.OPERATOR_CLEAR)


def paint(c):
    c.set_operator(cairo.OPERATOR_OVER)
    c.set_source_rgba(1, 1, 1, 1)


def stroke(c, w=7):
    c.set_line_width(w)
    c.set_line_cap(cairo.LINE_CAP_ROUND)
    c.set_line_join(cairo.LINE_JOIN_ROUND)
    c.stroke()


# All glyphs draw in a 100x100 box.

@glyph("folder")
def _(c):
    rrect(c, 10, 22, 36, 20, 6); c.fill()
    rrect(c, 10, 30, 80, 52, 8); c.fill()
    cut(c); rrect(c, 10, 36, 80, 3, 1); c.fill(); paint(c)


@glyph("globe")
def _(c):
    c.arc(50, 50, 38, 0, 2 * math.pi); c.set_line_width(7); c.stroke()
    c.save(); c.translate(50, 50); c.scale(0.42, 1); c.arc(0, 0, 38, 0, 2 * math.pi); c.restore(); stroke(c, 6)
    c.move_to(12, 50); c.line_to(88, 50); stroke(c, 6)
    c.move_to(18, 31); c.line_to(82, 31); stroke(c, 5)
    c.move_to(18, 69); c.line_to(82, 69); stroke(c, 5)


@glyph("chat")
def _(c):
    rrect(c, 10, 16, 80, 56, 22); c.fill()
    c.move_to(26, 64); c.line_to(18, 88); c.line_to(46, 68); c.close_path(); c.fill()
    cut(c)
    for x in (32, 50, 68):
        c.arc(x, 44, 6, 0, 2 * math.pi); c.fill()
    paint(c)


@glyph("music")
def _(c):
    c.move_to(38, 72); c.line_to(38, 22); c.line_to(82, 12); c.line_to(82, 62); stroke(c, 8)
    c.move_to(38, 30); c.line_to(82, 20); stroke(c, 12)
    for x, y in ((28, 74), (72, 64)):
        c.save(); c.translate(x, y); c.scale(1.25, 1); c.arc(0, 0, 11, 0, 2 * math.pi); c.restore(); c.fill()


@glyph("gamepad")
def _(c):
    c.move_to(28, 26); c.line_to(72, 26)
    c.curve_to(92, 26, 98, 62, 92, 76); c.curve_to(87, 86, 76, 84, 70, 74)
    c.line_to(64, 64); c.line_to(36, 64); c.line_to(30, 74)
    c.curve_to(24, 84, 13, 86, 8, 76); c.curve_to(2, 62, 8, 26, 28, 26); c.close_path(); c.fill()
    cut(c)
    rrect(c, 22, 40, 18, 6, 2); c.fill(); rrect(c, 28, 34, 6, 18, 2); c.fill()
    c.arc(66, 38, 4.5, 0, 2 * math.pi); c.fill(); c.arc(75, 47, 4.5, 0, 2 * math.pi); c.fill()
    paint(c)


@glyph("terminal")
def _(c):
    rrect(c, 8, 16, 84, 68, 12); c.fill()
    cut(c)
    c.move_to(24, 36); c.line_to(40, 50); c.line_to(24, 64); stroke(c, 8)
    c.move_to(50, 66); c.line_to(74, 66); stroke(c, 8)
    paint(c)


@glyph("code")
def _(c):
    c.move_to(34, 26); c.line_to(12, 50); c.line_to(34, 74); stroke(c, 9)
    c.move_to(66, 26); c.line_to(88, 50); c.line_to(66, 74); stroke(c, 9)
    c.move_to(57, 20); c.line_to(43, 80); stroke(c, 8)


@glyph("gear")
def _(c):
    n = 8
    c.new_path()
    for i in range(n * 2):
        a = i * math.pi / n
        r = 42 if i % 2 == 0 else 33
        for da in (-0.16, 0.16):
            x = 50 + r * math.cos(a + da); y = 50 + r * math.sin(a + da)
            c.line_to(x, y)
    c.close_path(); c.fill()
    cut(c); c.arc(50, 50, 14, 0, 2 * math.pi); c.fill(); paint(c)


@glyph("calculator")
def _(c):
    rrect(c, 20, 8, 60, 84, 12); c.fill()
    cut(c)
    rrect(c, 29, 17, 42, 17, 4); c.fill()
    for row in range(3):
        for col in range(3):
            rrect(c, 29 + col * 15, 42 + row * 15, 11, 11, 3); c.fill()
    paint(c)


@glyph("mail")
def _(c):
    rrect(c, 8, 20, 84, 60, 10); c.fill()
    cut(c)
    c.move_to(14, 28); c.line_to(50, 54); c.line_to(86, 28); stroke(c, 7)
    paint(c)


@glyph("calendar")
def _(c):
    rrect(c, 12, 16, 76, 72, 12); c.fill()
    cut(c)
    c.rectangle(12, 36, 76, 4); c.fill()
    for row in range(3):
        for col in range(4):
            rrect(c, 22 + col * 15, 46 + row * 13, 9, 8, 2); c.fill()
    paint(c)
    rrect(c, 28, 8, 8, 16, 4); c.fill(); rrect(c, 64, 8, 8, 16, 4); c.fill()


@glyph("camera")
def _(c):
    rrect(c, 8, 28, 84, 56, 12); c.fill()
    rrect(c, 34, 18, 32, 16, 5); c.fill()
    cut(c); c.arc(50, 56, 19, 0, 2 * math.pi); c.fill(); paint(c)
    c.arc(50, 56, 11, 0, 2 * math.pi); c.fill()


@glyph("image")
def _(c):
    rrect(c, 8, 16, 84, 68, 12); c.fill()
    cut(c)
    c.move_to(14, 78); c.line_to(38, 48); c.line_to(56, 68); c.line_to(68, 56); c.line_to(86, 78); c.close_path(); c.fill()
    c.arc(68, 36, 8, 0, 2 * math.pi); c.fill()
    paint(c)


@glyph("play")
def _(c):
    c.arc(50, 50, 40, 0, 2 * math.pi); c.fill()
    cut(c); c.move_to(40, 32); c.line_to(68, 50); c.line_to(40, 68); c.close_path(); c.fill(); paint(c)


@glyph("document")
def _(c):
    c.move_to(20, 10); c.line_to(60, 10); c.line_to(80, 30); c.line_to(80, 90); c.line_to(20, 90); c.close_path(); c.fill()
    cut(c)
    c.move_to(58, 10); c.line_to(58, 32); c.line_to(80, 32); stroke(c, 5)
    for y in (50, 62, 74):
        c.move_to(32, y); c.line_to(68, y); stroke(c, 6)
    paint(c)


@glyph("spreadsheet")
def _(c):
    rrect(c, 12, 14, 76, 72, 10); c.fill()
    cut(c)
    for y in (34, 51, 68):
        c.rectangle(12, y, 76, 4); c.fill()
    c.rectangle(38, 14, 4, 72); c.fill()
    paint(c)


@glyph("presentation")
def _(c):
    rrect(c, 8, 14, 84, 54, 8); c.fill()
    c.move_to(50, 68); c.line_to(50, 84); stroke(c, 7)
    c.move_to(34, 90); c.line_to(50, 80); c.line_to(66, 90); stroke(c, 7)
    cut(c)
    c.move_to(24, 54); c.line_to(40, 40); c.line_to(52, 48); c.line_to(74, 28); stroke(c, 6)
    paint(c)


@glyph("bag")
def _(c):
    c.move_to(36, 34); c.curve_to(36, 12, 64, 12, 64, 34); stroke(c, 7)
    c.move_to(16, 30); c.line_to(84, 30); c.line_to(80, 88); c.line_to(20, 88); c.close_path(); c.fill()


@glyph("download")
def _(c):
    c.move_to(50, 12); c.line_to(50, 60); stroke(c, 9)
    c.move_to(30, 42); c.line_to(50, 62); c.line_to(70, 42); stroke(c, 9)
    c.move_to(16, 66); c.line_to(16, 84); c.line_to(84, 84); c.line_to(84, 66); stroke(c, 9)


@glyph("archive")
def _(c):
    rrect(c, 10, 16, 80, 20, 6); c.fill()
    rrect(c, 16, 40, 68, 46, 6); c.fill()
    cut(c); rrect(c, 40, 50, 20, 8, 4); c.fill(); paint(c)


@glyph("brush")
def _(c):
    c.save(); c.translate(50, 50); c.rotate(math.radians(40))
    rrect(c, -7, -46, 14, 52, 7); c.fill()
    c.move_to(-12, 10); c.line_to(12, 10); c.line_to(12, 22); c.curve_to(12, 40, 0, 46, -4, 48)
    c.curve_to(-2, 38, -12, 34, -12, 22); c.close_path(); c.fill()
    c.restore()


@glyph("sparkle")
def _(c):
    def star(cx, cy, r):
        c.move_to(cx, cy - r)
        c.curve_to(cx + r * 0.12, cy - r * 0.12, cx + r * 0.12, cy - r * 0.12, cx + r, cy)
        c.curve_to(cx + r * 0.12, cy + r * 0.12, cx + r * 0.12, cy + r * 0.12, cx, cy + r)
        c.curve_to(cx - r * 0.12, cy + r * 0.12, cx - r * 0.12, cy + r * 0.12, cx - r, cy)
        c.curve_to(cx - r * 0.12, cy - r * 0.12, cx - r * 0.12, cy - r * 0.12, cx, cy - r)
        c.close_path(); c.fill()
    star(44, 56, 36); star(78, 22, 14); star(80, 78, 9)


@glyph("cloud")
def _(c):
    c.arc(34, 58, 20, 0, 2 * math.pi); c.fill()
    c.arc(56, 46, 26, 0, 2 * math.pi); c.fill()
    c.arc(76, 62, 16, 0, 2 * math.pi); c.fill()
    rrect(c, 14, 58, 78, 20, 10); c.fill()


@glyph("shield")
def _(c):
    c.move_to(50, 8); c.line_to(86, 20); c.line_to(84, 52); c.curve_to(80, 74, 64, 86, 50, 92)
    c.curve_to(36, 86, 20, 74, 16, 52); c.line_to(14, 20); c.close_path(); c.fill()
    cut(c); c.move_to(34, 50); c.line_to(46, 62); c.line_to(68, 38); stroke(c, 8); paint(c)


@glyph("star")
def _(c):
    for i in range(10):
        a = -math.pi / 2 + i * math.pi / 5
        r = 44 if i % 2 == 0 else 19
        c.line_to(50 + r * math.cos(a), 54 + r * math.sin(a))
    c.close_path(); c.set_line_join(cairo.LINE_JOIN_ROUND); c.fill_preserve(); c.set_line_width(6); c.stroke()


@glyph("heart")
def _(c):
    c.move_to(50, 88)
    c.curve_to(14, 62, 6, 44, 10, 30); c.curve_to(15, 13, 40, 8, 50, 28)
    c.curve_to(60, 8, 85, 13, 90, 30); c.curve_to(94, 44, 86, 62, 50, 88); c.close_path(); c.fill()


@glyph("pencil")
def _(c):
    c.save(); c.translate(50, 50); c.rotate(math.radians(45))
    rrect(c, -11, -42, 22, 64, 5); c.fill()
    c.move_to(-11, 26); c.line_to(11, 26); c.line_to(0, 46); c.close_path(); c.fill()
    cut(c); c.rectangle(-12, -28, 24, 4); c.fill(); paint(c)
    c.restore()


@glyph("rocket")
def _(c):
    c.save(); c.translate(50, 50); c.rotate(math.radians(45))
    c.move_to(0, -44); c.curve_to(18, -28, 18, 8, 12, 22); c.line_to(-12, 22); c.curve_to(-18, 8, -18, -28, 0, -44); c.close_path(); c.fill()
    c.move_to(-12, 4); c.line_to(-26, 22); c.line_to(-12, 22); c.close_path(); c.fill()
    c.move_to(12, 4); c.line_to(26, 22); c.line_to(12, 22); c.close_path(); c.fill()
    c.move_to(-7, 28); c.line_to(7, 28); c.line_to(0, 44); c.close_path(); c.fill()
    cut(c); c.arc(0, -14, 7, 0, 2 * math.pi); c.fill(); paint(c)
    c.restore()


@glyph("mic")
def _(c):
    rrect(c, 36, 8, 28, 50, 14); c.fill()
    c.move_to(22, 44); c.curve_to(22, 76, 78, 76, 78, 44); stroke(c, 7)
    c.move_to(50, 72); c.line_to(50, 90); stroke(c, 7)
    c.move_to(36, 90); c.line_to(64, 90); stroke(c, 7)


@glyph("headphones")
def _(c):
    c.arc(50, 54, 34, math.pi, 2 * math.pi); stroke(c, 8)
    rrect(c, 12, 52, 20, 34, 8); c.fill(); rrect(c, 68, 52, 20, 34, 8); c.fill()


@glyph("monitor")
def _(c):
    rrect(c, 8, 14, 84, 56, 9); c.fill()
    cut(c); rrect(c, 15, 21, 70, 42, 4); c.fill(); paint(c)
    rrect(c, 42, 70, 16, 12, 2); c.fill(); rrect(c, 28, 82, 44, 7, 3); c.fill()


@glyph("video")
def _(c):
    rrect(c, 8, 26, 60, 48, 12); c.fill()
    c.move_to(70, 44); c.line_to(92, 30); c.line_to(92, 70); c.line_to(70, 56); c.close_path(); c.fill()


@glyph("book")
def _(c):
    c.move_to(50, 24); c.curve_to(36, 14, 20, 14, 8, 18); c.line_to(8, 82); c.curve_to(20, 78, 36, 78, 50, 88); c.close_path(); c.fill()
    c.move_to(50, 24); c.curve_to(64, 14, 80, 14, 92, 18); c.line_to(92, 82); c.curve_to(80, 78, 64, 78, 50, 88); c.close_path(); c.fill()
    cut(c); c.move_to(50, 26); c.line_to(50, 86); stroke(c, 4); paint(c)


@glyph("trophy")
def _(c):
    c.move_to(28, 12); c.line_to(72, 12); c.line_to(70, 44); c.curve_to(66, 60, 34, 60, 30, 44); c.close_path(); c.fill()
    c.move_to(28, 20); c.curve_to(10, 20, 10, 42, 30, 44); stroke(c, 6)
    c.move_to(72, 20); c.curve_to(90, 20, 90, 42, 70, 44); stroke(c, 6)
    rrect(c, 44, 56, 12, 18, 2); c.fill(); rrect(c, 28, 74, 44, 12, 4); c.fill()


@glyph("bolt")
def _(c):
    c.move_to(58, 6); c.line_to(18, 56); c.line_to(46, 56); c.line_to(40, 94); c.line_to(82, 40); c.line_to(54, 40); c.close_path()
    c.set_line_join(cairo.LINE_JOIN_ROUND); c.fill_preserve(); c.set_line_width(4); c.stroke()


@glyph("letter")
def _(c):
    """Placeholder: the app draws the app's first letter over this blank glyph."""
    pass


def render(name, fn):
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, S, S)
    c = cairo.Context(surf)
    c.set_source_rgba(1, 1, 1, 1)
    # 100-unit design box mapped to the middle 48% of the tile.
    box = S * 0.48
    c.translate((S - box) / 2, (S - box) / 2)
    c.scale(box / 100, box / 100)
    fn(c)
    surf.write_to_png(os.path.join(OUT, f"{name}.png"))


def squircle_mask():
    surf = cairo.ImageSurface(cairo.FORMAT_ARGB32, S, S)
    c = cairo.Context(surf)
    m = S * 0.06
    w = S - 2 * m
    n = 5.0
    for i in range(401):
        t = 2 * math.pi * i / 400
        co, si = math.cos(t), math.sin(t)
        x = S / 2 + w / 2 * math.copysign(abs(co) ** (2 / n), co)
        y = S / 2 + w / 2 * math.copysign(abs(si) ** (2 / n), si)
        c.line_to(x, y)
    c.close_path()
    c.set_source_rgba(1, 1, 1, 1)
    c.fill()
    surf.write_to_png(os.path.join(OUT, "_tile.png"))


for name, fn in GLYPHS.items():
    render(name, fn)
squircle_mask()
print(len(GLYPHS), "glyphs")
