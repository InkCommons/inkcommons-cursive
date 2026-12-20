//! Review sheets of the formula layout: numbered formulas by category, each
//! with its LaTeX, a typeset reference (MathML) and the handwritten ink for
//! two seeds and several hands, optionally side by side for several
//! revisions of this repository.
//!
//! ```text
//! cargo run --release --example review_sheet -- --out DIR \
//!     [--rev main --rev HEAD] [--hand connected --hand manuscript] \
//!     [--font STIXTwoMath-Regular.woff2] [--pdf --chrome PATH]
//! ```
//!
//! Without `--rev` the sheet shows this build. With `--rev`, each revision
//! is exported with `git archive`, this file is copied into it and built
//! there, so revisions older than this example can be compared. `--font`
//! embeds a maths font (STIX Two Math, SIL OFL 1.1) for the reference;
//! otherwise the browser's maths font is used. `--pdf` prints the sheet to
//! `review-sheet.pdf` (A4 landscape) with a headless Chromium.
//!
//! The formulas are the project's own examples (CC0).

use inkcommons_cursive::{
    layout_formula_latex, parse_formula_latex, FormulaNode, FormulaOptions, FrenchHand,
};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

const SEEDS: [u64; 2] = [7, 11];
/// SVG pixels per output unit (the x-height is 0.42 units).
const PX: f64 = 40.;

const SHEET: &[(&str, &[&str])] = &[
    (
        "Fractions",
        &[
            "\\frac{a}{b}",
            "\\frac{3}{4+2}",
            "\\frac{x^{2}+1}{3}",
            "\\frac{1}{x}",
            "\\frac{a+b}{c-d}",
            "\\frac{\\frac{1}{2}}{3}",
            "\\frac{1}{1+\\frac{1}{x}}",
            "\\frac{2x-1}{x+3}=0",
            "\\frac{a}{b}+\\frac{c}{d}=\\frac{ad+bc}{bd}",
        ],
    ),
    (
        "Powers and indices",
        &[
            "x^{2}+1",
            "x^{2}+y^{2}=1",
            "a_{n}",
            "u_{n+1}=2u_{n}",
            "e^{-x}",
            "x_{1}^{2}",
            "2^{10}=1024",
            "(a+b)^{2}=a^{2}+2ab+b^{2}",
            "A^{2}+B^{2}",
        ],
    ),
    (
        "Roots",
        &[
            "\\sqrt{2}",
            "\\sqrt{x^{2}+1}>x",
            "\\sqrt[3]{8}=2",
            "\\sqrt{a^{2}+b^{2}}",
            "\\frac{\\sqrt{x^2+1}}{3\\sqrt{x}}",
            "\\sqrt{\\frac{a}{b}}",
            "x=\\frac{-b+\\sqrt{\\Delta}}{2a}",
        ],
    ),
    (
        "Integrals",
        &[
            "\\int_0^1x\\,\\mathrm{d}x=\\frac{1}{2}",
            "\\int_0^{\\infty}\\!f\\left(x\\right)\\,\\mathrm{d}x",
            "\\int_{a}^{b}f(t)\\,\\mathrm{d}t",
            "\\int_{0}^{1}\\frac{1}{1+x^{2}}\\,\\mathrm{d}x",
            "\\int x^{2}\\,\\mathrm{d}x=\\frac{x^{3}}{3}",
            "\\int_{-1}^{1}|x|\\,\\mathrm{d}x=1",
            "\\frac{\\sqrt{x^2+1}}{3\\sqrt{x}}.\\int_0^{\\infty}\\!f\\left(x\\right)\\,\\mathrm{d}x",
        ],
    ),
    (
        "Sums, limits, products",
        &[
            "\\sum_{i=1}^{n}i=\\frac{n(n+1)}{2}",
            "\\sum_{k=1}^{n}k^{2}",
            "\\prod_{i=1}^{n}a_{i}",
            "\\lim_{x\\to0}\\frac{\\sin x}{x}=1",
            "\\lim_{n\\to\\infty}u_{n}=0",
            "\\sum_{n=0}^{\\infty}\\frac{1}{2^{n}}=2",
            "\\lim_{x\\to+\\infty}e^{-x}=0",
        ],
    ),
    (
        "Functions",
        &[
            "\\sin x",
            "\\cos^{2}x+\\sin^{2}x=1",
            "\\ln(xy)=\\ln x+\\ln y",
            "\\exp(x)=e^{x}",
            "\\log_{10}(100)=2",
            "\\tan\\theta",
            "f(x)=3x^{2}-2x+1",
            "f'(x)=6x-2",
            "\\cos(2x)",
        ],
    ),
    (
        "Greek letters",
        &[
            "\\alpha+\\beta=\\gamma",
            "\\Delta=b^{2}-4ac",
            "2\\pi r",
            "\\sigma^{2}",
            "\\omega t+\\phi",
            "\\epsilon>0",
            "\\lambda\\mu",
        ],
    ),
    (
        "Relations",
        &[
            "a=b",
            "x\\leq3",
            "y\\geq0",
            "x\\neq0",
            "\\pi\\approx3,14",
            "a<b",
            "0\\leq x\\leq1",
            "|2x+1|\\le5",
        ],
    ),
    (
        "Brackets",
        &[
            "(x+1)(x-1)",
            "[0;1]",
            "\\{1,2,3\\}",
            "f\\left(\\frac{1}{x}\\right)",
            "2(3+(4-1))",
            "\\left(\\frac{a}{b}\\right)^{2}",
            "[a,b]",
        ],
    ),
    (
        "Absolute values",
        &[
            "|x|",
            "|x-1|<2",
            "\\left|\\frac{a}{b}\\right|",
            "|x|=\\sqrt{x^{2}}",
        ],
    ),
    ("Arrows", &["u_{n}\\to0", "x\\to+\\infty", "\\vec{u}"]),
    (
        "Units and decimals",
        &[
            "3,5\\,\\mathrm{cm}",
            "g=9,81",
            "U=RI",
            "E=mc^{2}",
            "P=UI",
            "0,5\\times4=2",
        ],
    ),
    (
        "Long lines",
        &[
            "(a+b)^{3}=a^{3}+3a^{2}b+3ab^{2}+b^{3}",
            "x^{2}-5x+6=(x-2)(x-3)",
            "\\frac{1}{2}+\\frac{1}{4}+\\frac{1}{8}+\\frac{1}{16}=\\frac{15}{16}",
        ],
    ),
    // Added categories go last, so that a formula keeps its number.
    (
        "Greek variants",
        &[
            "\\phi\\varphi\\Phi",
            "\\epsilon\\varepsilon",
            "\\theta\\vartheta\\Theta",
            "\\rho\\varrho",
            "\\sigma\\varsigma\\Sigma",
            "\\pi\\varpi\\Pi",
            "\\omega\\Omega",
            "\\delta\\Delta",
            "\\gamma\\Gamma",
            "\\lambda\\Lambda",
            "\\psi\\Psi",
            "\\alpha\\beta\\mu\\tau",
        ],
    ),
    (
        "Integrals, continued",
        &[
            "\\int_0^{\\infty}\\!x^2\\,\\mathrm{d}x",
            "\\int_0^{\\infty}x^2\\,\\mathrm{d}x",
        ],
    ),
    (
        "Derivatives",
        &[
            "f'(x)",
            "f''(x)",
            "y'",
            "u'v+uv'",
            "(f\\circ g)'",
            "f^{\\prime}\\left(x\\right)=\\frac{d}{\\differentialD x}\\sin\\left(x\\right)",
        ],
    ),
    (
        "Vectors and notation",
        &[
            "\\vec{u}",
            "\\vec{k}+\\vec{F}",
            "\\vec{e}_x",
            "\\overrightarrow{OM}",
            "\\overrightarrow{AB}=\\overrightarrow{AC}+\\overrightarrow{CB}",
            "\\overleftarrow{AB}",
            "\\overline{z}",
            "\\underline{x}",
            "\\lVert\\vec{u}\\rVert",
            "\\left\\Vert\\vec{u}\\right\\Vert",
            "\\vec{u}\\cdot\\vec{v}",
            "\\vec{u}\\wedge\\vec{v}",
            "\\vec{u}\\perp\\vec{v}",
            "\\vec{i}+\\vec{j}",
            "(x\\,;y)",
            "a:b",
            "2*3",
            "\\mathrm{abs}(x)",
        ],
    ),
    (
        "Logic and sets",
        &[
            "A\\Rightarrow B",
            "P\\Leftarrow Q",
            "a=b\\Leftrightarrow b=a",
            "x\\leftarrow 0",
            "f:x\\mapsto x^2",
            "u\\leftrightarrow v",
            "\\forall x\\in E",
            "\\exists n\\in\\mathbb{N}",
            "\\nexists x",
            "\\neg p\\vee q",
            "x\\notin A",
            "E\\ni x",
            "A\\cup B",
            "A\\cap B",
            "A\\subset B",
            "A\\subseteq E",
            "\\complement_E A",
            "A\\cap B=\\emptyset",
        ],
    ),
    (
        "Calculus and functions",
        &[
            "\\frac{\\partial f}{\\partial x}",
            "\\frac{\\partial^2 f}{\\partial x\\partial y}",
            "\\iint_D f(x,y)\\,dx\\,dy",
            "\\iiint_V f\\,dV",
            "\\arcsin x",
            "\\arccos\\left(\\frac{1}{2}\\right)",
            "\\arctan x",
            "\\sin^{-1}x",
            "\\cosh x",
            "\\lim_{x\\to\\infty}\\frac{1}{x}=0",
            "\\lim_{n\\to+\\infty}u_n",
        ],
    ),    (
        "Greek letters, continued",
        &[
            "\\zeta\\eta\\iota\\kappa",
            "\\varkappa\\kappa",
            "\\nu\\xi\\upsilon\\chi",
            "\\omicron o",
            "\\Xi\\Upsilon",
            "\\eta=\\frac{1}{\\zeta}",
            "\\chi^2",
            "\\xi_n\\to\\nu",
        ],
    ),
    (
        "Matrices",
        &[
            "\\begin{pmatrix}1\\\\2\\end{pmatrix}",
            "\\vec{u}\\begin{pmatrix}x\\\\y\\\\z\\end{pmatrix}",
            "\\overrightarrow{AB}\\begin{pmatrix}x_B-x_A\\\\y_B-y_A\\end{pmatrix}",
            "\\begin{pmatrix}\\frac{1}{2}\\\\-3\\end{pmatrix}",
            "\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}",
            "\\begin{bmatrix}1&0\\\\0&1\\end{bmatrix}",
            "\\begin{vmatrix}a&b\\\\c&d\\end{vmatrix}=ad-bc",
        ],
    ),
    (
        "Number sets and more marks",
        &[
            "\\mathbb{N}\\subset\\mathbb{Z}\\subset\\mathbb{D}\\subset\\mathbb{Q}\\subset\\mathbb{R}\\subset\\mathbb{C}",
            "x\\in\\mathbb{R}\\setminus\\{0\\}",
            "\\forall n\\in\\mathbb{N}",
            "\\bar{z}=a-ib",
            "\\hat{u}",
            "\\widehat{ABC}",
            "\\tilde{x}",
            "\\dot{x}=v",
            "\\ddot{x}=-\\omega^2x",
            "\\oint_C f\\,dz",
            "\\nabla f",
            "\\sec x=\\frac{1}{\\cos x}",
            "\\csc x",
            "\\Kappa\\kappa",
            "\\char\"0391+\\char\"03A9",
            "\\char\"0190",
            "a:b\\Colon c:d",
            "A\\not\\subset B",
            "x\\not\\leq y",
            "P\\not\\Rightarrow Q",
            "\\vec{u}+\\vec{v}=\\overrightarrow{AB}",
        ],
    ),    (
        "Logique et quantificateurs",
        &[
            "\\forall x \\in \\mathbb{R},\\ x^{2} \\geqslant 0",
            "\\nexists x \\in \\mathbb{Q},\\ x^{2} = 2",
            "\\exists!\\, x \\in \\mathbb{R},\\ e^{x} = 2",
            "\\forall x \\in \\mathbb{R},\\ \\exists n \\in \\mathbb{N},\\ n > x",
            "\\exists M \\in \\mathbb{R},\\ \\forall x \\in \\mathbb{R},\\ |f(x)| \\leqslant M",
            "\\forall y \\in F,\\ \\exists x \\in E,\\ f(x) = y",
            "\\forall (x, y) \\in E^{2},\\ f(x) = f(y) \\Rightarrow x = y",
            "\\forall \\varepsilon > 0,\\ \\exists N \\in \\mathbb{N},\\ \\forall n \\geqslant N,\\ |u_{n} - \\ell| < \\varepsilon",
            "\\forall \\varepsilon > 0,\\ \\exists \\delta > 0,\\ \\forall x \\in I,\\ |x - a| < \\delta \\Rightarrow |f(x) - f(a)| < \\varepsilon",
            "\\forall (a, b) \\in \\mathbb{R}^{2},\\ a < b \\Rightarrow \\exists q \\in \\mathbb{Q},\\ a < q < b",
            "\\forall n \\in \\mathbb{N},\\ n^{2} \\text{ pair} \\Leftrightarrow n \\text{ pair}",
            "\\forall x \\in \\mathbb{R}_{+}^{*},\\ \\ln x < x",
        ],
    ),    (
        "Function names, differentials and integral bounds",
        &[
            "\\int_{0}^{\\frac{\\pi}{2}}\\cos tdt = 1",
            "\\frac{1}{T}\\int_{0}^{T}\\cos(\\omega t)dt = 0",
            "\\int_{0}^{\\frac{\\pi}{2}}\\cos t\\,dt = 1",
            "\\int_{0}^{1}t\\,\\mathrm{d}t=\\frac{1}{2}",
            "\\int_{0}^{1}e^{t}\\, dt",
            "\\int_{a}^{b}f(\\theta)\\,d\\theta",
            "\\int f(x)dx+C",
            "\\int_{0}^{\\frac{\\pi}{2}}\\sin^{2}t\\,dt=\\frac{\\pi}{4}",
            "\\iint_{D}f(x,y)\\,dx\\,dy",
            "\\oint_{C}f\\,dz",
            "\\iiint_{V}f\\,dV",
            "\\sum_{k=1}^{\\frac{n}{2}}\\frac{1}{k}",
            "\\prod_{i=1}^{n}\\frac{1}{i}",
            "\\lim_{x\\to\\frac{\\pi}{2}}\\cos x=0",
            "2\\sin x\\cos x=\\sin(2x)",
            "\\ln x+\\exp x",
            "\\cos^{2}t",
            "a+d",
            "dt",
            "\\frac{dy}{dx}",
            "\\frac{\\mathrm{d}f}{\\mathrm{d}x}",
        ],
    ),
];
/// Categories drawn with their stroke order: a dot where each stroke
/// starts, its number and an arrow along it.
const DUCTUS: &[&str] = &[
    "Greek variants",
    "Logic and sets",
    "Greek letters, continued",
    "Number sets and more marks",
    "Logique et quantificateurs",
];

fn formulas() -> Vec<(&'static str, &'static str)> {
    SHEET
        .iter()
        .flat_map(|(category, list)| list.iter().map(move |latex| (*category, *latex)))
        .collect()
}

/// One handwritten formula as an SVG, or the engine's error.
fn ink(latex: &str, hand: FrenchHand, seed: u64, ductus: bool) -> String {
    let options = FormulaOptions {
        pen: hand.pen(),
        hand,
        ..FormulaOptions::default()
    };
    let gesture = match layout_formula_latex(latex, seed, &options) {
        Ok(gesture) => gesture,
        Err(error) => {
            return format!(
                "<span class=\"error\">{}</span>",
                escape(&format!("{error:?}"))
            )
        }
    };
    // The stroke-order block is drawn twice as large, to read the overlay.
    let px = if ductus { 2. * PX } else { PX };
    let points = &gesture.points;
    if points.is_empty() {
        return "<span class=\"error\">no ink</span>".into();
    }
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for p in points {
        (x0, x1, y0, y1) = (x0.min(p.x), x1.max(p.x), y0.min(p.y), y1.max(p.y));
    }
    let pad = 0.1;
    let (w, h) = ((x1 - x0 + 2. * pad) * px, (y1 - y0 + 2. * pad) * px);
    // Pen samples closer than half a pixel to the last one kept add nothing.
    let mut path = String::new();
    let mut last = (f64::MAX, f64::MAX);
    for (i, p) in points.iter().enumerate() {
        let (x, y) = ((p.x - x0 + pad) * px, (p.y - y0 + pad) * px);
        let end = points.get(i + 1).is_none_or(|q| q.pen_down == 0);
        if p.pen_down == 0 {
            let _ = write!(path, "M{x:.1} {y:.1}");
        } else if end || (x - last.0).hypot(y - last.1) >= 0.5 {
            let _ = write!(path, "L{x:.1} {y:.1}");
        } else {
            continue;
        }
        last = (x, y);
    }
    let baseline = (0. - y0 + pad) * px;
    let overlay = if ductus {
        order(points, |x, y| ((x - x0 + pad) * px, (y - y0 + pad) * px))
    } else {
        String::new()
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"0 0 {w:.1} {h:.1}\">\
<line class=\"base\" x1=\"0\" x2=\"{w:.1}\" y1=\"{baseline:.1}\" y2=\"{baseline:.1}\"/>\
<path d=\"{path}\"/>{overlay}</svg>"
    )
}

/// The stroke-order overlay: for each stroke, a dot at its start, its
/// number in writing order and an arrow a little way along it.
fn order(points: &[inkcommons_cursive::PenPoint], at: impl Fn(f64, f64) -> (f64, f64)) -> String {
    let mut strokes: Vec<Vec<(f64, f64)>> = Vec::new();
    for p in points {
        if p.pen_down == 0 || strokes.is_empty() {
            strokes.push(Vec::new());
        }
        strokes.last_mut().expect("a stroke").push(at(p.x, p.y));
    }
    let mut out = String::from("<g class=\"order\">");
    for (n, stroke) in strokes.iter().enumerate() {
        let (sx, sy) = stroke[0];
        let _ = write!(
            out,
            "<circle cx=\"{sx:.1}\" cy=\"{sy:.1}\" r=\"2.6\"/><text x=\"{:.1}\" y=\"{:.1}\">{}</text>",
            sx - 9.,
            sy - 3.,
            n + 1
        );
        // An arrow head at about a quarter of the stroke, along its direction.
        let length: Vec<f64> = stroke
            .windows(2)
            .scan(0., |s, w| {
                *s += (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
                Some(*s)
            })
            .collect();
        let Some(&total) = length.last() else {
            continue;
        };
        if total < 8. {
            continue;
        }
        let k = length.iter().position(|&l| l >= total * 0.28).unwrap_or(0) + 1;
        let j = length
            .iter()
            .position(|&l| l >= total * 0.28 - 4.)
            .unwrap_or(0);
        let ((ax, ay), (bx, by)) = (stroke[j], stroke[k]);
        let (dx, dy) = (bx - ax, by - ay);
        let norm = dx.hypot(dy).max(1e-9);
        let (ux, uy) = (dx / norm, dy / norm);
        let (tip, back) = ((bx, by), (bx - ux * 6., by - uy * 6.));
        let _ = write!(
            out,
            "<path class=\"arrow\" d=\"M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z\"/>",
            tip.0,
            tip.1,
            back.0 - uy * 3.,
            back.1 + ux * 3.,
            back.0 + uy * 3.,
            back.1 - ux * 3.
        );
    }
    out + "</g>"
}

/// The ink cells of every formula, hand and seed, one per line.
fn dump(hands: &[FrenchHand]) -> String {
    let mut out = String::new();
    for (i, (category, latex)) in formulas().iter().enumerate() {
        let ductus = DUCTUS.contains(category);
        for &hand in hands {
            for seed in SEEDS {
                let _ = writeln!(
                    out,
                    "{i}\t{}\t{seed}\t{}",
                    hand.name(),
                    ink(latex, hand, seed, ductus)
                );
            }
        }
    }
    out
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// MathML of a label of the maths vocabulary.
fn token(label: &str) -> String {
    let symbol = |s: &str| format!("<mo>{s}</mo>");
    match label {
        "\\sin" | "\\cos" | "\\tan" | "\\log" | "\\ln" | "\\exp" | "\\arcsin" | "\\arccos"
        | "\\arctan" | "\\sinh" | "\\cosh" | "\\tanh" | "\\cot" | "\\sec" | "\\csc" => {
            format!("<mi>{}</mi><mo>&#x2061;</mo>", &label[1..])
        }
        "\\lim" => "<mo movablelimits=\"true\">lim</mo>".into(),
        "\\sum" => symbol("∑"),
        "\\prod" => symbol("∏"),
        "\\int" => symbol("∫"),
        "\\iint" => symbol("∬"),
        "\\oint" => symbol("∮"),
        "\\setminus" => symbol("∖"),
        "\\Colon" => symbol("∷"),
        "\\nabla" => "<mi>∇</mi>".into(),
        "\\nsubset" => symbol("⊄"),
        "\\nsubseteq" => symbol("⊈"),
        "\\nsupset" => symbol("⊅"),
        "\\nsupseteq" => symbol("⊉"),
        "\\nless" => symbol("≮"),
        "\\ngtr" => symbol("≯"),
        "\\nleq" => symbol("≰"),
        "\\ngeq" => symbol("≱"),
        "\\napprox" => symbol("≉"),
        "\\nRightarrow" => symbol("⇏"),
        "\\nLeftrightarrow" => symbol("⇎"),
        // The letters themselves: browsers ignore `mathvariant`.
        "\\mathbb{N}" => "<mi>ℕ</mi>".into(),
        "\\mathbb{Z}" => "<mi>ℤ</mi>".into(),
        "\\mathbb{D}" => "<mi>𝔻</mi>".into(),
        "\\mathbb{Q}" => "<mi>ℚ</mi>".into(),
        "\\mathbb{R}" => "<mi>ℝ</mi>".into(),
        "\\mathbb{C}" => "<mi>ℂ</mi>".into(),
        "\\iiint" => symbol("∭"),
        "\\Rightarrow" => symbol("⇒"),
        "\\Leftarrow" => symbol("⇐"),
        "\\Leftrightarrow" => symbol("⇔"),
        "\\leftarrow" => symbol("←"),
        "\\leftrightarrow" => symbol("↔"),
        "\\mapsto" => symbol("↦"),
        "\\exists" => symbol("∃"),
        "\\nexists" => symbol("∄"),
        "\\forall" => symbol("∀"),
        "\\neg" => symbol("¬"),
        "\\in" => symbol("∈"),
        "\\notin" => symbol("∉"),
        "\\ni" => symbol("∋"),
        "\\notni" => symbol("∌"),
        "\\cup" => symbol("∪"),
        "\\cap" => symbol("∩"),
        "\\vee" => symbol("∨"),
        "\\subset" => symbol("⊂"),
        "\\supset" => symbol("⊃"),
        "\\subseteq" => symbol("⊆"),
        "\\supseteq" => symbol("⊇"),
        "\\complement" => symbol("∁"),
        "\\emptyset" => "<mi>∅</mi>".into(),
        "\\partial" => "<mi>∂</mi>".into(),
        "-" => symbol("−"),
        "\\pm" => symbol("±"),
        "\\times" => symbol("×"),
        "\\div" => symbol("÷"),
        "\\cdot" => symbol("⋅"),
        "\\circ" => symbol("∘"),
        "\\wedge" => symbol("∧"),
        "\\perp" => symbol("⊥"),
        "\\ast" => symbol("∗"),
        ":" => symbol(":"),
        ";" => symbol(";"),
        "\\lVert" | "\\rVert" => "<mo stretchy=\"false\">‖</mo>".into(),
        "'" => symbol("′"),
        "\\neq" => symbol("≠"),
        "\\leq" => symbol("⩽"),
        "\\geq" => symbol("⩾"),
        "\\approx" => symbol("≈"),
        "\\to" => symbol("→"),
        "\\{" => "<mo stretchy=\"false\">{</mo>".into(),
        "\\}" => "<mo stretchy=\"false\">}</mo>".into(),
        "<" => symbol("&lt;"),
        ">" => symbol("&gt;"),
        "(" | ")" | "[" | "]" | "|" => format!("<mo stretchy=\"false\">{label}</mo>"),
        "+" | "=" | "/" | "!" | "," | "." => symbol(label),
        _ if label.starts_with('\\') => {
            let greek = match &label[1..] {
                "infty" => "∞",
                "alpha" => "α",
                "beta" => "β",
                "gamma" => "γ",
                "delta" => "δ",
                "epsilon" => "ϵ",
                "varepsilon" => "ε",
                "theta" => "θ",
                "vartheta" => "ϑ",
                "lambda" => "λ",
                "mu" => "μ",
                "pi" => "π",
                "rho" => "ρ",
                "varrho" => "ϱ",
                "sigma" => "σ",
                "varsigma" => "ς",
                "tau" => "τ",
                "phi" => "ϕ",
                "varphi" => "φ",
                "varpi" => "ϖ",
                "psi" => "ψ",
                "zeta" => "ζ",
                "eta" => "η",
                "iota" => "ι",
                "kappa" => "κ",
                "varkappa" => "ϰ",
                "nu" => "ν",
                "xi" => "ξ",
                "upsilon" => "υ",
                "chi" => "χ",
                "omicron" => "ο",
                "Xi" => "Ξ",
                "Upsilon" => "Υ",
                "omega" => "ω",
                "Delta" => "Δ",
                "Gamma" => "Γ",
                "Theta" => "Θ",
                "Lambda" => "Λ",
                "Phi" => "Φ",
                "Psi" => "Ψ",
                "imath" => "ı",
                "jmath" => "ȷ",
                "Sigma" => "Σ",
                "Pi" => "Π",
                "Omega" => "Ω",
                other => other,
            };
            let variant = if greek.chars().next().is_some_and(char::is_uppercase) {
                " mathvariant=\"normal\""
            } else {
                ""
            };
            format!("<mi{variant}>{greek}</mi>")
        }
        _ if label.chars().all(|c| c.is_ascii_digit()) => format!("<mn>{label}</mn>"),
        _ => format!("<mi>{}</mi>", escape(label)),
    }
}

fn mathml_row(row: &[FormulaNode]) -> String {
    let mut out = String::from("<mrow>");
    let mut i = 0;
    while i < row.len() {
        // Brackets around a matrix stretch to it.
        let bracket = |node: &FormulaNode| match node {
            FormulaNode::Symbol {
                label,
                sub: None,
                sup: None,
            } if matches!(label.as_str(), "(" | ")" | "[" | "]" | "|") => Some(label.clone()),
            _ => None,
        };
        if let (Some(open), Some(grid), Some(close)) = (
            row.get(i).and_then(bracket),
            row.get(i + 1).and_then(matrix),
            row.get(i + 2).and_then(bracket),
        ) {
            out += &format!("<mrow><mo>{open}</mo>{grid}<mo>{close}</mo></mrow>");
            i += 3;
            continue;
        }
        out += &mathml(&row[i]);
        i += 1;
    }
    out + "</mrow>"
}

/// MathML of a matrix node, from its canonical LaTeX
/// (`\begin{matrix} a & b \\ c & d \end{matrix}`), or None for any other node.
fn matrix(node: &FormulaNode) -> Option<String> {
    let text = inkcommons_cursive::formula_latex(std::slice::from_ref(node));
    let inner = text
        .strip_prefix("\\begin{matrix}")?
        .strip_suffix("\\end{matrix}")?;
    let cell = |latex: &str| {
        parse_formula_latex(latex)
            .map(|r| mathml_row(&r))
            .unwrap_or_else(|_| "<mrow></mrow>".into())
    };
    let rows: String = inner
        .split(" \\\\ ")
        .map(|row| {
            let cells: String = row
                .split(" & ")
                .map(|c| format!("<mtd>{}</mtd>", cell(c.trim())))
                .collect();
            format!("<mtr>{cells}</mtr>")
        })
        .collect();
    Some(format!("<mtable>{rows}</mtable>"))
}

fn mathml(node: &FormulaNode) -> String {
    match node {
        FormulaNode::Symbol { label, sub, sup } => {
            let base = token(label);
            let limits = matches!(label.as_str(), "\\sum" | "\\prod" | "\\lim");
            let (under, over) = if limits {
                ("munder", "mover")
            } else {
                ("msub", "msup")
            };
            let both = if limits { "munderover" } else { "msubsup" };
            match (sub, sup) {
                (None, None) => base,
                (Some(s), None) => format!("<{under}>{base}{}</{under}>", mathml_row(s)),
                (None, Some(s)) => format!("<{over}>{base}{}</{over}>", mathml_row(s)),
                (Some(a), Some(b)) => {
                    format!("<{both}>{base}{}{}</{both}>", mathml_row(a), mathml_row(b))
                }
            }
        }
        FormulaNode::Fraction {
            numerator,
            denominator,
        } => format!(
            "<mfrac>{}{}</mfrac>",
            mathml_row(numerator),
            mathml_row(denominator)
        ),
        FormulaNode::Root {
            index,
            radicand,
            sub,
            sup,
        } => {
            let root = match index {
                Some(index) => format!(
                    "<mroot>{}{}</mroot>",
                    mathml_row(radicand),
                    mathml_row(index)
                ),
                None => format!("<msqrt>{}</msqrt>", mathml_row(radicand)),
            };
            match (sub, sup) {
                (None, None) => root,
                (Some(s), None) => format!("<msub>{root}{}</msub>", mathml_row(s)),
                (None, Some(s)) => format!("<msup>{root}{}</msup>", mathml_row(s)),
                (Some(a), Some(b)) => format!(
                    "<msubsup>{root}{}{}</msubsup>",
                    mathml_row(a),
                    mathml_row(b)
                ),
            }
        }
        // Marks over a group. Not named: older revisions built with
        // `--rev` have no such node.
        #[allow(unreachable_patterns)]
        other => matrix(other).unwrap_or_else(|| accent(other)),
    }
}

/// MathML of a mark over or under a group, from its canonical LaTeX
/// (`\vec { u } _ { x }`).
fn accent(node: &FormulaNode) -> String {
    let text = inkcommons_cursive::formula_latex(std::slice::from_ref(node));
    let tokens: Vec<&str> = text.split(' ').collect();
    // The groups after the label: {body}, then optional _ {sub} and ^ {sup}.
    let mut groups: Vec<(String, String)> = Vec::new();
    let mut i = 1;
    let mut kind = String::new();
    while i < tokens.len() {
        if tokens[i] == "_" || tokens[i] == "^" {
            kind = tokens[i].into();
            i += 1;
            continue;
        }
        let mut depth = 0;
        let start = i;
        while i < tokens.len() {
            depth += (tokens[i] == "{") as i32 - (tokens[i] == "}") as i32;
            i += 1;
            if depth == 0 {
                break;
            }
        }
        let inner = tokens[start + 1..i - 1].join(" ");
        groups.push((std::mem::take(&mut kind), inner));
    }
    let row = |latex: &str| {
        parse_formula_latex(latex)
            .map(|r| mathml_row(&r))
            .unwrap_or_else(|_| "<mrow></mrow>".into())
    };
    let body = groups.first().map(|(_, b)| row(b)).unwrap_or_default();
    let (mark, under) = match tokens[0] {
        "\\overleftarrow" => ("←", false),
        "\\overline" => ("‾", false),
        "\\underline" => ("_", true),
        "\\bar" => ("¯", false),
        "\\hat" => ("^", false),
        "\\tilde" => ("~", false),
        "\\dot" => ("˙", false),
        "\\ddot" => ("¨", false),
        _ => ("→", false),
    };
    let stretchy = if matches!(tokens[0], "\\vec" | "\\bar" | "\\dot" | "\\ddot") {
        "false"
    } else {
        "true"
    };
    let base = if under {
        format!("<munder accentunder=\"true\">{body}<mo stretchy=\"true\">{mark}</mo></munder>")
    } else {
        format!("<mover accent=\"true\">{body}<mo stretchy=\"{stretchy}\">{mark}</mo></mover>")
    };
    let sub = groups.iter().find(|(k, _)| k == "_").map(|(_, g)| row(g));
    let sup = groups.iter().find(|(k, _)| k == "^").map(|(_, g)| row(g));
    match (sub, sup) {
        (None, None) => base,
        (Some(a), None) => format!("<msub>{base}{a}</msub>"),
        (None, Some(b)) => format!("<msup>{base}{b}</msup>"),
        (Some(a), Some(b)) => format!("<msubsup>{base}{a}{b}</msubsup>"),
    }
}

fn reference(latex: &str) -> String {
    match parse_formula_latex(latex) {
        Ok(row) => format!(
            "<math display=\"block\" alttext=\"{}\">{}</math>",
            escape(latex),
            mathml_row(&row)
        ),
        Err(error) => format!(
            "<span class=\"error\">{}</span>",
            escape(&format!("{error:?}"))
        ),
    }
}

/// Ink cells of one revision: (formula, hand, seed) → SVG or error.
type Cells = std::collections::HashMap<(usize, String, u64), String>;

fn parse_dump(text: &str) -> Cells {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(4, '\t');
            let i = parts.next()?.parse().ok()?;
            let hand = parts.next()?.to_string();
            let seed = parts.next()?.parse().ok()?;
            Some(((i, hand, seed), parts.next()?.to_string()))
        })
        .collect()
}

fn run(command: &mut Command) -> Result<Vec<u8>, String> {
    let output = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{command:?} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output.stdout)
}

/// Build this example at `rev` and return its cells and short commit.
fn cells_at(rev: &str, hands: &[String], work: &Path) -> Result<(Cells, String), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let commit = String::from_utf8_lossy(&run(Command::new("git").current_dir(root).args([
        "rev-parse",
        "--short",
        &format!("{rev}^{{commit}}"),
    ]))?)
    .trim()
    .to_string();
    let tree = work.join(format!("rev-{commit}"));
    if !tree.join("Cargo.toml").exists() {
        std::fs::create_dir_all(&tree).map_err(|e| e.to_string())?;
        let archive = run(Command::new("git").current_dir(root).args([
            "archive",
            &commit,
            "src",
            "examples",
            "Cargo.toml",
            "Cargo.lock",
            "LICENSE",
        ]))?;
        let mut tar = Command::new("tar")
            .args(["-x", "-C"])
            .arg(&tree)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        std::io::Write::write_all(tar.stdin.as_mut().unwrap(), &archive)
            .map_err(|e| e.to_string())?;
        if !tar.wait().map_err(|e| e.to_string())?.success() {
            return Err("tar failed".into());
        }
    }
    std::fs::copy(
        root.join("examples/review_sheet.rs"),
        tree.join("examples/review_sheet.rs"),
    )
    .map_err(|e| e.to_string())?;
    let mut command = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    command
        .current_dir(&tree)
        .env("CARGO_TARGET_DIR", work.join(format!("target-{commit}")))
        .args([
            "run",
            "--quiet",
            "--release",
            "--example",
            "review_sheet",
            "--",
            "--dump",
        ]);
    for hand in hands {
        command.args(["--hand", hand]);
    }
    let text = String::from_utf8(run(&mut command)?).map_err(|e| e.to_string())?;
    Ok((parse_dump(&text), commit))
}

fn hand_by_name(name: &str) -> Option<FrenchHand> {
    (0..32)
        .filter_map(FrenchHand::from_id)
        .find(|hand| hand.name() == name)
}

const STYLE: &str = "
@page { size: A4 landscape; margin: 10mm; }
body { font: 12px/1.35 system-ui, sans-serif; color: #1a1a1a; margin: 16px; }
h1 { font-size: 20px; margin: 0 0 4px; }
h2 { font-size: 16px; margin: 18px 0 6px; break-after: avoid; }
p.meta { color: #555; margin: 0 0 8px; }
table { border-collapse: collapse; width: 100%; }
th, td { border: 1px solid #ccc; padding: 4px 6px; vertical-align: top; }
th { background: #f3f3f3; text-align: left; }
tr { break-inside: avoid; }
td.n { font-weight: 700; white-space: nowrap; }
td.latex code { font-size: 11px; word-break: break-all; }
td.ref math { font-family: 'STIX Two Math', math; font-size: 20px; }
.inks { display: grid; grid-template-columns: repeat(2, auto); justify-content: start; gap: 6px 14px; }
figure { margin: 0; }
figcaption { font-size: 10px; color: #666; }
svg { max-width: 240px; height: auto; display: block; }
svg path { fill: none; stroke: #111; stroke-width: 1.3; stroke-linecap: round; stroke-linejoin: round; }
svg line.base { stroke: #9cc3e6; stroke-width: 0.6; }
.order circle { fill: #c0392b; }
.order text { font: 9px sans-serif; fill: #c0392b; }
svg path.arrow { fill: #c0392b; stroke: none; }
.error { color: #b00020; font-size: 11px; }
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| -> Vec<String> {
        args.windows(2)
            .filter(|w| w[0] == flag)
            .map(|w| w[1].clone())
            .collect()
    };
    let mut hands = value("--hand");
    if hands.is_empty() {
        hands = vec!["connected".into(), "manuscript".into()];
    }
    let parsed: Vec<FrenchHand> = hands
        .iter()
        .map(|name| hand_by_name(name).unwrap_or_else(|| panic!("unknown hand {name}")))
        .collect();
    if args.iter().any(|a| a == "--dump") {
        print!("{}", dump(&parsed));
        return;
    }
    let out = PathBuf::from(
        value("--out")
            .pop()
            .unwrap_or_else(|| "review-sheet".into()),
    );
    std::fs::create_dir_all(&out).expect("output directory");
    let revs = value("--rev");
    let mut columns: Vec<(String, Cells)> = Vec::new();
    if revs.is_empty() {
        columns.push(("this build".into(), parse_dump(&dump(&parsed))));
    } else {
        let work = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/review-sheet");
        for rev in &revs {
            eprintln!("building {rev}…");
            let (cells, commit) = cells_at(rev, &hands, &work).unwrap_or_else(|e| panic!("{e}"));
            columns.push((format!("{rev} ({commit})"), cells));
        }
    }
    let font = value("--font").pop().map(|path| {
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        format!(
            "@font-face {{ font-family: 'STIX Two Math'; src: url(data:font/woff2;base64,{}) format('woff2'); }}",
            base64(&bytes)
        )
    });
    let list = formulas();
    let mut html = String::new();
    let _ = write!(
        html,
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>Formula review sheet</title>\
<style>{}{STYLE}</style></head><body><h1>Formula review sheet</h1>\
<p class=\"meta\">{} formulas · seeds {} · hands: {} · columns: {}. The blue line is the formula's baseline.</p>",
        font.unwrap_or_default(),
        list.len(),
        SEEDS.map(|s| s.to_string()).join(", "),
        escape(&hands.join(", ")),
        escape(&columns.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(" | ")),
    );
    let mut current = "";
    for (i, (category, latex)) in list.iter().enumerate() {
        if *category != current {
            if !current.is_empty() {
                html += "</table>";
            }
            current = category;
            let _ = write!(
                html,
                "<h2>{}</h2><table><tr><th>#</th><th>LaTeX</th><th>Reference</th>",
                escape(category)
            );
            for (name, _) in &columns {
                let _ = write!(html, "<th>{}</th>", escape(name));
            }
            html += "</tr>";
        }
        let _ = write!(
            html,
            "<tr><td class=\"n\">#{}</td><td class=\"latex\"><code>{}</code></td><td class=\"ref\">{}</td>",
            i + 1,
            escape(latex),
            reference(latex)
        );
        for (_, cells) in &columns {
            html += "<td><div class=\"inks\">";
            for hand in &hands {
                for seed in SEEDS {
                    let cell = cells
                        .get(&(i, hand.clone(), seed))
                        .map(String::as_str)
                        .unwrap_or("<span class=\"error\">missing</span>");
                    let _ = write!(
                        html,
                        "<figure>{cell}<figcaption>{} · seed {seed}</figcaption></figure>",
                        escape(hand)
                    );
                }
            }
            html += "</div></td>";
        }
        html += "</tr>";
    }
    html += "</table></body></html>\n";
    let page = out.join("review-sheet.html");
    std::fs::write(&page, html).expect("write the sheet");
    println!("{}", page.display());
    if args.iter().any(|a| a == "--pdf") {
        let chrome = value("--chrome")
            .pop()
            .or_else(|| std::env::var("CHROME").ok())
            .unwrap_or_else(|| "chromium".into());
        let pdf = out.join("review-sheet.pdf");
        let page = std::fs::canonicalize(&page).expect("sheet path");
        run(Command::new(&chrome).args([
            "--headless",
            "--no-sandbox",
            "--disable-gpu",
            "--no-pdf-header-footer",
            &format!("--print-to-pdf={}", pdf.display()),
            &format!("file://{}", page.display()),
        ]))
        .unwrap_or_else(|e| panic!("{e}"));
        println!("{}", pdf.display());
    }
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &b)| n | (b as u32) << (16 - 8 * i));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(TABLE[(n >> (18 - 6 * i)) as usize & 63] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
