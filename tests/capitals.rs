use inkcommons_cursive::{
    layout_french_hand, CapitalContext, FrenchHand, FrenchStyle, OrnateCapitals, PenPoint,
};
use OrnateCapitals::*;

fn render(s: &str, mode: OrnateCapitals, at: CapitalContext) -> Vec<PenPoint> {
    let style = FrenchStyle {
        ornate_capitals: mode,
        capital_context: at,
        ..Default::default()
    };
    let hand = FrenchHand::Connected;
    layout_french_hand(s, 7, &hand.pen(), &style, hand).unwrap()
}

#[test]
fn ornaments_follow_text_boundaries_including_split_runs() {
    let mut at = CapitalContext::Sentence;
    let text = "« ChatGPT répond à Alice. » André écrit ! À Paris… Âge";
    let mut initials = String::new();
    for c in text.chars() {
        if c.is_uppercase() && Sentence.applies(at) {
            initials.push(c);
        }
        at = at.after(c);
    }
    assert_eq!(initials, "CAÀÂ");
    let start = CapitalContext::Sentence;
    let run = |s, mode| render(s, mode, start);
    assert_eq!(run("ChatGPT", Sentence), run("ChatGPT", Word));
    assert_ne!(run("ChatGPT", Sentence), run("ChatGPT", Always));
    assert_eq!(run("chatGPT", Sentence), run("chatGPT", Never));
    assert_eq!(run("A. « A", Sentence), run("A. « A", Always));
    assert_eq!(run("a A", Sentence), run("a A", Never));
    assert_eq!(run("a A", Word), run("a A", Always));
    assert_eq!(
        render("GPT", Word, CapitalContext::Inside),
        run("GPT", Never)
    );
    assert_eq!(
        render("Alice", Sentence, CapitalContext::Word),
        run("Alice", Never)
    );
    assert_eq!(run("chat", Always), run("chat", Never));
}

#[test]
fn capital_a_has_a_separate_bar_and_preserves_accents() {
    for mode in [Never, Always] {
        let run = |s| render(s, mode, CapitalContext::Sentence);
        let a = run("A");
        let starts: Vec<_> = a.iter().filter(|p| p.pen_down == 0).collect();
        assert_eq!(starts.len(), 2);
        let end = a.last().unwrap();
        assert!(end.x > starts[1].x + 0.3 && (end.y - starts[1].y).abs() < 0.10);
        let tip = a.iter().min_by(|p, q| p.y.total_cmp(&q.y)).unwrap();
        assert!(tip.y < starts[1].y - 0.45);
        assert_eq!(run("A\u{300}"), run("À"));
        assert_ne!(run("Â"), run("À"));
        assert_eq!(run("Â").iter().filter(|p| p.pen_down == 0).count(), 3);
        assert_eq!(run("À").iter().filter(|p| p.pen_down == 0).count(), 3);
        assert_eq!(
            run("Alice")
                .iter()
                .find(|p| p.letter == 1)
                .unwrap()
                .pen_down,
            u8::from(mode == Always)
        );
    }
}

#[test]
fn both_alphabets_cover_french_in_every_hand() {
    for hand in FrenchHand::ALL {
        for mode in [Never, Always] {
            let style = FrenchStyle {
                ornate_capitals: mode,
                ..Default::default()
            };
            let s = "ABCDEFGHIJKLMNOPQRSTUVWXYZÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸÆŒ";
            let p = layout_french_hand(s, 7, &hand.pen(), &style, hand).unwrap();
            assert!(p.windows(2).all(|pair| pair[0].time_ms < pair[1].time_ms));
            for (i, c) in s.chars().enumerate() {
                assert!(
                    p.iter().any(|pt| pt.letter == i as u32 && pt.pen_down != 0),
                    "{c}"
                );
            }
        }
    }
}

/// Horizontal ink gap between two consecutive letters of a layout.
fn gap(points: &[PenPoint], left: u32) -> f64 {
    let xs = |k| points.iter().filter(move |p| p.letter == k).map(|p| p.x);
    xs(left + 1).fold(f64::INFINITY, f64::min) - xs(left).fold(f64::NEG_INFINITY, f64::max)
}

// The 2013 school capitals do not join. Écriture B has no lead-in, so its
// lowercase letters used to keep the room of an absent attack stroke after a
// capital. The first lowercase letter now starts one lift gap after the
// capital's ink, like any letter after a lift, and never further.
#[test]
fn lowercase_starts_one_lift_after_a_detached_capital() {
    const LIFT: f64 = 0.12;
    for hand in FrenchHand::ALL {
        let pen = hand.pen();
        for mode in [Never, Always] {
            let style = FrenchStyle {
                ornate_capitals: mode,
                ..Default::default()
            };
            let layout = |s: &str| layout_french_hand(s, 7, &pen, &style, hand).unwrap();
            for capital in "ABCDEFGHIJKLMNOPQRSTUVWXYZÉÀÇŒ".chars() {
                for lower in "aeilmorsté".chars() {
                    let word = format!("{capital}{lower}");
                    let points = layout(&word);
                    // A joined letter starts with the pen still down.
                    let joined = points.iter().find(|p| p.letter == 1).unwrap().pen_down != 0;
                    let g = gap(&points, 0) / pen.width;
                    assert!(
                        joined || g < LIFT + 0.005,
                        "{hand:?} {mode:?} {word}: {g:.3}"
                    );
                    if hand == FrenchHand::Eduscol2013B {
                        // The capitals now stand at the ascender line, so the
                        // wide T leaves less room: the bar of t, added after
                        // the stem, reaches a little closer than one lift.
                        let tolerance = if word == "Tt" { 0.03 } else { 0.02 };
                        assert!((g - LIFT).abs() < tolerance, "{mode:?} {word}: {g:.3}");
                    }
                }
            }
        }
    }
    // Compare with the spacing between lowercase letters of the same hand
    // after a lift, since Écriture B never joins after j.
    let hand = FrenchHand::Eduscol2013B;
    let layout =
        |s: &str| layout_french_hand(s, 7, &hand.pen(), &Default::default(), hand).unwrap();
    for lower in "aeilmorsté".chars() {
        let after_capital = gap(&layout(&format!("P{lower}")), 0);
        let after_lift = gap(&layout(&format!("j{lower}")), 0);
        assert!(
            after_capital <= after_lift + 0.02,
            "{lower}: {after_capital:.3} > {after_lift:.3}"
        );
        // The ink of the capital and the letter never touch.
        assert!(after_capital > 0.05, "{lower}: {after_capital:.3}");
    }
}

/// Ink of one letter, relative to its first point.
fn letter_shape(points: &[PenPoint], k: u32) -> Vec<(i64, i64, u8)> {
    let ink: Vec<_> = points.iter().filter(|p| p.letter == k).collect();
    let (x0, y0) = (ink[0].x, ink[0].y);
    ink.iter()
        .map(|p| {
            (
                ((p.x - x0) * 1e6) as i64,
                ((p.y - y0) * 1e6) as i64,
                p.pen_down,
            )
        })
        .collect()
}

// Ornate capitals only begin ordinary words. Acronyms, identifiers mixing
// capitals and digits, and unit symbols keep plain, detached capitals.
#[test]
fn acronyms_identifiers_and_units_keep_plain_capitals() {
    let start = CapitalContext::Sentence;
    for text in [
        "LED", "TP1", "USB", "DC", "R1", "D1", "J1", "5V", "A4", "°C",
    ] {
        for mode in [Sentence, Word, Always] {
            assert_eq!(
                render(text, mode, start),
                render(text, Never, start),
                "{text} {mode:?}"
            );
        }
    }
    let same = |text: &str, mode, letters: &[u32]| {
        let (a, b) = (render(text, mode, start), render(text, Never, start));
        letters
            .iter()
            .all(|&k| letter_shape(&a, k) == letter_shape(&b, k))
    };
    for mode in [Sentence, Word, Always] {
        // The S of Status may be ornate, never the letters of LED.
        assert!(same("Status LED", mode, &[7, 8, 9]), "{mode:?}");
        assert!(!same("Status LED", mode, &[0]), "{mode:?}");
        assert!(same("Check TP1 now", mode, &[6, 7]), "{mode:?}");
        assert!(!same("Check TP1 now", mode, &[0]), "{mode:?}");
        assert!(same("Heating 64.2 °C", mode, &[14]), "{mode:?}");
        assert!(same("Supply 5 V", mode, &[9]), "{mode:?}");
    }
    // Each capital of an acronym starts with its own pen lift.
    let led = render("LED", Always, start);
    for k in 0..3 {
        assert_eq!(led.iter().find(|p| p.letter == k).unwrap().pen_down, 0);
    }
    // Ordinary words keep the setting, including a lone capital.
    assert_ne!(render("I", Always, start), render("I", Never, start));
    assert_ne!(
        render("Alice", Always, start),
        render("Alice", Never, start)
    );
    assert_ne!(
        render("ChatGPT", Always, start),
        render("ChatGPT", Never, start)
    );
}

#[test]
fn measurements_keep_plain_capitals_in_all_french_hands() {
    for hand in FrenchHand::ALL {
        let measure = |mode| {
            let style = FrenchStyle {
                ornate_capitals: mode,
                ..Default::default()
            };
            layout_french_hand("LED TP1 5 V ± 2 µA ≤ 20 µA", 7, &hand.pen(), &style, hand).unwrap()
        };
        assert_eq!(measure(Always), measure(Never), "{hand:?}");
    }
}

#[test]
fn school_initials_are_ornate_except_in_protected_tokens() {
    let hand = FrenchHand::Ecole;
    let draw = |text: &str, mode| {
        let style = FrenchStyle {
            ornate_capitals: mode,
            ..Default::default()
        };
        layout_french_hand(text, 7, &hand.pen(), &style, hand).unwrap()
    };
    for ch in 'A'..='Z' {
        let s = ch.to_string();
        let ink = draw(&s, Always);
        assert_ne!(ink, draw(&s, Never), "{ch}");
        assert_eq!(ink, draw(&s, Sentence));
        assert!(ink.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
        assert!(ink.windows(2).all(|p| p[0].time_ms < p[1].time_ms));
    }
    for text in ["LED", "TP1", "5 V", "70°C"] {
        assert_eq!(draw(text, Always), draw(text, Never));
    }
    assert_eq!(draw("E\u{301}", Always), draw("É", Always));
    assert_ne!(draw("Ç", Always), draw("C", Always));
    // The top loop crosses the stem, taking a turn back to the left.
    for ch in ["C", "G", "L", "S", "T"] {
        let ink = draw(ch, Always);
        assert!(
            ink.windows(2).any(|p| p[0].y < -0.65 && p[1].x < p[0].x),
            "{ch}"
        );
        assert!(
            ink[0].x < ink.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max) * 0.5,
            "{ch}"
        );
    }
}

fn school_word(text: &str) -> Vec<PenPoint> {
    let hand = FrenchHand::Ecole;
    let mut pen = hand.pen();
    pen.variation = 0.;
    pen.slant = 0.;
    layout_french_hand(
        text,
        7,
        &pen,
        &FrenchStyle {
            ornate_capitals: Always,
            ..Default::default()
        },
        hand,
    )
    .unwrap()
}

#[test]
fn school_p_has_a_left_foot_and_a_separate_open_bowl() {
    let points = school_word("P");
    let parts: Vec<_> = points.chunk_by(|_, p| p.pen_down != 0).collect();
    assert_eq!(parts.len(), 2);
    let stem = parts[0];
    let foot = stem.last().unwrap();
    assert!(foot.x < stem[0].x - 0.18 && foot.y < -0.06);
    assert!(stem.iter().any(|p| p.y > -0.02));
    let bowl = parts[1];
    assert!(bowl.iter().all(|p| p.y < -0.40));
    assert!(bowl.last().unwrap().x > stem[0].x);
    assert!(bowl.iter().any(|p| p.x > stem[0].x + 0.25));
    assert_ne!(points, school_word("R"));
}

#[test]
fn school_initials_keep_their_exits_and_lift_before_rounds() {
    for ch in 'A'..='Z' {
        let single = school_word(&ch.to_string());
        let top = single.iter().map(|p| -p.y).fold(0., f64::max);
        assert!((1.04..1.24).contains(&top), "{ch} {top}");
        for next in ['i', 'u', 'a', 'o'] {
            let pair = school_word(&format!("{ch}{next}"));
            let landing = pair.iter().find(|p| p.letter == 1).unwrap();
            let lift = "BDFINOPQSVWX".contains(ch) || matches!(next, 'a' | 'o');
            assert_eq!(landing.pen_down == 0, lift, "{ch}{next}");
            if lift && matches!(next, 'i' | 'u') {
                assert!(gap(&pair, 0) > 0.02, "{ch}{next} overlap");
            }
        }
    }
}

#[test]
fn school_round_initials_share_one_closed_oval_before_the_q_tail() {
    let o = school_word("O");
    let q = school_word("Q");
    let tail = q
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, p)| p.pen_down == 0)
        .unwrap()
        .0;
    assert_eq!(tail, o.len());
    for (a, b) in o.iter().zip(&q) {
        assert!((a.x - b.x).abs() < 1e-6 && (a.y - b.y).abs() < 1e-6);
    }
    let end = o.last().unwrap();
    assert!(o[..o.len() / 2]
        .iter()
        .any(|p| (p.x - end.x).hypot(p.y - end.y) < 0.01));
    assert!(o.iter().all(|p| p.y < 0.01));
    assert!(q.last().unwrap().y > 0.12);
}
