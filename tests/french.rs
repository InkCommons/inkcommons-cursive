use inkcommons_cursive::{layout_french_hand, layout_text, FrenchHand, FrenchStyle};

#[test]
fn every_printable_character_leaves_ink_in_each_hand() {
    let ascii: String = ('!'..='~').collect();
    for hand in [
        FrenchHand::Connected,
        FrenchHand::Everyday,
        FrenchHand::Anglaise,
        FrenchHand::Ronde,
        FrenchHand::Manuscript,
        FrenchHand::Ecole,
    ] {
        for text in [
            ascii.as_str(),
            "àâäçéèêëîïôöùûüÿæœÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸÆŒ",
            "« Ça, c’est l’été à L’Haÿ-les-Roses… » — 23,50 € ! 10 °C",
            "Æsir ex æquo Œuvre cœur",
            "‐‑–—−’‘“”«»‹›…·×",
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
