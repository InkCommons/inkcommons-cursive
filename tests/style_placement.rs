//! Placement of profile letters among their neighbours, with synthetic
//! profiles only.
use inkcommons_cursive::{
    layout_french_styled, Allograph, CursiveOptions, FrenchHand, FrenchStyle, Gesture,
    MarkSchedule, PenPoint, ShapeModel, StyleProfile, Writer,
};

const BODY: f64 = 0.42;

fn draw(text: &str, pen: &CursiveOptions, profile: &StyleProfile) -> Gesture {
    layout_french_styled(
        text,
        3,
        pen,
        &FrenchStyle::default(),
        FrenchHand::Connected,
        &Writer::default(),
        MarkSchedule::default(),
        profile,
    )
    .unwrap()
}

fn still() -> CursiveOptions {
    CursiveOptions {
        variation: 0.,
        slant: 0.,
        ..Default::default()
    }
}

fn allograph(strokes: Vec<Vec<(f64, f64)>>, own_structure: bool) -> Allograph {
    Allograph {
        frequency: 1.,
        strokes: strokes
            .into_iter()
            .map(|mean| ShapeModel {
                mean,
                modes: vec![],
            })
            .collect(),
        own_structure,
    }
}

fn with(letters: &[(char, Allograph)]) -> StyleProfile {
    let mut p = StyleProfile::default();
    for (c, a) in letters {
        p.letters.insert(*c, vec![a.clone()]);
    }
    p
}

fn letter(g: &Gesture, index: u32) -> Vec<PenPoint> {
    g.points
        .iter()
        .filter(|p| p.letter == index && p.pen_down != 0)
        .copied()
        .collect()
}

/// Largest horizontal intrusion of letter `b` into letter `a` at the same
/// height (bands of a quarter body), above the join (a third of a body over
/// the baseline: the join may pass under a letter that ends left).
fn intrusion(g: &Gesture, a: u32, b: u32) -> f64 {
    let (pa, pb) = (letter(g, a), letter(g, b));
    let join = (pa.last().unwrap().x, pa.last().unwrap().y);
    let away = |p: &PenPoint| (p.x - join.0).hypot(p.y - join.1) > 0.35 * BODY && p.y < -BODY / 3.;
    let band = |y: f64| (y / (0.25 * BODY)).floor() as i64;
    let mut worst = f64::NEG_INFINITY;
    for p in pa.iter().filter(|p| away(p)) {
        for q in pb.iter().filter(|q| away(q) && band(q.y) == band(p.y)) {
            worst = worst.max(p.x - q.x);
        }
    }
    worst
}

/// An s that ends back at its left, as many writers end it.
fn s_ending_left() -> Vec<Vec<(f64, f64)>> {
    vec![vec![
        (0.0, 0.1),
        (0.35, 0.7),
        (0.55, 1.05),
        (0.6, 0.6),
        (0.5, 0.2),
        (0.25, 0.0),
        (0.05, 0.05),
    ]]
}

#[test]
fn a_letter_that_ends_left_of_its_ink_does_not_run_into_the_next() {
    let pen = still();
    for own_structure in [false, true] {
        let profile = with(&[('s', allograph(s_ending_left(), own_structure))]);
        for text in ["sim", "su", "se"] {
            let g = draw(text, &pen, &profile);
            let i = intrusion(&g, 0, 1);
            assert!(
                i < 0.0,
                "{text} own {own_structure}: next letter reaches {i:.3} into the s"
            );
        }
    }
    // Without a profile the hand is unchanged (see tests/golden.rs).
    let plain = draw("sim", &pen, &StyleProfile::NEUTRAL);
    assert!(intrusion(&plain, 0, 1) < 0.05);
}

#[test]
fn a_single_stroke_own_letter_joins_its_neighbours() {
    // A looped t without a bar: one stroke, where the hand's t has two.
    let looped_t = vec![vec![
        (0.0, 0.1),
        (0.4, 1.6),
        (0.45, 2.2),
        (0.3, 1.6),
        (0.3, 0.3),
        (0.5, 0.0),
        (0.8, 0.2),
    ]];
    let profile = with(&[('t', allograph(looped_t, true))]);
    let g = draw("ete", &still(), &profile);
    let lifts = |i: u32| {
        g.points
            .iter()
            .filter(|p| p.letter == i && p.pen_down == 0)
            .count()
    };
    assert_eq!(lifts(1), 0, "the t starts from the e's exit");
    assert_eq!(lifts(2), 0, "the next e starts from the t's exit");
    // Several strokes in the writer's structure still end with a lift: a
    // print n, stem then arch.
    let print_n = vec![
        vec![(0.0, 1.0), (0.0, 0.5), (0.0, 0.0)],
        vec![(0.0, 0.7), (0.3, 1.0), (0.6, 0.7), (0.6, 0.0)],
    ];
    let profile = with(&[('n', allograph(print_n, true))]);
    let g = draw("ene", &still(), &profile);
    assert!(g.points.iter().any(|p| p.letter == 2 && p.pen_down == 0));
}

#[test]
fn a_writer_s_letter_keeps_its_width_under_the_pen_s_width() {
    let o: Vec<(f64, f64)> = (0..24)
        .map(|i| {
            let t = std::f64::consts::TAU * (0.1 + i as f64 / 23.);
            (0.4 * (1. + t.cos()), 0.5 * (1. + t.sin()))
        })
        .collect();
    let profile = with(&[('o', allograph(vec![o], false))]);
    let width = |w: f64| {
        let g = draw(
            "o",
            &CursiveOptions {
                width: w,
                ..still()
            },
            &profile,
        );
        let xs: Vec<f64> = letter(&g, 0).iter().map(|p| p.x).collect();
        xs.iter().copied().fold(f64::MIN, f64::max) - xs.iter().copied().fold(f64::MAX, f64::min)
    };
    let (narrow, wide) = (width(0.8), width(1.4));
    assert!((narrow - wide).abs() < 0.01, "{narrow} {wide}");
    assert!((narrow - 0.8 * BODY).abs() < 0.03, "{narrow}");
}
