use inkcommons_cursive::{layout_french_hand, layout_text, FrenchHand, FrenchStyle};

#[test]
fn every_printable_character_leaves_ink_in_each_hand() {
    let ascii: String = ('!'..='~').collect();
    for hand in FrenchHand::ALL {
        for text in [
            ascii.as_str(),
            "àâäçéèêëîïôöùûüÿæœÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸÆŒ",
            "« Ça, c’est l’été à L’Haÿ-les-Roses… » — 23,50 € ! 10 °C",
            "Æsir ex æquo Œuvre cœur",
            "‐‑–—−’‘“”«»‹›…·×",
            "15 ÷ 3 = 5, 3,2 ± 0,1 µm, 4 cm², 2 m³, a²+b²=c², x≤y≥z, x⩽y⩾z",
        ] {
            let path =
                layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
            assert!(path.windows(2).all(|p| p[0].time_ms < p[1].time_ms));
            assert!(path
                .iter()
                .all(|p| p.x.is_finite() && p.y.is_finite() && (0.0..=1.0).contains(&p.pressure)));
            for (i, c) in text.chars().enumerate().filter(|(_, c)| !c.is_whitespace()) {
                assert!(
                    path.iter().any(|p| p.letter == i as u32 && p.pen_down != 0),
                    "{hand:?} {c}"
                );
            }
        }
    }
}

#[test]
fn accents_are_equivalent_and_keep_source_indices() {
    for (a, b) in [
        ("Ê", "E\u{302}"),
        ("Ç", "C\u{327}"),
        ("é", "e\u{301}"),
        ("Ÿ", "Y\u{308}"),
        ("à", "a\u{300}"),
    ] {
        assert_eq!(layout_text(a, 1).unwrap(), layout_text(b, 1).unwrap());
    }
    let p = layout_text("e\u{301}t", 7).unwrap();
    assert!(p.iter().any(|p| p.letter == 2));
    assert!(!p.iter().any(|p| p.letter == 1));
}

#[test]
fn ligatures_join_but_punctuation_breaks_the_stroke() {
    for text in ["cœur", "æon", "bœuf"] {
        assert_eq!(
            layout_text(text, 7)
                .unwrap()
                .iter()
                .filter(|p| p.pen_down == 0)
                .count(),
            1
        );
    }
    for text in ["l’eau", "a-b", "a b", "a b", "a b", "a b"] {
        let p = layout_text(text, 7).unwrap();
        assert_eq!(p.iter().find(|p| p.letter == 2).unwrap().pen_down, 0);
    }
}

#[test]
fn superscripts_are_small_and_raised_in_every_hand() {
    for hand in FrenchHand::ALL {
        let path =
            layout_french_hand("2²3³", 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
        let bounds = |letter| {
            path.iter()
                .filter(|p| p.letter == letter)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(top, bottom), p| {
                    (top.min(p.y), bottom.max(p.y))
                })
        };
        for i in [0, 2] {
            let (top, bottom) = bounds(i);
            let (high, low) = bounds(i + 1);
            assert!(high < top && low < (top + bottom) / 2.);
            assert!(low - high < 0.65 * (bottom - top));
        }
    }
}

#[test]
fn inline_operators_and_micro_sign_start_separate_strokes() {
    for (symbol, count) in [
        ('±', 3),
        ('÷', 3),
        ('≤', 2),
        ('≥', 2),
        ('⩽', 2),
        ('⩾', 2),
        ('µ', 1),
    ] {
        let path = layout_text(&format!("i{symbol}m"), 7).unwrap();
        let lifts: Vec<_> = path
            .iter()
            .filter(|p| p.pen_down == 0)
            .map(|p| p.letter)
            .collect();
        assert_eq!(&lifts[..2], &[0, 0], "{symbol}");
        assert_eq!(&lifts[2..2 + count], vec![1; count], "{symbol}");
        assert_eq!(lifts[2 + count], 2);
    }
}
