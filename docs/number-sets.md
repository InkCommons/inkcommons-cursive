# Number sets and marks in formulas

## Double-struck letters

`\mathbb{N}`, `\mathbb{Z}`, `\mathbb{D}`, `\mathbb{Q}`, `\mathbb{R}` and
`\mathbb{C}` (or ℕ ℤ 𝔻 ℚ ℝ ℂ) are written as on the board: the capital,
then a second stroke beside its main stem. They are as tall as capitals.
Another letter in `\mathbb` is written as the plain capital.

| Letter | Default | Seeded variant |
| --- | --- | --- |
| ℕ | The letter in one stroke (up, down the diagonal, up), then a second upright from the diagonal to the foot | The first upright, the second upright, then the diagonal and the last upright |
| ℤ | The letter in one stroke, then a second diagonal on the right of the first, down to the base | none |
| 𝔻 | The stem, the bowl, then the second upright beside the stem | The two uprights, then the bowl |
| ℚ | The round O anticlockwise from its top, the tail, then an upright inside the left of the bowl | none |
| ℝ | The stem, the bowl into the waist, the leg, then the second upright beside the stem | The two uprights, then the bowl and the leg |
| ℂ | The C from its top end, then an upright inside its left side | none |

The sources agree that the handwritten form doubles the main stroke of
the letter, and that the extra stroke is added to the letter. None gives
a stroke order, so the default writes the letter first, as the extra
stroke is described; where the doubled stroke is the letter's first
stroke, the seed may write it straight after.

They were consulted for facts only. Nothing was copied from them.

- "Blackboard bold", Wikipedia
  (<https://en.wikipedia.org/wiki/Blackboard_bold>): the handwritten
  origin of the style and the doubled vertical or diagonal strokes. Text
  under CC BY-SA 4.0.
- "Blackboard bold", Mathwords
  (<https://www.mathwords.com/b/blackboard_bold.htm>): the lecturer's
  convention of a second vertical stroke. The page states no licence.

None of these is in the maths vocabulary v1: the label of ℝ is
`\mathbb{R}`, and synthetic training leaves these formulas out until the
vocabulary has their classes.

## Marks over a letter

`\bar`, `\hat`, `\tilde`, `\dot` and `\ddot` are marks over a group, like
the vector arrows (`FormulaNode::Accent`). The mark is written after the
letters. `\bar`, `\hat` and `\tilde` are one stroke from the left; `\hat`
goes up and down, `\tilde` up, down and up. `\ddot` is two dots, left
then right. `\widehat` reads as `\hat` and `\widetilde` as `\tilde`,
spanning their group.

## Arrows written last

With `Ductus::Seeded`, one formula in four is written as some writers do:
the letters first, then every vector arrow (`\vec`, `\overrightarrow`,
`\overleftarrow`) at the end, left to right. Otherwise, and always with
`Ductus::Default`, each arrow follows its letters.

## Negated relations

`\not` before `\in`, `\ni`, `\exists`, `=`, `\subset`, `\subseteq`,
`\supset`, `\supseteq`, `<`, `>`, `\leq`, `\geq`, `\approx`,
`\Rightarrow` or `\Leftrightarrow` reads as one negated symbol (∉, ∌, ∄,
≠, ⊄, ⊈, ⊅, ⊉, ≮, ≯, ≰, ≱, ≉, ⇏, ⇎), as do the characters and the
commands `\nsubseteq`, `\nleq`… The relation is written, then the slash
from the bottom left. Any other `\not` is refused.
