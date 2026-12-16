# Recorded gesture research

The hand-drawn vector study does not meet the visual quality goal. A plausible silhouette and mathematically continuous joins do not establish an authentic writing gesture. Do not use the generated study as the opening of the video without visual approval.

## Candidate references

- [IBM-UB handwriting dataset](https://cubs.buffalo.edu/HWdata/): recorded pen trajectories, with a French section written by 200 people; data were converted to InkML. The public description provides line-level labels for the French section, not verified per-letter segmentation. Availability and rights for this project remain unverified. Do not import data before those are established.
- [BRUSH](https://dsd.cs.brown.edu/): online stroke sequences with per-point character labels. The project states non-commercial restrictions for both data and trained models, so it cannot be assumed suitable for an MIT-distributed model or commercial use. Its writing styles must also be assessed rather than assumed French.
- [DCOH-120K](https://github.com/SCUT-DLVCLab/DCOH-120K): trajectories with time, pressure and tilt, but access is restricted and the data are licensed CC BY-NC-ND for non-commercial research. It is not a source to bundle into this project.

## Practical direction

A voluntarily supplied InkML recording of `InkCommons` would allow the video to show a real gesture immediately and would supply an explicit style reference. Do not label reconstructed or generated pressure and timing as recorded. Inspect the actual trace format and available channels; missing pressure, tilt, or shared timing remain unknown. Playback can preserve the original strokes without requiring arbitrary-text generation.

For arbitrary text, collect authorized examples of isolated letters and contextual letter pairs in the target writing tradition. Record the text, writer and permission, trajectory channels, letter boundaries where they can be reliably annotated, and entry/exit context. Capture multiple examples to evaluate variation. A logical letter need not map one-to-one to a physical pen stroke; joins and deferred marks must be represented explicitly. Compare animation and shape against full words and require human review. Capturing a sample of one word alone does not establish a general handwriting model.

Until such references are available, the synthetic trajectory prototype remains a nonvalidated experiment. Profile selection should be independent of text language, as described in [writing profiles](writing-profiles.md).
