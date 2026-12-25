//! Visible space between words, in x-heights, for every French hand
//! (issue #56): the leftmost ink of a word stays clear of the rightmost ink
//! of the word before it, whatever its first letter.
use inkcommons_cursive::{layout_french_with_marks, FrenchHand, FrenchStyle, MarkSchedule, Writer};

/// Smallest visible gap between two words, in x-heights.
const MIN_GAP: f64 = 0.7;

/// Every lowercase letter starts a word at least once, after words that
/// end in exits of every height.
const TEXTS: [&str; 3] = [
    "une pluie fine ce matin",
    "a bon cas des eux fin gai hier il jus kilo lune mot nid or",
    "pas qui rue sol tir une vue wagon xylo yeux zoo",
];

/// Pen-down height of `nu`: the x-height of the hand in layout units.
fn x_height(hand: FrenchHand) -> f64 {
    let g = layout_french_with_marks(
        "nu",
        0,
        &hand.pen(),
        &FrenchStyle::default(),
        hand,
        &Writer::default(),
        MarkSchedule::default(),
    )
    .unwrap();
    let ys = g.points.iter().filter(|p| p.pen_down != 0).map(|p| p.y);
    let (lo, hi) = ys.fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(y), h.max(y)));
    hi - lo
}

/// Gaps between consecutive words of `text`, in x-heights: the leftmost
/// pen-down x of a word minus the rightmost pen-down x of the word before.
pub fn gaps(hand: FrenchHand, text: &str, seed: u64) -> Vec<f64> {
    let g = layout_french_with_marks(
        text,
        seed,
        &hand.pen(),
        &FrenchStyle::default(),
        hand,
        &Writer::default(),
        MarkSchedule::default(),
    )
    .unwrap();
    let letters: Vec<char> = text.chars().collect();
    let words = text.split(' ').count();
    let mut extent = vec![(f64::MAX, f64::MIN); words];
    for p in g.points.iter().filter(|p| p.pen_down != 0) {
        let word = letters[..p.letter as usize]
            .iter()
            .filter(|&&c| c == ' ')
            .count();
        extent[word] = (extent[word].0.min(p.x), extent[word].1.max(p.x));
    }
    let x = x_height(hand);
    extent.windows(2).map(|w| (w[1].0 - w[0].1) / x).collect()
}

#[test]
fn every_hand_leaves_a_visible_space_between_words() {
    let mut report = Vec::new();
    for hand in FrenchHand::ALL {
        let mut smallest = (f64::MAX, "", 0, 0);
        for text in TEXTS {
            for seed in 0..50 {
                for (k, gap) in gaps(hand, text, seed).into_iter().enumerate() {
                    if gap < smallest.0 {
                        smallest = (gap, text, seed, k);
                    }
                }
            }
        }
        let (gap, text, seed, k) = smallest;
        let pair: Vec<_> = text.split(' ').skip(k).take(2).collect();
        report.push(format!(
            "{} {gap:.2} ({} {}, seed {seed})",
            hand.name(),
            pair[0],
            pair[1]
        ));
        if std::env::var_os("WORD_GAPS").is_some() {
            eprintln!("{}", report.last().unwrap());
        }
    }
    let short: Vec<_> = report
        .iter()
        .filter(|r| r.split(' ').nth(1).unwrap().parse::<f64>().unwrap() < MIN_GAP)
        .collect();
    assert!(short.is_empty(), "gaps under {MIN_GAP} x-height: {short:?}");
}
