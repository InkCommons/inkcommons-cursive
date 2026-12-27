use inkcommons_cursive::{
    formula_latex, formula_truth, layout_formula, layout_formula_latex, parse_formula_latex,
    FormulaError, FormulaNode, FormulaOptions, LatexError,
};

/// Canonical LaTeX of the maths recogniser: read and written back unchanged.
const CANONICAL: [&str; 12] = [
    "7 x + 2 = 3 x - 1 0",
    "\\frac { x - 1 } { 2 } = \\frac { x + 3 } { 4 }",
    "x ^ { 2 } + 4 x + 4 = ( x + 2 ) ^ { 2 }",
    "| 2 x + 1 | \\leq 5",
    "a ^ { - n } = \\frac { 1 } { a ^ { n } }",
    "v _ { n + 1 } = v _ { n } + 3",
    "\\sqrt [ 4 ] { 1 6 } = 2",
    "\\sqrt { x ^ { 2 } + 1 } > x",
    "\\sum _ { i = 1 } ^ { n } i = \\frac { n ( n + 1 ) } { 2 }",
    "\\int _ { 0 } ^ { 1 } x d x = \\frac { 1 } { 2 }",
    "\\lim _ { x \\to 0 } \\frac { \\sin x } { x } = 1",
    "\\alpha + \\beta \\neq \\pi",
];

#[test]
fn canonical_latex_reads_and_writes_back() {
    for source in CANONICAL {
        let row = parse_formula_latex(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        assert_eq!(formula_latex(&row), source);
    }
}

#[test]
fn editor_latex_reads_as_the_canonical_form() {
    // As MathLive and hand-typed LaTeX write them.
    let cases = [
        ("x^2+1", "x ^ { 2 } + 1"),
        (
            "x^{2}+4x+4=\\left(x+2\\right)^2",
            "x ^ { 2 } + 4 x + 4 = ( x + 2 ) ^ { 2 }",
        ),
        (
            "\\dfrac{a}{b}+\\frac cd",
            "\\frac { a } { b } + \\frac { c } { d }",
        ),
        ("\\sqrt[3]{x}", "\\sqrt [ 3 ] { x }"),
        ("|x|\\le 5", "| x | \\leq 5"),
        (
            "x\\leqslant 1\\ge y\\geqslant 0",
            "x \\leq 1 \\geq y \\geq 0",
        ),
        ("a\\ne b", "a \\neq b"),
        ("\\int_0^1 x\\,\\mathrm{d}x", "\\int _ { 0 } ^ { 1 } x d x"),
        ("\\operatorname{sin}x+\\mathrm{ln}\\,y", "\\sin x + \\ln y"),
        ("f^{\\prime}(x)", "f ^ { ' } ( x )"),
        ("\\varepsilon\\to 0", "\\epsilon \\to 0"),
        ("x\\cdot y\\times z", "x \\cdot y \\times z"),
        ("\\left\\lbrace a\\right\\rbrace", "\\{ a \\}"),
        ("\\left. x\\right|", "x |"),
        ("{x}^2", "x ^ { 2 }"),
        ("x_1^2", "x _ { 1 } ^ { 2 }"),
        ("x ≤ 2 × 3 − 1", "x \\leq 2 \\times 3 - 1"),
    ];
    for (source, canonical) in cases {
        let row = parse_formula_latex(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        assert_eq!(formula_latex(&row), canonical, "{source}");
    }
}

#[test]
fn errors_point_at_the_source() {
    assert_eq!(parse_formula_latex(""), Err(LatexError::Empty));
    assert_eq!(parse_formula_latex("\\, \\quad"), Err(LatexError::Empty));
    assert_eq!(
        parse_formula_latex("x^{2"),
        Err(LatexError::Syntax { at: 4 })
    );
    assert_eq!(parse_formula_latex("x}"), Err(LatexError::Syntax { at: 1 }));
    assert_eq!(parse_formula_latex("^2"), Err(LatexError::Syntax { at: 0 }));
    assert_eq!(
        parse_formula_latex("x^2^3"),
        Err(LatexError::Syntax { at: 3 })
    );
    assert_eq!(
        parse_formula_latex("\\frac{a}{b}^2"),
        Err(LatexError::Syntax { at: 11 })
    );
    assert_eq!(
        parse_formula_latex("\\frac{a}"),
        Err(LatexError::Syntax { at: 8 })
    );
    assert_eq!(
        parse_formula_latex("x + \\aleph"),
        Err(LatexError::Unsupported {
            at: 4,
            token: "\\aleph".into()
        })
    );
    assert_eq!(
        parse_formula_latex("x + é"),
        Err(LatexError::Unsupported {
            at: 4,
            token: "é".into()
        })
    );
    assert_eq!(
        parse_formula_latex(&"{".repeat(40)),
        Err(LatexError::TooLarge)
    );
    assert_eq!(
        parse_formula_latex(&"x".repeat(5000)),
        Err(LatexError::TooLarge)
    );
    assert!(matches!(
        layout_formula_latex("x^{", 7, &FormulaOptions::default()),
        Err(FormulaError::Latex(LatexError::Syntax { .. }))
    ));
}

#[test]
fn latex_layout_is_the_tree_layout_and_deterministic() {
    let options = FormulaOptions::default();
    for source in CANONICAL {
        let row: Vec<FormulaNode> = parse_formula_latex(source).unwrap();
        let from_latex = layout_formula_latex(source, 7, &options).unwrap();
        assert_eq!(from_latex, layout_formula(&row, 7, &options).unwrap());
        assert_eq!(
            from_latex,
            layout_formula_latex(source, 7, &options).unwrap(),
            "{source}"
        );
    }
}

/// While a formula is being typed, an empty group is an empty box: the rest
/// is written, nothing is drawn in the box, and it is never an error.
#[test]
fn empty_groups_are_empty_boxes() {
    let options = FormulaOptions::default();
    let cases = [
        (
            "f\\left(x\\right)=\\frac{}{\\sin\\left(x\\right)-1}",
            "f ( x ) = \\frac { } { \\sin ( x ) - 1 }",
        ),
        ("\\frac{\\placeholder{}}{\\placeholder{}}", "\\frac { } { }"),
        ("\\frac{x+1}{}", "\\frac { x + 1 } { }"),
        ("x^{}+1", "x ^ { } + 1"),
        ("x_{\\placeholder[0]{}}", "x _ { }"),
        ("\\sqrt{}", "\\sqrt { }"),
        ("\\sqrt[]{x}", "\\sqrt { x }"),
        ("\\int_{}^{}x\\,\\mathrm{d}x", "\\int _ { } ^ { } x d x"),
        (
            "\\int^{\\infty}_{0}\\!\\placeholder{}\\,\\mathrm{d}x",
            "\\int _ { 0 } ^ { \\infty } d x",
        ),
        ("\\lim_{\\placeholder{}}x", "\\lim _ { } x"),
        ("\\left(\\right)+1", "( ) + 1"),
        ("\\exp\\left(\\placeholder{}\\right)", "\\exp ( )"),
    ];
    for (source, canonical) in cases {
        let row = parse_formula_latex(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        assert_eq!(formula_latex(&row), canonical, "{source}");
        let gesture =
            layout_formula_latex(source, 7, &options).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        assert!(!gesture.points.is_empty(), "{source}");
        assert!(
            gesture
                .points
                .iter()
                .all(|p| p.x.is_finite() && p.y.is_finite()),
            "{source}"
        );
    }
    // Nothing at all to write is still an error.
    assert_eq!(
        parse_formula_latex("\\placeholder{}"),
        Err(LatexError::Empty)
    );
}

/// The bar of a fraction with an empty numerator spans the denominator, and
/// the empty box takes room: the next symbol does not overlap the bar.
#[test]
fn an_empty_numerator_keeps_its_bar_over_the_denominator() {
    let gesture =
        layout_formula_latex("\\frac{}{\\sin(x)-1}+y", 7, &FormulaOptions::default()).unwrap();
    let span = |label: &str| {
        let ids: Vec<u32> = (0..gesture.symbols.len() as u32)
            .filter(|&i| gesture.symbols[i as usize].label == label)
            .collect();
        let xs: Vec<f64> = gesture
            .points
            .iter()
            .filter(|p| ids.contains(&p.letter))
            .map(|p| p.x)
            .collect();
        (
            xs.iter().cloned().fold(f64::MAX, f64::min),
            xs.iter().cloned().fold(f64::MIN, f64::max),
        )
    };
    let bar = {
        let xs: Vec<f64> = gesture
            .points
            .iter()
            .filter(|p| p.letter == 0)
            .map(|p| p.x)
            .collect();
        (
            xs.iter().cloned().fold(f64::MAX, f64::min),
            xs.iter().cloned().fold(f64::MIN, f64::max),
        )
    };
    assert_eq!(gesture.symbols[0].label, "-");
    let sin = span("\\sin");
    let one = span("1");
    assert!(
        bar.0 <= sin.0 + 0.05 && bar.1 >= one.1 - 0.05,
        "bar {bar:?}, sin {sin:?}, 1 {one:?}"
    );
    assert!(span("y").0 > bar.1, "y after the fraction");
    // No symbol is written above the bar: the numerator box is empty.
    let above = gesture
        .points
        .iter()
        .filter(|p| p.letter != 0 && p.y < -0.42 * 0.5 - 0.3)
        .count();
    assert_eq!(above, 0);
}

/// The horizontal extent of the ink of symbol `i`.
fn extent(gesture: &inkcommons_cursive::FormulaGesture, i: u32) -> (f64, f64) {
    let xs = gesture.points.iter().filter(|p| p.letter == i).map(|p| p.x);
    xs.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)))
}

/// A comma that ends a clause or separates a pair is followed by a word
/// space; a decimal comma between two digits is not.
#[test]
fn a_comma_is_followed_by_a_space_unless_decimal() {
    let options = FormulaOptions::default();
    let after = |latex: &str| {
        let g = layout_formula_latex(latex, 7, &options).unwrap();
        let comma = g.symbols.iter().position(|s| s.label == ",").unwrap() as u32;
        extent(&g, comma + 1).0 - extent(&g, comma).1
    };
    let (clause, decimal) = (after("x,y"), after("1,5"));
    assert!(
        clause > decimal + 0.15,
        "clause {clause}, decimal {decimal}"
    );
}

/// `\text{…}` words are written as joined cursive words, one symbol each,
/// and `\ell` (ℓ) is the looped l.
#[test]
fn text_words_and_ell() {
    let row = parse_formula_latex("n^{2} \\text{ est pair} \\Leftrightarrow \\ell").unwrap();
    let labels: Vec<String> = row
        .iter()
        .map(|n| match n {
            FormulaNode::Symbol { label, .. } => label.clone(),
            _ => String::new(),
        })
        .collect();
    assert_eq!(
        labels,
        [
            "n",
            "\\text{est}",
            "\\text{pair}",
            "\\Leftrightarrow",
            "\\ell"
        ]
    );
    assert_eq!(
        parse_formula_latex("ℓ").unwrap(),
        [FormulaNode::symbol("\\ell")]
    );
    let g = layout_formula_latex("n \\text{ pair}", 7, &FormulaOptions::default()).unwrap();
    assert_eq!(g.symbols[1].label, "\\text{pair}");
    // A word in one or few strokes, as cursive writing joins its letters.
    let mut strokes = 0;
    let mut down = false;
    for p in g.points.iter().filter(|p| p.letter == 1) {
        if p.pen_down != 0 && !down {
            strokes += 1;
        }
        down = p.pen_down != 0;
    }
    assert!((1..=3).contains(&strokes), "{strokes} strokes");
    assert!(matches!(
        parse_formula_latex("\\text{a1}"),
        Err(LatexError::Unsupported { .. })
    ));
}

#[test]
fn units_after_a_number_keep_their_letters_as_labels() {
    let cases = [
        ("t = 0{,}25\\,\\mathrm{s}", "t = 0 , 2 5 s", 1),
        ("t=0{,}25~s", "t = 0 , 2 5 s", 1),
        ("v = 25\\,\\mathrm{m}/\\mathrm{s}", "v = 2 5 m / s", 2),
        (
            "g = 9{,}8\\,\\mathrm{m.s^{-2}}",
            "g = 9 , 8 m . s ^ { - 2 }",
            2,
        ),
        (
            "c = 3 \\times 10^{8}\\,\\mathrm{m}\\cdot\\mathrm{s}^{-1}",
            "c = 3 \\times 1 0 ^ { 8 } m \\cdot s ^ { - 1 }",
            2,
        ),
        ("R = 70\\,\\Omega", "R = 7 0 \\Omega", 1),
        ("d = 3\\,\\mathrm{km}", "d = 3 k m", 2),
        (
            "v = 25\\,\\mathrm{m}/\\mathrm{s} \\approx 90\\,\\mathrm{km}/\\mathrm{h}",
            "v = 2 5 m / s \\approx 9 0 k m / h",
            5,
        ),
    ];
    for (source, canonical, units) in cases {
        let row = parse_formula_latex(source).unwrap();
        assert_eq!(formula_latex(&row), canonical, "{source}");
        let marked = row
            .iter()
            .filter(|n| matches!(n, FormulaNode::Symbol { label, .. } if label.starts_with("\\mathrm{")))
            .count();
        assert_eq!(marked, units, "{source}");
        // The gesture's labels are the canonical tokens.
        let gesture = layout_formula(&row, 7, &FormulaOptions::default()).unwrap();
        let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
        let tokens: Vec<&str> = canonical
            .split(' ')
            .filter(|t| !matches!(*t, "^" | "{" | "}"))
            .collect();
        assert_eq!(labels, tokens, "{source}");
    }
    assert_eq!(formula_truth("\\mathrm{s}"), "s");
    assert_eq!(formula_truth("\\mathrm{\\Omega}"), "\\Omega");
    // A tie elsewhere is still nothing to write.
    assert_eq!(
        parse_formula_latex("x^~2").unwrap(),
        parse_formula_latex("x^2").unwrap()
    );
}
