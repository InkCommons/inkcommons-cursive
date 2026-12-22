# Experimental Sigma-Lognormal motion

This module provides an explicit kinematic building block for synthetic ink.
An experimental text adapter converts the existing synthetic letter paths into
a bounded plan of straight commands. It does not fit parameters to recorded
handwriting or change the default text and formula layouts. Consequently words
only use it when the adapter is explicitly requested.

A command has onset `t0` in milliseconds, `mu` (logarithm of time in seconds),
positive `sigma`, path length `D`, and starting and ending angles. For `t > t0`,
its scalar speed is the lognormal density scaled by `D`:

```text
v(t) = D / (sigma * sqrt(2*pi) * (t-t0))
       * exp(-((ln(t-t0) - mu)^2) / (2*sigma^2))
```

Here `t` and `t0` in the equation are in seconds. The direction turns from the
initial to the final angle according to the same cumulative lognormal. The
total velocity is the vector sum of all commands, including overlaps. The
implementation integrates each circular-arc command analytically and adds its
displacement; samples therefore follow the resulting superposition rather than
concatenating independent strokes. The normal CDF uses a documented numerical
approximation. One call generates one pen-down motion, with the first point
marked as pen-up; separate calls are needed for actual lifts.

```rust
use inkcommons_cursive::sigma_lognormal::{sample, Primitive};

let command = Primitive {
    onset_ms: 0.0, mu: -1.0, sigma: 0.4, length: 10.0,
    start_angle: 0.0, end_angle: 0.5,
};
let synthetic = sample(&[command], (0.0, 0.0), 1500.0, 10.0, 0)?;
# Ok::<(), inkcommons_cursive::sigma_lognormal::Error>(())
```

The caller supplies the origin, duration, sampling interval and semantic letter
index. The final time is included even if it is not a multiple of the interval.
Pressure is a constant synthetic placeholder, not a feature of this model or a
measurement. Input bounds and a work limit protect interactive callers. An
animation can stop before the long tail is complete; its endpoint is not
silently moved to the nominal target.

`sigma_lognormal::layout_text(text, seed, step_ms)` creates the ordinary
synthetic Cursive word, initializes straight commands from sampled chords and
the existing synthetic timing, and superimposes them for each physical stroke.
It preserves stroke start and end times and pen lifts, not every original point
or pressure value. Curves and joins are approximations, and a coarse sampling
interval may visibly degrade the result. It is an initial geometric heuristic,
not an estimated writer model or a validated action plan.

Before enabling this by default for ordinary Cursive text, a planner or fitter
must be qualified for intended letter shapes, joins, marks and lifts. Compare
against current geometry and, with appropriate consent and independent writers,
real trajectories. A still image cannot establish true stroke timing. Do not
label synthetic samples as recorded or infer an individual's physiology.

References: [Plamondon and Djioua, 2006](https://ftp.jcbuisson.dev/handwriting/Plamondon_Djioua_2006.pdf)
and [Plamondon et al., 2013](https://www.frontiersin.org/journals/psychology/articles/10.3389/fpsyg.2013.00945/full)
describe the vector superposition and kinematic formulation.
