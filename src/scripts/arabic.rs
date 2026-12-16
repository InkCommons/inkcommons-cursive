//! Arabic pen hand. Every connection enters on the right and leaves on
//! the left at y=10. Anchors are in writing order, without reflection.
mod marks;

use super::{strokes::draw, Unit};
use crate::{handwriting::Pen, Gesture, LayoutError};
use marks::Pending;

const SCALE: f64 = 0.061;
const ZWNJ: char = '\u{200c}';
const ZWJ: char = '\u{200d}';

pub(super) fn control(c: char) -> bool {
    matches!(c, ZWNJ | ZWJ)
}

pub(super) fn letter(c: char) -> bool {
    matches!(
        c,
        'ء'..='ي' | 'ٹ' | 'پ' | 'چ' | 'ڈ' | 'ڑ' | 'ژ' | 'ک' | 'گ' | 'ں' | 'ھ' | 'ہ' | 'ی' | 'ے'
    )
}

pub(super) fn in_word(c: char) -> bool {
    letter(c) || control(c) || marks::supported(c)
}

pub(super) fn push_cluster(
    units: &mut Vec<Unit>,
    base: Unit,
    rest: impl Iterator<Item = char>,
    next_arabic: Option<unicode_bidi::Level>,
) -> Result<(), LayoutError> {
    let arabic = letter(base.c);
    let start = units.len();
    for (i, c) in std::iter::once(base.c).chain(rest).enumerate() {
        // A leading join control can cluster with the preceding space.
        // Give it the level of the Arabic letter it modifies.
        let level = if control(c) && !arabic {
            next_arabic.ok_or(LayoutError::UnsupportedCharacter(c))?
        } else if i == 0 || (arabic && (control(c) || marks::supported(c))) {
            base.level
        } else {
            return Err(LayoutError::UnsupportedCharacter(c));
        };
        units.push(Unit { c, level, ..base });
    }
    // A vowel still belongs to the base when typed after a join control.
    // Preserve the relative order of marks and of the controls themselves.
    if arabic {
        units[start..].sort_by_key(|u| control(u.c));
    }
    Ok(())
}

// Joining_Type for this repertoire, from Unicode 17 ArabicShaping.txt.
// In particular, both alef maksura and noon ghunna are dual joining.
#[derive(Clone, Copy)]
enum Joining {
    Non,
    Right,
    Dual,
    Causing,
}

fn joining(c: char) -> Joining {
    match c {
        'ء' | ZWNJ => Joining::Non,
        'آ' | 'أ' | 'ؤ' | 'إ' | 'ا' | 'ة' | 'د' | 'ذ' | 'ر' | 'ز' | 'و' | 'ڈ' | 'ڑ' | 'ژ' | 'ے' => {
            Joining::Right
        }
        'ـ' | ZWJ => Joining::Causing,
        _ => Joining::Dual,
    }
}

fn connects(right: char, left: char) -> bool {
    matches!(joining(right), Joining::Dual | Joining::Causing)
        && !matches!(joining(left), Joining::Non)
}

fn alef_marks(c: char) -> &'static str {
    match c {
        'أ' => "3 -10 q -2 -10 2 -8 0 -7",
        'إ' => "3 12 q -1 11 2 14 0 15",
        'آ' => "5 -8 q 4 -10 2 -8 q 0 -7 -1 -9",
        _ => "",
    }
}

type Shape = (i32, &'static str, &'static str);
fn shape(c: char, incoming: bool, out: bool) -> Option<Shape> {
    // Body and supplementary pen strokes use the same local origin.
    let g = match c {
        'ـ' => (9, "9 10 0 10", ""),
        'ا' | 'أ' | 'إ' | 'آ' => (
            4,
            if incoming {
                "4 10 q 1 11 1 -6"
            } else {
                "2 -6 q 1 0 2 10"
            },
            alef_marks(c),
        ),
        'ء' => (8, "6 4 c 2 1 -1 8 6 7 0 10", ""),
        'ب' | 'ت' | 'ث' | 'ن' | 'ي' | 'ئ' | 'ى' | 'ی' | 'پ' | 'ٹ' | 'ں' | 'ؽ' | 'ؾ' | 'ؿ' =>
        {
            let (w, b, x) = if out {
                (
                    6,
                    if incoming {
                        "6 10 q 3 10 3 5 q 3 10 0 10"
                    } else {
                        "4 5 q 4 10 0 10"
                    },
                    3,
                )
            } else if matches!(c, 'ن' | 'ں') {
                (
                    13,
                    if incoming {
                        "13 10 q 12 10 12 5 c 15 18 -3 19 2 6"
                    } else {
                        "12 5 c 15 18 -3 19 2 6"
                    },
                    6,
                )
            } else if matches!(c, 'ي' | 'ئ' | 'ى' | 'ی' | 'ؽ' | 'ؾ' | 'ؿ') {
                (
                    16,
                    if incoming {
                        "16 10 q 3 8 10 11 c 19 15 -4 20 2 7"
                    } else {
                        "15 5 c 13 0 6 9 10 10 c 20 12 0 23 1 7"
                    },
                    9,
                )
            } else {
                (
                    17,
                    if incoming {
                        "17 10 q 16 10 16 5 c 19 12 -3 13 2 5"
                    } else {
                        "16 5 c 19 12 -3 13 2 5"
                    },
                    8,
                )
            };
            let marks = match (c, x) {
                ('ٹ', 3) => "2 -3 2 2 q 5 -2 5 1 q 5 2 1 2",
                ('ٹ', _) => "7 1 7 6 q 11 2 11 5 q 11 6 6 6",
                ('ؽ', 3) => "1 2 3 -1 5 2",
                ('ؽ', _) => "7 1 9 -2 11 1",
                ('ؾ', 3) => "1 1 1 2;5 1 5 2",
                ('ؾ', _) => "7 0 7 1;11 0 11 1",
                ('ؿ', 3) => "1 1 1 2;5 1 5 2;3 -2 3 -1",
                ('ؿ', _) => "7 0 7 1;11 0 11 1;9 -3 9 -2",
                ('ب', 3) => "3 14 3 15",
                ('ب', _) => "8 14 8 15",
                ('ت', 3) => "2 1 2 2;5 1 5 2",
                ('ت', _) => "6 5 6 6;10 5 10 6",
                ('ث', 3) => "2 1 2 2;5 1 5 2;3 -2 3 -1",
                ('ث', _) => "6 5 6 6;10 5 10 6;8 2 8 3",
                ('پ', 3) => "1 14 1 15;5 14 5 15;3 17 3 18",
                ('پ', _) => "6 14 6 15;10 14 10 15;8 17 8 18",
                ('ن', 3) => "3 1 3 2",
                ('ن', _) => "6 6 6 7",
                ('ئ', 3) => "5 0 q 1 -2 2 2 0 3",
                ('ئ', _) => "12 -2 q 7 -4 9 0 6 1",
                ('ي' | 'ی', 3) => "1 14 1 15;5 14 5 15",
                ('ي', _) => "6 19 6 20;10 19 10 20",
                _ => "",
            };
            (w, b, marks)
        }
        'ج' | 'ح' | 'خ' | 'چ' => (
            12,
            match (incoming, out) {
                (true, true) => "12 10 10 7 q 4 3 2 6 q 5 4 11 7 0 10",
                (false, true) => "2 6 q 4 3 11 7 0 10",
                (false, false) => "1 6 q 4 2 11 7 c -4 8 -1 22 12 17",
                (true, false) => "12 10 10 7 q 4 3 2 6 q 5 4 11 7 c -4 8 -1 22 12 17",
            },
            match c {
                'خ' => "6 0 6 1",
                'ج' => "7 12 7 13",
                'چ' => "6 12 6 13;9 12 9 13;7 15 7 16",
                _ => "",
            },
        ),
        'د' | 'ذ' | 'ڈ' => (
            9,
            if incoming {
                "9 10 q 7 10 5 2 q 13 11 0 10"
            } else {
                "4 2 q 14 11 0 10"
            },
            match c {
                'ذ' => "4 -2 4 -1",
                'ڈ' => "3 -6 3 -1 q 7 -5 7 -2 q 7 -1 2 -1",
                _ => "",
            },
        ),
        'ر' | 'ز' | 'ژ' | 'ڑ' => (
            9,
            if incoming {
                "9 10 q 7 10 7 6 q 10 14 0 16"
            } else {
                "7 6 q 10 14 0 16"
            },
            match c {
                'ڑ' => "5 -3 5 2 q 9 -2 9 1 q 9 2 4 2",
                'ز' => "6 1 6 2",
                'ژ' => "4 1 4 2;8 1 8 2;6 -2 6 -1",
                _ => "",
            },
        ),
        'س' | 'ش' => {
            if out {
                (
                    15,
                    if incoming {
                        "15 10 q 14 10 13 6 c 14 10 9 12 9 6 c 10 10 5 12 5 6 q 5 11 0 10"
                    } else {
                        "13 6 c 14 10 9 12 9 6 c 10 10 5 12 5 6 q 5 11 0 10"
                    },
                    if c == 'ش' {
                        "7 2 7 3;11 2 11 3;9 -1 9 0"
                    } else {
                        ""
                    },
                )
            } else {
                (
                    22,
                    if incoming {
                        "22 10 q 21 10 20 6 c 21 10 16 12 16 6 c 17 10 12 12 12 6 c 15 17 -3 20 2 7"
                    } else {
                        "20 6 c 21 10 16 12 16 6 c 17 10 12 12 12 6 c 15 17 -3 20 2 7"
                    },
                    if c == 'ش' {
                        "14 2 14 3;18 2 18 3;16 -1 16 0"
                    } else {
                        ""
                    },
                )
            }
        }
        'ص' | 'ض' => {
            if out {
                (
                    16,
                    if incoming {
                        "16 10 5 10 c 16 -4 23 12 5 10 q 3 6 3 7 q 3 10 0 10"
                    } else {
                        "5 10 c 16 -4 23 12 5 10 q 3 6 3 7 q 3 10 0 10"
                    },
                    if c == 'ض' { "11 0 11 1" } else { "" },
                )
            } else {
                (
                    23,
                    if incoming {
                        "23 10 12 10 c 23 -4 30 12 12 10 q 10 6 10 7 c 13 18 -3 18 2 7"
                    } else {
                        "12 10 c 23 -4 30 12 12 10 q 10 6 10 7 c 13 18 -3 18 2 7"
                    },
                    if c == 'ض' { "18 0 18 1" } else { "" },
                )
            }
        }
        'ط' | 'ظ' => (
            14,
            match (incoming, out) {
                (true, true) => "14 10 2 10 c 15 -6 21 11 0 10",
                (false, true) => "2 10 c 15 -6 21 11 0 10",
                (true, false) => "14 10 2 10 c 15 -6 21 11 2 10",
                (false, false) => "2 10 c 15 -6 21 11 2 10",
            },
            // Delay the upright so the next letter starts at the baseline.
            if c == 'ظ' {
                "3 -6 4 9;9 0 9 1"
            } else {
                "3 -6 4 9"
            },
        ),
        'ع' | 'غ' => (
            11,
            match (incoming, out) {
                (true, true) => "11 10 q 8 11 3 5 q 6 2 9 5 q 5 11 0 10",
                (true, false) => "11 10 3 5 q 6 2 9 5 c -5 12 1 21 12 17",
                (false, true) => "10 4 c 5 0 1 9 8 8 0 10",
                (false, false) => "10 3 c 5 0 1 8 10 7 c -5 10 0 22 12 17",
            },
            if c == 'غ' { "6 -1 6 0" } else { "" },
        ),
        'ف' | 'ق' => {
            if out {
                (
                    9,
                    if incoming {
                        "9 10 c 6 10 1 8 4 5 c 9 0 9 11 0 10"
                    } else {
                        "6 10 c 4 10 1 8 4 5 c 9 0 9 11 0 10"
                    },
                    if c == 'ق' {
                        "3 0 3 1;7 0 7 1"
                    } else {
                        "5 0 5 1"
                    },
                )
            } else if c == 'ق' {
                (
                    15,
                    if incoming {
                        "15 10 c 11 10 7 9 10 6 c 16 0 16 15 6 15 q -1 15 2 8"
                    } else {
                        "13 10 c 10 10 7 9 10 6 c 16 0 16 15 6 15 q -1 15 2 8"
                    },
                    "9 1 9 2;13 1 13 2",
                )
            } else {
                (
                    17,
                    if incoming {
                        "17 10 c 11 9 10 8 12 5 c 18 -1 19 10 12 10 q -3 13 2 5"
                    } else {
                        "14 10 c 11 9 10 8 12 5 c 18 -1 19 10 12 10 q -3 13 2 5"
                    },
                    "14 0 14 1",
                )
            }
        }
        'ك' if !out => (
            15,
            if incoming {
                "15 10 q 13 10 13 -6 13 8 q 12 10 4 10 q -1 10 2 5"
            } else {
                "13 -6 13 8 q 12 10 4 10 q -1 10 2 5"
            },
            "9 1 q 5 2 8 4 5 6",
        ),
        'ك' | 'ک' | 'گ' | 'ػ' | 'ؼ' => (
            if out { 12 } else { 17 },
            match (incoming, out) {
                (true, true) => "12 10 4 2 11 -3 4 2 q 16 11 0 10",
                (false, true) => "11 -3 4 2 q 16 11 0 10",
                (true, false) => "17 10 9 2 16 -3 9 2 q 19 10 12 10 5 10 q 0 10 2 6",
                (false, false) => "16 -3 9 2 q 19 10 12 10 5 10 q 0 10 2 6",
            },
            match c {
                'گ' if out => "10 -6 3 -1",
                'گ' => "15 -6 8 -1",
                'ػ' if out => "4 -4 4 -3;8 -7 8 -6",
                'ػ' => "9 -4 9 -3;13 -7 13 -6",
                'ؼ' if out => "4 14 4 15;8 14 8 15;6 17 6 18",
                'ؼ' => "6 14 6 15;10 14 10 15;8 17 8 18",
                _ => "",
            },
        ),
        'ل' => {
            if out {
                (
                    6,
                    if incoming {
                        "6 10 3 10 3 -6 3 6 q 3 10 0 10"
                    } else {
                        "3 -6 3 6 q 3 10 0 10"
                    },
                    "",
                )
            } else {
                (
                    13,
                    if incoming {
                        "13 10 11 10 11 -6 11 9 c 11 17 -3 18 2 8"
                    } else {
                        "11 -6 11 9 c 11 17 -3 18 2 8"
                    },
                    "",
                )
            }
        }
        'م' => {
            if out {
                (
                    10,
                    if incoming {
                        "10 10 c 5 10 2 10 4 6 c 7 3 11 11 4 9 0 10"
                    } else {
                        "5 9 c 3 9 2 8 4 6 c 7 3 11 11 4 9 0 10"
                    },
                    "",
                )
            } else {
                (
                    10,
                    if incoming {
                        "10 10 c 7 11 3 10 5 6 c 9 3 12 11 6 9 q -1 8 2 19"
                    } else {
                        "6 9 c 4 9 3 8 5 6 c 9 3 12 11 6 9 q -1 8 2 19"
                    },
                    "",
                )
            }
        }
        'و' | 'ؤ' => (
            10,
            if incoming {
                "10 10 c 6 10 1 9 4 6 c 9 0 13 15 0 16"
            } else {
                "8 9 c 5 10 1 9 4 6 c 9 0 13 15 0 16"
            },
            if c == 'ؤ' {
                "8 -1 q -1 -1 6 2 3 3"
            } else {
                ""
            },
        ),
        'ھ' => (
            12,
            match (incoming, out) {
                (false, true) => "6 2 c 16 7 10 12 6 9 c 1 5 8 2 8 7 q 8 10 0 10",
                (true, true) => "12 10 c 3 11 3 3 7 4 c 12 6 6 16 3 13 q 1 11 6 9 0 10",
                (false, false) => "5 2 c 16 7 10 13 6 9 c 3 5 8 3 8 7 c 7 12 -2 11 5 2",
                (true, false) => "12 10 c 3 11 3 3 7 4 c 12 6 6 16 3 13 q 1 11 6 9",
            },
            "",
        ),
        'ہ' => (
            10,
            match (incoming, out) {
                (false, true) => "8 4 c 0 5 4 11 9 8 q 6 10 0 10",
                (true, true) => "10 10 q 5 10 4 7 c 3 3 10 3 7 7 q 4 10 0 10",
                (false, false) => "8 6 c 4 1 -2 11 5 10 q 10 10 8 6",
                (true, false) => "10 10 q 6 10 7 6 c 1 8 0 14 8 14",
            },
            "",
        ),
        'ه' | 'ة' => (
            10,
            match (incoming, out) {
                (false, true) => "5 2 c 15 10 5 12 3 8 c 0 5 7 3 6 8 q 6 10 0 10",
                (true, true) => "10 10 c 2 10 2 3 5 4 c 11 5 7 15 4 14 q 1 14 4 10 0 10",
                (false, false) => "3 3 c 0 8 2 12 7 9 q 12 7 3 3",
                (true, false) => "10 10 q 6 11 7 3 c 6 4 -3 9 6 8",
            },
            if c == 'ة' { "2 0 2 1;6 0 6 1" } else { "" },
        ),
        'ے' => (
            20,
            if incoming {
                "20 10 q 18 7 15 9 q -13 14 11 16"
            } else {
                "19 7 q 18 6 15 9 q -13 14 11 16"
            },
            "",
        ),
        _ => return None,
    };
    Some(g)
}

pub(super) fn word(units: &[Unit]) -> Result<(Gesture, f64), LayoutError> {
    let mut pen = Pen::default();
    let mut x = 0.;
    let mut joined = false;
    let mut pending = Vec::new();
    let mut i = 0;
    // Combining marks are transparent for joining and ligature selection.
    // Keep controls as separate neighbours, even inside a grapheme.
    let clusters: Vec<_> = units.chunk_by(|_, b| marks::supported(b.c)).collect();
    while i < clusters.len() {
        let cluster = clusters[i];
        let u = cluster[0];
        // ZWJ requests a contextual form even at an edge. A physical
        // connection also needs a previous exit with the pen still down.
        if control(u.c) {
            joined &= u.c == ZWJ;
            i += 1;
            continue;
        }
        let incoming = i > 0 && connects(clusters[i - 1][0].c, u.c);
        let next = clusters.get(i + 1).map(|s| s[0].c);
        let mut out = next.is_some_and(|c| connects(u.c, c));
        joined &= incoming;
        if !pen.points.is_empty() && !joined {
            marks::finish(&mut pen, &mut pending);
            x -= 2.2 * SCALE;
        }
        let start = pen.points.len();
        if u.c == 'ل' && matches!(next, Some('ا' | 'أ' | 'إ' | 'آ')) {
            let lam = if incoming {
                "12 10 q 9 11 9 -6 q 10 6 1 10"
            } else {
                "10 -6 q 10 6 1 10"
            };
            x -= 12. * SCALE;
            let map = |a: f64, b: f64| (x + a * SCALE, (b - 10.) * SCALE);
            draw(&mut pen, lam, u.at, map, joined);
            pending.push(Pending::new(cluster, x, 9., "", &pen.points[start..]));
            i += 1;
            let alef = clusters[i];
            let start = pen.points.len();
            draw(
                &mut pen,
                "1 -5 q 8 4 9 9 q 8 11 1 10",
                alef[0].at,
                map,
                false,
            );
            pending.push(Pending::new(
                alef,
                x,
                2.,
                alef_marks(alef[0].c),
                &pen.points[start..],
            ));
            out = false;
        } else {
            let (w, body, dots) =
                shape(u.c, incoming, out).ok_or(LayoutError::UnsupportedCharacter(u.c))?;
            let width = f64::from(w);
            x -= width * SCALE;
            draw(
                &mut pen,
                body,
                u.at,
                |a, b| (x + a * SCALE, (b - 10.) * SCALE),
                joined,
            );
            let center = match u.c {
                'ل' if !out => 10.,
                'س' | 'ش' | 'ص' | 'ض' if !out => width - 6.,
                'ف' | 'ق' if !out => width - 4.,
                _ => width / 2.,
            };
            if !dots.is_empty() || cluster.len() > 1 {
                pending.push(Pending::new(cluster, x, center, dots, &pen.points[start..]));
            }
        }
        joined = out;
        i += 1;
    }
    marks::finish(&mut pen, &mut pending);
    for p in &mut pen.points {
        p.x -= x;
    }
    Ok((
        Gesture {
            points: pen.points,
            ..Default::default()
        },
        -x + 0.07,
    ))
}
