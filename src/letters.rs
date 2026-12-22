//! French cursive model. Coordinates are in body heights, positive upwards.
//! Each main path starts at the preceding exit, in the new letter's frame.
//! The last anchor sets the next origin. No blank advance between letters.
use crate::school::{EForm, LeadIn, LetterForms, RForm, SForm, ZForm};
use crate::FrenchHand::*;

pub(crate) type Point = (f64, f64);

pub(crate) struct Cubic(pub Point, pub Point, pub Point);

pub(crate) struct Glyph {
    pub start: Point,
    pub path: Vec<Cubic>,
    pub extra: Vec<crate::symbols::Stroke>,
    pub advance: Option<f64>,
    pub marks: Vec<(Point, Point)>,
}

impl Glyph {
    fn final_path(&mut self) -> &mut Vec<Cubic> {
        self.extra
            .last_mut()
            .map_or(&mut self.path, |(_, path)| path)
    }

    pub(crate) fn end(&self) -> Point {
        self.extra
            .last()
            .map_or(&self.path, |(_, path)| path)
            .last()
            .unwrap()
            .2
    }

    fn mid_height_exit(&mut self) {
        let (x, y) = self.end();
        let delta = 0.5 - y;
        // Some strokes already end on the join with a rising tangent.
        if delta == 0. {
            return;
        }
        if delta < 0. {
            // Let a high exit settle into a horizontal join.
            self.final_path().push(Cubic(
                (x + 0.10, y - 0.05),
                (x + 0.16, 0.5),
                (x + 0.29, 0.5),
            ));
            return;
        }
        self.final_path().push(Cubic(
            (x + 0.10, y + delta * 0.25),
            (x + 0.26, 0.5 - delta * 0.35),
            (x + 0.34, 0.5),
        ));
    }

    // End the preceding stroke on the left edge of the next bowl. The
    // restart is still at the upper right, with no ink across the lift.
    pub(crate) fn exit_to_round(&mut self, high: bool) {
        let path = self.final_path();
        let Some(&Cubic(_, (u, v), (x, y))) = path.last() else {
            return;
        };
        if high {
            // The hook already reaches the upper left of the bowl.
            // Approximate the arc between (0.26, 0.43) and (0.43, 0.84).
            self.advance = Some(x - 0.26 - (y - 0.43).max(0.).powi(2));
        } else {
            let reach = 0.43 - y;
            let scale = (0.4 * reach / (x - u).hypot(y - v)).min(0.6);
            path.push(Cubic(
                (x + scale * (x - u), y + scale * (y - v)),
                (x + reach * 0.75, 0.43 - reach * 0.44),
                (x + reach, 0.43),
            ));
            self.advance = Some(x + reach - 0.26);
        }
    }
}

pub(crate) fn base(ch: char) -> char {
    match ch {
        'À' | 'Â' | 'Ä' => 'A',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'Î' | 'Ï' => 'I',
        'Ô' | 'Ö' => 'O',
        'Ù' | 'Û' | 'Ü' => 'U',
        'Ç' => 'C',
        'Ÿ' => 'Y',
        'ÿ' => 'y',
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        #[cfg(feature = "multiscript")]
        _ => latin::base(ch),
        #[cfg(not(feature = "multiscript"))]
        _ => ch,
    }
}

pub(crate) fn round(ch: char) -> bool {
    matches!(base(ch), 'a' | 'c' | 'd' | 'g' | 'o' | 'q' | 'œ' | 'æ')
}

pub(crate) fn high(ch: char) -> bool {
    matches!(base(ch), 'o' | 'b' | 'v' | 'w' | 'V' | 'W')
}

pub(crate) fn glyph(
    forms: &LetterForms,
    ch: char,
    joined: bool,
    from_high: bool,
    terminal: bool,
    o_height: f64,
    rhythm: f64,
) -> Option<Glyph> {
    let hand = forms.hand;
    let school = forms.school.as_ref();
    let letter = base(ch);
    let ruling = school.and_then(|s| s.proportions);
    let eyelets = school.is_some_and(|s| s.eyelets);
    let mid = school.is_some_and(|s| s.mid_height_joins);
    let entry = school.map_or(LeadIn::Baseline, |s| s.entry(letter));
    let direct = !joined && entry == LeadIn::None;
    // Raising just the start point leaves the first handle below it.
    // Shorten the rise too, keeping the crest and all following curves.
    let short_rise =
        !joined && entry == LeadIn::MidHeight && school.is_some_and(|s| s.lead_in == LeadIn::Ecole);
    let approach = joined || (school.is_some() && !direct);
    let mut start = (0., if entry == LeadIn::MidHeight { 0.5 } else { 0. });
    let mut advance = None;
    let mut extend = true;
    let mut path = Vec::new();
    let mut second = None;
    let mut marks = Vec::new();
    let mut c = |x1, y1, x2, y2, x, y| path.push(Cubic((x1, y1), (x2, y2), (x, y)));
    // A round begins in the upper right. In connected writing approach it
    // along the outer arc, then reverse direction and close counterclockwise.
    if round(ch) && hand == Ronde && letter == 'o' {
        // Equal body width and height, closing at the top centre.
        start = (0.73, 1.0);
        if joined {
            c(
                0.19,
                if from_high { 0.91 } else { 0.40 },
                0.22,
                1.,
                0.73,
                1.,
            );
        }
        c(0.06, 1.0, 0.06, 0., 0.73, 0.);
        c(1.40, 0., 1.40, 1., 0.73, 1.);
    } else if mid && letter == 'o' {
        // Model A, plate 22. Retrace the approach, close the oval
        // counterclockwise, then descend into the short hook below.
        if approach {
            c(0.10, 0.76, 0.25, 1., 0.55, 1.);
        } else {
            start = (0.55, 1.);
        }
        c(0.29, 1., 0.20, 0.76, 0.20, 0.47);
        c(0.20, 0.16, 0.32, 0., 0.53, 0.);
        c(0.76, 0., 0.88, 0.25, 0.88, 0.56);
        c(0.88, 0.85, 0.77, 1., 0.55, 1.);
    } else if round(ch) {
        if !approach {
            start = (0.98, 0.86);
        } else if entry == LeadIn::None && !from_high {
            // Join at the left of the bowl and retrace the same arc.
            c(0.11, 0.23, 0.24, 0.32, 0.26, 0.43);
            c(0.28, 0.91, 0.76, 1.16, 0.98, 0.86);
        } else if from_high {
            c(0.26, 0.81, 0.62, 1.15, 0.98, 0.86);
        } else if mid {
            c(0.32, 0.95, 0.65, 1.12, 0.98, 0.86);
        } else {
            c(0.33, 0.30, 0.30, 0.98, 0.78, 0.98);
            c(0.86, 0.98, 0.93, 0.94, 0.98, 0.86);
        }
        c(0.76, 1.16, 0.28, 0.91, 0.26, 0.43);
        c(
            0.23,
            -0.17,
            0.87,
            -0.14,
            0.99,
            if letter == 'c' { 0.22 } else { 0.36 },
        );
        if letter != 'c' {
            c(1.03, 0.52, 1.04, 0.76, 0.98, 0.86);
        }
    }
    // A rising loop crosses its downstroke above the body of the letter.
    if matches!(letter, 'l' | 'k' | 'b' | 'h' | 'f') {
        let height = ruling.map_or(2.75, |p| p.upper_height);
        match hand {
            _ if letter == 'f' && school.is_some_and(|s| s.hooked_f()) => {
                // Model B, p. 24 and ductus p. 31: start on a hook turned to
                // the right, as high as t, then descend. The planner lifts
                // before this f, so it never has an entry stroke.
                let top = ruling.map_or(1.94, |p| p.t_height);
                start = (0.87, top - 0.05);
                c(0.83, top - 0.01, 0.78, top, 0.72, top);
                c(0.62, top, 0.55, top - 0.22, 0.55, top - 0.55);
            }
            _ if school.is_some_and(|s| !s.upper_loops) => {
                if direct {
                    start = (0.55, height);
                } else {
                    c(
                        0.30,
                        if from_high { 0.86 } else { 0.46 },
                        0.55,
                        0.75,
                        0.55,
                        1.,
                    );
                    c(0.55, 1., 0.55, height, 0.55, height);
                }
                c(0.55, height * 0.7, 0.55, 0.60, 0.55, 0.26);
            }
            _ if mid && letter == 'k' => {
                if direct {
                    start = (0.31, 1.);
                } else {
                    c(0.09, 0.65, 0.19, 0.88, 0.31, 1.);
                }
                let rise = height - 1.;
                c(0.80, 1. + 0.36 * rise, 0.84, height, 0.51, height);
                c(0.31, height, 0.31, 1. + 0.72 * rise, 0.31, 1.);
                c(0.31, 0.70, 0.31, 0.30, 0.31, 0.);
            }
            _ if ruling.is_some() || school.is_some_and(|s| s.broken_upper_loops) => {
                let broken = letter != 'k' && school.is_some_and(|s| s.broken_upper_loops);
                if direct {
                    start = (0.55, 1.);
                } else if broken {
                    c(0.20, 0.68, 0.31, 0.98, 0.55, 1.);
                }
                let rise = height - 1.;
                let first = if broken || direct {
                    (0.88, 1. + rise * 0.55)
                } else {
                    (0.53, if from_high { 0.93 } else { 0.55 })
                };
                c(first.0, first.1, 1.36, height, 0.82, height);
                c(0.51, height, 0.55, 1. + rise * 0.48, 0.55, 0.26);
            }
            Everyday => {
                c(
                    0.43,
                    if from_high { 0.90 } else { 0.45 },
                    1.04,
                    2.38,
                    0.68,
                    2.13,
                );
                c(0.45, 1.98, 0.52, 0.80, 0.55, 0.26);
            }
            Ronde | Anglaise
                if matches!(letter, 'k' | 'h') || (hand == Anglaise && letter == 'l') =>
            {
                // A narrow return along the stem, with a small lower loop for k.
                c(
                    0.30,
                    if from_high { 0.93 } else { 0.37 },
                    0.55,
                    1.14,
                    0.55,
                    2.43,
                );
                c(0.55, 1.81, 0.55, 0.64, 0.55, 0.26);
            }
            Manuscript => {
                c(
                    0.49,
                    if from_high { 1.02 } else { 0.53 },
                    0.36,
                    3.04,
                    1.04,
                    3.23,
                );
                c(1.22, 3.31, 1.13, 2.89, 0.74, 2.94);
                c(0.46, 2.74, 0.53, 0.69, 0.55, 0.26);
            }
            _ => {
                if direct {
                    start = (0.54, 1.);
                    c(0.80, 1.35, 1.18, 1.89, 1.14, 2.50);
                } else if from_high {
                    c(0.53, 0.93, 1.18, 1.89, 1.14, 2.50);
                } else {
                    c(0.54, 0.55, 1.18, 1.86, 1.14, 2.50);
                }
                c(1.09, 3.04, 0.55, 2.81, 0.54, 1.91);
                c(0.53, 1.38, 0.55, 0.80, 0.55, 0.26);
            }
        }
    }
    // Bottom turn. The next letter takes over while the pen is rising.
    let turn = |c: &mut dyn FnMut(f64, f64, f64, f64, f64, f64), x: f64| {
        c(x, -0.06, x + 0.19, -0.08, x + 0.39, 0.09);
    };
    // The school b, v and w rise to a point, then turn outwards.
    // Keep moving right through the hook so it cannot close on itself.
    let open_hook = |c: &mut dyn FnMut(f64, f64, f64, f64, f64, f64), x: f64| {
        c(x, -0.24, x + 0.65, -0.03, x + 0.66, 0.97);
        c(x + 0.70, 0.83, x + 0.83, 0.81, x + 1.01, 0.77);
    };
    let depth = ruling.map_or(1.63, |p| p.lower_depth);
    // Model B ends its unlooped descenders with a hook to the left.
    let left_hook = |c: &mut dyn FnMut(f64, f64, f64, f64, f64, f64), x: f64| {
        c(x, -depth, x - 0.31, -depth, x - 0.52, -depth);
    };
    let descend = |c: &mut dyn FnMut(f64, f64, f64, f64, f64, f64), x: f64| {
        if let Some(s) = school.filter(|s| !s.lower_loops) {
            let hooked = s.lower_hook;
            let stem = if hooked { -depth * 0.70 } else { -depth };
            c(x, 0.34, x, stem * 0.5, x, stem);
            if hooked {
                left_hook(c, x);
            }
            if !terminal && !s.no_join_after.contains(letter) {
                if hooked {
                    c(x - 0.31, -depth, x, -depth, x, stem);
                }
                c(x, stem * 0.5, x, -0.22, x, 0.);
                c(x + 0.13, 0., x + 0.27, 0.02, x + 0.39, 0.09);
            }
            return;
        }
        if ruling.is_some() {
            c(x, 0.11, x, -depth, x - 0.34, -depth);
            c(x - 0.99, -depth, x - 0.40, -depth * 0.34, x + 0.39, 0.09);
            return;
        }
        c(x, 0.11, x + 0.03, -1.03, x - 0.09, -1.42);
        c(x - 0.26, -1.97, x - 0.91, -1.56, x - 0.45, -0.90);
        c(x - 0.27, -0.62, x + 0.12, -0.19, x + 0.39, 0.09);
    };
    if let Some(s) = school.filter(|s| !s.lower_loops) {
        if matches!(letter, 'g' | 'j' | 'y' | 'f') && (terminal || s.no_join_after.contains(letter))
        {
            // A hooked f already ends on the right, with its bar.
            if letter != 'f' || !s.hooked_f() {
                advance = Some(match letter {
                    'j' => 0.65,
                    'f' => 0.90,
                    _ => 1.28,
                });
            }
            extend = false;
        }
    }
    // Connecting school initials have their own ornamental entries.
    // Historical and detached models keep their existing paths.
    let school_cap = hand == Ecole && school.is_some_and(|s| s.join_capitals);
    match letter {
        'C' | 'G' | 'L' | 'S' if school_cap => {
            // Turn back across the opening loop, then follow the stem.
            start = (0.18, 2.53);
            c(-0.19, 1.55, 1.84, 1.50, 1.74, 2.38);
            c(1.65, 3.04, 0.52, 2.78, 0.47, 1.81);
            match letter {
                'C' => {
                    c(0.39, 0.39, 0.61, -0.02, 1.19, 0.01);
                    c(1.54, 0.02, 1.75, 0.18, 1.86, 0.36);
                }
                'G' => {
                    c(0.35, -0.41, 1.46, -0.43, 1.67, 1.01);
                    c(1.69, 0.19, 1.82, -1.35, 1.17, -1.35);
                    c(0.32, -1.35, 1.57, -0.11, 2.10, 0.12);
                }
                'L' => {
                    c(0.47, 1.01, 0.63, 0.04, 0.23, 0.03);
                    c(-0.20, 0.02, 0.11, 0.70, 0.69, 0.37);
                    c(1.21, 0.07, 1.52, -0.19, 1.99, 0.16);
                }
                _ => {
                    c(0.43, 1.21, 1.97, 1.20, 1.65, 0.44);
                    c(1.43, -0.09, 0.28, -0.14, 0.24, 0.35);
                    c(0.23, 0.75, 0.62, 0.52, 0.86, 0.24);
                    c(1.12, -0.05, 1.59, -0.05, 1.98, 0.15);
                }
            }
        }
        'E' if school_cap => {
            start = (1.29, 2.07);
            c(1.94, 2.62, 1.09, 3.04, 0.55, 2.45);
            c(-0.01, 1.83, 0.89, 1.04, 1.09, 1.38);
            c(1.27, 1.71, 0.07, 1.41, 0.16, 0.59);
            c(0.23, -0.08, 1.22, -0.21, 1.76, 0.29);
        }
        'H' if school_cap => {
            start = (0.38, 2.04);
            c(-0.35, 2.62, 0.34, 2.90, 0.78, 2.66);
            c(0.62, 2.12, 0.94, -0.03, 0.37, 0.02);
            c(-0.16, 0.06, 0.08, 0.84, 1.12, 1.25);
            c(2.73, 1.89, 2.27, 3.23, 1.86, 2.58);
            c(1.63, 2.19, 1.74, 0.80, 1.78, 0.37);
            c(1.83, -0.03, 2.07, -0.07, 2.35, 0.15);
        }
        'M' | 'N' if school_cap => {
            start = (0.38, 0.77);
            c(-0.22, 0.55, 0.03, -0.20, 0.51, 0.07);
            c(0.88, 0.28, 0.73, 1.96, 0.74, 2.68);
            if letter == 'M' {
                c(1.01, 2.15, 1.44, 1.08, 1.56, 0.28);
                c(1.73, 1.13, 2.08, 2.07, 2.44, 2.68);
                c(2.36, 1.84, 2.27, 0.81, 2.36, 0.33);
                c(2.43, -0.05, 2.72, -0.05, 2.96, 0.15);
            } else {
                c(1.00, 2.12, 1.72, 0.84, 1.95, 0.07);
                c(1.92, 0.99, 1.81, 2.87, 2.31, 2.69);
                c(1.93, 2.77, 1.97, 0.99, 2.02, 0.36);
                c(2.04, -0.02, 2.29, -0.03, 2.49, 0.15);
            }
        }
        'T' if school_cap => {
            start = (0.18, 2.01);
            c(-0.17, 3.64, 2.39, 1.55, 2.22, 2.53);
            c(2.14, 2.94, 1.20, 2.86, 1.07, 2.03);
            c(0.97, 1.38, 1.28, 0.01, 0.54, 0.01);
            c(-0.05, 0.01, 0.46, 0.65, 0.78, 0.30);
            c(1.13, -0.08, 1.43, -0.03, 1.75, 0.16);
        }
        'V' | 'W' if school_cap => {
            start = (0.36, 1.99);
            c(-0.23, 2.52, 0.37, 3.10, 0.60, 2.39);
            c(0.73, 2.00, 0.37, 0.06, 1.04, 0.03);
            let d = if letter == 'W' {
                c(1.44, 0.01, 1.59, 1.23, 1.56, 2.49);
                c(1.54, 1.22, 1.40, 0.03, 2.00, 0.03);
                0.96
            } else {
                0.0
            };
            c(1.94 + d, 0.01, 2.02 + d, 2.68, 1.54 + d, 2.67);
            c(1.16 + d, 2.66, 1.63 + d, 2.05, 2.13 + d, 2.31);
            if !terminal {
                c(1.82 + d, 2.15, 1.83 + d, 1.16, 2.26 + d, 0.86);
            }
        }
        'I' if hand == Everyday => {
            start = (0.02, 2.03);
            c(0.32, 2.19, 0.84, 2.27, 1.14, 2.19);
            c(0.52, 2.17, 0.78, 1.39, 0.64, 0.23);
            c(0.61, -0.05, 0.08, -0.08, 0.11, 0.04);
            c(0.16, 0.21, 0.89, -0.03, 1.15, 0.10);
        }
        'I' if hand == Anglaise => {
            start = (0.04, 1.89);
            c(-0.15, 1.28, -0.93, 2.15, 0.02, 2.51);
            c(0.46, 2.68, 1.24, 2.48, 1.34, 2.87);
            c(1.14, 2.94, 1.09, 1.42, 1.01, 0.86);
            c(0.84, -0.43, -0.65, -0.09, -0.34, 0.45);
            c(-0.16, 0.74, 0.17, 0.37, -0.18, 0.29);
            c(0.09, 0.03, 0.88, -0.19, 1.43, 0.12);
        }
        'I' if hand == Ronde => {
            start = (0.15, 1.88);
            c(0.28, 1.93, 0.39, 2.11, 0.52, 2.38);
            c(0.61, 1.99, 1.11, 2.04, 1.34, 2.38);
            c(0.67, 1.82, 1.24, 1.20, 1.02, 0.49);
            c(0.75, -0.37, -0.06, 0.03, 0.14, 0.54);
            c(0.32, 0.94, 0.77, 0.56, 0.42, 0.36);
            c(0.58, 0.06, 1.11, -0.05, 1.52, 0.19);
        }
        'I' if hand == Manuscript => {
            start = (-0.47, 1.81);
            c(-0.86, 3.48, 2.71, 4.07, 1.52, 2.90);
            c(0.94, 2.34, -0.28, 2.58, 0.36, 2.98);
            c(1.13, 3.47, 1.25, 2.19, 1.06, 0.74);
            c(0.76, -1.47, -1.08, -1.34, -0.51, -0.38);
            c(-0.18, 0.15, 0.86, -0.21, 1.36, 0.16);
        }
        'I' => {
            start = (0.05, 2.08);
            c(0.42, 2.29, 0.46, 2.89, 0.15, 2.72);
            c(-0.15, 2.55, 0.15, 2.18, 1.05, 2.70);
            c(0.88, 2.39, 0.96, 1.06, 0.90, 0.53);
            c(0.79, -0.44, -0.16, 0.07, 0.24, 0.34);
            c(0.45, 0.48, 0.66, -0.21, 1.21, 0.09);
        }
        #[cfg(feature = "multiscript")]
        'ß' | 'ẞ' => {
            if joined {
                c(0.35, 0.44, 0.38, 1.08, 0.42, 1.66);
            }
            c(0.34, 2.54, 0.96, 2.96, 1.28, 2.56);
            c(1.63, 2.12, 1.04, 1.63, 0.75, 1.39);
            c(1.86, 1.19, 1.58, -0.17, 0.78, 0.11);
            c(0.5, 0.27, 0.89, -0.19, 1.65, 0.12);
        }
        'B' => {
            start = (0.1, 1.94);
            c(-0.32, 2.85, 0.66, 3.15, 0.58, 2.18);
            c(0.53, 1.5, 0.55, 0.28, 0.39, 0.04);
            c(0.53, 0.57, 0.44, 2.32, 0.81, 2.56);
            c(1.98, 3.39, 2.24, 1.34, 0.81, 1.29);
            c(2.43, 1.64, 2.11, -0.38, 0.71, 0.11);
            c(0.13, 0.41, 1.02, 0.53, 1.38, 0.14);
            c(1.71, -0.13, 1.96, 0.09, 2.13, 0.22);
        }
        'D' => {
            start = (0.14, 1.79);
            c(-0.25, 2.16, 0.46, 3.38, 0.64, 2.14);
            c(0.68, 1.39, 0.53, 0.47, 0.41, 0.07);
            c(-0.19, 0.44, 0.12, 2.83, 1.06, 2.74);
            c(2.7, 2.67, 2.13, -0.57, 0.56, 0.1);
            c(-0.02, 0.43, 0.53, 0.61, 1.11, 0.23);
            c(1.46, -0.03, 1.86, -0.05, 2.25, 0.23);
        }
        'E' => {
            start = (1.3, 2.0);
            c(1.96, 2.14, 1.42, 3.06, 0.74, 2.65);
            c(0.06, 2.28, 0.29, 1.27, 1.02, 1.39);
            c(-0.32, 1.35, -0.08, -0.61, 1.32, 0.13);
            c(1.47, 0.21, 1.57, 0.31, 1.7, 0.43);
        }
        'F' => {
            start = (0.07, 2.06);
            c(0.13, 3.25, 1.56, 2.13, 1.92, 2.82);
            c(1.58, 2.49, 0.96, 2.89, 0.93, 2.17);
            c(0.89, 0.72, 0.91, -0.28, 0.18, 0.08);
            c(-0.18, 0.3, 0.35, 0.6, 0.45, 0.23);
            c(0.5, -0.01, 1.12, 0.01, 1.44, 0.19);
        }
        'G' => {
            start = (1.51, 1.69);
            c(2.3, 2.27, 1.65, 3.2, 0.78, 2.51);
            c(-0.26, 1.7, 0.12, -0.44, 0.89, 0.08);
            c(1.46, 0.44, 1.58, 1.01, 1.59, 1.29);
            c(1.57, 0.68, 1.81, -1.32, 0.97, -1.25);
            c(0.23, -1.16, 1.18, -0.29, 2.09, 0.14);
        }
        'H' => {
            start = (0.04, 2.21);
            c(0.13, 3.02, 0.67, 2.93, 0.6, 2.18);
            c(0.54, 1.26, 0.56, 0.54, 0.44, 0.02);
            c(0.53, 0.91, 0.5, 1.35, 1.04, 1.37);
            c(2.22, 1.47, 2.27, 3.32, 1.86, 2.7);
            c(1.6, 2.31, 1.66, 0.91, 1.74, 0.31);
            c(1.81, -0.19, 2.07, -0.01, 2.28, 0.17);
        }
        'J' => {
            start = (0.13, 2.04);
            c(-0.09, 2.72, 0.53, 2.89, 1.37, 2.61);
            c(1.08, 2.89, 1.06, 1.09, 1.07, 0.24);
            c(1.13, -1.81, -0.45, -1.44, 0.09, -0.56);
            c(0.42, -0.01, 1.04, -0.39, 1.65, 0.17);
        }
        'K' => {
            start = (0.08, 2.09);
            c(-0.17, 2.62, 0.56, 3.29, 0.62, 2.22);
            c(0.63, 1.2, 0.57, 0.4, 0.48, 0.02);
            c(0.61, 0.44, 0.5, 1.13, 0.77, 1.31);
            c(1.6, 1.85, 1.61, 2.95, 2.1, 2.65);
            c(1.66, 2.77, 1.81, 1.74, 0.77, 1.31);
            c(1.62, 1.74, 1.45, -0.45, 2.27, 0.14);
        }
        'M' => {
            start = (0.03, 0.08);
            c(0.59, 0.19, 0.42, 2.31, 0.73, 2.66);
            c(0.97, 2.97, 1.31, 0.73, 1.47, 0.09);
            c(1.56, 0.91, 2.24, 2.48, 2.49, 2.68);
            c(2.49, 2.09, 2.31, 0.84, 2.4, 0.32);
            c(2.46, -0.11, 2.7, -0.06, 2.96, 0.16);
        }
        'N' => {
            start = (0.04, 0.09);
            c(0.48, -0.06, 0.42, 1.85, 0.51, 2.65);
            c(0.7, 2.96, 1.35, 0.5, 1.88, 0.04);
            c(1.85, 0.8, 1.84, 2.86, 2.31, 2.71);
            c(1.75, 2.8, 1.94, 0.54, 1.96, 0.27);
            c(1.98, 0.01, 2.2, -0.04, 2.41, 0.14);
        }
        'P' => {
            start = (0.08, 2.05);
            c(-0.18, 2.85, 0.73, 3.0, 0.62, 2.05);
            c(0.6, 1.54, 0.6, 0.35, 0.43, 0.02);
            c(0.58, 0.77, 0.39, 2.36, 0.92, 2.62);
            c(2.15, 3.27, 2.32, 0.74, 1.02, 1.13);
            c(0.53, 1.31, 0.47, -0.55, 1.89, 0.19);
        }
        'Q' => {
            start = (1.51, 2.52);
            c(0.84, 3.19, -0.21, 1.34, 0.36, 0.3);
            c(0.84, -0.63, 2.02, 0.69, 1.87, 1.93);
            c(1.74, 3.0, 0.86, 2.83, 0.92, 2.16);
            c(1.14, 2.77, 2.14, 0.91, 1.12, 0.21);
            c(0.4, -0.27, 0.12, 0.67, 0.77, 0.33);
            c(1.62, -0.11, 1.77, -0.69, 2.33, 0.12);
        }
        'R' => {
            start = (0.06, 2.05);
            c(-0.16, 2.75, 0.69, 3.13, 0.63, 2.15);
            c(0.62, 1.39, 0.59, 0.32, 0.49, 0.02);
            c(0.58, 0.56, 0.47, 2.34, 0.97, 2.62);
            c(2.18, 3.21, 2.17, 1.11, 0.79, 1.28);
            c(1.68, 1.47, 1.49, -0.5, 2.27, 0.14);
        }
        'S' => {
            start = (1.29, 1.97);
            c(1.94, 2.01, 1.67, 3.11, 0.74, 2.61);
            c(-0.8, 1.8, 2.27, 1.26, 1.35, 0.32);
            c(0.81, -0.25, -0.25, 0.0, 0.16, 0.52);
            c(0.46, 0.9, 0.57, 0.21, 0.99, 0.08);
            c(1.28, -0.02, 1.55, -0.02, 1.84, 0.19);
        }
        'T' => {
            start = (0.07, 2.08);
            c(0.07, 3.28, 1.69, 2.14, 2.18, 2.86);
            c(1.7, 2.44, 1.04, 2.91, 1.03, 2.12);
            c(1.01, 0.77, 1.04, -0.2, 0.44, 0.05);
            c(0.12, 0.19, 0.53, 0.63, 0.72, 0.26);
            c(0.88, -0.08, 1.32, -0.03, 1.66, 0.17);
        }
        'U' => {
            start = (0.05, 2.05);
            c(-0.19, 2.54, 0.67, 3.12, 0.58, 2.22);
            c(0.54, 1.56, 0.13, -0.35, 1.06, 0.06);
            c(1.66, 0.32, 1.77, 1.65, 1.82, 2.6);
            c(1.81, 2.01, 1.72, 0.72, 1.8, 0.27);
            c(1.86, -0.11, 2.08, -0.01, 2.32, 0.14);
        }
        'V' => {
            start = (0.03, 2.01);
            c(-0.17, 2.63, 0.61, 3.0, 0.67, 2.18);
            c(0.73, 1.39, 0.85, 0.43, 1.14, 0.03);
            c(1.66, 0.55, 2.3, 2.92, 1.82, 2.65);
            c(1.55, 2.45, 1.66, 1.14, 2.24, 0.86);
        }
        'W' => {
            start = (0.03, 2.01);
            c(-0.15, 2.64, 0.57, 3.09, 0.58, 2.13);
            c(0.58, 1.76, 0.47, 0.42, 0.82, 0.02);
            c(1.31, 0.27, 1.43, 1.74, 1.54, 2.37);
            c(1.57, 1.6, 1.49, 0.31, 1.95, 0.04);
            c(2.53, 0.34, 3.04, 2.98, 2.61, 2.65);
            c(2.26, 2.35, 2.46, 1.09, 3.1, 0.83);
        }
        'X' => {
            start = (0.02, 2.21);
            c(0.62, 3.97, 1.1, 0.74, 1.24, 0.37);
            c(1.44, -0.19, 1.83, -0.04, 2.07, 0.21);
        }
        'Y' => {
            start = (0.06, 2.08);
            c(-0.06, 2.79, 0.69, 3.08, 0.56, 2.03);
            c(0.19, -0.79, 1.63, 0.02, 1.78, 2.58);
            c(1.76, 0.9, 1.94, -1.59, 0.9, -1.27);
            c(0.07, -1.02, 1.56, -0.14, 2.2, 0.14);
        }
        'Z' => {
            start = (0.12, 2.05);
            c(0.33, 3.11, 1.14, 2.23, 1.85, 2.65);
            c(1.46, 1.95, 0.61, 0.73, 0.17, 0.02);
            c(0.71, 0.61, 1.47, -0.38, 2.06, 0.22);
        }
        'Œ' => {
            start = (1.54, 2.28);
            c(1.11, 3.15, 0.09, 2.54, 0.1, 1.21);
            c(0.11, -0.46, 1.41, -0.31, 1.58, 1.12);
            c(1.64, 1.59, 1.6, 2.22, 1.6, 2.61);
            c(1.59, 2.04, 1.53, 0.98, 1.6, 0.29);
            c(1.66, -0.15, 2.56, -0.02, 2.88, 0.33);
        }
        'Æ' => {
            start = (0.04, 0.06);
            c(0.47, 0.35, 1.11, 2.09, 1.73, 2.62);
            c(1.71, 1.95, 1.63, 0.79, 1.71, 0.27);
            c(1.76, -0.13, 2.6, -0.05, 3.0, 0.33);
        }
        'O' => {
            start = (1.51, 2.52);
            c(1.02, 3.10, 0.12, 2.09, 0.21, 0.87);
            c(0.30, -0.73, 1.93, -0.02, 1.88, 1.88);
            c(1.85, 2.97, 1.02, 2.78, 1.16, 1.91);
            c(1.29, 1.09, 1.94, 0.39, 2.26, 0.21);
        }
        'A' => {
            // The ornament belongs to the entry. Only the connecting stroke
            // leaves the right leg, and the crossbar has its own pen lift.
            start = (0.32, 0.87);
            c(-0.06, 0.63, -0.02, 0.01, 0.33, 0.01);
            c(0.73, 0.01, 1.03, 1.76, 1.44, 2.64);
            c(1.62, 1.92, 1.94, 0.49, 2.04, 0.05);
            if !terminal {
                c(2.08, -0.09, 2.28, 0.02, 2.45, 0.20);
            }
            marks.push(((0.72, 1.11), (1.95, 1.15)));
        }
        'C' if hand == Everyday => {
            start = (1.34, 1.85);
            c(1.12, 2.66, 0.02, 1.92, 0.14, 0.67);
            c(0.20, -0.03, 0.67, -0.23, 1.36, 0.21);
        }
        'C' if hand == Anglaise => {
            start = (0.21, 1.68);
            c(-0.88, 1.42, -0.34, 2.77, 1.02, 2.80);
            c(2.21, 2.82, 1.64, 1.66, 1.23, 1.76);
            c(0.79, 1.88, 1.95, 2.66, 1.41, 2.63);
            c(0.18, 2.52, -0.25, 0.05, 0.80, 0.0);
            c(1.26, -0.05, 1.66, 0.23, 1.94, 0.54);
        }
        'C' if hand == Ronde => {
            start = (1.97, 0.92);
            c(1.56, 0.44, 0.39, 0.88, 0.42, 1.61);
            c(0.45, 2.61, 2.55, 2.54, 2.02, 1.63);
            c(1.90, 1.43, 1.61, 1.39, 1.54, 1.57);
            c(1.26, 2.77, -0.12, 1.66, 0.34, 0.60);
            c(0.60, -0.03, 1.47, -0.14, 2.03, 0.28);
        }
        'C' if hand == Manuscript => {
            start = (1.48, 2.54);
            c(1.51, 2.96, 2.38, 3.53, 2.03, 2.68);
            c(1.82, 2.18, 0.06, 2.08, 0.43, 2.87);
            c(0.60, 3.24, 1.78, 3.24, 1.41, 3.09);
            c(-0.24, 2.42, -0.24, -0.05, 0.95, -0.06);
            c(1.48, -0.05, 1.66, 0.07, 1.96, 0.39);
        }
        'C' => {
            start = (1.33, 1.86);
            c(1.80, 1.98, 1.88, 2.87, 1.22, 2.73);
            c(0.25, 2.54, -0.04, 0.89, 0.36, 0.28);
            c(0.62, -0.13, 1.16, -0.11, 1.54, 0.22);
        }
        'L' if hand == Manuscript => {
            start = (-0.22, 1.26);
            c(-0.89, 2.81, 2.15, 4.24, 1.72, 2.86);
            c(1.45, 2.06, 0.82, 2.83, 1.38, 3.10);
            c(0.22, 2.78, 1.10, 0.24, 0.01, -0.13);
            c(-0.77, -0.35, -0.15, 0.64, 0.64, 0.12);
            c(1.24, -0.24, 1.71, -0.10, 2.02, 0.26);
        }
        'L' if hand == Everyday => {
            start = (0.80, 2.18);
            c(0.53, 1.38, 0.42, 0.18, 0.11, 0.10);
            c(0.03, 0.49, 0.96, -0.29, 1.51, 0.13);
        }
        'L' if hand == Ronde => {
            start = (1.34, 1.84);
            c(1.54, 2.59, 0.53, 2.49, 0.49, 1.62);
            c(0.46, 0.92, 0.64, 0.28, 0.09, 0.01);
            c(0.72, 0.53, 1.14, -0.24, 1.56, 0.28);
        }
        'L' => {
            start = (0.13, 1.29);
            c(1.81, 1.56, 1.79, 3.19, 1.08, 2.65);
            c(0.57, 2.28, 1.04, 0.42, 0.38, 0.09);
            c(-0.25, -0.22, 0.04, 0.58, 0.70, 0.23);
            c(1.14, 0.01, 1.34, -0.14, 1.67, 0.09);
        }
        'm' | 'n' if hand == Ronde => {
            let count = if letter == 'm' { 3 } else { 2 };
            for i in 0..count {
                let x = 0.28 + 0.78 * i as f64;
                if i == 0 {
                    c(
                        0.17,
                        if from_high { 0.86 } else { 0.28 },
                        0.21,
                        0.91,
                        x,
                        1.00,
                    );
                }
                c(x, 0.68, x - 0.04, 0.05, x + 0.06, 0.04);
                if i + 1 < count {
                    c(x + 0.31, 0.00, x + 0.72, 0.78, x + 0.78, 1.00);
                } else {
                    c(x + 0.32, -0.07, x + 0.66, 0.12, x + 0.79, 0.34);
                }
            }
        }
        'm' | 'n' | 'h' if mid => {
            // The short attack and the shoulder are distinct movements.
            // Keep the first stem vertical and give both arches the same span.
            let mut x = if letter == 'h' { 0.55 } else { 0.17 };
            if letter == 'h' {
                c(x, 0.18, x, 0.09, x, 0.);
            } else {
                if direct {
                    start = (x, 1.);
                } else {
                    c(0.06, 0.66, 0.12, 0.84, x, 1.);
                }
                c(x, 0.67, x, 0.33, x, 0.);
            }
            let arches = if letter == 'm' { 2 } else { 1 };
            for i in 0..arches {
                c(x, 0.46, x + 0.19, 1., x + 0.54, 1.);
                x += 0.71;
                c(x, 1., x, 0.82, x, 0.60);
                if i + 1 < arches {
                    c(x, 0.40, x, 0.20, x, 0.);
                }
            }
            c(x, 0.22, x - 0.02, 0., x + 0.14, 0.);
            c(x + 0.30, 0., x + 0.45, 0.27, x + 0.53, 0.50);
        }
        'm' | 'n' | 'h' => {
            let mut x = if letter == 'h' { 0.55 } else { 0.49 };
            if letter != 'h' {
                if direct {
                    start = (x, 0.98);
                } else if from_high {
                    c(0.14, o_height + 0.03, x + 0.04, 1.18, x, 0.69);
                } else {
                    if short_rise {
                        c(0.10, 0.72, 0.21, 0.96, 0.37, 0.97);
                    } else {
                        c(0.18, 0.32, 0.21, 0.96, 0.37, 0.97);
                    }
                    c(0.51, 0.98, x, 0.79, x, 0.69);
                }
            }
            c(x, 0.56, x - 0.01, 0.17, x, 0.0);
            let arches = if letter == 'm' { 2 } else { 1 };
            for i in 0..arches {
                let peak = 0.97 + if i == 0 { rhythm } else { -rhythm };
                let span = match hand {
                    Everyday => 0.78,
                    Manuscript => 0.52,
                    Anglaise => 0.74,
                    _ => 0.66,
                };
                let w = span + if i == 0 { -rhythm } else { rhythm };
                let shoulder = match hand {
                    Everyday => 0.30,
                    Manuscript => 0.69,
                    Anglaise => 0.22,
                    _ => 0.53,
                };
                c(
                    x,
                    shoulder,
                    x + 0.14,
                    peak,
                    x + if hand == Connected { 0.43 } else { w * 0.65 },
                    peak,
                );
                c(
                    x + w + 0.05,
                    peak,
                    x + w,
                    0.53,
                    x + w,
                    if i + 1 == arches { 0.26 } else { 0.0 },
                );
                x += w;
            }
            turn(&mut c, x);
        }
        'k' if school.is_some_and(|s| !s.upper_loops) => {
            c(0.55, 0.15, 0.55, 0.08, 0.55, 0.);
            c(0.55, 0.15, 0.55, 0.32, 0.55, 0.45);
            c(0.75, 0.63, 0.94, 0.81, 1.14, 1.);
            c(0.99, 0.86, 0.84, 0.72, 0.69, 0.58);
            c(0.95, 0.18, 1.03, -0.19, 1.43, 0.12);
        }
        'k' if mid => {
            c(0.31, 0.54, 0.59, 1., 0.88, 1.);
            c(1.22, 1., 1.16, 0.48, 0.31, 0.48);
            c(0.50, 0.31, 0.66, 0., 0.89, 0.);
            c(1.06, 0., 1.23, 0.27, 1.31, 0.50);
        }
        'k' => {
            c(0.55, 0.13, 0.55, 0.04, 0.55, 0.);
            c(0.55, 0.54, 0.77, 1.02, 1.08, 1.00);
            c(1.41, 0.98, 1.23, 0.49, 0.60, 0.49);
            c(1.20, 0.53, 1.01, -0.23, 1.57, 0.09);
        }
        'l' => turn(&mut c, 0.55),
        'b' if school.is_some_and(|s| !s.upper_loops && !s.eyelets) => {
            c(0.55, 0.14, 0.55, 0.06, 0.55, 0.);
            c(0.55, 1.27, 1.29, 1.30, 1.26, 0.57);
            c(1.24, 0.13, 0.89, 0., 0.55, 0.);
            c(0.90, 0., 1.29, 0., 1.52, 0.17);
        }
        'b' if school.is_some() && !eyelets => open_hook(&mut c, 0.55),
        'b' => {
            c(0.55, -0.32, 1.27, 0.17, 1.17, 0.88);
            c(1.14, 1.15, 0.80, 0.69, 1.45, 0.84);
        }
        'f' if school.is_some_and(|s| s.hooked_f()) => {
            // Stem and left hook as for g, j and y (p. 31), then the bar at
            // body height, left to right. The next letter joins from its end.
            let hooked = school.is_some_and(|s| s.lower_hook);
            let stem = if hooked { -depth * 0.70 } else { -depth };
            c(0.55, 0.60, 0.55, stem * 0.5, 0.55, stem);
            if hooked {
                left_hook(&mut c, 0.55);
            }
            second = Some(((0.30, 1.), vec![Cubic((0.55, 1.), (0.81, 1.), (1.06, 1.))]));
        }
        'f' if school.is_some_and(|s| !s.lower_loops) => {
            c(0.55, 0., 0.55, -depth * 0.5, 0.55, -depth);
            if advance.is_none() {
                c(0.55, -depth * 0.5, 0.55, -0.12, 0.55, 0.);
                c(0.71, -0.04, 0.89, -0.04, 1.09, 0.09);
            }
            marks.push(((0.18, 1.), (0.95, 1.)));
        }
        'f' if mid && ruling.is_some() => {
            // Model A, pp. 17 and 22: the narrow lower loop rises on the
            // right and closes on the stem near half the body height. The
            // exit dips, then leaves at mid-height.
            c(0.55, -depth * 0.6, 0.55, -depth, 0.78, -depth);
            c(1.02, -depth, 0.97, -0.05, 0.55, 0.46);
            c(0.66, 0.30, 0.86, 0.30, 0.99, 0.50);
        }
        'f' if ruling.is_some() => {
            c(0.55, -depth * 0.6, 0.55, -depth, 0.80, -depth);
            c(1.28, -depth, 1.07, -0.27, 0.55, 0.);
            c(0.71, -0.04, 0.89, -0.04, 1.09, 0.09);
        }
        'f' => {
            c(0.55, -0.84, 0.45, -2.16, 0.92, -1.49);
            c(1.21, -1.02, 0.92, -0.26, 0.55, 0.);
            c(0.71, -0.04, 0.89, -0.04, 1.09, 0.09);
        }
        'o' if mid => {
            c(0.77, 1., 0.88, 0.85, 0.88, 0.56);
            c(0.88, o_height * 0.52, 0.93, 0.39, 1., 0.39);
            c(1.07, 0.39, 1.11, 0.43, 1.14, 0.50);
        }
        'o' if school.is_some() => {
            c(1.05, 0.78, 1.19, o_height + 0.02, 1.36, o_height);
        }
        'o' if hand == Ronde => {
            c(1.02, 1., 1.21, o_height - 0.14, 1.41, o_height);
        }
        'o' if hand == Anglaise => {
            c(0.87, 1.20, 0.54, 0.97, 0.87, 0.82);
            c(1.01, 0.76, 1.23, o_height - 0.06, 1.34, o_height);
        }
        'o' => {
            c(1.04, 0.79, 1.15, o_height - 0.03, 1.26, o_height);
        }
        'œ' | 'æ' => {
            // The bowl and the e share a stem. Keep both in one gesture.
            if letter == 'æ' {
                c(1.02, 0.64, 1.0, 0.38, 1.01, 0.12);
                c(1.0, 0.43, 1.11, 0.55, 1.22, 0.57);
            } else {
                c(1.04, 0.68, 1.09, 0.59, 1.22, 0.57);
            }
            c(1.46, 0.55, 1.85, 0.84, 1.55, 0.98);
            c(1.23, 1.15, 0.95, 0.59, 1.14, 0.26);
            c(1.26, -0.05, 1.63, -0.06, 1.91, 0.16);
        }
        'a' | 'd' => {
            if letter == 'd' {
                if let Some(p) = ruling {
                    c(1.01, 1., 1.01, p.d_height, 1.01, p.d_height);
                } else {
                    c(0.99, 1.07, 1.03, 1.74, 1.02, 1.94);
                }
            }
            c(1.01, 0.67, 1.00, 0.56, 1.01, 0.26);
            turn(&mut c, 1.01);
        }
        'g' if hand == Manuscript => {
            c(1.07, 0.37, 1.03, -1.23, 0.62, -1.63);
            c(-0.06, -2.36, -1.67, -1.99, -0.75, -1.37);
            c(-0.21, -1.02, 0.82, -0.25, 1.38, 0.12);
        }
        'q' if school.is_some() => {
            // Return along the stem to carry on into u without a lift.
            c(1.01, 0.71, 1.01, 0.35, 1.01, -0.16);
            let (a, b) = ruling.map_or((-0.65, -1.14), |_| (-depth * 0.45, -depth * 0.73));
            c(1.01, a, 1.01, b, 1.01, -depth);
            if !terminal {
                c(1.01, b, 1.01, a, 1.01, -0.16);
                c(1.01, 0.08, 1.22, -0.06, 1.40, 0.09);
            }
        }
        'g' | 'q' => {
            if letter == 'g' {
                let stem = if school.is_some_and(|s| !s.lower_loops) {
                    0.98
                } else {
                    1.01
                };
                descend(&mut c, stem);
            } else {
                c(1.04, 0.53, 1.00, -1.12, 1.02, -1.63);
            }
        }
        'c' => {
            if ch == 'ç' {
                marks.push(((0.62, 0.0), (0.52, -0.21)));
                marks.push(((0.52, -0.21), (0.71, -0.33)));
                marks.push(((0.71, -0.33), (0.44, -0.52)));
            }
        }
        'e' if school.is_some_and(|s| s.e_form == EForm::Broken) => {
            if direct {
                start = (0.24, 0.52);
            } else {
                c(
                    0.08,
                    if from_high { 0.67 } else { 0.49 },
                    0.18,
                    0.42,
                    0.24,
                    0.52,
                );
            }
            c(0.50, 0.52, 0.88, 0.54, 0.82, 0.82);
            c(0.76, 1.13, 0.24, 1., 0.24, 0.52);
            c(0.24, 0.04, 0.59, -0.12, 0.98, 0.12);
        }
        'e' => {
            if direct {
                start = (0.21, 0.52);
                c(0.45, 0.55, 0.77, 0.65, 0.67, 0.87);
            } else if from_high && school.is_some() {
                c(0.18, 0.70, 0.21, 0.57, 0.43, 0.57);
                c(0.62, 0.57, 0.74, 0.71, 0.67, 0.87);
            } else if from_high {
                c(0.22, 0.63, 0.81, 0.53, 0.67, 0.87);
            } else {
                c(0.46, 0.42, 0.77, 0.65, 0.67, 0.87);
            }
            c(0.53, 1.19, 0.10, 0.77, 0.25, 0.29);
            c(0.34, -0.03, 0.59, -0.10, 0.91, 0.09);
        }
        'i' | 'j' | 'u' | 't' | 'y' | 'v' | 'w' => {
            let top = if letter == 't' {
                ruling.map_or(1.94, |p| p.t_height)
            } else {
                0.98
            };
            if direct {
                start = (0.43, top);
            } else if mid && matches!(letter, 'v' | 'w') {
                c(0.15, 0.84, 0.43, 1.24, 0.43, 0.85);
            } else if school.is_some() && entry != LeadIn::None && matches!(letter, 'v' | 'w') {
                c(
                    0.18,
                    if short_rise {
                        0.82
                    } else if from_high {
                        0.80
                    } else {
                        0.36
                    },
                    0.17,
                    0.98,
                    0.34,
                    0.98,
                );
                c(0.43, 0.98, 0.43, 0.92, 0.43, 0.85);
            } else if mid {
                c(0.18, 0.72, 0.37, top - 0.22, 0.43, top);
            } else if from_high {
                c(0.24, 0.84, 0.36, top - 0.03, 0.43, top);
            } else {
                c(0.22, 0.28, 0.41, top * 0.78, 0.43, top);
            }
            if letter != 'j' {
                c(0.43, 0.80, 0.42, 0.49, 0.43, 0.26);
            }
            if matches!(letter, 'u' | 'w' | 'y') {
                c(0.44, -0.26, 1.07, -0.03, 1.10, 0.99);
                if letter != 'y' {
                    c(1.10, 0.73, 1.09, 0.46, 1.10, 0.26);
                }
            }
            match letter {
                'j' => descend(&mut c, 0.43),
                'y' => descend(&mut c, 1.10),
                'v' | 'w' => {
                    let x = if letter == 'w' { 1.10 } else { 0.43 };
                    if school.is_some() && !eyelets {
                        open_hook(&mut c, x);
                    } else {
                        c(x, -0.26, x + 0.69, 0.01, x + 0.63, 0.91);
                        c(x + 0.62, 1.12, x + 0.36, 0.69, x + 0.92, 0.84);
                    }
                }
                'u' => turn(&mut c, 1.10),
                _ => turn(&mut c, 0.43),
            }
            if matches!(ch, 'i' | 'j') {
                let dot = ruling.map_or(1.54, |p| (p.upper_height + 1.) / 2.);
                marks.push(((0.43, dot), (0.42, dot - 0.05)));
            } else if ch == 't' {
                marks.push(((0.06, 1.12), (0.86, 1.18)));
            }
        }
        'r' if school.is_some_and(|s| s.r_form == RForm::Script) => {
            if direct {
                start = (0.36, 1.);
            } else {
                c(0.22, 0.66, 0.33, 0.84, 0.36, 1.);
            }
            c(0.36, 0.66, 0.36, 0.34, 0.36, 0.);
            c(0.36, 0.57, 0.54, 1.06, 1.02, 0.97);
            extend = false;
        }
        'r' if school.is_some() => {
            if direct {
                start = (0.38, 1.07);
            } else {
                c(
                    0.20,
                    if from_high {
                        0.78
                    } else if mid {
                        0.55
                    } else {
                        0.32
                    },
                    0.35,
                    0.72,
                    0.38,
                    1.07,
                );
            }
            if eyelets {
                c(0.44, 1.40, 0.06, 1.06, 0.36, 0.91);
                c(0.50, 0.84, 0.62, 0.97, 0.76, 0.97);
            } else {
                c(0.42, 0.84, 0.62, 0.97, 0.76, 0.97);
            }
            c(0.96, 0.97, 0.93, 0.67, 0.93, 0.26);
            turn(&mut c, 0.93);
        }
        'r' => {
            c(
                0.22,
                if from_high { 0.86 } else { 0.28 },
                0.38,
                0.82,
                0.43,
                1.06,
            );
            c(0.43, 0.76, 0.67, 0.81, 0.86, 0.89);
            c(0.81, 0.72, 0.78, 0.43, 0.80, 0.26);
            turn(&mut c, 0.80);
        }
        's' if school.is_some_and(|s| s.s_form == SForm::Script) => {
            if direct {
                start = (0.85, 0.92);
            } else {
                c(0.16, 0.37, 0.42, 1.11, 0.85, 0.92);
            }
            c(0.37, 1.14, 0.09, 0.79, 0.55, 0.53);
            c(1.07, 0.24, 0.78, -0.16, 0.21, 0.08);
            c(0.54, -0.06, 0.88, 0., 1.12, 0.19);
        }
        's' if mid && !eyelets && school.is_some_and(|s| s.s_form == SForm::DropFinalExit) => {
            // The bowl closes on the incoming stroke itself.
            let x = if !joined && entry == LeadIn::Baseline {
                c(0.08, 0.16, 0.10, 0.33, 0.14, 0.50);
                0.14
            } else {
                start = (0., 0.50);
                0.
            };
            c(x + 0.14, 0.66, x + 0.23, 0.89, x + 0.29, 1.);
            c(x + 0.29, 0.76, x + 0.59, 0.55, x + 0.59, 0.30);
            c(x + 0.59, 0.10, x + 0.49, 0., x + 0.33, 0.);
            c(x + 0.13, 0., x + 0.04, 0.27, x, 0.50);
            if terminal {
                advance = Some(x + 0.78);
            } else {
                c(x + 0.04, 0.27, x + 0.13, 0., x + 0.33, 0.);
                c(x + 0.60, 0., x + 0.79, 0.24, x + 0.89, 0.50);
            }
        }
        's' if school.is_some() => {
            let closed = school.is_some_and(|s| s.s_form != SForm::Open);
            let exit = !terminal || school.is_some_and(|s| s.s_form == SForm::Closed);
            if !exit {
                // A final s ends on the left. Advance past the bowl.
                advance = Some(0.94);
            }
            let closure = if mid { 0.46 } else { 0.31 };
            if closed {
                if direct {
                    start = (0.20, closure);
                } else if mid {
                    c(0.09, 0.52, 0.14, 0.42, 0.20, closure);
                } else {
                    c(
                        0.09,
                        if from_high { 0.52 } else { 0.12 },
                        0.15,
                        0.23,
                        0.20,
                        closure,
                    );
                }
                c(0.35, 0.55, 0.48, 0.77, 0.54, 1.06);
            } else if direct {
                start = (0.54, 1.06);
            } else {
                c(
                    0.20,
                    if from_high { 0.81 } else { 0.33 },
                    0.48,
                    0.77,
                    0.54,
                    1.06,
                );
            }
            if eyelets {
                c(0.65, 1.38, 0.25, 1.10, 0.54, 0.92);
            }
            c(0.56, 0.81, 0.94, 0.67, 0.92, 0.34);
            if closed {
                c(0.90, -0.06, 0.37, -0.10, 0.20, closure);
                if exit {
                    c(0.37, -0.10, 0.83, -0.07, 1.12, 0.12);
                }
            } else {
                c(0.90, 0.05, 0.57, -0.07, 0.22, 0.07);
                if exit {
                    c(0.49, -0.02, 0.90, -0.02, 1.12, 0.12);
                }
            }
        }
        's' if hand == Everyday => {
            c(
                0.23,
                if from_high { 0.87 } else { 0.40 },
                0.56,
                0.91,
                0.82,
                0.98,
            );
            c(0.81, 0.85, 0.72, 0.75, 0.87, 0.54);
            c(1.26, -0.06, 0.58, -0.12, 0.205, 0.26);
            c(0.48, 0.09, 0.90, -0.14, 1.29, 0.18);
        }
        's' if hand == Ronde => {
            c(
                0.21,
                if from_high { 0.91 } else { 0.30 },
                0.50,
                0.85,
                0.54,
                1.08,
            );
            c(0.44, 0.88, 1.07, 0.55, 0.89, 0.23);
            c(0.71, -0.14, 0.16, 0.02, 0.18, 0.28);
            c(0.19, 0.49, 0.49, 0.55, 0.46, 0.29);
            c(0.41, 0.09, 0.90, -0.06, 1.13, 0.19);
        }
        's' => {
            c(
                0.24,
                if from_high { 0.88 } else { 0.32 },
                0.49,
                0.80,
                0.56,
                1.06,
            );
            c(0.58, 0.81, 0.88, 0.65, 0.87, 0.34);
            c(
                0.86,
                -0.06,
                0.37,
                -0.11,
                0.115,
                if from_high { 0.35 } else { 0.205 },
            );
            if terminal && hand == Manuscript {
                c(0.47, 0.15, 2.41, 0.14, 1.58, -0.65);
                c(0.98, -1.22, -1.76, -1.17, -1.28, -0.57);
                c(-0.93, -0.14, 1.04, -0.89, 2.05, -0.23);
            } else if terminal && hand == Anglaise {
                c(0.27, 0.16, 1.32, -0.27, 1.93, 0.20);
                c(2.36, 0.53, 1.78, 0.63, 1.72, 0.38);
            } else if !terminal {
                c(0.27, 0.13, 0.73, -0.15, 1.12, 0.09);
            }
        }
        'p' => {
            let top = if ruling.is_some() { 1.13 } else { 1. };
            if direct {
                start = (0.44, top);
            } else if short_rise {
                c(0.18, 0.62, 0.38, 0.82, 0.44, top);
            } else {
                c(
                    0.24,
                    if from_high { 0.85 } else { 0.33 },
                    0.38,
                    0.82,
                    0.44,
                    top,
                );
            }
            if ruling.is_some() {
                c(0.44, 0.58, 0.44, -depth * 0.75, 0.44, -depth);
            } else {
                c(0.46, 0.58, 0.42, -1.27, 0.43, -1.62);
            }
            c(0.46, -0.40, 0.36, 1.02, 0.99, 0.98);
            c(1.26, 0.96, 1.15, 0.53, 1.15, 0.26);
            turn(&mut c, 1.15);
        }
        'z' if school.is_some_and(|s| s.z_form == ZForm::Script) => {
            if direct {
                start = (0.20, 0.97);
            } else {
                c(0.12, 0.36, 0.18, 0.71, 0.20, 0.97);
            }
            c(0.44, 0.97, 0.68, 0.97, 0.94, 0.97);
            c(0.69, 0.65, 0.44, 0.32, 0.20, 0.);
            c(0.51, 0., 0.89, 0., 1.08, 0.12);
        }
        'z' => {
            if direct {
                start = (0.22, 0.91);
            }
            if short_rise {
                c(0.09, 0.88, 0.17, 0.99, 0.36, 0.99);
                c(1.05, 0.99, 0.98, 0.56, 0.39, 0.02);
            } else {
                c(
                    0.34,
                    if from_high { 0.98 } else { 0.81 },
                    1.20,
                    1.49,
                    0.89,
                    0.55,
                );
                c(0.82, 0.32, 0.58, 0.11, 0.39, 0.02);
            }
            let bottom = ruling.map_or(-1.62, |p| -p.lower_depth);
            c(1.52, 0.52, 1.02, bottom, 0.34, bottom);
            c(-0.35, bottom, 0.98, -0.18, 1.32, 0.09);
        }
        'x' => {
            if direct {
                start = (0.19, 0.88);
                c(0.32, 1.16, 0.78, 0.93, 0.78, 0.48);
            } else {
                c(
                    0.53,
                    if from_high { 1.12 } else { 1.04 },
                    0.80,
                    1.42,
                    0.78,
                    0.48,
                );
            }
            c(0.76, -0.15, 0.29, -0.11, 0.22, 0.14);
            second = Some((
                (1.37, 0.88),
                vec![
                    Cubic((1.24, 1.16), (0.78, 0.93), (0.78, 0.48)),
                    Cubic((0.78, 0.02), (1.14, -0.13), (1.47, 0.13)),
                ],
            ));
        }
        _ => return None,
    }
    match letter {
        'X' => {
            second = Some((
                (1.88, 2.63),
                vec![Cubic((1.45, 2.67), (0.63, -0.07), (0.10, 0.02))],
            ))
        }
        'F' => marks.push(((0.41, 1.25), (1.57, 1.32))),
        'Z' => marks.push(((0.56, 1.29), (1.46, 1.35))),
        'Æ' | 'Œ' => {
            let x = if letter == 'Æ' { 1.73 } else { 1.60 };
            marks.push(((x, 2.60), (x + 1.12, 2.64)));
            marks.push((
                (if letter == 'Æ' { 0.72 } else { x }, 1.24),
                (x + 0.93, 1.31),
            ));
        }
        _ => (),
    }
    let center = match letter {
        'i' => 0.43,
        'e' => 0.48,
        'u' | 'y' => 0.80,
        'I' => 0.72,
        'A' => 1.44,
        'C' if hand == Everyday => 0.60,
        'C' => 0.90,
        'E' => 0.98,
        'O' | 'U' | 'Y' => 1.14,
        _ => 0.68,
    };
    let up = match (letter, hand) {
        ('I', Manuscript) => 2.48,
        ('I', Everyday | Ronde) => 1.39,
        (_, _) if letter.is_uppercase() => 1.79,
        _ => 0.,
    };
    accents(ch, center, up, &mut marks)?;
    if extend
        && !(mid && ch.is_lowercase())
        && terminal
        && !high(ch)
        && !matches!(letter, 'q' | 'x' | 'c' | 'C' | 's' | 'X' | 'A')
    {
        let (x, y) = path.last()?.2;
        path.push(Cubic(
            (x + 0.14, y + 0.09),
            (x + 0.37, y + 0.27),
            (x + 0.51, y + 0.30),
        ));
    }
    let mut glyph = Glyph {
        start,
        path,
        extra: second.into_iter().collect(),
        advance,
        marks,
    };
    if mid && ch.is_lowercase() && advance.is_none() && !(terminal && letter == 'q') {
        glyph.mid_height_exit();
    }
    Some(glyph)
}

// Compose a decomposed accent before planning the pen path. Keep the
// input index of its base, including when a later letter follows it.
pub(crate) fn compose(base: char, mark: char) -> Option<char> {
    let (plain, accented) = match mark {
        '\u{300}' => ("aeuAEU", "àèùÀÈÙ"),
        '\u{301}' => ("eE", "éÉ"),
        '\u{302}' => ("aeiouAEIOU", "âêîôûÂÊÎÔÛ"),
        '\u{308}' => ("aeiouyAEIOUY", "äëïöüÿÄËÏÖÜŸ"),
        '\u{327}' => ("cC", "çÇ"),
        _ => return None,
    };
    accented.chars().nth(plain.find(base)?)
}

#[cfg(feature = "multiscript")]
mod latin;

pub(crate) fn plain_capital(ch: char, terminal: bool) -> Option<Glyph> {
    let letter = base(ch);
    let (width, strokes) = crate::capitals::plain(letter)?;
    let mut extra = strokes.into_iter();
    let (start, path) = extra.next()?;
    let mut marks = Vec::new();
    accents(ch, width * 0.5, 1.56, &mut marks)?;
    // The open C already finishes at a natural join, as in InkCommons.
    let advance = (letter != 'C' || terminal).then_some(width + 0.18);
    Some(Glyph {
        start,
        path,
        extra: extra.collect(),
        advance,
        marks,
    })
}

fn accents(ch: char, center: f64, up: f64, marks: &mut Vec<(Point, Point)>) -> Option<()> {
    match ch {
        'Ç' => {
            let x = center;
            marks.push(((x, 0.), (x - 0.1, -0.21)));
            marks.push(((x - 0.1, -0.21), (x + 0.09, -0.33)));
            marks.push(((x + 0.09, -0.33), (x - 0.18, -0.52)));
        }
        'é' | 'É' => marks.push(((center - 0.13, up + 1.32), (center + 0.26, up + 1.76))),
        'à' | 'è' | 'ù' | 'À' | 'È' | 'Ù' => {
            marks.push(((center - 0.24, up + 1.75), (center + 0.13, up + 1.32)))
        }
        'â' | 'ê' | 'î' | 'ô' | 'û' | 'Â' | 'Ê' | 'Î' | 'Ô' | 'Û' => {
            marks.push(((center - 0.36, up + 1.33), (center, up + 1.70)));
            marks.push(((center, up + 1.70), (center + 0.36, up + 1.33)));
        }
        'ä' | 'ë' | 'ï' | 'ö' | 'ü' | 'ÿ' | 'Ä' | 'Ë' | 'Ï' | 'Ö' | 'Ü' | 'Ÿ' => {
            for x in [center - 0.23, center + 0.23] {
                marks.push(((x, up + 1.54), (x, up + 1.49)));
            }
        }
        _ => (),
    }
    #[cfg(feature = "multiscript")]
    if !matches!(
        ch,
        'à' | 'â'
            | 'ä'
            | 'é'
            | 'è'
            | 'ê'
            | 'ë'
            | 'î'
            | 'ï'
            | 'ô'
            | 'ö'
            | 'ù'
            | 'û'
            | 'ü'
            | 'ÿ'
            | 'ç'
            | 'À'
            | 'Â'
            | 'Ä'
            | 'É'
            | 'È'
            | 'Ê'
            | 'Ë'
            | 'Î'
            | 'Ï'
            | 'Ô'
            | 'Ö'
            | 'Ù'
            | 'Û'
            | 'Ü'
            | 'Ÿ'
            | 'Ç'
    ) && base(ch) != ch
    {
        latin::marks(ch, center, up, marks)?;
    }
    Some(())
}
