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
