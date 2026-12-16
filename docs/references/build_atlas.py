"""Verify the collection and export an offline, single-file reference viewer."""

import base64
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
FLOWS = {("ltr", "ttb"), ("rtl", "ttb"), ("ttb", "rtl"), ("ttb", "ltr")}


def build(destination):
    samples = json.loads((ROOT / "catalog.json").read_text(encoding="utf-8"))
    seen = set()
    for entry in samples:
        key = entry["id"]
        path = (ROOT / entry["file"]).resolve()
        if key in seen or ROOT not in path.parents:
            raise ValueError(f"Invalid record {key}")
        seen.add(key)
        if (entry["inline"], entry["block"]) not in FLOWS:
            raise ValueError(f"Unknown text flow for {key}")
        if not entry["source"].startswith("https://") or not entry["credit"]:
            raise ValueError(f"Missing credit or source for {key}")
        if entry["rights"] != "Public domain" and not entry["rightsUrl"]:
            raise ValueError(f"Missing terms for {key}")
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != entry["sha256"]:
            raise ValueError(f"Changed image for {key}")
        mime = {".png": "image/png", ".jpg": "image/jpeg"}[path.suffix]
        entry["image"] = f"data:{mime};base64," + base64.b64encode(data).decode("ascii")
    payload = json.dumps(samples, ensure_ascii=False).replace("<", r"\u003c")
    template = (ROOT / "atlas.template.html").read_text(encoding="utf-8")
    marker = '"__CATALOG__"'
    if template.count(marker) != 1:
        raise ValueError("Missing or repeated catalogue marker")
    destination.write_text(template.replace(marker, payload), encoding="utf-8")
    print(f"Verified and packaged {len(seen)} references in {destination}")


if __name__ == "__main__":
    build(Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "atlas.html")
