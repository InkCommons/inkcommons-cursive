use inkcommons_cursive::{
    layout_french_hand, layout_french_with_marks, FrenchHand, FrenchStyle, MarkSchedule,
    MarkTiming, PenPoint, Writer,
};
use FrenchHand::{Anglaise, Connected, Ecole};

fn render(text: &str, seed: u64, hand: FrenchHand) -> Vec<PenPoint> {
    layout_french_hand(text, seed, &hand.pen(), &FrenchStyle::default(), hand).unwrap()
}

// Count proper crossings of non-adjacent chords. A return to the exact
// starting point (the closure of o) is a contact, not a crossing.
fn crossings(points: &[PenPoint]) -> usize {
    let side = |a: PenPoint, b: PenPoint, c: PenPoint| {
        (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
    };
    let mut count = 0;
    for (i, ab) in points.windows(2).enumerate() {
        let (a, b) = (ab[0], ab[1]);
        for cd in points[i + 2..].windows(2) {
            let (c, d) = (cd[0], cd[1]);
            if side(a, b, c) * side(a, b, d) < 0. && side(c, d, a) * side(c, d, b) < 0. {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn open_exits_preserve_the_ascender_and_bowl() {
    for seed in 0..12 {
        for letter in ["b", "v", "w", "r", "o"] {
            let p = render(letter, seed, Ecole);
            assert_eq!(crossings(&p), usize::from(letter == "b"), "{letter} {seed}");
            if letter == "o" {
                let closure = p
                    .iter()
                    .rposition(|q| (q.x, q.y) == (p[0].x, p[0].y))
                    .unwrap();
                assert!(closure > 0 && p[closure..].windows(2).all(|w| w[1].x > w[0].x));
                assert!(p.last().unwrap().x > p[0].x);
            }
            if letter != "r" {
                assert!(p.last().unwrap().y < -0.28);
            }
        }
        for letter in ["b", "h", "k", "l", "f"] {
            let p = render(letter, seed, Ecole);
            assert!(p.iter().any(|q| q.y < -1.0));
            assert!(crossings(&p) > 0);
        }
    }
    // Positive controls with an eyelet, in addition to the b ascender.
    assert_eq!(crossings(&render("b", 7, Connected)), 2);
    for letter in ["v", "w"] {
        assert!(crossings(&render(letter, 7, Connected)) > 0);
    }
    assert!(crossings(&render("o", 7, Anglaise)) > 0);
}

#[test]
fn round_entries_start_high_and_move_left_while_s_rises() {
    for letter in ["a", "c", "d", "g", "o", "q", "à", "ç", "ô"] {
        for text in [
            letter.to_owned(),
            format!("{letter}b"),
            format!("b{letter}"),
        ] {
            let p = render(&text, 7, Ecole);
            let i = p
                .iter()
                .position(|q| q.letter == u32::from(text.starts_with('b')))
                .unwrap();
            assert_eq!(p[i].pen_down, 0, "{text}");
            assert!(p[i].y < -0.30 && p[i + 1].x < p[i].x, "{text}");
        }
    }
    let s = render("savoir", 7, Ecole);
    assert!(s[0].y.abs() < 0.02 && s[1].y < s[0].y && s[1].x > s[0].x);
    let x = render("ex", 7, Ecole);
    let start = x.iter().find(|p| p.letter == 1).unwrap();
    assert!(start.pen_down == 0 && start.y < -0.30);
}

#[test]
fn joins_follow_the_exit_even_when_the_pen_lifts() {
    for seed in 0..12 {
        for a in "bvwro".chars() {
            for b in "oaeinrs".chars() {
                let pair = format!("{a}{b}");
                let p = render(&pair, seed, Ecole);
                let i = p.iter().position(|q| q.letter == 1).unwrap();
                let (u, v, w) = (p[i - 2], p[i - 1], p[i]);
                if matches!(b, 'o' | 'a') {
                    assert_eq!(w.pen_down, 0);
                    // The new bowl passes through the previous stroke's tip.
                    assert!(
                        p[i..].iter().any(|q| (v.x - q.x).hypot(v.y - q.y) < 0.04),
                        "{pair} {seed}"
                    );
                } else {
                    assert_eq!(w.pen_down, 1);
                    let (dx, dy) = (v.x - u.x, v.y - u.y);
                    let (ex, ey) = (w.x - v.x, w.y - v.y);
                    let cosine = (dx * ex + dy * ey) / (dx.hypot(dy) * ex.hypot(ey));
                    assert!(cosine > 0.95, "{pair} {seed}: {cosine}");
                }
            }
        }
    }
}

#[test]
fn word_marks_wait_across_rounds_and_x() {
    let path = layout_french_with_marks(
        "éitaxe",
        7,
        &Ecole.pen(),
        &FrenchStyle::default(),
        Ecole,
        &Writer::default(),
        MarkSchedule::default(),
    )
    .unwrap();
    let last = path.points.iter().rposition(|p| p.letter == 5).unwrap();
    assert_eq!(path.marks.len(), 3);
    for (i, mark) in path.marks.iter().enumerate() {
        assert_eq!(mark.timing, MarkTiming::Word);
        assert!(mark.range.start > last);
        assert_eq!(path.points[mark.range.start].letter, i as u32);
    }
}

#[test]
fn school_eyelets_are_continuous_turns() {
    use FrenchHand::{Anglaise1900, Eduscol2013A, Traditionnelle};
    for hand in [Anglaise1900, Traditionnelle, Eduscol2013A] {
        for letter in ["r", "v", "w", "b", "s"] {
            let path = render(letter, 7, hand);
            assert_eq!(path.iter().filter(|p| p.pen_down == 0).count(), 1);
            // Restrict the count to the upper body, excluding the tall
            // loop of b and the closure of s near the baseline.
            let end = path.iter().rposition(|p| p.y < -0.32).unwrap();
            let start = path[..end].iter().rposition(|p| p.y > -0.28).unwrap();
            assert_eq!(
                crossings(&path[start..=end]),
                usize::from(hand != Eduscol2013A),
                "{hand:?} {letter}"
            );
        }
    }
}
