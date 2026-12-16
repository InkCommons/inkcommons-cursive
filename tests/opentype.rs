#![cfg(feature = "opentype")]

use inkcommons_cursive::{
    opentype::{Error, GestureFont, LetterForms, Run, Settings},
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
    for s in ["li☃", "e\u{303}", "lit\n", "aΩ"] {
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
        (data + 1, 3, Error::UnsupportedVersion),
        (data + 2, 255, Error::InvalidGestures),
        (data + 6, 255, Error::InvalidGestures),
        (data + 4, 255, Error::InvalidGestures),
        (data + 17, 1, Error::InvalidGestures), // A space cannot have extra strokes.
        (data + 30, 127, Error::InvalidGestures),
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

#[test]
fn capital_context_follows_the_french_engine() {
    use inkcommons_cursive::OrnateCapitals::*;
    let font = GestureFont::new(FONT).unwrap();
    let ids = |ornate_capitals| {
        font.layout(
            "A AA. A",
            Settings {
                ornate_capitals,
                ..Settings::default()
            },
        )
        .unwrap()
        .glyphs
        .iter()
        .map(|g| g.glyph)
        .collect::<Vec<_>>()
    };
    let (a, b) = (ids(Always)[0], ids(Never)[0]);
    assert_ne!(a, b);
    assert_eq!(
        ids(Sentence),
        [a, 1, b, b, plan(".", true, true).glyphs[0].glyph, 1, a]
    );
    assert_eq!(ids(Word)[2..4], [a, b]);
    let chat = plan("ChatGPT répond.", true, true);
    let plain = font
        .layout(
            "ChatGPT répond.",
            Settings {
                ornate_capitals: Never,
                ..Settings::default()
            },
        )
        .unwrap();
    assert!(chat.glyphs[3].advance > plan("t", true, true).glyphs[0].advance);
    assert_ne!(chat.glyphs[0], plain.glyphs[0]);
    assert_eq!(&chat.glyphs[4..7], &plain.glyphs[4..7]);
    let end = chat
        .points
        .iter()
        .filter(|p| p.letter < 7)
        .map(|p| p.x)
        .fold(0., f64::max);
    let start = chat
        .points
        .iter()
        .filter(|p| p.letter >= 8)
        .map(|p| p.x)
        .fold(f64::INFINITY, f64::min);
    assert!(start - end > 0.4);
}

#[test]
fn joins_preserve_height_and_continuity() {
    assert_eq!(strokes(&plan("InkCommons", true, true)), [0, 3]);
    let font = GestureFont::new(FONT).unwrap();
    let alphabet = "abcdefghijklmnopqrstuvwxyzàâäçéèêëîïôöùûüÿæœ";
    for letter_forms in [
        LetterForms::Regular,
        LetterForms::Compact,
        LetterForms::Open,
        LetterForms::Mixed { seed: 1 },
    ] {
        for a in alphabet.chars() {
            for b in alphabet.chars() {
                let text = format!("{a}{b}");
                let run = font
                    .layout(
                        &text,
                        Settings {
                            letter_forms,
                            ..Settings::default()
                        },
                    )
                    .unwrap();
                let at = run.points.iter().position(|p| p.letter == 1).unwrap();
                assert_eq!(
                    run.points[at].pen_down,
                    u8::from(a != 'q'),
                    "{text} {letter_forms:?}"
                );
                if a != 'q' {
                    let height = if "obvwôö".contains(a) { 0.84 } else { 0.09 };
                    assert!(
                        (run.points[at - 1].y + 0.42 * height).abs() < 0.001,
                        "{text} {letter_forms:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn marks_follow_their_letter_and_precede_punctuation() {
    let a = plan("été!", true, true);
    let b = plan("e\u{301}te\u{301}!", true, true);
    assert_eq!(
        b.glyphs.iter().map(|g| g.cluster).collect::<Vec<_>>(),
        [0, 2, 3, 5]
    );
    assert_eq!(a.points.len(), b.points.len());
    for (p, q) in a.points.iter().zip(&b.points) {
        assert_eq!((p.x, p.y, p.time_ms), (q.x, q.y, q.time_ms));
    }
    assert_eq!(strokes(&b), [0, 0, 2, 3, 5, 5]);
    for text in [
        "ç",
        "â",
        "ï",
        "Ç",
        "É",
        "x",
        "œ",
        "Æ",
        "€",
        "…",
        "2 500 €",
        "À Noël, Léa écrit.",
    ] {
        let run = plan(text, true, true);
        for (i, c) in text.chars().enumerate().filter(|(_, c)| !c.is_whitespace()) {
            assert!(
                run.points
                    .iter()
                    .any(|p| p.letter == i as u32 && p.pen_down != 0),
                "{c}"
            );
        }
    }
    assert_eq!(strokes(&plan("x€", true, true)), [0, 0, 1, 1, 1]);
    for ch in ["ç", "â"] {
        let run = plan(ch, true, true);
        let last = run.points.iter().rposition(|p| p.pen_down == 0).unwrap();
        let mark = &run.points[last..];
        let (a, b) = (mark.first().unwrap(), mark.last().unwrap());
        assert!(mark
            .iter()
            .any(|p| ((b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)).abs() > 0.002));
    }
}

#[test]
fn mixed_forms_vary_doubles_without_rewriting_the_prefix() {
    let font = GestureFont::new(FONT).unwrap();
    let mixed = |text, seed| {
        font.layout(
            text,
            Settings {
                letter_forms: LetterForms::Mixed { seed },
                ..Settings::default()
            },
        )
        .unwrap()
    };
    let same_path = |a: &Run, b: &Run| {
        assert!(a
            .points
            .iter()
            .map(|p| (p.x, p.y, p.pressure, p.time_ms))
            .eq(b.points.iter().map(|p| (p.x, p.y, p.pressure, p.time_ms))));
    };
    let a = mixed("InkCommons", 1);
    assert_eq!(strokes(&a), [0, 3]);
    same_path(&a, &mixed("InkCommons", 1));
    assert_ne!(a.glyphs, mixed("InkCommons", 2).glyphs);
    same_path(
        &mixed("été mille", 17),
        &mixed("e\u{301}te\u{301} mille", 17),
    );
    for text in ["m", "Un", "À l"] {
        for seed in 0..6 {
            assert_ne!(mixed(text, seed).glyphs, mixed(text, seed + 1).glyphs);
        }
    }
    for seed in [0, 1, 2, 17, 9999, u32::MAX] {
        let run = mixed("mmmm", seed);
        assert!(run.glyphs.windows(2).all(|p| p[0].glyph != p[1].glyph));
        let short = mixed("InkComm", seed);
        let full = mixed("InkCommons", seed);
        assert!(full.glyphs.starts_with(&short.glyphs));
        // Pressure can evolve as the pen continues, but the written path stays put.
        assert!(short.points.iter().map(|p| (p.x, p.y)).eq(full
            .points
            .iter()
            .take_while(|p| p.letter < 7)
            .map(|p| (p.x, p.y))));
    }
}

#[test]
fn stylistic_sets_keep_ligatures_marks_and_ascenders() {
    let font = GestureFont::new(FONT).unwrap();
    let mut advances = Vec::new();
    for letter_forms in [
        LetterForms::Regular,
        LetterForms::Compact,
        LetterForms::Open,
        LetterForms::Mixed { seed: 1 },
    ] {
        let make = |text: &str| {
            font.layout(
                text,
                Settings {
                    letter_forms,
                    ..Settings::default()
                },
            )
            .unwrap()
        };
        advances.push(make("m").glyphs[0].advance);
        for prefix in ["l", "ol"] {
            let first = make(prefix);
            let word = make(&format!("{prefix}it"));
            let count = prefix.len() as u32;
            assert_eq!(word.glyphs.len(), prefix.len() + 1);
            assert_eq!(strokes(&word), [0, count, count + 1]);
            assert!(first.points.iter().map(|p| (p.x, p.y)).eq(word
                .points
                .iter()
                .take_while(|p| p.letter < count)
                .map(|p| (p.x, p.y))));
        }
        let bare = make("l");
        let mut upper = bare.points.iter().filter(|p| p.y < -0.85).map(|p| p.x);
        let first = upper.next().unwrap();
        let (left, right) = upper.fold((first, first), |(lo, hi), x| (lo.min(x), hi.max(x)));
        assert!(right - left > 0.13, "Missing l loop in {letter_forms:?}");
        assert_eq!(
            strokes(&make("À Noël, Léa écrit.")),
            strokes(&plan("À Noël, Léa écrit.", true, true))
        );
        assert!(make(&"m".repeat(128))
            .points
            .iter()
            .all(|p| p.pressure.is_finite() && p.time_ms.is_finite()));
    }
    assert!(advances[1] < advances[0] && advances[0] < advances[2]);
}
