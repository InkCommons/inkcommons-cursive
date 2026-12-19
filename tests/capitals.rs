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
