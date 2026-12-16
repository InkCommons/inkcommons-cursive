# French school cursive study

The current profile is a synthetic interpretation. The connected default favors a flowing title. The optional school settings implement specific teaching recommendations. Neither is an official alphabet or a recording of a writer.

| Feature | Engine behavior | Reference |
| --- | --- | --- |
| Rounded letters | The isolated stroke starts near the upper right and turns left. Connected mode approaches the same start along the upper contour. | [Éduscol, Letter shapes](https://eduscol.education.gouv.fr/sites/default/files/document/ressc1ecritureforme-lettres456435pdf-74256.pdf#page=6), p. 6 |
| Loops | The tall loops of b, f, h, k and l have a nearly straight descending stem before shear. Body height is 0.42 writing units. Tall loops reach about 2.7 body heights, t and d about 1.94. | Same document, pp. 7 and 10 |
| Bridges | The m and n turn back along the downstroke before opening the next arch. Each bridge can vary in width and height. | Same document, p. 8 |
| Joining | A letter starts at the preceding exit and takes its direction from the incoming tangent. The o exit is high by default and can be lowered. High exits also inform the approach after b, v and w. | Same document, pp. 11–12. Join height is a style choice. |
| Capital I | An introductory loop and long downstroke lead to a low turn. The return through the foot connects directly to n. | [Montélimar teaching material, p. 3](https://ien-montelimar.web.ac-grenoble.fr/sites/default/files/Media/document/gestes_d_ecriture_-j_ecris_les_lettres_majuscules_cursives.pdf#page=3). The connected foot is an adaptation. |
| Lifts and marks | Enable both `lift_before_rounds` and immediate marks (`defer_marks=False`) to practice the school sequence. Both modes break after q. The x uses two strokes. | [Éduscol, Teaching cursive writing](https://eduscol.education.gouv.fr/sites/default/files/document/3-ra16c2fra3miseenoeuvreensecriturecursive635610pdf-74991.pdf#page=4), p. 4 |

The animation slows for sharp changes in direction and at the ends of strokes. Its pressure model filters the direction of motion over a short distance, giving more weight to descending strokes and tapering the ends. These are rendering choices. The [handwritten Combretum crop](../tests/fixtures/handwriting/) offers one example of a connected Co and a high om. A scan alone cannot establish pen timing or pressure.

For review, compare `InkCommons`, `Combretum`, `écriture cursive`, `Il était une fois`, `Obsidian` and `Ardoisix`. Inspect the gesture as well as the final shape. Tests check the geometry of selected joins, the first bridge reversal, the tall k, mark order, the two joining policies and reproducibility. Unusual combinations of letters or extreme style parameters can still produce awkward seams and collisions.

## Ornate capitals

The Ministry's [Modèles d’écriture scolaire, page 10](https://eduscol.education.gouv.fr/sites/default/files/document/documentaccompagnementpolicesdecaracterescursivesv2295059pdf-76290.pdf#page=10) distinguishes the decorated entry of A from its exit into the next letter. The two sets of *capitales ornées* on pages 23 and 32 inform our rounded entry, pointed apex and separate crossbar. A final A ends on the right leg. Simple capitals use separate hand-drawn paths.

The choice of when to decorate a capital is an InkCommons preference. The default decorates the first capital at a sentence boundary. It consumes lowercase initials and digits too, so the capitals inside ChatGPT stay simple. Quotation marks and spaces preserve a pending sentence start. Full stops, question marks, exclamation marks, ellipses and new paragraphs restart it. Abbreviations can produce false starts. Word mode additionally treats apostrophes and hyphens as boundaries.
