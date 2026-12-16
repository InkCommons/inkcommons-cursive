#![cfg(feature = "opentype")]

use inkcommons_cursive::{
    opentype::{Error, GestureFont, Run, Settings},
    Crossbar, Writer,
};

const FONT: &[u8] = include_bytes!("fixtures/ink-study.ttf");

fn plan(s: &str, ligatures: bool, defer_marks: bool) -> Run {
    GestureFont::new(FONT)
        .unwrap()
        .layout(
            s,
            Settings {
                ligatures,
                defer_marks,
                ..Default::default()
            },
        )
        .unwrap()
}

fn strokes(run: &Run) -> Vec<u32> {
    run.points
        .iter()
        .filter(|p| p.pen_down == 0)
        .map(|p| p.letter)
        .collect()
}

fn positions(run: &Run) -> Vec<(u32, u32, i32)> {
    run.glyphs
        .iter()
        .map(|g| (g.glyph, g.cluster, g.advance))
        .collect()
}

#[test]
fn matches_harfbuzz_on_ligatures_kerning_and_scalar_indices() {
    // Measured independently with HarfBuzz via examples/opentype/compare.py.
    let joined = plan("lit", true, true);
    let separate = plan("lit", false, true);
    assert_eq!(positions(&joined), [(10, 0, 1514), (6, 2, 705)]);
    assert_eq!(
        positions(&separate),
        [(4, 0, 809), (3, 1, 705), (6, 2, 705)]
    );
    assert_eq!(
        positions(&plan("été lit", true, true)),
        [
            (9, 0, 783),
            (6, 1, 705),
            (9, 2, 783),
            (1, 3, 983),
            (10, 4, 1514),
            (6, 6, 705)
        ]
    );
    assert_eq!(
        positions(&plan("lit elle", true, true)),
        [
            (10, 0, 1514),
            (6, 2, 769),
            (1, 3, 983),
            (2, 4, 783),
            (4, 5, 809),
            (4, 6, 809),
            (2, 7, 783)
        ]
    );
    assert_eq!(strokes(&joined), [0, 1, 2]);
    assert_eq!(strokes(&separate), [0, 1, 2]);
    assert!(joined
        .points
        .iter()
        .any(|p| p.letter == 1 && p.pen_down != 0));
    assert_eq!(strokes(&plan("elle lit", true, true)), [0, 5, 6, 7]);
}

#[test]
fn movement_is_independent_of_substitution() {
    for liga in [false, true] {
        let late = plan("lit", liga, true);
        let early = plan("lit", liga, false);
        assert_eq!(early.glyphs, late.glyphs);
        assert_eq!(strokes(&early), [0, 1, 2, 2]);
        assert!(early.points.windows(2).all(|p| p[1].time_ms > p[0].time_ms));
        assert!(late.points.iter().any(|p| p.pressure > 0.6));
        let reversed = GestureFont::new(FONT)
            .unwrap()
            .layout(
                "lit",
                Settings {
                    ligatures: liga,
                    speed: 2.,
                    writer: Writer {
                        crossbar: Crossbar::RightToLeft,
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(reversed.glyphs, late.glyphs);
        assert_eq!(reversed.points[50].time_ms * 2., late.points[50].time_ms);
        let last = late.points.iter().rfind(|p| p.pen_down == 0).unwrap();
        assert!(last.x < late.points.last().unwrap().x);
        assert_eq!(last.x, reversed.points.last().unwrap().x);
    }
}

#[test]
fn missing_or_incompatible_gestures_never_drop_text() {
    let font = GestureFont::new(FONT).unwrap();
    for s in ["li☃", "e\u{301}", "lit\n", "Hello"] {
        assert!(
            matches!(
                font.layout(s, Settings::default()),
                Err(Error::UnsupportedCluster(_))
            ),
            "{s}"
        );
    }
    assert!(matches!(
        font.layout(&"l".repeat(129), Settings::default()),
        Err(Error::InvalidInput)
    ));
    let tag = FONT.windows(4).position(|w| w == b"ICgs").unwrap();
    let data = u32::from_be_bytes(FONT[tag + 8..tag + 12].try_into().unwrap()) as usize;
    let mut broken = FONT.to_vec();
    broken[tag] = b'H';
    assert!(matches!(
        GestureFont::new(&broken),
        Err(Error::MissingGestures)
    ));
    for (offset, value, expected) in [
        (data + 1, 2, Error::UnsupportedVersion),
        (data + 2, 255, Error::InvalidGestures),
        (data + 6, 255, Error::InvalidGestures),
        (data + 4, 255, Error::InvalidGestures),
        (data + 28, 127, Error::InvalidGestures),
    ] {
        broken.copy_from_slice(FONT);
        broken[offset] = value;
        assert!(
            matches!(GestureFont::new(&broken),Err(e) if e==expected),
            "{offset}"
        );
    }
    broken.copy_from_slice(FONT);
    broken[tag + 12..tag + 16].copy_from_slice(&5_u32.to_be_bytes());
    assert!(matches!(
        GestureFont::new(&broken),
        Err(Error::InvalidGestures)
    ));
}
