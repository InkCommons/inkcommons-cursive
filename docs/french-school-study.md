# French school cursive study

The default stays `connected`. It favors a flowing title. Choose `ecole` to study the pen lifts, joins and mark order described below. The [school model comparison](french-hands.md#school-models) covers the earlier slanted and upright models and both DGESCO 2013 presets.

## ecole

`ecole` is a synthetic interpretation of French school cursive. It has no status as an official alphabet. The strokes are original InkCommons Bézier paths. No font outlines were traced or copied.

The DGESCO guide [*Modèles d’écriture scolaire* (2013), model A, pp. 14–23](https://eduscol.education.fr/document/15805/download#page=14) describes simplified details, upper starts for rounds and visual joins halfway up the lowercase body (pp. 17–18). [Model B, pp. 24–32](https://eduscol.education.fr/document/15805/download#page=24) describes contextual ligatures on pp. 27–28. In `ecole`, the entry adapts to the preceding exit. Compare the low approach in `re` with the high approach in `be`.

École approximates selected gestures and the timing of marks described in [Éduscol, *Le geste d’écriture – Principes et points de vigilance* (July 2020), p. 3](https://eduscol.education.fr/document/13807/download#page=3).

- **Starts.** At a fresh start, m, n, p, v, w and z rise from half the lowercase body height. This is an InkCommons design choice. Within a joined word the previous exit controls the approach. Compare `m n p`, `main nez pain`, `im in ip` and `om on op`. Set `lead_in` to `LeadIn::Baseline` to reproduce the earlier approach.
- **Lifts.** Before a, c, d, g, o and q the preceding stroke reaches toward the next bowl. The pen restarts near the upper right and moves left without a lead-in. The engine treats œ and æ as rounds too. The two arcs of x start with a lift each. The q retraces its stem to continue into u.
- **Marks.** In `équipe` the pen finishes the final e before adding the accent and the dot. The default `word` timing also applies to t bars and cedillas. Explicit mark schedules and immediate marks remain available.
- **Shape.** The b, v and w rise into an open hook. The o closes at the top and exits to the right. The r has a short shoulder. None of these turns forms an eyelet. The s keeps its rising baseline entry, the e takes the incoming direction without a break, and b, h, k, l and f retain their tall loops.

Compare `bonbon`, `arbre`, `rose`, `savoir`, `wagon`, `vrai`, `brebis`, `ow` and `ov` in the [specimen player](french-hands.md#review). The pen preset is nearly upright with little variation and a narrow pressure range. These are design choices for legibility.

### Comparing isolated letters

Render a–z and A–Z individually. Compare the stroke paths with freely licensed school typefaces using default OpenType features, including both long and compact loops. Keep typefaces out of the runtime.

Align alphabetic baselines and scale each face uniformly using the ink height of lowercase o. Mark half height and check the visible left edge, crest, descender and exit. Display the engine's first pen sample separately. A typeface shows the printed shape and cannot establish the drawing order, speed or exact first contact. Check the actual pen motion and joins independently with `cargo test --test school`.

### Ruled variants

Use `SchoolFeatures::lined(compact, block)` with `layout_school_with_marks` for either writing hand. Each lowercase body occupies one interline before variation. These are design targets.

| Preset | Upper loops | Lower loops | d and t | Capitals |
| --- | ---: | ---: | ---: | --- |
| `ecole-lined` | 3 | 2 | 2 | Ornate |
| `ecole-compact` | 2 | 1 | 1.5 | Ornate |
| `ecole-block` | 3 | 2 | 2 | Block |
| `ecole-block-compact` | 2 | 1 | 1.5 | Block |

For an alphabet sheet, separate letters with spaces and choose `OrnateCapitals::Always`. Contiguous capitals such as LED remain plain to preserve acronyms. Block initials end with a lift. Compare `Clara Gabriel Léa Sophie Thomas` to see the returning upper loops. Set pen variation to zero for measurements and test with `cargo test --test school --test capitals`.

### École capital review

The [CE1 teaching guide, p. 70](https://eduscol.education.gouv.fr/sites/default/files/document/livrelecture-ecriture2019ce1web1173175pdf-92691.pdf#page=70) groups capitals by related gestures. The [preschool letter guide, p. 14](https://eduscol.education.gouv.fr/sites/default/files/document/ressc1ecritureforme-lettres456435pdf-74256.pdf#page=14) shows another set of shapes. Compare the families, then check a school typeface at full and compact heights using the method above. The figures leave room for variants. Stroke order, lift decisions and the precise curves below are InkCommons choices. All curves are drawn from control points in `src/letters/initials.rs`.

Compare the previous École paths at `32c8e17` with these initials. Read the exit column before a low entry such as i or u. All columns assume ornate mode. Before a round such as a or o, the default École policy lifts in every case. A lift preserves the space occupied by the entire capital, including its ornaments.

| Initial | Shape to inspect | Exit | Word |
| --- | --- | --- | --- |
| A | Rounded summit, turned right foot and separate bar | Join | Alice |
| M | Two high shoulders, raised central valley | Join | Mila |
| N | Diagonal downstroke and high returning hook | Lift | Nina |
| O | Closed oval with an inner entry curl | Lift | Olive |
| Q | Same oval as O, short separate tail | Lift | Quentin |
| C | Upper return loop and open lower arc | Join | Clara |
| G | C opening, then a descending loop | Join | Gilles |
| X | Two opposing loops crossing at the waist | Lift | Xavier |
| E | Small middle turn between unequal bowls | Join | Elise |
| F | Crown, left foot and separate middle bar | Lift | Félix |
| T | Looped crown and rounded foot | Join | Thomas |
| P | Left foot, then open bowl ending above the baseline | Lift | Pierre |
| I | Short hooked entry and a foot turning left | Lift | Iris |
| J | Similar head to I with a descending loop | Join | Julie |
| H | Two uprights and a crossed bridge | Join | Hugo |
| K | Arms meet on the upright, lower leg opens | Join | Kira |
| U | Rounded base and low right turn | Join | Ursule |
| V | One cup ending in a high eyelet | Lift | Victor |
| W | Two cups ending in a high eyelet | Lift | William |
| Y | U entry with a descending loop | Join | Yves |
| L | Head loop and small loop on the baseline | Join | Lucie |
| S | Head loop and open lower return | Lift | Simon |
| D | Full bowl and a small loop at the foot | Lift | Diane |
| B | Two bowls meeting at the waist | Lift | Bilal |
| R | Upper bowl and a distinct outgoing leg | Join | Rose |
| Z | Wavy top, diagonal, looped foot and middle bar | Join | Zoé |

Run `cargo test --release --test capitals --test school`. Check the first lowercase sample in every pair with i, u, a and o. For P, check both pen starts and the height of the second stroke. Compare the O points with the Q prefix up to the tail. Inspect the final words at both rulings and with deferred marks. These checks cover geometric consistency. Classroom legibility and recognition on independent handwriting require separate evaluation.

## Connected hand

| Feature | Engine behavior | Reference |
| --- | --- | --- |
| Rounded letters | The isolated stroke starts near the upper right and turns left. Connected mode approaches the same start along the upper contour. | [Éduscol, Letter shapes](https://eduscol.education.gouv.fr/sites/default/files/document/ressc1ecritureforme-lettres456435pdf-74256.pdf#page=6), p. 6 |
| Loops | The tall loops of b, f, h, k and l have a nearly straight descending stem before shear. Body height is 0.42 writing units. Tall loops reach about 2.7 body heights, t and d about 1.94. | Same document, pp. 7 and 10 |
| Bridges | The m and n turn back along the downstroke before opening the next arch. Each bridge can vary in width and height. | Same document, p. 8 |
| Joining | A letter starts at the preceding exit and takes its direction from the incoming tangent. The o exit is high by default and can be lowered. High exits also inform the approach after b, v and w. | Same document, pp. 11–12. Join height is a style choice. |
| Capital I | An introductory loop and long downstroke lead to a low turn. The return through the foot connects directly to n. | [Montélimar teaching material, p. 3](https://ien-montelimar.web.ac-grenoble.fr/sites/default/files/Media/document/gestes_d_ecriture_-j_ecris_les_lettres_majuscules_cursives.pdf#page=3). The connected foot is an adaptation. |
| Lifts and marks | The default joins rounds and defers marks until the next lift. Set `lift_before_rounds=True` to interrupt before rounds. Either way, the pen lifts after q. The x uses two strokes. | [Éduscol, Teaching cursive writing](https://eduscol.education.gouv.fr/sites/default/files/document/3-ra16c2fra3miseenoeuvreensecriturecursive635610pdf-74991.pdf#page=4), p. 4 |

The animation slows for sharp changes in direction and at the ends of strokes. Its pressure model filters the direction of motion over a short distance, giving more weight to descending strokes and tapering the ends. These are rendering choices. The [handwritten Combretum crop](../tests/fixtures/handwriting/) offers one example of a connected Co and a high om. A scan alone cannot establish pen timing or pressure.

For review, compare `InkCommons`, `Combretum`, `écriture cursive`, `Il était une fois`, `Obsidian` and `Ardoisix`. Inspect the gesture as well as the final shape. Tests check the geometry of selected joins, the first bridge reversal, the tall k, mark order, the two joining policies and reproducibility. Unusual combinations of letters or extreme style parameters can still produce awkward seams and collisions.

## Ornate capitals

The Ministry's [Modèles d’écriture scolaire, page 10](https://eduscol.education.gouv.fr/sites/default/files/document/documentaccompagnementpolicesdecaracterescursivesv2295059pdf-76290.pdf#page=10) distinguishes the decorated entry of A from its exit into the next letter. The two sets of *capitales ornées* on pages 23 and 32 inform our rounded entry, pointed apex and separate crossbar. A final A ends on the right leg. Simple capitals use separate hand-drawn paths.

The choice of when to decorate a capital is an InkCommons preference. The default decorates the first capital at a sentence boundary. It consumes lowercase initials and digits too, so the capitals inside ChatGPT stay simple. Quotation marks and spaces preserve a pending sentence start. Full stops, question marks, exclamation marks, ellipses and new paragraphs restart it. Abbreviations can produce false starts. Word mode additionally treats apostrophes and hyphens as boundaries.
