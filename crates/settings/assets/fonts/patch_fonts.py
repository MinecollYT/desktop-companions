"""Pixelify Sans: Oeffnung des grossen C vergroessern (sonst in 16-20 px kaum von O zu unterscheiden)
und Ligaturen entfernen (fi/fl sehen in der Pixel-Font kaputt aus, z. B. "ConAg").
Ziffern 0-9 durch klare 5x7-Pixelziffern im Raster der Font ersetzen (2 sah aus wie ein
verdrehtes S, 5 wie S).

Aufruf: python -I patch_fonts.py <ttf> ...  (veraendert die Dateien direkt; Quelle sind die woff2 aus
prototypes/settings/fonts, umgewandelt mit fontTools). Die beiden rechten Arme des C werden auf
die Hoehe der Ecken gekuerzt, wie beim kleinen c. OFL 1.1 ohne Reserved Font Name.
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
    """Ziffern als 5x7-Raster zwischen x0..x1 und y0..y1 (Masse des C)."""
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
                # Uhrzeigersinn = Aussenkontur in TrueType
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
    # ys: [unten, Ecke unten, Innen unten, Armende unten, Armanfang oben, Innen oben, Ecke oben, oben]
    low_end, top_start = ys[3], ys[4]
    step = ys[1] - ys[0]  # Hoehe einer Pixelstufe
    new_low, new_top = ys[1] + step, ys[6] - step
    g.coordinates = type(g.coordinates)([(x, new_low if y == low_end else new_top if y == top_start else y) for x, y in c])
    xs = sorted({x for x, _ in c})
    pixel_digits(t, xs[0], xs[-1], ys[0], ys[-1])
    if "GSUB" in t:
        del t["GSUB"]
    t.save(path)
    print(path, "C-Arme:", low_end, "->", new_low, ",", top_start, "->", new_top)
