# InkCommons Cursive

An experimental [Sigma-Lognormal motion API](docs/sigma-lognormal.md) can
generate synthetic trajectories from explicit commands or approximate an
existing synthetic text layout. It does not replace the default layouts.

This experimental Rust crate generates French cursive pen paths from text. The Python wrapper loads a local shared library through ctypes. Each letter has a hand-authored sequence of Bézier curves. The layout engine connects adjacent letters, inserts pen lifts and returns to add marks. Time and pressure are synthetic.

## Try it locally

Build with Rust 1.82 or newer. Python 3.10+ needs NumPy for the wrapper and Pillow 9.2+ for previews.

```sh
cargo build --release
cargo test
export PYTHONPATH="$PWD/python"
python3 -m unittest discover -s tests
python3 examples/preview.py InkCommons --output /tmp/inkcommons
python3 examples/preview.py 'Il était une fois' --hand ecole --output /tmp/school
```

The script saves a PNG and an animated GIF. Use `--still` to skip the animation. The renderer samples elapsed time and interpolates the tip between points. GIF delays are rounded to 10 ms and the last frame holds for one second. Long previews use a lower frame rate.

## Handwriting fonts

[Build an installable TrueType font](docs/fonts.md) from any French hand with the optional `font` feature. The Rust writer supports native and WebAssembly clients.

## OpenType gesture study

The optional `opentype` feature uses HarfRust for glyph placement and the InkCommons pen for motion. Try the [offline comparison](docs/opentype.md) to type French text, compare lowercase forms, choose ornate capitals, toggle the `li` ligature and change when the pen adds marks. In Mixed mode, changing the seed gives a new combination of letterforms. Restore the seed to replay the same gestures. This experiment requires Rust 1.85+ and a font with an [ICgs gesture table](docs/icgs.md). The normal writing engine and Python interface are unchanged.

## Experimental writing systems

[Try 16 interactive examples](https://inkcommons.github.io/cursive/writing-systems/) or build the offline study below.

The default `multiscript` feature adds `layout_page` in Rust and a `flow` parameter to Python's `layout_text`. To keep the small French-only build, use `cargo build --release --no-default-features`. The French entry points keep their single-line contract.

```python
from inkcommons_cursive import layout_text

mixed = layout_text("مرحبا InkCommons 2026", seed=7)
vocalized = layout_text("مَرْحَبًا، كَيْفَ حَالُكَ؟ ١٢٣", seed=7)
columns = layout_text("12月3日\n「こんにちは。」\n日本InkCommons",
                      flow="vertical-rl", line_pitch=1.8, max_column_cells=8)
```

- `auto` chooses a horizontal base direction per line. `ltr` and `rtl` set it explicitly. Bidirectional levels position runs and preserve the direction of numbers. Points stay in writing order, including returns to add marks. Right-aligned lines can have negative x coordinates.
- `vertical-rl` and `vertical-lr` advance top to bottom. A newline moves the next column left or right by `line_pitch` (0.5 to 12 units). For supported characters the engine uses [Unicode vertical orientation](https://www.unicode.org/reports/tr50/) via `unicode-vo`. It keeps Han, kana and Hangul upright and turns horizontal words 90° clockwise after shaping, preserving joins and delayed marks. One or two consecutive ASCII digits share one horizontal cell (*tate-chu-yoko*). Longer numbers turn sideways.
- Vertical columns wrap only when you set `max_column_cells` to a positive integer in Python or `Some(n)` in Rust's `PageOptions`. The limit measures upright cell heights. Sideways words use their measured length and stay intact, even if a single word exceeds the limit. Wrapping does not implement Japanese line-breaking restrictions on punctuation.
- The limit is 128 Unicode scalars per page before normalization. The `letter` field indexes the first source scalar of a cluster. Apart from the Arabic marks and join controls and the Brahmic syllables below, clusters must compose to a single supported scalar. In Brahmic text each scalar keeps its own index. Unsupported content rejects the whole page. Both C page functions return `-4 - codepoint` for unsupported characters. `inkcommons_layout_page_v1` keeps its original `PageOptionsV1` layout. `inkcommons_layout_page_v2` accepts `PageOptionsV2`, which contains the v1 options followed by a `uint32_t max_column_cells` (zero disables wrapping).
- The Latin paths include additional accents and selected Vietnamese combinations. Greek, Russian and Hebrew use separate letterforms.
- Horizontal Arabic covers U+0621–U+064A, including tatweel, plus the Persian and Urdu letters `پ چ ژ گ ک ی ٹ ڈ ڑ ں ے ھ ہ`. Contextual forms follow [Unicode joining types](https://www.unicode.org/Public/17.0.0/ucd/ArabicShaping.txt). ZWJ requests a joining form and ZWNJ breaks the connection. Lam combines with `ا أ إ آ`. Arabic punctuation `، ؛ ؟` keeps its own orientation. Both `٠١٢٣٤٥٦٧٨٩` and `۰۱۲۳۴۵۶۷۸۹` run left to right.
- Each connected group starts with its right-to-left skeleton, followed by dots and other letter details, then harakat (U+064B–U+0652) and superscript alef (U+0670). Marks keep the base letter's index. Shadda sits closest to the letter under an upper vowel. Kasra stays below the body. This synthetic hand has no general mark collision avoidance, additional Quranic annotations, Arabic presentation forms or dedicated Nastaliq style. Syriac remains unsupported.
- The basic hiragana and katakana sets include small and voiced forms. In columns, small kana and `、。` sit toward the upper right, `「」『』（）ー` turn clockwise and `…` stacks three dots. Modern Hangul syllables use component strokes. Han coverage remains small. Halfwidth kana, general fullwidth Latin text, most other Japanese punctuation and traditional Mongolian shaping are outside this subset. The strokes are synthetic and have not been validated as teaching models.
- Devanagari (Hindi, Marathi, Nepali, Sanskrit), Bengali and Tamil are shaped as orthographic syllables: consonants joined by a virama, then a dependent vowel sign and marks. The pen writes the bodies of a word left to right, then the headline across the word, then the signs and marks above it. In Devanagari and Bengali, short i is placed before its cluster but written after it, with a curl reaching over the whole conjunct. Bengali e, ai, o and au start with the sign before the consonant.
- Devanagari half forms drop a rightmost stem and keep the central stem of `क` and `फ`. The u and uu signs attach to the side of ra in `रु` and `रू`. Initial ra becomes a reph written last, and final ra becomes a stroke on the stem (rakar). `क्ष` and `ज्ञ` have their own forms. Other conjuncts, including stacked ones such as `ट्ट` and `द्ध`, show an explicit virama. Bengali uses reph, ra-phala, ya-phala and `ক্ষ`, and an explicit hasanta elsewhere. Tamil always shows the pulli. ZWNJ after a virama forces an explicit virama.
- Tamil u and uu have consonant-specific forms for the 18 basic consonants, including `கு`, `கூ`, `மு` and `ரு`. The Grantha letters `ஜ ஷ ஸ ஹ` use a shared right-hand hook for each vowel length.
- These synthetic Brahmic letterforms and stroke orders have not been verified by native writers. Gurmukhi, Gujarati, Odia, Telugu, Kannada, Malayalam and Sinhala are rejected. In vertical flow, Brahmic words turn sideways like other horizontal words.

The study tests one phrase per language for the 20 languages in the reference catalog. Fifteen examples currently produce paths. Five exercise explicit rejection (Georgian, Amharic, Pali in Burmese script, Syriac and traditional Mongolian). The examples are synthetic. None of the photographs in the atlas is traced or distributed with the engine.

### Offline browser study

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --example writing_systems --target wasm32-unknown-unknown
python3 examples/writing_systems.py /tmp/writing-systems.html
```

Open the generated file locally to edit samples and replay the paths. The page embeds the compiled engine and makes no network requests.

## Choose a hand

Use `--hand` with `connected` (default), `everyday`, `anglaise`, `ronde`, `manuscript` or a [school model](docs/french-hands.md#school-models) such as `anglaise-1900`, `traditionnelle`, `eduscol-2013-a`, `eduscol-2013-b` or `ecole`. Rust callers can [customize individual traits](docs/french-hands.md#choose-and-customize) with `SchoolFeatures`. These [interpretations of different writing traditions](docs/french-hands.md) vary the letter paths, pen settings and directional ink weight. Use the same seed to compare them.

Écriture A and B approximate the 2013 DGESCO models. École approximates selected gestures described by Éduscol in 2020. All three use original InkCommons paths. The source names indicate the references used, without implying official approval.

Select [`ecole`](docs/french-school-study.md#ecole) with `hand="ecole"` in Python, `FrenchHand::Ecole` in Rust or hand ID 5 in the C functions that take a hand. This synthetic school hand lifts before round letters and x, uses open exits and waits until the end of each word for marks. The lift rule applies even with a custom pen or `lift_before_rounds=False`.

```sh
python3 examples/preview.py InkCommons --hand anglaise --output /tmp/anglaise
python3 examples/specimens.py --output /tmp/inkcommons-hands
python3 examples/specimens.py --school --output /tmp
```

Each specimen command produces an offline HTML player and a PNG comparison sheet. The school sheet uses the same scale for all five models. Use `--fonts` for the DejaVu font directory on other systems.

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

## Export labelled InkML

`export_inkml` writes a [profile v1](https://github.com/InkCommons/inkcommons-recognition/blob/main/docs/spec/inkml-profile.md) document from an existing layout. Pass the original text, points in playback order, hand name, seed and BCP 47 language tag. Use `und` when the language is unknown.

```rust
use inkcommons_cursive::{export_inkml, layout_french_hand, FrenchHand, FrenchStyle};

let text = "éitaxe";
let hand = FrenchHand::Ecole;
let points = layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
let xml = export_inkml(text, &points, hand.name(), 7, "fr").unwrap();
std::fs::write("sample.inkml", xml).unwrap();
```

Any layout returning `PenPoint` samples works, including `&gesture.points` from `layout_page`. In Python, rebuild the shared library and use the same settings for generation and export.

```python
from pathlib import Path
from inkcommons_cursive import export_inkml, layout_text

text = "éitaxe"
points = layout_text(text, seed=7, hand="ecole")
xml = export_inkml(text, points, hand="ecole", seed=7, language="fr")
Path("sample.inkml").write_bytes(xml.encode("utf-8"))
```

Each trace starts with the point that follows a pen lift and preserves X, Y, elapsed milliseconds (T) and pressure (F). The annotations include the exact transcription, engine name and version, hand, seed and language. The JSON profile records trace IDs and zero-based, half-open character and point ranges. Every run of samples with the same `letter` contributes a range to that scalar's `truthSpans` entry, including later accents, dots and crossbars. Spaces and other scalars without samples have no span. For example, a decomposed accent shares its base letter's index. Empty ink, out-of-bounds indices, non-finite samples, invalid XML characters and malformed language tags fail export.

The [offline study](#offline-browser-study) offers **Download InkML** with seed 7 and language `und`. In its WebAssembly API, call `export_inkml(0)` after layout or write a language tag to `input()` and pass its UTF-8 byte length. The return value is the byte count at `inkml()`, or zero on failure. Read from the current `memory.buffer` before the next export. The shared C and WebAssembly library also exposes `inkcommons_export_inkml_v1` for raw `PenPoint` arrays. Pass a null output to query the byte count, then supply a buffer of that size.

## Mathematical formulas

`layout_formula` writes a formula from its layout tree. Labels are the canonical LaTeX tokens of the [InkCommons maths vocabulary v1](https://github.com/InkCommons/inkcommons-recognition/blob/main/docs/spec/math-vocabulary.md): letters, digits, 14 lowercase and 4 capital Greek letters, operators, relations, delimiters, `\sum`, `\prod`, `\int`, `\lim` and named functions such as `\sin`. `formula_labels` lists all 118. Fractions and roots are tree nodes, not labels. `formula_forms` also accepts the variant Greek letters (`\varphi`, `\varepsilon`…), each written in its own form but labelled as its v1 letter (`formula_truth`), a few more Greek letters and the composition ring `\circ`; see [Greek letters](docs/greek-letters.md). `FormulaNode::Accent` writes a mark over or under a group after its letters: `\vec`, `\overrightarrow`, `\overleftarrow`, `\overline` and `\underline`, with `\wedge`, `\perp`, norm bars `\lVert`/`\rVert`, `\imath`, `\jmath`, `;`, `:` and `\ast` alongside. Logic, set and calculus symbols are written too: `\Rightarrow`, `\Leftarrow`, `\Leftrightarrow`, `\leftarrow`, `\leftrightarrow`, `\mapsto`, `\forall`, `\exists`, `\nexists`, `\neg`, `\vee`, `\in`, `\notin`, `\ni`, `\notni`, `\cup`, `\cap`, `\subset`, `\subseteq`, `\supset`, `\supseteq`, `\complement`, `\emptyset`, `\partial`, `\iint`, `\iiint`, `\arcsin`, `\arccos`, `\arctan`, `\sinh`, `\cosh`, `\tanh` and `\cot`. The usual synonyms (`\implies`, `\iff`, `\not\in`, `\lor`, `\varnothing`…) and Unicode characters read as these. The number sets ℕ ℤ 𝔻 ℚ ℝ ℂ (`\mathbb{R}`…), the marks `\bar`, `\hat`, `\tilde`, `\dot` and `\ddot`, `\setminus`, `\Colon`, `\nabla`, `\oint`, `\sec`, `\csc` and the negated relations (`\not\subset`, `\nleq`…) are written too; see [Number sets and marks](docs/number-sets.md); the formula editor's `\char"0391`… and `\Kappa` spellings read as the recogniser reads them, see [Greek letters](docs/greek-letters.md), which also describes the seeded habit of writing vector arrows last. `FormulaNode::Matrix` is a grid of cells, row by row; the LaTeX reader puts `\begin{pmatrix}`, `bmatrix` and `vmatrix` in their brackets, which stretch to it, so a column vector is written as on the board. These follow the vocabulary v2 draft and are not v1 labels, so synthetic training leaves them out for now.

```rust
use inkcommons_cursive::{layout_formula, FormulaNode, FormulaOptions};

// x^2 + 1 = 0
let formula = [
    FormulaNode::Symbol { label: "x".into(), sub: None, sup: Some(vec![FormulaNode::symbol("2")]) },
    FormulaNode::symbol("+"),
    FormulaNode::symbol("1"),
    FormulaNode::symbol("="),
    FormulaNode::symbol("0"),
];
let gesture = layout_formula(&formula, 7, &FormulaOptions::default()).unwrap();
assert_eq!(gesture.symbols.len(), 5);
```

The gesture keeps the playback rules above. `letter` is a symbol index in reading order: each node, then its root index or numerator, then its radicand or denominator, then its subscript, then its superscript. A fraction is a `-` symbol. A root is a `\sqrt` symbol. Every symbol starts with a pen lift, so each stroke belongs to one symbol. `edges` link symbols with the relations of symbol label graphs (`Right`, `Sup`, `Sub`, `Above`, `Below`, `Inside`). `\sum`, `\prod` and `\lim` take limits above and below. `\int` takes corner scripts. A root index is `Above` its sign.

With `Ductus::Seeded`, each symbol picks a stroke-order or shape variant from the seed and records it in `FormulaSymbol::variant`. A writer keeps one form per symbol throughout a formula, and repeated letters share one cursive shape. Examples are a two-arc or crossed `x`, an open or closed `4`, a fraction bar drawn before the numerator, and a root bar added after the radicand. `Ductus::Default` always uses variant 0. The writing order can therefore differ from the reading order. Letters, digits and function names use the selected hand's cursive. Capitals are plain, as maths and physics mostly write them, and stand about as tall as digits; set `ornate_capitals` for the ornate school forms. `\leq` and `\geq` are written as the slanted ⩽ and ⩾ of school maths, a bar parallel to the lower arm; `straight_leq`, a share from 0 to 1 (default 0), writes that share of formulas with the straight ≤ and ≥ instead, one form per formula, with the same labels. Relations such as `=` get a thick space on each side, operators and arrows a medium one. A unit form, `\mathrm{s}` for a Latin letter, `\mathrm{\mu}` or `\mathrm{\Omega}`, is labelled as its letter (`formula_truth`): a space separates the first unit of a run from its value, and its Latin letters are written upright and unjoined, in the print form of the hand (no lead-in, loops or exit stroke). Scripts and limits are scaled by `script_scale`. Delimiters stretch to the ink they enclose. Formulas over 512 symbols or 16 levels of nesting, an empty formula and unknown labels fail. An empty numerator, denominator, script, bound or radicand is an empty box: it takes the room of a small letter, nothing is written in it, and a fraction bar spans the other part. A formula being typed is therefore written as far as it goes.

### Formulas from LaTeX

`parse_formula_latex` reads LaTeX into a layout tree, and `layout_formula_latex` writes it in one call. It reads the canonical, space-separated LaTeX of the InkCommons maths recogniser (`x ^ { 2 } + \frac { a } { b }`) and the usual LaTeX of formula editors such as MathLive (`x^2+\frac{a}{b}`, `\dfrac`, `\sqrt[3]{x}`, `\left( … \right)`, `\mathrm{d}x`, `\operatorname{sin}`). Synonyms map to one label of the vocabulary: `\le` and `\leqslant` become `\leq`, `\ne` becomes `\neq`, and `\varepsilon` becomes `\epsilon`. That way, a formula keeps one form per symbol. Spacing commands, `\left`, `\right` and font commands are dropped, because the layout spaces symbols itself. One space is kept: `\,`, `\:`, `\;`, `\ ` or `~` after a number (a digit, with or without a power of ten) and before one-letter units that end the row or stop at a relation, side by side or joined by `/`, `.` or `\cdot`, each with an optional power, as in `t = 0{,}25\,\mathrm{s}`, `v = 25\,\mathrm{m}/\mathrm{s}` or `R = 70\,\Omega`. These letters become unit forms, so the canonical LaTeX stays `t = 0 , 2 5 s`. Without such a space, after a degree sign or in a row with an integral sign (`3\,dx`), letters stay variables: `2m + 3 = 0` and `p = \sqrt{2 m E_{c}}` are unchanged. `formula_latex` writes a tree back as canonical LaTeX, which is the form a round trip through recognition compares. A formula editor's empty slot, `\placeholder{}`, is read as an empty group. Errors (`LatexError`) give the byte offset of an unsupported command or a missing brace.

```rust
use inkcommons_cursive::{formula_latex, layout_formula_latex, parse_formula_latex, FormulaOptions};

let row = parse_formula_latex("x^2+1\\le 2").unwrap();
assert_eq!(formula_latex(&row), "x ^ { 2 } + 1 \\leq 2");
let gesture = layout_formula_latex("x^2+1\\le 2", 7, &FormulaOptions::default()).unwrap();
assert_eq!(gesture.symbols.len(), 6);
```

The `formula_web` example is a small WebAssembly bridge for browsers. It takes LaTeX, a seed, a hand and flags (seeded variants, ornate capitals). It returns six numbers per point (x, y, pressure, time, symbol and pen down), the canonical LaTeX and the symbol labels:

```sh
cargo build --release --example formula_web --no-default-features --target wasm32-unknown-unknown
```

## French text

Each call accepts a single line of up to 128 Unicode scalar values. All ten hands support the following characters.

- The full Latin alphabet in both cases, including `à â ä ç é è ê ë î ï ô ö ù û ü ÿ` and their capitals.
- The joined letters `œ Œ æ Æ`, each drawn as a single letter.
- Ordinary, non-breaking, narrow non-breaking and thin spaces.
- Printable ASCII, including digits and punctuation, plus French quotation marks, apostrophes, dashes, ellipses and symbols such as `€ ° ×`.
- Inline units and calculations with `² ³ ± ÷ ≤ ≥ ⩽ ⩾ µ`. For example, `3,2 ± 0,1 µm` and `a²+b²=c²` keep one source index per symbol.

Precomposed and decomposed French accents follow the same path. A decomposed letter uses the index of its base character. Unsupported characters, empty input and lines over the limit raise errors. Use the page API for multiline text.

## Parameters

The table lists defaults for the connected hand. All numeric values must be finite. Ranges include both endpoints.

| Pen option | Default | Range | Effect |
| --- | --- | --- | --- |
| `width` | 1 | 0.5–2 | Horizontal scale |
| `slant` | 0.18 | −0.5–0.5 | Rightward shear for positive values. Set to 0 for an upright base model |
| `variation` | 1 | 0–2 | Seeded variation of proportions, bridges, slant, baseline and curvature |
| `speed` | 1 | 0.1–5 | Playback speed including lifts |
| `word_spacing` | 0.48 | 0.1–2 | Space advance before horizontal scaling, counted between the ink of two words: ink that reaches past the end of a word or left of the start of the next one (an exit curl, the loop of a j, g or p) widens the advance by that much |
| `pressure_min`, `pressure_max` | 0.18, 0.92 | 0–1 | Bounds on simulated pressure, minimum ≤ maximum |

The default slant was previously 0. Use the same seed and model revision for repeatable output. Variation 0 removes the seed dependence. Use matching CLI flags such as `--word-spacing` and `--pressure-min`.

| French style | Default | CLI control |
| --- | --- | --- |
| `o_exit` | 0.84 body heights | `--o-exit` from 0.40 to 1.00 |
| `lift_before_rounds` | false | `--lift-before-rounds` starts a new stroke before a, c, d, g, o and q, including accented forms |
| `defer_marks` | true | `--immediate-marks` adds each dot, crossbar, accent or cedilla immediately and resumes at the previous exit |
| `accents` | inherit | `--accents` controls accents, diaereses and cedillas |
| `dots` | inherit | `--dots` controls the dots on lowercase i and j |
| `t_bars` | inherit | `--t-bars` controls lowercase t bars independently of direction |

Each category accepts `letter` (finish the letter immediately), `lift` (at the next natural break in the joined stroke) or `word` (at the end of the alphabetic sequence). Omitted values inherit `defer_marks`. When true, it selects `word` for `ecole` and `lift` for the other hands. When false, it selects `letter` for every hand. At a shared boundary the pen finishes the current letter first, then the joined stroke, then the word. Within each group it returns to the letters in writing order.

```python
style = FrenchStyle(accents="letter", dots="word", t_bars="lift")
points = layout_text("Équité et joli", style=style)
```

Rust callers can pass a `MarkSchedule` to `layout_french_with_marks` or set `PageOptions.marks` for Latin runs in `layout_page`. Both return a `Gesture` with ordered points and a range for each scheduled Latin stroke. The default schedule inherits `defer_marks`. In C, `inkcommons_layout_page_v1` uses the existing French style flags. Bits 2–3, 4–5 and 6–7 control accents, dots and t bars respectively (0 inherit, 1 letter, 2 lift, 3 word). Bits 8–9 still select ornate capitals.

See the [French school study](docs/french-school-study.md), [references](docs/french-cursive-references.md) and [profile design](docs/writing-profiles.md). The separate `trace_mask` / `trace_skeleton` functions compute an illustrative traversal of a raster skeleton. Text generation does not use this traversal.

## Writer style profiles

A `StyleProfile` changes how a hand is written without changing its letter forms. Pass it to `layout_french_styled` or `layout_school_styled`. `StyleProfile::NEUTRAL`, the default, draws every hand exactly as the functions without a profile do. Golden fingerprints of every hand in `tests/golden.rs` check this. The engine does not read profile files. A caller maps a graphometric profile's measures to these parameters, for example by fitting them until the engine's own ink measures like the profile.

| Global style | Neutral | Range | Effect |
| --- | --- | --- | --- |
| `size` | 1 | 0.25–4 | Scale of the whole output. Timing is kept, so speed in x-heights per second does not change |
| `ascender`, `descender` | 1, 1 | 0.4–2.5 | Stretch of the parts more than a quarter body above the body (ascenders, capitals, high marks) or below the baseline (descenders) |
| `letter_spacing` | 0 | −0.3–1 | Extra space after each letter, in body heights. Joins stretch to cross it |
| `baseline_angle` | 0 | −10–10 | Line angle in degrees, positive when it descends to the right |
| `jitter` | 1 each, word spacing 0 | 0–4, word spacing 0–0.5 | Separate scales of the seeded variation of height, width, baseline, lean, bow and join rhythm. Word spacing varies only when its scale is above 0, from a random stream of its own |
| `pause` | 1 | 0.1–5 | Factor on pen-up times |
| `bend_slowdown` | 1 | 0–3 | Factor on the slowdown in bends |
| `pressure_curve` | empty | 2–64 values, 0–10 | Pressure along each stroke's arc length. Divided by its mean, it multiplies the hand's pressure law |

`jitter.shape` (neutral 1, range 0–4) scales the variation of letter templates along their modes.

**Letter templates.** `StyleProfile::letters` maps a character to its allographs. Each `Allograph` has a frequency and its strokes in writing order. Each stroke is a `ShapeModel`: mean points at equal arc length, in body heights from the letter's left edge and the baseline, without slant, with up to eight principal `Mode`s. The engine picks an allograph by frequency, or the most frequent one when `variation` is 0. It moves the mean along each mode by a clamped normal coefficient scaled by the mode's standard deviation, `variation` and `jitter.shape`, then draws a smooth spline through the points. The strokes replace the hand's glyph only when their number matches it. The first stroke is the main stroke. The shortest of the remaining strokes become the glyph's marks, as many as it has (dots, bars, accents). The others become its extra strokes. Otherwise the hand's own glyph is kept, unless the allograph has `own_structure`. Such an allograph is drawn as the writer wrote it, even when its strokes differ from the hand's glyph, and also for symbols and characters the hand lacks. The first stroke takes the incoming join. The others follow in order, each after a lift. Short later strokes wholly above the body (dots, accents, bars) are marks, scheduled like the hand's. A one-stroke allograph in its own structure joins the next letter like any letter. With several strokes, the next letter joins on from the last body stroke when it ends low on the letter's right heading right, like a d's stem drawn after its bowl; otherwise the pen lifts after the letter. In every template, the later strokes keep their place on the first: each keeps its own change of shape but moves with the first stroke's point nearest to its mean start. Joins into a template follow the same rules as for the hand's letters. A template keeps the writer's width: the pen's `width` factor applies to the hand's letters only. A template letter is placed by its ink, not by where its stroke ends: the next letter starts after its rightmost ink, and at every height a template letter or the letter after one stays a little right of its neighbour's ink, except around the join where the two meet.

**Joins.** `StyleProfile::joins` maps a pair of letters, in writing order, to a `JoinStyle`:

- `p_connect`, from 0 to 1, is the share of the pair's boundaries written without a lift. Below 1 the pen lifts where the hand would join, drawn by seed. Without variation the pen lifts when the share is below one half. A profile cannot join letters that the hand writes apart.
- `exit_height` and `entry_height`, from −1 to 3 body heights, move the first letter's exit and the end of the second letter's incoming join.
- `curve` is an optional `ShapeModel` of the join from the exit at (0, 0) to the entry at (1, 0), y up, in chord lengths. It replaces the hand's connecting curve.

Pairs without a style keep the hand's joins.

The same seed and profile give the same output. An out-of-range profile returns `LayoutError::InvalidOptions`.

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
