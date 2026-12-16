use inkcommons_cursive::{
    layout_french_hand, layout_french_writer, Crossbar, FrenchHand, FrenchStyle, HandPosition,
    Handedness, LayoutError, Writer,
};

const LEFT: Writer = Writer {
    handedness: Handedness::Left,
    position: HandPosition::Below,
    crossbar: Crossbar::Auto,
    paper_rotation: 0.,
    pen_angle: 0.,
};

#[test]
fn t_stem_unchanged_and_bar_reversed_for_all_styles() {
    for hand in [
        FrenchHand::Connected,
        FrenchHand::Everyday,
        FrenchHand::Anglaise,
        FrenchHand::Ronde,
        FrenchHand::Manuscript,
        FrenchHand::Ecole,
    ] {
        let run = |writer| {
            layout_french_writer("t", 7, &hand.pen(), &FrenchStyle::default(), hand, &writer)
                .unwrap()
        };
        let right = run(Writer::default());
        let left = run(LEFT);
        assert_eq!(
            right,
            layout_french_hand("t", 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap()
        );
        assert_eq!(
            right,
            run(Writer {
                crossbar: Crossbar::LeftToRight,
                ..LEFT
            })
        );
        assert_eq!(
            left,
            run(Writer {
                crossbar: Crossbar::RightToLeft,
                ..Writer::default()
            })
        );
        let bar = right.iter().rposition(|p| p.pen_down == 0).unwrap();
        assert_eq!(right[..bar], left[..bar]);
        assert_eq!(left.len(), right.len());
        assert!(right[bar].x < right.last().unwrap().x);
        for (a, b) in right[bar..].iter().zip(left[bar..].iter().rev()) {
            assert!((a.x - b.x).abs() < 1e-10 && (a.y - b.y).abs() < 1e-10);
        }
    }
}

#[test]
fn timings_follow_lifts_and_posture_only_changes_ink() {
    for defer_marks in [true, false] {
        let style = FrenchStyle {
            defer_marks,
            ..FrenchStyle::default()
        };
        let hand = FrenchHand::Anglaise;
        let pen = hand.pen();
        let run = |writer| {
            layout_french_writer("Été, petite île !", 9, &pen, &style, hand, &writer).unwrap()
        };
        let below = run(LEFT);
        let above = run(Writer {
            position: HandPosition::Above,
            ..LEFT
        });
        assert_ne!(below, above);
        assert_eq!(
            below,
            run(Writer {
                paper_rotation: 30.,
                pen_angle: 30.,
                ..LEFT
            })
        );
        assert!(above.windows(2).all(|p| p[1].time_ms > p[0].time_ms));
        assert_eq!(below.len(), above.len());
        for (p, q) in below.into_iter().zip(above) {
            assert_eq!(
                (p.x, p.y, p.time_ms, p.pen_down, p.letter),
                (q.x, q.y, q.time_ms, q.pen_down, q.letter)
            );
            assert!((pen.pressure_min..=pen.pressure_max).contains(&q.pressure));
        }
    }
}

#[test]
fn invalid_options_rejected() {
    for w in [
        Writer {
            paper_rotation: 91.,
            ..LEFT
        },
        Writer {
            pen_angle: f64::NAN,
            ..LEFT
        },
    ] {
        assert_eq!(
            layout_french_writer(
                "test",
                7,
                &Default::default(),
                &Default::default(),
                FrenchHand::Connected,
                &w
            ),
            Err(LayoutError::InvalidOptions)
        );
    }
    assert!(Writer::from_ids(0, 0, 3, 0., 0.).is_none());
    assert!(Writer::from_ids(2, 0, 0, 0., 0.).is_none());
    assert!(Writer::from_ids(1, 3, 0, 0., 0.).is_none());
}
