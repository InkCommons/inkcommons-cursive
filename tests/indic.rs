#![cfg(feature = "multiscript")]
use inkcommons_cursive::{layout_page, layout_text, Gesture, LayoutError, PageOptions};

fn render(text: &str) -> Gesture {
    let g = layout_page(text, 3, &PageOptions::default()).unwrap();
    assert_eq!(g.points[0].pen_down, 0);
    assert!(g.points.windows(2).all(|p| p[0].time_ms < p[1].time_ms));
    let n = text.chars().count() as u32;
    assert!(g
        .points
        .iter()
        .all(|p| p.x.is_finite() && p.y.is_finite() && p.letter < n));
    g
}

fn ink(g: &Gesture, letter: u32) -> Vec<usize> {
    let v: Vec<usize> = (0..g.points.len())
        .filter(|&i| g.points[i].letter == letter)
        .collect();
    assert!(!v.is_empty(), "no ink for scalar {letter}");
    v
}

fn mean(g: &Gesture, idx: &[usize], f: impl Fn(&inkcommons_cursive::PenPoint) -> f64) -> f64 {
    idx.iter().map(|&i| f(&g.points[i])).sum::<f64>() / idx.len() as f64
}

fn width(g: &Gesture) -> f64 {
    let (a, b) = g
        .points
        .iter()
        .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
    b - a
}

#[test]
fn every_scalar_of_common_words_has_ink() {
    for s in [
        "नमस्ते दुनिया",
        "हिन्दी भारत की राष्ट्रभाषा है।",
        "क्षत्रिय ज्ञान श्री प्रेम कर्म ड्रम",
        "संस्कृतम् सोऽहम् ॥ १२३",
        "मराठी ळ नेपाली",
        "আমার সোনার বাংলা",
        "বিদ্যা ক্ষমা কর্ম প্রেম",
        "வணக்கம் தமிழ் மொழி",
        "கொ கோ கௌ கை ஔ ஃ",
    ] {
        let g = render(s);
        for (i, c) in s.chars().enumerate() {
            // Signs that only modify a base, such as the virama of a half
            // form, the ra of a reph and the second half of a ligature,
            // may carry no ink.
            if c == ' ' || g.points.iter().any(|p| p.letter == i as u32) {
                continue;
            }
            assert!(
                matches!(c, '्' | '্' | 'र' | 'র' | 'য' | 'ष' | 'ञ' | 'ষ'),
                "{s}: {c:?} at {i} has no ink"
            );
        }
        assert_eq!(layout_text(s, 3).unwrap(), g.points);
    }
}

#[test]
fn headline_is_written_after_the_letters_of_a_word() {
    let g = render("नमस्ते");
    // The headline belongs to the first letter, after every body stroke
    // and before the signs above it.
    let top = g.points.iter().map(|p| p.y).fold(f64::MAX, f64::min);
    let starts: Vec<usize> = (0..g.points.len())
        .filter(|&i| g.points[i].pen_down == 0)
        .collect();
    let headline = starts
        .iter()
        .copied()
        .find(|&s| {
            let end = (s + 1..g.points.len())
                .find(|&i| g.points[i].pen_down == 0)
                .unwrap_or(g.points.len());
            let xs = g.points[s..end].iter().map(|p| p.x);
            let span = xs.clone().fold(f64::MIN, f64::max) - xs.fold(f64::MAX, f64::min);
            span > 0.8 * width(&g)
        })
        .expect("a single stroke spans the word");
    assert_eq!(g.points[headline].letter, 0);
    let e = ink(&g, 5);
    assert!(e[0] > headline, "the e sign comes after the headline");
    assert!(mean(&g, &e, |p| p.y) < g.points[headline].y);
    assert!(top < g.points[headline].y);
    // Tamil has no headline.
    let t = render("தமிழ்");
    assert!(t.points.iter().all(|p| p.letter <= 4));
}

#[test]
fn short_i_is_written_after_its_cluster_but_placed_before_it() {
    let g = render("कि");
    let k = ink(&g, 0);
    let i = ink(&g, 1);
    // Only the headline of the word, owned by the first letter, follows it.
    assert!(k
        .iter()
        .filter(|&&j| j > i[0])
        .all(|&j| g.points[j].y < -0.5));
    assert!(k.iter().filter(|&&j| j < i[0]).count() > 10);
    assert!(g.points[i[0]].x < mean(&g, &k, |p| p.x));
    // The curl reaches over the whole conjunct.
    let g = render("स्त्रि");
    let i = ink(&g, 5);
    let reach = i.iter().map(|&j| g.points[j].x).fold(f64::MIN, f64::max);
    assert!(reach > mean(&g, &ink(&g, 2), |p| p.x));
}

#[test]
fn reph_and_rakar_replace_the_ra() {
    let g = render("कर्म");
    let reph = ink(&g, 1);
    let m = ink(&g, 3);
    assert!(reph[0] > *m.last().unwrap(), "reph is written last");
    assert!(mean(&g, &reph, |p| p.y) < mean(&g, &m, |p| p.y));
    assert!(mean(&g, &reph, |p| p.x) > mean(&g, &m, |p| p.x) - 0.2);
    let pr = render("प्र");
    let rakar = ink(&pr, 2);
    assert!(rakar.len() < ink(&pr, 0).len());
    assert!(width(&pr) < width(&render("प")) + 0.05);
}

#[test]
fn half_forms_and_explicit_virama() {
    let joined = width(&render("स्त"));
    let explicit = width(&render("स्\u{200c}त"));
    assert!(joined + 0.1 < explicit);
    // A word-final virama is visible.
    let g = render("जगत्");
    assert!(!ink(&g, 3).is_empty());
    // Stemless consonants keep a visible virama inside a cluster.
    let g = render("ट्ट");
    assert!(!ink(&g, 1).is_empty());
}

#[test]
fn split_and_pre_base_vowels() {
    // Bengali o: e-kar before the base, aa-kar after it.
    let g = render("কো");
    let k = ink(&g, 0);
    let o = ink(&g, 1);
    let xs: Vec<f64> = o.iter().map(|&i| g.points[i].x).collect();
    let kx = mean(&g, &k, |p| p.x);
    assert!(xs.iter().any(|&x| x < kx) && xs.iter().any(|&x| x > kx));
    assert!(o[0] < k[0], "e-kar is written first");
    // Tamil ai precedes the consonant.
    let g = render("கை");
    assert!(mean(&g, &ink(&g, 1), |p| p.x) < mean(&g, &ink(&g, 0), |p| p.x));
    // Tamil pulli is a dot above.
    let g = render("க்");
    assert!(mean(&g, &ink(&g, 1), |p| p.y) < mean(&g, &ink(&g, 0), |p| p.y));
}

#[test]
fn nukta_forms_and_errors() {
    let a = layout_text("\u{958}ि", 1).unwrap();
    assert!(a.iter().all(|p| p.letter < 2));
    assert_eq!(
        a.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>(),
        layout_text("क\u{93c}ि", 1)
            .unwrap()
            .iter()
            .map(|p| (p.x, p.y))
            .collect::<Vec<_>>()
    );
    assert_eq!(layout_text("ড়", 1), layout_text("ড\u{9bc}", 1));
    for s in ["्क", "ि", "ਪੰਜਾਬੀ", "�മലയാളം", "\u{93c}"] {
        assert!(
            matches!(layout_text(s, 1), Err(LayoutError::UnsupportedCharacter(_))),
            "{s}"
        );
    }
    // Mixed runs keep their own shapers.
    render("Hindi हिन्दी 2026");
    render("नमस्ते مرحبا");
    // In columns, Brahmic words turn sideways below upright cells.
    let g = layout_page(
        "日本नमस्ते",
        3,
        &PageOptions {
            flow: inkcommons_cursive::Flow::VerticalRl,
            ..Default::default()
        },
    )
    .unwrap();
    let y = |i| mean(&g, &ink(&g, i), |p| p.y);
    assert!(y(1) < y(2) && y(2) < y(3) && y(3) < y(6));
}

#[test]
fn tamil_vowel_forms_keep_the_signs_ink() {
    for base in "கஙசஞடணதநபமயரலவழளறனஜஷஸஹ".chars() {
        for vowel in ['ி', 'ீ', 'ு', 'ூ'] {
            let g = render(&format!("{base}{vowel}"));
            assert!(ink(&g, 0).last().unwrap() < &ink(&g, 1)[0]);
        }
    }

    // Short u wraps around ka but simply lengthens the upright on pa.
    let ku = render("கு");
    let pu = render("பு");
    let span = |g: &Gesture, letter| {
        let xs = g.points.iter().filter(|p| p.letter == letter).map(|p| p.x);
        xs.clone().fold(f64::MIN, f64::max) - xs.fold(f64::MAX, f64::min)
    };
    assert!(span(&ku, 1) > span(&ku, 0));
    assert!(span(&pu, 1) < span(&pu, 0) / 3.);
    assert!(width(&render("கூ")) > width(&ku));
    // Grantha letters use the generic post-base hook.
    let ju = render("ஜு");
    assert!(mean(&ju, &ink(&ju, 1), |p| p.x) > mean(&ju, &ink(&ju, 0), |p| p.x));

    // The vowel belongs to the second ka. The first retains its pulli.
    let kku = render("க்கு");
    assert!(mean(&kku, &ink(&kku, 1), |p| p.y) < mean(&kku, &ink(&kku, 0), |p| p.y));
    for (index, single, letter) in [(0, &render("க"), 0), (2, &ku, 0), (3, &ku, 1)] {
        assert!((span(&kku, index) - span(single, letter)).abs() < 0.04);
    }
}

#[test]
fn devanagari_central_stems_and_side_vowels() {
    // Count body strokes before the second letter, excluding the delayed headline.
    let strokes = |text| {
        render(text)
            .points
            .iter()
            .take_while(|p| p.letter == 0)
            .filter(|p| p.pen_down == 0)
            .count()
    };
    for (full, half) in [("कय", "क्य"), ("फल", "फ्ल")] {
        assert_eq!(strokes(full), strokes(half));
        let difference = width(&render(full)) - width(&render(half));
        assert!(difference > 0.1 && difference < 0.25);
    }
    assert_eq!(strokes("सत"), strokes("स्त") + 1);
    for text in ["रु", "रू"] {
        let g = render(text);
        assert!(mean(&g, &ink(&g, 1), |p| p.y) < 0.);
        assert!(width(&g) > width(&render("र")));
    }
}
