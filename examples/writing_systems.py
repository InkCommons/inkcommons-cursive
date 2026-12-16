"""Embed the study engine for local use without a server."""
import base64
from pathlib import Path
import sys

source = Path(__file__).resolve()
wasm = source.parents[1] / 'target/wasm32-unknown-unknown/release/examples/writing_systems.wasm'
template = source.with_suffix('.html').read_text(encoding='utf-8')
Path(sys.argv[1]).write_text(template.replace('WASM_BYTES', base64.b64encode(
    wasm.read_bytes()).decode('ascii')), encoding='utf-8')
