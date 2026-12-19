# French cursive hands

The selector uses stable names. A writing model, a historical document and an individual person's hand are different kinds of evidence. More than one model was in use at a time. In particular, Hachette's primary school manual includes both ronde and anglaise.

| Hand | Point of reference | Choices made for this study |
| --- | --- | --- |
| `everyday` | Contemporary writing, including the [CREMMA handwritten crop](../tests/fixtures/handwriting/) | Shorter loops, more variation between letters, simplified capitals, faster motion and narrower pressure range. |
| `connected` | [French school resources and the previous model](french-school-study.md) | The existing default, with a looped k and continuous In, Co and om. |
| `ecole` | [Current French school guidance and Marelle](french-school-study.md#ecole) | Open hooks on b, v and w, a stepped r and a top exit from o. The pen lifts before rounds and x and adds marks after the word. |
| `anglaise` | [Hachette, Modèles des cinq genres d’escritures](https://archive.org/details/A1090046), catalogued around 1864, printed plates 22 and 24 (scan pages 18 and 20) | Looped capital entries, slanted stems, narrow returns, an eyelet on o and a light upstroke. The present k retains a small loop. |
| `ronde` | [Encyclopédie, writing plates, VII](https://fr.wikisource.org/wiki/Page:Encyclopedie_Planches_volume2.djvu/199), 18th century. See also Hachette scan pages 12 and 16. | A circular o with a top closure, two shaded sides, and straight stems linked by rising strokes. The m and n may resemble repeated u shapes to a modern reader. |
| `manuscript` | [French-language calligraphic exercise, early 17th century](https://www.metmuseum.org/art/collection/search/735585), anonymous, possibly French or Flemish | A compact body, extended ascenders, and flourishes on selected capitals and word-final s. These forms are invented for the study. |

Only selected forms have dedicated variants. All ten hands share the same contemporary character inventory, stroke composer and many letter paths. The engine does not reproduce historical spelling, abbreviations or a complete period alphabet. The joins adapt the letters for continuous playback. Ink weight is a synthetic scalar derived from stroke direction and distance, including the broad-edge effect. The sources do not supply timing or pressure measurements.

## School models

Écriture A, Écriture B and École are InkCommons approximations. The names identify the sources we consulted. The curves, spacing and animation are our own, with no claim of official approval.

The periods overlap. **[S]** marks an explicit statement in a source, paraphrased here. **[O]** marks a feature visible in a specimen or stroke diagram. **[I]** marks an inference or an InkCommons choice. A plate can show a crossing without establishing when the pen lifted.

| Name and ID | Period and status | Features and evidence |
| --- | --- | --- |
| `anglaise-1900` · 6 | c. 1880–1950 · interpretation of *anglaise scolaire penchée* | **[O]** Slant, thick and thin strokes, baseline entries, looped l and closed s in historical examples. **[S]** The [DGESCO guide](https://eduscol.education.fr/document/15805/download#page=16) reproduces Godchaux (1889), describes detached historical capitals (pp. 9–10) and explains nib pressure (p. 33). **[I]** A 0.45 shear, pointed pen, eyelets on b r v w s, Seyès proportions and continuous approaches to rounds. |
| `traditionnelle` · 7 | 1965–1990 · synthesis of upright school models | **[O]** [1965 and Istra 1973 examples, p. 16](https://eduscol.education.fr/document/15805/download#page=16) inform the upright monoline, baseline u n m, eyelets on r and v, looped h f g and straight d t p q. **[S]** [Éduscol on letter shapes, pp. 10–14](https://eduscol.education.gouv.fr/sites/default/files/document/ressc1ecritureforme-lettres456435pdf-74256.pdf#page=10) describes the proportions and discusses earlier eyelets. Upper loops reach three interlines, lower strokes two below the baseline and t two above it. **[I]** Set d level with t, extend eyelets to b w s, retain the final s exit and lift before rounds and x. |
| `eduscol-2013-a` · 8 | 2013 · approximation of [DGESCO Écriture A, pp. 17–22](https://eduscol.education.fr/document/15805/download#page=17) | **[S]** Mid-height entries and visual joins, upper starts on a c d g, no eyelets, a corner on e and the tall loops of b h f l, no exit on final s. **[O]** Closed s, straight d t p q and descending loops on g j y z f. The lower loop of f closes on the stem at about half the body height and the exit leaves from there at mid-height ([figure p. 17](https://eduscol.education.fr/document/15805/download#page=17), [ductus p. 22](https://eduscol.education.fr/document/15805/download#page=22)). **[I]** Lift before rounds and x, placing the preceding exit against the next bowl on a c d g. The corner interrupts the direction of the stroke while the pen stays down. |
| `eduscol-2013-b` · 9 | 2013 · approximation of [DGESCO Écriture B, pp. 26–31](https://eduscol.education.fr/document/15805/download#page=26) | **[S]** No lowercase lead-ins or looped stems. Joins depend on context and can be absent, as in je, go and jy (p. 27). **[O]** Left hooks on f g j y and script-like r s z, with z confined to the body. The f starts with a hook turned to the right, as high as t, descends to the lower line and ends with the left hook of g, j and y ([pp. 24](https://eduscol.education.fr/document/15805/download#page=24) and 26). Its bar at body height is a second stroke, drawn from left to right after the stem ([ductus p. 31](https://eduscol.education.fr/document/15805/download#page=31)). In *fez* and *wharf* the bar runs into the next letter (pp. 44 and 48). **[I]** Always break after g j y, as in je, go and jy. Lift before f, which starts on its hook, and join from the end of its bar. Other joins use incoming height and direction. Keep the o exit. |
| `ecole` · 5 | Approximation based on Éduscol 2020, Dumont and Marelle | **[S]** [Éduscol 2018](https://eduscol.education.fr/document/14380/download) and [2020, p. 3](https://eduscol.education.fr/document/13807/download#page=3) inform lifts before o a c d g x q, the continuous looped e, open exits and marks after the word. **[O]** [Marelle](https://marelle.forge.apps.education.fr/) informs the near-upright shapes and loop families. **[I]** Keep the original freehand proportions, slight shear, narrow pressure range, joined qu and existing capital policy. See the [gesture study](french-school-study.md#ecole). |

No complete dated lowercase plate for 1900–1960 was located. The separate `anglaise` hand draws on [Hachette's calligraphy plates, c. 1864](https://archive.org/details/A1090046). The 2015 guidance describes older classroom habits while recommending mid-height starts and discouraging eyelets. This distinction matters when comparing `traditionnelle` with the later models.

The [2013 ruling, pp. 11–13](https://eduscol.education.fr/document/15805/download#page=11) gives 10 mm above an 8 mm body and 10 mm below it. In body units both 2013 presets place tall loops or stems and d at 2.25, the lower limit at −1.25, and t and the i and j dots at 1.625. Both use print capitals, scaled so that they stand at the ascender line, 2.25 body units, as in the proportion figures (pp. 17 and 26). Model A capitals “mark a pause in the cursive flow” ([p. 18](https://eduscol.education.fr/document/15805/download#page=18)) and model B reuses them (p. 26). In these base (*romain*) models neither joins its capitals to the next letter, and neither preset does. The ornate variants differ. The *capitales ornées* add an entry ornament to many letters and an exit, labelled *Sorties*, to some letters such as A ([pp. 22–23](https://eduscol.education.fr/document/15805/download#page=22) and [32](https://eduscol.education.fr/document/15805/download#page=32)). Page 10 describes that exit as the joining stroke to the letters that follow. In the ornate specimens (*romain orné*, [p. 40](https://eduscol.education.fr/document/15805/download#page=40) and [p. 48](https://eduscol.education.fr/document/15805/download#page=48)) Q, L and K run into the next letter. The two presets do not reproduce these ornate 2013 capitals. Model B gives its letters no lead-in: the exit varies with the next letter instead ([p. 26](https://eduscol.education.fr/document/15805/download#page=26)). After a capital the first lowercase letter therefore starts one lift gap (0.12 layout units, about 0.29 x-height) after the capital's ink, as after any other lift, instead of keeping the room of an absent lead-in **[I]**. In Écriture A the I starts with the stem, followed by the bottom and top bars. Try `InkCommons` to see the short exit from o into m or n, the two loops of k and the closed final s on the baseline. The preset starts with zero variation so the joins line up with the ruling. Increase variation to explore a less regular hand. The models share the engine's digits, accents and punctuation. The optional decorated alphabets and the full set of contextual font substitutions are outside this study. The four new presets add marks at the next lift by default **[I]**.

### Choose and customize

Rust exposes `FrenchHand::Anglaise1900`, `Traditionnelle`, `Eduscol2013A`, `Eduscol2013B` and `Ecole`. Use `FrenchHand::from_name` or `from_id` for lookups. The C function `inkcommons_hand_id(const uint8_t *name, size_t len)` returns a signed 32-bit ID or −1. Pass the ID to `inkcommons_hand_pen` and the hand-aware layout functions. The WebAssembly study lists the same names and accepts the ID in `generate_hand(size, direction, id)`.

In Rust, `SchoolFeatures::default()` reproduces École. Start from any school preset to mix features. This example keeps the traditional ruling while removing eyelets and scheduling marks after the word.

```rust
use inkcommons_cursive::{layout_school, FrenchHand};

let mut model = FrenchHand::Traditionnelle.school_features().unwrap();
model.eyelets = false;
model.marks_after_word = true;
let points = layout_school("Équipe", 7, &model).unwrap();
```

Use `layout_school_with_options` for an explicit pen and `FrenchStyle`. The two strings `no_lead_in_before` and `no_join_after` contain base letters, so a applies to à. `lead_in` controls a fresh start and `mid_height_joins` controls the exit. A lift before a round restarts the following bowl. Set `variation` and `slant` to zero on the pen to inspect the ruling.

Python accepts preset names and pen overrides. For the documented 10° version of A, use horizontal shear.

```python
from math import radians, tan
from inkcommons_cursive import hand_pen, layout_text

hand = 'eduscol-2013-a'
pen = hand_pen(hand)
pen.slant = tan(radians(10))
points = layout_text('bruit et souffle', seed=7, hand=hand, options=pen)
```

## Review

Build the release library, set `PYTHONPATH` as in the main README, and generate the full collection or the school comparison.

```sh
python3 examples/specimens.py --output /tmp/inkcommons-hands
python3 examples/specimens.py --school --output /tmp
```

The full collection writes `french-hands.html` and `french-hands.png`. The school command writes `/tmp/school-variants-comparison.png` and a matching HTML player. Its PNG uses a common scale and baseline for **bonbon arbre rose savoir wagon jeu zèbre**. Compare the eyelets in arbre, the break after j in jeu and the z in zèbre.

Open either HTML file locally. Its samples are embedded and require no server. Select a hand and a text, then replay, pause, scrub, change speed or show the writing lines. The canvas uses variable-width segments and the PNG sheet uses a supersampled Pillow mask. Both use the same Rust trajectories. The first supplied text appears on the sheet.

To generate your own samples, pass the texts as separate arguments. The PNG labels use DejaVu Sans, Sans Bold and Serif. Set `--fonts` to the directory containing those files if needed.

```sh
python3 examples/specimens.py 'InkCommons' 'écriture cursive' 'La plume' --output /tmp/study
```
