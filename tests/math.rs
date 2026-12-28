use inkcommons_cursive::{
    formula_forms, formula_labels, formula_latex, formula_truth, layout_formula,
    layout_formula_latex, parse_formula_latex, CursiveOptions, Ductus, FormulaEdge, FormulaError,
    FormulaGesture, FormulaNode, FormulaOptions, FormulaRelation, FrenchHand, FORMULA_X_HEIGHT,
};

fn s(label: &str) -> FormulaNode {
    FormulaNode::symbol(label)
}

fn row(labels: &str) -> Vec<FormulaNode> {
    labels.split(' ').map(s).collect()
}

fn scripted(label: &str, sub: Option<&str>, sup: Option<&str>) -> FormulaNode {
    FormulaNode::Symbol {
        label: label.to_string(),
        sub: sub.map(row),
        sup: sup.map(row),
    }
}

/// x^2 + \frac{a}{\sqrt[3]{b}} = \sum_{i=1}^{n} i
fn sample() -> Vec<FormulaNode> {
    vec![
        scripted("x", None, Some("2")),
        s("+"),
        FormulaNode::Fraction {
            numerator: row("a"),
            denominator: vec![FormulaNode::Root {
                index: Some(row("3")),
                radicand: row("b"),
                sub: None,
                sup: None,
            }],
        },
        s("="),
        scripted("\\sum", Some("i = 1"), Some("n")),
        s("i"),
    ]
}

fn bounds(gesture: &FormulaGesture, symbol: u32) -> (f64, f64, f64, f64) {
    gesture.points.iter().filter(|p| p.letter == symbol).fold(
        (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
        |(x0, x1, y0, y1), p| (x0.min(p.x), x1.max(p.x), y0.min(p.y), y1.max(p.y)),
    )
}

fn check_strokes(gesture: &FormulaGesture) {
    let points = &gesture.points;
    assert!(!points.is_empty());
    assert_eq!(points[0].pen_down, 0);
    for p in points {
        assert!(p.x.is_finite() && p.y.is_finite() && p.pressure.is_finite());
        assert!((p.letter as usize) < gesture.symbols.len());
    }
    for pair in points.windows(2) {
        assert!(pair[1].time_ms >= pair[0].time_ms);
        if pair[1].letter != pair[0].letter {
            assert_eq!(pair[1].pen_down, 0, "a symbol must start with a pen lift");
        }
    }
    for symbol in 0..gesture.symbols.len() as u32 {
        assert!(
            points.iter().any(|p| p.letter == symbol && p.pen_down == 1),
            "symbol {symbol} ({}) has no ink",
            gesture.symbols[symbol as usize].label
        );
    }
}

#[test]
fn every_label_writes_ink() {
    let labels: Vec<_> = formula_labels().collect();
    assert_eq!(labels.len(), 118);
    for label in labels {
        let node = if label == "\\sqrt" {
            FormulaNode::Root {
                index: None,
                radicand: row("x"),
                sub: None,
                sup: None,
            }
        } else {
            s(label)
        };
        for hand in FrenchHand::ALL {
            for (seed, ductus) in [
                (0, Ductus::Default),
                (1, Ductus::Seeded),
                (2, Ductus::Seeded),
            ] {
                let options = FormulaOptions {
                    pen: hand.pen(),
                    hand,
                    ductus,
                    ..Default::default()
                };
                let gesture = layout_formula(std::slice::from_ref(&node), seed, &options)
                    .unwrap_or_else(|e| panic!("{label}: {e:?}"));
                assert_eq!(gesture.symbols[0].label, label);
                check_strokes(&gesture);
            }
        }
    }
}

#[test]
fn symbols_and_edges_follow_reading_order() {
    let gesture = layout_formula(&sample(), 3, &FormulaOptions::default()).unwrap();
    let labels: Vec<_> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        ["x", "2", "+", "-", "a", "\\sqrt", "3", "b", "=", "\\sum", "i", "=", "1", "n", "i"]
    );
    use FormulaRelation::*;
    let edge = |parent, child, relation| FormulaEdge {
        parent,
        child,
        relation,
    };
    let mut edges = gesture.edges.clone();
    edges.sort_by_key(|e| e.child);
    assert_eq!(
        edges,
        [
            edge(0, 1, Sup),
            edge(0, 2, Right),
            edge(2, 3, Right),
            edge(3, 4, Above),
            edge(3, 5, Below),
            edge(5, 6, Above),
            edge(5, 7, Inside),
            edge(3, 8, Right),
            edge(8, 9, Right),
            edge(9, 10, Below),
            edge(10, 11, Right),
            edge(11, 12, Right),
            edge(9, 13, Above),
            edge(9, 14, Right),
        ]
    );
    check_strokes(&gesture);
}

#[test]
fn geometry_matches_relations() {
    for seed in 0..8 {
        let gesture = layout_formula(&sample(), seed, &FormulaOptions::default()).unwrap();
        let b = |i| bounds(&gesture, i);
        // Superscript above the base's middle, scripts and limits smaller.
        assert!(b(1).3 < b(0).3 - 0.1);
        // Numerator above the bar, denominator below.
        assert!(b(4).3 < b(3).2);
        assert!(b(5).2 > b(3).3);
        // The radicand starts right of the root sign's start.
        assert!(b(7).0 > b(5).0);
        // Limits of the sum: lower below, upper above.
        assert!(b(10).2 > b(9).3 - 0.02);
        assert!(b(13).3 < b(9).2 + 0.02);
        // Row order left to right.
        assert!(b(2).0 > b(0).1);
        assert!(b(8).0 > b(3).1 - 0.02);
        assert!(b(14).0 > b(9).1);
    }
}

#[test]
fn deterministic_per_seed() {
    let options = FormulaOptions::default();
    let a = layout_formula(&sample(), 11, &options).unwrap();
    assert_eq!(a, layout_formula(&sample(), 11, &options).unwrap());
    assert_ne!(
        a.points,
        layout_formula(&sample(), 12, &options).unwrap().points
    );
}

#[test]
fn seeded_ductus_varies_stroke_order() {
    let formula = vec![
        FormulaNode::Fraction {
            numerator: row("x"),
            denominator: row("4"),
        },
        s("\\pi"),
        FormulaNode::Root {
            index: None,
            radicand: row("+"),
            sub: None,
            sup: None,
        },
    ];
    let default = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    for seed in 0..16 {
        let gesture = layout_formula(&formula, seed, &default).unwrap();
        assert!(gesture.symbols.iter().all(|s| s.variant == 0));
    }
    let mut seen = std::collections::HashSet::new();
    for seed in 0..64 {
        let gesture = layout_formula(&formula, seed, &FormulaOptions::default()).unwrap();
        for (i, symbol) in gesture.symbols.iter().enumerate() {
            seen.insert((i, symbol.variant));
        }
    }
    // Every symbol of this formula has at least two variants.
    for i in 0..6 {
        assert!(
            seen.contains(&(i, 0)) && seen.contains(&(i, 1)),
            "symbol {i}"
        );
    }
}

#[test]
fn bar_first_fraction_is_written_before_its_numerator() {
    let formula = [FormulaNode::Fraction {
        numerator: row("a"),
        denominator: row("b"),
    }];
    for seed in 0..64 {
        let gesture = layout_formula(&formula, seed, &FormulaOptions::default()).unwrap();
        let first = |symbol| {
            gesture
                .points
                .iter()
                .position(|p| p.letter == symbol)
                .unwrap()
        };
        if gesture.symbols[0].variant == 1 {
            assert!(first(0) < first(1));
        } else {
            assert!(first(1) < first(0) && first(0) < first(2));
        }
    }
}

#[test]
fn errors() {
    let options = FormulaOptions::default();
    assert_eq!(
        layout_formula(&[], 0, &options),
        Err(FormulaError::EmptyRow)
    );
    assert_eq!(
        layout_formula(&[s("\\foo")], 0, &options),
        Err(FormulaError::UnsupportedSymbol("\\foo".into()))
    );
    assert_eq!(
        layout_formula(&[s("\\sqrt")], 0, &options),
        Err(FormulaError::UnsupportedSymbol("\\sqrt".into()))
    );
    let empty_sup = FormulaNode::Symbol {
        label: "x".into(),
        sub: None,
        sup: Some(vec![]),
    };
    // An empty script is an empty box, not an error.
    assert!(layout_formula(&[empty_sup], 0, &options).is_ok());
    let mut deep = s("x");
    for _ in 0..40 {
        deep = FormulaNode::Symbol {
            label: "x".into(),
            sub: None,
            sup: Some(vec![deep]),
        };
    }
    assert_eq!(
        layout_formula(&[deep], 0, &options),
        Err(FormulaError::TooDeep)
    );
    let long = vec![s("x"); 600];
    assert_eq!(
        layout_formula(&long, 0, &options),
        Err(FormulaError::TooLarge)
    );
    let bad = FormulaOptions {
        script_scale: 0.2,
        ..Default::default()
    };
    assert_eq!(
        layout_formula(&[s("x")], 0, &bad),
        Err(FormulaError::InvalidOptions)
    );
    let bad = FormulaOptions {
        pen: CursiveOptions {
            width: f64::NAN,
            ..CursiveOptions::default()
        },
        ..Default::default()
    };
    assert_eq!(
        layout_formula(&[s("x")], 0, &bad),
        Err(FormulaError::InvalidOptions)
    );
}

#[test]
fn a_formula_keeps_one_form_per_symbol() {
    let formula = row("x + x = a x - a 4 4");
    for seed in 0..32 {
        let gesture = layout_formula(&formula, seed, &FormulaOptions::default()).unwrap();
        let variants = |label: &str| {
            let mut v: Vec<_> = gesture
                .symbols
                .iter()
                .filter(|s| s.label == label)
                .map(|s| s.variant)
                .collect();
            v.dedup();
            v.len()
        };
        assert_eq!(variants("x"), 1);
        assert_eq!(variants("4"), 1);
        // Repeated cursive letters have the same shape.
        let shape = |symbol: u32| {
            let points: Vec<_> = gesture
                .points
                .iter()
                .filter(|p| p.letter == symbol)
                .collect();
            let (x0, y0) = (points[0].x, points[0].y);
            points
                .iter()
                .map(|p| (p.x - x0, p.y - y0))
                .collect::<Vec<_>>()
        };
        let (first, second) = (shape(4), shape(7));
        assert_eq!(first.len(), second.len());
        let drift = first
            .iter()
            .zip(&second)
            .map(|(a, b)| (a.0 - b.0).abs())
            .fold(0., f64::max);
        assert!(drift < 0.05, "seed {seed}: {drift}");
    }
}

#[test]
fn descending_nine_is_a_seeded_variant_after_the_cursive_one() {
    // 1 9 + 9: the two 9s share their form; the 1 gives the digit height.
    let formula = row("1 9 + 9");
    let h = FORMULA_X_HEIGHT;
    let default = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    for seed in 0..16 {
        let gesture = layout_formula(&formula, seed, &default).unwrap();
        assert_eq!(gesture.symbols[1].variant, 0);
        // The teaching form sits on the baseline.
        assert!(bounds(&gesture, 1).3 < 0.15 * h, "seed {seed}");
    }
    let mut seen = [false; 2];
    for seed in 0..64 {
        let gesture = layout_formula(&formula, seed, &FormulaOptions::default()).unwrap();
        let variant = gesture.symbols[1].variant;
        assert!(variant < 2);
        assert_eq!(gesture.symbols[3].variant, variant, "seed {seed}");
        assert_eq!(gesture.symbols[1].label, "9");
        seen[variant as usize] = true;
        if variant == 0 {
            continue;
        }
        let (x0, x1, top, bottom) = bounds(&gesture, 1);
        // As tall as the 1 above the baseline, with a tail about as deep
        // as a descender below it.
        let one = bounds(&gesture, 0).2;
        assert!((top - one).abs() < 0.15 * -one, "seed {seed}: {top} {one}");
        assert!(
            bottom > 0.8 * h && bottom < 1.6 * h,
            "seed {seed}: {bottom}"
        );
        // Written from the top right of the loop, ending left of the stem.
        let ((sx, sy), (ex, ey)) = ends(&gesture, 1);
        assert!(sx > (x0 + x1) / 2. && sy < -h, "seed {seed}");
        let lowest = gesture
            .points
            .iter()
            .filter(|p| p.letter == 1)
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        assert!(ex < lowest.x && ey > 0.5 * h, "seed {seed}");
        // One stroke, the loop drawn anticlockwise on the page: leftwards
        // over its top.
        let strokes = gesture
            .points
            .iter()
            .filter(|p| p.letter == 1 && p.pen_down == 0)
            .count();
        assert_eq!(strokes, 1, "seed {seed}");
        let highest = gesture
            .points
            .iter()
            .filter(|p| p.letter == 1)
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap();
        assert!(highest.x < sx, "seed {seed}");
    }
    assert!(seen[0] && seen[1]);
    assert_eq!(formula_truth("9"), "9");
}

#[test]
fn descending_z_with_an_open_hook_is_a_seeded_variant_after_the_cursive_one() {
    // 1 z + z: the two zs share their form; the 1 gives the digit height.
    let formula = row("1 z + z");
    let h = FORMULA_X_HEIGHT;
    let default = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    for seed in 0..16 {
        let gesture = layout_formula(&formula, seed, &default).unwrap();
        assert_eq!(gesture.symbols[1].variant, 0);
    }
    let mut seen = [false; 3];
    for hand in FrenchHand::ALL {
        for seed in 0..48 {
            let options = FormulaOptions {
                hand,
                ..Default::default()
            };
            let gesture = layout_formula(&formula, seed, &options).unwrap();
            let variant = gesture.symbols[1].variant;
            assert!(variant < 3);
            assert_eq!(gesture.symbols[3].variant, variant, "seed {seed}");
            assert_eq!(gesture.symbols[1].label, "z");
            seen[variant as usize] = true;
            if variant == 0 {
                continue;
            }
            let points: Vec<(f64, f64)> = gesture
                .points
                .iter()
                .filter(|p| p.letter == 1)
                .map(|p| (p.x, p.y))
                .collect();
            let (x0, x1, top, bottom) = bounds(&gesture, 1);
            // About an x-height above the baseline, with a lower bowl about
            // as deep as a descender below it.
            assert!((top + h).abs() < 0.25 * h, "{hand:?} seed {seed}: {top}");
            assert!(
                bottom > 1.2 * h && bottom < 2.2 * h,
                "{hand:?} seed {seed}: {bottom}"
            );
            // Written from near the baseline on the left; the hook ends
            // below the baseline, inside the lower bowl.
            let ((sx, sy), (ex, ey)) = ends(&gesture, 1);
            assert!(
                sx < (x0 + x1) / 2. && sy > -0.4 * h && sy < 0.1 * h,
                "{hand:?} seed {seed}"
            );
            assert!(ey > 0.5 * h && ex > x0 && ex < x1, "{hand:?} seed {seed}");
            // One stroke.
            let strokes = gesture
                .points
                .iter()
                .filter(|p| p.letter == 1 && p.pen_down == 0)
                .count();
            assert_eq!(strokes, 1, "{hand:?} seed {seed}");
            // Variant 1 has a small eyelet at the top, variant 2 none; the
            // open hook never crosses the stroke.
            let crossings = crossing_heights(&points);
            if variant == 1 {
                assert_eq!(crossings.len(), 1, "{hand:?} seed {seed}");
                assert!(crossings[0] < -0.6 * h, "{hand:?} seed {seed}");
            } else {
                assert!(crossings.is_empty(), "{hand:?} seed {seed}");
            }
        }
    }
    assert!(seen.iter().all(|s| *s));
    assert_eq!(formula_truth("z"), "z");
}

#[test]
fn joined_bar_t_is_drawn_only_with_its_option() {
    // x t + t: both ts share their form.
    let formula = row("x t + t");
    let h = FORMULA_X_HEIGHT;
    let mut seen = [0usize; 3];
    for hand in FrenchHand::ALL {
        for seed in 0..32 {
            let plain = FormulaOptions {
                hand,
                ..Default::default()
            };
            let joined = FormulaOptions {
                joined_t: 1.,
                ..plain
            };
            let before = layout_formula(&formula, seed, &plain).unwrap();
            assert_eq!(before.symbols[1].variant, 0);
            let after = layout_formula(&formula, seed, &joined).unwrap();
            let variant = after.symbols[1].variant;
            assert!(variant == 1 || variant == 2, "{hand:?} seed {seed}");
            assert_eq!(after.symbols[3].variant, variant);
            assert_eq!(after.symbols[1].label, "t");
            seen[variant as usize] += 1;
            // The other symbols are drawn as without the option.
            let ink = |g: &FormulaGesture, s: u32| -> Vec<(u64, u64)> {
                g.points
                    .iter()
                    .filter(|p| p.letter == s)
                    .map(|p| (p.x.to_bits(), p.y.to_bits()))
                    .collect()
            };
            assert_eq!(ink(&after, 0), ink(&before, 0), "{hand:?} seed {seed}");
            // One stroke, as tall as the cursive t, standing on the baseline.
            let lifts = after
                .points
                .iter()
                .filter(|p| p.letter == 1 && p.pen_down == 0)
                .count();
            assert_eq!(lifts, 1, "{hand:?} seed {seed}");
            let cursive_lifts = before
                .points
                .iter()
                .filter(|p| p.letter == 1 && p.pen_down == 0)
                .count();
            assert_eq!(cursive_lifts, 2, "{hand:?} seed {seed}: a separate bar");
            let (_, _, top, bottom) = bounds(&after, 1);
            assert!(
                top < -1.5 * h && top > -2.1 * h,
                "{hand:?} seed {seed}: {top}"
            );
            assert!(bottom.abs() < 0.2 * h, "{hand:?} seed {seed}: {bottom}");
        }
    }
    assert!(seen[1] > 0 && seen[2] > 0, "{seen:?}");
    // A share draws the joined form for about that share of seeds, the
    // same seeds at every share above their draw.
    let half = FormulaOptions {
        joined_t: 0.5,
        ..Default::default()
    };
    let joined = (0..200)
        .filter(|&seed| layout_formula(&formula, seed, &half).unwrap().symbols[1].variant > 0)
        .count();
    assert!((70..=130).contains(&joined), "{joined}");
    // Outside 0 to 1, the options are invalid.
    for share in [-0.1, 1.1, f64::NAN] {
        let bad = FormulaOptions {
            joined_t: share,
            ..Default::default()
        };
        assert_eq!(
            layout_formula(&formula, 0, &bad).unwrap_err(),
            FormulaError::InvalidOptions
        );
    }
    // A formula without a t is the same at any share.
    let no_t = row("x + 1");
    for seed in 0..8 {
        assert_eq!(
            layout_formula(&no_t, seed, &FormulaOptions::default()).unwrap(),
            layout_formula(
                &no_t,
                seed,
                &FormulaOptions {
                    joined_t: 1.,
                    ..Default::default()
                }
            )
            .unwrap()
        );
    }
}

/// Heights of the crossings between non-adjacent segments of a pen path.
fn crossing_heights(path: &[(f64, f64)]) -> Vec<f64> {
    let side = |p: (f64, f64), q: (f64, f64), r: (f64, f64)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    let mut out = Vec::new();
    for i in 0..path.len().saturating_sub(1) {
        for j in i + 2..path.len().saturating_sub(1) {
            let (a, b, c, d) = (path[i], path[i + 1], path[j], path[j + 1]);
            if side(a, b, c) * side(a, b, d) < 0. && side(c, d, a) * side(c, d, b) < 0. {
                out.push(a.1);
            }
        }
    }
    out
}

/// First and last pen samples of symbol `symbol`: for an integral sign,
/// its top hook end and its foot end.
fn ends(gesture: &FormulaGesture, symbol: u32) -> ((f64, f64), (f64, f64)) {
    let mut points = gesture.points.iter().filter(|p| p.letter == symbol);
    let first = points.next().unwrap();
    let last = points.next_back().unwrap();
    ((first.x, first.y), (last.x, last.y))
}

/// Smallest distance between the ink of two symbols.
fn clearance(gesture: &FormulaGesture, a: u32, b: u32) -> f64 {
    let of = |i: u32| -> Vec<(f64, f64)> {
        gesture
            .points
            .iter()
            .filter(|p| p.letter == i)
            .map(|p| (p.x, p.y))
            .collect()
    };
    let (a, b) = (of(a), of(b));
    a.iter()
        .flat_map(|p| {
            b.iter()
                .map(move |q| ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt())
        })
        .fold(f64::MAX, f64::min)
}

#[test]
fn integral_bounds_hug_the_ends_of_the_sign() {
    let h = FORMULA_X_HEIGHT;
    let formula = [scripted("\\int", Some("0"), Some("1")), s("x")];
    for options in pens() {
        for seed in 0..16 {
            let gesture = layout_formula(&formula, seed, &options).unwrap();
            let (hook, foot) = ends(&gesture, 0);
            let (sign, lower, upper) = (
                bounds(&gesture, 0),
                bounds(&gesture, 1),
                bounds(&gesture, 2),
            );
            // The lower bound just below the foot, slightly right of it.
            assert!(
                lower.2 > sign.3 && lower.2 - sign.3 < 0.35 * h,
                "seed {seed}: {lower:?} {sign:?}"
            );
            let lean = options.pen.slant / options.pen.width;
            let foot_x = foot.0 + (lower.2 - foot.1) * lean;
            assert!(
                lower.0 > foot_x - 0.1 * h && lower.0 - foot_x < 0.5 * h,
                "seed {seed}: {lower:?} {foot:?}"
            );
            // The upper bound just above the hook, slightly right of its end.
            assert!(
                upper.3 < sign.2 && sign.2 - upper.3 < 0.35 * h,
                "seed {seed}: {upper:?} {sign:?}"
            );
            let hook_x = hook.0 - (hook.1 - upper.3) * lean;
            let middle = (upper.0 + upper.1) / 2.;
            assert!(
                middle > hook_x - 0.1 * h && middle - hook_x < 0.6 * h,
                "seed {seed}: {upper:?} {hook:?}"
            );
            // Close, but neither touches the sign.
            for bound in [1, 2] {
                let gap = clearance(&gesture, 0, bound);
                assert!(
                    gap > 0.08 * h && gap < 0.6 * h,
                    "seed {seed}: {bound} {gap}"
                );
            }
        }
    }
}

#[test]
fn the_integral_sign_stands_nearly_upright() {
    for options in pens() {
        for seed in 0..16 {
            let gesture = layout_formula_latex("\\int x", seed, &options).unwrap();
            let stroke: Vec<(f64, f64)> = gesture
                .points
                .iter()
                .filter(|p| p.letter == 0)
                .map(|p| (p.x, p.y))
                .collect();
            // The main axis: a least-squares line x = a + b y through the
            // middle of the stroke.
            let middle = &stroke[stroke.len() / 5..stroke.len() * 4 / 5];
            let n = middle.len() as f64;
            let (my, mx) = middle
                .iter()
                .fold((0., 0.), |(a, b), p| (a + p.1 / n, b + p.0 / n));
            let (sxy, syy) = middle.iter().fold((0., 0.), |(a, b), p| {
                (a + (p.0 - mx) * (p.1 - my), b + (p.1 - my).powi(2))
            });
            // y grows downwards: a top leaning right has a negative slope.
            let lean = (-sxy / syy).atan().to_degrees();
            // Nearly upright with an upright pen; a slanted pen keeps its
            // own lean.
            let most = if options.pen.slant == 0. { 10. } else { 18. };
            assert!((4. ..=most).contains(&lean), "seed {seed}: {lean}");
        }
    }
}

#[test]
fn radical_bars_clear_the_superscripts_beneath() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for source in [
            "\\sqrt{x^{2}+1}",
            "\\sqrt{a^{2}+b^{2}}",
            "\\frac{\\sqrt{x^2+1}}{3\\sqrt{x}}",
        ] {
            for seed in 0..16 {
                let gesture = layout_formula_latex(source, seed, &options).unwrap();
                for (root, symbol) in gesture.symbols.iter().enumerate() {
                    if symbol.label != "\\sqrt" {
                        continue;
                    }
                    // Everything under the radical: its radicand and all it holds.
                    let mut inside: Vec<u32> = gesture
                        .edges
                        .iter()
                        .filter(|e| {
                            e.parent == root as u32 && e.relation == FormulaRelation::Inside
                        })
                        .map(|e| e.child)
                        .collect();
                    let mut i = 0;
                    while i < inside.len() {
                        let parent = inside[i];
                        inside.extend(
                            gesture
                                .edges
                                .iter()
                                .filter(|e| e.parent == parent)
                                .map(|e| e.child),
                        );
                        i += 1;
                    }
                    let bar = bounds(&gesture, root as u32).2;
                    for &child in &inside {
                        let top = bounds(&gesture, child).2;
                        assert!(
                            top - bar > 0.2 * h,
                            "{source} seed {seed}: symbol {child} {top} {bar}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_differential_d_stays_close_to_its_variable() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..16 {
            let gesture =
                layout_formula_latex("\\int_0^1x\\,\\mathrm{d}x", seed, &options).unwrap();
            let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
            let d = labels.iter().position(|&l| l == "d").unwrap() as u32;
            let span = |i: u32| {
                let b = bounds(&gesture, i);
                (b.0, b.1)
            };
            let (before, var, dee) = (span(d - 1), span(d + 1), span(d));
            let (gap_before, gap_after) = (dee.0 - before.1, var.0 - dee.1);
            assert!(
                gap_after > 0.05 * h && gap_after < 0.4 * h,
                "seed {seed}: {gap_after}"
            );
            assert!(
                gap_before > gap_after + 0.1 * h,
                "seed {seed}: {gap_before} {gap_after}"
            );
            // d and x are two symbols: no stroke runs from one to the other.
            for pair in gesture.points.windows(2) {
                if pair[0].letter == d && pair[1].letter == d + 1 {
                    assert_eq!(pair[1].pen_down, 0, "seed {seed}");
                }
            }
        }
    }
}

#[test]
fn capitals_are_plain_unless_ornate_is_asked() {
    let plain = FormulaOptions::default();
    assert!(!plain.ornate_capitals);
    let ornate = FormulaOptions {
        ornate_capitals: true,
        ..Default::default()
    };
    let mut differ = 0;
    for c in 'A'..='Z' {
        let row = [s(&c.to_string())];
        let a = layout_formula(&row, 3, &plain).unwrap().points;
        let b = layout_formula(&row, 3, &ornate).unwrap().points;
        differ += (a != b) as usize;
    }
    // Physics letters such as U, R, I and V have ornate forms.
    for c in ["U", "R", "I", "V"] {
        let row = [s(c)];
        assert_ne!(
            layout_formula(&row, 3, &plain).unwrap().points,
            layout_formula(&row, 3, &ornate).unwrap().points,
            "{c}"
        );
    }
    assert!(differ >= 10, "{differ}");
}

/// Horizontal space before and after symbol 1 of a three-symbol row.
fn gaps(gesture: &FormulaGesture) -> (f64, f64) {
    let span = |i: u32| {
        gesture
            .points
            .iter()
            .filter(|p| p.letter == i)
            .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)))
    };
    let (a, b, c) = (span(0), span(1), span(2));
    (b.0 - a.1, c.0 - b.1)
}

#[test]
fn relations_get_more_room_than_operators() {
    let options = FormulaOptions::default();
    let (mut relation, mut operator) = (0., 0.);
    for seed in 0..16 {
        let row = |op: &str| [s("1"), s(op), s("2")];
        let (a, b) = gaps(&layout_formula(&row("="), seed, &options).unwrap());
        let (c, d) = gaps(&layout_formula(&row("+"), seed, &options).unwrap());
        relation += a + b;
        operator += c + d;
    }
    assert!(relation > 1.3 * operator, "{relation} {operator}");
}

#[test]
fn capitals_stand_about_as_tall_as_digits() {
    let options = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    let height = |label: &str| {
        let gesture = layout_formula(&[s(label)], 1, &options).unwrap();
        -gesture.points.iter().map(|p| p.y).fold(f64::MAX, f64::min)
    };
    let digit = height("8");
    for c in 'A'..='Z' {
        let capital = height(&c.to_string());
        assert!(
            capital <= 1.15 * digit && capital >= 0.85 * digit,
            "{c}: {capital} {digit}"
        );
    }
}

#[test]
fn formulas_stand_more_upright_than_running_text() {
    assert!(FormulaOptions::default().pen.slant < CursiveOptions::default().slant);
}

/// The default upright pen and the slanted pen of running text.
fn pens() -> [FormulaOptions; 2] {
    [
        FormulaOptions::default(),
        FormulaOptions {
            pen: CursiveOptions::default(),
            ..Default::default()
        },
    ]
}

#[test]
fn superscripts_sit_just_above_and_right_of_their_base() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for source in ["x^{2}", "n^{2}", "a^{3}", "2^{3}", "A^{2}"] {
            for seed in 0..16 {
                let gesture = layout_formula_latex(source, seed, &options).unwrap();
                let (base, script) = (bounds(&gesture, 0), bounds(&gesture, 1));
                // The exponent starts right of the base's ink.
                assert!(script.0 > base.1, "{source} seed {seed}");
                // Its bottom clears the top of the base without floating off.
                let clear = base.2 - script.3;
                assert!(
                    clear > 0.05 * h && clear < 0.4 * h,
                    "{source} seed {seed}: {clear}"
                );
            }
        }
    }
}

#[test]
fn subscripts_hang_below_the_baseline() {
    let h = FORMULA_X_HEIGHT;
    for seed in 0..16 {
        let gesture = layout_formula_latex("a_{n}", seed, &FormulaOptions::default()).unwrap();
        let (base, script) = (bounds(&gesture, 0), bounds(&gesture, 1));
        assert!(script.3 > base.3 + 0.4 * h, "seed {seed}");
        assert!(script.0 > base.1 + 0.2 * h, "seed {seed}");
    }
}

#[test]
fn fractions_leave_room_around_the_bar() {
    let h = FORMULA_X_HEIGHT;
    for seed in 0..16 {
        let gesture =
            layout_formula_latex("\\frac{a}{b}", seed, &FormulaOptions::default()).unwrap();
        let (bar, top, bottom) = (
            bounds(&gesture, 0),
            bounds(&gesture, 1),
            bounds(&gesture, 2),
        );
        let axis = (bar.2 + bar.3) / 2.;
        assert!(axis - top.3 > 0.4 * h, "seed {seed}");
        assert!(bottom.2 - axis > 0.4 * h, "seed {seed}");
        // The bar runs past the wider of numerator and denominator.
        let wide = (top.1 - top.0).max(bottom.1 - bottom.0);
        assert!(bar.1 - bar.0 > wide + 0.2 * h, "seed {seed}");
    }
}

#[test]
fn neighbouring_symbols_do_not_touch() {
    let h = FORMULA_X_HEIGHT;
    for seed in 0..16 {
        let gesture = layout_formula_latex("a b c", seed, &FormulaOptions::default()).unwrap();
        let (before, after) = gaps(&gesture);
        assert!(
            before > 0.25 * h && after > 0.25 * h,
            "seed {seed}: {before} {after}"
        );
    }
}

#[test]
fn fraction_bars_lie_on_the_equals_midline() {
    let h = FORMULA_X_HEIGHT;
    for seed in 0..16 {
        let gesture =
            layout_formula_latex("y = \\frac{a}{b}", seed, &FormulaOptions::default()).unwrap();
        let label = |i: usize| gesture.symbols[i].label.as_str();
        let equals = (0..gesture.symbols.len())
            .find(|&i| label(i) == "=")
            .unwrap() as u32;
        let bar = (0..gesture.symbols.len())
            .find(|&i| label(i) == "-")
            .unwrap() as u32;
        let (e, b) = (bounds(&gesture, equals), bounds(&gesture, bar));
        let midline = (e.2 + e.3) / 2.;
        let axis = (b.2 + b.3) / 2.;
        assert!(
            (axis - midline).abs() < 0.12 * h,
            "seed {seed}: {axis} {midline}"
        );
    }
}

#[test]
fn numerator_and_denominator_are_centred_on_the_bar() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for source in [
            "\\frac{x^{2}+1}{3}",
            "\\frac{3}{4+2}",
            "\\frac{1}{a+b}",
            "\\frac{a}{b}",
        ] {
            for seed in 0..16 {
                let gesture = layout_formula_latex(source, seed, &options).unwrap();
                let centre = |i: usize| {
                    let b = bounds(&gesture, i as u32);
                    (b.0 + b.1) / 2.
                };
                // Symbol 0 is the bar; the numerator and denominator follow.
                let row_centre = |row: &[usize]| {
                    let spans: Vec<_> = row.iter().map(|&i| bounds(&gesture, i as u32)).collect();
                    let x0 = spans.iter().map(|b| b.0).fold(f64::MAX, f64::min);
                    let x1 = spans.iter().map(|b| b.1).fold(f64::MIN, f64::max);
                    (x0 + x1) / 2.
                };
                let below = gesture
                    .edges
                    .iter()
                    .find(|e| e.parent == 0 && e.relation == FormulaRelation::Below)
                    .unwrap()
                    .child as usize;
                let n = gesture.symbols.len();
                let (top, bottom): (Vec<usize>, Vec<usize>) = (1..n).partition(|&i| i < below);
                // The bar runs past the wider part by about as much on each side.
                let bar = bounds(&gesture, 0);
                let edges = |row: &[usize]| {
                    row.iter()
                        .map(|&i| bounds(&gesture, i as u32))
                        .fold((f64::MAX, f64::MIN), |(a, b), s| (a.min(s.0), b.max(s.1)))
                };
                let (t, b) = (edges(&top), edges(&bottom));
                let wide = if t.1 - t.0 > b.1 - b.0 { t } else { b };
                let (left, right) = (wide.0 - bar.0, bar.1 - wide.1);
                assert!(
                    (left - right).abs() < 0.15 * h,
                    "{source} seed {seed}: {left} {right}"
                );
                for (name, row) in [("numerator", &top), ("denominator", &bottom)] {
                    let off = row_centre(row) - centre(0);
                    assert!(off.abs() < 0.06 * h, "{source} {name} seed {seed}: {off}");
                }
            }
        }
    }
}

/// The ink of symbol `index` as strokes.
fn strokes_of(gesture: &FormulaGesture, index: u32) -> Vec<Vec<(f64, f64)>> {
    let mut out: Vec<Vec<(f64, f64)>> = Vec::new();
    for p in gesture.points.iter().filter(|p| p.letter == index) {
        if p.pen_down == 0 || out.is_empty() {
            out.push(Vec::new());
        }
        out.last_mut().unwrap().push((p.x, p.y));
    }
    out
}

#[test]
fn variant_greek_letters_have_their_own_forms_and_keep_their_class() {
    // The vocabulary v1 is unchanged; the variant forms are extra input.
    assert_eq!(formula_labels().count(), 118);
    let options = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    for (plain, variant) in [
        ("\\phi", "\\varphi"),
        ("\\epsilon", "\\varepsilon"),
        ("\\theta", "\\vartheta"),
        ("\\rho", "\\varrho"),
        ("\\sigma", "\\varsigma"),
        ("\\pi", "\\varpi"),
    ] {
        assert!(formula_forms().any(|l| l == variant), "{variant}");
        assert_eq!(formula_truth(variant), plain);
        let a = layout_formula(&[s(plain)], 3, &options).unwrap();
        let b = layout_formula(&[s(variant)], 3, &options).unwrap();
        assert_ne!(a.points, b.points, "{variant} has its own form");
        // The symbol keeps the v1 label, so the truth stays one class.
        assert_eq!(b.symbols[0].label, plain);
        let latex = formula_latex(&parse_formula_latex(&format!("{variant} x")).unwrap());
        assert_eq!(latex, format!("{plain} x"));
    }
}

#[test]
fn greek_capitals_stand_as_tall_as_digits() {
    let options = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    let height = |label: &str| {
        let gesture = layout_formula(&[s(label)], 3, &options).unwrap();
        let b = bounds(&gesture, 0);
        -b.2
    };
    let digit = height("7");
    for capital in [
        "\\Gamma", "\\Delta", "\\Theta", "\\Lambda", "\\Sigma", "\\Pi", "\\Phi", "\\Psi", "\\Omega",
    ] {
        let h = height(capital);
        assert!(
            (h - digit).abs() < 0.15 * digit,
            "{capital}: {h} vs {digit}"
        );
    }
    // A capital and its lowercase letter differ.
    for (lower, upper) in [
        ("\\gamma", "\\Gamma"),
        ("\\lambda", "\\Lambda"),
        ("\\psi", "\\Psi"),
        ("\\phi", "\\Phi"),
    ] {
        let a = layout_formula(&[s(lower)], 3, &options).unwrap();
        let b = layout_formula(&[s(upper)], 3, &options).unwrap();
        assert_ne!(a.points, b.points, "{lower} {upper}");
    }
}

/// Signed area of a stroke on the page (y down): positive is clockwise.
fn turning(stroke: &[(f64, f64)]) -> f64 {
    stroke
        .iter()
        .zip(stroke.iter().cycle().skip(1))
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum::<f64>()
        / 2.
}

#[test]
fn sigma_turns_clockwise_by_default_and_sometimes_anticlockwise() {
    let default = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    let gesture = layout_formula(&[s("\\sigma")], 0, &default).unwrap();
    assert!(turning(&strokes_of(&gesture, 0)[0]) > 0., "clockwise bowl");
    let seeded = FormulaOptions::default();
    let clockwise = (0..200)
        .filter(|&seed| {
            let gesture = layout_formula(&[s("\\sigma")], seed, &seeded).unwrap();
            turning(&strokes_of(&gesture, 0)[0]) > 0.
        })
        .count();
    // The usual form is the more likely, the other still appears.
    assert!((120..190).contains(&clockwise), "{clockwise} of 200");
}

#[test]
fn round_digits_and_the_closed_phi_turn_anticlockwise() {
    let options = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    // ϕ: the stem, then the bowl anticlockwise.
    let gesture = layout_formula(&[s("\\phi")], 0, &options).unwrap();
    let strokes = strokes_of(&gesture, 0);
    assert_eq!(strokes.len(), 2);
    assert!(turning(&strokes[1]) < 0.);
    for label in ["\\theta", "\\Theta", "\\Phi"] {
        let gesture = layout_formula(&[s(label)], 0, &options).unwrap();
        let bowl = strokes_of(&gesture, 0)
            .into_iter()
            .max_by(|a, b| turning(a).abs().total_cmp(&turning(b).abs()))
            .unwrap();
        assert!(turning(&bowl) < 0., "{label}");
    }
}

#[test]
fn the_integral_sign_spans_its_integrand() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..8 {
            // One line of letters: as tall as a fraction of two digits, as
            // handwritten on ruled paper (about five x-heights).
            let gesture = layout_formula_latex("\\int x\\,dx", seed, &options).unwrap();
            let b = bounds(&gesture, 0);
            let height = (b.3 - b.2) / h;
            assert!((4.2..5.3).contains(&height), "seed {seed}: {height}");
            assert!(b.2 < bounds(&gesture, 2).2 - 0.3 * h, "seed {seed}");
            // A fraction: from over its numerator to under its denominator.
            let gesture =
                layout_formula_latex("\\int\\frac{1}{1+x^{2}}\\,dx", seed, &options).unwrap();
            let sign = bounds(&gesture, 0);
            let all = (1..gesture.symbols.len() as u32).map(|i| bounds(&gesture, i));
            let (top, bottom) =
                all.fold((f64::MAX, f64::MIN), |(t, b), s| (t.min(s.2), b.max(s.3)));
            assert!(
                sign.2 < top && sign.3 > bottom,
                "seed {seed}: {sign:?} {top} {bottom}"
            );
            assert!((sign.3 - sign.2) < (bottom - top) + 2. * h, "seed {seed}");
            // At least as tall as a fraction beside it.
            let gesture = layout_formula_latex(
                "\\frac{1}{T}\\int_{0}^{T}\\cos(\\omega t)dt=0",
                seed,
                &options,
            )
            .unwrap();
            let fraction: Vec<_> = (0..3).map(|i| bounds(&gesture, i)).collect();
            let sign = bounds(&gesture, 3);
            assert_eq!(gesture.symbols[3].label, "\\int");
            let (top, bottom) = fraction
                .iter()
                .fold((f64::MAX, f64::MIN), |(t, b), s| (t.min(s.2), b.max(s.3)));
            assert!(
                sign.2 < top && sign.3 > bottom,
                "seed {seed}: {sign:?} {top} {bottom}"
            );
        }
    }
}

/// Bounds of the symbols with `label`, in reading order.
fn all_of(gesture: &FormulaGesture, label: &str) -> Vec<(f64, f64, f64, f64)> {
    (0..gesture.symbols.len() as u32)
        .filter(|&i| gesture.symbols[i as usize].label == label)
        .map(|i| bounds(gesture, i))
        .collect()
}

#[test]
fn a_function_name_is_spaced_from_its_argument() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..12 {
            for (latex, name) in [
                ("\\cos t", "\\cos"),
                ("\\sin x", "\\sin"),
                ("\\ln x", "\\ln"),
                ("\\cos^{2}x", "\\cos"),
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let word = all_of(&gesture, name)[0];
                let arg = bounds(&gesture, gesture.symbols.len() as u32 - 1);
                let script = gesture.symbols.len() == 3;
                let left = if script {
                    bounds(&gesture, 1).1
                } else {
                    word.1
                };
                assert!(
                    arg.0 - left > 0.75 * h,
                    "{latex} seed {seed}: {}",
                    arg.0 - left
                );
            }
            // None before a bracket.
            let gesture = layout_formula_latex("\\cos(t)", seed, &options).unwrap();
            let gap = bounds(&gesture, 1).0 - bounds(&gesture, 0).1;
            assert!(gap < 0.75 * h, "seed {seed}: {gap}");
            // After a digit, before the name.
            let gesture = layout_formula_latex("2\\sin x", seed, &options).unwrap();
            let gap = bounds(&gesture, 1).0 - bounds(&gesture, 0).1;
            assert!(gap > 0.75 * h, "seed {seed}: {gap}");
        }
    }
}

#[test]
fn a_differential_is_spaced_however_it_is_spelled() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..12 {
            for latex in [
                "\\int_{0}^{\\frac{\\pi}{2}}\\cos tdt=1",
                "\\int_{0}^{1}t\\,dt",
                "\\int_{0}^{1}t\\,\\mathrm{d}t",
                "\\int_{0}^{1}t\\, dt",
                "\\int t dt+C",
                "\\int dt\\,t",
                "\\iint f\\,dx\\,dy",
                "\\int f(\\theta)d\\theta",
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
                for d in (0..labels.len()).filter(|&i| labels[i] == "d") {
                    let d = d as u32;
                    let (dee, var) = (bounds(&gesture, d), bounds(&gesture, d + 1));
                    let after = var.0 - dee.1;
                    assert!(after < 0.4 * h, "{latex} seed {seed}: {after}");
                    // The ink just before d, whatever symbol it is.
                    let before = (0..gesture.symbols.len() as u32)
                        .filter(|&i| i != d && bounds(&gesture, i).1 < dee.0 + 0.05 * h)
                        .map(|i| dee.0 - bounds(&gesture, i).1)
                        .fold(f64::MAX, f64::min);
                    assert!(
                        before > after + 0.5 * h,
                        "{latex} seed {seed}: {before} {after}"
                    );
                }
            }
            // A d that is a letter keeps the usual gap.
            for latex in [
                "a+d",
                "dt",
                "\\frac{dy}{dx}",
                "\\frac{\\mathrm{d}f}{\\mathrm{d}x}",
                "\\int d",
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
                for d in (0..labels.len() - 1).filter(|&i| labels[i] == "d") {
                    let (dee, next) = (bounds(&gesture, d as u32), bounds(&gesture, d as u32 + 1));
                    assert!(next.0 - dee.1 > 0.3 * h, "{latex} seed {seed}");
                }
            }
        }
    }
}

#[test]
fn fractions_in_bounds_and_limits_are_smaller() {
    for options in pens() {
        for seed in 0..8 {
            for latex in [
                "\\int_{0}^{\\frac{\\pi}{2}}\\cos t\\,dt",
                "\\lim_{x\\to\\frac{\\pi}{2}}\\cos x",
                "\\sum_{k=0}^{\\frac{n}{2}}k",
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let height = |b: (f64, f64, f64, f64)| b.3 - b.2;
                // The 2 of the fraction against a digit of a plain script.
                let two = height(*all_of(&gesture, "2").last().unwrap());
                let plain = layout_formula_latex("x^{2}", seed, &options).unwrap();
                let script = height(bounds(&plain, 1));
                assert!(two < 0.9 * script, "{latex} seed {seed}: {two} {script}");
            }
        }
    }
}

#[test]
fn the_integrand_starts_after_both_bounds_and_d_has_room_before_it() {
    let h = FORMULA_X_HEIGHT;
    for latex in [
        "\\int_0^{\\infty}\\!x^2\\,\\mathrm{d}x",
        "\\int_0^{\\infty}x^2\\,\\mathrm{d}x",
    ] {
        for options in pens() {
            for seed in 0..16 {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
                let at = |l: &str| labels.iter().position(|&x| x == l).unwrap() as u32;
                let (infinity, lower) = (at("\\infty"), at("0"));
                let x = labels.iter().position(|&l| l == "x").unwrap() as u32;
                let integrand = bounds(&gesture, x);
                // No column shared with either bound, as written.
                for bound in [infinity, lower] {
                    let b = bounds(&gesture, bound);
                    assert!(integrand.0 > b.1, "{latex} seed {seed}: bound {bound}");
                }
                // x² … d x: a clear space before d, a small one after.
                let d = at("d");
                let exponent = bounds(&gesture, d - 1);
                let base = bounds(&gesture, d - 2);
                let dee = bounds(&gesture, d);
                let var = bounds(&gesture, d + 1);
                let before = dee.0 - exponent.1.max(base.1);
                let after = var.0 - dee.1;
                assert!(before > 0.5 * h, "{latex} seed {seed}: {before}");
                assert!(
                    before > after + 0.3 * h,
                    "{latex} seed {seed}: {before} {after}"
                );
            }
        }
    }
}

#[test]
fn primes_sit_at_the_top_right_of_their_base() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..12 {
            for latex in [
                "f'(x)",
                "f^{\\prime}\\left(x\\right)",
                "f''(x)",
                "y'",
                "x'+1",
                "(f\\circ g)'",
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
                let primes: Vec<u32> = (0..labels.len() as u32)
                    .filter(|&i| labels[i as usize] == "'")
                    .collect();
                assert!(!primes.is_empty(), "{latex}");
                let first = primes[0];
                // The base: the symbol written just before the first prime
                // in reading order, or the closing bracket.
                let base = bounds(&gesture, first - 1);
                for &p in &primes {
                    let prime = bounds(&gesture, p);
                    let length = (prime.1 - prime.0).hypot(prime.3 - prime.2) / h;
                    assert!(
                        (0.55..0.9).contains(&length),
                        "{latex} seed {seed}: length {length}"
                    );
                    // Level with the top of a tall base, at superscript height
                    // over a short one, never floating above the base.
                    let top = prime.2;
                    let expected = (base.2 + 0.1 * h).min(-1.6 * h);
                    assert!(
                        (top - expected).abs() < 0.25 * h,
                        "{latex} seed {seed}: top {top} {expected}"
                    );
                    assert!(
                        prime.3 < -0.6 * h,
                        "{latex} seed {seed}: above the x-height"
                    );
                }
                // Close to the base's ink, not detached.
                let prime = bounds(&gesture, first);
                let gap = prime.0 - base.1;
                assert!(
                    gap > -0.15 * h && gap < 0.45 * h,
                    "{latex} seed {seed}: gap {gap}"
                );
                // What follows clears the last prime.
                let last = *primes.last().unwrap();
                if let Some(next) =
                    (last + 1..labels.len() as u32).find(|&i| bounds(&gesture, i).0 > base.0)
                {
                    let after = bounds(&gesture, next).0 - bounds(&gesture, last).1;
                    assert!(after > 0.15 * h, "{latex} seed {seed}: after {after}");
                }
                // f'': two strokes with a small gap.
                if primes.len() == 2 {
                    let (a, b) = (bounds(&gesture, primes[0]), bounds(&gesture, primes[1]));
                    let gap = b.0 - a.1;
                    assert!(gap > 0. && gap < 0.4 * h, "{latex} seed {seed}: {gap}");
                }
            }
        }
    }
}

#[test]
fn double_and_triple_primes_are_written_as_primes() {
    // The editor's ″ key: `^{\doubleprime}`, `^\doubleprime` or ″ itself.
    for (alias, primes) in [
        ("f^{\\doubleprime}(x)", "f^{\\prime\\prime}(x)"),
        ("f^\\doubleprime (x)", "f^{\\prime\\prime}(x)"),
        ("f_\\doubleprime", "f_{\\prime\\prime}"),
        ("f\u{2033}(x)", "f''(x)"),
        ("y\\doubleprime", "y''"),
        ("f^\u{2033}", "f^{\\prime\\prime}"),
        ("f\u{2034}", "f'''"),
    ] {
        let read = parse_formula_latex(alias).unwrap();
        assert_eq!(read, parse_formula_latex(primes).unwrap(), "{alias}");
        for options in pens() {
            for seed in 0..4 {
                let a = layout_formula_latex(alias, seed, &options).unwrap();
                let b = layout_formula_latex(primes, seed, &options).unwrap();
                assert_eq!(format!("{a:?}"), format!("{b:?}"), "{alias} seed {seed}");
            }
        }
    }
    assert_eq!(
        formula_latex(&parse_formula_latex("f^{\\doubleprime}").unwrap()),
        "f ^ { ' ' }"
    );
    assert_eq!(
        formula_latex(&parse_formula_latex("y\\doubleprime").unwrap()),
        "y ' '"
    );
    // Three primes, the editor's way: three strokes.
    for options in pens() {
        let gesture = layout_formula_latex("f^{\\prime\\prime\\prime}(x)", 3, &options).unwrap();
        let primes: Vec<u32> = (0..gesture.symbols.len() as u32)
            .filter(|&i| gesture.symbols[i as usize].label == "'")
            .collect();
        assert_eq!(primes.len(), 3);
        for p in primes {
            assert_eq!(strokes_of(&gesture, p).len(), 1);
        }
    }
}

#[test]
fn vector_arrows_are_written_after_their_letters_and_clear_them() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..12 {
            for latex in [
                "\\vec{u}",
                "\\vec{k}",
                "\\vec{F}",
                "\\overrightarrow{AB}",
                "\\overleftarrow{AB}",
                "\\vec{e}_x",
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let arrow = gesture
                    .symbols
                    .iter()
                    .position(|s| is_mark(&s.label))
                    .unwrap() as u32;
                // The group is below the arrow in the label graph.
                assert!(gesture.edges.iter().any(|e| e.parent == arrow
                    && e.child == arrow + 1
                    && e.relation == FormulaRelation::Below));
                let body: Vec<u32> = gesture
                    .edges
                    .iter()
                    .filter(|e| e.relation != FormulaRelation::Sub)
                    .flat_map(|e| [e.parent, e.child])
                    .filter(|&i| i != arrow)
                    .collect();
                let first_arrow = gesture
                    .points
                    .iter()
                    .position(|p| p.letter == arrow)
                    .unwrap();
                // Every point of the letters comes before the arrow.
                for &b in &body {
                    let last = gesture.points.iter().rposition(|p| p.letter == b).unwrap();
                    assert!(last < first_arrow, "{latex} seed {seed}");
                }
                let mark = bounds(&gesture, arrow);
                let letters = body
                    .iter()
                    .map(|&b| bounds(&gesture, b))
                    .fold((f64::MAX, f64::MIN, f64::MAX, f64::MIN), |a, b| {
                        (a.0.min(b.0), a.1.max(b.1), a.2.min(b.2), a.3.max(b.3))
                    });
                // Above the tallest letter, ascenders and capitals included.
                assert!(
                    letters.2 - mark.3 > 0.12 * h,
                    "{latex} seed {seed}: {}",
                    letters.2 - mark.3
                );
                assert!(letters.2 - mark.3 < 0.6 * h, "{latex} seed {seed}");
                // A long arrow spans its group; a short one is centred on it.
                let middle = |b: (f64, f64, f64, f64)| (b.0 + b.1) / 2.;
                if latex.contains("over") {
                    assert!(
                        mark.0 < letters.0 + 0.2 * h && mark.1 > letters.1 - 0.1 * h,
                        "{latex} seed {seed}"
                    );
                } else {
                    assert!(
                        (middle(mark) - middle(letters)).abs() < 0.3 * h,
                        "{latex} seed {seed}"
                    );
                }
                let strokes = strokes_of(&gesture, arrow);
                assert_eq!(strokes.len(), 2, "{latex}: shaft and head");
                let (start, end) = (strokes[0][0], *strokes[0].last().unwrap());
                if latex.contains("overleftarrow") {
                    assert!(end.0 < start.0);
                } else {
                    assert!(end.0 > start.0, "{latex}: left to right");
                }
            }
        }
    }
}

fn is_mark(label: &str) -> bool {
    matches!(
        label,
        "\\vec" | "\\overrightarrow" | "\\overleftarrow" | "\\overline" | "\\underline"
    )
}

#[test]
fn the_arrow_head_is_its_own_stroke_by_default() {
    let options = FormulaOptions {
        ductus: Ductus::Default,
        ..Default::default()
    };
    let gesture = layout_formula_latex("\\vec{u}", 0, &options).unwrap();
    assert_eq!(gesture.symbols[0].variant, 0);
    let strokes = strokes_of(&gesture, 0);
    // The shaft alone, then both barbs in one stroke through the tip.
    assert!(strokes[0]
        .iter()
        .all(|p| (p.1 - strokes[0][0].1).abs() < 0.05));
    let tip = *strokes[0].last().unwrap();
    assert!(strokes[1]
        .iter()
        .any(|p| (p.0 - tip.0).hypot(p.1 - tip.1) < 0.01));
    // The seed sometimes joins the upper barb to the shaft.
    let joined = (0..40)
        .filter(|&seed| {
            layout_formula_latex("\\vec{u}", seed, &FormulaOptions::default())
                .unwrap()
                .symbols[0]
                .variant
                == 1
        })
        .count();
    assert!((8..32).contains(&joined), "{joined}");
}

#[test]
fn vector_notation_reads_and_keeps_the_v1_vocabulary() {
    assert_eq!(formula_labels().count(), 118);
    let labels = |latex: &str| -> Vec<String> {
        layout_formula_latex(latex, 1, &FormulaOptions::default())
            .unwrap()
            .symbols
            .into_iter()
            .map(|s| s.label)
            .collect()
    };
    for mark in [
        "\\vec",
        "\\overrightarrow",
        "\\wedge",
        "\\perp",
        "\\lVert",
        "\\ast",
        ";",
        ":",
    ] {
        assert!(formula_forms().any(|l| l == mark), "{mark}");
        assert!(!formula_labels().any(|l| l == mark), "{mark} is not in v1");
        assert_eq!(formula_truth(mark), mark);
    }
    assert_eq!(
        labels("\\left\\Vert\\vec{u}\\right\\Vert"),
        ["\\lVert", "\\vec", "u", "\\rVert"]
    );
    assert_eq!(labels("\\|x\\|"), ["\\lVert", "x", "\\rVert"]);
    assert_eq!(
        labels("\\vec{i}+\\vec{j}"),
        ["\\vec", "\\imath", "+", "\\vec", "\\jmath"]
    );
    // A colon is not a division sign, an asterisk not a times sign.
    assert_eq!(labels("a:b"), ["a", ":", "b"]);
    assert_eq!(labels("2*3"), ["2", "\\ast", "3"]);
    assert_eq!(labels("[0;1]"), ["[", "0", ";", "1", "]"]);
    assert_eq!(labels("(x\\,;y)"), ["(", "x", ";", "y", ")"]);
    assert_eq!(labels("\\mathrm{abs}(x)"), ["|", "x", "|"]);
    assert!(layout_formula_latex("\\mathrm{abs}x", 1, &FormulaOptions::default()).is_err());
    assert_eq!(
        formula_latex(&parse_formula_latex("\\vec{e}_x").unwrap()),
        "\\vec { e } _ { x }"
    );
}

#[test]
fn logic_sets_and_calculus_read_and_keep_the_v1_vocabulary() {
    let labels = |latex: &str| -> Vec<String> {
        layout_formula_latex(latex, 1, &FormulaOptions::default())
            .unwrap()
            .symbols
            .into_iter()
            .map(|s| s.label)
            .collect()
    };
    for form in [
        "\\Rightarrow",
        "\\Leftarrow",
        "\\Leftrightarrow",
        "\\leftarrow",
        "\\leftrightarrow",
        "\\mapsto",
        "\\exists",
        "\\nexists",
        "\\forall",
        "\\neg",
        "\\in",
        "\\notin",
        "\\ni",
        "\\notni",
        "\\cup",
        "\\cap",
        "\\vee",
        "\\subset",
        "\\supset",
        "\\subseteq",
        "\\supseteq",
        "\\complement",
        "\\emptyset",
        "\\partial",
        "\\iint",
        "\\iiint",
        "\\arcsin",
        "\\arccos",
        "\\arctan",
        "\\sinh",
        "\\cosh",
        "\\tanh",
        "\\cot",
    ] {
        assert!(formula_forms().any(|l| l == form), "{form}");
        assert!(!formula_labels().any(|l| l == form), "{form} is not in v1");
        assert_eq!(formula_truth(form), form);
        for options in pens() {
            for seed in 0..4 {
                let gesture = layout_formula_latex(&format!("a{form} b"), seed, &options)
                    .unwrap_or_else(|e| panic!("{form}: {e:?}"));
                check_strokes(&gesture);
            }
        }
    }
    // Synonyms and characters read as the one form.
    for (source, form) in [
        ("p\\implies q", "\\Rightarrow"),
        ("p⇒q", "\\Rightarrow"),
        ("p\\iff q", "\\Leftrightarrow"),
        ("p\\impliedby q", "\\Leftarrow"),
        ("x\\gets y", "\\leftarrow"),
        ("p\\lor q", "\\vee"),
        ("p∨q", "\\vee"),
        ("x\\not\\in A", "\\notin"),
        ("x∉A", "\\notin"),
        ("A\\owns x", "\\ni"),
        ("A\\not\\ni x", "\\notni"),
        ("A∪B", "\\cup"),
        ("A⊆B", "\\subseteq"),
    ] {
        assert_eq!(labels(source)[1], form, "{source}");
    }
    assert_eq!(labels("\\not\\exists x"), ["\\nexists", "x"]);
    assert_eq!(labels("\\lnot p"), ["\\neg", "p"]);
    assert_eq!(labels("\\varnothing"), ["\\emptyset"]);
    assert_eq!(labels("x\\not=y"), ["x", "\\neq", "y"]);
    assert!(parse_formula_latex("a\\not\\equiv b").is_err());
}

#[test]
fn the_editor_spellings_read_as_the_recogniser_reads_them() {
    let labels = |latex: &str| -> Vec<String> {
        layout_formula_latex(latex, 1, &FormulaOptions::default())
            .unwrap()
            .symbols
            .into_iter()
            .map(|s| s.label)
            .collect()
    };
    // Greek capitals drawn like Latin ones are Latin capitals.
    assert_eq!(
        labels("\\char\"0391+\\char\"03A1+\\char913"),
        ["A", "+", "P", "+", "A"]
    );
    assert_eq!(labels("\\Kappa\\Alpha\\Rho\\Chi"), ["K", "A", "P", "X"]);
    assert_eq!(labels("ΚΑ"), ["K", "A"]);
    // The others are their letters, by command, character or code.
    assert_eq!(labels("\\char\"03B1"), ["\\alpha"]);
    assert_eq!(labels("\\char\"03A9"), ["\\Omega"]);
    assert_eq!(labels("αβΓ"), ["\\alpha", "\\beta", "\\Gamma"]);
    // ε and φ are the variant forms, labelled as their v1 letters.
    assert_eq!(labels("εφ"), ["\\epsilon", "\\phi"]);
    // ο is an o, written round and on its own.
    assert_eq!(labels("\\omicron"), ["o"]);
    assert_eq!(formula_truth("\\omicron"), "o");
    // Ɛ, the editor's Latin capital open E.
    assert_eq!(labels("\\char\"0190"), ["Ɛ"]);
    assert!(!formula_labels().any(|l| l == "Ɛ"));
    assert_eq!(formula_latex(&parse_formula_latex("Ɛ").unwrap()), "Ɛ");
    assert!(parse_formula_latex("\\char\"2603").is_err());
}

#[test]
fn set_relations_stand_taller_than_letters() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for form in ["\\in", "\\subset", "\\cup", "\\cap"] {
            let gesture = layout_formula_latex(&format!("u{form} u"), 2, &options).unwrap();
            let letter = bounds(&gesture, 0);
            let symbol = bounds(&gesture, 1);
            assert!(
                symbol.3 - symbol.2 > 1.1 * (letter.3 - letter.2),
                "{form}: {:?} {:?}",
                symbol,
                letter
            );
            assert!(symbol.2 < -1.05 * h, "{form} rises above the x-height");
        }
    }
}

#[test]
fn double_integrals_take_their_bounds_after_the_last_sign() {
    for options in pens() {
        for seed in 0..6 {
            let gesture = layout_formula_latex("\\iint_D f\\,dx\\,dy", seed, &options).unwrap();
            let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
            assert_eq!(labels[..3], ["\\iint", "D", "f"]);
            let sign = bounds(&gesture, 0);
            let bound = bounds(&gesture, 1);
            // Under the second sign, right of the first one's foot.
            assert!(
                bound.0 > sign.0 + 0.3 * (sign.1 - sign.0),
                "seed {seed}: {bound:?} {sign:?}"
            );
            assert!(bound.2 > 0., "seed {seed}");
            // The integrand starts after the bound.
            assert!(bounds(&gesture, 2).0 > bound.1, "seed {seed}");
            // A d before its variable.
            let d = labels.iter().position(|&l| l == "d").unwrap();
            assert_eq!(labels[d + 1], "x");
        }
    }
}

#[test]
fn limits_go_under_lim() {
    for options in pens() {
        let gesture = layout_formula_latex("\\lim_{x\\to\\infty}f(x)", 3, &options).unwrap();
        let lim = bounds(&gesture, 0);
        let x = bounds(&gesture, 1);
        assert!(x.2 > lim.3 - 0.2 * FORMULA_X_HEIGHT, "below lim");
        assert!(x.0 > lim.0 - 0.5 * FORMULA_X_HEIGHT && x.0 < lim.1);
    }
}

#[test]
fn the_rest_of_the_greek_alphabet_is_written() {
    let h = FORMULA_X_HEIGHT;
    for form in [
        "\\zeta",
        "\\eta",
        "\\iota",
        "\\kappa",
        "\\varkappa",
        "\\nu",
        "\\xi",
        "\\upsilon",
        "\\chi",
        "\\Xi",
        "\\Upsilon",
    ] {
        assert!(formula_forms().any(|l| l == form), "{form}");
        assert!(!formula_labels().any(|l| l == form), "{form} is not in v1");
        assert_eq!(formula_truth(form), form);
        for options in pens() {
            for seed in 0..4 {
                let gesture = layout_formula_latex(&format!("a{form}"), seed, &options).unwrap();
                check_strokes(&gesture);
                assert_eq!(gesture.symbols[1].label, form);
            }
        }
    }
    let options = FormulaOptions::default();
    let gesture = layout_formula_latex("\\zeta\\xi\\chi\\Xi", 1, &options).unwrap();
    // ζ and ξ rise to the ascender and sink below the line, χ sinks.
    for i in 0..2 {
        let b = bounds(&gesture, i);
        assert!(b.2 < -1.5 * h && b.3 > 0.3 * h, "{i}: {b:?}");
    }
    assert!(bounds(&gesture, 2).3 > 0.3 * h);
    // Ξ stands as tall as a capital, on the line.
    let xi = bounds(&gesture, 3);
    assert!(
        (xi.2 + 1.7 * h).abs() < 0.2 * h && xi.3.abs() < 0.1 * h,
        "{xi:?}"
    );
    let labels: Vec<String> = layout_formula_latex("\\varUpsilon", 1, &options)
        .unwrap()
        .symbols
        .into_iter()
        .map(|s| s.label)
        .collect();
    assert_eq!(labels, ["\\Upsilon"]);
}

#[test]
fn column_vectors_stack_their_rows_inside_stretched_parentheses() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..6 {
            for (latex, count) in [
                ("\\begin{pmatrix}1\\\\2\\end{pmatrix}", 2usize),
                ("\\begin{pmatrix}x\\\\y\\\\z\\end{pmatrix}", 3),
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                check_strokes(&gesture);
                let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
                assert_eq!(labels.first(), Some(&"("));
                assert_eq!(labels.last(), Some(&")"));
                assert_eq!(labels.len(), count + 2);
                let open = bounds(&gesture, 0);
                let close = bounds(&gesture, count as u32 + 1);
                let cells: Vec<_> = (1..=count as u32).map(|i| bounds(&gesture, i)).collect();
                for pair in cells.windows(2) {
                    // Each row below the one before, clear of it.
                    assert!(pair[1].2 > pair[0].3, "{latex} seed {seed}");
                }
                for cell in &cells {
                    // Inside the brackets, which reach past the first and
                    // last rows.
                    assert!(cell.0 > open.1 && cell.1 < close.0, "{latex} seed {seed}");
                }
                assert!(open.2 < cells[0].2 && open.3 > cells[count - 1].3);
                // Centred on the maths axis.
                let middle = (open.2 + open.3) / 2.;
                assert!((middle + 0.5 * h).abs() < 0.3 * h, "{latex}: {middle}");
                // Rows go below each other in the label graph.
                assert!(gesture.edges.iter().any(|e| e.parent == 1
                    && e.child == 2
                    && e.relation == FormulaRelation::Below));
            }
        }
    }
}

/// The x of a stroke where it crosses height `y`, between two samples.
fn x_at(arm: &[(f64, f64)], y: f64) -> f64 {
    arm.windows(2)
        .find(|w| (w[0].1 - y) * (w[1].1 - y) <= 0. && w[0].1 != w[1].1)
        .map(|w| w[0].0 + (y - w[0].1) / (w[1].1 - w[0].1) * (w[1].0 - w[0].0))
        .expect("the arm crosses this height")
}

#[test]
fn a_system_brace_stays_narrow_upright_and_symmetric_in_every_hand() {
    let systems = [
        "\\{ \\begin{matrix} x+y=1 \\\\ x-y=2 \\end{matrix} \\}",
        "\\{ \\begin{matrix} x+y=1 \\\\ x-y=2 \\\\ 2x+y=3 \\end{matrix} \\}",
    ];
    for hand in FrenchHand::ALL {
        let options = FormulaOptions {
            pen: hand.pen(),
            hand,
            ..Default::default()
        };
        for latex in systems {
            for seed in 0..4 {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                let last = gesture.symbols.len() as u32 - 1;
                for (symbol, sign) in [(0, 1.), (last, -1.)] {
                    let case = format!("{} {latex} seed {seed} symbol {symbol}", hand.name());
                    // The closing brace mirrored: both open to the right.
                    let stroke: Vec<(f64, f64)> = gesture
                        .points
                        .iter()
                        .filter(|p| p.letter == symbol)
                        .map(|p| (sign * p.x, p.y))
                        .collect();
                    assert_eq!(
                        gesture
                            .points
                            .iter()
                            .filter(|p| p.letter == symbol && p.pen_down == 0)
                            .count(),
                        1,
                        "{case}"
                    );
                    let (left, right, top, bottom) = stroke.iter().fold(
                        (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
                        |(l, r, t, b), &(x, y)| (l.min(x), r.max(x), t.min(y), b.max(y)),
                    );
                    let (w, h) = (right - left, bottom - top);
                    let norm = |&(x, y): &(f64, f64)| ((x - left) / w, (y - top) / h);
                    // A narrow body.
                    assert!((0.1..=0.2).contains(&(w / h)), "{case}: {}", w / h);
                    // Both ends on the right, at the top and the bottom.
                    for end in [stroke[0], stroke[stroke.len() - 1]] {
                        assert!(norm(&end).0 > 0.9, "{case}");
                    }
                    assert!(norm(&stroke[0]).1 < 0.02 && norm(&stroke[stroke.len() - 1]).1 > 0.98);
                    // A sharp cusp pointing left at mid height: the stroke
                    // reaches the left edge only there.
                    let (at, tip) = stroke
                        .iter()
                        .enumerate()
                        .min_by(|a, b| a.1 .0.total_cmp(&b.1 .0))
                        .unwrap();
                    assert!((norm(tip).1 - 0.5).abs() < 0.03, "{case}");
                    for p in &stroke {
                        let (x, y) = norm(p);
                        assert!((0.4..=0.6).contains(&y) || x >= 0.25, "{case}: {x} {y}");
                    }
                    // Upper and lower arms mirror each other about the cusp,
                    // with no lean of the whole brace.
                    let (upper, lower) = stroke.split_at(at + 1);
                    let middle = tip.1;
                    for f in [0.02, 0.1, 0.2, 0.3, 0.4, 0.45] {
                        let up = x_at(upper, middle - f * (middle - top));
                        let down = x_at(lower, middle + f * (bottom - middle));
                        assert!((up - down).abs() < 0.03 * w, "{case} at {f}: {up} {down}");
                    }
                }
            }
        }
    }
}

#[test]
fn matrices_read_and_write_back() {
    for (source, canonical) in [
        (
            "\\begin{pmatrix}1\\\\2\\end{pmatrix}",
            "( \\begin{matrix} 1 \\\\ 2 \\end{matrix} )",
        ),
        (
            "\\begin{bmatrix}a&b\\\\c&d\\\\\\end{bmatrix}",
            "[ \\begin{matrix} a & b \\\\ c & d \\end{matrix} ]",
        ),
        (
            "\\begin{vmatrix}a&b\\\\c&d\\end{vmatrix}",
            "| \\begin{matrix} a & b \\\\ c & d \\end{matrix} |",
        ),
    ] {
        let read = formula_latex(&parse_formula_latex(source).unwrap());
        assert_eq!(read, canonical);
        assert_eq!(
            formula_latex(&parse_formula_latex(&read).unwrap()),
            canonical
        );
    }
    assert!(parse_formula_latex("\\begin{cases}1\\end{cases}").is_err());
    assert!(parse_formula_latex("\\begin{pmatrix}1\\end{bmatrix}").is_err());
    assert!(layout_formula_latex(
        "\\begin{pmatrix}&\\\\&\\end{pmatrix}",
        1,
        &FormulaOptions::default()
    )
    .is_err());
    // Alignment marks outside a matrix write nothing.
    assert_eq!(
        formula_latex(&parse_formula_latex("a&=b").unwrap()),
        "a = b"
    );
}

#[test]
fn number_sets_marks_and_negations_read_and_keep_the_v1_vocabulary() {
    let labels = |latex: &str| -> Vec<String> {
        layout_formula_latex(latex, 1, &FormulaOptions::default())
            .unwrap()
            .symbols
            .into_iter()
            .map(|s| s.label)
            .collect()
    };
    for form in [
        "\\mathbb{N}",
        "\\mathbb{Z}",
        "\\mathbb{D}",
        "\\mathbb{Q}",
        "\\mathbb{R}",
        "\\mathbb{C}",
        "\\setminus",
        "\\Colon",
        "\\nabla",
        "\\oint",
        "\\sec",
        "\\csc",
        "\\nsubset",
        "\\nsubseteq",
        "\\nsupset",
        "\\nsupseteq",
        "\\nless",
        "\\ngtr",
        "\\nleq",
        "\\ngeq",
        "\\napprox",
        "\\nRightarrow",
        "\\nLeftrightarrow",
    ] {
        assert!(formula_forms().any(|l| l == form), "{form}");
        assert!(!formula_labels().any(|l| l == form), "{form} is not in v1");
        for options in pens() {
            for seed in 0..3 {
                let gesture = layout_formula_latex(&format!("a{form} b"), seed, &options)
                    .unwrap_or_else(|e| panic!("{form}: {e:?}"));
                check_strokes(&gesture);
            }
        }
    }
    // The number sets: \mathbb, its characters, and back.
    assert_eq!(labels("x\\in\\mathbb{R}")[2], "\\mathbb{R}");
    assert_eq!(labels("\\mathbb N")[0], "\\mathbb{N}");
    assert_eq!(labels("ℤ")[0], "\\mathbb{Z}");
    assert_eq!(
        formula_latex(&parse_formula_latex("\\mathbb{Q}").unwrap()),
        "\\mathbb{Q}"
    );
    // A \mathbb letter without a number set is the plain capital.
    assert_eq!(labels("\\mathbb{E}"), ["E"]);
    // ℝ is the letter and one more stroke, as tall as a capital.
    for options in pens() {
        let gesture = layout_formula_latex("\\mathbb{R}R", 1, &options).unwrap();
        let (bb, r) = (bounds(&gesture, 0), bounds(&gesture, 1));
        assert!(((bb.3 - bb.2) - (r.3 - r.2)).abs() < 0.25 * FORMULA_X_HEIGHT);
    }
    // Negations: \not before a relation, the characters, the commands.
    for (source, form) in [
        ("A\\not\\subset B", "\\nsubset"),
        ("A⊈B", "\\nsubseteq"),
        ("x\\not<y", "\\nless"),
        ("x\\not\\geqslant y", "\\ngeq"),
        ("x\\nleq y", "\\nleq"),
        ("a\\not\\approx b", "\\napprox"),
        ("P\\not\\implies Q", "\\nRightarrow"),
        ("A\\smallsetminus B", "\\setminus"),
    ] {
        assert_eq!(labels(source)[1], form, "{source}");
    }
    assert!(parse_formula_latex("a\\not\\equiv b").is_err());
}

#[test]
fn marks_over_a_letter_are_written_after_it_and_clear_it() {
    let h = FORMULA_X_HEIGHT;
    for options in pens() {
        for seed in 0..6 {
            for (latex, strokes) in [
                ("\\bar{z}", 1usize),
                ("\\hat{u}", 1),
                ("\\tilde{x}", 1),
                ("\\dot{x}", 1),
                ("\\ddot{x}", 2),
                ("\\widehat{ABC}", 1),
            ] {
                let gesture = layout_formula_latex(latex, seed, &options).unwrap();
                check_strokes(&gesture);
                let mark = gesture.symbols.len() as u32;
                let mark = (0..mark)
                    .find(|&i| gesture.symbols[i as usize].label.starts_with("\\"))
                    .unwrap();
                assert_eq!(strokes_of(&gesture, mark).len(), strokes, "{latex}");
                // Written last, above the letters.
                let last = gesture.points.last().unwrap();
                assert_eq!(last.letter, mark, "{latex}");
                let over = bounds(&gesture, mark);
                for i in 0..gesture.symbols.len() as u32 {
                    if i != mark {
                        assert!(over.3 < bounds(&gesture, i).2, "{latex} seed {seed}");
                    }
                }
                // Close to them: about the gap of an arrow.
                let top = (0..gesture.symbols.len() as u32)
                    .filter(|&i| i != mark)
                    .map(|i| bounds(&gesture, i).2)
                    .fold(f64::MAX, f64::min);
                assert!(top - over.3 < 0.6 * h, "{latex} seed {seed}");
            }
        }
    }
    assert_eq!(
        formula_latex(&parse_formula_latex("\\widehat{AB}").unwrap()),
        "\\hat { A B }"
    );
}

#[test]
fn some_writers_add_the_vector_arrows_last() {
    let mut late = 0;
    let options = FormulaOptions {
        ductus: Ductus::Seeded,
        ..FormulaOptions::default()
    };
    for seed in 0..40 {
        let gesture =
            layout_formula_latex("\\vec{u}+\\vec{v}=\\overrightarrow{AB}", seed, &options).unwrap();
        let arrow = |i: u32| {
            matches!(
                gesture.symbols[i as usize].label.as_str(),
                "\\vec" | "\\overrightarrow"
            )
        };
        let order: Vec<u32> = gesture
            .points
            .iter()
            .filter(|p| p.pen_down == 0)
            .map(|p| p.letter)
            .collect();
        let first_arrow = order.iter().position(|&i| arrow(i)).unwrap();
        if order[first_arrow..].iter().all(|&i| arrow(i)) {
            late += 1;
        } else {
            // In place: each arrow right after its letters.
            assert!(arrow(order[1]) || arrow(order[2]), "seed {seed}");
        }
    }
    assert!((4..=20).contains(&late), "{late} of 40 late");
    // The teaching default writes each arrow with its letters.
    let gesture = layout_formula_latex("\\vec{u}+\\vec{v}", 3, &FormulaOptions::default()).unwrap();
    let first_mark = gesture.points.iter().position(|p| p.letter == 0).unwrap();
    let plus = gesture.points.iter().position(|p| p.letter == 2).unwrap();
    assert!(first_mark < plus);
}

/// Slope (dy/dx) of the line through the ends of a stroke.
fn slope(stroke: &[(f64, f64)]) -> f64 {
    let (a, b) = (stroke[0], stroke[stroke.len() - 1]);
    (b.1 - a.1) / (b.0 - a.0)
}

#[test]
fn leq_and_geq_are_the_slanted_school_forms() {
    // ⩽ and ⩾ in every spelling: the same label, the same strokes.
    for hand in FrenchHand::ALL {
        for ductus in [Ductus::Default, Ductus::Seeded] {
            let options = FormulaOptions {
                hand,
                ductus,
                ..Default::default()
            };
            for seed in 0..6 {
                for (spellings, label) in [
                    (["\\leqslant", "\\leq", "\\le", "⩽", "≤"], "\\leq"),
                    (["\\geqslant", "\\geq", "\\ge", "⩾", "≥"], "\\geq"),
                ] {
                    let gestures: Vec<FormulaGesture> = spellings
                        .iter()
                        .map(|r| layout_formula_latex(&format!("a {r} b"), seed, &options).unwrap())
                        .collect();
                    for gesture in &gestures[1..] {
                        assert_eq!(gesture, &gestures[0], "{hand:?} {label} seed {seed}");
                    }
                    let gesture = &gestures[0];
                    assert_eq!(gesture.symbols[1].label, label);
                    assert_eq!(gesture.symbols[1].variant, 0);
                    // The angle, then a bar parallel to its lower arm:
                    // down to the right under ⩽, up to the right under ⩾.
                    let strokes = strokes_of(gesture, 1);
                    assert_eq!(strokes.len(), 2);
                    let angle = &strokes[0];
                    let vertex = (1..angle.len() - 1)
                        .max_by(|&i, &j| {
                            let reach = |k: usize| (angle[k].0 - angle[0].0).abs();
                            reach(i).total_cmp(&reach(j))
                        })
                        .unwrap();
                    let arm = slope(&angle[vertex..]);
                    let bar = slope(&strokes[1]);
                    assert!(bar.abs() > 0.25, "{hand:?} {label} seed {seed}: {bar}");
                    assert!(
                        (bar - arm).abs() < 0.15,
                        "{hand:?} {label} seed {seed}: bar {bar}, arm {arm}"
                    );
                }
            }
        }
    }
    // Labels and canonical LaTeX are unchanged.
    let row = parse_formula_latex("a\\leqslant b\\geqslant c").unwrap();
    assert_eq!(formula_latex(&row), "a \\leq b \\geq c");
}

#[test]
fn straight_leq_and_geq_are_drawn_only_with_their_option() {
    let formula = parse_formula_latex("0\\leq x\\geq y\\nleq 1").unwrap();
    let mut straight_seen = 0;
    for hand in FrenchHand::ALL {
        for seed in 0..8 {
            let slanted = FormulaOptions {
                hand,
                ..Default::default()
            };
            let straight = FormulaOptions {
                straight_leq: 1.,
                ..slanted
            };
            let before = layout_formula(&formula, seed, &slanted).unwrap();
            let after = layout_formula(&formula, seed, &straight).unwrap();
            // ≤, ≥ and ≰ share the writer's form; the labels stay.
            for i in [1, 3, 5] {
                assert_eq!(before.symbols[i].variant, 0);
                assert_eq!(after.symbols[i].variant, 1, "{hand:?} seed {seed}");
                assert_eq!(after.symbols[i].label, before.symbols[i].label);
                // A horizontal bar.
                let bar = slope(&strokes_of(&after, i as u32)[1]);
                assert!(bar.abs() < 0.1, "{hand:?} seed {seed}: {bar}");
                straight_seen += 1;
            }
            // The other symbols are drawn as without the option.
            for i in [0, 2, 4, 6] {
                assert_eq!(strokes_of(&after, i), strokes_of(&before, i));
            }
        }
    }
    assert!(straight_seen > 0);
    // A share draws the straight forms for about that share of seeds.
    let half = FormulaOptions {
        straight_leq: 0.5,
        ..Default::default()
    };
    let straight = (0..200)
        .filter(|&seed| layout_formula(&formula, seed, &half).unwrap().symbols[1].variant > 0)
        .count();
    assert!((70..=130).contains(&straight), "{straight}");
    for share in [-0.1, 1.1, f64::NAN] {
        let bad = FormulaOptions {
            straight_leq: share,
            ..Default::default()
        };
        assert_eq!(
            layout_formula(&formula, 0, &bad).unwrap_err(),
            FormulaError::InvalidOptions
        );
    }
    // A formula without ≤ or ≥ is the same at any share, with a joined t
    // too.
    let other = parse_formula_latex("t^2+x<1").unwrap();
    for seed in 0..8 {
        for joined_t in [0., 1.] {
            let options = FormulaOptions {
                joined_t,
                ..Default::default()
            };
            let straight = FormulaOptions {
                straight_leq: 1.,
                ..options
            };
            assert_eq!(
                layout_formula(&other, seed, &options).unwrap(),
                layout_formula(&other, seed, &straight).unwrap()
            );
        }
    }
}

/// The horizontal ink gap between symbols `a` and `b`, `b` to the right.
fn ink_gap(gesture: &FormulaGesture, a: u32, b: u32) -> f64 {
    bounds(gesture, b).0 - bounds(gesture, a).1
}

#[test]
fn a_unit_is_spaced_from_its_value() {
    for hand in FrenchHand::ALL {
        for seed in 0..12 {
            let options = FormulaOptions {
                hand,
                ..Default::default()
            };
            // t = 0,25 s: symbols t = 0 , 2 5 s.
            for source in [
                "t = 0{,}25\\,\\mathrm{s}",
                "t=0{,}25~s",
                "t = 0{,}25\\;\\mathrm{s}",
            ] {
                let gesture = layout_formula_latex(source, seed, &options).unwrap();
                let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
                assert_eq!(labels, ["t", "=", "0", ",", "2", "5", "s"]);
                let digits = ink_gap(&gesture, 4, 5);
                let unit = ink_gap(&gesture, 5, 6);
                assert!(
                    unit > digits + 0.4 * FORMULA_X_HEIGHT,
                    "{hand:?} seed {seed} {source}: unit {unit}, digits {digits}"
                );
            }
            // v = 25 m/s: a space before the run, none inside it.
            let gesture =
                layout_formula_latex("v = 25\\,\\mathrm{m}/\\mathrm{s}", seed, &options).unwrap();
            let digits = ink_gap(&gesture, 2, 3);
            assert!(ink_gap(&gesture, 3, 4) > digits + 0.4 * FORMULA_X_HEIGHT);
            assert!(ink_gap(&gesture, 4, 5) < ink_gap(&gesture, 3, 4));
            // U = 6 V, against the value written without its space.
            let spaced = layout_formula_latex("U = 6\\,\\mathrm{V}", seed, &options).unwrap();
            let plain = layout_formula_latex("U = 6V", seed, &options).unwrap();
            assert!(ink_gap(&spaced, 2, 3) > ink_gap(&plain, 2, 3) + 0.4 * FORMULA_X_HEIGHT);
        }
    }
}

#[test]
fn unit_letters_are_upright_and_unjoined() {
    // The unit m and s against the variables m and s of the same formula:
    // other strokes, and an m without its lead-in and exit, so narrower.
    let source = "m s = 2\\,\\mathrm{m}\\mathrm{s}";
    for hand in FrenchHand::ALL {
        for seed in 0..8 {
            let options = FormulaOptions {
                hand,
                ..Default::default()
            };
            let gesture = layout_formula_latex(source, seed, &options).unwrap();
            let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
            assert_eq!(labels, ["m", "s", "=", "2", "m", "s"]);
            let width = |i: u32| {
                let (x0, x1, _, _) = bounds(&gesture, i);
                x1 - x0
            };
            assert!(
                width(4) < 0.9 * width(0),
                "{hand:?} seed {seed}: {} {}",
                width(4),
                width(0)
            );
            let shape = |i: u32| {
                let (x0, _, _, _) = bounds(&gesture, i);
                strokes_of(&gesture, i)
                    .iter()
                    .flatten()
                    .map(|p| ((p.0 - x0) * 1e3).round() as i64)
                    .collect::<Vec<_>>()
            };
            assert_ne!(shape(1), shape(5), "{hand:?} seed {seed}");
        }
    }
}

#[test]
fn letters_that_are_not_units_get_no_unit_space() {
    // A letter after a number that does not end the row, a differential,
    // or a degree sign: written as without the space.
    let cases = [
        ("p = \\sqrt{2 m E_{c}}", "p = \\sqrt{2\\,m E_{c}}"),
        ("2m + 3 = 0", "2\\,m + 3 = 0"),
        ("2x+1", "2~x+1"),
        ("\\int_{0}^{1} 3dx", "\\int_{0}^{1} 3\\,dx"),
        ("x = 2\\quad y = 3", "x = 2\\quad y = 3"),
        ("20^{\\circ}\\mathrm{C}", "20\\,^{\\circ}\\mathrm{C}"),
    ];
    for (plain, spaced) in cases {
        let row = parse_formula_latex(spaced).unwrap();
        assert_eq!(row, parse_formula_latex(plain).unwrap(), "{spaced}");
        for seed in 0..4 {
            assert_eq!(
                layout_formula(&row, seed, &FormulaOptions::default()).unwrap(),
                layout_formula_latex(plain, seed, &FormulaOptions::default()).unwrap(),
            );
        }
    }
    // 2m + 3 = 0: the m keeps its cursive form and its usual room.
    let gesture = layout_formula_latex("2m + 3 = 0", 7, &FormulaOptions::default()).unwrap();
    let tree = layout_formula(&row("2 m + 3 = 0"), 7, &FormulaOptions::default()).unwrap();
    assert_eq!(gesture, tree);
}
