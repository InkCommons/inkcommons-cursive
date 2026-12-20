# Greek letters in formulas

The formula layout (`src/math/glyphs.rs`) writes each Greek letter in one
handwritten form, so the reader can tell the variant letters apart.

## Forms and labels

| Input | Written | Output label |
| --- | --- | --- |
| `\phi` | ϕ: a stem through a round bowl | `\phi` |
| `\varphi` | φ: an open loop and a stem, in one stroke | `\phi` |
| `\epsilon` | ϵ: an open bowl and its middle bar | `\epsilon` |
| `\varepsilon` | ε: two small bowls in one stroke | `\epsilon` |
| `\theta` | θ: a closed oval and its bar | `\theta` |
| `\vartheta` | ϑ: a round foot, then a loop high on the right | `\theta` |
| `\rho` | ρ | `\rho` |
| `\varrho` | ϱ: the stem curls into a tail | `\rho` |
| `\sigma` | σ | `\sigma` |
| `\varsigma` | ς: the final sigma, hooked below the line | `\sigma` |
| `\pi` | π | `\pi` |
| `\varpi` | ϖ: an ω under a bar | `\pi` |

A variant form keeps the label of its letter in the
[maths vocabulary v1](https://github.com/InkCommons/inkcommons-recognition/blob/main/docs/spec/math-vocabulary.md),
where the variants are aliases. `formula_truth` gives that label. So
`\varphi` is written φ and labelled `\phi`, the same class as the ϕ of
`\phi`, and `formula_latex` writes `\phi`. When a later vocabulary gives a
variant its own class, only `formula_truth` changes.

`formula_labels` lists the 118 labels of v1. `formula_forms` adds the
variant forms and letters from the v2 draft: `\psi`, `\Gamma`, `\Theta`,
`\Lambda`, `\Phi` and `\Psi`, and the rest of the lowercase alphabet:
`\zeta`, `\eta`, `\iota`, `\kappa`, `\varkappa` (ϰ, its own form, not
an alias), `\nu`, `\xi`, `\upsilon`, `\chi` and `\omicron`, with the
capitals `\Xi` and `\Upsilon` (`\varUpsilon` reads as `\Upsilon`). These are not v1
labels, so synthetic training leaves them out until the vocabulary has
their classes. The omicron is a round o written on its own, without the
joins of the Latin o, and labelled `o`, as the recogniser reads it.

The Greek capitals drawn like Latin ones (Α Β Ε Ζ Η Ι Κ Μ Ν Ο Ρ Τ Χ) are
the Latin capitals, as the recogniser reads them: the formula editor's
`\char"0391`… and `\Kappa`, `\Alpha`… are written and labelled `A`, `K`
and so on. The other Greek letters read from their characters or
`\char` codes as from their commands; ε and φ are the variant forms.
Ɛ (`\char"0190`, a Latin capital open E) is written as a tall ε in one
stroke and labelled `Ɛ`, outside v1. Greek capitals, like digits and Latin
capitals, are as tall as digits. A capital and its lowercase letter
differ in shape as well as size.

## Stroke order

Each letter lists its stroke-order variants, the first being the default.
With `Ductus::Seeded` the seed chooses one per formula, evenly, except for
σ, whose clockwise form is drawn three times in four.

| Letter | Default | Seeded variant | Sources that agree with the default |
| --- | --- | --- | --- |
| σ | Bowl clockwise from its top, then the bar to the right, one stroke | Bar right to left, then the bowl anticlockwise | U, and the project's handwriting convention. F and O go anticlockwise. |
| ϕ, Φ | Stem top to bottom, then the bowl anticlockwise from its top | Bowl first | F, U |
| θ, Θ | Oval anticlockwise from its top, then the bar left to right | none | F, B, O, U (all anticlockwise) |
| ρ | From the foot of the stem up, the bowl clockwise | Bowl first, anticlockwise from where it meets the stem, then the stem down | B, O. F and U draw the bowl first. |
| δ | From the hook down into the bowl | Bowl first, anticlockwise from its top right, then up the neck | none. F, U, B and O start on the bowl. |
| α | From the top right, the bowl clockwise, out to the right | none | F, U |
| ε | From the top right, anticlockwise | none | F, U, B |
| ϑ | From the left, down, then a loop high on the right, anticlockwise | none | F |
| φ | One stroke: the open loop, then the stem down | none | F, U |
| ψ, Ψ | The cup from the top left, then the stem | none | F, U |
| γ, ω | One stroke from the top left | none | F, U, B, O |
| λ | The long stroke from the top, then the short leg | none | F, U |
| Γ | The stem down, then the bar to the right | One stroke, up and across | F, U |
| Λ | One stroke up to the apex and down | Both legs from the apex | F (default), U (variant) |
| π, Π | As before this change | | F and U differ on where the bar comes in the order |
| ζ, ξ | One stroke from the small top stroke, down the back, out into the tail below the line | none | F, U |
| η | One stroke: the short left leg, back up, the arch and the long right leg below the line | none | F, U |
| ι, ν, υ | One stroke from the top left | none | F, U |
| κ | The stem down, then the arm in to the stem and out to the foot | none | F, U |
| ϰ | The hooked stem out to the right foot, then the arm looping by the stem | none | none checked; drawn so it never reads as the round x |
| χ | The long curved stroke down to the right, then the crossing stroke | none | F, U |
| ο | Anticlockwise from its top, as the round family | none | F |
| Ξ | The three bars, top to bottom | none | F, U |
| Υ | The left arm into the stem, then the right arm | none | F |

Where the sources disagree and the project has no convention, both forms
stay as seeded variants. The letters in the round family of the French school
model (o, a, c, d, g, q, 0, 6, 9) turn anticlockwise from the top right.
σ and α are the exceptions among the Greek letters drawn here.

## Sources

They were consulted for facts only (start point, direction, number and
order of strokes). Nothing was copied from them.

- **F**: foundalis.com, "Greek handwriting"
  (<https://foundalis.com/lan/hw/grkhandw.htm>). The page states no
  licence.
- **U**: "Greek Penmanship Workshop", University of Southern California
  maths department, 2013
  (<https://dornsife.usc.edu/sergey-lototsky/wp-content/uploads/sites/211/2023/06/GreekLetters.pdf>).
  The document states no licence.
- **B**: Greek alphabet table, Brigham Young University engineering
  course material (<https://www.et.byu.edu/~vps/ME505/TABLES-PDF/21.pdf>).
  The document states no licence.
- **O**: "Getting started on ancient Greek", OpenLearn, The Open
  University
  (<https://www.open.edu/openlearn/mod/oucontent/view.php?id=113456&section=1>).
  CC BY-NC-SA 4.0, a non-commercial licence: consulted only.
- French school model for round letters and digits: Éduscol, "Graphisme
  et écriture" (2015) and "Modèles d'écriture scolaire" (2013),
  <https://eduscol.education.fr/document/13564/download> and
  <https://eduscol.education.fr/document/15805/download>. The documents
  state no licence.
- The Greek ministry's first-grade language book and workbook
  (ebooksdl.cti.gr) could not be retrieved: the server refused access.
  They were not used.
