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


def reference(text, liga, caps=0):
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
    hb.shape(font, buf, {"liga": liga, "ss01": ranges or False})
    return [
        [g.codepoint, g.cluster, p.x_advance]
        for g, p in zip(buf.glyph_infos, buf.glyph_positions)
    ]


cases = []
for length in range(1, 4):
    for letters in product("eilrtumé ", repeat=length):
        text = "".join(letters)
        if text.strip():
            for liga in (True, False):
                cases.append([text, liga, reference(text, liga)])

chars = [chr(c) for c in TTFont(path).getBestCmap() if c < 0xE000]
for c in chars:
    text = c + "l"
    cases.append([text, True, reference(text, True)])
for first, second in product([c for c in chars if c.islower()], repeat=2):
    text = first + second
    cases.append([text, True, reference(text, True)])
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
            cases.append([text, liga, reference(text, liga, caps), caps])

check = """
const fs = require('node:fs');
const assert = require('node:assert/strict');
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[1]))).exports;
for (const [text, liga, expected, caps = 0] of JSON.parse(fs.readFileSync(0, 'utf8'))) {
  const bytes = Buffer.from(text);
  new Uint8Array(api.memory.buffer, api.input(), bytes.length).set(bytes);
  assert(api.write(bytes.length, liga, true, caps), JSON.stringify(text));
  const result = new Int32Array(api.memory.buffer, api.glyphs(), 3 * api.glyph_count());
  assert.deepEqual([...result], expected.flat(), JSON.stringify({text, liga, caps}));
}
"""
subprocess.run(
    ["node", "-e", check, wasm], input=json.dumps(cases), text=True, check=True
)
print(f"Matched HarfBuzz {hb.version_string()} on {len(cases)} shaping cases.")
