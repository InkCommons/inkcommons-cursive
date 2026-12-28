//! Pen paths of maths symbols on a grid where the x-height runs from y = 0
//! (top) to y = 10 (baseline) and digits and capitals rise to y = -10.
//! Smaller y is higher on the page, as in the output.
//!
//! The mini-language is the one of the writing-system tables: a semicolon
//! lifts the pen, a pair of numbers draws a line, `q` takes a control point
//! and an end point, `c` takes two control points and an end point.
//!
//! Each entry lists stroke-order variants. The first is the default for
//! teaching. Variants keep the shape and change the ductus.

/// One variant: the strokes of a symbol in writing order.
pub(super) type Path = &'static str;

/// Advance in grid units and the variants of a fixed-size symbol.
pub(super) fn fixed(label: &str) -> Option<(f64, &'static [Path])> {
    Some(match label {
        // A variable x as two back-to-back arcs, as taught in French
        // schools: a round x, never a cross that reads as a times sign.
        "x" => (
            10.,
            &["0.5 1 c 7 -1.5 7 11.5 0.5 9;9.5 1 c 3 -1.5 3 11.5 9.5 9"],
        ),
        // An open 4 in two strokes or a closed 4 in one.
        "4" => (10., &["6 -10 0 3 10 3;7 -4 7 10", "7 10 7 -10 0 3 10 3"]),
        "+" => (10., &["5 0 5 10;0 5 10 5", "0 5 10 5;5 0 5 10"]),
        "-" => (10., &["0 5 10 5"]),
        "\\pm" => (
            10.,
            &["5 -1 5 7;1 3 9 3;0 10 10 10", "1 3 9 3;5 -1 5 7;0 10 10 10"],
        ),
        "\\times" => (9., &["1 1 8 9;8 1 1 9", "8 1 1 9;1 1 8 9"]),
        "\\div" => (
            10.,
            &[
                "0 5 10 5;5 1 5 1.8;5 8.2 5 9",
                "5 1 5 1.8;0 5 10 5;5 8.2 5 9",
            ],
        ),
        "\\cdot" => (4., &["2 5 2 5.8"]),
        // A ratio or set-builder colon: two dots, not a division sign.
        ":" => (4., &["2 3 2 3.8;2 9 2 9.8"]),
        // The asterisk ∗, three bars across, not a times sign.
        "\\ast" => (8., &["4 1.5 4 8.5;1 3.2 7 6.8;7 3.2 1 6.8"]),
        // ∧ in one stroke, up and down.
        "\\wedge" => (9., &["0 9 4.5 0 9 9"]),
        // ⊥: the upright, then the base.
        "\\perp" => (10., &["5 -2 5 10;0 10 10 10"]),
        // The dotless ı and ȷ, for unit vectors under an arrow.
        "\\imath" => (5., &["2 0 c 2 4 1 10 3 10 q 4.5 10 5 8"]),
        "\\jmath" => (6., &["4 0 c 4 6 4 12 3 14 q 1 16 0 13"]),
        // The composition ring: a small circle on the maths axis,
        // anticlockwise from its top.
        "\\circ" => (7., &["3.5 3 c 1.3 3 1.3 7 3.5 7 c 5.7 7 5.7 3 3.5 3"]),
        // A prime: a short slanted stroke, about 0.7 x-height long, written
        // downwards. The layout puts it at the top right of its base.
        "'" => (4.5, &["4 -9 1.5 -2.5"]),
        "=" => (10., &["0 3 10 3;0 7 10 7", "0 7 10 7;0 3 10 3"]),
        "\\neq" => (
            10.,
            &["0 3 10 3;0 7 10 7;8 -1 2 11", "8 -1 2 11;0 3 10 3;0 7 10 7"],
        ),
        "<" => (9., &["9 0 0 5 9 10"]),
        ">" => (9., &["0 0 9 5 0 10"]),
        // The slanted ⩽ and ⩾ of school maths: the angle, then a bar
        // parallel to its lower arm. The straight ≤ and ≥, with a
        // horizontal bar, are drawn only with `FormulaOptions::straight_leq`
        // (`straight`).
        "\\leq" => (10., &["10 -3 0 1.5 10 6;0 5.5 10 10"]),
        "\\geq" => (10., &["0 -3 10 1.5 0 6;0 10 10 5.5"]),
        "\\approx" => (
            10.,
            &["0 4 q 2.5 1 5 4 q 7.5 7 10 4;0 8 q 2.5 5 5 8 q 7.5 11 10 8"],
        ),
        "\\to" => (12., &["0 5 12 5;8 2 12 5 8 8", "0 5 12 5 8 2;12 5 8 8"]),
        "\\infty" => (
            14.,
            &["7 5 c 4 0 0 1 0 5 c 0 9 4 10 7 5 c 10 0 14 1 14 5 c 14 9 10 10 7 5"],
        ),
        // Logic arrows: the two bars, then the head; ⇐ and ⇔ start with
        // the left head, so the pen still moves to the right.
        "\\Rightarrow" => (
            13.,
            &[
                "0 3 11 3;0 7 11 7;8.5 0 13 5 8.5 10",
                "8.5 0 13 5 8.5 10;0 3 11 3;0 7 11 7",
            ],
        ),
        "\\Leftarrow" => (13., &["4.5 0 0 5 4.5 10;2 3 13 3;2 7 13 7"]),
        "\\Leftrightarrow" => (
            16.,
            &["4.5 0 0 5 4.5 10;2 3 14 3;2 7 14 7;11.5 0 16 5 11.5 10"],
        ),
        "\\leftarrow" => (12., &["4 2 0 5 4 8;0 5 12 5"]),
        "\\leftrightarrow" => (14., &["4 2 0 5 4 8;0 5 14 5;10 2 14 5 10 8"]),
        "\\mapsto" => (12., &["0 2 0 8;0 5 12 5;8 2 12 5 8 8"]),
        // Quantifiers as tall as capitals: ∃ in one stroke and its middle
        // bar, ∀ down and up, then its bar.
        "\\exists" => (
            9.,
            &[
                "0 -10 9 -10 9 10 0 10;1 0 9 0",
                "9 -10 9 10;0 -10 9 -10;1 0 9 0;0 10 9 10",
            ],
        ),
        "\\nexists" => (9., &["0 -10 9 -10 9 10 0 10;1 0 9 0;1 12 8 -10"]),
        "\\forall" => (10., &["0 -10 5 10 10 -10;2 -2 8 -2"]),
        "\\neg" => (9., &["0 3 9 3 9 7"]),
        // ∈ with flat ends and a bar to its opening, wider and squarer than
        // the letter ε; ∋ its mirror. The slash of ∉ is written last.
        "\\in" => (10., &["10 -1 5.5 -1 c 0 -1 0 11 5.5 11 10 11;1 5 9 5"]),
        "\\notin" => (
            10.,
            &["10 -1 5.5 -1 c 0 -1 0 11 5.5 11 10 11;1 5 9 5;2.5 13.5 7.5 -3.5"],
        ),
        "\\ni" => (10., &["0 -1 4.5 -1 c 10 -1 10 11 4.5 11 0 11;1 5 9 5"]),
        "\\notni" => (
            10.,
            &["0 -1 4.5 -1 c 10 -1 10 11 4.5 11 0 11;1 5 9 5;2.5 13.5 7.5 -3.5"],
        ),
        "\\cup" => (11., &["0 -2 0 5 c 0 12 11 12 11 5 11 -2"]),
        "\\cap" => (11., &["0 11 0 4 c 0 -3 11 -3 11 4 11 11"]),
        "\\vee" => (9., &["0 1 4.5 10 9 1"]),
        "\\subset" => (
            11.,
            &["11 -1.5 5.5 -1.5 c -1 -1.5 -1 11.5 5.5 11.5 11 11.5"],
        ),
        "\\supset" => (11., &["0 -1.5 5.5 -1.5 c 12 -1.5 12 11.5 5.5 11.5 0 11.5"]),
        "\\subseteq" => (
            11.,
            &["11 -3.5 5.5 -3.5 c -1 -3.5 -1 8 5.5 8 11 8;0 11.5 11 11.5"],
        ),
        "\\supseteq" => (
            11.,
            &["0 -3.5 5.5 -3.5 c 12 -3.5 12 8 5.5 8 0 8;0 11.5 11 11.5"],
        ),
        // ∁: a capital C with a short upright at each end, in one stroke.
        "\\complement" => (9., &["9 -6 9 -9 c 4 -11 0 -8 0 0 c 0 8 4 11 9 9 9 6"]),
        // ∅: a digit-high oval, then the slash from the top right.
        "\\emptyset" => (
            10.,
            &["5 -9 c -1 -9 -1 10 5 10 c 11 10 11 -9 5 -9;10 -10 0 12"],
        ),
        // ∂: from the top hook down the back into the bowl.
        "\\partial" => (
            9.,
            &["1 -8 c 3 -11 9 -10 9 -1 c 9 7 6 10 4 10 c 0.5 10 0 3 4 2 c 6.5 1.5 8.5 3 9 4"],
        ),
        // Double-struck letters as written on the board: the letter, then a
        // second stroke beside its main stem (inside the bowl of ℂ and ℚ,
        // along the diagonal of ℤ). The seeded variant doubles the stem
        // straight after drawing it.
        "\\mathbb{N}" => (
            11.,
            &[
                "1 10 1 -10 10 10 10 -10;3.5 -4.5 3.5 10",
                "1 10 1 -10;3.5 -4.5 3.5 10;1 -10 10 10 10 -10",
            ],
        ),
        "\\mathbb{Z}" => (11., &["0 -10 11 -10 0 10 11 10;11 -4.5 3 10"]),
        "\\mathbb{D}" => (
            11.,
            &[
                "1 -10 1 10;1 -10 4 -10 c 13 -10 13 10 4 10 1 10;3.5 -10 3.5 10",
                "1 -10 1 10;3.5 -10 3.5 10;1 -10 4 -10 c 13 -10 13 10 4 10 1 10",
            ],
        ),
        "\\mathbb{Q}" => (
            12.,
            &["6 -10 c -1 -10 -1 10 6 10 c 13 10 13 -10 6 -10;7 5 12 12;3 -8 3 8"],
        ),
        "\\mathbb{R}" => (
            11.,
            &[
                "1 -10 1 10;1 -10 6 -10 c 11 -10 11 0 6 0 1 0;5 0 11 10;3.5 -10 3.5 10",
                "1 -10 1 10;3.5 -10 3.5 10;1 -10 6 -10 c 11 -10 11 0 6 0 1 0;5 0 11 10",
            ],
        ),
        "\\mathbb{C}" => (
            11.,
            &["11 -7 c 8 -11 0 -11 0 0 c 0 11 8 11 11 7;3 -8 3 8"],
        ),
        // ∖: a backslash a little taller than the x-height.
        "\\setminus" => (8., &["0 -5 8 11"]),
        // ∷: two colons, left then right.
        "\\Colon" => (8., &["1.5 3 1.5 3.8;1.5 9 1.5 9.8;6.5 3 6.5 3.8;6.5 9 6.5 9.8"]),
        // ∇: an upside-down triangle in one stroke, as tall as a capital.
        "\\nabla" => (12., &["0 -10 12 -10 6 10 0 -10"]),
        // Ɛ, the Latin capital open E of the formula editor: a tall ε in one
        // stroke from its top right.
        "Ɛ" => (
            10.,
            &["10 -8 c 6 -12 0 -10 0 -5 c 0 -1 3 0 7 0 c 2 0 -1 1 -1 5 c -1 10 5 12 10 8"],
        ),
        // Greek, adapted from the writing-system tables.
        "\\alpha" => (11., &["10 0 c 7 11 0 13 1 5 c 2 -3 7 0 8 5 q 9 10 11 9"]),
        "\\beta" => (9., &["1 15 q 0 4 1 0 c 2 -9 12 -4 5 1 c 14 0 9 14 2 8"]),
        "\\gamma" => (10., &["0 1 c 3 -2 6 9 5 14 c 4 19 2 11 10 0"]),
        // δ from the hook down into the bowl; or the bowl first,
        // anticlockwise from its top right, then up the neck to the hook.
        "\\delta" => (
            9.,
            &[
                "8 -4 c -3 -7 6 0 8 3 c 11 11 0 13 1 5 q 1 -1 7 1",
                "7 3 c 1 1 0 10 4 10 c 9 10 10 4 7 3 c 3 1 2 -4 4 -5 q 6 -6 9 -4",
            ],
        ),
        // The lunate ϵ: an open bowl and its middle bar. The ε of
        // `\\varepsilon` is two bowls in one stroke.
        "\\epsilon" => (8., &["8 1 c 0 -1 0 11 8 9;1 5 6 5"]),
        "\\varepsilon" => (8., &["8 1 c 1 -3 -2 5 5 4 c -3 4 0 13 8 8"]),
        "\\theta" => (9., &["5 -5 c 0 -5 -1 10 4 10 c 10 10 11 -5 5 -5;1 3 9 3"]),
        // The cursive ϑ: a round foot, then a loop high on the right and a
        // tail.
        "\\vartheta" => (
            11.,
            &["0 2 c 0 7 1 10 4 10 c 8 10 9 1 8 -4 c 7 -9 2 -8 3 -3 c 4 1 8 2 11 1"],
        ),
        "\\lambda" => (10., &["0 -4 q 3 -6 5 2 9 10;5 2 0 10"]),
        "\\mu" => (11., &["1 0 1 15 1 5 q 1 16 8 5 9 0 q 8 12 11 9"]),
        "\\pi" => (
            11.,
            &[
                "0 1 q 1 0 11 0;3 0 q 3 7 1 10;8 0 q 6 12 11 9",
                "3 0 q 3 7 1 10;8 0 q 6 12 11 9;0 1 q 1 0 11 0",
            ],
        ),
        // ρ from the foot of the stem, the bowl clockwise; or the bowl first,
        // anticlockwise from where it meets the stem, then the stem down.
        "\\rho" => (
            9.,
            &[
                "1 15 1 5 c 1 -2 9 -2 9 4 q 9 13 1 8",
                "1 8 q 9 13 9 4 c 9 -2 1 -2 1 5 1 15",
            ],
        ),
        // ϱ: the stem curls into a tail to the right.
        "\\varrho" => (9., &["7 14 c 1 14 1 10 1 5 c 1 -2 9 -2 9 4 q 9 13 1 8"]),
        // σ: the bowl clockwise from its top, then the bar to the right; or
        // the bar first, right to left, and the bowl anticlockwise.
        "\\sigma" => (
            11.,
            &[
                "5 0 c 10 0 11 10 5 10 c -1 10 -1 0 5 0 11 0",
                "11 0 5 0 c -1 0 -1 10 5 10 c 10 10 11 2 5 0",
            ],
        ),
        // The final ς: an open bowl that ends in a hook below the line.
        "\\varsigma" => (9., &["9 1 c 4 -1 0 1 0 5 c 0 9 7 8 7 11 q 7 14 3 14"]),
        "\\tau" => (9., &["0 1 q 2 0 9 0;4 0 q 2 12 8 9"]),
        // The closed ϕ: the stem from above the x-height to below the line,
        // then the bowl anticlockwise from its top. φ of `\\varphi` is an
        // open loop in one stroke.
        "\\phi" => (
            10.,
            &[
                "5 -5 5 15;5 0 c -1 0 -1 10 5 10 c 11 10 11 0 5 0",
                "5 0 c -1 0 -1 10 5 10 c 11 10 11 0 5 0;5 -5 5 15",
            ],
        ),
        "\\varphi" => (11., &["3 1 c -4 10 11 14 10 4 c 8 -5 5 0 5 15"]),
        "\\psi" => (10., &["0 0 q 0 9 5 9 q 10 9 10 0;5 -5 5 15"]),
        "\\omega" => (14., &["2 0 c -4 13 8 13 7 4 c 5 14 18 11 12 0"]),
        // ϖ: an ω under a bar.
        "\\varpi" => (
            14.,
            &["0 1 q 1 0 14 0;2 2 c -2 12 6 12 7 5 c 8 12 16 12 12 2"],
        ),
        // The rest of the lowercase alphabet, each in one stroke unless
        // noted; ζ and ξ rise to the ascender and sink below the line.
        "\\zeta" => (
            9.,
            &["1 -9 q 4 -7 8 -9.5 q 0 -2 1 5 c 1.5 10 8 8 7.5 12.5 q 7 15 4.5 15"],
        ),
        "\\eta" => (10., &["0 1.5 q 1.5 0 2 2 2 10 2 4 c 3 -1 9 -1 9 4 9 18"]),
        "\\iota" => (5., &["1.5 0 1.5 7.5 q 1.5 10.5 4.5 9.5"]),
        // κ: the stem, then the arm in to the stem and out to the foot.
        "\\kappa" => (9., &["1 0 1 10;9 0.5 1 6 9 10"]),
        // ϰ: a stem hooked at the top and bent out to the right foot, then
        // the arm, which loops by the stem and runs out low on the left:
        // never two back-to-back arcs like the round x.
        "\\varkappa" => (
            10.,
            &["0.5 1.5 q 2 -0.5 3 2 c 4 6 5 9 9.5 9.5;9.5 0.5 q 4 2 4.5 5 q 6.5 7 3 7.5 q 1 8 0 10.5"],
        ),
        "\\nu" => (9., &["0 1 q 2 0 3 3 5 10 q 9 5 9 0"]),
        "\\xi" => (
            9.,
            &["2 -9.5 q 5 -7 8 -10 q 1 -8 2 -3.5 q 4 -1.5 7 -2 q 0 0 1 5 c 1.5 10 8 8 7.5 12.5 q 7 15 4.5 15"],
        ),
        "\\upsilon" => (10., &["0 1.5 q 1.5 0 1.5 3 c 1.5 11 9.5 11 9.5 3 q 9.5 0 8 0"]),
        // χ: the long curved stroke below the line, then the cross bar.
        "\\chi" => (10., &["0 0.5 q 2 -1 3 2 7 15 q 8 17 10 15;9.5 0 0.5 15"]),
        // ο: a round o, anticlockwise from its top, no joins.
        "\\omicron" => (10., &["5 0 c -1 0 -1 10 5 10 c 11 10 11 0 5 0"]),
        "\\Xi" => (12., &["1 -10 11 -10;2.5 0 9.5 0;0 10 12 10"]),
        // Υ: the left arm curls into the stem, then the right arm.
        "\\Upsilon" => (
            12.,
            &["0 -8 q 1 -10 3 -10 q 6 -10 6 -4 6 10;6 -4 q 6 -10 9 -10 q 11 -10 12 -8"],
        ),
        "\\Delta" => (13., &["0 10 6.5 -10 13 10 0 10"]),
        "\\Gamma" => (11., &["2 -10 2 10;2 -10 11 -10", "2 10 2 -10 11 -10"]),
        "\\Theta" => (
            12.,
            &["6 -10 c -1 -10 -1 10 6 10 c 13 10 13 -10 6 -10;2 0 10 0"],
        ),
        "\\Lambda" => (11., &["0 10 5.5 -10 11 10", "5.5 -10 0 10;5.5 -10 11 10"]),
        "\\Phi" => (
            12.,
            &[
                "6 -10 6 10;6 -6 c -1 -6 -1 6 6 6 c 13 6 13 -6 6 -6",
                "6 -6 c -1 -6 -1 6 6 6 c 13 6 13 -6 6 -6;6 -10 6 10",
            ],
        ),
        "\\Psi" => (12., &["0 -6 q 0 3 6 3 q 12 3 12 -6;6 -10 6 10"]),
        "\\Sigma" => (11., &["11 -10 0 -10 7 0 0 10 11 10"]),
        "\\Pi" => (
            12.,
            &[
                "1 10 1 -10 11 -10 11 10",
                "1 -10 11 -10;1 -10 1 10;11 -10 11 10",
            ],
        ),
        "\\Omega" => (
            14.,
            &["0 10 5 10 c -3 3 0 -10 7 -10 c 14 -10 17 3 9 10 14 10"],
        ),
        _ => return None,
    })
}

/// Forms a writer may use instead of the cursive one, as variants after
/// it: the cursive form stays the first, teaching variant.
pub(super) fn after_cursive(label: &str) -> &'static [Path] {
    match label {
        // The descending 9 of French handwriting: the loop at digit height,
        // anticlockwise from its top right, then the stem below the
        // baseline, about as deep as the tail of g or y, ending in a small
        // curl to the left.
        "9" => &["11 -6.5 c 10.4 -11.2 0.9 -11.5 0.4 -4.5 c -0.1 1.2 8.9 1 11.1 -4.5 c 10.7 3 9.7 14 7.9 21.5 c 7 26.3 2.4 26.6 1.3 22.8"],
        // The descending z of French handwriting, as a writer may draw it in
        // a formula: a lead-in from near the baseline to the top, an optional
        // small eyelet there, the upper bowl down to a waist on the baseline,
        // then a lower bowl about as deep as the tail of g or y, left open
        // in a hook that turns back up below the baseline.
        "z" => &[
            "0.5 8 c 1.5 4 3.5 0.6 5.4 0.3 c 6.6 0.1 6.4 1.9 5.1 1.8 c 4.2 1.7 4.6 0.4 6.2 0.5 c 9 0.8 9.5 4 6.5 7 c 5.5 8 4.5 9 3.5 10 c 6.5 9.5 9.8 12 9.3 17 c 8.8 23 5.5 27 3 26 c 1.2 25.2 1.5 22.5 4 22",
            "0.5 8 c 1.5 4 3.5 0.6 5.4 0.3 c 9 0.3 9.5 4 6.5 7 c 5.5 8 4.5 9 3.5 10 c 6.5 9.5 9.8 12 9.3 17 c 8.8 23 5.5 27 3 26 c 1.2 25.2 1.5 22.5 4 22",
        ],
        _ => &[],
    }
}

/// Forms with a bar joined to the stem in one stroke, drawn only with
/// `FormulaOptions::joined_t`: common school forms that the hands' cursive
/// letters, which lift the pen before a t bar, never write. Grid: an
/// x-height is 10 units, the baseline at y = 10, as in `after_cursive`.
pub(super) fn joined(label: &str) -> &'static [Path] {
    match label {
        "t" => &[
            // The stem from the top down to the baseline, a small turn, back
            // up along the stem to the bar's height, then the bar to the
            // right.
            "3.2 -8 3 7.5 c 3.1 9.6 4.4 10.3 5.4 9.3 c 4.6 6.5 3.8 3 3.5 0 c 5.2 -0.2 7.2 -0.4 9.2 -0.5",
            // The bar from the left first, up to the top of the stem, then
            // the stem down to the baseline and its exit to the right.
            "0.2 0.2 c 2.6 0 5 -0.3 7 -0.5 c 5.6 -2.6 4.4 -5.6 3.8 -8 3.3 7.4 c 3.5 9.6 5.4 10.4 8 8.6",
        ],
        _ => &[],
    }
}

/// The straight ≤ and ≥, the angle then a horizontal bar under it, drawn
/// only with `FormulaOptions::straight_leq`: the slanted ⩽ and ⩾ of
/// `fixed` are the school form. Grid as in `fixed`.
pub(super) fn straight(label: &str) -> &'static [Path] {
    match label {
        "\\leq" => &["10 -2 0 3 10 8;0 11 10 11"],
        "\\geq" => &["0 -2 10 3 0 8;0 11 10 11"],
        _ => &[],
    }
}

/// A negated relation and the relation it strikes through: the glyph of
/// the relation, then a slash.
pub(super) fn negated(label: &str) -> Option<&'static str> {
    Some(match label {
        "\\nsubset" => "\\subset",
        "\\nsubseteq" => "\\subseteq",
        "\\nsupset" => "\\supset",
        "\\nsupseteq" => "\\supseteq",
        "\\nless" => "<",
        "\\ngtr" => ">",
        "\\nleq" => "\\leq",
        "\\ngeq" => "\\geq",
        "\\napprox" => "\\approx",
        "\\nRightarrow" => "\\Rightarrow",
        "\\nLeftrightarrow" => "\\Leftrightarrow",
        _ => return None,
    })
}

/// Large operators on a grid from y = -10 to y = 10, scaled by the layout.
pub(super) fn large(label: &str) -> Option<(f64, &'static [Path])> {
    Some(match label {
        "\\sum" => (
            12.,
            &[
                "12 -10 0 -10 7 0 0 10 12 10",
                "12 -10 0 -10 7 0 0 10;0 10 12 10",
            ],
        ),
        "\\prod" => (
            12.,
            &[
                "0 -10 12 -10;2 -10 2 10;10 -10 10 10",
                "2 -10 2 10;10 -10 10 10;0 -10 12 -10",
            ],
        ),
        "\\int" => (8., &["8 -8 c 7 -11 4 -10 4 -4 4 4 c 4 10 1 11 0 8"]),
        // ∮: the sign, then the ring around its middle.
        "\\oint" => (
            8.,
            &["8 -8 c 7 -11 4 -10 4 -4 4 4 c 4 10 1 11 0 8;4 -2.4 c 0.8 -2.4 0.8 2.4 4 2.4 c 7.2 2.4 7.2 -2.4 4 -2.4"],
        ),
        // ∬ and ∭: the signs side by side, each in one stroke.
        "\\iint" => (
            13.,
            &["8 -8 c 7 -11 4 -10 4 -4 4 4 c 4 10 1 11 0 8;13 -8 c 12 -11 9 -10 9 -4 9 4 c 9 10 6 11 5 8"],
        ),
        "\\iiint" => (
            18.,
            &["8 -8 c 7 -11 4 -10 4 -4 4 4 c 4 10 1 11 0 8;13 -8 c 12 -11 9 -10 9 -4 9 4 c 9 10 6 11 5 8;18 -8 c 17 -11 14 -10 14 -4 14 4 c 14 10 11 11 10 8"],
        ),
        _ => return None,
    })
}

/// Text written by the cursive hand for letters, digits, function names and
/// simple punctuation.
pub(super) fn cursive(label: &str) -> Option<&str> {
    match label {
        "\\sin" | "\\cos" | "\\tan" | "\\log" | "\\ln" | "\\exp" | "\\lim" | "\\arcsin"
        | "\\arccos" | "\\arctan" | "\\sinh" | "\\cosh" | "\\tanh" | "\\cot" | "\\sec"
        | "\\csc" => Some(&label[1..]),
        "/" | "!" | "," | "." | ";" => Some(label),
        // ℓ: the looped l of French handwriting.
        "\\ell" => Some("l"),
        _ if super::text_word(label).is_some() => super::text_word(label),
        _ if label.len() == 1 && label.as_bytes()[0].is_ascii_alphanumeric() => Some(label),
        _ => None,
    }
}

/// Parse a path into strokes of grid points, sampling curves.
pub(super) fn strokes(path: Path) -> Vec<Vec<(f64, f64)>> {
    path.split(';').filter_map(stroke).collect()
}

fn stroke(part: &str) -> Option<Vec<(f64, f64)>> {
    let mut tokens = part.split_ascii_whitespace();
    let number = |tokens: &mut std::str::SplitAsciiWhitespace| -> Option<f64> {
        tokens.next()?.parse().ok()
    };
    let mut last = (number(&mut tokens)?, number(&mut tokens)?);
    let mut out = vec![last];
    while let Some(token) = tokens.next() {
        let pair = |tokens: &mut std::str::SplitAsciiWhitespace| -> Option<(f64, f64)> {
            Some((number(tokens)?, number(tokens)?))
        };
        let (b, c, d) = match token {
            "q" => {
                let control = pair(&mut tokens)?;
                let end = pair(&mut tokens)?;
                let handle =
                    |p: (f64, f64)| ((p.0 + 2. * control.0) / 3., (p.1 + 2. * control.1) / 3.);
                (handle(last), handle(end), end)
            }
            "c" => (pair(&mut tokens)?, pair(&mut tokens)?, pair(&mut tokens)?),
            x => {
                let end = (x.parse().ok()?, number(&mut tokens)?);
                (last, end, end)
            }
        };
        sample(&mut out, last, b, c, d);
        last = d;
    }
    Some(out)
}

/// Append points of a cubic Bézier curve from `a`, about one per 0.4 unit.
pub(super) fn sample(
    stroke: &mut Vec<(f64, f64)>,
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    d: (f64, f64),
) {
    let length: f64 = [(a, b), (b, c), (c, d)]
        .iter()
        .map(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1))
        .sum();
    let count = (length / 0.4).ceil().max(3.) as usize;
    for i in 1..=count {
        let t = i as f64 / count as f64;
        let u = 1. - t;
        let at = |a: f64, b: f64, c: f64, d: f64| {
            u * u * u * a + 3. * u * t * (u * b + t * c) + t * t * t * d
        };
        stroke.push((at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1)));
    }
}
