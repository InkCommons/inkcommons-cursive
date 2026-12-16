"""Generate the test font entirely from InkCommons paths. See docs/opentype.md."""

from pathlib import Path
from string import ascii_letters, digits, punctuation
from struct import pack

from fontTools.feaLib.builder import addOpenTypeFeaturesFromString
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import newTable
from shapely import LineString, union_all
from shapely.geometry.polygon import orient

from inkcommons_cursive import CursiveOptions, FrenchStyle, layout_text

TARGET = Path(__file__).resolve().parents[2] / "tests/fixtures/ink-study.ttf"
EM = 2048
# Glyph names and order belong to this particular font. The Rust client
# discovers glyph IDs and cluster ranges through shaping.
GLYPHS = {
    ".notdef": "",
    "space": " ",
    "e": "e",
    "i": "i",
    "l": "l",
    "r": "r",
    "t": "t",
    "u": "u",
    "m": "m",
    "eacute": "é",
    "l_i": "li",
}


LETTERS = ascii_letters + "àâäçéèêëîïôöùûüÿæœÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸÆŒ"
SPACES = " \u00a0\u2009\u202f"
SYMBOLS = digits + punctuation + "«»‹›’‘“”€…·•°–—‐‑−×′″"
HIGH = "obvwôöVW"
ROUND = "acdgoqœæàâäçôö"
OPTIONS = CursiveOptions(slant=0, variation=0)
NAMES = {text: name for name, text in GLYPHS.items()}
for ch in LETTERS + SYMBOLS + SPACES:
    if ch not in NAMES:
        NAMES[ch] = f"uni{ord(ch):04X}"
        GLYPHS[NAMES[ch]] = ch

# Keep the normal cmap usable without the InkCommons table. Shaping chooses
# the corresponding movement record for each alternate automatically.
LOWER = [c for c in LETTERS if c.islower()] + ["li"]
UPPER = [c for c in LETTERS if c.isupper()]
for group, suffix in [(UPPER, "ornate"), (LOWER, "high"), (ROUND, "initial")]:
    for text in group:
        GLYPHS[NAMES[text] + "." + suffix] = text


# Apply stylistic substitutions last. This preserves the initial, high-entry
# and ligature decisions of the previous lookups.
BASES = [name for name, text in GLYPHS.items() if text in LOWER]
STYLES = {"compact": "ss02", "open": "ss03"}
for variant in STYLES:
    for name in BASES:
        GLYPHS[f"{name}.{variant}"] = GLYPHS[name]


def model(text, variant):
    # Vary shoulders, arch spacing and rounded exits but keep looped
    # ascenders in all three sets, including the l inside a li ligature.
    if variant == "compact":
        hand = "manuscript" if text in ("m", "n") else "connected"
        return hand, CursiveOptions(width=0.96, slant=0.105, variation=0.72)
    if variant == "open":
        hand = "everyday" if text in ("m", "n", "s") else "connected"
        if text in ("o", "ô", "ö"):
            hand = "anglaise"
        return hand, CursiveOptions(width=1.055, slant=0.04, variation=0.76)
    return "connected", OPTIONS


def match_height(stroke, high, *, entry=False):
    """Ease into the common join height along the first or last 0.22 em."""
    if entry:
        stroke.reverse()
    difference = (0.84 if high else 0.09) * 0.42 * EM - stroke[-1][1]
    arc = 0
    for i in range(len(stroke) - 1, -1, -1):
        x, y = stroke[i]
        weight = max(0, 1 - arc / (EM * 0.22))
        stroke[i] = x, y + difference * weight**2 * (3 - 2 * weight)
        if i == 0 or weight == 0:
            break
        arc += ((x - stroke[i - 1][0]) ** 2 + (y - stroke[i - 1][1]) ** 2) ** 0.5
    if entry:
        stroke.reverse()


def source(name, text):
    # A preceding l or o supplies the actual tangent and join height. A
    # following l reveals the advance and separates delayed marks from extra
    # body strokes, including the second half of x and detached capitals.
    variant = name.split(".")[-1]
    if variant in STYLES:
        name = name.rsplit(".", 1)[0]
    hand, options = model(text, variant)
    prefix = ""
    if text in LOWER and not name.endswith(".initial"):
        prefix = "o" if name.endswith(".high") else "l"
    style = FrenchStyle(
        ornate_capitals="always" if name.endswith(".ornate") else "never"
    )
    # The l of a new li ligature must keep the same stem as the existing l.
    seed = ord(text[0]) + (101 if variant == "open" else 0)
    points = layout_text(
        prefix + text + "l", seed=seed, options=options, style=style, hand=hand
    )
    begin, end = len(prefix), len(prefix) + len(text)
    first = next(j for j, p in enumerate(points) if p.letter == begin)
    last = next(j for j, p in enumerate(points) if p.letter == end)
    origin = points[first - 1].x if prefix else 0
    connected = bool(points[last].pen_down)
    advance = (points[last - 1].x if connected else points[last].x) - origin

    def xy(p):
        return (p.x - origin) * EM, -p.y * EM

    encoded, paths = bytearray(), []
    for index, ch in enumerate(text, begin):
        bodies, marks = [], []
        for j, p in enumerate(points):
            if p.letter != index:
                continue
            spans = bodies if j < last else marks
            if not p.pen_down:
                spans.append([])
            elif not spans:
                spans.append([xy(points[j - 1])])
            spans[-1].append(xy(p))
        if prefix and index == begin:
            match_height(bodies[0], prefix == "o", entry=True)
        if connected:
            match_height(bodies[-1], ch in HIGH)
        if index > begin:
            match_height(bodies[0], False, entry=True)
        # Mark strokes consist of straight segments. Keep the corners of
        # circumflexes and cedillas when recovering their original anchors.
        segments = []
        for stroke in marks:
            vertices = list(LineString(stroke).simplify(1e-6).coords)
            segments.extend(zip(vertices, vertices[1:]))
        assert 0 < len(bodies) <= 8 and len(segments) <= 4, name
        encoded += pack(">IHH", ord(ch), len(bodies[0]), len(segments))

        def samples(stroke):
            assert 2 <= len(stroke) <= 1024, name
            return b"".join(pack(">hh", round(x), round(y)) for x, y in stroke)

        encoded += samples(bodies[0])
        for pair in segments:
            encoded += samples(pair)
        encoded += pack(">H", len(bodies) - 1)
        for stroke in bodies[1:]:
            encoded += pack(">H", len(stroke)) + samples(stroke)
        paths.extend(bodies + marks)
    return round(advance * EM), encoded, paths


def features():
    def group(chars, suffix=""):
        return "[" + " ".join(NAMES[ch] + suffix for ch in chars) + "]"

    def combined(*groups):
        return "[" + " ".join(group[1:-1] for group in groups) + "]"

    high = [c for c in HIGH if c.islower()]
    high_exits = combined(
        group(high),
        group(high, ".high"),
        group("oôö", ".initial"),
        group("VW", ".ornate"),
    )
    joins = [c for c in LOWER if c != "q"]
    joining = combined(
        group(joins),
        group(joins, ".high"),
        group(ROUND.replace("q", ""), ".initial"),
        group("CÇ"),
        group([c for c in UPPER if c != "X"], ".ornate"),
    )
    capitals = combined(group(UPPER), group(UPPER, ".ornate"))
    sets = []
    for variant, tag in STYLES.items():
        targets = " ".join(f"{name}.{variant}" for name in BASES)
        sets.append(
            f"feature {tag} {{ sub [{' '.join(BASES)}] by [{targets}]; }} {tag};"
        )
    stems = " ".join(name for name, text in GLYPHS.items() if text == "t")
    return f"""
        languagesystem DFLT dflt;
        languagesystem latn dflt;
        feature ss01 {{ sub {group(UPPER)} by {group(UPPER, ".ornate")}; }} ss01;
        feature liga {{ sub l i by l_i; }} liga;
        @high = {high_exits};
        @join = {joining};
        feature calt {{
            lookup HighJoin {{ sub @high {group(LOWER)}' by {group(LOWER, ".high")}; }} HighJoin;
            lookup InitialRound {{
                ignore sub @join {group(ROUND)}';
                sub {group(ROUND)}' by {group(ROUND, ".initial")};
            }} InitialRound;
        }} calt;
        {" ".join(sets)}
        feature kern {{
            pos [{stems}] space 64;
            pos [{stems}] {capitals} 132;
        }} kern;
    """


def outline(paths):
    # A conventional static outline remains usable by unaware applications.
    pen = TTGlyphPen(None)
    if paths:
        ink = union_all(
            [LineString(s).buffer(31, quad_segs=5) for s in paths]
        ).simplify(2)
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
    assert len(GLYPHS) - 1 <= 512
    table = bytearray(pack(">HH", 2, len(GLYPHS) - 1))
    for gid, (name, text) in enumerate(GLYPHS.items()):
        if text == "":
            advance, paths = (
                1024,
                [[(80, 0), (80, 1400), (940, 1400), (940, 0), (80, 0)]],
            )
        elif text in SPACES:
            advance, paths = round((0.48 if text in " \u00a0" else 0.24) * EM), []
            table += pack(">HHIHHH", gid, 1, ord(text), 0, 0, 0)
        else:
            advance, data, paths = source(name, text)
            table += pack(">HH", gid, len(text)) + data
        outlines[name] = outline(paths)
        outlines[name].recalcBounds(None)
        metrics[name] = advance, outlines[name].xMin
    fb = FontBuilder(EM, isTTF=True)
    fb.setupGlyphOrder(list(GLYPHS))
    # The study canvas addresses the exact shaped outline, including alternates.
    cmap = {ord(s): n for s, n in NAMES.items() if len(s) == 1}
    cmap.update({0xE000 + gid: name for gid, name in enumerate(GLYPHS) if gid})
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(outlines)
    fb.setupHorizontalMetrics(metrics)
    fb.setupHorizontalHeader(ascent=3200, descent=-1800)
    fb.setupNameTable(
        {
            "familyName": "InkCommons Study",
            "styleName": "Regular",
            "fullName": "InkCommons Study Regular",
            "psName": "InkCommonsStudy-Regular",
        }
    )
    fb.setupOS2(
        sTypoAscender=3200, sTypoDescender=-1800, usWinAscent=3200, usWinDescent=1800
    )
    fb.setupPost()
    font = fb.font
    font.recalcTimestamp = False
    font["head"].created = font["head"].modified = 3800000000
    addOpenTypeFeaturesFromString(font, features())
    font["ICgs"] = newTable("ICgs")
    font["ICgs"].data = bytes(table)
    font.save(TARGET)


if __name__ == "__main__":
    build()
