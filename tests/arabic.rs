#![cfg(feature = "multiscript")]

use inkcommons_cursive::{layout_page, Flow, LayoutError, PageOptions, PenPoint};

fn render(text: &str) -> Vec<PenPoint> {
    let mut options = PageOptions::default();
    options.pen.variation = 0.;
    options.pen.slant = 0.;
    let points = layout_page(text, 7, &options).unwrap().points;
    assert_eq!(points[0].pen_down, 0);
    assert!(points.windows(2).all(|p| p[0].time_ms < p[1].time_ms));
    points
}

fn start(points: &[PenPoint], letter: u32) -> PenPoint {
    *points.iter().find(|p| p.letter == letter).unwrap()
}

fn strokes(points: &[PenPoint]) -> Vec<&[PenPoint]> {
    points.chunk_by(|_, b| b.pen_down != 0).collect()
}

#[test]
fn joining_types_in_all_contexts() {
    for c in ('\u{621}'..='\u{64a}').chain("پچژگکیٹڈڑںےھہ".chars()) {
        let accepts = c != 'ء';
        let continues = accepts && !"آأؤإاةدذرزوڈڑژے".contains(c);
        if continues && c != 'ـ' {
            // Ask for each form without neighbouring ink. Compare the body
            // alone so a source index change cannot masquerade as a new form.
            let mut forms = Vec::new();
            for (right, left) in [
                ("", ""),
                ("\u{200d}", ""),
                ("", "\u{200d}"),
                ("\u{200d}", "\u{200d}"),
            ] {
                let points = render(&format!("{right}{c}{left}"));
                let body: Vec<_> = strokes(&points)[0].iter().map(|p| (p.x, p.y)).collect();
                assert!(!forms.contains(&body), "duplicate form for {c}");
                forms.push(body);
            }
        }
        for (prefix, suffix) in [("", ""), ("ب", ""), ("", "ب"), ("ب", "ب")] {
            let text = format!("{prefix}{c}{suffix}");
            let points = render(&text);
            let index = u32::from(!prefix.is_empty());
            assert_eq!(
                start(&points, index).pen_down != 0,
                index == 1 && accepts,
                "{text}"
            );
            if !suffix.is_empty() {
                let first = start(&points, index + 1);
                assert_eq!(first.pen_down != 0, continues, "{text}");
                if continues {
                    assert!(first.y.abs() < 0.01, "{text}");
                }
            }
        }
    }
}

#[test]
fn controls_request_forms_without_ink_or_extra_advance() {
    let plain = render("بب");
    let with_joiner = render("ب\u{200d}ب");
    let xy = |p: &[PenPoint]| p.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>();
    assert_eq!(xy(&plain), xy(&with_joiner));
    assert_eq!(start(&with_joiner, 2).pen_down, 1);
    assert_eq!(render("بَ\u{200d}ت"), render("ب\u{200d}َت"));
    assert_eq!(render("بَ\u{200c}ت"), render("ب\u{200c}َت"));
    let broken = render("ب\u{200c}ب");
    assert_eq!(start(&broken, 2).pen_down, 0);
    assert!(broken.iter().all(|p| p.letter != 1));
    assert_eq!(start(&render("د\u{200d}ب"), 2).pen_down, 0);
    // Initial and medial beh end on the baseline. Only the medial
    // and final forms have a right entry, even without a real neighbour.
    for (text, entry, exit) in [
        ("ب", false, false),
        ("ب\u{200d}", false, true),
        ("\u{200d}ب\u{200d}", true, true),
        ("\u{200d}ب", true, false),
    ] {
        let points = render(text);
        let body = strokes(&points)[0];
        assert_eq!(body[0].y == 0., entry);
        assert_eq!(body.last().unwrap().y == 0., exit);
    }
    assert_eq!(start(&render("x \u{200d}ب"), 3).y, 0.);
}

#[test]
fn tatweel_extends_a_continuous_baseline() {
    let plain = render("بب");
    let extended = render("بــب");
    assert_eq!(strokes(&extended).len(), 3);
    for id in [1, 2] {
        let extension = extended
            .iter()
            .filter(|p| p.letter == id)
            .collect::<Vec<_>>();
        assert!(extension.iter().all(|p| p.y == 0. && p.pen_down == 1));
        assert!(extension.first().unwrap().x > extension.last().unwrap().x + 0.5);
    }
    assert!(start(&extended, 3).x < start(&plain, 1).x - 1.);
}

#[test]
fn arabic_and_persian_numbers_stay_ltr_and_punctuation_keeps_its_orientation() {
    for digits in ["٠١٢٣٤٥٦٧٨٩", "۰۱۲۳۴۵۶۷۸۹"] {
        let text = format!("ب، {digits}؛ ب؟");
        let points = render(&text);
        let x = |id| start(&points, id).x;
        assert!(x(0) > x(1) && x(1) > x(12));
        assert!((3..12).all(|i| x(i) < x(i + 1)));
        assert!(x(3) > x(13) && x(13) > x(15) && x(15) > x(16));
    }
    for c in ["،", "؛", "؟"] {
        let shape = |flow| {
            let opts = PageOptions {
                flow,
                ..Default::default()
            };
            let ink = layout_page(c, 0, &opts).unwrap().points;
            ink.iter()
                .map(|p| (p.x - ink[0].x, p.y))
                .collect::<Vec<_>>()
        };
        let rtl = shape(Flow::RightToLeft);
        let ltr = shape(Flow::LeftToRight);
        assert_eq!(rtl.len(), ltr.len());
        assert!(rtl
            .iter()
            .zip(ltr)
            .all(|(a, b)| (a.0 - b.0).abs() < 1e-10 && a.1 == b.1));
    }
}

#[test]
fn persian_and_urdu_distinctions() {
    for (a, b) in [
        ("گ", "ک"),
        ("ٹ", "ت"),
        ("ڈ", "د"),
        ("ڑ", "ر"),
        ("ھ", "ہ"),
        ("چ", "ج"),
        ("ژ", "ز"),
    ] {
        assert_ne!(render(a), render(b));
    }
    assert_eq!(strokes(&render("ں")).len(), 1);
    assert_eq!(strokes(&render("ن")).len(), 2);
    assert_eq!(strokes(&render("ی")).len(), 1);
    assert_eq!(strokes(&render("یـ")).len(), 3);
    assert_eq!(strokes(&render("پ")).len(), 4);
    assert_eq!(
        layout_page("ܫ", 0, &PageOptions::default()),
        Err(LayoutError::UnsupportedCharacter('ܫ'))
    );
}

fn above(upper: &[PenPoint], lower: &[PenPoint]) -> bool {
    upper.iter().map(|p| p.y).fold(f64::NEG_INFINITY, f64::max)
        < lower.iter().map(|p| p.y).fold(f64::INFINITY, f64::min)
}

#[test]
fn vowels_clear_the_body_and_its_dots() {
    for mark in ('\u{64b}'..='\u{652}').chain(['\u{670}']) {
        let below = matches!(mark, '\u{64d}' | '\u{650}');
        // Check the dot on the same side as the vowel, a tall stem and a tail.
        for base in [if below { 'ب' } else { 'ن' }, 'أ', 'ي'] {
            let plain = render(&base.to_string());
            let vocalized = render(&format!("{base}{mark}"));
            assert_eq!(plain, vocalized[..plain.len()]);
            let vowel = &vocalized[plain.len()..];
            assert_eq!(vowel[0].pen_down, 0);
            assert!(vowel.iter().all(|p| p.letter == 0));
            assert!(if below {
                above(&plain, vowel)
            } else {
                above(vowel, &plain)
            });
        }
    }
}

#[test]
fn connected_groups_finish_their_dots_then_vowels_before_the_next_body() {
    let points = render("بَتِ\u{200c}نُ");
    let ink = strokes(&points);
    let ids: Vec<_> = ink.iter().map(|s| s[0].letter).collect();
    // Joined body, beh dot, two teh dots, fatha, kasra, then noon.
    assert_eq!(ids, [0, 0, 2, 2, 0, 2, 5, 5, 5]);
    assert_eq!(start(ink[0], 2).pen_down, 1);
    assert!(above(ink[4], ink[0]) && above(ink[0], ink[5]));
    assert!(ink[4][0].x > ink[5][0].x);
    assert!(points.iter().all(|p| matches!(p.letter, 0 | 2 | 5)));

    let points = render("بِذَبُ");
    let ink = strokes(&points);
    assert_eq!(
        ink.iter().map(|s| s[0].letter).collect::<Vec<_>>(),
        [0, 0, 2, 0, 2, 4, 4, 4]
    );
    assert_eq!(start(ink[0], 2).pen_down, 1);
}

#[test]
fn shadda_is_nearest_the_letter_in_either_canonical_order() {
    let points = render("ت\u{651}\u{64e}");
    assert_eq!(points, render("ت\u{64e}\u{651}"));
    let ink = strokes(&points);
    assert_eq!(ink.len(), 5);
    assert!(above(ink[3], ink[2]) && above(ink[4], ink[3]));
    let points = render("بِّ");
    let ink = strokes(&points);
    assert!(above(ink[2], ink[0]) && above(ink[1], ink[3]));
    let points = render("لّٰ");
    let ink = strokes(&points);
    assert!(above(ink[2], ink[1]) && above(ink[1], ink[0]));
}

#[test]
fn vocalized_lam_alef_preserves_both_anchors_and_original_indices() {
    for alef in ['ا', 'أ', 'إ', 'آ'] {
        let plain = render(&format!("بل{alef}"));
        let points = render(&format!("بلَ{alef}ِ"));
        let ink = strokes(&points);
        assert_eq!(ink[0], strokes(&plain)[0]);
        assert_eq!(start(ink[0], 1).pen_down, 1);
        assert_eq!(ink[1][0].letter, 3);
        let vowels = &ink[ink.len() - 2..];
        assert_eq!(vowels[0][0].letter, 1);
        assert_eq!(vowels[1][0].letter, 3);
        assert!(vowels[0][0].x > vowels[1][0].x);
        assert!(above(vowels[0], ink[0]) && above(ink[1], vowels[1]));
        if alef != 'ا' {
            assert_eq!(ink[3][0].letter, 3);
        }
    }
    assert_eq!(render("لأَ"), render("لا\u{654}َ"));
    let split = render("ل\u{200c}ا");
    assert_ne!(start(&split, 2).y, start(&render("لا"), 1).y);
    assert_eq!(start(&render("ل\u{200d}ا"), 2).pen_down, 1);
}

#[test]
fn only_supported_arabic_clusters_are_accepted() {
    for (s, bad) in [
        ("\u{64e}ب", '\u{64e}'),
        ("ب\u{656}", '\u{656}'),
        ("A\u{64e}", '\u{64e}'),
        ("ب\u{301}", '\u{301}'),
        ("A\u{200d}B", '\u{200d}'),
    ] {
        assert_eq!(
            layout_page(s, 1, &PageOptions::default()),
            Err(LayoutError::UnsupportedCharacter(bad))
        );
    }
    assert_eq!(
        layout_page(&"بِ".repeat(65), 1, &PageOptions::default()),
        Err(LayoutError::TooLong)
    );
    let points = render("أَ\r\nا\u{654}َب");
    assert!(points.iter().all(|p| matches!(p.letter, 0 | 4 | 7)));
    assert_eq!(start(&points, 7).pen_down, 0);
}
