//! Global style parameters, with synthetic profiles only.
use inkcommons_cursive::{
    layout_french_styled, layout_french_with_marks, layout_school_styled, layout_school_with_marks,
    CursiveOptions, FrenchHand, FrenchStyle, Gesture, GlobalStyle, Jitter, LayoutError,
    MarkSchedule, PenPoint, StyleProfile, Writer,
};

fn draw(text: &str, seed: u64, hand: FrenchHand, profile: &StyleProfile) -> Gesture {
    draw_with(text, seed, hand, &hand.pen(), profile).unwrap()
}

fn draw_with(
    text: &str,
    seed: u64,
    hand: FrenchHand,
    pen: &CursiveOptions,
    profile: &StyleProfile,
) -> Result<Gesture, LayoutError> {
    layout_french_styled(
        text,
        seed,
        pen,
        &FrenchStyle::default(),
        hand,
        &Writer::default(),
        MarkSchedule::default(),
        profile,
    )
}

fn profile(edit: impl FnOnce(&mut GlobalStyle)) -> StyleProfile {
    let mut p = StyleProfile::default();
    edit(&mut p.global);
    p
}

/// A synthetic writer that changes every global parameter.
fn synthetic() -> StyleProfile {
    profile(|g| {
        g.size = 1.3;
        g.ascender = 1.2;
        g.descender = 0.8;
        g.letter_spacing = 0.1;
        g.baseline_angle = 2.;
        g.jitter = Jitter {
            height: 0.5,
            width: 1.5,
            baseline: 2.,
            lean: 0.,
            bow: 1.,
            rhythm: 0.5,
            word_spacing: 0.2,
            shape: 1.,
        };
        g.pause = 1.5;
        g.bend_slowdown = 0.7;
        g.pressure_curve = vec![0.6, 1.0, 1.2, 0.8];
    })
}

fn top(points: &[PenPoint]) -> f64 {
    points.iter().map(|p| p.y).fold(f64::INFINITY, f64::min)
}

fn bottom(points: &[PenPoint]) -> f64 {
    points.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max)
}

fn right(points: &[PenPoint]) -> f64 {
    points.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn the_neutral_profile_draws_every_hand_unchanged() {
    assert_eq!(StyleProfile::default(), StyleProfile::NEUTRAL);
    for hand in FrenchHand::ALL {
        for text in ["Où êtes-vous, Zoé ?", "le chat boit du lait"] {
            let plain = layout_french_with_marks(
                text,
                5,
                &hand.pen(),
                &FrenchStyle::default(),
                hand,
                &Writer::default(),
                MarkSchedule::default(),
            )
            .unwrap();
            assert_eq!(draw(text, 5, hand, &StyleProfile::NEUTRAL), plain);
            if let Some(f) = hand.school_features() {
                let args = (&f.pen(), &FrenchStyle::default(), &f, &Writer::default());
                let plain = layout_school_with_marks(
                    text,
                    5,
                    args.0,
                    args.1,
                    args.2,
                    args.3,
                    MarkSchedule::default(),
                )
                .unwrap();
                let styled = layout_school_styled(
                    text,
                    5,
                    args.0,
                    args.1,
                    args.2,
                    args.3,
                    MarkSchedule::default(),
                    &StyleProfile::NEUTRAL,
                )
                .unwrap();
                assert_eq!(styled, plain);
            }
        }
    }
}

#[test]
fn a_profile_is_deterministic_for_a_seed() {
    let p = synthetic();
    for hand in [FrenchHand::Connected, FrenchHand::Traditionnelle] {
        let a = draw("le chat boit du lait", 9, hand, &p);
        assert_eq!(a, draw("le chat boit du lait", 9, hand, &p));
        assert_ne!(a, draw("le chat boit du lait", 10, hand, &p));
        assert!(a
            .points
            .iter()
            .all(|q| q.x.is_finite() && q.y.is_finite() && (0.0..=1.0).contains(&q.pressure)));
        assert!(a.points.windows(2).all(|w| w[1].time_ms >= w[0].time_ms));
    }
}

#[test]
fn size_scales_the_ink_and_keeps_the_timing() {
    let hand = FrenchHand::Connected;
    let plain = draw("lait", 3, hand, &StyleProfile::NEUTRAL);
    let big = draw("lait", 3, hand, &profile(|g| g.size = 2.));
    assert_eq!(plain.points.len(), big.points.len());
    for (a, b) in plain.points.iter().zip(&big.points) {
        assert!((b.x - 2. * a.x).abs() < 1e-12 && (b.y - 2. * a.y).abs() < 1e-12);
        assert_eq!(
            (a.time_ms, a.pressure, a.pen_down),
            (b.time_ms, b.pressure, b.pen_down)
        );
    }
}

#[test]
fn ascenders_and_descenders_stretch_without_touching_the_body() {
    let pen = CursiveOptions {
        variation: 0.,
        slant: 0.,
        ..Default::default()
    };
    let hand = FrenchHand::Connected;
    let tall = profile(|g| g.ascender = 1.5);
    let deep = profile(|g| g.descender = 1.5);
    let body = |p: &StyleProfile| draw_with("nu", 1, hand, &pen, p).unwrap();
    // Body letters only overshoot their lines slightly: their extent barely
    // changes. (Curve handles move, so the sampling may differ.)
    let extent = |p: &StyleProfile| {
        let g = body(p);
        (top(&g.points), bottom(&g.points), right(&g.points))
    };
    let neutral = extent(&StyleProfile::NEUTRAL);
    for e in [extent(&tall), extent(&deep)] {
        assert!((e.0 - neutral.0).abs() < 0.01, "{e:?} {neutral:?}");
        assert!((e.1 - neutral.1).abs() < 0.01, "{e:?} {neutral:?}");
        assert!((e.2 - neutral.2).abs() < 0.01, "{e:?} {neutral:?}");
    }

    // Beyond a quarter body past the body lines, heights grow by half.
    let band = 0.25 * 0.42;
    let l = |p: &StyleProfile| top(&draw_with("l", 1, hand, &pen, p).unwrap().points);
    let line = neutral.0 - band;
    assert!(((l(&tall) - line) / (l(&StyleProfile::NEUTRAL) - line) - 1.5).abs() < 0.02);
    let p = |q: &StyleProfile| bottom(&draw_with("p", 1, hand, &pen, q).unwrap().points);
    assert!(((p(&deep) - band) / (p(&StyleProfile::NEUTRAL) - band) - 1.5).abs() < 0.02);
}

#[test]
fn letter_spacing_widens_a_word_without_new_lifts() {
    let hand = FrenchHand::Traditionnelle;
    let plain = draw("minimum", 4, hand, &StyleProfile::NEUTRAL);
    let wide = draw("minimum", 4, hand, &profile(|g| g.letter_spacing = 0.3));
    let lifts = |g: &Gesture| g.points.iter().filter(|p| p.pen_down == 0).count();
    assert_eq!(lifts(&plain), lifts(&wide));
    assert!(right(&wide.points) > right(&plain.points) + 6. * 0.3 * 0.42 * 0.9);
}

#[test]
fn the_baseline_angle_tilts_the_line() {
    let hand = FrenchHand::Connected;
    let plain = draw("le chat", 2, hand, &StyleProfile::NEUTRAL);
    let tilted = draw("le chat", 2, hand, &profile(|g| g.baseline_angle = 5.));
    let tan = 5f64.to_radians().tan();
    for (a, b) in plain.points.iter().zip(&tilted.points) {
        assert_eq!(a.x, b.x);
        assert!((b.y - (a.y + a.x * tan)).abs() < 1e-12);
    }
}

#[test]
fn each_jitter_channel_is_separate() {
    let hand = FrenchHand::Connected;
    // No random channel left: the seed no longer matters within a word.
    let still = profile(|g| {
        g.jitter = Jitter {
            height: 0.,
            width: 0.,
            baseline: 0.,
            lean: 0.,
            bow: 0.,
            rhythm: 0.,
            word_spacing: 0.,
            shape: 0.,
        }
    });
    assert_eq!(draw("nnnn", 1, hand, &still), draw("nnnn", 2, hand, &still));
    let height_only = profile(|g| {
        g.jitter = Jitter {
            height: 1.,
            ..still.global.jitter
        }
    });
    let a = draw("nnnn", 1, hand, &height_only);
    let b = draw("nnnn", 2, hand, &height_only);
    assert_ne!(a, b);

    // Word spacing varies only when asked, from its own stream.
    let gaps = |p: &StyleProfile, seed| {
        let g = draw("i i i i", seed, hand, p);
        let starts: Vec<f64> = (0..4)
            .map(|k| {
                g.points
                    .iter()
                    .find(|q| q.letter == 2 * k)
                    .map(|q| q.x)
                    .unwrap()
            })
            .collect();
        starts.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>()
    };
    let spaced = profile(|g| {
        g.jitter = Jitter {
            word_spacing: 0.4,
            ..still.global.jitter
        }
    });
    let even = gaps(&still, 3);
    assert!(even.windows(2).all(|w| (w[0] - w[1]).abs() < 1e-9));
    let uneven = gaps(&spaced, 3);
    assert!(uneven.windows(2).any(|w| (w[0] - w[1]).abs() > 1e-3));
}

#[test]
fn pauses_bends_and_pressure_follow_the_profile() {
    let hand = FrenchHand::Connected;
    let plain = draw("i i", 6, hand, &StyleProfile::NEUTRAL);
    let slow = draw("i i", 6, hand, &profile(|g| g.pause = 2.));
    let pause_total = |g: &Gesture| {
        g.points
            .windows(2)
            .filter(|w| w[1].pen_down == 0)
            .map(|w| w[1].time_ms - w[0].time_ms)
            .sum::<f64>()
    };
    assert!((pause_total(&slow) / pause_total(&plain) - 2.).abs() < 1e-6);

    let duration = |g: &Gesture| g.points.last().unwrap().time_ms;
    let curvy = draw("ooo", 6, hand, &StyleProfile::NEUTRAL);
    let smooth = draw("ooo", 6, hand, &profile(|g| g.bend_slowdown = 0.));
    assert!(duration(&smooth) < duration(&curvy));

    let rising = profile(|g| g.pressure_curve = vec![0.2, 1.8]);
    let stroke = draw("l", 6, hand, &rising).points;
    let half = stroke.len() / 2;
    let mean = |s: &[PenPoint]| s.iter().map(|p| p.pressure).sum::<f64>() / s.len() as f64;
    let base = draw("l", 6, hand, &StyleProfile::NEUTRAL).points;
    assert!(
        mean(&stroke[half..]) - mean(&stroke[..half]) > mean(&base[half..]) - mean(&base[..half])
    );
}

#[test]
fn out_of_range_profiles_are_refused() {
    let hand = FrenchHand::Connected;
    for bad in [
        profile(|g| g.size = 0.),
        profile(|g| g.ascender = f64::NAN),
        profile(|g| g.baseline_angle = 45.),
        profile(|g| g.jitter.width = -1.),
        profile(|g| g.pressure_curve = vec![1.]),
        profile(|g| g.pressure_curve = vec![0., 0.]),
    ] {
        assert_eq!(
            draw_with("le", 1, hand, &hand.pen(), &bad),
            Err(LayoutError::InvalidOptions)
        );
    }
}
