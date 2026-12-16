//! Ordered, letter-based vector trajectories for an experimental cursive hand.
use crate::letters::glyph;

/// One generated point. Coordinates use an abstract unit with a baseline at 0.
/// `pen_down == 0` is an explicit pen lift; pressure and timing are synthetic.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PenPoint {
    pub x: f64,
    pub y: f64,
    pub pressure: f64,
    pub time_ms: f64,
    pub letter: u32,
    pub pen_down: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LayoutError {
    Empty,
    TooLong,
    UnsupportedCharacter(char),
    InvalidOptions,
}

/// Synthetic style parameters. Slant is a horizontal shear in x-height units;
/// speed scales all elapsed times, including pen-up pauses.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursiveOptions {
    pub width: f64,
    pub slant: f64,
    pub variation: f64,
    pub speed: f64,
    pub word_spacing: f64,
    pub pressure_min: f64,
    pub pressure_max: f64,
}

impl Default for CursiveOptions {
    fn default() -> Self {
        Self {
            width: 1.0,
            slant: 0.0,
            variation: 1.0,
            speed: 1.0,
            word_spacing: 0.48,
            pressure_min: 0.18,
            pressure_max: 0.92,
        }
    }
}

impl CursiveOptions {
    fn valid(&self) -> bool {
        (0.5..=2.0).contains(&self.width)
            && (-0.5..=0.5).contains(&self.slant)
            && (0.0..=2.0).contains(&self.variation)
            && (0.1..=5.0).contains(&self.speed)
            && (0.1..=2.0).contains(&self.word_spacing)
            && (0.0..=1.0).contains(&self.pressure_min)
            && (0.0..=1.0).contains(&self.pressure_max)
            && self.pressure_min <= self.pressure_max
    }
}

/// Generate ordered paths by letter. The supported glyph set is intentionally
/// limited; unsupported characters are rejected rather than approximated.
pub fn layout_text(text: &str, seed: u64) -> Result<Vec<PenPoint>, LayoutError> {
    layout_text_with_options(text, seed, &CursiveOptions::default())
}

pub fn layout_text_with_options(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
) -> Result<Vec<PenPoint>, LayoutError> {
    if !options.valid() {
        return Err(LayoutError::InvalidOptions);
    }
    if text.trim().is_empty() {
        return Err(LayoutError::Empty);
    }
    if text.chars().count() > 128 {
        return Err(LayoutError::TooLong);
    }
    let mut random = seed;
    let mut next_random = || {
        random = random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((random >> 33) as f64) / (u32::MAX as f64 / 2.0)
    };
    let mut events = Vec::new();
    let mut cursor_x = 0.0;
    let mut baseline = 0.0;
    let mut time = 0.0;
    let mut last = (0.0, 0.0);
    let mut pen_is_down = false;
    let mut previous_was_o = false;
    for (index, ch) in text.chars().enumerate() {
        if ch == ' ' {
            cursor_x += options.word_spacing;
            baseline = 0.0;
            pen_is_down = false;
            previous_was_o = false;
            continue;
        }
        // This provisional capital begins at its upper right.
        if ch == 'C' {
            pen_is_down = false;
        }
        let (advance, curves) = glyph(ch).ok_or(LayoutError::UnsupportedCharacter(ch))?;
        let stretch = 1.0 + (next_random() - 0.5) * 0.12 * options.variation;
        let height = 1.0 + (next_random() - 0.5) * 0.08 * options.variation;
        let target_baseline = (baseline * 0.55) + (next_random() - 0.5) * 0.07 * options.variation;
        // The capital's first gesture begins at the top. A connected letter
        // starts at the preceding exit, which may be above the baseline (o).
        let start = if pen_is_down {
            last
        } else if ch == 'I' {
            (cursor_x + 0.13 * stretch, target_baseline - 0.95 * height)
        } else if ch == 'C' {
            (cursor_x + 0.62 * stretch, target_baseline - 0.80 * height)
        } else {
            (cursor_x, baseline)
        };
        if !pen_is_down {
            time += if events.is_empty() { 0.0 } else { 90.0 };
            events.push(PenPoint {
                x: start.0,
                y: start.1,
                pressure: 0.25,
                time_ms: time,
                letter: index as u32,
                pen_down: 0,
            });
        }
        last = start;
        // After the high exit of o, enter the first downstroke directly.
        // Repeating the baseline entry would create a dip and a second ascent.
        let skip_entry = previous_was_o && pen_is_down && matches!(ch, 'm' | 'n');
        for c in curves.iter().skip(usize::from(skip_entry)) {
            let p0 = last;
            let p1 = (cursor_x + c.0 * stretch, target_baseline + c.1 * height);
            let p2 = (cursor_x + c.2 * stretch, target_baseline + c.3 * height);
            let p3 = (cursor_x + c.4 * stretch, target_baseline + c.5 * height);
            for i in 1..=16 {
                let t = i as f64 / 16.0;
                let u = 1.0 - t;
                let x = u.powi(3) * p0.0
                    + 3.0 * u * u * t * p1.0
                    + 3.0 * u * t * t * p2.0
                    + t.powi(3) * p3.0;
                let y = u.powi(3) * p0.1
                    + 3.0 * u * u * t * p1.1
                    + 3.0 * u * t * t * p2.1
                    + t.powi(3) * p3.1;
                let dx = x - last.0;
                let dy = y - last.1;
                let distance = dx.hypot(dy);
                let down = if distance > 0.0 {
                    (dy / distance).max(0.0)
                } else {
                    0.0
                };
                let pressure = (0.18 + 0.74 * down.powf(1.2)).clamp(0.0, 1.0);
                time += distance * 260.0 + 0.2;
                events.push(PenPoint {
                    x,
                    y,
                    pressure,
                    time_ms: time,
                    letter: index as u32,
                    pen_down: 1,
                });
                last = (x, y);
            }
        }
        cursor_x += advance * stretch;
        baseline = target_baseline;
        pen_is_down = true;
        // A dot or crossbar is a separate, explicit pen lift, after the letter.
        if ch == 'i' || ch == 't' {
            let start = if ch == 'i' {
                (cursor_x - 0.21 * stretch, baseline - 0.73 * height)
            } else {
                (cursor_x - 0.45 * stretch, baseline - 0.46 * height)
            };
            let end = if ch == 'i' {
                (start.0 + 0.012, start.1 + 0.012)
            } else {
                (cursor_x - 0.06 * stretch, start.1)
            };
            time += 90.0;
            events.push(PenPoint {
                x: start.0,
                y: start.1,
                pressure: 0.55,
                time_ms: time,
                letter: index as u32,
                pen_down: 0,
            });
            time += (end.0 - start.0).hypot(end.1 - start.1) * 260.0 + 1.0;
            events.push(PenPoint {
                x: end.0,
                y: end.1,
                pressure: 0.55,
                time_ms: time,
                letter: index as u32,
                pen_down: 1,
            });
            pen_is_down = false;
        }
        previous_was_o = ch == 'o';
    }
    for event in &mut events {
        event.x = event.x * options.width - event.y * options.slant;
        event.time_ms /= options.speed;
        event.pressure = (options.pressure_min
            + (event.pressure - 0.18) / 0.74 * (options.pressure_max - options.pressure_min))
            .clamp(options.pressure_min, options.pressure_max);
    }
    Ok(events)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn word_has_explicit_capital_lift_and_ordered_letters() {
        let p = layout_text("InkCommons", 7).unwrap();
        assert_eq!(p.iter().filter(|x| x.pen_down == 0).count(), 2);
        assert_eq!(
            p.iter().filter(|x| x.pen_down == 0).nth(1).unwrap().letter,
            3
        );
        assert_eq!(p.last().unwrap().letter, 9);
        assert!(p
            .windows(2)
            .all(|p| p[1].letter >= p[0].letter && p[1].time_ms >= p[0].time_ms));
        assert!(p.iter().all(|p| (0.0..=1.0).contains(&p.pressure)));
        assert_eq!(p, layout_text("InkCommons", 7).unwrap());
        assert_ne!(p, layout_text("InkCommons", 8).unwrap());
    }

    #[test]
    fn capital_c_starts_high_and_joins_the_next_letter() {
        let p = layout_text("Co", 7).unwrap();
        assert!(p[0].y < -0.7);
        assert_eq!(p.iter().filter(|x| x.pen_down == 0).count(), 1);
        assert_eq!(p.last().unwrap().letter, 1);
    }
    #[test]
    fn dots_and_spaces_are_explicit_pen_lifts() {
        let p = layout_text("i i", 1).unwrap();
        assert_eq!(p.iter().filter(|p| p.pen_down == 0).count(), 4);
        assert_eq!(
            layout_text("?", 1),
            Err(LayoutError::UnsupportedCharacter('?'))
        );
    }

    #[test]
    fn high_o_exit_is_carried_into_the_next_letter() {
        let points = layout_text("om", 3).unwrap();
        let end = points.iter().rposition(|p| p.letter == 0).unwrap();
        let o_exit = points[end];
        let m_start = points[end + 1];
        assert!(o_exit.y < -0.3);
        assert_eq!(m_start.pen_down, 1);
        assert!((m_start.x - o_exit.x).hypot(m_start.y - o_exit.y) < 0.08);
    }

    #[test]
    fn bridges_retrace_the_first_downstroke_without_a_pen_lift() {
        let options = CursiveOptions {
            variation: 0.0,
            ..Default::default()
        };
        for letter in ["m", "n"] {
            let points = layout_text_with_options(letter, 0, &options).unwrap();
            assert_eq!(points.iter().filter(|p| p.pen_down == 0).count(), 1);
            let (top, bottom, return_top) = (points[16], points[32], points[48]);
            assert!(top.y < -0.4 && bottom.y.abs() < 0.01 && return_top.y < -0.4);
            assert!((bottom.x - top.x).abs() < 0.01);
            assert!(return_top.x > top.x);
        }
    }

    #[test]
    fn k_has_a_tall_loop_with_a_nearly_straight_downstroke() {
        let options = CursiveOptions {
            variation: 0.0,
            ..Default::default()
        };
        let k = layout_text_with_options("k", 0, &options).unwrap();
        let n = layout_text_with_options("n", 0, &options).unwrap();
        let min_y = |p: &[PenPoint]| p.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        assert!(min_y(&k) < min_y(&n) * 2.3);
        assert!((k[32].x - k[48].x).abs() < 0.03);
        assert_eq!(k.iter().filter(|p| p.pen_down == 0).count(), 1);
    }

    #[test]
    fn parameters_change_only_requested_channels_and_are_reproducible() {
        let base = CursiveOptions {
            variation: 0.0,
            ..Default::default()
        };
        let plain = layout_text_with_options("Co", 1, &base).unwrap();
        assert_eq!(plain, layout_text_with_options("Co", 42, &base).unwrap());
        let styled = CursiveOptions {
            slant: 0.2,
            speed: 2.0,
            pressure_min: 0.3,
            pressure_max: 0.6,
            ..base
        };
        let changed = layout_text_with_options("Co", 1, &styled).unwrap();
        for (a, b) in plain.iter().zip(&changed) {
            assert!((b.x - (a.x - a.y * 0.2)).abs() < 1e-10);
            assert_eq!(b.y, a.y);
            assert!((b.time_ms * 2.0 - a.time_ms).abs() < 1e-10);
            assert!((0.3..=0.6).contains(&b.pressure));
            assert_eq!(b.pen_down, a.pen_down);
        }
        assert_eq!(
            layout_text_with_options("Co", 1, &CursiveOptions { speed: 0.0, ..base }),
            Err(LayoutError::InvalidOptions)
        );
        assert_eq!(
            layout_text_with_options(
                "Co",
                1,
                &CursiveOptions {
                    slant: f64::NAN,
                    ..base
                }
            ),
            Err(LayoutError::InvalidOptions)
        );
    }
}
