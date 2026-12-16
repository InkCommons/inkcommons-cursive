# French school-cursive study

This experimental study translates selected recommendations into synthetic trajectories. It is not a certified implementation of a single official alphabet: the French education resources discuss alternatives and permit teachers to choose models. Visual review and additional letter work are still needed.

| Feature | Study behavior | Reference and qualification |
| --- | --- | --- |
| `m`, `n` | Main path retraces the preceding downstroke before each bridge, without a pen lift. | [Éduscol, The shape of letters](https://eduscol.education.gouv.fr/sites/default/files/document/ressc1ecritureforme-lettres456435pdf-74256.pdf#page=8), p. 8. The shapes remain geometric approximations. |
| `k` | A high loop and nearly straight downstroke, without a pen lift. | Same document, pp. 7 and 10; the proportions vary between teaching models. |
| `o` to `m` / `n` | The current study retains a high exit and enters the following downstroke without repeating its baseline approach. | This is a chosen variant, not a universal obligation. The document discusses differing joining conventions on p. 11. |
| `i`, `t` | A dot or crossbar is emitted as a separate pen stroke following the letter. | [Éduscol, Teaching cursive writing](https://eduscol.education.gouv.fr/sites/default/files/document/3-ra16c2fra3miseenoeuvreensecriturecursive635610pdf-74991.pdf#page=4), p. 4. |

The 2018 resource proposes pen lifts before rounded letters and after `q`; the present study retains some connected rounded-letter joins at the user's request and does not implement `q`. It therefore should not be described as fully implementing that recommendation. `I`, `C`, other letters, pressure and timing require further work. The sample image in `tests/fixtures/handwriting/` is one contemporary handwritten example, not a complete normative alphabet or recorded trajectory.
