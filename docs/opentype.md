# From glyphs to gestures

Can a ligature preserve individual pen movements? Try **lit** and change one control at a time.

| Ligature | Marks | Glyphs | Pen strokes |
| --- | --- | --- | --- |
| On | After the word | li, t | body, dot, bar |
| Off | After the word | l, i, t | body, dot, bar |
| On | After each letter | li, t | body through i, dot, body of t, bar |

[HarfRust](https://github.com/harfbuzz/harfrust) performs OpenType layout. The [archived RustyBuzz project](https://github.com/harfbuzz/rustybuzz#readme) recommends it. The locked build uses HarfRust 0.16.2 and read-fonts 0.47.0. No system HarfBuzz library is required by the Rust code.

The font contains ordinary outlines. GSUB selects the li ligature, high entries after o, b, v and w, and initial forms for round letters. The ss01 stylistic set supplies ornate capitals. InkCommons selects it for existing uppercase letters at sentence starts by default. Choose word starts, always or never to compare. GPOS adjusts spacing after t before a space or a capital. Its experimental `ICgs` table associates pen paths with components inside each glyph. InkCommons places those paths at the shaped origins and joins coincident endpoints. It schedules secondary strokes and computes pressure and time with the existing pen model. The same geometry can therefore produce distinct writing sequences. These are simulated samples. Preserve recorded input separately, for example in [InkML](https://www.w3.org/TR/InkML/).

## Run locally

Use Rust 1.85 or newer. The test font is included. Only the packaging step requires Python 3.

```sh
cargo test --locked --features opentype --test opentype
rustup target add wasm32-unknown-unknown
cargo build --locked --release --no-default-features --features opentype \
  --target wasm32-unknown-unknown --example gesture_study
python3 examples/opentype/package.py
```

Open `target/gesture/inkcommons-harfrust.html` in a browser with WebAssembly enabled. All assets are embedded. Type a single line or choose a sample. The upper panel draws the outlines at HarfRust's cluster origins and labels each cluster with its glyph ID. The lower panel follows the timestamped samples. Both panels keep their scale while typing and scroll together. The browser uses private cmap aliases starting at U+E001 to display selected glyphs with contextual substitutions disabled. These aliases are specific to the study and are rejected as source text.

Try **InkCommons** to see how the initial I connects to n. Compare **ChatGPT répond.** under the sentence and always settings. Try **À Noël, Léa écrit.** for accents and **2 lauréats, 2 500 €** for multiple-stroke symbols. Use the slider to inspect pen lifts. The bridge loads only the fixture. The build targets WebAssembly without enabling execution of font-supplied code.

## Comparing letterforms

Try **mille millimètres**. Watch the two loops in **ll**, the spacing of the arches in **m**, and the height of the dots. The style controls update the entire sample immediately. Press **Replay** to watch the movement.

| Setting | Lowercase drawing |
| --- | --- |
| Regular | The original connected hand. This is the Rust default. |
| Compact | Narrower arches derived from the manuscript hand, with extra slant. |
| Open | Wider shoulders derived from the everyday hand and a small loop at the exit of o. |
| Mixed | A repeatable choice among the three forms for each lowercase letter. This is the study page default. |

The font supplies 104 lowercase alternates in each of two OpenType stylistic sets, `ss02` for Compact and `ss03` for Open. The substitutions run after the high joins, initial rounds and ligature lookup. Both sets retain looped ascenders. Each glyph has matching contours and motion data generated from the same pen paths. Capitals, punctuation, digits and spaces have independent rules.

Mixed mode uses the seed and the position after composing French accents. Adjacent repeated lowercase letters take different forms. The two letters in **li** share a style so the loop of **l** stays put when **i** completes the ligature. Appending letters preserves the previous choices. Inserting earlier in the text may change subsequent choices. Select **New mix** for another sample or enter a previous seed to reproduce it with the same font and settings. The seed controls a finite selection of forms. Pressure and timing are computed from the resulting paths.

## Rust API

```rust
use inkcommons_cursive::opentype::{GestureFont, LetterForms, Settings};

let font = GestureFont::new(include_bytes!("tests/fixtures/ink-study.ttf")).unwrap();
let settings = Settings {
    letter_forms: LetterForms::Mixed { seed: 1 },
    ..Settings::default()
};
let run = font.layout("lit", settings).unwrap();
assert_eq!(run.glyphs.len(), 2);
assert_eq!(run.points.iter().filter(|p| p.pen_down == 0).count(), 3);
```

Reuse the parsed font between runs. Cluster and letter indices count Unicode scalars. Positions in `glyphs` use font units. Pen coordinates use em units with positive y down. Changing speed, crossbar direction or mark timing leaves the glyph plan unchanged.

## Author and version metadata

Generated fonts identify their author in the OpenType `name`, `head` and `OS/2` tables. By default these records are fixed, so the same settings give the same bytes. `FontParams::metadata` (a `FontMetadata`) sets them for a derived font. Every field is optional. Leaving all of them empty reproduces the historical output byte for byte.

| Field and query key | Table and record | Rules |
| --- | --- | --- |
| `copyright` | name ID 0 | 1–512 printable characters on one line. Appended to the base notice by default |
| `copyright_mode` | name ID 0 | `append` (default) or `replace` |
| `manufacturer` | name ID 8 | 1–128 printable characters |
| `designer` | name ID 9 | 1–128 printable characters |
| `description` | name ID 10 | 1–2,048 characters. Line breaks and tabs allowed |
| `vendor_url`, `designer_url` | name IDs 11 and 12 | `https://` or `http://`, no spaces, up to 512 characters |
| `license`, `license_url` | name IDs 13 and 14 | Overrides. Only with `copyright_mode=replace` |
| `vendor_id` | OS/2 `achVendID`, name ID 3 | 1–4 ASCII letters or digits, padded with spaces. Default `INKC` |
| `version` | `head.fontRevision`, name IDs 3 and 5 | `major.minor` digits such as `1.002`, below 32768. Default `1.000` |
| `version_label` | name ID 5 | Text after `Version 1.002; ` |
| `unique_id` | name ID 3 | Prefix before `;<PostScript name>`. Default `<version>;<vendor_id>` |
| `created`, `modified` | `head` | Unix seconds, `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SSZ` in UTC, years 1904–9999. `modified` defaults to `created`. Default 2024-05-31T11:33:20Z |

The family, style, full and PostScript names (IDs 1, 2, 4 and 6) still come from `family` and `style`. The PostScript name keeps its rule: ASCII letters and digits of the full name, at most 63, otherwise `InkCommonsRegular`. All records use the Windows Unicode BMP encoding, US English.

```rust
use inkcommons_cursive::font::{build, parse_date, FontMetadata, FontParams};

let mut params = FontParams::preset("ecole").unwrap();
params.family = "Ada Notes".into();
params.metadata = FontMetadata {
    designer: Some("Ada Example".into()),
    copyright: Some("Copyright (c) 2027 Ada Example".into()),
    vendor_id: Some("ADAX".into()),
    version: Some("1.002".into()),
    created: Some(parse_date("2027-01-02").unwrap()),
    ..Default::default()
};
let bytes = build(&params).unwrap();
```

The same keys work in every entry point:

- **Settings query:** `v=1&preset=ecole&designer=Ada+Example&vendor_id=ADAX`. `to_query` writes only the keys that differ from the default, so existing links are unchanged. An empty value clears a field.
- **Command line:** `make_font --preset ecole --designer "Ada Example" --version 1.002 --created 2027-01-02`. When `SOURCE_DATE_EPOCH` is set, it supplies `created` unless a flag overrides it.
- **Python:** `build_font("ecole", family="Ada Notes", metadata={"designer": "Ada Example"})` with a library built with `--features font`. It calls the C functions `inkcommons_font_build_v1` and `inkcommons_font_take_v1`.
- **WebAssembly:** the font generator page passes the same query to `FontParams::from_query`.

### Copyright notice

The outlines come from the InkCommons engine. The base notice, `Copyright (c) 2026 Sébastien Celles`, therefore stays in name ID 0 by default and the provided notice follows it: `Copyright (c) 2026 Sébastien Celles; Copyright (c) 2027 Ada Example`. A font made with this engine is a Modified Version under the [SIL Open Font License 1.1](../src/font/OFL.txt). Section 2 requires each copy to keep the copyright notice and the license. Section 5 requires derived fonts to remain under the OFL. The licence records therefore stay unless the notice is replaced.

`copyright_mode=replace` writes only the provided notice and allows `license` and `license_url`. Use it only as the copyright holder of the base design, or for a font built entirely from your own outlines. Do not use it to remove the notice from a derived font. The engine cannot check who is building the font. This is a policy for the caller.

Choose a `vendor_id` registered to you, or leave the default. Vendor IDs are listed in a public registry kept by the OpenType specification maintainers.

## Scope of ICgs versions 1 and 2

This is a local [custom OpenType table](https://learn.microsoft.com/en-us/typography/opentype/spec/otff#font-tables). The tag and layout are experimental. A conventional font alone cannot tell us when its designer would lift a pen. Even [animated SVG glyphs](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) need an explicit mapping to recover letter-level movement from an animation.

The binary layout, its meaning and the checks performed by the reader are specified in [ICgs: a gesture table for OpenType fonts](icgs.md). In short, each record associates a glyph ID with one component per source character: a body stroke, up to seven extra strokes in version 2, and up to four mark segments, in font units relative to the glyph origin.

Use trusted, single-face fonts up to 4 MiB. Subsetting or renumbering glyphs requires regenerating the table. The reader rejects missing tables, invalid records, unsupported text and mismatches between shaped clusters and source components. It never silently skips an unsupported character. The caller can keep using ordinary text on error.

Only horizontal, left-to-right runs of up to 128 scalars with contiguous clusters are in scope. The version 2 fixture has 155 input characters, including the French alphabet, œ and æ, digits, common punctuation, the euro sign and four spaces. French decomposed accents supported by the native planner are composed before shaping while retaining the original base index. Most letters use the native hand's medial paths with fixed geometry, two standardized exit heights and no separate terminal flourish. The prototype does not aim for exact parity with the native French planner. Reordering, arbitrary combining marks, variable fonts, right-to-left and vertical writing need separate designs. This feature is independent of the existing multiscript engine.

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

The check compares glyph IDs, scalar cluster indices and horizontal advances from HarfBuzz via uharfbuzz and the compiled HarfRust example. It covers 11,482 shaping cases on this font. Each fixed style runs the original short corpus, all 155 input characters followed by l, every pair of the 44 lowercase letters, and 13 samples with two ligature settings and four capital settings. A separate mixed run checks explicit feature ranges for **InkCommons** with seed 1. Stroke order, speed, pressure, malformed tables and unsupported input have separate Rust tests.

With Playwright and its Chromium executable available, run `node examples/opentype/check.cjs` after packaging. This opens the local HTML file, tests typing, playback, settings, unsupported text and narrow screens, checks for network requests and saves screenshots under `target/gesture/`.
