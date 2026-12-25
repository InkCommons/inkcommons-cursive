//! Writer style parameters, as measured by a graphometric style profile.
//!
//! A [`StyleProfile`] changes how a hand is written, not which letter forms
//! it uses. [`StyleProfile::NEUTRAL`] (the default) leaves every hand exactly
//! as it is drawn without a profile; the golden tests check this bit for bit.
//!
//! The engine does not read profile files. A caller maps a profile's
//! measures to these parameters, for example by fitting them so that the
//! engine's own ink measures like the profile.
use std::collections::BTreeMap;

/// Global style parameters. Factors are 1 and offsets 0 in the neutral style.
#[derive(Clone, Debug, PartialEq)]
pub struct GlobalStyle {
    /// Scale of the whole output, pen and layout units alike: the x-height
    /// relative to the hand's own. Timing does not change, so speed in
    /// x-heights per second is kept.
    pub size: f64,
    /// Stretch of every part higher than a quarter body above the body
    /// (ascenders, capitals, high marks), relative to the hand's own.
    pub ascender: f64,
    /// Stretch of every part lower than a quarter body below the baseline
    /// (descenders).
    pub descender: f64,
    /// Extra space after each letter, in body heights. Joins stretch to
    /// cross it; negative values tighten the writing.
    pub letter_spacing: f64,
    /// Angle of the baseline in degrees, positive when the line descends to
    /// the right.
    pub baseline_angle: f64,
    /// Separate scales for each random variation of the hand.
    pub jitter: Jitter,
    /// Factor on pen-up times between strokes.
    pub pause: f64,
    /// Factor on the slowdown in bends; 0 writes curves at the speed of
    /// straight lines.
    pub bend_slowdown: f64,
    /// Pressure along the normalised arc length of every stroke, sampled at
    /// equal steps from start to end. Divided by its mean, it multiplies the
    /// hand's pressure law. Empty keeps the hand's law.
    pub pressure_curve: Vec<f64>,
}

/// Scales of the hand's random variation, one per channel. Each multiplies
/// the hand's own amount, itself scaled by `CursiveOptions::variation`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jitter {
    /// Letter height.
    pub height: f64,
    /// Letter width.
    pub width: f64,
    /// Baseline drift between letters.
    pub baseline: f64,
    /// Slant of single letters.
    pub lean: f64,
    /// Smooth bending of letter shapes.
    pub bow: f64,
    /// Exit rhythm of joined letters.
    pub rhythm: f64,
    /// Relative variation of word spacing, from its own random stream.
    /// The hand has none: 0 is neutral.
    pub word_spacing: f64,
    /// Variation of letter templates along their modes, in standard
    /// deviations of the profile. Only letters with a template use it.
    pub shape: f64,
}

impl Jitter {
    pub const NEUTRAL: Self = Self {
        height: 1.,
        width: 1.,
        baseline: 1.,
        lean: 1.,
        bow: 1.,
        rhythm: 1.,
        word_spacing: 0.,
        shape: 1.,
    };
}

impl Default for Jitter {
    fn default() -> Self {
        Self::NEUTRAL
    }
}

impl GlobalStyle {
    pub const NEUTRAL: Self = Self {
        size: 1.,
        ascender: 1.,
        descender: 1.,
        letter_spacing: 0.,
        baseline_angle: 0.,
        jitter: Jitter::NEUTRAL,
        pause: 1.,
        bend_slowdown: 1.,
        pressure_curve: Vec::new(),
    };
}

impl Default for GlobalStyle {
    fn default() -> Self {
        Self::NEUTRAL
    }
}

/// One principal mode of a shape: a displacement of every mean point.
#[derive(Clone, Debug, PartialEq)]
pub struct Mode {
    /// Variance of the coefficient along this mode.
    pub variance: f64,
    /// Displacement per mean point, as many as the mean has.
    pub vector: Vec<(f64, f64)>,
}

/// Point distribution model of one stroke: points resampled at equal arc
/// length, in body heights, x from the letter's left edge, y up from the
/// baseline, without slant.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeModel {
    pub mean: Vec<(f64, f64)>,
    pub modes: Vec<Mode>,
}

impl ShapeModel {
    fn valid(&self) -> bool {
        let point = |&(x, y): &(f64, f64)| (-8.0..=8.).contains(&x) && (-6.0..=6.).contains(&y);
        (2..=128).contains(&self.mean.len())
            && self.mean.iter().all(point)
            && self.modes.len() <= 8
            && self.modes.iter().all(|m| {
                (0.0..=4.).contains(&m.variance)
                    && m.vector.len() == self.mean.len()
                    && m.vector.iter().all(point)
            })
    }

    /// The mean moved along each mode by a clamped normal coefficient.
    pub(crate) fn sample(&self, scale: f64, noise: &mut ExtraNoise) -> Vec<(f64, f64)> {
        let mut points = self.mean.clone();
        if scale == 0. {
            return points;
        }
        for mode in &self.modes {
            let b = noise.normal().clamp(-2.5, 2.5) * mode.variance.sqrt() * scale;
            for (p, v) in points.iter_mut().zip(&mode.vector) {
                p.0 += b * v.0;
                p.1 += b * v.1;
            }
        }
        points
    }
}

/// One way of writing a letter: its strokes in writing order.
#[derive(Clone, Debug, PartialEq)]
pub struct Allograph {
    /// Share of the letter's instances written this way.
    pub frequency: f64,
    pub strokes: Vec<ShapeModel>,
    /// Draw these strokes even when their structure differs from the hand's
    /// glyph, and for characters the hand lacks: the first stroke takes the
    /// incoming join, the others follow in order after a lift each, keeping
    /// their place on the first. Short later strokes above the body (dots,
    /// accents, bars) are marks, deferred like the hand's. The next letter
    /// joins on from the last body stroke when it ends low on the right, like
    /// an exit; otherwise the pen lifts after the letter.
    pub own_structure: bool,
}

/// How a writer joins one pair of letters.
#[derive(Clone, Debug, PartialEq)]
pub struct JoinStyle {
    /// Share of the pair's boundaries written without a pen lift. Below 1,
    /// the pen lifts where the hand would join, as often as the share says
    /// (without variation: when it is below one half). The profile cannot
    /// join letters that the hand writes apart.
    pub p_connect: f64,
    /// Height of the first letter's exit, in body heights.
    pub exit_height: Option<f64>,
    /// Height at the end of the second letter's incoming join.
    pub entry_height: Option<f64>,
    /// Path of the join from the exit at (0, 0) to the entry at (1, 0), y up,
    /// in chord lengths. Without it the hand's join is kept.
    pub curve: Option<ShapeModel>,
}

impl JoinStyle {
    fn valid(&self) -> bool {
        let height = |h: Option<f64>| h.is_none_or(|h| (-1.0..=3.).contains(&h));
        (0.0..=1.).contains(&self.p_connect)
            && height(self.exit_height)
            && height(self.entry_height)
            && self.curve.as_ref().is_none_or(ShapeModel::valid)
    }

    /// Whether to lift instead of joining, drawn from the join stream.
    pub(crate) fn lifts(&self, variation: f64, noise: &mut ExtraNoise) -> bool {
        if self.p_connect >= 1. {
            false
        } else if variation == 0. {
            self.p_connect < 0.5
        } else {
            (noise.next() + 1.) / 2. >= self.p_connect
        }
    }
}

/// One writer's style, or the pooled style of a population.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleProfile {
    pub global: GlobalStyle,
    /// Letter templates by character. A letter without one keeps the
    /// hand's form.
    ///
    /// When the number of strokes of an allograph matches the hand's glyph,
    /// the first is the main stroke, then as many of the shortest remaining
    /// strokes as the glyph has marks (dots, bars, accents) become those
    /// marks, and the others its extra strokes in order. Otherwise the
    /// hand's glyph is kept, unless the allograph has `own_structure`.
    pub letters: BTreeMap<char, Vec<Allograph>>,
    /// Join styles by pair of letters, in writing order.
    pub joins: BTreeMap<(char, char), JoinStyle>,
}

impl StyleProfile {
    pub const NEUTRAL: Self = Self {
        global: GlobalStyle::NEUTRAL,
        letters: BTreeMap::new(),
        joins: BTreeMap::new(),
    };

    /// The allograph to write: weighted by frequency, or the most frequent
    /// one without variation.
    pub(crate) fn allograph(
        &self,
        ch: char,
        variation: f64,
        noise: &mut ExtraNoise,
    ) -> Option<&Allograph> {
        let all = self.letters.get(&ch)?;
        if variation == 0. || all.len() == 1 {
            return all
                .iter()
                .reduce(|a, b| if b.frequency > a.frequency { b } else { a });
        }
        let total: f64 = all.iter().map(|a| a.frequency).sum();
        let mut pick = (noise.next() + 1.) / 2. * total;
        for a in all {
            if pick < a.frequency {
                return Some(a);
            }
            pick -= a.frequency;
        }
        all.last()
    }

    /// Whether some allograph of `ch` is drawn with its own structure.
    pub(crate) fn own(&self, ch: char) -> bool {
        self.letters
            .get(&ch)
            .is_some_and(|all| all.iter().any(|a| a.own_structure))
    }

    /// Whether every parameter is finite and in its range.
    pub fn valid(&self) -> bool {
        let g = &self.global;
        let j = &g.jitter;
        (0.25..=4.).contains(&g.size)
            && (0.4..=2.5).contains(&g.ascender)
            && (0.4..=2.5).contains(&g.descender)
            && (-0.3..=1.).contains(&g.letter_spacing)
            && (-10.0..=10.).contains(&g.baseline_angle)
            && [j.height, j.width, j.baseline, j.lean, j.bow, j.rhythm]
                .into_iter()
                .all(|v| (0.0..=4.).contains(&v))
            && (0.0..=0.5).contains(&j.word_spacing)
            && (0.0..=4.).contains(&j.shape)
            && (0.1..=5.).contains(&g.pause)
            && (0.0..=3.).contains(&g.bend_slowdown)
            && g.pressure_curve.len() <= 64
            && g.pressure_curve.iter().all(|v| (0.0..=10.).contains(v))
            && (g.pressure_curve.is_empty()
                || (g.pressure_curve.len() >= 2 && g.pressure_curve.iter().sum::<f64>() > 0.))
            && self.letters.values().all(|all| {
                !all.is_empty()
                    && all.len() <= 8
                    && all.iter().all(|a| {
                        a.frequency > 0.
                            && a.frequency <= 1.
                            && (1..=8).contains(&a.strokes.len())
                            && a.strokes.iter().all(ShapeModel::valid)
                    })
            })
            && self.joins.values().all(JoinStyle::valid)
    }

    /// Pressure factor at a fraction of a stroke's arc length.
    pub(crate) fn pressure_at(&self, s: f64) -> f64 {
        let c = &self.global.pressure_curve;
        if c.is_empty() {
            return 1.;
        }
        let mean = c.iter().sum::<f64>() / c.len() as f64;
        let at = s.clamp(0., 1.) * (c.len() - 1) as f64;
        let i = (at.floor() as usize).min(c.len() - 2);
        let t = at - i as f64;
        (c[i] * (1. - t) + c[i + 1] * t) / mean
    }

    /// Final display transform: size, then the baseline angle.
    pub(crate) fn place(&self, points: &mut [crate::PenPoint]) {
        let g = &self.global;
        if g.size != 1. {
            for p in points.iter_mut() {
                p.x *= g.size;
                p.y *= g.size;
            }
        }
        if g.baseline_angle != 0. {
            let tan = g.baseline_angle.to_radians().tan();
            for p in points.iter_mut() {
                p.y += p.x * tan;
            }
        }
    }
}

/// Random stream for variation the hands do not have, kept apart from the
/// layout's own stream so that a neutral profile changes nothing.
pub(crate) struct ExtraNoise(u64);

impl ExtraNoise {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }

    /// A second independent stream, for letter templates.
    pub(crate) fn letters(seed: u64) -> Self {
        Self(seed ^ 0xd1b5_4a32_d192_ed03)
    }

    /// A third independent stream, for joins.
    pub(crate) fn joins(seed: u64) -> Self {
        Self(seed ^ 0x2545_f491_4f6c_dd1d)
    }

    /// Standard normal, by the Box-Muller transform.
    pub(crate) fn normal(&mut self) -> f64 {
        let u = ((self.next() + 1.) / 2.).max(1e-12);
        let v = (self.next() + 1.) / 2.;
        (-2. * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
    }

    /// Uniform in [-1, 1].
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as f64 / u32::MAX as f64 * 2. - 1.
    }
}
