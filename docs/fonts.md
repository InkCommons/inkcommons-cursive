# Make a handwriting font

Use Rust 1.88+ with the optional `font` feature. The writer works in memory on native systems and `wasm32-unknown-unknown`. The output is a static TrueType font with 2,048 units per em. Generation needs no Python, external fonts or network service.

```sh
cargo run --locked --release --features font --example make_font -- \
  --preset ecole --capitals word --out ecole.ttf --slant 0.1 --family "My notebook"
cargo test --locked --release --features font,opentype --test font
cargo build --locked --release --no-default-features --features font --target wasm32-unknown-unknown
```

```rust
use inkcommons_cursive::font::{build, FontParams};

let mut params = FontParams::preset("anglaise").unwrap();
params.weight = 0.028;
let bytes = build(&params).unwrap();
assert_eq!(FontParams::from_query(&params.to_query()).unwrap(), params);
```

## Starting points

The ten hands are `connected`, `everyday`, `anglaise`, `ronde`, `manuscript`, `ecole`, `anglaise-1900`, `traditionnelle`, `eduscol-2013-a` and `eduscol-2013-b`. The last five start with school features enabled. The school aliases `marelle`, `seyes`, `ecriture-a` and `ecriture-b` start from École, Traditionnelle, Écriture A and Écriture B respectively. They are synthetic interpretations. The four stylistic presets `light`, `bold`, `compact` and `wide` edit Connected's stroke weight or horizontal scale.

Four ruled École presets pair the same lowercase body with two loop heights and two capital styles.
Use `ecole-lined` or `ecole-compact` for ornate initials, and `ecole-block` or `ecole-block-compact` for detached block capitals.
Compact changes the vertical proportions. The separate `compact` preset adjusts the horizontal scale of Connected.
Ruling is a layout guide. Font files contain letter outlines and no background grid.

## Settings

Pass `v=1&preset=ecole&slant=0.1&family=My+Notebook` to `from_query`. The preset initializes all settings. Overrides follow in order. The CLI accepts the same keys with double dashes and either underscores or hyphens. Use `true` or `false` for switches.

| Keys | Meaning |
| --- | --- |
| hand, school_forms | Base French hand and independent school overrides |
| lead_in, no_lead_in_before, no_join_after | ecole (half height for m, n, p, v, w and z), baseline, mid or none. The web codec accepts the empty group, acdg, acdgoxqœæ, fgjy, gjy, j, q or fgjqy for either exception list. |
| mid_height_joins, eyelets, upper_loops, broken_upper_loops, lower_loops, lower_hook | School stroke construction |
| e_form, r_form, s_form, z_form | looped/broken, cursive/script, closed/drop/open/script, looped/script |
| lift_before_rounds, marks_after_word, join_capitals, print_capitals | School lifts, timing and capitals |
| ruling, upper_height, lower_depth, t_height, d_height | Enable ruling before changing dimensions. Heights 1–5, depth 0.25–4 in x-heights |
| pressure_model, pressure_min, pressure_max | School recommendation monoline, light or pointed. Explicit pressure range 0–1 overrides recommended limits. Use equal limits for monoline. |
| slant, width, letter_width | Pen shear −0.5–0.5 (also the school slant), native width 0.5–2 and final horizontal scale 0.6–1.5 |
| weight, nib_angle, contrast | Width at medium pressure 0.008–0.09 em, clockwise nib rotation ±180 degrees and width response 0–1 |
| variation, seed, speed | Variation 0–2, unsigned 32-bit seed, speed 0.1–5 |
| word_spacing, letter_spacing, join_height | Space 0.1–2 em, tracking −0.04–0.3 em and high join 0.4–1 x-heights. Leave tracking at zero for continuous ink. |
| x_height, ascender, descender | Body ratio 0.22–0.52, line ascent 0.6–2.6 and positive depth 0.2–2.2 em. Allow extra room for tall loops and accented capitals. |
| capitals | Default uppercase forms in the font, one of `ornate`, `plain` or `word` |
| ligatures, ornate, alternates, kerning, gestures | Include optional OpenType lookups and experimental gesture data |
| family, style | Printable names of 1–48 characters each |
| copyright, copyright_mode, designer, designer_url, manufacturer, vendor_url, vendor_id, version, version_label, description, license, license_url, unique_id, created, modified | Optional author, version, licence and date records. See [Author and version metadata](opentype.md#author-and-version-metadata). Omitted from `to_query` when unset |

## How the outlines join

The planner draws an isolated letter or probes it between neighbours. A preceding l or o supplies the incoming tangent. A following l reveals the outgoing anchor. The writer eases endpoints onto shared low, high or mid-height anchors. It simplifies the sampled centerline with a pressure tolerance, expands round caps and joins with i_overlay, unions all strokes, reverses winding for TrueType and fits quadratic segments between adjacent edge midpoints. The Ronde pressure law responds to both sides of the nib. Anglaise emphasizes downstrokes. Kurbo paths feed write-fonts.

The cmap covers the 155 French study characters including precomposed accents, digits, punctuation, currency and four spaces. Each lowercase default starts after a lift and ends a word. Enable contextual alternates (`calt`) for medial forms and incoming joins. The previous glyph's exit selects the next entry, including after substitutions. École restarts round letters. Écriture B stops after g, j and y and restarts before f, which then joins from its bar. Fixed classes approximate the engine's per-neighbour tangents and overlap before bowls. Wider tracking can separate strokes. Extreme combinations may collide. Unsupported scripts and arbitrary combining marks need a fallback.

Capitals default to ornate except for the two block presets, Écriture A and B and their aliases, which use plain capitals. Choose `--capitals word` to decorate only uppercase letters that start words. In **PARIS**, only the P is ornate. In **l’École**, the apostrophe starts a new word. The cmap supplies ornate capitals and `calt` substitutes plain forms after letters, digits and the li ligature. Applications that disable `calt` show all ornate capitals in this mode. The choice never changes letter case.

Optional `liga` combines li. When ornate forms are included, `ss01` selects them throughout. The legacy `--ornate false` switch omits them entirely. A school hand with `print_capitals` keeps its own print proportions in plain forms. Explicit ornate and word modes allow ornate forms even in those hands. The `ss02` and `ss03` sets vary e, m, n, o and l in their contextual forms. Select stylistic sets in the consuming app. GPOS `kern` adds space after t before capitals and spaces. It also closes the room of an absent lead-in after a capital that ends with a lift. The first lowercase letter then starts one lift gap after the capital's ink, as in the cursive player. Without `kern` the letter keeps its own left side bearing.

Enable `gestures` to embed an [ICgs version 2](icgs.md) table. This retains the reader's 512-record limit, with up to two em per coordinate. Excessively wide or tall gestures return an error. Replay uses a trusted original font and the reader's own mark schedule, speed and pressure. Timing choices alone need not change static ink. Subsetting or renumbering invalidates the records.

Fixed timestamps (unless `created` or `modified` is set), ordered lookups and seeded paths give repeatable bytes on the same build. Floating-point curve sampling can differ between targets, so tests check structure across presets and compare repeated builds locally.

## License

The engine remains under the [MIT license](../LICENSE). The generated fonts carry the [SIL Open Font License 1.1](../src/font/OFL.txt) in name ID 13 and the license URL in ID 14. Keep the copyright and license with redistributed fonts. No reserved font names are specified. A provided copyright notice is added after the base notice by default. See [Copyright notice](opentype.md#copyright-notice) for the replace mode.
