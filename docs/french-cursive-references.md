# Research notes: French cursive handwriting

These notes document design inputs for a future vector handwriting engine. They do not establish that the current experimental renderer implements any of these models. Educational recommendations and historical models are not all identical; each chosen profile must identify its rules and allow alternatives where appropriate.

## References

1. French Ministry of Education, **Modèles d'écriture scolaire** (2013), especially pages 14–23 for model A, letter families, joins and directional ductus, and pages 24–32 for model B and contextual ligatures: <https://eduscol.education.gouv.fr/sites/default/files/document/documentaccompagnementpolicesdecaracterescursivesv2295059pdf-76290.pdf>.
2. Éduscol, **La forme des lettres** (2015), pages 6–12: round letters, high loops including `k`, proportions, joins and discussion of unnecessary eyelets: <https://eduscol.education.gouv.fr/sites/default/files/document/ressc1ecritureforme-lettres456435pdf-74256.pdf>.
3. Éduscol, **La mise en œuvre de l'enseignement de l'écriture cursive** (2018), pages 2–5: continuous writing, exceptions, basic forms and demonstration of the gesture: <https://eduscol.education.gouv.fr/sites/default/files/document/3-ra16c2fra3miseenoeuvreensecriturecursive635610pdf-74991.pdf>.
4. Éduscol, **Marelle, a freely licensed cursive typeface**: contextual variants, cursive or print-style capitals and two ascender-height choices: <https://eduscol.education.gouv.fr/6690/marelle-une-police-cursive-libre>. The font is an appearance reference, not a recording of pen trajectories.
5. Académie de Grenoble, **J'écris les lettres majuscules en cursive**: visual and linked video references for individual capitals, including `I` on page 3: <https://ien-montelimar.web.ac-grenoble.fr/sites/default/files/Media/document/gestes_d_ecriture_-j_ecris_les_lettres_majuscules_cursives.pdf>.

## Consequences for the engine

- Model the **ductus**: ordered pen-down strokes, directions, entry and exit anchors, pen lifts and delayed marks. A raster skeleton, an outline, or a left-to-right reveal cannot by itself establish the actual writing gesture.
- Treat a letter as a logical unit while supporting joins that depend on the pair of neighboring letters. The requested profile must support a joined initial capital `I`, a high-loop `k`, and a high exit from `o` when connecting to the next letter. Validate these individually and in `InkCommons`.
- Do not impose a universal “always connected” rule: the 2013 model A uses a consistent mid-height connection, whereas the 2018 teaching guidance describes necessary interruptions before rounded letters and after `q`. Accents, dots and crossbars require separate marks. A selected profile and user preference must resolve these choices.
- Do not turn every change of direction into an exaggerated loop. The 2015 guidance discusses how decorative eyelets, including extra marks inside `o`, can distort letters. The tall loop of `k` and an ornamental eyelet are different things.
- Preserve the full written trajectory and actual pen-up transitions. Letter boundaries are semantic; they need not imply lifting the pen. Speed, pressure, stroke width and stylistic variation are independent explicit channels. Synthetic values must never be labelled recorded.
- Define validation examples for isolated `I`, `k`, and `o`; the pairs `In`, `nk`, `Co`, `om`, `mo`, and `on`; and the complete word. Check point order, continuity, pen lifts, joins, proportions and animation frames in addition to the final silhouette. Human review of visual/gesture quality remains necessary.
- A typeface license permits using its font files only under its stated conditions; it does not automatically provide or authorize a true stroke-order dataset. Inspect rights for any separately acquired trajectories before incorporating them.
