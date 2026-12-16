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

## OpenType gesture study

The optional `opentype` feature uses HarfRust for glyph placement and the InkCommons pen for motion. Try the [offline comparison](docs/opentype.md) to type French text, compare lowercase forms, choose ornate capitals, toggle the `li` ligature and change when the pen adds marks. In Mixed mode, changing the seed gives a new combination of letterforms. Restore the seed to replay the same gestures. This experiment requires Rust 1.85+ and a specially prepared font. The normal writing engine and Python interface are unchanged.

## Experimental writing systems

[Try 16 interactive examples](https://inkcommons.github.io/cursive/writing-systems/) or build the offline study below.

The default `multiscript` feature adds `layout_page` in Rust and a `flow` parameter to Python's `layout_text`. To keep the small French-only build, use `cargo build --release --no-default-features`. The French entry points keep their single-line contract.

```python
from inkcommons_cursive import layout_text

mixed = layout_text("مرحبا InkCommons 2026", seed=7)
columns = layout_text("日本\n山川", flow="vertical-rl", line_pitch=1.8)
```

- `auto` chooses a horizontal base direction per line. `ltr` and `rtl` set it explicitly. Bidirectional levels position runs and preserve the direction of numbers. Points stay in writing order, including returns to add marks. Right-aligned lines can have negative x coordinates.
- `vertical-rl` and `vertical-lr` lay out upright cells top to bottom. A newline advances left or right by `line_pitch` (0.5 to 12 units). Both modes use the same repertoire of cells. Traditional Mongolian requires its own shaping model.
- The limit is 128 Unicode scalars per page before normalization. The `letter` field indexes the first source scalar of a cluster. Clusters must compose to a single supported scalar, except in Brahmic scripts, where each scalar keeps its own index. Unsupported content rejects the whole page. The C entry point `inkcommons_layout_page_v1` accepts a `PageOptionsV1` and returns `-4 - codepoint` for unsupported characters.
- The Latin paths include additional accents and selected Vietnamese combinations. Greek, Russian and Hebrew use separate letterforms. Arabic has contextual connections, a lam-alef pair and delayed marks, with selected Persian and Urdu letters. Vocalization is outside this initial subset.
- The vertical repertoire is small for Han and hiragana. Modern Hangul syllables are composed from component strokes. Tests check that each block produces ink. They do not establish native handwriting quality or correct stroke order for each form.

- Devanagari (Hindi, Marathi, Nepali, Sanskrit), Bengali and Tamil are shaped as orthographic syllables: consonants joined by a virama, then a dependent vowel sign and marks. The pen writes the bodies of a word left to right, then the headline across the word, then the signs and marks above it. In Devanagari and Bengali, short i is placed before its cluster but written after it, with a curl reaching over the whole conjunct. Bengali e, ai, o and au start with the sign before the consonant.
- Devanagari half forms drop a rightmost stem and keep the central stem of `क` and `फ`. The u and uu signs attach to the side of ra in `रु` and `रू`. Initial ra becomes a reph written last, and final ra becomes a stroke on the stem (rakar). `क्ष` and `ज्ञ` have their own forms. Other conjuncts, including stacked ones such as `ट्ट` and `द्ध`, show an explicit virama. Bengali uses reph, ra-phala, ya-phala and `ক্ষ`, and an explicit hasanta elsewhere. Tamil always shows the pulli. ZWNJ after a virama forces an explicit virama.
- Tamil u and uu have consonant-specific forms for the 18 basic consonants, including `கு`, `கூ`, `மு` and `ரு`. The Grantha letters `ஜ ஷ ஸ ஹ` use a shared right-hand hook for each vowel length.
- These synthetic Brahmic letterforms and stroke orders have not been verified by native writers. Gurmukhi, Gujarati, Odia, Telugu, Kannada, Malayalam and Sinhala are rejected. Vertical flow does not accept Brahmic text.

The study tests one phrase per language for the 20 languages in the reference catalog. Fifteen examples currently produce paths. Five exercise explicit rejection (Georgian, Amharic, Pali in Burmese script, Syriac and traditional Mongolian). The examples are synthetic. None of the photographs in the atlas is traced or distributed with the engine.

### Offline browser study

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --example writing_systems --target wasm32-unknown-unknown
python3 examples/writing_systems.py /tmp/writing-systems.html
```

Open the generated file locally to edit samples and replay the paths. The page embeds the compiled engine and makes no network requests.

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

Precomposed and decomposed French accents follow the same path. A decomposed letter uses the index of its base character. Unsupported characters, empty input and lines over the limit raise errors. Use the page API for multiline text.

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

## Right- and left-handed gestures

Choose a writer independently of the five historical styles. The default keeps the original stroke order. The left-handed example crosses a lowercase **t** from right to left. Either writer can use either direction. Capital letters, accents, slant and the left-to-right progression of the word stay unchanged.

```python
from inkcommons_cursive import layout_text, Writer

writer = Writer(handedness="left", position="below", crossbar="rtl",
                paper_rotation=15, pen_angle=5)
points = layout_text("Cette petite lettre", hand="anglaise", writer=writer)
```

```sh
python3 examples/preview.py 'Cette petite lettre' --handedness left --position below \
  --paper-rotation 15 --pen-angle 5 --crossbar rtl --output /tmp/left
```

Rust callers can pass a `Writer` to `layout_french_writer`. Rebuild the library for Python's optional `writer` argument, which uses the v3 ABI. Calls without this argument still use v2.

| Setting | Values | How it affects the simulation |
| --- | --- | --- |
| `handedness` | `right`, `left` | Side of the animated grip and automatic t-bar direction |
| `position` | `below`, `beside`, `above` | Grip relative to the line and directional ink weight |
| `crossbar` | `auto`, `ltr`, `rtl` | The automatic examples use rightward and leftward t bars respectively |
| `paper_rotation` | −90° to 90° | Clockwise paper rotation on the desk |
| `pen_angle` | −180° to 180° | Additional clockwise pen rotation relative to the posture |

The view follows the paper. Rotating both pen and paper equally leaves the stroke unchanged. Moving the grip from below the line to beside or above it rotates the pressure model by 45° or 90° in opposite directions for the two hands. These angles are illustrative design choices. Reversing the bar changes the pen travel between strokes, so a replay can have a slightly different duration. The model makes no assumption that one hand writes faster or presses harder.

The examples illustrate the range of stroke directions discussed in [Šunjić et al. (2024)](https://pubmed.ncbi.nlm.nih.gov/39049773/) and [the study of writing posture](https://pubmed.ncbi.nlm.nih.gov/15513226/). They cannot identify a writer's dominant hand.

## Cross-script research

Explore the [handwriting atlas](https://inkcommons.github.io/cursive/atlas/), [reference files](docs/references/README.md) and [layout study](docs/writing-profiles.md#first-cross-script-study). The study compares horizontal and vertical handwriting. Support for generating the additional scripts remains future work.

### Ornate capitals

Set `FrenchStyle.ornate_capitals` to `OrnateCapitals::Sentence` (default), `Word`, `Always` or `Never`. The [French school study](docs/french-school-study.md#ornate-capitals) describes the forms and the punctuation heuristic. For fragmented input, carry `CapitalContext` across soft wraps and word runs with `context.after(character)` and pass it in `FrenchStyle.capital_context`.

In Python, use `layout_text("ChatGPT répond à Alice. André écrit.", style=FrenchStyle(ornate_capitals="sentence"))`. Valid values are `sentence`, `word`, `always` and `never`. Only the initial C and the A of André are ornate in this example. The spelling and source indices stay intact.
