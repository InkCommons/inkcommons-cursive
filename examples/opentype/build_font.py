"""Generate the test font entirely from InkCommons paths. See docs/opentype.md."""
from pathlib import Path
from struct import pack

from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import newTable
from shapely import LineString, union_all
from shapely.geometry.polygon import orient

from inkcommons_cursive import CursiveOptions, layout_text

TARGET = Path(__file__).resolve().parents[2] / "tests/fixtures/ink-study.ttf"
EM = 2048
# Glyph names and order belong to this particular font. The Rust client
# discovers glyph IDs and cluster ranges through shaping.
GLYPHS = {
    ".notdef": "", "space": " ", "e": "e", "i": "i", "l": "l",
    "r": "r", "t": "t", "u": "u", "m": "m", "eacute": "é", "l_i": "li",
}


def source(text):
    # Force medial joins at both ends, then discard the surrounding letters.
    points = layout_text("l" + text + "l", options=CursiveOptions(slant=0, variation=0))
    origin = next(a for a, b in zip(points, points[1:]) if b.letter == 1)
    def xy(p):
        return round((p.x - origin.x) * EM), round(-p.y * EM)

    encoded, paths = bytearray(), []
    for index, ch in enumerate(text, 1):
        spans = []
        for j, p in enumerate(points):
            if p.letter != index:
                continue
            if not spans:
                spans.append([xy(points[j - 1])])
            if not p.pen_down:
                spans.append([])
            spans[-1].append(xy(p))
        body, *marks = spans
        assert len(body) >= 2 and body[-1][1] == xy(origin)[1]
        encoded += pack(">IHH", ord(ch), len(body), len(marks))
        for x, y in body:
            encoded += pack(">hh", x, y)
        for mark in marks:
            encoded += pack(">hhhh", *mark[0], *mark[-1])
        paths.extend(spans)
    return body[-1][0], encoded, paths


def outline(paths):
    # A conventional static outline remains usable by unaware applications.
    pen = TTGlyphPen(None)
    if paths:
        ink = union_all([LineString(s).buffer(31, quad_segs=5) for s in paths]).simplify(2)
        for piece in getattr(ink, "geoms", [ink]):
            polygon = orient(piece, sign=-1)
            for loop in [polygon.exterior, *polygon.interiors]:
                pen.moveTo(loop.coords[0])
                for p in list(loop.coords)[1:-1]:
                    pen.lineTo(p)
                pen.closePath()
    return pen.glyph()


def build():
    outlines, metrics = {}, {}
    table = bytearray(pack(">HH", 1, len(GLYPHS) - 1))
    for gid, (name, text) in enumerate(GLYPHS.items()):
        if text == "":
            advance, paths = 1024, [[(80, 0), (80, 1400), (940, 1400), (940, 0), (80, 0)]]
        elif text == " ":
            advance, paths = round(0.48 * EM), []
            table += pack(">HHIHH", gid, 1, 32, 0, 0)
        else:
            advance, data, paths = source(text)
            table += pack(">HH", gid, len(text)) + data
        outlines[name] = outline(paths)
        outlines[name].recalcBounds(None)
        metrics[name] = advance, outlines[name].xMin
    fb = FontBuilder(EM, isTTF=True)
    fb.setupGlyphOrder(list(GLYPHS))
    fb.setupCharacterMap({ord(s): n for n, s in GLYPHS.items() if len(s) == 1})
    fb.setupGlyf(outlines)
    fb.setupHorizontalMetrics(metrics)
    fb.setupHorizontalHeader(ascent=2700, descent=-400)
    fb.setupNameTable({"familyName": "InkCommons Study", "styleName": "Regular",
                       "fullName": "InkCommons Study Regular", "psName": "InkCommonsStudy-Regular"})
    fb.setupOS2(sTypoAscender=2700, sTypoDescender=-400, usWinAscent=2700, usWinDescent=400)
    fb.setupPost()
    font = fb.font
    font.recalcTimestamp = False
    font["head"].created = font["head"].modified = 3800000000
    addOpenTypeFeaturesFromString(font, """
        languagesystem DFLT dflt;
        languagesystem latn dflt;
        feature liga { sub l i by l_i; } liga;
        feature kern { pos t space 64; } kern;
    """)
    font["ICgs"] = newTable("ICgs")
    font["ICgs"].data = bytes(table)
    font.save(TARGET)


if __name__ == "__main__":
    build()
