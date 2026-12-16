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
        "नमस्ते",
        "বাংলা",
        "தமிழ்",
    ] {
        let g = render(s, Flow::Auto);
        assert_eq!(g.points, layout_text(s, 7).unwrap());
    }
    for s in [
        "გამარჯობა",
        "ሰላም",
        "ਪੰਜਾਬੀ",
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
        "日本A",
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
