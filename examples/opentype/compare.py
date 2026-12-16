"""Cross-check the Rust/Wasm bridge with HarfBuzz on the entire short corpus."""
import json
from itertools import product
from pathlib import Path
import subprocess

import uharfbuzz as hb

root = Path(__file__).resolve().parents[2]
font = hb.Font(hb.Face((root / "tests/fixtures/ink-study.ttf").read_bytes()))
wasm = root / "target/wasm32-unknown-unknown/release/examples/gesture_study.wasm"


def reference(text, liga):
    buf = hb.Buffer()
    buf.add_codepoints(list(map(ord, text)))
    buf.guess_segment_properties()
    hb.shape(font, buf, {"liga": liga})
    return [[g.codepoint, g.cluster, p.x_advance]
            for g, p in zip(buf.glyph_infos, buf.glyph_positions)]


cases = []
for length in range(1, 4):
    for letters in product("eilrtumé ", repeat=length):
        text = "".join(letters)
        if text.strip():
            for liga in (True, False):
                cases.append([text, liga, reference(text, liga)])

for text in ("été lit", "elle lit", "lit elle", "lire", "mille"):
    for liga in (True, False):
        cases.append([text, liga, reference(text, liga)])

check = """
const fs = require('node:fs');
const assert = require('node:assert/strict');
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[1]))).exports;
for (const [text, liga, expected] of JSON.parse(fs.readFileSync(0, 'utf8'))) {
  const bytes = Buffer.from(text);
  new Uint8Array(api.memory.buffer, api.input(), bytes.length).set(bytes);
  assert(api.write(bytes.length, liga, true), JSON.stringify(text));
  const result = new Int32Array(api.memory.buffer, api.glyphs(), 3 * api.glyph_count());
  assert.deepEqual([...result], expected.flat(), JSON.stringify({text, liga}));
}
"""
subprocess.run(["node", "-e", check, wasm], input=json.dumps(cases), text=True, check=True)
print(f"Matched HarfBuzz {hb.version_string()} on {len(cases)} shaping cases.")
