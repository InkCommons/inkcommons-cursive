#![cfg(feature = "multiscript")]
use inkcommons_cursive::{layout_page, layout_text, Flow, Gesture, LayoutError, PageOptions};

fn render(text: &str, flow: Flow) -> Gesture {
    let g = layout_page(
        text,
        7,
        &PageOptions {
            flow,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(g.points.len() > 1);
    assert_eq!(g.points[0].pen_down, 0);
    assert!(g.points.windows(2).all(|p| p[0].time_ms < p[1].time_ms));
    assert!(g.points.iter().all(|p| p.x.is_finite()
        && p.y.is_finite()
        && (0.0..=1.0).contains(&p.pressure)
        && (p.letter as usize) < text.chars().count()));

    g
}

fn center(g: &Gesture, idx: u32) -> (f64, f64) {
    let (mut x, mut y, mut n) = (0., 0., 0.);
    for p in &g.points {
        if p.letter == idx {
            x += p.x;
            y += p.y;
            n += 1.;
        }
    }
    assert!(n > 0.);
    (x / n, y / n)
}

#[test]
fn study_samples() {
    for s in [
        "Écrire",
        "Hello",
        "Tiếng Việt",
        "Привет",
        "Καλημέρα",
        "مرحبا",
        "سلام",
        "اردو",
        "שלום",
        "你好",
        "こんにちは",
        "안녕하세요",
        "¡España! ¿Hola?",
        "Straße",
        "مرحبا، ١٢٣؟",
    ] {
        let g = render(s, Flow::Auto);
        assert_eq!(g.points, layout_text(s, 7).unwrap());
    }
    for s in [
        "გამარჯობა",
        "ሰላም",
        "नमस्ते",
        "বাংলা",
        "தமிழ்",
        "ဓမ္မ",
        "ܫܠܡܐ",
        "ᠮᠣᠩᠭᠣᠯ",
        "A🙂B",
        "未",
    ] {
        assert!(
            matches!(layout_text(s, 7), Err(LayoutError::UnsupportedCharacter(_))),
            "{s}"
        );
    }
}

#[test]
fn right_to_left_runs_keep_numeric_and_latin_order() {
    let g = render("שלום 123", Flow::Auto);
    let x = |i| center(&g, i).0;
    assert!(x(0) > x(3) && x(3) > x(7) && x(7) > x(6) && x(6) > x(5));
    assert!(g.points.iter().all(|p| p.x < 0.2));
    let g = render("مرحبا InkCommons 2026", Flow::RightToLeft);
    let x = |i| center(&g, i).0;
    assert!(x(0) > x(4) && x(4) > x(15) && x(15) > x(6) && x(17) < x(20));
    assert_eq!(g.points.first().unwrap().letter, 0);
    let left = render("ABC", Flow::LeftToRight);
    let right = render("ABC", Flow::RightToLeft);
    assert!(center(&right, 0).0 < center(&left, 0).0);
    assert!(center(&right, 0).0 < center(&right, 2).0);
}

#[test]
fn vertical_columns_keep_upright_glyphs_and_replay_order() {
    let a = render("日本\n山川", Flow::VerticalRl);
    let b = render("日本\n山川", Flow::VerticalLr);
    assert!(center(&a, 0).1 < center(&a, 1).1);
    assert!(center(&a, 3).1 < center(&a, 4).1);
    assert!(center(&a, 0).0 > center(&a, 3).0);
    assert!(center(&b, 0).0 < center(&b, 3).0);
    for (p, q) in a.points.iter().zip(&b.points) {
        let shift = if p.letter >= 3 { 6.4 } else { 0. };
        assert!((p.x + shift - q.x).abs() < 1e-8);
        assert_eq!(p.y, q.y);
    }
    assert!(layout_page(
        "日本未",
        0,
        &PageOptions {
            flow: Flow::VerticalRl,
            ..Default::default()
        }
    )
    .is_err());
}

#[test]
fn unicode_clusters_keep_original_scalar_indices() {
    let g = render("e\u{301}\r\nש", Flow::Auto);
    assert!(g.points.iter().all(|p| matches!(p.letter, 0 | 4)));
    assert!(center(&g, 0).1 < center(&g, 4).1);
    assert_eq!(layout_text("한", 1), layout_text("한", 1));
    assert_eq!(layout_text("έ", 1), layout_text("ε\u{301}", 1));
    assert_eq!(layout_text("  \r\n", 1), Err(LayoutError::Empty));
    assert_eq!(layout_text(&"א".repeat(129), 1), Err(LayoutError::TooLong));
    assert!(matches!(
        layout_page(
            "山",
            1,
            &PageOptions {
                line_pitch: f64::NAN,
                ..Default::default()
            }
        ),
        Err(LayoutError::InvalidOptions)
    ));
}

#[test]
fn built_in_alphabets_and_arabic_contexts() {
    for s in [
        "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩαβγδεζηθικλμνξοπρςστυφχψωάέήίόύώϊϋΐΰ",
        "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя",
        "אבגדהוזחטיךכלםמןנסעףפץצקרשת",
    ] {
        for c in s.chars() {
            layout_text(&c.to_string(), 1).unwrap();
        }
    }
    for c in "ءآأؤإئابةتثجحخدذرزسشصضطظعغفقكلمنهوىيپچژکگیےہ".chars()
    {
        for s in [
            format!("{c}"),
            format!("ب{c}"),
            format!("{c}ب"),
            format!("ب{c}ب"),
        ] {
            render(&s, Flow::Auto);
        }
    }
    let g = render("بب", Flow::Auto);
    assert_eq!(g.points.iter().filter(|p| p.pen_down == 0).count(), 3);
    assert_eq!(g.points.iter().find(|p| p.letter == 1).unwrap().pen_down, 1);
    assert_eq!(
        render("دب", Flow::Auto)
            .points
            .iter()
            .find(|p| p.letter == 1)
            .unwrap()
            .pen_down,
        0
    );
}

#[test]
fn all_modern_hangul_blocks_have_strokes() {
    for c in '가'..='힣' {
        assert!(layout_text(&c.to_string(), 1)
            .unwrap()
            .iter()
            .any(|p| p.pen_down != 0));
    }
}

#[test]
fn variation_is_repeatable_and_optional() {
    for s in ["שלום", "Καλημέρα", "中文", "سلام"] {
        assert_ne!(layout_text(s, 1), layout_text(s, 2));
        let mut settings = PageOptions::default();
        settings.pen.variation = 0.;
        let run = |seed| layout_page(s, seed, &settings).unwrap().points;
        assert_eq!(run(1), run(2));
    }
}

#[test]
fn basic_kana_have_strokes_and_preserve_voicing_marks() {
    for c in ('ぁ'..='ゖ').chain('ァ'..='ヺ') {
        for flow in [Flow::Auto, Flow::VerticalRl] {
            let g = render(&c.to_string(), flow);
            assert!(g.points.iter().any(|p| p.pen_down != 0), "{c}");
        }
    }
    for (composed, decomposed, strokes) in [("が", "か\u{3099}", 5), ("パ", "ハ\u{309a}", 3)] {
        let g = render(composed, Flow::VerticalLr);
        assert_eq!(g, render(decomposed, Flow::VerticalLr));
        assert_eq!(g.points.iter().filter(|p| p.pen_down == 0).count(), strokes);
        assert!(g.points.last().unwrap().x > 0.9);
    }
    let g = render("か\u{3099}パ", Flow::VerticalRl);
    assert!(g.points.iter().all(|p| matches!(p.letter, 0 | 2)));
    assert_eq!(g.points.last().unwrap().letter, 2);
}

fn extent(g: &Gesture) -> (f64, f64) {
    let (mut left, mut right, mut top, mut bottom) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in &g.points {
        left = left.min(p.x);
        right = right.max(p.x);
        top = top.min(p.y);
        bottom = bottom.max(p.y);
    }
    (right - left, bottom - top)
}

#[test]
fn vertical_small_kana_and_stops_move_to_the_upper_right() {
    for flow in [Flow::VerticalRl, Flow::VerticalLr] {
        for (small, full) in [("ぁ", "あ"), ("っ", "つ"), ("ャ", "ヤ"), ("ヶ", "ケ")] {
            let a = render(small, flow);
            let b = render(full, flow);
            assert!(center(&a, 0).0 > center(&b, 0).0);
            assert!(center(&a, 0).1 < center(&b, 0).1);
            assert!(extent(&a).0 < 0.8 * extent(&b).0);
            assert!(extent(&a).1 < 0.8 * extent(&b).1);
        }
        for stop in ["、", "。"] {
            let (x, y) = center(&render(stop, flow), 0);
            assert!(x > 0.85 && y < 0.45);
            let (x, y) = center(&render(stop, Flow::Auto), 0);
            assert!(x < 0.55 && y > -0.2);
        }
    }
}

#[test]
fn vertical_brackets_and_sound_mark_turn_clockwise() {
    for bracket in ["「", "」", "『", "』", "（", "）"] {
        let (w, h) = extent(&render(bracket, Flow::VerticalRl));
        assert!(w > 1.4 * h, "{bracket}");
    }
    let g = render("ー", Flow::VerticalLr);
    let (w, h) = extent(&g);
    assert!(h > 5. * w);
    assert!(g.points[0].y < g.points.last().unwrap().y);
}

#[test]
fn sideways_words_rotate_the_whole_horizontal_trajectory() {
    for s in [
        "vite",
        "e\u{301}te\u{301}",
        "Αθήνα",
        "Привет",
        "سلام",
        "שלום",
        "2026",
    ] {
        let mut settings = PageOptions {
            flow: Flow::LeftToRight,
            ..Default::default()
        };
        settings.pen.width = 1.3;
        settings.pen.slant = 0.24;
        let h = layout_page(s, 7, &settings).unwrap().points;
        for flow in [Flow::VerticalRl, Flow::VerticalLr] {
            settings.flow = flow;
            let v = layout_page(s, 7, &settings).unwrap().points;
            assert_eq!(h.len(), v.len(), "{s}");
            for (p, q) in h.iter().zip(&v) {
                assert_eq!((p.letter, p.pen_down), (q.letter, q.pen_down));
                assert!((q.x - v[0].x + p.y - h[0].y).abs() < 1e-8, "{s}");
                assert!((q.y - v[0].y - p.x + h[0].x).abs() < 1e-8, "{s}");
            }
        }
    }
}

#[test]
fn mixed_columns_finish_delayed_marks_before_the_next_cell() {
    let g = render("日ite\u{301}本", Flow::VerticalRl);
    let first = |idx| g.points.iter().find(|p| p.letter == idx).unwrap();
    assert_eq!(first(1).pen_down, 0);
    assert_eq!(first(2).pen_down, 1);
    assert_eq!(first(3).pen_down, 1);
    assert!(g.points.iter().all(|p| p.letter != 4));
    let lifts = g
        .points
        .iter()
        .filter(|p| p.pen_down == 0 && (1..=3).contains(&p.letter))
        .map(|p| p.letter)
        .collect::<Vec<_>>();
    assert_eq!(lifts, [1, 1, 2, 3]);
    assert!(g
        .points
        .windows(2)
        .any(|p| p[0].letter == 3 && p[1].letter == 1));
    assert_eq!(first(5).pen_down, 0);
    assert!(g
        .points
        .iter()
        .skip_while(|p| p.letter != 5)
        .all(|p| p.letter == 5));
    assert!(center(&g, 0).1 < center(&g, 1).1 && center(&g, 3).1 < center(&g, 5).1);
}

#[test]
fn short_numbers_share_one_upright_cell_and_long_numbers_turn_sideways() {
    for flow in [Flow::VerticalRl, Flow::VerticalLr] {
        let g = render("日12月", flow);
        let a = center(&g, 1);
        let b = center(&g, 2);
        assert!(a.0 < b.0 && (a.1 - b.1).abs() < 0.2);
        let single = render("日1月", flow);
        let reference = render("日本月", flow);
        let y = center(&reference, 2).1;
        assert!((center(&g, 3).1 - y).abs() < 0.05);
        assert_eq!(center(&single, 2).1, y);
        let (w, h) = extent(&render("1", flow));
        assert!(h > 2. * w);
        let long = render("123", flow);
        assert!(center(&long, 0).1 < center(&long, 1).1);
        assert!(center(&long, 1).1 < center(&long, 2).1);
    }
}

#[test]
fn vertical_ellipsis_has_three_centered_dots() {
    let g = render("…", Flow::VerticalRl);
    let dots = g
        .points
        .iter()
        .filter(|p| p.pen_down == 0)
        .collect::<Vec<_>>();
    assert_eq!(dots.len(), 3);
    assert!(dots.windows(2).all(|p| p[0].y < p[1].y));
    assert!(dots.iter().all(|p| (p.x - 0.66).abs() < 0.03));
}
