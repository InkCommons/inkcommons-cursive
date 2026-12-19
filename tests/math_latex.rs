use inkcommons_cursive::{
    formula_latex, layout_formula, layout_formula_latex, parse_formula_latex, FormulaError,
    FormulaNode, FormulaOptions, LatexError,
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
