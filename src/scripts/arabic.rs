//! A first unvocalized Arabic pen hand. Every connection enters on the
//! right and leaves on the left at y=10. Separate marks return to the
//! source letter after the connected body. No reflection of the strokes.
use super::{blank, strokes::draw, Unit};
use crate::{handwriting::Pen, Gesture, LayoutError};

pub(super) fn letter(c: char) -> bool {
    matches!(c,'ء'..='غ'|'ف'..='ي'|'پ'|'چ'|'ژ'|'ک'|'گ'|'ی'|'ے'|'ہ')
}

fn joins_left(c: char) -> bool {
    !matches!(
        c,
        'ء' | 'آ' | 'أ' | 'ؤ' | 'إ' | 'ا' | 'د' | 'ذ' | 'ر' | 'ز' | 'و' | 'ة' | 'ى' | 'ژ' | 'ے'
    )
}

type Shape = (i32, &'static str, &'static str);
fn shape(c: char, incoming: bool, out: bool) -> Option<Shape> {
    // Body and supplementary pen strokes use the same local origin.
    let g = match c {
        'ا' | 'أ' | 'إ' | 'آ' => (
            4,
            if incoming {
                "4 10 q 1 11 1 -6"
            } else {
                "2 -6 q 1 0 2 10"
            },
            match c {
                'أ' => "3 -10 q -2 -10 2 -8 0 -7",
                'إ' => "3 12 q -1 11 2 14 0 15",
                'آ' => "5 -8 q 4 -10 2 -8 q 0 -7 -1 -9",
                _ => "",
            },
        ),
        'ء' => (8, "6 4 c 2 1 -1 8 6 7 0 10", ""),
        'ب' | 'ت' | 'ث' | 'ن' | 'ي' | 'ئ' | 'ى' | 'ی' | 'پ' => {
            let (w, b, x) = if out {
                (6, "6 10 q 3 10 3 5 q 3 10 0 10", 3)
            } else if c == 'ن' {
                (13, "13 10 q 12 10 12 5 c 15 18 -3 19 2 6", 6)
            } else if matches!(c, 'ي' | 'ئ' | 'ى' | 'ی') {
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
                (17, "17 10 q 16 10 16 5 c 19 12 -3 13 2 5", 8)
            };
            let marks = match (c, x) {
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
                ('ئ', _) => "12 1 q 7 -1 9 3 6 4",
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
        'د' | 'ذ' => (
            9,
            if incoming {
                "9 10 q 7 10 5 2 q 13 11 0 10"
            } else {
                "4 2 q 14 11 0 10"
            },
            if c == 'ذ' { "4 -2 4 -1" } else { "" },
        ),
        'ر' | 'ز' | 'ژ' => (
            9,
            if incoming {
                "9 10 q 7 10 7 6 q 10 14 0 16"
            } else {
                "7 6 q 10 14 0 16"
            },
            match c {
                'ز' => "6 1 6 2",
                'ژ' => "4 1 4 2;8 1 8 2;6 -2 6 -1",
                _ => "",
            },
        ),
        'س' | 'ش' => {
            if out {
                (
                    15,
                    "15 10 q 14 10 13 6 c 14 10 9 12 9 6 c 10 10 5 12 5 6 q 5 11 0 10",
                    if c == 'ش' {
                        "7 2 7 3;11 2 11 3;9 -1 9 0"
                    } else {
                        ""
                    },
                )
            } else {
                (
                    22,
                    "22 10 q 21 10 20 6 c 21 10 16 12 16 6 c 17 10 12 12 12 6 c 15 17 -3 20 2 7",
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
                    "16 10 5 10 c 16 -4 23 12 5 10 q 3 6 3 7 q 3 10 0 10",
                    if c == 'ض' { "11 0 11 1" } else { "" },
                )
            } else {
                (
                    23,
                    "23 10 12 10 c 23 -4 30 12 12 10 q 10 6 10 7 c 13 18 -3 18 2 7",
                    if c == 'ض' { "18 0 18 1" } else { "" },
                )
            }
        }
        'ط' | 'ظ' => (
            14,
            "14 10 2 10 c 15 -6 21 11 0 10;3 -6 4 8",
            if c == 'ظ' { "9 0 9 1" } else { "" },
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
                    "9 10 c 6 10 1 8 4 5 c 9 0 9 11 0 10",
                    if c == 'ق' {
                        "3 0 3 1;7 0 7 1"
                    } else {
                        "5 0 5 1"
                    },
                )
            } else if c == 'ق' {
                (
                    15,
                    "15 10 c 11 10 7 9 10 6 c 16 0 16 15 6 15 q -1 15 2 8",
                    "9 1 9 2;13 1 13 2",
                )
            } else {
                (
                    17,
                    "17 10 c 11 9 10 8 12 5 c 18 -1 19 10 12 10 q -3 13 2 5",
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
        'ك' | 'ک' | 'گ' => (
            12,
            match (incoming, out) {
                (true, true) => "12 10 4 2 11 -3 4 2 q 16 11 0 10",
                (false, true) => "11 -3 4 2 q 16 11 0 10",
                (true, false) => "12 10 4 2 11 -3 4 2 c 17 11 -2 13 2 6",
                (false, false) => "11 -3 4 2 c 17 11 -2 13 2 6",
            },
            if c == 'گ' { "10 -6 3 -1" } else { "" },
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
                (10, "10 10 c 5 10 2 10 4 6 c 7 3 11 11 4 9 0 10", "")
            } else {
                (10, "10 10 c 7 11 3 10 5 6 c 9 3 12 11 6 9 q -1 8 2 19", "")
            }
        }
        'و' | 'ؤ' => (
            10,
            "10 10 c 6 10 1 9 4 6 c 9 0 13 15 0 16",
            if c == 'ؤ' {
                "8 -1 q -1 -1 6 2 3 3"
            } else {
                ""
            },
        ),
        'ه' | 'ة' | 'ہ' => (
            10,
            match (incoming, out) {
                (false, true) => "5 2 c 15 10 5 12 3 8 c 0 5 7 3 6 8 q 6 10 0 10",
                (true, true) => "10 10 c 2 10 2 3 5 4 c 11 5 7 15 4 14 q 1 14 4 10 0 10",
                (false, false) => "3 3 c 0 8 2 12 7 9 q 12 7 3 3",
                (true, false) => "10 10 q 6 11 7 3 c 6 4 -3 9 6 8",
            },
            if c == 'ة' { "2 0 2 1;6 0 6 1" } else { "" },
        ),
        'ے' => (20, "20 10 q 18 7 15 9 q -13 14 11 16", ""),
        _ => return None,
    };
    Some(g)
}

pub(super) fn word(units: &[Unit]) -> Result<(Gesture, f64), LayoutError> {
    let mut pen = Pen::default();
    let mut ink = blank();
    let mut x = 0.;
    let mut joined = false;
    let mut pending = Vec::new();
    let mut i = 0;
    let scale = 0.061;
    while i < units.len() {
        let u = units[i];
        let next = units.get(i + 1).map(|u| u.c);
        let mut out = joins_left(u.c) && next.is_some_and(|c| c != 'ء');
        if i > 0 && !joined {
            x -= 2.2 * scale;
        }
        if u.c == 'ل' && next == Some('ا') {
            let start = if joined {
                "12 10 q 9 11 9 -6 q 10 6 1 10"
            } else {
                "10 -6 q 10 6 1 10"
            };
            x -= 12. * scale;
            let map = |a: f64, b: f64| (x + a * scale, (b - 10.) * scale);
            draw(&mut pen, start, u.at, map, joined);
            draw(
                &mut pen,
                "1 -5 q 8 4 9 9 q 8 11 1 10",
                units[i + 1].at,
                map,
                false,
            );
            i += 1;
            out = false;
        } else {
            let (w, body, marks) =
                shape(u.c, joined, out).ok_or(LayoutError::UnsupportedCharacter(u.c))?;
            x -= f64::from(w) * scale;
            draw(
                &mut pen,
                body,
                u.at,
                |a, b| (x + a * scale, (b - 10.) * scale),
                joined,
            );
            if !marks.is_empty() {
                pending.push((x, u.at, marks))
            }
        }
        joined = out;
        i += 1;
    }
    for (x, id, data) in pending {
        draw(
            &mut pen,
            data,
            id,
            |a, b| (x + a * scale, (b - 10.) * scale),
            false,
        );
    }
    for p in &mut pen.points {
        p.x -= x;
    }
    ink.points = pen.points;
    Ok((ink, -x + 0.07))
}
