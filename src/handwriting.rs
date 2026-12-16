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
}

/// Generate ordered paths by letter. The supported glyph set is intentionally
/// limited; unsupported characters are rejected rather than approximated.
pub fn layout_text(text: &str, seed: u64) -> Result<Vec<PenPoint>, LayoutError> {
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
    for (index, ch) in text.chars().enumerate() {
        if ch == ' ' {
            cursor_x += 0.48;
            baseline = 0.0;
            pen_is_down = false;
            continue;
        }
        // This provisional capital begins at its upper right.
        if ch == 'C' {
            pen_is_down = false;
        }
        let (advance, curves) = glyph(ch).ok_or(LayoutError::UnsupportedCharacter(ch))?;
        let stretch = 0.94 + next_random() * 0.12;
        let height = 0.96 + next_random() * 0.08;
        let target_baseline = (baseline * 0.55) + (next_random() - 0.5) * 0.07;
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
        for c in curves {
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
}
