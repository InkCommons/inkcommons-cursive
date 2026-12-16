//! French cursive model. Coordinates are in body heights, positive upwards.
//! Each main path starts at the preceding exit, in the new letter's frame.
//! The last anchor sets the next origin. No blank advance between letters.
pub(crate) type Point = (f64, f64);

pub(crate) struct Cubic(pub Point, pub Point, pub Point);

pub(crate) struct Glyph {
    pub start: Point,
    pub path: Vec<Cubic>,
    pub second: Option<(Point, Vec<Cubic>)>,
    pub marks: Vec<(Point, Point)>,
}

pub(crate) fn base(ch: char) -> char {
    match ch {
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        _ => ch,
    }
}

pub(crate) fn round(ch: char) -> bool {
    matches!(base(ch), 'a' | 'c' | 'd' | 'g' | 'o' | 'q')
}

pub(crate) fn high(ch: char) -> bool {
    matches!(base(ch), 'o' | 'b' | 'v' | 'w')
}

pub(crate) fn glyph(
    ch: char,
    joined: bool,
    from_high: bool,
    terminal: bool,
    o_height: f64,
    rhythm: f64,
) -> Option<Glyph> {
    let letter = base(ch);
    let mut start = (0., 0.);
    let mut path = Vec::new();
    let mut second = None;
    let mut marks = Vec::new();
    let mut c = |x1, y1, x2, y2, x, y| path.push(Cubic((x1, y1), (x2, y2), (x, y)));
    // A round begins in the upper right. In connected writing approach it
    // along the outer arc, then reverse direction and close counterclockwise.
    if round(ch) {
        if !joined {
            start = (0.98, 0.86);
        } else if from_high {
            c(0.26, 0.81, 0.62, 1.15, 0.98, 0.86);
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
        if from_high {
            c(0.53, 0.93, 1.18, 1.89, 1.14, 2.50);
        } else {
            c(0.54, 0.55, 1.18, 1.86, 1.14, 2.50);
        }
        c(1.09, 3.04, 0.55, 2.81, 0.54, 1.91);
        c(0.53, 1.38, 0.55, 0.80, 0.55, 0.26);
    }
    // Bottom turn. The next letter takes over while the pen is rising.
    let turn = |c: &mut dyn FnMut(f64, f64, f64, f64, f64, f64), x: f64| {
        c(x, -0.06, x + 0.19, -0.08, x + 0.39, 0.09);
    };
    let descend = |c: &mut dyn FnMut(f64, f64, f64, f64, f64, f64), x: f64| {
        c(x, 0.11, x + 0.03, -1.03, x - 0.09, -1.42);
        c(x - 0.26, -1.97, x - 0.91, -1.56, x - 0.45, -0.90);
        c(x - 0.27, -0.62, x + 0.12, -0.19, x + 0.39, 0.09);
    };
    match letter {
        'I' => {
            start = (0.05, 2.08);
            c(0.42, 2.29, 0.46, 2.89, 0.15, 2.72);
            c(-0.15, 2.55, 0.15, 2.18, 1.05, 2.70);
            c(0.88, 2.39, 0.96, 1.06, 0.90, 0.53);
            c(0.79, -0.44, -0.16, 0.07, 0.24, 0.34);
            c(0.45, 0.48, 0.66, -0.21, 1.21, 0.09);
        }
        'O' => {
            start = (1.51, 2.52);
            c(1.02, 3.10, 0.12, 2.09, 0.21, 0.87);
            c(0.30, -0.73, 1.93, -0.02, 1.88, 1.88);
            c(1.85, 2.97, 1.02, 2.78, 1.16, 1.91);
            c(1.29, 1.09, 1.94, 0.39, 2.26, 0.21);
        }
        'A' => {
            start = (1.59, 2.51);
            c(1.02, 3.24, 0.20, 1.78, 0.20, 0.72);
            c(0.21, -0.78, 1.57, 0.04, 1.59, 2.66);
            c(1.59, 1.91, 1.53, 0.60, 1.56, 0.27);
            turn(&mut c, 1.56);
        }
        'C' => {
            start = (1.33, 1.86);
            c(1.80, 1.98, 1.88, 2.87, 1.22, 2.73);
            c(0.25, 2.54, -0.04, 0.89, 0.36, 0.28);
            c(0.62, -0.13, 1.16, -0.11, 1.54, 0.22);
        }
        'L' => {
            start = (0.13, 1.29);
            c(1.81, 1.56, 1.79, 3.19, 1.08, 2.65);
            c(0.57, 2.28, 1.04, 0.42, 0.38, 0.09);
            c(-0.25, -0.22, 0.04, 0.58, 0.70, 0.23);
            c(1.14, 0.01, 1.34, -0.14, 1.67, 0.09);
        }
        'm' | 'n' | 'h' => {
            let mut x = if letter == 'h' { 0.55 } else { 0.49 };
            if letter != 'h' {
                if from_high {
                    c(0.14, o_height + 0.03, x + 0.04, 1.18, x, 0.69);
                } else {
                    c(0.18, 0.32, 0.21, 0.96, 0.37, 0.97);
                    c(0.51, 0.98, x, 0.79, x, 0.69);
                }
            }
            c(x, 0.56, x - 0.01, 0.17, x, 0.0);
            let arches = if letter == 'm' { 2 } else { 1 };
            for i in 0..arches {
                let peak = 0.97 + if i == 0 { rhythm } else { -rhythm };
                let w = 0.66 + if i == 0 { -rhythm } else { rhythm };
                c(x, 0.53, x + 0.14, peak, x + 0.43, peak);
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
        'k' => {
            c(0.55, 0.13, 0.55, 0.04, 0.55, 0.);
            c(0.55, 0.54, 0.77, 1.02, 1.08, 1.00);
            c(1.41, 0.98, 1.23, 0.49, 0.60, 0.49);
            c(1.20, 0.53, 1.01, -0.23, 1.57, 0.09);
        }
        'l' => turn(&mut c, 0.55),
        'b' => {
            c(0.55, -0.32, 1.27, 0.17, 1.17, 0.88);
            c(1.14, 1.15, 0.80, 0.69, 1.45, 0.84);
        }
        'f' => {
            c(0.55, -0.84, 0.45, -2.16, 0.92, -1.49);
            c(1.21, -1.02, 0.92, -0.26, 0.55, 0.);
            c(0.71, -0.04, 0.89, -0.04, 1.09, 0.09);
        }
        'o' => {
            c(1.04, 0.79, 1.15, o_height - 0.03, 1.26, o_height);
        }
        'a' | 'd' => {
            if letter == 'd' {
                c(0.99, 1.07, 1.03, 1.74, 1.02, 1.94);
            }
            c(1.01, 0.67, 1.00, 0.56, 1.01, 0.26);
            turn(&mut c, 1.01);
        }
        'g' | 'q' => {
            if letter == 'g' {
                descend(&mut c, 1.01);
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
        'e' => {
            if from_high {
                c(0.22, 0.63, 0.81, 0.53, 0.67, 0.87);
            } else {
                c(0.46, 0.42, 0.77, 0.65, 0.67, 0.87);
            }
            c(0.53, 1.19, 0.10, 0.77, 0.25, 0.29);
            c(0.34, -0.03, 0.59, -0.10, 0.91, 0.09);
        }
        'i' | 'j' | 'u' | 't' | 'y' | 'v' | 'w' => {
            let top = if letter == 't' { 1.94 } else { 0.98 };
            if from_high {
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
                    c(x, -0.26, x + 0.69, 0.01, x + 0.63, 0.91);
                    c(x + 0.62, 1.12, x + 0.36, 0.69, x + 0.92, 0.84);
                }
                'u' => turn(&mut c, 1.10),
                _ => turn(&mut c, 0.43),
            }
            if matches!(ch, 'i' | 'j') {
                marks.push(((0.43, 1.54), (0.42, 1.49)));
            } else if ch == 't' {
                marks.push(((0.06, 1.12), (0.86, 1.18)));
            }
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
            if !terminal {
                c(0.27, 0.13, 0.73, -0.15, 1.12, 0.09);
            }
        }
        'p' => {
            c(
                0.24,
                if from_high { 0.85 } else { 0.33 },
                0.38,
                0.82,
                0.44,
                1.0,
            );
            c(0.46, 0.58, 0.42, -1.27, 0.43, -1.62);
            c(0.46, -0.40, 0.36, 1.02, 0.99, 0.98);
            c(1.26, 0.96, 1.15, 0.53, 1.15, 0.26);
            turn(&mut c, 1.15);
        }
        'z' => {
            c(
                0.34,
                if from_high { 0.98 } else { 0.81 },
                1.20,
                1.49,
                0.89,
                0.55,
            );
            c(0.82, 0.32, 0.58, 0.11, 0.39, 0.02);
            c(1.52, 0.52, 1.02, -1.62, 0.34, -1.62);
            c(-0.35, -1.62, 0.98, -0.18, 1.32, 0.09);
        }
        'x' => {
            c(
                0.53,
                if from_high { 1.12 } else { 1.04 },
                0.80,
                1.42,
                0.78,
                0.48,
            );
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
    let center = match letter {
        'i' => 0.43,
        'e' => 0.48,
        'u' => 0.80,
        _ => 0.68,
    };
    match ch {
        'é' => marks.push(((center - 0.13, 1.32), (center + 0.26, 1.76))),
        'à' | 'è' | 'ù' => marks.push(((center - 0.24, 1.75), (center + 0.13, 1.32))),
        'â' | 'ê' | 'î' | 'ô' | 'û' => {
            marks.push(((center - 0.36, 1.33), (center, 1.70)));
            marks.push(((center, 1.70), (center + 0.36, 1.33)));
        }
        'ä' | 'ë' | 'ï' | 'ö' | 'ü' => {
            for x in [center - 0.23, center + 0.23] {
                marks.push(((x, 1.54), (x, 1.49)));
            }
        }
        _ => (),
    }
    if terminal && !high(ch) && !matches!(letter, 'q' | 'x' | 'c' | 'C' | 's') {
        let (x, y) = path.last()?.2;
        path.push(Cubic(
            (x + 0.14, y + 0.09),
            (x + 0.37, y + 0.27),
            (x + 0.51, y + 0.30),
        ));
    }
    Some(Glyph {
        start,
        path,
        second,
        marks,
    })
}
