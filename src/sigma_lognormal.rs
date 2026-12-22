//! Experimental Sigma-Lognormal trajectories from explicit synthetic commands.
//!
//! Each command contributes a lognormal speed profile and a continuously
//! turning direction. Their velocity vectors are superimposed in time. This
//! The optional text adapter plans chords from existing synthetic outlines; it
//! does not fit parameters to recorded handwriting.

use crate::{LayoutError, PenPoint};

/// A synthetic kinematic command. Time is in milliseconds except `mu`, the
/// logarithm of time in seconds. Angles are in radians in the output frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Primitive {
    pub onset_ms: f64,
    pub mu: f64,
    pub sigma: f64,
    pub length: f64,
    pub start_angle: f64,
    pub end_angle: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    TooLarge,
}

/// Errors while generating a word and approximating its existing motion.
#[derive(Debug, PartialEq, Eq)]
pub enum LayoutErrorSigma {
    Layout(LayoutError),
    Motion(Error),
}

// Normal CDF, using the Abramowitz-Stegun 26.2.17 polynomial; absolute
// approximation error is below 7.5e-8. Clamp the tails before evaluating.
fn normal_cdf(z: f64) -> f64 {
    if z <= -9.0 {
        return 0.0;
    }
    if z >= 9.0 {
        return 1.0;
    }
    let a = z.abs();
    let t = 1.0 / (1.0 + 0.231_641_9 * a);
    let poly = t
        * (0.319_381_530
            + t * (-0.356_563_782
                + t * (1.781_477_937 + t * (-1.821_255_978 + t * 1.330_274_429))));
    let upper = (-a * a / 2.0).exp() * poly / (2.0 * std::f64::consts::PI).sqrt();
    if z < 0.0 {
        upper
    } else {
        1.0 - upper
    }
}

impl Primitive {
    fn valid(self) -> bool {
        [
            self.onset_ms,
            self.mu,
            self.sigma,
            self.length,
            self.start_angle,
            self.end_angle,
        ]
        .iter()
        .all(|v| v.is_finite())
            && self.sigma >= 0.02
            && self.sigma <= 3.0
            && self.mu >= -20.0
            && self.mu <= 10.0
            && self.length > 0.0
            && self.length <= 1_000_000.0
            && self.onset_ms.abs() <= 3_600_000.0
            && self.start_angle.abs() <= 1_000_000.0
            && self.end_angle.abs() <= 1_000_000.0
    }

    fn progress(self, time_ms: f64) -> f64 {
        let elapsed = (time_ms - self.onset_ms) / 1000.0;
        if elapsed <= 0.0 {
            0.0
        } else {
            normal_cdf((elapsed.ln() - self.mu) / self.sigma)
        }
    }

    // Integrate an arc analytically with progress as the integration variable.
    fn displacement(self, time_ms: f64) -> (f64, f64) {
        let progress = self.progress(time_ms);
        let delta = self.end_angle - self.start_angle;
        if delta.abs() < 1e-8 {
            let distance = self.length * progress;
            return (
                distance * self.start_angle.cos(),
                distance * self.start_angle.sin(),
            );
        }
        let angle = self.start_angle + delta * progress;
        let scale = self.length / delta;
        (
            scale * (angle.sin() - self.start_angle.sin()),
            scale * (self.start_angle.cos() - angle.cos()),
        )
    }
}

/// Sample one pen-down motion, starting at `origin`, from a sum of synthetic
/// commands. The first point is a pen lift and later points are pen down.
/// Pressure is a fixed synthetic placeholder (0.5); `letter` is caller-supplied.
/// Separate calls are required for pen lifts; concatenate with explicit timing
/// offsets if a larger animation contains several motions.
pub fn sample(
    primitives: &[Primitive],
    origin: (f64, f64),
    duration_ms: f64,
    step_ms: f64,
    letter: u32,
) -> Result<Vec<PenPoint>, Error> {
    if primitives.is_empty()
        || !origin.0.is_finite()
        || !origin.1.is_finite()
        || !duration_ms.is_finite()
        || !step_ms.is_finite()
        || duration_ms <= 0.0
        || duration_ms > 3_600_000.0
        || step_ms < 0.001
        || primitives.iter().any(|p| !p.valid())
    {
        return Err(Error::InvalidInput);
    }
    let intervals = (duration_ms / step_ms).ceil();
    if primitives.len() > 256
        || intervals > 100_000.0
        || intervals * primitives.len() as f64 > 5_000_000.0
    {
        return Err(Error::TooLarge);
    }
    let initial: Vec<_> = primitives.iter().map(|p| p.displacement(0.0)).collect();
    let mut points = Vec::with_capacity(intervals as usize + 1);
    for i in 0..=intervals as usize {
        let time_ms = if i == intervals as usize {
            duration_ms
        } else {
            i as f64 * step_ms
        };
        let (mut x, mut y) = origin;
        for (primitive, &(x0, y0)) in primitives.iter().zip(&initial) {
            let (dx, dy) = primitive.displacement(time_ms);
            x += dx - x0;
            y += dy - y0;
        }
        if !x.is_finite() || !y.is_finite() {
            return Err(Error::InvalidInput);
        }
        points.push(PenPoint {
            x,
            y,
            pressure: 0.5,
            time_ms,
            letter,
            pen_down: u8::from(i != 0),
        });
    }
    Ok(points)
}

/// Approximate existing synthetic ink with straight Sigma-Lognormal commands.
///
/// Commands are initialized from sampled chords and original synthetic timing;
/// they can overlap in time. This is a geometric approximation, not a fitted
/// physiological model. The output preserves separate pen-down groups and their
/// original start/end times; it may differ in shape and uses synthetic constant
/// pressure. It does not modify the input.
pub fn approximate(points: &[PenPoint], step_ms: f64) -> Result<Vec<PenPoint>, Error> {
    if points.is_empty()
        || points.len() > 100_000
        || points[0].pen_down != 0
        || !step_ms.is_finite()
        || step_ms < 0.001
        || points.iter().any(|p| {
            !p.x.is_finite()
                || !p.y.is_finite()
                || !p.time_ms.is_finite()
                || p.time_ms < 0.0
                || p.pen_down > 1
        })
        || points.windows(2).any(|p| p[1].time_ms <= p[0].time_ms)
    {
        return Err(Error::InvalidInput);
    }
    let mut result = Vec::new();
    for stroke in points.chunk_by(|_, next| next.pen_down != 0) {
        let first = stroke[0];
        if stroke.len() == 1 {
            if result.len() >= 100_000 {
                return Err(Error::TooLarge);
            }
            result.push(PenPoint {
                pressure: 0.5,
                ..first
            });
            continue;
        }
        // Keep endpoints and letter boundaries as well as a bounded set of
        // evenly spaced samples. Every command covers one chord in this plan.
        let n = stroke.len();
        let limit = n.min(192);
        let mut indexes: Vec<usize> = (0..limit).map(|i| i * (n - 1) / (limit - 1)).collect();
        for i in 1..n {
            if stroke[i - 1].letter != stroke[i].letter {
                indexes.push(i - 1);
                indexes.push(i);
            }
        }
        indexes.sort_unstable();
        indexes.dedup();
        if indexes.len() > 257 {
            return Err(Error::TooLarge);
        }
        let mut commands = Vec::new();
        for pair in indexes.windows(2) {
            let a = stroke[pair[0]];
            let b = stroke[pair[1]];
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let length = dx.hypot(dy);
            if length <= 1e-12 {
                continue;
            }
            let duration = b.time_ms - a.time_ms;
            let angle = dy.atan2(dx);
            commands.push(Primitive {
                onset_ms: a.time_ms - first.time_ms,
                mu: (duration * 0.00025).ln(),
                sigma: 0.35,
                length,
                start_angle: angle,
                end_angle: angle,
            });
        }
        let duration = stroke[n - 1].time_ms - first.time_ms;
        if commands.is_empty() {
            // A stationary mark keeps its distinct capture endpoints and time.
            if result.len().saturating_add(2) > 100_000 {
                return Err(Error::TooLarge);
            }
            result.push(PenPoint {
                pressure: 0.5,
                ..first
            });
            let last = stroke[n - 1];
            result.push(PenPoint {
                pressure: 0.5,
                ..last
            });
            continue;
        }
        let mut generated = sample(
            &commands,
            (first.x, first.y),
            duration,
            step_ms,
            first.letter,
        )?;
        if result.len().saturating_add(generated.len()) > 100_000 {
            return Err(Error::TooLarge);
        }
        let last_index = generated.len() - 1;
        for (index, point) in generated.iter_mut().enumerate() {
            point.time_ms = if index == last_index {
                stroke[n - 1].time_ms
            } else {
                point.time_ms + first.time_ms
            };
            let source = stroke
                .partition_point(|p| p.time_ms <= point.time_ms)
                .saturating_sub(1);
            point.letter = stroke[source].letter;
        }
        result.extend(generated);
    }
    Ok(result)
}

/// Experimental text adapter: construct the ordinary Cursive trajectory and
/// approximate its physical strokes. This does not change `layout_text`.
pub fn layout_text(text: &str, seed: u64, step_ms: f64) -> Result<Vec<PenPoint>, LayoutErrorSigma> {
    let original = crate::layout_text(text, seed).map_err(LayoutErrorSigma::Layout)?;
    approximate(&original, step_ms).map_err(LayoutErrorSigma::Motion)
}
