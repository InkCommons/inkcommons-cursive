# Writing profiles

The trajectory engine is independent of the language of the text. A writing profile describes a particular script and teaching or calligraphic tradition; a locale may suggest a default profile but must not silently determine it. For example, English words can be written using French school cursive. A language can have multiple handwriting traditions, and a single script can be used by multiple languages.

## Separation of responsibilities

- **Engine:** compose ordered pen trajectories, preserve pen lifts and delayed marks, apply explicit pressure and timing, and export or animate the result. It does not infer a stroke order from a font outline.
- **Writing profile:** provide versioned letter forms, contextual entry and exit anchors, permitted connections and breaks, proportions, and stroke-order rules. A logical letter may consist of several strokes, while a continuous stroke can cross letter boundaries.
- **Language support:** define applicable characters, diacritics, punctuation and language-specific conventions independently from the visual profile. Unsupported characters or joins must be reported explicitly rather than silently drawn using an unrelated tradition.
- **Style parameters:** control individual variation, pressure and timing within the selected profile without changing its fundamental letter construction. Generated pressure and timing are synthetic.

## Initial profile: French school cursive

Start with a documented French school-cursive profile and explicitly select its variants: a cursive capital `I` connected to `n`, a looped ascending `k`, and a high exit from `o` when joined to the following letter. These are design choices for this profile, not claims about every French handwriting model. The same profile must accept English text, including `InkCommons`.

Letters normally follow an intentional continuous gesture, with separate pen strokes where the selected model requires a lift, a dot, an accent or a crossbar. Entry and exit anchors are contextual: not every letter begins or ends on the baseline. The profile must specify missing characters or unsupported joins rather than pretending that a complete alphabet is available.

## Future profiles

Additional profiles should be added only with documented reference gestures and examples. Keep their letter inventories, joining behavior, baseline and proportions, and tests separate; do not assume one profile per language or that all scripts write left to right. Choosing a locale and choosing a writing tradition are distinct operations.

## Validation

Test individual trajectories and joins, pen-up transitions, marks, pressure and animation as well as final appearance. Include words in multiple languages rendered using the same profile, and words rendered in different profiles where available. Visual review by a human is required: geometric continuity alone does not establish convincing handwriting.

See [French cursive references](french-cursive-references.md) for the initial source material.

## First cross-script study

The [handwriting atlas](references/README.md) records four combinations of line and page progression. The current generator still draws the French profiles. These observations guide future tests.

1. **Keep the input in logical order.** Use the [Unicode Bidirectional Algorithm](https://www.unicode.org/reports/tr9/) for mixed-direction runs. Test an Arabic or Hebrew paragraph containing `InkCommons 2026`, a decimal number, punctuation and parentheses. The Latin word and number must retain their internal order. Check selection and deletion against source offsets after wrapping.
2. **Choose two axes for the page.** Compare [the Japanese diary](references/samples/japanese-diary.jpg) and [the Mongolian letter](references/samples/mongolian-letter.jpg). Both advance downward. The next column starts on opposite sides. The [W3C vertical writing guide](https://www.w3.org/International/articles/vertical-text/) describes both layouts. The [Chinese list](references/samples/hong-kong-list.jpg) and [Su Shi letter](references/samples/su-shi.jpg) also show why one language can need more than one layout. Test [vertical orientation](https://www.unicode.org/reports/tr50/) and [Japanese punctuation](https://www.w3.org/TR/jlreq/) separately from column placement. Keep character scale stable as new columns appear.
3. **Choose joins per writing tradition.** Compare [a Hebrew word](references/samples/hebrew-shalom.jpg), [the Persian travel book](references/samples/persian-travel.jpg) and [Ghalib’s Urdu letter](references/samples/urdu-ghalib.jpg). Right-to-left order alone gives no joining rule. Check contextual forms, join breaks and the position of dots within each script. See [Arabic and Persian layout requirements](https://www.w3.org/TR/alreq/) and [Unicode chapter 9](https://www.unicode.org/versions/Unicode16.0.0/core-spec/chapter-9/).
4. **Map text ranges to written groups.** A French letter remains a useful unit for its profile. The [Vietnamese notebook](references/samples/vietnamese-french.jpg) asks for stacked marks. The [Devanagari folio](references/samples/devanagari-folio.jpg) asks for multiple components around a headline. The [Korean letter](references/samples/korean-letter.jpg) asks for syllable blocks. Begin with [Unicode text segmentation](https://www.unicode.org/reports/tr29/) for editing and examine [Indic orthographic syllables](https://www.w3.org/TR/ilreq/) for shaping. Allow one group to span several code points, one stroke to cross group boundaries and a later stroke to return to an earlier group.
5. **Validate the movement separately.** Compare a connected Russian word with [the segmented example](references/samples/russian-arches.jpg). The final image cannot determine which strokes came first. Obtain demonstrations or pen recordings for isolated forms, joins, marks, numerals and line changes. Keep handedness independent of text direction. Never reverse an existing trajectory or rotate an entire Latin word to synthesize another writing tradition.
