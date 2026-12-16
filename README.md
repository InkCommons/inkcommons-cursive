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

### Style parameters

`CursiveOptions` configures this experimental generator independently from the writing profile. Defaults preserve the original behavior. Inputs must be finite and within these inclusive ranges:

| Parameter | Default | Range | Meaning |
| --- | ---: | ---: | --- |
| `width` | 1 | 0.5–2 | Horizontal scale |
| `slant` | 0 | -0.5–0.5 | Horizontal shear; positive values lean right |
| `variation` | 1 | 0–2 | Seeded variation in letter width, height and baseline |
| `speed` | 1 | 0.1–5 | Scales generated times, including pen-up pauses |
| `word_spacing` | 0.48 | 0.1–2 | Space advance in abstract units, before horizontal scaling |
| `pressure_min` / `pressure_max` | 0.18 / 0.92 | 0–1 | Bounds for synthetic pressure, minimum must not exceed maximum |

```python
from inkcommons_cursive import CursiveOptions, layout_text

style = CursiveOptions(slant=0.15, variation=0.8, speed=1.2,
                       pressure_min=0.1, pressure_max=0.9)
points = layout_text('InkCommons', seed=7, options=style)
```

The Rust equivalent is `layout_text_with_options(text, seed, &options)`. The older `layout_text(text, seed)` remains available with defaults. The seed makes variation reproducible; variation 0 removes the random per-letter variation. Preview flags have matching names, for example `--slant 0.15 --speed 1.2`. The GIF uses generated times, rounded to GIF frame precision.

These controls do not yet choose a writing tradition, change individual letter shapes, or make the study a convincing cursive hand. Pressure and timing are synthetic; the pen rendering does not model a physical nib. Only the currently implemented character subset is supported.

The [French school-cursive study](docs/french-school-study.md) records which recommendations are reflected in the current trajectories and which are not yet implemented.
