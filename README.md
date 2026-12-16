# InkCommons Cursive (experimental)

A small Rust crate with Python access for experimenting with cursive animation. This first slice converts an existing raster ink mask into a deterministic, illustrative skeleton traversal order. It does **not** create cursive lettering from arbitrary text, infer authentic pen gestures, or reconstruct recorded timing or pressure. The animation prototype currently supplies its own shaped raster; it can be used without this crate.

## Local development

```sh
cargo test
cargo build --release
PYTHONPATH=python python -m unittest discover -s tests
```

Python requires NumPy. The Python wrapper loads the locally built library through `ctypes`; set `INKCOMMONS_CURSIVE_LIBRARY` to point to a compatible shared library elsewhere. Wheel packaging and cross-platform distributions are not yet provided.

A production cursive engine needs versioned vector stroke and glyph data, genuine ligature rules, independent shaping/layout, explicit timing and pressure semantics, and tests for style variation and preservation. Those are not provided here. No files are read from the network and no renderer or editor is bundled.

## Experimental vector study

The Rust `layout_text` API and Python `layout_text(text, seed)` also expose an early, hand-authored vector study. Only a small subset of letters is supported; unsupported text is rejected. The trajectories, pressure and timing are synthetic. This is not yet a complete or visually validated French cursive profile. The original raster tracer remains separate.

To inspect the study locally, install Pillow and NumPy, build the release library, and run:

```sh
PYTHONPATH=python python3 examples/preview.py InkCommons --output /tmp/inkcommons-cursive-study
```

This produces a PNG and an illustrative GIF. The renderer is not a recording and the GIF does not represent measured writing speed. See [the source notes](docs/french-cursive-references.md) and [profile design](docs/writing-profiles.md).
