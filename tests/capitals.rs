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
    for hand in [
        FrenchHand::Connected,
        FrenchHand::Everyday,
        FrenchHand::Anglaise,
        FrenchHand::Ronde,
        FrenchHand::Manuscript,
        FrenchHand::Ecole,
    ] {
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
