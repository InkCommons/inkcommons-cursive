use inkcommons_cursive::{
    layout_french_with_marks, layout_french_writer, FrenchHand, FrenchStyle, MarkSchedule,
    MarkTiming::{self, *},
    Writer,
};

fn order(text: &str, schedule: MarkSchedule) -> Vec<(u32, MarkTiming)> {
    let path = layout_french_with_marks(
        text,
        7,
        &Default::default(),
        &Default::default(),
        FrenchHand::Connected,
        &Writer::default(),
        schedule,
    )
    .unwrap();
    path.marks
        .iter()
        .map(|mark| {
            let start = path.points[mark.range.start];
            assert_eq!(start.pen_down, 0);
            assert!(path.points[mark.range.clone()]
                .iter()
                .all(|p| p.letter == start.letter));
            (start.letter, mark.timing)
        })
        .collect()
}

#[test]
fn independent_mark_order_and_word_boundaries() {
    let schedule = MarkSchedule {
        accents: Some(Word),
        dots: Some(Lift),
        t_bars: Some(Letter),
    };
    assert_eq!(
        order("Àit", schedule),
        [(2, Letter), (0, Lift), (1, Lift), (0, Word)]
    );
    assert_eq!(order("éit", schedule), [(2, Letter), (1, Lift), (0, Word)]);
    assert_eq!(
        order("éit, îj", schedule),
        [(2, Letter), (1, Lift), (0, Word), (6, Lift), (5, Word)]
    );
    assert_eq!(
        order("ïjt", schedule),
        [(2, Letter), (1, Lift), (0, Word), (0, Word)]
    );
    assert_eq!(
        order("e\u{301}it", schedule),
        [(3, Letter), (2, Lift), (0, Word)]
    );
    assert_eq!(order("çit", schedule), [(2, Letter), (1, Lift), (0, Word)]);
}

#[test]
fn every_schedule_preserves_complete_marks_and_time_order() {
    for hand in [
        FrenchHand::Connected,
        FrenchHand::Ronde,
        FrenchHand::Anglaise,
        FrenchHand::Everyday,
        FrenchHand::Manuscript,
        FrenchHand::Ecole,
    ] {
        let pen = hand.pen();
        let style = FrenchStyle {
            lift_before_rounds: true,
            ..Default::default()
        };
        let writer = Writer::default();
        for bits in 0..64 {
            let path = layout_french_with_marks(
                "Équité, île et joli",
                9,
                &pen,
                &style,
                hand,
                &writer,
                MarkSchedule::from_bits(bits).unwrap(),
            )
            .unwrap();
            assert!(path.points.windows(2).all(|p| p[0].time_ms < p[1].time_ms));
            assert_eq!(path.marks.len(), 8);
            if bits == 0 {
                assert_eq!(
                    path.points,
                    layout_french_writer("Équité, île et joli", 9, &pen, &style, hand, &writer)
                        .unwrap()
                );
            }
        }
    }
    assert!(MarkSchedule::from_bits(64).is_none());
}

#[cfg(feature = "multiscript")]
#[test]
fn page_marks_follow_latin_runs_and_original_scalar_indices() {
    use inkcommons_cursive::{layout_page, PageOptions};
    let settings = PageOptions {
        marks: MarkSchedule {
            accents: Some(Word),
            dots: Some(Lift),
            t_bars: Some(Letter),
        },
        ..Default::default()
    };
    let page = layout_page("שלום e\u{301}it\néit", 7, &settings).unwrap();
    let marks = page
        .marks
        .iter()
        .map(|span| {
            let stroke = &page.points[span.range.clone()];
            assert_eq!(stroke[0].pen_down, 0);
            assert!(stroke.iter().all(|p| p.letter == stroke[0].letter));
            (stroke[0].letter, span.timing)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        marks,
        [
            (8, Letter),
            (7, Lift),
            (5, Word),
            (12, Letter),
            (11, Lift),
            (10, Word)
        ]
    );
    let hebrew = |settings| layout_page("שלום", 7, settings).unwrap();
    assert_eq!(hebrew(&settings), hebrew(&PageOptions::default()));
}
