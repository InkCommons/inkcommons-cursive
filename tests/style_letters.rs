//! Letter templates and allographs, with synthetic profiles only.
use inkcommons_cursive::{
    layout_french_styled, Allograph, CursiveOptions, FrenchHand, FrenchStyle, Gesture, LayoutError,
    MarkSchedule, Mode, PenPoint, ShapeModel, StyleProfile, Writer,
};
use std::f64::consts::TAU;

const BODY: f64 = 0.42;

fn draw(text: &str, seed: u64, pen: &CursiveOptions, profile: &StyleProfile) -> Gesture {
    try_draw(text, seed, pen, profile).unwrap()
}

fn try_draw(
    text: &str,
    seed: u64,
    pen: &CursiveOptions,
    profile: &StyleProfile,
) -> Result<Gesture, LayoutError> {
    layout_french_styled(
        text,
        seed,
        pen,
        &FrenchStyle::default(),
        FrenchHand::Connected,
        &Writer::default(),
        MarkSchedule::default(),
        profile,
    )
}

fn still() -> CursiveOptions {
    CursiveOptions {
        variation: 0.,
        slant: 0.,
        ..Default::default()
    }
}

/// An anticlockwise ellipse from its top right, `n` points.
fn ellipse(width: f64, height: f64, n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let t = TAU * (0.1 + i as f64 / (n - 1) as f64);
            (width / 2. * (1. + t.cos()), height / 2. * (1. + t.sin()))
        })
        .collect()
}

fn shape(mean: Vec<(f64, f64)>, modes: Vec<Mode>) -> ShapeModel {
    ShapeModel { mean, modes }
}

/// Widen the shape: every point moves right in proportion to x.
fn widen(mean: &[(f64, f64)], variance: f64) -> Mode {
    Mode {
        variance,
        vector: mean.iter().map(|p| (p.0 * 0.3, 0.)).collect(),
    }
}

fn with_letter(ch: char, allographs: Vec<Allograph>) -> StyleProfile {
    let mut p = StyleProfile::default();
    p.letters.insert(ch, allographs);
    p
}

fn letter(g: &Gesture, index: u32) -> Vec<PenPoint> {
    g.points
        .iter()
        .filter(|p| p.letter == index)
        .copied()
        .collect()
}

fn extent(points: &[PenPoint]) -> (f64, f64) {
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in points {
        (x0, x1, y0, y1) = (x0.min(p.x), x1.max(p.x), y0.min(p.y), y1.max(p.y));
    }
    (x1 - x0, y1 - y0)
}

#[test]
fn a_template_replaces_the_hand_s_letter() {
    let o = ellipse(0.8, 1.4, 24);
    let p = with_letter(
        'o',
        vec![Allograph {
            frequency: 1.,
            own_structure: false,
            strokes: vec![shape(o, vec![])],
        }],
    );
    let plain = draw("o", 1, &still(), &StyleProfile::NEUTRAL);
    let styled = draw("o", 1, &still(), &p);
    assert_ne!(plain, styled);
    let (w, h) = extent(&styled.points);
    assert!((h - 1.4 * BODY).abs() < 0.02 * BODY, "{h}");
    assert!((w - 0.8 * BODY).abs() < 0.03 * BODY, "{w}");
    // Other letters keep the hand's form.
    let word = draw("non", 1, &still(), &p);
    let hand = draw("non", 1, &still(), &StyleProfile::NEUTRAL);
    // Pressure and timing depend on the whole joined stroke; the path not.
    let xy = |g: &Gesture| -> Vec<(f64, f64)> { letter(g, 0).iter().map(|q| (q.x, q.y)).collect() };
    assert_eq!(xy(&word), xy(&hand));
    assert_eq!(
        word.points.iter().filter(|q| q.pen_down == 0).count(),
        hand.points.iter().filter(|q| q.pen_down == 0).count()
    );
}

#[test]
fn modes_vary_with_the_seed_and_vanish_without_variation() {
    let o = ellipse(0.8, 1., 24);
    let p = with_letter(
        'o',
        vec![Allograph {
            frequency: 1.,
            own_structure: false,
            strokes: vec![shape(o.clone(), vec![widen(&o, 1.)])],
        }],
    );
    let pen = CursiveOptions {
        variation: 1.,
        slant: 0.,
        ..Default::default()
    };
    let width = |seed, pen: &CursiveOptions| extent(&draw("o", seed, pen, &p).points).0;
    let widths: Vec<f64> = (0..12).map(|s| width(s, &pen)).collect();
    assert!(
        widths.iter().cloned().fold(f64::MIN, f64::max)
            - widths.iter().cloned().fold(f64::MAX, f64::min)
            > 0.03
    );
    assert_eq!(draw("o", 3, &pen, &p), draw("o", 3, &pen, &p));
    // Without variation every seed writes the mean.
    assert_eq!(width(1, &still()), width(2, &still()));
}

#[test]
fn allographs_follow_their_frequencies() {
    let narrow = ellipse(0.5, 1., 16);
    let wide = ellipse(1.2, 1., 16);
    let p = with_letter(
        'o',
        vec![
            Allograph {
                frequency: 0.7,
                own_structure: false,
                strokes: vec![shape(narrow, vec![])],
            },
            Allograph {
                frequency: 0.3,
                own_structure: false,
                strokes: vec![shape(wide, vec![])],
            },
        ],
    );
    let pen = CursiveOptions {
        slant: 0.,
        ..Default::default()
    };
    let wide_share = (0..300)
        .filter(|&s| extent(&draw("o", s, &pen, &p).points).0 > 0.85 * BODY)
        .count() as f64
        / 300.;
    assert!((0.2..0.4).contains(&wide_share), "{wide_share}");
    // Without variation the most frequent form is written.
    assert!(extent(&draw("o", 5, &still(), &p).points).0 < 0.85 * BODY);
}

#[test]
fn the_shortest_extra_stroke_becomes_the_dot() {
    let stem = vec![(0., 0.), (0.1, 0.5), (0.2, 1.), (0.3, 0.5), (0.4, 0.)];
    let dot = vec![(0.2, 1.6), (0.22, 1.62)];
    let p = with_letter(
        'i',
        vec![Allograph {
            frequency: 1.,
            own_structure: false,
            strokes: vec![shape(stem, vec![]), shape(dot, vec![])],
        }],
    );
    let g = draw("i", 1, &still(), &p);
    assert_eq!(g.marks.len(), 1);
    let dot = &g.points[g.marks[0].range.clone()];
    let top = dot.iter().map(|q| q.y).fold(f64::MAX, f64::min);
    assert!((top + 1.6 * BODY).abs() < 0.03 * BODY, "{top}");
}

#[test]
fn a_template_that_does_not_fit_the_glyph_is_ignored() {
    // Three strokes for an o, which the hand writes in one.
    let o = ellipse(0.8, 1., 8);
    let p = with_letter(
        'o',
        vec![Allograph {
            frequency: 1.,
            own_structure: false,
            strokes: vec![shape(o.clone(), vec![]); 3],
        }],
    );
    let pen = CursiveOptions::default();
    assert_eq!(
        draw("bonjour", 4, &pen, &p),
        draw("bonjour", 4, &pen, &StyleProfile::NEUTRAL)
    );
}

#[test]
fn invalid_templates_are_refused() {
    let o = ellipse(0.8, 1., 8);
    for bad in [
        vec![],
        vec![Allograph {
            frequency: 0.,
            own_structure: false,
            strokes: vec![shape(o.clone(), vec![])],
        }],
        vec![Allograph {
            frequency: 1.,
            own_structure: false,
            strokes: vec![shape(vec![(0., 0.)], vec![])],
        }],
        vec![Allograph {
            frequency: 1.,
            own_structure: false,
            strokes: vec![shape(
                o.clone(),
                vec![Mode {
                    variance: 1.,
                    vector: vec![(0., 0.); 3],
                }],
            )],
        }],
        vec![Allograph {
            frequency: 1.,
            own_structure: false,
            strokes: vec![shape(vec![(f64::NAN, 0.), (1., 1.)], vec![])],
        }],
    ] {
        assert_eq!(
            try_draw("o", 1, &still(), &with_letter('o', bad)),
            Err(LayoutError::InvalidOptions)
        );
    }
}

fn own(strokes: Vec<Vec<(f64, f64)>>) -> Allograph {
    Allograph {
        frequency: 1.,
        strokes: strokes.into_iter().map(|m| shape(m, vec![])).collect(),
        own_structure: true,
    }
}

/// A print M in four strokes: two stems and two diagonals, narrow.
fn print_m() -> Vec<Vec<(f64, f64)>> {
    vec![
        vec![(0., 0.), (0., 1.2), (0., 2.4)],
        vec![(0., 2.4), (0.3, 1.6), (0.6, 0.8)],
        vec![(0.6, 0.8), (0.9, 1.6), (1.2, 2.4)],
        vec![(1.2, 2.4), (1.2, 1.2), (1.2, 0.)],
    ]
}

#[test]
fn a_writer_s_own_structure_replaces_a_glyph_that_does_not_fit() {
    let lifts = |g: &Gesture, i| letter(g, i).iter().filter(|q| q.pen_down == 0).count();
    let forced = with_letter('M', vec![own(print_m())]);
    let kept = with_letter(
        'M',
        vec![Allograph {
            own_structure: false,
            ..own(print_m())
        }],
    );
    let plain = draw("Merci", 2, &still(), &StyleProfile::NEUTRAL);
    assert_eq!(draw("Merci", 2, &still(), &kept), plain);
    let g = draw("Merci", 2, &still(), &forced);
    assert_eq!(lifts(&g, 0), 4);
    let (w, h) = extent(&letter(&g, 0));
    assert!(
        (w - 1.2 * BODY).abs() < 0.02 && (h - 2.4 * BODY).abs() < 0.02,
        "{w} {h}"
    );
    // The pen lifts after it; the next letter starts to its right.
    assert_eq!(lifts(&g, 1), 1);
    let right = letter(&g, 0).iter().map(|q| q.x).fold(f64::MIN, f64::max);
    assert!(letter(&g, 1)[0].x > right);
    assert_eq!(g, draw("Merci", 2, &still(), &forced));
}

#[test]
fn own_forms_write_symbols_and_characters_the_hand_lacks() {
    let bang = with_letter(
        '!',
        vec![own(vec![
            vec![(0.1, 2.4), (0.08, 1.6), (0.05, 0.6)],
            vec![(0.04, 0.05), (0.05, 0.)],
        ])],
    );
    let plain = draw("oui !", 1, &still(), &StyleProfile::NEUTRAL);
    let g = draw("oui !", 1, &still(), &bang);
    assert_ne!(letter(&plain, 4), letter(&g, 4));
    assert_eq!(letter(&g, 4).iter().filter(|q| q.pen_down == 0).count(), 2);
    // The letters before it keep their path.
    let xy =
        |g: &Gesture, i| -> Vec<(f64, f64)> { letter(g, i).iter().map(|q| (q.x, q.y)).collect() };
    assert_eq!(xy(&plain, 0), xy(&g, 0));

    let missing = '\u{2042}';
    let text = format!("a{missing}");
    assert_eq!(
        try_draw(&text, 1, &still(), &StyleProfile::NEUTRAL),
        Err(LayoutError::UnsupportedCharacter(missing))
    );
    let p = with_letter(
        missing,
        vec![own(vec![vec![(0., 0.), (0.5, 1.), (1., 0.)]])],
    );
    let g = draw(&text, 1, &still(), &p);
    assert!(!letter(&g, 1).is_empty());
}
