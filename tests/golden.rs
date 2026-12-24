//! Golden fingerprints of every named hand, recorded before style profiles
//! existed. Without a profile, or with the neutral one, the engine must keep
//! drawing exactly these points.
//!
//! Regenerate only for a deliberate change of a hand, with
//! `GOLDEN_WRITE=1 cargo test --release --test golden`.
use inkcommons_cursive::{
    layout_french_with_marks, layout_school_with_marks, layout_text, FrenchHand, FrenchStyle,
    Gesture, MarkSchedule, Writer,
};

const TEXTS: [&str; 4] = [
    "InkCommons",
    "le chat boit du lait",
    "Où êtes-vous ? À bientôt, Zoé.",
    "abcdefghijklmnopqrstuvwxyz",
];
const SEEDS: [u64; 2] = [0, 7];
const FIXTURE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/golden_hands.txt"
);

/// Point count, lift count and weighted sums of every channel. Sums are
/// compared with a relative tolerance, so the last bit of a platform's libm
/// does not matter, while any real change of a hand moves them.
pub fn fingerprint(g: &Gesture) -> String {
    let lifts = g.points.iter().filter(|p| p.pen_down == 0).count();
    let mut sums = [0f64; 8];
    for (i, p) in g.points.iter().enumerate() {
        let w = 1. + (i % 97) as f64 / 97.;
        for (k, v) in [p.x, p.y, p.pressure, p.time_ms].into_iter().enumerate() {
            sums[k] += v;
            sums[k + 4] += w * v;
        }
    }
    let letters: u64 = g.points.iter().map(|p| u64::from(p.letter)).sum();
    let marks: usize = g
        .marks
        .iter()
        .map(|m| m.range.start * 7 + m.range.end + m.timing as usize)
        .sum();
    let sums: Vec<String> = sums.iter().map(|v| format!("{v:.12e}")).collect();
    format!(
        "{} {lifts} {letters} {marks} {}",
        g.points.len(),
        sums.join(" ")
    )
}

/// Same counts and sums within a relative 1e-9 of the sum's scale.
fn same(a: &str, b: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split(' ').collect(), b.split(' ').collect());
    a.len() == b.len()
        && a.iter().zip(&b).all(|(x, y)| {
            x == y
                || match (x.parse::<f64>(), y.parse::<f64>()) {
                    (Ok(u), Ok(v)) if x.contains('e') => {
                        (u - v).abs() <= 1e-9 * u.abs().max(v.abs()).max(1.)
                    }
                    _ => false,
                }
        })
}

fn current() -> Vec<String> {
    let mut lines = Vec::new();
    for hand in FrenchHand::ALL {
        for text in TEXTS {
            for seed in SEEDS {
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
                lines.push(format!(
                    "hand {} {seed} {text}|{}",
                    hand.name(),
                    fingerprint(&g)
                ));
                if let Some(features) = hand.school_features() {
                    let g = layout_school_with_marks(
                        text,
                        seed,
                        &features.pen(),
                        &FrenchStyle::default(),
                        &features,
                        &Writer::default(),
                        MarkSchedule::default(),
                    )
                    .unwrap();
                    lines.push(format!(
                        "school {} {seed} {text}|{}",
                        hand.name(),
                        fingerprint(&g)
                    ));
                }
            }
        }
    }
    for text in TEXTS {
        for seed in SEEDS {
            let points = layout_text(text, seed).unwrap();
            let g = Gesture {
                points,
                marks: Vec::new(),
            };
            lines.push(format!("text default {seed} {text}|{}", fingerprint(&g)));
        }
    }
    lines
}

#[test]
fn every_named_hand_matches_its_golden_fingerprint() {
    let now = current();
    if std::env::var_os("GOLDEN_WRITE").is_some() {
        std::fs::write(FIXTURE, now.join("\n") + "\n").unwrap();
        return;
    }
    let golden = std::fs::read_to_string(FIXTURE).unwrap();
    let golden: Vec<&str> = golden.lines().collect();
    assert_eq!(golden.len(), now.len(), "golden fixture has another shape");
    let changed: Vec<_> = golden
        .iter()
        .zip(&now)
        .filter(|(a, b)| {
            let (a, b) = (a.split_once('|').unwrap(), b.split_once('|').unwrap());
            a.0 != b.0 || !same(a.1, b.1)
        })
        .map(|(a, _)| *a)
        .collect();
    assert!(
        changed.is_empty(),
        "changed renderings:\n{}",
        changed.join("\n")
    );
}
