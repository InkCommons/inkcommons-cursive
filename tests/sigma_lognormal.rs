use inkcommons_cursive::sigma_lognormal::{
    approximate, sample, Error, LayoutErrorSigma, Primitive,
};
use std::f64::consts::FRAC_PI_2;

fn command() -> Primitive {
    Primitive {
        onset_ms: 0.0,
        mu: 0.0,
        sigma: 0.35,
        length: 10.0,
        start_angle: 0.0,
        end_angle: 0.0,
    }
}

#[test]
fn straight_profile_preserves_scale_and_synthetic_channels() {
    let points = sample(&[command()], (3.0, 4.0), 5000.0, 10.0, 7).unwrap();
    assert_eq!(
        (
            points[0].x,
            points[0].y,
            points[0].time_ms,
            points[0].pen_down
        ),
        (3.0, 4.0, 0.0, 0)
    );
    assert!(points
        .iter()
        .skip(1)
        .all(|p| p.pen_down == 1 && p.letter == 7 && p.pressure == 0.5));
    assert!(points
        .windows(2)
        .all(|p| p[1].time_ms > p[0].time_ms && p[1].x >= p[0].x));
    assert!((points[100].x - 8.0).abs() < 1e-5); // CDF at exp(mu) is one half.
    assert!((points.last().unwrap().x - 13.0).abs() < 0.001);
    assert!(points.iter().all(|p| (p.y - 4.0).abs() < 1e-12));
}

#[test]
fn turning_arc_and_overlapping_commands_superimpose() {
    let curved = Primitive {
        end_angle: FRAC_PI_2,
        ..command()
    };
    let arc = sample(&[curved], (0.0, 0.0), 5000.0, 10.0, 0).unwrap();
    let endpoint = arc.last().unwrap();
    let expected = 10.0 / FRAC_PI_2;
    assert!((endpoint.x - expected).abs() < 0.001 && (endpoint.y - expected).abs() < 0.001);
    let vertical = Primitive {
        onset_ms: 500.0,
        start_angle: FRAC_PI_2,
        end_angle: FRAC_PI_2,
        ..command()
    };
    let a = sample(&[curved], (0.0, 0.0), 2200.0, 20.0, 0).unwrap();
    let b = sample(&[vertical], (0.0, 0.0), 2200.0, 20.0, 0).unwrap();
    let both = sample(&[curved, vertical], (0.0, 0.0), 2200.0, 20.0, 0).unwrap();
    for ((a, b), combined) in a.iter().zip(&b).zip(&both) {
        assert!((combined.x - a.x - b.x).abs() < 1e-10);
        assert!((combined.y - a.y - b.y).abs() < 1e-10);
    }
}

#[test]
fn negative_onset_starts_at_requested_origin_and_last_time_is_exact() {
    let points = sample(
        &[Primitive {
            onset_ms: -500.0,
            ..command()
        }],
        (10.0, 20.0),
        101.0,
        30.0,
        3,
    )
    .unwrap();
    assert_eq!((points[0].x, points[0].y), (10.0, 20.0));
    assert_eq!(points.last().unwrap().time_ms, 101.0);
    assert!(points.windows(2).all(|p| p[1].time_ms > p[0].time_ms));
}

#[test]
fn invalid_and_excessive_requests_are_rejected() {
    for primitive in [
        Primitive {
            sigma: 0.0,
            ..command()
        },
        Primitive {
            mu: f64::NAN,
            ..command()
        },
        Primitive {
            length: -1.0,
            ..command()
        },
        Primitive {
            onset_ms: f64::INFINITY,
            ..command()
        },
    ] {
        assert_eq!(
            sample(&[primitive], (0.0, 0.0), 100.0, 1.0, 0),
            Err(Error::InvalidInput)
        );
    }
    assert_eq!(
        sample(&[], (0.0, 0.0), 100.0, 1.0, 0),
        Err(Error::InvalidInput)
    );
    assert_eq!(
        sample(&[command()], (0.0, 0.0), 200000.0, 1.0, 0),
        Err(Error::TooLarge)
    );
}

#[test]
fn experimental_text_preserves_pen_lifts_and_stays_near_the_reference() {
    for word in ["bonjour", "été", "ij"] {
        let original = inkcommons_cursive::layout_text(word, 7).unwrap();
        let generated = inkcommons_cursive::sigma_lognormal::layout_text(word, 7, 3.0).unwrap();
        for letter in original.iter().map(|p| p.letter) {
            assert!(
                generated.iter().any(|p| p.letter == letter),
                "letter {letter} missing from {word}"
            );
        }
        let source: Vec<_> = original.chunk_by(|_, b| b.pen_down != 0).collect();
        let output: Vec<_> = generated.chunk_by(|_, b| b.pen_down != 0).collect();
        assert_eq!(source.len(), output.len(), "lifts for {word}");
        assert!(generated.windows(2).all(|p| p[1].time_ms > p[0].time_ms));
        for (reference, actual) in source.iter().zip(output) {
            assert_eq!(reference[0].time_ms, actual[0].time_ms);
            assert_eq!(
                reference.last().unwrap().time_ms,
                actual.last().unwrap().time_ms
            );
            assert!((reference[0].x - actual[0].x).hypot(reference[0].y - actual[0].y) < 1e-10);
            assert!(
                (reference.last().unwrap().x - actual.last().unwrap().x)
                    .hypot(reference.last().unwrap().y - actual.last().unwrap().y)
                    < 0.02
            );
            // A short chord plan should remain close to the source polyline.
            for point in actual {
                let nearest = reference
                    .iter()
                    .map(|p| (p.x - point.x).hypot(p.y - point.y))
                    .fold(f64::INFINITY, f64::min);
                assert!(nearest < 0.15, "{word}: geometry deviated by {nearest}");
            }
        }
    }
}

#[test]
fn text_adapter_rejects_bad_input_without_changing_normal_layout() {
    let original = inkcommons_cursive::layout_text("i", 7).unwrap();
    assert_eq!(approximate(&original, 0.0), Err(Error::InvalidInput));
    assert!(matches!(
        inkcommons_cursive::sigma_lognormal::layout_text("", 7, 3.0),
        Err(LayoutErrorSigma::Layout(_))
    ));
    assert_eq!(inkcommons_cursive::layout_text("i", 7).unwrap(), original);
}
