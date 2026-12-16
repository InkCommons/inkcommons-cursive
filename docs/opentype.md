# From glyphs to gestures

Can a ligature preserve individual pen movements? Try **lit** and change one control at a time.

| Ligature | Marks | Glyphs | Pen strokes |
| --- | --- | --- | --- |
| On | After the word | li, t | body, dot, bar |
| Off | After the word | l, i, t | body, dot, bar |
| On | After each letter | li, t | body through i, dot, body of t, bar |

[HarfRust](https://github.com/harfbuzz/harfrust) performs OpenType layout. The [archived RustyBuzz project](https://github.com/harfbuzz/rustybuzz#readme) recommends it. The locked build uses HarfRust 0.16.2 and read-fonts 0.47.0. No system HarfBuzz library is required by the Rust code.

The font contains ordinary outlines, a GSUB ligature and a GPOS pair adjustment before a space following t. Its experimental `ICgs` table associates pen paths with components inside each glyph. InkCommons places those paths at the shaped origins and joins coincident endpoints. It schedules secondary strokes and computes pressure and time with the existing pen model. The same geometry can therefore produce distinct writing sequences. These are simulated samples. Preserve recorded input separately, for example in [InkML](https://www.w3.org/TR/InkML/).

## Run locally

Use Rust 1.85 or newer. The test font is included. Only the packaging step requires Python 3.

```sh
cargo test --locked --features opentype --test opentype
rustup target add wasm32-unknown-unknown
cargo build --locked --release --no-default-features --features opentype \
  --target wasm32-unknown-unknown --example gesture_study
python3 examples/opentype/package.py
```

Open `target/gesture/inkcommons-harfrust.html` in a browser with WebAssembly enabled. All assets are embedded. The left panel draws the font's outlines with the browser at HarfRust's cluster origins and labels each cluster with its glyph ID. The right panel follows the timestamped samples. Use the slider to inspect pen lifts. The bridge loads only the fixture. The build targets WebAssembly without enabling execution of font-supplied code.

## Rust API

```rust
use inkcommons_cursive::opentype::{GestureFont, Settings};

let font = GestureFont::new(include_bytes!("tests/fixtures/ink-study.ttf")).unwrap();
let run = font.layout("lit", Settings::default()).unwrap();
assert_eq!(run.glyphs.len(), 2);
assert_eq!(run.points.iter().filter(|p| p.pen_down == 0).count(), 3);
```

Reuse the parsed font between runs. Cluster and letter indices count Unicode scalars. Positions in `glyphs` use font units. Pen coordinates use em units with positive y down. Changing speed, crossbar direction or mark timing leaves the glyph plan unchanged.

## Scope of ICgs version 1

This is a local [custom OpenType table](https://learn.microsoft.com/en-us/typography/opentype/spec/otff#font-tables). The tag and layout are experimental. A conventional font alone cannot tell us when its designer would lift a pen. Even [animated SVG glyphs](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) need an explicit mapping to recover letter-level movement from an animation.

All fields are big-endian and packed without internal padding.

- The header contains the version (u16, 1), record count (u16, 1–512).
- Each record contains a unique nonzero glyph ID (u16), component count (u16, 1–8), then the components in source order.
- Each component contains a source scalar (u32), body point count (u16, 2–1024), mark count (u16, 0–4), body polyline, then one pair of endpoints per mark. Space has zero points and zero marks.
- Each point stores signed x and y (i16 each) relative to the glyph origin, positive y up, bounded to two em on each axis.

Use trusted, single-face fonts up to 4 MiB. Subsetting or renumbering glyphs requires regenerating the table. The reader rejects missing tables, invalid records, unsupported text and mismatches between shaped clusters and source components. It never silently skips an unsupported character. The caller can keep using ordinary text on error.

Only horizontal, left-to-right runs of up to 128 scalars with contiguous clusters are in scope. The fixture covers space and **e i l r t u m é** with precomposed é. It uses medial joins, fixed geometry and a single shape per character apart from the ligature. Reordering, arbitrary combining marks, variable fonts, right-to-left and vertical writing need separate designs. This feature is independent of the existing multiscript engine.

## Reproduce the fixture and comparison

The font is generated from this repository's French curves. The following Linux example uses Python 3.12+ with a virtual environment. For other platforms adjust the library path. The Python wrapper generates the reference geometry from the existing engine. The comparison also needs Node.js.

```sh
python3 -m venv target/gesture/venv
. target/gesture/venv/bin/activate
python -m pip install fonttools==4.69.1 shapely==2.2.0 numpy==2.5.5 uharfbuzz==0.57.0
cargo build --locked
PYTHONPATH=python INKCOMMONS_CURSIVE_LIBRARY="$PWD/target/debug/libinkcommons_cursive.so" \
  python examples/opentype/build_font.py
# Rebuild the Wasm example above after changing the fixture.
python examples/opentype/compare.py
```

The check compares glyph IDs, scalar cluster indices and horizontal advances from HarfBuzz via uharfbuzz and the compiled HarfRust example. It covers every nonblank string of length 1–3 from the fixture, plus five longer samples, with ligatures enabled and disabled. This checks 1,642 cases on one font. Stroke order, speed, pressure, malformed tables and unsupported input have separate Rust tests.
