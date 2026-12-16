# Six interpretations of French cursive

The selector uses names, not years. A writing model, a historical document and an individual person's hand are different kinds of evidence. More than one model was in use at a time. In particular, Hachette's primary school manual includes both ronde and anglaise.

| Hand | Point of reference | Choices made for this study |
| --- | --- | --- |
| `everyday` | Contemporary writing, including the [CREMMA handwritten crop](../tests/fixtures/handwriting/) | Shorter loops, more variation between letters, simplified capitals, faster motion and narrower pressure range. |
| `connected` | [French school resources and the previous model](french-school-study.md) | The existing default, with a looped k and continuous In, Co and om. |
| `ecole` | [Current French school guidance and Marelle](french-school-study.md#ecole) | Open hooks on b, v and w, a stepped r and a top exit from o. The pen lifts before rounds and x and adds marks after the word. |
| `anglaise` | [Hachette, Modèles des cinq genres d’escritures](https://archive.org/details/A1090046), catalogued around 1864, printed plates 22 and 24 (scan pages 18 and 20) | Looped capital entries, slanted stems, narrow returns, an eyelet on o and a light upstroke. The present k retains a small loop. |
| `ronde` | [Encyclopédie, writing plates, VII](https://fr.wikisource.org/wiki/Page:Encyclopedie_Planches_volume2.djvu/199), 18th century. See also Hachette scan pages 12 and 16. | A circular o with a top closure, two shaded sides, and straight stems linked by rising strokes. The m and n may resemble repeated u shapes to a modern reader. |
| `manuscript` | [French-language calligraphic exercise, early 17th century](https://www.metmuseum.org/art/collection/search/735585), anonymous, possibly French or Flemish | A compact body, extended ascenders, and flourishes on selected capitals and word-final s. These forms are invented for the study. |

Only selected forms have dedicated variants. All six share the same contemporary character inventory, stroke composer and many letter paths. The engine does not reproduce historical spelling, abbreviations or a complete period alphabet. The joins adapt the letters for continuous playback. Ink weight is a synthetic scalar derived from stroke direction and distance, including the broad-edge effect. The sources do not supply timing or pressure measurements.

## Review

Build the release library, set `PYTHONPATH` as in the main README, and run the following command.

```sh
python3 examples/specimens.py --output /tmp/inkcommons-hands
```

Open `six-hands.html` locally. Its samples are embedded and require no server. Select a hand and a text, then replay, pause, scrub, change speed or show the writing lines. The canvas uses variable-width segments and the PNG sheet uses a supersampled Pillow mask. Both use the same Rust trajectories. The first supplied text appears on the sheet.

To generate your own samples, pass the texts as separate arguments. The PNG labels use DejaVu Sans, Sans Bold and Serif. Set `--fonts` to the directory containing those files if needed.

```sh
python3 examples/specimens.py 'InkCommons' 'écriture cursive' 'La plume' --output /tmp/study
```
