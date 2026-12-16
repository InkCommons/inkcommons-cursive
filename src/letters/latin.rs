//! Extra Latin letters reuse the entry and exit of their base. Keep the
//! original French paths untouched, including their hand-specific marks.
use super::Point;
use unicode_normalization::UnicodeNormalization;

pub(super) fn base(c: char) -> char {
    match c {
        'ø' => 'o',
        'Ø' => 'O',
        'Đ' | 'Ð' => 'D',
        'đ' => 'd',
        'ł' => 'l',
        'Ł' => 'L',
        'ı' => 'i',
        _ if c.is_ascii() => c,
        _ => {
            let b = c.to_string().nfd().next().unwrap();
            if b.is_ascii_alphabetic() {
                b
            } else {
                c
            }
        }
    }
}

pub(super) fn marks(c: char, x: f64, up: f64, output: &mut Vec<(Point, Point)>) -> Option<()> {
    match c {
        'ø' | 'Ø' => output.push(((0.10, -0.17), (1.24 + up * 0.68, 1.18 + up))),
        'đ' | 'Đ' | 'Ð' => output.push(((0.18, 1.47), (1.53, 1.54))),
        'ł' | 'Ł' => output.push(((0.08, 0.92), (1.16, 1.48))),
        'ı' => (),
        _ => {
            let mut y = up + 1.32;
            for mark in c.to_string().nfd().skip(1) {
                let mut stroke = |points: &[Point]| {
                    for p in points.windows(2) {
                        let at = |(a, b): Point| (x + a, y + b);
                        output.push((at(p[0]), at(p[1])));
                    }
                };
                match mark {
                    '\u{301}' => stroke(&[(-0.15, 0.), (0.26, 0.42)]),
                    '\u{300}' => stroke(&[(-0.23, 0.44), (0.14, 0.)]),
                    '\u{302}' => stroke(&[(-0.32, 0.), (0., 0.33), (0.32, 0.)]),
                    '\u{303}' => {
                        stroke(&[(-0.38, 0.03), (-0.21, 0.22), (0.16, 0.03), (0.36, 0.23)])
                    }
                    '\u{304}' => stroke(&[(-0.33, 0.12), (0.33, 0.13)]),
                    '\u{306}' => stroke(&[
                        (-0.31, 0.29),
                        (-0.21, 0.07),
                        (0., 0.),
                        (0.21, 0.07),
                        (0.31, 0.29),
                    ]),
                    '\u{307}' => stroke(&[(0., 0.2), (0., 0.14)]),
                    '\u{308}' => {
                        for dx in [-0.22, 0.22] {
                            stroke(&[(dx, 0.22), (dx, 0.17)])
                        }
                    }
                    '\u{309}' => stroke(&[(-0.15, 0.33), (0., 0.43), (0.18, 0.32), (0., 0.)]),
                    '\u{30a}' => stroke(&[
                        (0., 0.35),
                        (-0.16, 0.25),
                        (-0.16, 0.09),
                        (0., 0.),
                        (0.16, 0.09),
                        (0.16, 0.25),
                        (0., 0.35),
                    ]),
                    '\u{30b}' => {
                        for dx in [-0.20, 0.16] {
                            stroke(&[(dx - 0.09, 0.), (dx + 0.12, 0.38)])
                        }
                    }
                    '\u{30c}' => stroke(&[(-0.34, 0.34), (0., 0.), (0.34, 0.35)]),
                    '\u{31b}' => {
                        stroke(&[(0.28, -0.38), (0.53, -0.29), (0.62, 0.01)]);
                        continue;
                    }
                    '\u{323}' => {
                        output.push(((x, -0.25), (x, -0.32)));
                        continue;
                    }
                    '\u{327}' | '\u{328}' => {
                        let sign = if mark == '\u{328}' { -1. } else { 1. };
                        output.push(((x, 0.), (x - 0.15 * sign, -0.27)));
                        output.push(((x - 0.15 * sign, -0.27), (x + 0.06 * sign, -0.46)));
                        continue;
                    }
                    _ => return None,
                }
                y += 0.53;
            }
        }
    }
    Some(())
}
