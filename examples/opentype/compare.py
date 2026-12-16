"""Cross-check the Rust/Wasm bridge with HarfBuzz on French study samples."""

import json
from itertools import product
from pathlib import Path
import subprocess

from fontTools.ttLib import TTFont
import uharfbuzz as hb

root = Path(__file__).resolve().parents[2]
path = root / "tests/fixtures/ink-study.ttf"
font = hb.Font(hb.Face(path.read_bytes()))
wasm = root / "target/wasm32-unknown-unknown/release/examples/gesture_study.wasm"


def reference(text, liga, caps, **stylistic_sets):
    buf = hb.Buffer()
    buf.add_codepoints(list(map(ord, text)))
    buf.guess_segment_properties()
    sentence = word = True
    ranges = []
    for i, char in enumerate(text):
        if char.isupper() and (sentence, word, True, False)[caps]:
            ranges.append((i, i + 1, 1))
        word = not char.isalnum()
        sentence = char in ".!?…" or (sentence and word)
    hb.shape(font, buf, {"liga": liga, "ss01": ranges or False, **stylistic_sets})
    return [
        [g.codepoint, g.cluster, p.x_advance]
        for g, p in zip(buf.glyph_infos, buf.glyph_positions)
    ]


cases = []


def compare_forms(text, liga, caps=0):
    for forms, options in enumerate(({}, {"ss02": True}, {"ss03": True})):
        cases.append([text, liga, reference(text, liga, caps, **options), caps, forms])


for length in range(1, 4):
    for letters in product("eilrtumé ", repeat=length):
        text = "".join(letters)
        if text.strip():
            for liga in (True, False):
                compare_forms(text, liga)

chars = [chr(c) for c in TTFont(path).getBestCmap() if c < 0xE000]
for c in chars:
    text = c + "l"
    compare_forms(text, True)
for first, second in product([c for c in chars if c.islower()], repeat=2):
    text = first + second
    compare_forms(text, True)
for text in (
    "été lit",
    "elle lit",
    "lit elle",
    "lire",
    "mille",
    "InkCommons",
    "ChatGPT répond.",
    "À Noël, Léa écrit.",
    "Un cœur à l’œuvre",
    "2 500 €",
    "Joli voilier ! Alice à Paris.",
    "Été à Paris !",
    "Œuf ou œuf ?",
):
    for liga in (True, False):
        for caps in range(4):
            compare_forms(text, liga, caps)

# Pin a mixed run independently of the seed generator. The two m glyphs
# have different entries and styles, while the initial I still uses ss01.
expected = reference(
    "InkCommons",
    True,
    0,
    ss02=[(2, 3, 1), (9, 10, 1)],
    ss03=[(1, 2, 1), (4, 5, 1), (6, 7, 1), (8, 9, 1)],
)
cases.append(["InkCommons", True, expected, 0, 3])

check = """
const fs = require('node:fs');
const assert = require('node:assert/strict');
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[1]))).exports;
for (const [text, liga, expected, caps, forms] of JSON.parse(fs.readFileSync(0, 'utf8'))) {
  const bytes = Buffer.from(text);
  new Uint8Array(api.memory.buffer, api.input(), bytes.length).set(bytes);
  assert(api.write(bytes.length, liga, true, caps, forms, 1), JSON.stringify(text));
  const result = new Int32Array(api.memory.buffer, api.glyphs(), 3 * api.glyph_count());
  assert.deepEqual([...result], expected.flat(), JSON.stringify({text, liga, caps, forms}));
}
"""
subprocess.run(
    ["node", "-e", check, wasm], input=json.dumps(cases), text=True, check=True
)
print(f"Matched HarfBuzz {hb.version_string()} on {len(cases)} shaping cases.")
