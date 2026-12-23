"""Make fonts, and a page to look at them on, from the game's own letters.

    pip install fonttools shapely pillow
    python font.py

The strokes are in games/ship-in-a-bottle/src/frontend/letters.txt, and the
reasons for them are written beside them. Type Lojban in small letters and it
comes out in the script. Capitals are the same letters.
"""

import math
import os

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from PIL import Image, ImageDraw, ImageFont
from shapely.geometry import LineString, Polygon
from shapely.geometry.polygon import orient
from shapely.ops import unary_union

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "../../..")
SOURCE = os.path.join(ROOT, "games/ship-in-a-bottle/src/frontend/letters.txt")

# The same as in letters.rs.
WAVE, GAP, SPACE = 5.5, 5.0, 9.0
# Font units to a unit of the letters. The surface is a cap's height up.
UNIT = 35
TOP = 700

NAMES = {"'": "quotesingle"} | {
    d: n
    for d, n in zip(
        "0123456789",
        "zero one two three four five six seven eight nine".split(),
    )
}


def trace(path):
    """An SVG path as lines. The same commands as the game reads."""
    import re

    parts = re.findall(r"[A-Za-z]|-?\d*\.?\d+", path)
    out, at, handle, command, i = [], (0, 0), None, "M", 0

    def number():
        nonlocal i
        i += 1
        return float(parts[i - 1])

    while i < len(parts):
        if parts[i].isalpha():
            command = parts[i]
            i += 1
        bend = None
        if command == "M":
            at = (number(), number())
            out.append([at])
            command = "L"
            continue
        if command == "L":
            at = (number(), number())
            out[-1].append(at)
        elif command == "H":
            at = (number(), at[1])
            out[-1].append(at)
        elif command == "V":
            at = (at[0], number())
            out[-1].append(at)
        elif command in "CS":
            if command == "C":
                a = (number(), number())
            else:
                a = (2 * at[0] - handle[0], 2 * at[1] - handle[1])
            b, q = (number(), number()), (number(), number())
            for k in range(1, 25):
                s, r = k / 24, 1 - k / 24
                out[-1].append(
                    tuple(
                        at[j] * r**3
                        + 3 * a[j] * r * r * s
                        + 3 * b[j] * r * s * s
                        + q[j] * s**3
                        for j in (0, 1)
                    )
                )
            at, bend = q, b
        elif command == "A":
            rx, ry, _ = number(), number(), number()
            large, sweep = int(number()), int(number())
            q = (number(), number())
            hx, hy = (at[0] - q[0]) / 2, (at[1] - q[1]) / 2
            over = math.hypot(hx / rx, hy / ry)
            if over > 1:
                rx, ry = rx * over, ry * over
            kx, ky = hx / rx, hy / ry
            d = kx * kx + ky * ky
            reach = math.sqrt(max(0, (1 - d) / max(d, 1e-12)))
            side = -reach if large == sweep else reach
            cx, cy = side * ky, -side * kx
            mx = cx * rx + (at[0] + q[0]) / 2
            my = cy * ry + (at[1] + q[1]) / 2
            start = math.atan2(ky - cy, kx - cx)
            turn = math.atan2(-ky - cy, -kx - cx) - start
            if sweep and turn < 0:
                turn += math.tau
            if not sweep and turn > 0:
                turn -= math.tau
            steps = max(6, int(abs(turn) * 10))
            for k in range(1, steps + 1):
                w = start + turn * k / steps
                out[-1].append((mx + math.cos(w) * rx, my + math.sin(w) * ry))
            at = q
        handle = bend
    return out


def letters():
    """name: (width, strokes, whether there is a wave over it)"""
    out = {}
    for line in open(SOURCE, encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        name, rest = line.rstrip("\n").split(" ", 1)
        if rest[0] == "~":
            wide, strokes, _ = out[rest[1]]
            up = [[(x, y - WAVE if y == 0 else y) for x, y in s] for s in strokes]
            out[name] = (wide, up, True)
        else:
            wide, path = rest.split(" ", 1)
            out[name] = (float(wide), trace(path), False)
    return out


def numbers():
    """Numbers float. A mast is one, and a sail is five."""
    out = {"0": (10, trace("M5 -9.6A2.6 2.6 0 1 0 5.01 -9.6"), False)}
    for n in range(1, 10):
        path, x = "", 1
        if n >= 5:
            path, x = "M1 0V-12L9 -3.5H1", 12.5
        for _ in range(n % 5):
            path += f"M{x} 0V-9"
            x += 4.5
        out[str(n)] = (max(x - 3.5, 9 if n == 5 else 0), trace(path), False)
    return out


def surface(wide, strokes, hums):
    start, end = -GAP / 2, wide + GAP / 2
    if not hums:
        return [(start, 0), (end, 0)]
    crest, out = strokes[0][0][0], []
    for i in range(-24, 25):
        t = i / 24
        x = crest + ((crest - start) if t < 0 else (end - crest)) * t
        out.append((x, -WAVE * (math.cos(t * math.pi) / 2 + 0.5) ** 0.8))
    return out


def outline(strokes, weight):
    """Strokes as one shape, in font units."""
    lines = [
        LineString([(x * UNIT, TOP - y * UNIT) for x, y in s]).buffer(
            weight / 2, quad_segs=8
        )
        for s in strokes
    ]
    return unary_union(lines).simplify(0.6)


def glyph(shape, shift):
    pen = TTGlyphPen(None)
    into = Cu2QuPen(pen, 1.0, reverse_direction=True)
    parts = [shape] if isinstance(shape, Polygon) else list(shape.geoms)
    for part in parts:
        part = orient(part)
        for ring in [part.exterior, *part.interiors]:
            points = [(x + shift, y) for x, y in ring.coords[:-1]]
            into.moveTo(points[0])
            for p in points[1:]:
                into.lineTo(p)
            into.closePath()
    return pen.glyph()


def make(style, weight, number):
    glyphs, widths, table = {}, {}, {}
    empty = TTGlyphPen(None).glyph()
    glyphs[".notdef"], widths[".notdef"] = empty, 500
    glyphs["space"], widths["space"] = empty, round(SPACE * UNIT)
    table[32] = "space"
    everything = letters() | numbers()
    # A heavier line wants more room beside it.
    loose = 1 + max(0, weight - 100) / 900
    for c, (wide, strokes, hums) in everything.items():
        name = NAMES.get(c, c)
        wide_here = wide * loose
        strokes = [[(x * loose, y) for x, y in s] for s in strokes]
        shape = outline([surface(wide_here, strokes, hums), *strokes], weight)
        glyphs[name] = glyph(shape, GAP / 2 * UNIT)
        widths[name] = round((wide_here + GAP) * UNIT)
        table[ord(c)] = name
        if c.isalpha():
            table[ord(c.upper())] = name
    font = FontBuilder(1000, isTTF=True)
    font.setupGlyphOrder(list(glyphs))
    font.setupCharacterMap(table)
    font.setupGlyf(glyphs)
    left = {n: getattr(g, "xMin", 0) or 0 for n, g in glyphs.items()}
    font.setupHorizontalMetrics({n: (widths[n], left[n]) for n in glyphs})
    font.setupHorizontalHeader(ascent=1150, descent=-150)
    font.setupNameTable({"familyName": "Lerfu Xamsi", "styleName": style})
    font.setupOS2(
        sTypoAscender=1150,
        sTypoDescender=-150,
        usWinAscent=1200,
        usWinDescent=150,
        usWeightClass=number,
        sxHeight=480,
        sCapHeight=700,
    )
    font.setupPost()
    path = os.path.join(HERE, f"lerfu-xamsi-{style.lower()}.ttf")
    font.save(path)
    return path


def page(regular, black):
    """What it all looks like, with what it says under it."""
    big, ink, pick, red = 2, "#16211f", "#e0a43a", "#c4452a"
    plain = os.path.join(ROOT, "assets/submarine/fonts/zen7.ttf")
    shout = os.path.join(ROOT, "assets/submarine/fonts/dela.ttf")
    image = Image.new("RGB", (1500 * big, 1240 * big), "#fffdf4")
    draw = ImageDraw.Draw(image)

    def say(path, size, x, y, text, colour=ink, anchor="ls"):
        face = ImageFont.truetype(path, size * big)
        draw.text((x * big, y * big), text, font=face, fill=colour, anchor=anchor)

    draw.rectangle([0, 0, 1500 * big, 330 * big], fill="#1d4a4a")
    say(black, 118, 60, 165, "lerfu xamsi", pick)
    say(shout, 26, 64, 232, "Sea letters", "#fffdf4")
    say(plain, 21, 64, 272, "An alphabet for Lojban, for Ship in a Bottle", "#fffdf4")
    rows = [
        ("Stopped", "pbtdkg"),
        ("Let out", "fvszcjx"),
        ("Through the nose", "mn"),
        ("Round the tongue", "lr"),
        ("Bubbles", "aeiouy"),
    ]
    y = 420
    for name, row in rows:
        say(plain, 17, 60, y - 6, name, red)
        for i, c in enumerate(row):
            x = 240 + i * 82
            say(regular, 56, x, y, c)
            say(plain, 16, x + 58, y, c, red)
        y += 92
    say(plain, 17, 60, y - 6, "Afloat", red)
    for n in range(10):
        say(regular, 44, 240 + n * 54, y + 4, str(n))
        say(plain, 14, 250 + n * 54, y + 26, str(n), red)
    lines = [
        ("ko sisti", "Stop."),
        ("mi na denpa", "I’m not waiting."),
        ("ko sidju mi", "Help me!"),
        ("lo djacu", "The water!"),
        ("mi viska do", "I see you."),
        ("lo bloti pe ne'i lo botpi", "The ship in the bottle"),
    ]
    y = 410
    for text, means in lines:
        say(regular, 44, 860, y, text)
        say(plain, 17, 862, y + 34, f"{text}    {means}", red)
        y += 86
    say(plain, 17, 60, 985, "How loud", red)
    x = 60
    for text in ["bang", "krac", "dap", "brum"]:
        say(black, 128, x, 1130, text)
        x += ImageFont.truetype(black, 128).getlength(text) + 34
    say(plain, 17, 60, 1190, "How small", red)
    x = 190
    for size in [28, 20, 15, 12]:
        say(regular, size, x, 1190, "mi viska do")
        x += ImageFont.truetype(regular, size).getlength("mi viska do") + 40
    image.resize((1500, 1240), Image.LANCZOS).save(os.path.join(HERE, "specimen.png"))


if __name__ == "__main__":
    page(make("Regular", 96, 400), make("Black", 150, 900))
