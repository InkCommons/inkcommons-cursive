# Changelog

Notable changes to the generated pen paths. Page numbers refer to DGESCO, [*Modèles d'écriture scolaire, document d'accompagnement, polices de caractères cursives*](https://eduscol.education.fr/document/15805/download), June 2013.

## Unreleased

### Changed

- **Strokes of profile letters in the writer's own structure.** Later strokes (a returned stem, a dot, an accent) keep their place on the first stroke instead of moving by their own mode draw, so a d's stem stays on its bowl. Short later strokes above the body are marks, scheduled like the hand's (with the letter, at the next lift or after the word). The next letter joins on from the last body stroke when it ends low on the letter's right heading right, like a d's stem drawn after its bowl; other multi-stroke letters still lift. Hands without a profile are unchanged.
- **Placement of profile letters.** A letter template is placed by its ink: the next letter starts after its rightmost ink, even when the writer's stroke ends on its left (an s, a d), and next to a template, letters keep clear of their neighbour's ink at every height, except around the join. A one-stroke allograph in its own structure now joins the next letter instead of always lifting. Templates keep the writer's width under the pen's `width`. Hands without a profile are unchanged.

### Added

- **t with a joined bar in formulas, off by default.** `FormulaOptions::joined_t`, a share from 0 to 1, writes the ts of that share of formulas with one of two common school forms whose bar is joined to the stem in one stroke: the stem down to the baseline, back up along it and the bar to the right; or the bar first, up to the top of the stem, then the stem and its exit. The hands' cursive t lifts the pen before its bar, so a recogniser trained only on it never sees these forms. One formula keeps one form, the choice comes from its own hash of the seed, and the truth label stays `t`. At 0, the default, nothing is drawn: every formula is unchanged, and with the option a formula whose t keeps the cursive form is unchanged too.
- **Descending z with an open hook in formulas.** With seeded ductus, a formula writes its zs with the hand's cursive form or with one of two forms of the descending z of French handwriting: a lead-in from near the baseline to the top, with or without a small eyelet there, the upper bowl down to a waist on the baseline, then a lower bowl about as deep as the tail of g or y, left open in a hook that ends below the baseline. The hands' cursive z closes its lower loop back to the baseline; a recogniser trained only on that form reads the open one as another symbol, such as 3. The truth label stays `z`, and one formula keeps one form. The cursive form stays variant 0, so `Ductus::Default` output is unchanged, as is every formula without a z. With seeded ductus, about two seeds in three of a formula with a z now draw one of the new forms.
- **Writers' own letter structures.** An allograph with `own_structure` is drawn in the writer's strokes and stroke order even when they differ from the hand's glyph (a print capital in a cursive hand, for example), and also replaces symbols and writes characters the hand lacks. Allographs without it, and every hand without a profile, are unchanged.
- **Joins per pair in style profiles.** `StyleProfile::joins` sets, per pair of letters, a connection rate that can lift the pen where the hand joins, exit and entry heights, and an optional join curve with modes. Pairs without a style, and every hand without a profile, are unchanged.
- **Letter templates in style profiles.** `StyleProfile::letters` holds allographs per character, each with a frequency and a shape model per stroke (mean and principal modes). Seeded allograph choice and mode sampling replace the hand's glyph when the stroke count fits it. Letters without a template, and every hand without a profile, are unchanged.
- **Writer style profiles.** `StyleProfile` holds global style parameters measured from handwriting: size, ascender and descender stretch, letter spacing, baseline angle, separate variation scales, pauses, bend slowdown and a pressure curve along each stroke. `layout_french_styled` and `layout_school_styled` take a profile. The neutral profile leaves every hand unchanged, checked by golden fingerprints of all hands.

- **Ruled École variants.** Full and compact loops with ornate or block capitals, four font presets and explicit writer and mark timing controls for customized school hands. Connecting school capitals gain new loops and entry strokes.

- **Units and calculations in French text.** All ten hands write raised ² and ³, ±, ÷, both forms of the inequalities ≤ ≥ ⩽ ⩾ and the micro sign µ.

- **Descending 9 in formulas.** With seeded ductus, a formula writes its 9s either with the cursive form, on the baseline, or with the descending 9 of French handwriting: the loop at digit height, drawn anticlockwise from its top right, then the stem below the baseline, about as deep as the tail of g or y, ending in a small curl to the left. The truth label stays `9`, and one formula keeps one form. The cursive form stays variant 0, so `Ductus::Default` output is unchanged, as is every formula without a 9. With seeded ductus, about half the seeds of a formula with a 9 now draw the descending form.
- **Font metadata.** `FontParams::metadata` sets the designer, manufacturer, URLs, vendor ID, version, description, unique ID and `head` dates of generated fonts, from Rust, the settings query, `make_font` flags, Python `build_font` and the WebAssembly generator. A provided copyright notice follows the base notice unless `copyright_mode=replace`. Fonts built without metadata are unchanged byte for byte.

### Fixed

- **Braces over several rows.** A stretched `\{` or `\}` now stands upright in every hand: it undoes the pen's slant and width about its cusp, so both arms mirror each other and the cusp points straight left (or right) at mid height. It is also slightly wider (by 4 % of its height), so a brace over two or three rows keeps a width of about 0.13 to 0.16 of its height in all ten hands, instead of up to 0.51 in the most slanted hands. Other delimiters and glyphs are unchanged.

- **École ornate capitals.** Revised A–Z with individual exits, a two-stroke P, distinct B and R bowls and a common oval for O and Q. The ruled and compact variants share the paths. Plain capitals and protected tokens retain their forms.

- **École starts.** Isolated and word-initial m, n, p, v, w and z rise from half the lowercase body height. Joined letters keep the incoming stroke. The new `LeadIn::Ecole` default preserves `LeadIn::Baseline` as an explicit choice. Rust clients that match every variant need to handle the new one.

- **Acronyms, identifiers and units.** Restore plain, detached capitals in LED, TP1, 5 V and similar labels, even with ornate capitals enabled. Capitals beside digits follow their height. Mixed-case words such as ChatGPT still follow the selected setting.

- After an immediate dot, accent or crossbar, the landing sample belongs to the following joined letter. InkML character ranges no longer count a one-point stroke on the marked letter.

### Changed

- **Formula spacing.** A function name (`\cos`, `\sin`, `\ln`, `\lim`…) is spaced from its argument and from a letter or digit before it, so `\cos t` no longer reads as *cost*; none before a bracket. A differential d after an integral sign, before a single variable that ends the integrand (or right after the sign), gets a clear space before it however it is spelled (`tdt`, `t\,dt`, `t\,\mathrm{d}t`); a d elsewhere (`a+d`, `dt`, `\frac{dy}{dx}`) stays a letter.
- **Integral signs.** The sign spans its integrand and any fraction of its row (`\frac{1}{T}\int…`), at least as tall as a fraction of two digits, and stands nearly upright (7° instead of 12°). The upper bound sits just above the top hook, slightly right of its end; the lower bound just below the foot, slightly right of it (∬ after the last sign, ∮ by its sign). A fraction in a bound or a limit is smaller than its script and closer to its bar.
- **Écriture B f.** The f starts with a hook turned to the right at the t height (1.625 body units), descends to the lower line and ends with the left hook of g, j and y. The bar at body height is a second stroke, drawn from left to right after the stem (pp. 24 and 26, ductus p. 31). The pen lifts before f.
- **Écriture B joins after f.** The next letter joins from the end of the f bar, as in *fez* and *wharf* (pp. 44 and 48). The preset's `no_join_after` is now `gjy`, and the font codec accepts that group.
- **Écriture B capitals.** The print capitals now stand at the ascender line, 2.25 body units, like those of Écriture A (figure p. 26). They were 2.52 units tall. The first lowercase letter still starts one lift gap after the capital, except where the bar of t reaches slightly closer after T.
- **Écriture A f.** The lower loop closes on the stem at about half the body height, and the exit leaves from there at mid-height instead of from the baseline (pp. 17 and 22).
- **Documentation.** The school model notes state that only the ornate 2013 capitals have exits that join the next letter (pp. 10, 22–23, 32, 40 and 48).

Other hands, including École, Anglaise 1900 and Traditionnelle, are unchanged. Synthetic corpora and fixtures generated with Écriture A or B change for text that contains f or capitals.
