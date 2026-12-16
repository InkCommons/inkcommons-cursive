"""Bundle the study as one offline HTML file after the release Wasm build."""

from base64 import b64encode
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = ROOT / "target/gesture/inkcommons-harfrust.html"
WASM = ROOT / "target/wasm32-unknown-unknown/release/examples/gesture_study.wasm"
FONT = ROOT / "tests/fixtures/ink-study.ttf"
html = (HERE / "study.html").read_text(encoding="utf-8")
for name, path in [("WASM", WASM), ("FONT", FONT)]:
    html = html.replace(f"@@{name}@@", b64encode(path.read_bytes()).decode("ascii"))
OUT.parent.mkdir(exist_ok=True, parents=True)
OUT.write_text(html, encoding="utf-8")
print(OUT)
