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
