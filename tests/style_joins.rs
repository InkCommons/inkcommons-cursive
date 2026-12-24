//! Joins per pair of letters, with synthetic profiles only.
use inkcommons_cursive::{
    layout_french_styled, CursiveOptions, FrenchHand, FrenchStyle, Gesture, JoinStyle, LayoutError,
    MarkSchedule, PenPoint, ShapeModel, StyleProfile, Writer,
};

const BODY: f64 = 0.42;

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

fn draw(text: &str, seed: u64, pen: &CursiveOptions, profile: &StyleProfile) -> Gesture {
    try_draw(text, seed, pen, profile).unwrap()
}

fn still() -> CursiveOptions {
    CursiveOptions {
        variation: 0.,
        slant: 0.,
        ..Default::default()
    }
}

fn join(p_connect: f64) -> JoinStyle {
    JoinStyle {
        p_connect,
        exit_height: None,
        entry_height: None,
        curve: None,
    }
}

fn with_join(a: char, b: char, j: JoinStyle) -> StyleProfile {
    let mut p = StyleProfile::default();
    p.joins.insert((a, b), j);
    p
}

fn lifts(g: &Gesture) -> usize {
    g.points.iter().filter(|p| p.pen_down == 0).count()
}

fn letter(g: &Gesture, index: u32) -> Vec<PenPoint> {
    g.points
        .iter()
        .filter(|p| p.letter == index)
        .copied()
        .collect()
}

#[test]
fn a_join_that_is_always_made_changes_nothing() {
    let p = with_join('n', 'u', join(1.));
    for seed in 0..4 {
        let pen = CursiveOptions::default();
        assert_eq!(
            draw("nuance", seed, &pen, &p),
            draw("nuance", seed, &pen, &StyleProfile::NEUTRAL)
        );
    }
}

#[test]
fn the_connection_rate_lifts_the_pen() {
    let never = with_join('n', 'u', join(0.));
    let plain = draw("nuance", 2, &still(), &StyleProfile::NEUTRAL);
    let lifted = draw("nuance", 2, &still(), &never);
    assert_eq!(lifts(&lifted), lifts(&plain) + 1);
    // The new stroke starts the u.
    let start = lifted
        .points
        .iter()
        .filter(|q| q.pen_down == 0)
        .find(|q| q.letter == 1)
        .unwrap();
    assert!(
        start.x
            > letter(&lifted, 0)
                .iter()
                .map(|q| q.x)
                .fold(f64::MIN, f64::max)
    );
    // Other pairs keep their joins.
    assert_eq!(
        lifts(&draw("anse", 2, &still(), &never)),
        lifts(&draw("anse", 2, &still(), &StyleProfile::NEUTRAL))
    );

    let half = with_join('n', 'u', join(0.5));
    let pen = CursiveOptions::default();
    let base = lifts(&draw("nuance", 0, &pen, &StyleProfile::NEUTRAL));
    let share = (0..300)
        .filter(|&s| lifts(&draw("nuance", s, &pen, &half)) > base)
        .count() as f64
        / 300.;
    assert!((0.4..0.6).contains(&share), "{share}");
    assert_eq!(
        draw("nuance", 9, &pen, &half),
        draw("nuance", 9, &pen, &half)
    );
}

#[test]
fn exit_and_entry_heights_move_the_join() {
    let exit = with_join(
        'n',
        'n',
        JoinStyle {
            exit_height: Some(0.8),
            ..join(1.)
        },
    );
    let g = draw("nn", 1, &still(), &exit);
    let end = *letter(&g, 0).last().unwrap();
    assert!((end.y + 0.8 * BODY).abs() < 1e-9, "{}", end.y);
    assert_eq!(lifts(&g), 1);

    let entry = with_join(
        'n',
        'n',
        JoinStyle {
            entry_height: Some(0.6),
            ..join(1.)
        },
    );
    let plain = draw("nn", 1, &still(), &StyleProfile::NEUTRAL);
    let moved = draw("nn", 1, &still(), &entry);
    let xy =
        |g: &Gesture, i| -> Vec<(f64, f64)> { letter(g, i).iter().map(|q| (q.x, q.y)).collect() };
    assert_eq!(xy(&plain, 0), xy(&moved, 0));
    assert_ne!(xy(&plain, 1), xy(&moved, 1));
    assert!(moved
        .points
        .iter()
        .all(|q| q.x.is_finite() && q.y.is_finite()));
}

#[test]
fn a_join_curve_shapes_the_connection() {
    let curve = |bulge: f64| {
        with_join(
            'n',
            'n',
            JoinStyle {
                curve: Some(ShapeModel {
                    mean: vec![
                        (0., 0.),
                        (0.25, bulge),
                        (0.5, bulge * 1.4),
                        (0.75, bulge),
                        (1., 0.),
                    ],
                    modes: vec![],
                }),
                ..join(1.)
            },
        )
    };
    // Early points of the connection: higher on paper (smaller y) when the
    // curve bulges up than when it bulges down.
    let early = |p: &StyleProfile| {
        let g = draw("nn", 1, &still(), p);
        letter(&g, 1)[..6].iter().map(|q| q.y).sum::<f64>() / 6.
    };
    assert!(early(&curve(0.3)) < early(&curve(-0.3)) - 0.005);
    assert_ne!(
        draw("nn", 1, &still(), &curve(0.)),
        draw("nn", 1, &still(), &StyleProfile::NEUTRAL)
    );
}

#[test]
fn invalid_joins_are_refused() {
    let bad_curve = JoinStyle {
        curve: Some(ShapeModel {
            mean: vec![(0., 0.)],
            modes: vec![],
        }),
        ..join(1.)
    };
    for bad in [
        join(1.5),
        join(f64::NAN),
        JoinStyle {
            exit_height: Some(5.),
            ..join(1.)
        },
        bad_curve,
    ] {
        assert_eq!(
            try_draw("nu", 1, &still(), &with_join('n', 'u', bad)),
            Err(LayoutError::InvalidOptions)
        );
    }
}
