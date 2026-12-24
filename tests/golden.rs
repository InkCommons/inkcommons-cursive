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

/// FNV-1a over the points and mark spans. Values are rounded to 1e-9 so the
/// fingerprint does not depend on the last bit of a platform's libm.
pub fn fingerprint(g: &Gesture) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |v: i64| {
        for b in v.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    let q = |v: f64| (v * 1e9).round() as i64;
    for p in &g.points {
        eat(q(p.x));
        eat(q(p.y));
        eat(q(p.pressure));
        eat(q(p.time_ms));
        eat(i64::from(p.letter));
        eat(i64::from(p.pen_down));
    }
    for m in &g.marks {
        eat(m.range.start as i64);
        eat(m.range.end as i64);
        eat(m.timing as i64);
    }
    h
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
                    "hand {} {seed} {:016x} {} {text}",
                    hand.name(),
                    fingerprint(&g),
                    g.points.len()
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
                        "school {} {seed} {:016x} {} {text}",
                        hand.name(),
                        fingerprint(&g),
                        g.points.len()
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
            lines.push(format!(
                "text default {seed} {:016x} {} {text}",
                fingerprint(&g),
                g.points.len()
            ));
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
        .filter(|(a, b)| *a != b)
        .map(|(a, _)| *a)
        .collect();
    assert!(
        changed.is_empty(),
        "changed renderings:\n{}",
        changed.join("\n")
    );
}
