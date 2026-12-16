# InkCommons Cursive

This experimental Rust crate generates French cursive pen paths from text. The Python wrapper loads a local shared library through ctypes. Each letter has a hand-authored sequence of Bézier curves. The layout engine connects adjacent letters, inserts pen lifts and returns to add marks. Time and pressure are synthetic.

## Try it locally

Build with Rust 1.82 or newer. Python 3.10+ needs NumPy for the wrapper and Pillow 9.2+ for previews.

```sh
cargo build --release
cargo test
export PYTHONPATH="$PWD/python"
python3 -m unittest discover -s tests
python3 examples/preview.py InkCommons --output /tmp/inkcommons
python3 examples/preview.py 'Il était une fois' --slant 0.04 --variation 0.5 \
  --lift-before-rounds --immediate-marks --output /tmp/school
```

The script saves a PNG and an animated GIF. Use `--still` to skip the animation. The renderer samples elapsed time and interpolates the tip between points. GIF delays are rounded to 10 ms and the last frame holds for one second. Long previews use a lower frame rate.

## Choose a hand

Use `--hand everyday`, `connected` (default), `anglaise`, `ronde` or `manuscript`. These [interpretations of different writing traditions](docs/french-hands.md) vary the letter paths, pen settings and directional ink weight. Use the same seed to compare them.

```sh
python3 examples/preview.py InkCommons --hand anglaise --output /tmp/anglaise
python3 examples/specimens.py --output /tmp/five-hands
```

The second command produces an offline HTML player and a PNG comparison sheet. Use `--fonts` for the DejaVu font directory on other systems.

```python
from inkcommons_cursive import hand_pen, layout_text

pen = hand_pen('ronde')
pen.speed = 1.15
points = layout_text('La plume', seed=7, options=pen, hand='ronde')
```

Omit `options` to use the selected hand's recommended settings. A supplied options object replaces the full pen preset. In Rust, use `layout_french_hand(text, seed, &hand.pen(), &FrenchStyle::default(), hand)` with a `FrenchHand` variant.

## Generate a gesture

```python
from inkcommons_cursive import CursiveOptions, FrenchStyle, layout_text
from inkcommons_cursive.render import masks

pen = CursiveOptions(slant=0.18, variation=1, speed=1)
style = FrenchStyle(o_exit=0.84, lift_before_rounds=False, defer_marks=True)
points = layout_text('InkCommons', seed=7, options=pen, style=style)
end = points[-1].time_ms
frames = masks(points, (end * i / 120 for i in range(121)))
```

`masks` yields grayscale Pillow images with white ink on black, suitable for compositing. The original Rust entry points are `layout_text`, `layout_text_with_options` and `layout_french`. Existing C layout functions retain their ABI and use the connected hand. Rebuild before using the updated Python wrapper, which calls `inkcommons_hand_pen` and `inkcommons_layout_french_v2`. Set `INKCOMMONS_CURSIVE_LIBRARY` to load a different compatible build.

Use the returned order for playback. The y axis points down. A point with `pen_down == 0` starts a new path at its own position. Never connect it to the preceding position. `letter` is the zero-based character index in the input, including spaces. It can decrease when the pen returns to dot an earlier letter. Follow `time_ms` and keep the original sequence.

## French text

Each call accepts a single line of up to 128 Unicode scalar values. All five hands support the following characters.

- The full Latin alphabet in both cases, including `à â ä ç é è ê ë î ï ô ö ù û ü ÿ` and their capitals.
- The joined letters `œ Œ æ Æ`, each drawn as a single letter.
- Ordinary, non-breaking, narrow non-breaking and thin spaces.
- Printable ASCII, including digits and punctuation, plus French quotation marks, apostrophes, dashes, ellipses and symbols such as `€ ° ×`.

Precomposed and decomposed French accents follow the same path. A decomposed letter uses the index of its base character. Unsupported characters, empty input and lines over the limit raise errors. Split paragraphs into lines before calling the layout engine.

## Parameters

The table lists defaults for the connected hand. All numeric values must be finite. Ranges include both endpoints.

| Pen option | Default | Range | Effect |
| --- | --- | --- | --- |
| `width` | 1 | 0.5–2 | Horizontal scale |
| `slant` | 0.18 | −0.5–0.5 | Rightward shear for positive values. Set to 0 for an upright base model |
| `variation` | 1 | 0–2 | Seeded variation of proportions, bridges, slant, baseline and curvature |
| `speed` | 1 | 0.1–5 | Playback speed including lifts |
| `word_spacing` | 0.48 | 0.1–2 | Space advance before horizontal scaling |
| `pressure_min`, `pressure_max` | 0.18, 0.92 | 0–1 | Bounds on simulated pressure, minimum ≤ maximum |

The default slant was previously 0. Use the same seed and model revision for repeatable output. Variation 0 removes the seed dependence. Use matching CLI flags such as `--word-spacing` and `--pressure-min`.

| French style | Default | CLI control |
| --- | --- | --- |
| `o_exit` | 0.84 body heights | `--o-exit` from 0.40 to 1.00 |
| `lift_before_rounds` | false | `--lift-before-rounds` starts a new stroke before a, c, d, g, o and q, including accented forms |
| `defer_marks` | true | `--immediate-marks` adds each dot, crossbar, accent or cedilla immediately and resumes at the previous exit |

See the [French school study](docs/french-school-study.md), [references](docs/french-cursive-references.md) and [profile design](docs/writing-profiles.md). The separate `trace_mask` / `trace_skeleton` functions compute an illustrative traversal of a raster skeleton. Text generation does not use this traversal.
