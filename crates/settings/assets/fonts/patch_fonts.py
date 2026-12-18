"""Pixelify Sans: widen the opening of the capital C (otherwise it is hard to tell from O at 16-20 px)
and remove ligatures (fi/fl look broken in the pixel font, e.g. "ConAg").
Replace digits 0-9 with clear 5x7 pixel digits on the font grid (2 looked like a
twisted S, 5 like S).

Usage: python -I patch_fonts.py <ttf> ...  (modifies the files in place; the source is the upstream woff2
converted with fontTools). The two right arms of the C are shortened to the height of the
corners, like on the lowercase c. OFL 1.1 without Reserved Font Name.
"""
import sys
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

DIGITS = {
    "0": [".###.", "#...#", "#...#", "#...#", "#...#", "#...#", ".###."],
    "1": ["..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###."],
    "2": [".###.", "#...#", "....#", "...#.", "..#..", ".#...", "#####"],
    "3": ["####.", "....#", "....#", ".###.", "....#", "....#", "####."],
    "4": ["...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#."],
    "5": ["#####", "#....", "####.", "....#", "....#", "#...#", ".###."],
    "6": [".###.", "#....", "#....", "####.", "#...#", "#...#", ".###."],
    "7": ["#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#..."],
    "8": [".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###."],
    "9": [".###.", "#...#", "#...#", ".####", "....#", "....#", ".###."],
}


def pixel_digits(t, x0, x1, y0, y1):
    """Digits as a 5x7 grid between x0..x1 and y0..y1 (dimensions of the C)."""
    cmap = t.getBestCmap()
    pw, ph = (x1 - x0) / 5, (y1 - y0) / 7
    for ch, rows in DIGITS.items():
        pen = TTGlyphPen(None)
        for r, row in enumerate(rows):
            for col, v in enumerate(row):
                if v != "#":
                    continue
                l, rr = round(x0 + col * pw), round(x0 + (col + 1) * pw)
                top, bot = round(y1 - r * ph), round(y1 - (r + 1) * ph)
                # clockwise = outer contour in TrueType
                pen.moveTo((l, bot))
                pen.lineTo((l, top))
                pen.lineTo((rr, top))
                pen.lineTo((rr, bot))
                pen.closePath()
        t["glyf"][cmap[ord(ch)]] = pen.glyph()


for path in sys.argv[1:]:
    t = TTFont(path)
    g = t["glyf"]["C"]
    c = list(g.coordinates)
    ys = sorted({y for _, y in c})
    # ys: [bottom, bottom corner, bottom inner, bottom arm end, top arm start, top inner, top corner, top]
    low_end, top_start = ys[3], ys[4]
    step = ys[1] - ys[0]  # height of one pixel step
    new_low, new_top = ys[1] + step, ys[6] - step
    g.coordinates = type(g.coordinates)([(x, new_low if y == low_end else new_top if y == top_start else y) for x, y in c])
    xs = sorted({x for x, _ in c})
    pixel_digits(t, xs[0], xs[-1], ys[0], ys[-1])
    if "GSUB" in t:
        del t["GSUB"]
    t.save(path)
    print(path, "C-Arme:", low_end, "->", new_low, ",", top_start, "->", new_top)
