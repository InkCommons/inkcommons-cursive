//! Writer style parameters, as measured by a graphometric style profile.
//!
//! A [`StyleProfile`] changes how a hand is written, not which letter forms
//! it uses. [`StyleProfile::NEUTRAL`] (the default) leaves every hand exactly
//! as it is drawn without a profile; the golden tests check this bit for bit.
//!
//! The engine does not read profile files. A caller maps a profile's
//! measures to these parameters, for example by fitting them so that the
//! engine's own ink measures like the profile.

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

/// One writer's style, or the pooled style of a population.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StyleProfile {
    pub global: GlobalStyle,
}

impl StyleProfile {
    pub const NEUTRAL: Self = Self {
        global: GlobalStyle::NEUTRAL,
    };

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
            && (0.1..=5.).contains(&g.pause)
            && (0.0..=3.).contains(&g.bend_slowdown)
            && g.pressure_curve.len() <= 64
            && g.pressure_curve.iter().all(|v| (0.0..=10.).contains(v))
            && (g.pressure_curve.is_empty()
                || (g.pressure_curve.len() >= 2 && g.pressure_curve.iter().sum::<f64>() > 0.))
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

    /// Uniform in [-1, 1].
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as f64 / u32::MAX as f64 * 2. - 1.
    }
}
