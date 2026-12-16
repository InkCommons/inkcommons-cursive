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
