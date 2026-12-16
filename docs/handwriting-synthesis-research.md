# Research: handwriting synthesis and trajectory reconstruction

Research for a French-cursive writing engine and an animated InkCommons video. A real handwriting image, a school typeface, reconstructed trajectories and live recorded trajectories are different kinds of evidence. A still image cannot establish the true stroke order, pressure or timing.

## Image to trajectories

- **InkSight** — Mitrevski et al., [paper](https://arxiv.org/abs/2402.05804), [code and model](https://github.com/google-research/inksight). Infers digital-ink trajectories from an image; it does not generate an arbitrary new word from text. The authors report that 67% of examples in their human evaluation on HierText looked like human-drawn trajectories. This is a result on their evaluation, not a guarantee for French school cursive or for a particular model version. An inferred trajectory is not the historical recording. Repository code is Apache-2.0; inspect the exact selected model, weights, dataset and dependencies independently before distribution or training.
- Trajectory recovery at crossings is inherently ambiguous. A method trained on Chinese characters notes that handwriting-specific assumptions can over-segment cursive strokes: [hierarchical offline-to-online trajectory reconstruction](https://link.springer.com/article/10.1007/s44443-026-01050-5). This does not establish accuracy on French cursive.

## Text to trajectories or images

- **Graves (2013)** — [Generating Sequences With Recurrent Neural Networks](https://arxiv.org/abs/1308.0850). Foundational text-conditioned synthesis of online pen motion; generated paths are synthetic. Implementations and checkpoints have their own licensing and dataset constraints.
- **PenGPT (2026)** — [repository and paper](https://github.com/greydanus/pengpt). The author describes a text-conditioned trajectory model with multiple writing styles; generation can run in NumPy. Its handwriting training set is not released. Most source pages are described as English, so French-cursive behavior is unproven. Photo-based style fitting in the documented tool additionally uses an external Claude API and InkSight; it is not an offline pathway as documented. Verify permissions of model weights and underlying datasets separately before reuse.
- **DiffInk (2026)** — [code](https://github.com/awei669/DiffInk), [paper](https://openreview.net/forum?id=XKOEQFKFdL). Generates pen trajectories conditioned on text and style. The repository says code is MIT while its pretrained weights follow the original CASIA-OLHWDB dataset license. French-cursive suitability remains unverified.
- **My Text in Your Handwriting (2016)** — Haines, Mac Aodha and Brostow, [paper and project](https://reality.tf.fau.de/projects/haines/haines16handwriting.html). Synthesizes handwriting images from an annotated handwriting sample, modeling contextual glyph choices, ligatures and spacing. The work is relevant to appearance and local letter context; its output is not by itself a recording of pen motion.
- **BRUSH / Decoupled Style Descriptors (2020)** — [research page](https://dsd.cs.brown.edu/). Explicitly models writer style and character style. BRUSH data and models trained on them are described as non-commercial; no assumption of MIT-compatible model distribution is justified.

## Local exploratory check

On 2026-12-16, ran the PenGPT NumPy inference entry on `InkCommons`, using the provided `sam` style and default deterministic generation, with one BLAS thread. Repository commit `2345402e36b941e5a08f12a62cc8ef81cbfb0022`; downloaded `hand.npz` SHA-256 `4470544dc428d1da41a7c5c6096652556b1dc6afc4c87d1ccd1ee62716153514`. It produced one SVG in 0.79 s on this machine. Local artifact: `/tmp/inkcommons-pengpt-sam.svg`.

Visual inspection shows an irregular connected hand with thin uniform strokes. It is not evidence of French-school handwriting; the I, k, joins, contrast, accuracy and stroke motion have not been accepted by a human reviewer. One word and one writer do not qualify the model. The output was not integrated, published, or included in the repository. Timing and pressure must not be presented as recorded.

## Proposed next investigation

1. Assemble a small, rights-cleared evaluation set of **actual handwritten images**, identifying modern French examples separately from historical calligraphy and typeset specimens.
2. Test image-to-trajectory reconstruction on those real images, checking full stroke order, missing loops, intersections and pen lifts visually; keep the exact image and an explicit inferred status.
3. For arbitrary text, compare a context-aware exemplar approach with a text-to-trajectory model. Check `I` to `n`, looped `k`, high `o` exits, repeated letters and complete words, including their animation, not merely a still silhouette.
4. Keep Rust/Python trajectory, layout and InkML export interfaces independent of any optional inference backend. Language is separate from the chosen writing tradition. Pressure and timing must remain unknown or explicitly synthetic where no measurements exist.
5. Assess model weights, training-data terms, resource use, offline execution and French-style coverage before shipping. A code license alone does not settle all of these questions.

## French handwriting image corpora

- [CATMuS modern](https://huggingface.co/datasets/CATMuS/modern): labeled scans including French handwritten lines across several centuries, with a CC BY 4.0 dataset card. It also contains printed and typewritten material, and its card warns that some writing-type labels may be wrong. Select and inspect individual modern handwritten samples; do not assume every row is handwriting. The dataset card lists text-to-image as an out-of-scope use; evaluate the intended use and individual source conditions before deriving a model.
- [RIMES ICDAR 2011 lines](https://zenodo.org/records/10805048): scans and transcripts of fictional handwritten French correspondence. Although the description calls the release permissive, its rights field explicitly states CC BY-NC 4.0. It is not unrestricted data for a commercial product or freely licensed model. The dataset contains static images, not recorded trajectories.

The single PenGPT `sam` test above was rejected in visual review: it does not meet the requested French-cursive appearance. Do not use it as an example of a successful solution.

## Contemporary French visual example

[CREMMA WIKIPEDIA](https://github.com/HTR-United/cremma-wikipedia) contains pages handwritten by volunteers, together with a printed prompt. Its CC BY 4.0 handwritten samples are more relevant to contemporary French than the historical calligraphic page. Inspect the image itself: a prompt or an image resembling cursive type is not evidence that the region is handwritten. A small cropped `Co` / `om` reference is in `tests/fixtures/handwriting/`; it has a high `o` to `m` join. The corpus contains static scans and cannot supply measured pen trajectories. The selected sample does not establish a model for `I` or `k`.
