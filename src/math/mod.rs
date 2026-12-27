//! Handwritten mathematical formulas: symbol paths with stroke-order
//! variants, a two-dimensional layout, and for every symbol its strokes and
//! its relation to the other symbols.
//!
//! The input is a layout tree whose labels are the canonical LaTeX tokens of
//! the InkCommons maths vocabulary v1 (`x`, `2`, `+`, `\alpha`, `\sum`…).
//! Symbols are numbered in reading order: each node, then its index or
//! numerator, then its radicand or denominator, then its subscript and
//! superscript. `PenPoint::letter` holds that number. Every symbol starts
//! with a pen lift, so each stroke belongs to exactly one symbol. The
//! writing order can differ from the reading order, for example when the
//! fraction bar is drawn before the numerator.

mod glyphs;
mod latex;

pub use latex::{formula_latex, parse_formula_latex, LatexError};

use std::collections::HashMap;

use crate::handwriting::{dynamics, plan_latin};
use crate::school::{LeadIn, LetterForms, RForm, SForm, SchoolFeatures, ZForm};
use crate::{
    CursiveOptions, FrenchHand, FrenchStyle, LayoutError, MarkSchedule, OrnateCapitals, PenPoint,
    Writer,
};

/// Height of a lowercase body in output units, as in the text layout.
pub const FORMULA_X_HEIGHT: f64 = 0.42;
const H: f64 = FORMULA_X_HEIGHT;
/// One unit of the glyph grid.
const K: f64 = H / 10.;
/// The maths axis: the middle of the `=` bars (grid rows 3 and 7), where
/// fraction bars and the centre of large operators sit.
const AXIS: f64 = -H / 2.;
/// Height of a digit above the baseline.
const DIGIT: f64 = 1.7 * H;
/// Height of a capital letter above the baseline, a little over a digit.
const CAPITAL: f64 = 1.7 * H;
/// Shear of a formula, smaller than in running text: formulas stand upright.
const FORMULA_SLANT: f64 = 0.0;
/// Space between two symbols of a row, and the extra room on each side of
/// relations and of binary operators, in x-heights.
const GAP: f64 = 0.5;
const RELATION_SPACE: f64 = 0.65;
const OPERATOR_SPACE: f64 = 0.34;
const SEMICOLON_SPACE: f64 = 0.2;
/// Room after a comma that ends a clause (`∀ x ∈ ℝ, x² ⩾ 0`) or separates
/// a pair (`(x, y)`), as a word space in French. A decimal comma, between
/// two digits, gets none.
const COMMA_SPACE: f64 = 0.55;
/// Room on each side of a word of running text (`n \text{ pair}`).
const WORD_SPACE: f64 = 0.6;
/// Extra room between a value and its unit (`0,25 s`, `6 V`), in
/// x-heights: a clear space, wider than between digits, a little narrower
/// than around a relation.
const UNIT_SPACE: f64 = 0.55;
/// Extra room inside a pair of delimiters, in x-heights.
const DELIMITER_INSIDE: f64 = -0.13;
/// Clearance between the top of a base and the baseline of its
/// superscript, in x-heights. A base lower than the x-height counts as
/// reaching it, so after a lowercase letter the superscript sits 1.2 x up.
const SUP_CLEAR: f64 = 0.2;
/// Baseline of a subscript below the baseline, in x-heights.
const SUB_DROP: f64 = 0.65;
/// Horizontal room between the right edge of a base's ink and its
/// superscript or subscript, in x-heights.
const SUP_GAP: f64 = 0.1;
const SUB_GAP: f64 = 0.46;
/// Room between a fraction bar and its numerator or denominator, and the
/// bar's length beyond the wider part, in x-heights. The bar lies on the
/// maths axis.
const FRACTION_GAP: f64 = 0.6;
const FRACTION_OVERHANG: f64 = 0.44;
/// Largest random shift of a numerator or denominator off the centre of
/// its bar, in x-heights.
const FRACTION_JITTER: f64 = 0.05;
/// Width of an empty box (an empty numerator, script or radicand, or a
/// formula editor's placeholder), in x-heights.
const BLANK_WIDTH: f64 = 0.8;
/// Integral bounds hug the ends of the sign, as in handwriting: the upper
/// bound just above the top hook, starting a little left of its end so
/// that it sits slightly right of it; the lower bound just below the foot,
/// starting a little right of its end. Clearance and offsets in x-heights.
const INTEGRAL_BOUND_CLEAR: f64 = 0.14;
const INTEGRAL_UPPER_X: f64 = -0.05;
const INTEGRAL_LOWER_X: f64 = 0.12;
/// Lean of the integral sign once written: nearly upright, the tangent of
/// 7 degrees from the vertical. A pen that leans more keeps its own lean.
const INTEGRAL_LEAN: f64 = 0.1228;
/// Room above the content of a radical, superscripts included, to its bar.
const ROOT_CLEAR: f64 = 0.3;
/// Space between a differential d and its variable (d x), in x-heights.
const DIFFERENTIAL_GAP: f64 = 0.23;
/// A thin space before a differential d, on top of the gap between symbols,
/// in x-heights: `\\,` written or not (`t dt` as `tdt`). `\\!` never
/// brings ink closer than the gap.
const DIFFERENTIAL_SPACE: f64 = 0.75;
/// Room between a function name and its argument (`cos t`, not `cost`),
/// and before the name after a letter or a digit (`2 sin x`), on top of the
/// gap between symbols, in x-heights. None before a bracket.
const FUNCTION_SPACE: f64 = 0.55;
/// A prime: its gap from the base's ink, how far its top sits below the
/// top of a tall base, and the highest its top sits over a short base, in
/// x-heights.
const PRIME_GAP: f64 = 0.12;
const PRIME_DROP: f64 = 0.1;
const PRIME_TOP: f64 = 1.6;
/// Marks over a group: the gap between the group's ink and the mark (an
/// arrow's lower barb), a short vector
/// arrow's margin past its letter and least half-length, the overhang of a
/// long arrow or line, and an arrow head's length, in x-heights.
const ACCENT_GAP: f64 = 0.25;
const VEC_MARGIN: f64 = 0.12;
const VEC_HALF: f64 = 0.4;
const ACCENT_OVERHANG: f64 = 0.06;
const ARROW_HEAD: f64 = 0.3;
/// The integral sign spans its integrand and any fraction of its row
/// (`1/T ∫…`), from a little above their top to a little below their
/// bottom, and at least from INTEGRAL_TOP above the baseline to
/// INTEGRAL_BOTTOM below it, in x-heights: as tall as a fraction of two
/// digits with some room, as handwritten on ruled paper. Its width grows
/// with its height.
const INTEGRAL_TOP: f64 = 3.0;
const INTEGRAL_BOTTOM: f64 = 1.65;
const INTEGRAL_OVER: f64 = 0.45;
const INTEGRAL_UNDER: f64 = 0.5;
const INTEGRAL_WIDEN: f64 = 1.0;
/// A fraction inside a script or a bound is smaller again than its
/// script, and closer to its bar.
const SCRIPT_FRACTION: f64 = 0.78;
const SCRIPT_FRACTION_GAP: f64 = 0.55;
/// Delimiters: default top and bottom, and the room around their content,
/// in x-heights.
const DELIMITER_TOP: f64 = 1.9;
const DELIMITER_BOTTOM: f64 = 0.65;
const DELIMITER_PAD: f64 = 0.15;
/// Output sampling step, close to the text layout's density.
const STEP: f64 = 0.008;
const MAX_SYMBOLS: usize = 512;
const MAX_DEPTH: usize = 16;
/// The habit of writing every vector arrow at the end of the formula.
const ARROWS_LATE: &str = "arrows at the end";
/// The marks over a letter: a hat's height, a tilde's swing, the gap
/// between the two dots of `\ddot`, in x-heights.
const HAT_HEIGHT: f64 = 0.32;
const TILDE_SWING: f64 = 0.12;
const DOT_GAP: f64 = 0.3;
/// Cells of a matrix at most.
const MAX_CELLS: usize = 64;
/// Space between the rows of a matrix, ink to ink, and between its
/// columns, in x-heights.
const MATRIX_ROW_GAP: f64 = 0.6;
const MATRIX_COLUMN_GAP: f64 = 1.6;
/// Baseline to baseline of a matrix's rows at least, in x-heights.
const MATRIX_PITCH: f64 = 2.3;
/// Extra room between a matrix and its brackets, in x-heights.
const MATRIX_BRACKET_PAD: f64 = 0.3;

/// One node of a formula's layout tree. Rows are slices of nodes and are
/// never empty.
#[derive(Clone, Debug, PartialEq)]
pub enum FormulaNode {
    /// A symbol with optional subscript and superscript (limits for
    /// `\sum`, `\prod` and `\lim`).
    Symbol {
        label: String,
        sub: Option<Vec<FormulaNode>>,
        sup: Option<Vec<FormulaNode>>,
    },
    Fraction {
        numerator: Vec<FormulaNode>,
        denominator: Vec<FormulaNode>,
    },
    /// A root sign with an optional index, and optional scripts.
    Root {
        index: Option<Vec<FormulaNode>>,
        radicand: Vec<FormulaNode>,
        sub: Option<Vec<FormulaNode>>,
        sup: Option<Vec<FormulaNode>>,
    },
    /// A mark over or under a group, written after it: `\vec`,
    /// `\overrightarrow`, `\overleftarrow`, `\overline` or `\underline`,
    /// with optional scripts on the whole (`\vec{e}_x`).
    Accent {
        label: String,
        body: Vec<FormulaNode>,
        sub: Option<Vec<FormulaNode>>,
        sup: Option<Vec<FormulaNode>>,
    },
    /// A grid of cells, row by row, without its delimiters: the LaTeX
    /// reader puts `(` and `)` around a `pmatrix`, so they stretch to it
    /// like any bracket. A column vector is one cell per row. Cells are
    /// written row by row, left to right; an empty cell is an empty box.
    Matrix { rows: Vec<Vec<Vec<FormulaNode>>> },
}

impl FormulaNode {
    /// A symbol without scripts.
    pub fn symbol(label: &str) -> Self {
        FormulaNode::Symbol {
            label: label.to_string(),
            sub: None,
            sup: None,
        }
    }
}

/// Spatial relation from a parent symbol to a child symbol, as in symbol
/// label graphs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormulaRelation {
    Right,
    Sup,
    Sub,
    Above,
    Below,
    Inside,
}

impl FormulaRelation {
    /// Name used in label graph files.
    pub fn name(self) -> &'static str {
        match self {
            Self::Right => "Right",
            Self::Sup => "Sup",
            Self::Sub => "Sub",
            Self::Above => "Above",
            Self::Below => "Below",
            Self::Inside => "Inside",
        }
    }
}

/// A symbol of the output. `variant` is the stroke-order variant used, 0
/// being the default. For a fraction bar, 1 means the bar was drawn before
/// the numerator. For a root, 1 means its bar was added after the radicand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaSymbol {
    pub label: String,
    pub variant: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormulaEdge {
    pub parent: u32,
    pub child: u32,
    pub relation: FormulaRelation,
}

/// Pen samples in writing order, with symbols in reading order and the
/// relations between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormulaGesture {
    pub points: Vec<PenPoint>,
    pub symbols: Vec<FormulaSymbol>,
    pub edges: Vec<FormulaEdge>,
}

/// How stroke-order variants are chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ductus {
    /// The first, teaching variant of every symbol.
    Default,
    /// A variant chosen per symbol from the seed.
    Seeded,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormulaOptions {
    pub pen: CursiveOptions,
    pub hand: FrenchHand,
    pub ductus: Ductus,
    /// Size of scripts and limits relative to their base, from 0.4 to 1.
    pub script_scale: f64,
    /// Write capital letters with their ornate school forms. Maths and
    /// physics mostly use plain capitals, the default.
    pub ornate_capitals: bool,
    /// Share of formulas, from 0 to 1, whose t is written with its bar
    /// joined to its stem in one stroke (`glyphs::joined`). The choice is
    /// drawn from the seed apart from every other draw, so a formula whose
    /// t keeps the cursive form is the same as without the option. At 0,
    /// the default, nothing is drawn and the output is unchanged.
    pub joined_t: f64,
    /// Share of formulas, from 0 to 1, whose ≤ and ≥ (and ≰, ≱) are the
    /// straight forms with a horizontal bar instead of the slanted ⩽ and ⩾
    /// of school maths (`glyphs::straight`). One choice per formula, drawn
    /// from the seed apart from every other draw, as for `joined_t`. At 0,
    /// the default, every ≤ and ≥ is slanted.
    pub straight_leq: f64,
}

impl Default for FormulaOptions {
    fn default() -> Self {
        Self {
            pen: CursiveOptions {
                slant: FORMULA_SLANT,
                ..CursiveOptions::default()
            },
            hand: FrenchHand::Connected,
            ductus: Ductus::Seeded,
            script_scale: 0.58,
            ornate_capitals: false,
            joined_t: 0.,
            straight_leq: 0.,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum FormulaError {
    EmptyRow,
    UnsupportedSymbol(String),
    TooDeep,
    TooLarge,
    InvalidOptions,
    Layout(LayoutError),
    /// The LaTeX source could not be read (`layout_formula_latex`).
    Latex(LatexError),
}

impl From<LayoutError> for FormulaError {
    fn from(error: LayoutError) -> Self {
        FormulaError::Layout(error)
    }
}

/// Labels of every symbol the layout can write.
pub fn formula_labels() -> impl Iterator<Item = &'static str> {
    const DELIMITERS: [&str; 7] = ["(", ")", "[", "]", "\\{", "\\}", "|"];
    const OTHERS: [&str; 30] = [
        "\\sqrt", "\\sum", "\\prod", "\\int", "\\lim", "\\sin", "\\cos", "\\tan", "\\log", "\\ln",
        "\\exp", "/", "!", ",", ".", "+", "-", "\\pm", "\\times", "\\div", "\\cdot", "'", "=",
        "\\neq", "<", ">", "\\leq", "\\geq", "\\approx", "\\to",
    ];
    const GREEK: [&str; 19] = [
        "\\infty",
        "\\alpha",
        "\\beta",
        "\\gamma",
        "\\delta",
        "\\epsilon",
        "\\theta",
        "\\lambda",
        "\\mu",
        "\\pi",
        "\\rho",
        "\\sigma",
        "\\tau",
        "\\phi",
        "\\omega",
        "\\Delta",
        "\\Sigma",
        "\\Pi",
        "\\Omega",
    ];
    const ALNUM: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    (0..ALNUM.len())
        .map(|i| &ALNUM[i..i + 1])
        .chain(GREEK)
        .chain(OTHERS)
        .chain(DELIMITERS)
}

/// Forms the layout also writes beyond the vocabulary v1: the variant
/// Greek letters, each with its own handwritten shape, the Greek letters of
/// the vocabulary v2 draft, the composition ring `\circ`, and the vector
/// notation of the v2 draft: marks over a group (`\vec`, `\overrightarrow`…),
/// `\wedge`, `\perp`, the norm bars `\lVert` and `\rVert`, the dotless
/// `\imath` and `\jmath`, `;`, `:` and `\ast`, and the logic, set and
/// calculus symbols of the v2 draft (`\Rightarrow`, `\exists`, `\in`,
/// `\cup`, `\subset`, `\partial`, `\iint`, `\arcsin`…). None of these is in v1, so
/// synthetic training data leaves them out until the vocabulary has their
/// classes. A variant's
/// symbol keeps the label of its letter in v1 (`formula_truth`), so
/// `\varphi` is written φ and labelled `\phi`, the same class as the closed
/// ϕ of `\phi`.
const FORMS: &[&str] = &[
    "\\varepsilon",
    "\\vartheta",
    "\\varphi",
    "\\varpi",
    "\\varrho",
    "\\varsigma",
    "\\psi",
    "\\Gamma",
    "\\Theta",
    "\\Lambda",
    "\\Phi",
    "\\Psi",
    "\\circ",
    "\\vec",
    "\\overrightarrow",
    "\\overleftarrow",
    "\\overline",
    "\\underline",
    "\\wedge",
    "\\perp",
    "\\lVert",
    "\\rVert",
    "\\imath",
    "\\jmath",
    "\\ast",
    ";",
    ":",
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
    "\\zeta",
    "\\eta",
    "\\iota",
    "\\kappa",
    "\\varkappa",
    "\\nu",
    "\\xi",
    "\\upsilon",
    "\\chi",
    "\\omicron",
    "\\ell",
    "\\Xi",
    "\\Upsilon",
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
    "\\bar",
    "\\hat",
    "\\tilde",
    "\\dot",
    "\\ddot",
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
    "Ɛ",
];

/// The word of a `\\text{word}` label: letters only, as the cursive
/// text engine writes them, joined.
pub fn text_word(label: &str) -> Option<&str> {
    let word = label.strip_prefix("\\text{")?.strip_suffix('}')?;
    (!word.is_empty() && word.chars().count() <= 32 && word.chars().all(char::is_alphabetic))
        .then_some(word)
}

/// The letter of a unit form, `\mathrm{s}` → `s`: a Latin letter, `\mu`
/// or `\Omega` set as a unit after a number. The LaTeX reader writes the
/// units it finds this way (`parse_formula_latex`). The layout leaves a
/// space before a run of units and writes their Latin letters upright and
/// unjoined; the symbol keeps the letter's label (`formula_truth`).
fn unit_letter(form: &str) -> Option<&str> {
    let letter = form.strip_prefix("\\mathrm{")?.strip_suffix('}')?;
    ((letter.len() == 1 && letter.as_bytes()[0].is_ascii_alphabetic())
        || matches!(letter, "\\mu" | "\\Omega"))
    .then_some(letter)
}

/// Every label the layout accepts in a tree: `formula_labels` and the
/// variant forms and extra Greek letters it can draw.
pub fn formula_forms() -> impl Iterator<Item = &'static str> {
    formula_labels().chain(FORMS.iter().copied())
}

/// The label a symbol drawn as `form` gets in the output: the vocabulary v1
/// letter for a variant form (`\varphi` → `\phi`) or a unit
/// (`\mathrm{s}` → `s`), else `form` itself.
pub fn formula_truth(form: &str) -> &str {
    match form {
        "\\varepsilon" => "\\epsilon",
        "\\vartheta" => "\\theta",
        "\\varphi" => "\\phi",
        "\\varpi" => "\\pi",
        "\\varrho" => "\\rho",
        "\\varsigma" => "\\sigma",
        // ο is an o, written round and on its own.
        "\\omicron" => "o",
        // A unit is labelled as its letter: `\mathrm{s}` → `s`.
        other => unit_letter(other).unwrap_or(other),
    }
}

/// Write a formula by hand. The same tree, seed and options give the same
/// gesture.
pub fn layout_formula(
    row: &[FormulaNode],
    seed: u64,
    options: &FormulaOptions,
) -> Result<FormulaGesture, FormulaError> {
    if !options.pen.valid()
        || !(0.4..=1.0).contains(&options.script_scale)
        || !(0.0..=1.0).contains(&options.joined_t)
        || !(0.0..=1.0).contains(&options.straight_leq)
    {
        return Err(FormulaError::InvalidOptions);
    }
    let mut numbering = Numbering::default();
    let tree = numbering.row(row, 0)?;
    let mut layout = Layout {
        options,
        seed,
        random: seed ^ 0x9e37_79b9_7f4a_7c15,
        habits: HashMap::new(),
        symbols: numbering.symbols,
        forms: numbering.forms,
        script: 0,
        span: None,
    };
    let mut formula = layout.row(&tree, 1.)?;
    formula.translate(-formula.x0, 0.);
    // Some writers add every vector arrow once the formula is written.
    let forms = layout.forms.clone();
    let arrow = |item: &Item| is_arrow_mark(&forms[item.symbol as usize]);
    if formula.items.iter().any(arrow) && layout.habit(ARROWS_LATE, 2) == 1 {
        let (arrows, rest): (Vec<Item>, Vec<Item>) =
            formula.items.into_iter().partition(|item| arrow(item));
        formula.items = rest.into_iter().chain(arrows).collect();
    }
    let mut points = Vec::new();
    for item in formula.items {
        for (i, &(x, y)) in item.points.iter().enumerate() {
            points.push(PenPoint {
                x,
                y,
                letter: item.symbol,
                pen_down: (i > 0) as u8,
                ..Default::default()
            });
        }
    }
    dynamics(&mut points, &options.pen, options.hand, Writer::default());
    Ok(FormulaGesture {
        points,
        symbols: layout.symbols,
        edges: numbering.edges,
    })
}

/// Write a formula given as LaTeX (see `parse_formula_latex`). The same
/// source, seed and options give the same gesture.
pub fn layout_formula_latex(
    source: &str,
    seed: u64,
    options: &FormulaOptions,
) -> Result<FormulaGesture, FormulaError> {
    let row = parse_formula_latex(source).map_err(FormulaError::Latex)?;
    layout_formula(&row, seed, options)
}

// Numbering: reading order, labels and relations, before any geometry.

enum Numbered {
    Symbol {
        index: u32,
        sub: Option<Vec<Numbered>>,
        sup: Option<Vec<Numbered>>,
    },
    Fraction {
        index: u32,
        numerator: Vec<Numbered>,
        denominator: Vec<Numbered>,
    },
    Root {
        index: u32,
        root_index: Option<Vec<Numbered>>,
        radicand: Vec<Numbered>,
        sub: Option<Vec<Numbered>>,
        sup: Option<Vec<Numbered>>,
    },
    Accent {
        index: u32,
        body: Vec<Numbered>,
        sub: Option<Vec<Numbered>>,
        sup: Option<Vec<Numbered>>,
    },
    /// `head` is the first symbol of the first cell that has one.
    Matrix {
        head: u32,
        rows: Vec<Vec<Vec<Numbered>>>,
    },
}

impl Numbered {
    fn head(&self) -> u32 {
        match self {
            Numbered::Symbol { index, .. }
            | Numbered::Fraction { index, .. }
            | Numbered::Root { index, .. }
            | Numbered::Accent { index, .. } => *index,
            Numbered::Matrix { head, .. } => *head,
        }
    }
}

#[derive(Default)]
struct Numbering {
    symbols: Vec<FormulaSymbol>,
    /// The form drawn for each symbol, `\varphi` for a `\phi` written φ.
    forms: Vec<String>,
    edges: Vec<FormulaEdge>,
}

/// ∫, ∬ and ∭: bounds at the foot and the hook, a d spaced before.
fn is_integral(label: &str) -> bool {
    matches!(label, "\\int" | "\\iint" | "\\iiint" | "\\oint")
}

fn takes_limits(label: &str) -> bool {
    matches!(label, "\\sum" | "\\prod" | "\\lim")
}

fn is_delimiter(label: &str) -> bool {
    matches!(
        label,
        "(" | ")" | "[" | "]" | "\\{" | "\\}" | "|" | "\\lVert" | "\\rVert"
    )
}

/// Marks written over or under a group (`FormulaNode::Accent`).
fn is_accent(label: &str) -> bool {
    matches!(
        label,
        "\\vec"
            | "\\overrightarrow"
            | "\\overleftarrow"
            | "\\overline"
            | "\\underline"
            | "\\bar"
            | "\\hat"
            | "\\tilde"
            | "\\dot"
            | "\\ddot"
    )
}

/// Marks that are arrows: written with the group, or all at the end of
/// the formula by a writer who adds the arrows last.
fn is_arrow_mark(label: &str) -> bool {
    matches!(label, "\\vec" | "\\overrightarrow" | "\\overleftarrow")
}

impl Numbering {
    fn push(&mut self, label: &str) -> Result<u32, FormulaError> {
        if self.symbols.len() >= MAX_SYMBOLS {
            return Err(FormulaError::TooLarge);
        }
        self.symbols.push(FormulaSymbol {
            label: formula_truth(label).to_string(),
            variant: 0,
        });
        self.forms.push(label.to_string());
        Ok(self.symbols.len() as u32 - 1)
    }

    fn link(&mut self, parent: u32, child: u32, relation: FormulaRelation) {
        self.edges.push(FormulaEdge {
            parent,
            child,
            relation,
        });
    }

    fn row(&mut self, nodes: &[FormulaNode], depth: usize) -> Result<Vec<Numbered>, FormulaError> {
        // Only the formula itself must not be empty: an empty numerator,
        // script, radicand or bound is an empty box, left blank.
        if nodes.is_empty() && depth == 0 {
            return Err(FormulaError::EmptyRow);
        }
        if depth > MAX_DEPTH {
            return Err(FormulaError::TooDeep);
        }
        let mut out: Vec<Numbered> = Vec::with_capacity(nodes.len());
        for node in nodes {
            let numbered = self.node(node, depth)?;
            if let Some(previous) = out.last() {
                self.link(previous.head(), numbered.head(), FormulaRelation::Right);
            }
            out.push(numbered);
        }
        Ok(out)
    }

    fn child(
        &mut self,
        parent: u32,
        row: Option<&Vec<FormulaNode>>,
        relation: FormulaRelation,
        depth: usize,
    ) -> Result<Option<Vec<Numbered>>, FormulaError> {
        let Some(row) = row else { return Ok(None) };
        let numbered = self.row(row, depth + 1)?;
        if let Some(first) = numbered.first() {
            self.link(parent, first.head(), relation);
        }
        Ok(Some(numbered))
    }

    fn node(&mut self, node: &FormulaNode, depth: usize) -> Result<Numbered, FormulaError> {
        use FormulaRelation::*;
        Ok(match node {
            FormulaNode::Symbol { label, sub, sup } => {
                if label == "\\sqrt"
                    || is_accent(label)
                    || !(formula_forms().any(|l| l == label)
                        || text_word(label).is_some()
                        || unit_letter(label).is_some())
                {
                    return Err(FormulaError::UnsupportedSymbol(label.clone()));
                }
                let index = self.push(label)?;
                let (down, up) = if takes_limits(label) {
                    (Below, Above)
                } else {
                    (Sub, Sup)
                };
                let sub = self.child(index, sub.as_ref(), down, depth)?;
                let sup = self.child(index, sup.as_ref(), up, depth)?;
                Numbered::Symbol { index, sub, sup }
            }
            FormulaNode::Fraction {
                numerator,
                denominator,
            } => {
                let index = self.push("-")?;
                let numerator = self.child(index, Some(numerator), Above, depth)?.unwrap();
                let denominator = self.child(index, Some(denominator), Below, depth)?.unwrap();
                Numbered::Fraction {
                    index,
                    numerator,
                    denominator,
                }
            }
            FormulaNode::Root {
                index: root_index,
                radicand,
                sub,
                sup,
            } => {
                let index = self.push("\\sqrt")?;
                let root_index = self.child(index, root_index.as_ref(), Above, depth)?;
                let radicand = self.child(index, Some(radicand), Inside, depth)?.unwrap();
                let sub = self.child(index, sub.as_ref(), Sub, depth)?;
                let sup = self.child(index, sup.as_ref(), Sup, depth)?;
                Numbered::Root {
                    index,
                    root_index,
                    radicand,
                    sub,
                    sup,
                }
            }
            FormulaNode::Accent {
                label,
                body,
                sub,
                sup,
            } => {
                if !is_accent(label) {
                    return Err(FormulaError::UnsupportedSymbol(label.clone()));
                }
                let index = self.push(label)?;
                // The mark is the parent: the group is below an arrow or a
                // line over it, above a line under it.
                let relation = if label == "\\underline" { Above } else { Below };
                let body = self.child(index, Some(body), relation, depth)?.unwrap();
                let sub = self.child(index, sub.as_ref(), Sub, depth)?;
                let sup = self.child(index, sup.as_ref(), Sup, depth)?;
                Numbered::Accent {
                    index,
                    body,
                    sub,
                    sup,
                }
            }
            FormulaNode::Matrix { rows } => {
                // Cells to the right of the one before in their row; each
                // row's first cell below the first cell of the row above.
                let cells: usize = rows.iter().map(Vec::len).sum();
                if cells > MAX_CELLS {
                    return Err(FormulaError::TooLarge);
                }
                let mut head = None;
                let mut row_start: Option<u32> = None;
                let mut numbered_rows = Vec::with_capacity(rows.len());
                for row in rows {
                    let mut previous: Option<u32> = None;
                    let mut first: Option<u32> = None;
                    let mut numbered_row = Vec::with_capacity(row.len());
                    for cell in row {
                        let numbered = self.row(cell, depth + 1)?;
                        if let Some(start) = numbered.first().map(Numbered::head) {
                            match (previous, first, row_start) {
                                (Some(p), _, _) => self.link(p, start, Right),
                                (None, None, Some(above)) => self.link(above, start, Below),
                                _ => {}
                            }
                            previous = Some(start);
                            first = first.or(Some(start));
                            head = head.or(Some(start));
                        }
                        numbered_row.push(numbered);
                    }
                    row_start = first.or(row_start);
                    numbered_rows.push(numbered_row);
                }
                Numbered::Matrix {
                    head: head.ok_or(FormulaError::EmptyRow)?,
                    rows: numbered_rows,
                }
            }
        })
    }
}

// Geometry. Boxes use output units with the y axis down and the baseline
// at y = 0. Items are single strokes in writing order.

struct Item {
    symbol: u32,
    points: Vec<(f64, f64)>,
}

struct Ink {
    items: Vec<Item>,
    x0: f64,
    x1: f64,
    top: f64,
    bottom: f64,
}

impl Ink {
    fn new(symbol: u32, strokes: Vec<Vec<(f64, f64)>>) -> Ink {
        let mut ink = Ink {
            items: strokes
                .into_iter()
                .filter(|s| !s.is_empty())
                .map(|points| Item { symbol, points })
                .collect(),
            x0: 0.,
            x1: 0.,
            top: 0.,
            bottom: 0.,
        };
        ink.measure();
        ink
    }

    fn measure(&mut self) {
        let mut bounds = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for &(x, y) in self.items.iter().flat_map(|i| &i.points) {
            bounds = (
                bounds.0.min(x),
                bounds.1.max(x),
                bounds.2.min(y),
                bounds.3.max(y),
            );
        }
        if bounds.0 <= bounds.1 {
            (self.x0, self.x1, self.top, self.bottom) = bounds;
        }
    }

    fn translate(&mut self, dx: f64, dy: f64) {
        for point in self.items.iter_mut().flat_map(|i| &mut i.points) {
            point.0 += dx;
            point.1 += dy;
        }
        self.x0 += dx;
        self.x1 += dx;
        self.top += dy;
        self.bottom += dy;
    }

    /// An empty box: no ink, the size of a small letter, so that an empty
    /// numerator, script or radicand still takes room.
    fn blank(scale: f64) -> Ink {
        Ink {
            items: Vec::new(),
            x0: 0.,
            x1: BLANK_WIDTH * H * scale,
            top: -H * scale,
            bottom: 0.,
        }
    }

    /// Append `other` after the strokes already written. An empty box keeps
    /// its room.
    fn append(&mut self, other: Ink) {
        let boxes: Vec<(f64, f64, f64, f64)> = [&*self, &other]
            .iter()
            .filter(|ink| ink.items.is_empty() && ink.width() > 0.)
            .map(|ink| (ink.x0, ink.x1, ink.top, ink.bottom))
            .collect();
        self.items.extend(other.items);
        if self.items.is_empty() {
            (self.x0, self.x1, self.top, self.bottom) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        } else {
            self.measure();
        }
        for (x0, x1, top, bottom) in boxes {
            self.x0 = self.x0.min(x0);
            self.x1 = self.x1.max(x1);
            self.top = self.top.min(top);
            self.bottom = self.bottom.max(bottom);
        }
    }

    fn width(&self) -> f64 {
        self.x1 - self.x0
    }

    /// Left and right edges once written with a pen that shears by `lean`
    /// (slant over width), at the baseline's scale: ink high up moves right.
    fn written(&self, lean: f64) -> (f64, f64) {
        if self.items.is_empty() {
            return (self.x0 - self.bottom * lean, self.x1 - self.top * lean);
        }
        self.items
            .iter()
            .flat_map(|item| &item.points)
            .map(|&(x, y)| x - y * lean)
            .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
    }
}

/// The slash through a negated relation: from below its left half to above
/// its right half, written last.
fn slash(strokes: &[Vec<(f64, f64)>]) -> Vec<(f64, f64)> {
    let (x0, x1, top, bottom) = strokes.iter().flatten().fold(
        (f64::MAX, f64::MIN, f64::MAX, f64::MIN),
        |(a, b, c, d), &(x, y)| (a.min(x), b.max(x), c.min(y), d.max(y)),
    );
    let (middle, height) = ((x0 + x1) / 2., bottom - top);
    let dx = 0.22 * height.max(x1 - x0);
    line(&[
        (middle - dx, bottom + 0.18 * height),
        (middle + dx, top - 0.18 * height),
    ])
}

/// A straight stroke sampled at the output step.
fn line(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = vec![points[0]];
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let n = ((a.0 - b.0).hypot(a.1 - b.1) / STEP).ceil().max(1.) as usize;
        for i in 1..=n {
            let t = i as f64 / n as f64;
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

/// A cubic stroke in output units, sampled at the output step.
fn curve(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64), out: &mut Vec<(f64, f64)>) {
    let length: f64 = [(a, b), (b, c), (c, d)]
        .iter()
        .map(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1))
        .sum();
    let n = (length / STEP).ceil().max(2.) as usize;
    for i in 1..=n {
        let t = i as f64 / n as f64;
        let u = 1. - t;
        let at = |a: f64, b: f64, c: f64, d: f64| {
            u * u * u * a + 3. * u * t * (u * b + t * c) + t * t * t * d
        };
        out.push((at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1)));
    }
}

struct Layout<'a> {
    options: &'a FormulaOptions,
    seed: u64,
    random: u64,
    /// The variant a writer keeps for each label within one formula.
    habits: HashMap<String, usize>,
    symbols: Vec<FormulaSymbol>,
    forms: Vec<String>,
    /// How many scripts or bounds deep the current row is.
    script: usize,
    /// The top and bottom of the integrand of the integral sign about to
    /// be written, at the row's baseline.
    span: Option<(f64, f64)>,
}

/// A function name written as a word: `\sin`, `\cos`, `\lim`, `\ln`…
fn is_function(label: &str) -> bool {
    label.starts_with('\\')
        && label.len() > 2
        && glyphs::cursive(label) == Some(&label[1..])
        && text_word(label).is_none()
}

/// A letter that can follow a differential d: a Latin or a lowercase Greek
/// letter.
fn is_variable(label: &str) -> bool {
    (label.len() == 1 && label.as_bytes()[0].is_ascii_alphabetic())
        || matches!(
            label,
            "\\alpha"
                | "\\beta"
                | "\\gamma"
                | "\\theta"
                | "\\vartheta"
                | "\\lambda"
                | "\\mu"
                | "\\nu"
                | "\\xi"
                | "\\rho"
                | "\\sigma"
                | "\\tau"
                | "\\phi"
                | "\\varphi"
                | "\\psi"
                | "\\omega"
                | "\\zeta"
                | "\\eta"
                | "\\chi"
        )
}

impl Layout<'_> {
    /// A number in [-1, 1].
    fn noise(&mut self) -> f64 {
        self.random = self.random.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.random;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64 * 2. - 1.
    }

    fn jitter(&mut self, amount: f64) -> f64 {
        self.noise() * amount * self.options.pen.variation
    }

    /// The forms of `label` drawn only with an option share: the joined t
    /// (`joined_t`) and the straight ≤ and ≥ (`straight_leq`), with that
    /// share and the salt of its draw.
    fn optional_forms(&self, label: &str) -> (&'static [glyphs::Path], f64, u64) {
        let joined = glyphs::joined(label);
        if !joined.is_empty() {
            return (joined, self.options.joined_t, 0x6a6f_696e_6564_5f74);
        }
        let straight = glyphs::straight(label);
        (straight, self.options.straight_leq, 0x7374_7261_6967_6874)
    }

    /// The optional form a formula writes `label` with, if its share draws
    /// one (`optional_forms`): one choice per formula, from its own hash of
    /// the seed, so the other draws of the layout are unchanged.
    fn optional(&self, label: &str) -> Option<usize> {
        let (forms, share, salt) = self.optional_forms(label);
        if share <= 0. || forms.is_empty() {
            return None;
        }
        let draw = |k: u64| {
            let mut z = self.seed ^ salt ^ k.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            (z >> 11) as f64 / (1u64 << 53) as f64
        };
        (draw(1) < share).then(|| ((draw(2) * forms.len() as f64) as usize).min(forms.len() - 1))
    }

    /// A variant for `key`, chosen once per formula.
    fn habit(&mut self, key: &str, count: usize) -> usize {
        if let Some(&variant) = self.habits.get(key) {
            return variant;
        }
        let variant = self.choose(count, default_share(key));
        self.habits.insert(key.to_string(), variant);
        variant
    }

    /// A variant out of `count`: the first, or from the seed. With `first`,
    /// the seed picks the first variant with that probability and the others
    /// evenly; without it, all evenly.
    fn choose(&mut self, count: usize, first: Option<f64>) -> usize {
        let draw = (self.noise() + 1.) / 2.;
        match (self.options.ductus, first) {
            (Ductus::Default, _) => 0,
            (Ductus::Seeded, Some(first)) if count > 1 => {
                if draw < first {
                    0
                } else {
                    1 + (((draw - first) / (1. - first) * (count - 1) as f64) as usize)
                        .min(count - 2)
                }
            }
            (Ductus::Seeded, _) => ((draw * count as f64) as usize).min(count - 1),
        }
    }

    fn label(&self, index: u32) -> String {
        self.symbols[index as usize].label.clone()
    }

    fn row(&mut self, nodes: &[Numbered], scale: f64) -> Result<Ink, FormulaError> {
        if nodes.is_empty() {
            return Ok(Ink::blank(scale));
        }
        // The label of each symbol, with or without its scripts.
        let symbols: Vec<Option<String>> = nodes
            .iter()
            .map(|node| match node {
                Numbered::Symbol { index, .. } => Some(self.label(*index)),
                _ => None,
            })
            .collect();
        let plains: Vec<Option<String>> = nodes
            .iter()
            .zip(&symbols)
            .map(|(node, label)| match node {
                Numbered::Symbol {
                    sub: None,
                    sup: None,
                    ..
                } => label.clone(),
                _ => None,
            })
            .collect();
        let symbol = |i: usize| symbols.get(i).and_then(Option::as_deref);
        let plain = |i: usize| plains.get(i).and_then(Option::as_deref);
        let integral = |i: usize| symbol(i).is_some_and(is_integral);
        // A d after an integral sign and before a single variable is a
        // differential: it stays close to its variable, with a thin space
        // before it. Right after the sign (`∫ dx f`), or ending the
        // integrand: the row ends, or a relation, an operator, a
        // punctuation mark, a closing bracket or another differential
        // follows. Elsewhere a d is a letter (`a + d`, `dy/dx`).
        let mut differential = vec![false; nodes.len()];
        for i in (0..nodes.len()).rev() {
            let pair = plain(i) == Some("d") && plain(i + 1).is_some_and(is_variable);
            if !pair || !(0..i).any(integral) {
                continue;
            }
            let ends = i + 2 >= nodes.len()
                || differential.get(i + 2) == Some(&true)
                || symbol(i + 2).is_some_and(|l| {
                    extra_spacing(l) > 0. || matches!(l, "," | "." | ";" | ")" | "]" | "\\}" | "|")
                });
            differential[i] = ends || integral(i - 1);
        }
        // The integrand of each integral sign: what follows it up to its
        // differentials or a relation.
        let integrand_end = |i: usize| {
            let mut end = i + 1;
            while end < nodes.len() {
                if symbol(end).is_some_and(|l| extra_spacing(l) == RELATION_SPACE) {
                    break;
                }
                if differential[end] {
                    end += 2;
                    while differential.get(end) == Some(&true) {
                        end += 2;
                    }
                    break;
                }
                end += 1;
            }
            end.min(nodes.len())
        };
        // Lay out everything but delimiters and integral signs first:
        // delimiters stretch to the rest, signs to their integrand.
        let mut parts: Vec<Option<Ink>> = Vec::with_capacity(nodes.len());
        for (i, node) in nodes.iter().enumerate() {
            let deferred = integral(i) || symbol(i).is_some_and(is_delimiter);
            parts.push(if deferred {
                None
            } else {
                Some(self.node(node, scale)?)
            });
        }
        for i in (0..nodes.len()).rev() {
            if !integral(i) {
                continue;
            }
            // The integrand, and any fraction of the row: the sign stands
            // at least as tall as a fraction beside it.
            let fractions = nodes
                .iter()
                .zip(&parts)
                .filter(|(node, _)| matches!(node, Numbered::Fraction { .. }))
                .filter_map(|(_, part)| part.as_ref());
            let span = parts[i + 1..integrand_end(i)]
                .iter()
                .flatten()
                .chain(fractions)
                .filter(|ink| !ink.items.is_empty())
                .fold(None, |span: Option<(f64, f64)>, ink| {
                    Some(span.map_or((ink.top, ink.bottom), |(t, b)| {
                        (t.min(ink.top), b.max(ink.bottom))
                    }))
                });
            self.span = Some(span.unwrap_or((-H * scale, 0.)));
            parts[i] = Some(self.node(&nodes[i], scale)?);
        }
        let labels: Vec<Option<String>> = nodes
            .iter()
            .zip(&parts)
            .map(|(node, part)| part.is_none().then(|| self.label(node.head())))
            .collect();
        let extents = delimiter_extents(&labels, &parts, scale);
        // A function name before its argument, and after a letter, a digit
        // or a closing bracket: a space, none before an opening bracket.
        let function = |i: usize| symbol(i).is_some_and(is_function);
        let opening = |i: usize| {
            symbol(i).is_some_and(|l| {
                matches!(
                    l,
                    "(" | "[" | "\\{" | "\\lVert" | "," | "." | ";" | "!" | "'"
                ) || extra_spacing(l) > 0.
            })
        };
        let ordinary = |i: usize| match symbol(i) {
            None => true,
            Some(l) => {
                (l.len() == 1 && l.as_bytes()[0].is_ascii_alphanumeric())
                    || matches!(l, ")" | "]" | "\\}" | "\\rVert")
                    || is_variable(l)
            }
        };
        let function_space: Vec<bool> = (0..nodes.len())
            .map(|i| {
                i > 0 && ((function(i - 1) && !opening(i)) || (function(i) && ordinary(i - 1)))
            })
            .collect();
        // A comma before this node, unless it is a decimal comma between
        // two digits: room after it.
        let digit =
            |i: usize| plain(i).is_some_and(|l| l.len() == 1 && l.as_bytes()[0].is_ascii_digit());
        let after_comma: Vec<bool> = (0..nodes.len())
            .map(|i| i > 0 && plain(i - 1) == Some(",") && !(i > 1 && digit(i - 2) && digit(i)))
            .collect();
        // A space between a value and its units: before the first unit of
        // a run, not between units joined by `/`, `.` or `\cdot`.
        let units: Vec<bool> = nodes
            .iter()
            .map(|node| match node {
                Numbered::Symbol { index, .. } => {
                    unit_letter(&self.forms[*index as usize]).is_some()
                }
                _ => false,
            })
            .collect();
        let unit_space: Vec<bool> = (0..nodes.len())
            .map(|i| {
                units[i]
                    && i > 0
                    && !units[i - 1]
                    && !matches!(symbol(i - 1), Some("/" | "." | "\\cdot"))
            })
            .collect();
        let mut row: Option<Ink> = None;
        let mut previous_wide = 0.;
        let mut previous_open = false;
        let mut previous_matrix = false;
        // The top of the last symbol that is not a prime: primes sit by it.
        let mut base_top = 0.;
        // The top of the prime just written: f'' keeps its primes level.
        let mut prime_top: Option<f64> = None;
        for (i, ((node, part), (top, bottom))) in nodes.iter().zip(parts).zip(extents).enumerate() {
            let mut ink = match part {
                Some(ink) => ink,
                None => {
                    let Numbered::Symbol { index, sub, sup } = node else {
                        unreachable!("only symbols are delimiters")
                    };
                    let label = self.label(*index);
                    let pen = &self.options.pen;
                    let base = Ink::new(*index, delimiter(&label, top, bottom, scale, pen));
                    self.scripts(base, *index, sub.as_deref(), sup.as_deref(), scale)?
                }
            };
            let (wide, inside_before, inside_after) = match node {
                Numbered::Symbol { index, .. } => {
                    let label = self.label(*index);
                    (
                        extra_spacing(&label),
                        matches!(label.as_str(), ")" | "]" | "\\}" | "\\rVert"),
                        matches!(label.as_str(), "(" | "[" | "\\{" | "\\lVert"),
                    )
                }
                _ => (0., false, false),
            };
            let inside = if inside_before || previous_open {
                DELIMITER_INSIDE
            } else {
                0.
            };
            let mut gap = if i > 0 && differential[i - 1] {
                DIFFERENTIAL_GAP * H * scale
            } else if differential[i] {
                (GAP + DIFFERENTIAL_SPACE + previous_wide) * H * scale
            } else {
                (GAP + wide.max(previous_wide) + inside) * H * scale
            };
            if after_comma[i] {
                gap += COMMA_SPACE * H * scale;
            }
            if function_space[i] {
                gap += FUNCTION_SPACE * H * scale;
            }
            if unit_space[i] {
                gap += UNIT_SPACE * H * scale;
            }
            // A matrix keeps clear of its brackets.
            let matrix = matches!(node, Numbered::Matrix { .. });
            if (matrix && previous_open) || (inside_before && previous_matrix) {
                gap += MATRIX_BRACKET_PAD * H * scale;
            }
            gap += self.jitter(0.06 * H * scale);
            let mut baseline = self.jitter(0.04 * H * scale);
            let prime = matches!(node, Numbered::Symbol { index, .. } if self.label(*index) == "'");
            if prime && (i > 0 || prime_top.is_some()) {
                // At the top right of the base: by the top of an ascender or a
                // capital, at superscript height over a short letter.
                let top = prime_top
                    .unwrap_or((base_top + PRIME_DROP * H * scale).min(-PRIME_TOP * H * scale));
                baseline += top - ink.top;
                gap = PRIME_GAP * H * scale;
                prime_top = Some(top);
            } else if prime {
                prime_top = Some(ink.top + baseline);
            } else {
                base_top = ink.top;
                prime_top = None;
            }
            match row.as_mut() {
                None => {
                    ink.translate(-ink.x0, baseline);
                    row = Some(ink);
                }
                Some(row) => {
                    // Gaps are between written edges: with a slanted pen, a
                    // bound or an exponent high on the left must not reach
                    // over what follows.
                    let lean = self.options.pen.slant / self.options.pen.width;
                    let (left, right) = (ink.written(lean).0, row.written(lean).1);
                    ink.translate(right + gap - left, baseline);
                    row.append(ink);
                }
            }
            previous_wide = wide;
            previous_open = inside_after;
            previous_matrix = matrix;
        }
        Ok(row.expect("rows are not empty"))
    }

    fn node(&mut self, node: &Numbered, scale: f64) -> Result<Ink, FormulaError> {
        match node {
            Numbered::Symbol { index, sub, sup } => {
                let base = self.glyph(*index, scale)?;
                self.scripts(base, *index, sub.as_deref(), sup.as_deref(), scale)
            }
            Numbered::Fraction {
                index,
                numerator,
                denominator,
            } => self.fraction(*index, numerator, denominator, scale),
            Numbered::Root {
                index,
                root_index,
                radicand,
                sub,
                sup,
            } => {
                let root = self.root(*index, root_index.as_deref(), radicand, scale)?;
                self.scripts(root, *index, sub.as_deref(), sup.as_deref(), scale)
            }
            Numbered::Accent {
                index,
                body,
                sub,
                sup,
            } => {
                let ink = self.accent(*index, body, scale)?;
                self.scripts(ink, *index, sub.as_deref(), sup.as_deref(), scale)
            }
            Numbered::Matrix { rows, .. } => self.matrix(rows, scale),
        }
    }

    /// The cells of a matrix, row by row, centred in their columns, the
    /// whole centred on the maths axis. Its brackets are row symbols.
    fn matrix(&mut self, rows: &[Vec<Vec<Numbered>>], scale: f64) -> Result<Ink, FormulaError> {
        let mut inks: Vec<Vec<Ink>> = Vec::with_capacity(rows.len());
        for row in rows {
            let mut cells = Vec::with_capacity(row.len());
            for cell in row {
                cells.push(self.row(cell, scale)?);
            }
            inks.push(cells);
        }
        let columns = inks.iter().map(Vec::len).max().unwrap_or(0);
        let mut widths = vec![0f64; columns];
        for row in &inks {
            for (j, cell) in row.iter().enumerate() {
                widths[j] = widths[j].max(cell.width());
            }
        }
        let mut lefts = Vec::with_capacity(columns);
        let mut x = 0.;
        for width in &widths {
            lefts.push(x);
            x += width + MATRIX_COLUMN_GAP * H * scale;
        }
        let mut out: Option<Ink> = None;
        let mut previous: Option<(f64, f64)> = None;
        for row in inks {
            let top = row.iter().map(|c| c.top).fold(-H * scale, f64::min);
            let bottom = row.iter().map(|c| c.bottom).fold(0., f64::max);
            let baseline = match previous {
                None => 0.,
                Some((line, above)) => {
                    (above + MATRIX_ROW_GAP * H * scale - top).max(line + MATRIX_PITCH * H * scale)
                        + self.jitter(0.05 * H * scale)
                }
            };
            previous = Some((baseline, baseline + bottom));
            for (j, mut cell) in row.into_iter().enumerate() {
                let dx = lefts[j] + (widths[j] - cell.width()) / 2. - cell.x0
                    + self.jitter(0.05 * H * scale);
                cell.translate(dx, baseline);
                match out.as_mut() {
                    None => out = Some(cell),
                    Some(ink) => ink.append(cell),
                }
            }
        }
        let mut ink = out.ok_or(FormulaError::EmptyRow)?;
        let middle = (ink.top + ink.bottom) / 2.;
        ink.translate(0., AXIS * scale - middle);
        Ok(ink)
    }

    /// The ink of one fixed-size symbol at `scale`.
    fn glyph(&mut self, index: u32, scale: f64) -> Result<Ink, FormulaError> {
        // The drawn form: `\\varphi` for a φ labelled `\\phi`.
        let form = self.forms[index as usize].clone();
        // A unit is drawn as its letter: µ and Ω as everywhere, a Latin
        // letter upright and unjoined, in the hand's print form.
        let unit = unit_letter(&form).is_some();
        let label = unit_letter(&form).map_or(form.clone(), str::to_string);
        let size = scale * (1. + self.jitter(0.05));
        if unit && label.len() == 1 {
            let mut strokes = self.letters(&label, size, true)?;
            if label.as_bytes()[0].is_ascii_uppercase() {
                capital_height(&mut strokes, CAPITAL * size);
            }
            return Ok(Ink::new(index, strokes));
        }
        // ⊄, ≰…: the relation's glyph, struck through below.
        let struck = glyphs::negated(&label);
        let fixed = glyphs::fixed(struck.unwrap_or(&label))
            .map(|(_, v)| v)
            .unwrap_or(&[]);
        let cursive = glyphs::cursive(&label);
        let after = cursive.map_or(&[][..], |_| glyphs::after_cursive(&label));
        let count = fixed.len() + cursive.is_some() as usize + after.len();
        // ≰ and ≱ take the optional form of ≤ and ≥.
        let optional_label = struck.unwrap_or(&label);
        let optional = self.optional(optional_label);
        let strokes = if let Some((_, variants)) = glyphs::large(&label) {
            let variant = self.habit(&label, variants.len());
            self.symbols[index as usize].variant = variant as u8;
            if is_integral(&label) {
                // From a little over the integrand to a little under it,
                // at least as tall as a line of letters.
                let (top, bottom) = self.span.take().unwrap_or((-H * scale, 0.));
                let top = (top - INTEGRAL_OVER * H * scale).min(-INTEGRAL_TOP * H * scale);
                let bottom = (bottom + INTEGRAL_UNDER * H * scale).max(INTEGRAL_BOTTOM * H * scale);
                let stretch = 1. + self.jitter(0.04);
                let (top, bottom) = (top * stretch, bottom * stretch);
                // The grid's own top and bottom.
                let (low, high) = glyphs::strokes(variants[variant])
                    .iter()
                    .flatten()
                    .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
                let unit = (bottom - top) / (high - low);
                // The integral leans by itself as much as the pen's shear
                // leaves to reach INTEGRAL_LEAN.
                let lean =
                    (INTEGRAL_LEAN - self.options.pen.slant / self.options.pen.width).max(0.);
                grid_strokes(variants[variant], |x, y| {
                    let y = top + (y - low) * unit;
                    let middle = (top + bottom) / 2.;
                    (x * unit * INTEGRAL_WIDEN - (y - middle) * lean, y)
                })
            } else {
                grid_strokes(variants[variant], |x, y| {
                    let y = y * K * size * 1.1;
                    (x * K * size * 1.1, AXIS * size + y)
                })
            }
        } else if count > 0 {
            // Letters and digits with their own variants keep the cursive
            // form after them; forms listed after the cursive one follow it.
            let variant = self.habit(&label, count);
            // An optional form, numbered after every other variant.
            let variant = optional.map_or(variant, |j| count + j);
            self.symbols[index as usize].variant = variant as u8;
            let path = match (optional, variant.checked_sub(fixed.len() + 1)) {
                (Some(j), _) => self.optional_forms(optional_label).0.get(j),
                (None, Some(extra)) => after.get(extra),
                (None, None) => fixed.get(variant),
            };
            match path {
                Some(path) => {
                    let mut strokes =
                        grid_strokes(path, |x, y| (x * K * size, (y - 10.) * K * size));
                    if struck.is_some() {
                        strokes.push(slash(&strokes));
                    }
                    // Greek capitals and digits as tall as the Latin ones.
                    let capital = (label.starts_with('\\')
                        && label[1..].starts_with(|c: char| c.is_ascii_uppercase()))
                        || matches!(
                            label.as_str(),
                            "\\exists"
                                | "\\nexists"
                                | "\\forall"
                                | "\\complement"
                                | "\\emptyset"
                                | "\\partial"
                                | "\\nabla"
                                | "Ɛ"
                        )
                        || label.starts_with("\\mathbb");
                    if capital || (label.len() == 1 && label.as_bytes()[0].is_ascii_digit()) {
                        capital_height(&mut strokes, CAPITAL * size);
                    }
                    strokes
                }
                None => {
                    let mut strokes = self.letters(cursive.expect("counted"), size, false)?;
                    if label.len() == 1 && label.as_bytes()[0].is_ascii_uppercase() {
                        capital_height(&mut strokes, CAPITAL * size);
                    } else if label.len() == 1 && label.as_bytes()[0].is_ascii_digit() {
                        capital_height(&mut strokes, DIGIT * size);
                    }
                    strokes
                }
            }
        } else {
            return Err(FormulaError::UnsupportedSymbol(label));
        };
        Ok(Ink::new(index, strokes))
    }

    /// `text` in the hand's cursive, or with `print` in its print form:
    /// upright, without a lead-in, loops or joins (`print_forms`).
    fn letters(
        &mut self,
        text: &str,
        size: f64,
        print: bool,
    ) -> Result<Vec<Vec<(f64, f64)>>, FormulaError> {
        // The same text gets the same shape throughout a formula.
        let seed = text
            .bytes()
            .fold(self.seed ^ 0xcbf2_9ce4_8422_2325, |h, b| {
                (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
            });
        let (forms, pen) = if print {
            let pen = CursiveOptions {
                slant: 0.,
                ..self.options.pen
            };
            (print_forms(self.options.hand), pen)
        } else {
            (LetterForms::from(self.options.hand), self.options.pen)
        };
        let gesture = plan_latin(
            text,
            seed,
            &pen,
            &FrenchStyle {
                ornate_capitals: if self.options.ornate_capitals {
                    OrnateCapitals::Always
                } else {
                    OrnateCapitals::Never
                },
                ..FrenchStyle::default()
            },
            &forms,
            &Writer::default(),
            MarkSchedule::default(),
        )?;
        let mut strokes: Vec<Vec<(f64, f64)>> = Vec::new();
        for point in gesture.points {
            if point.pen_down == 0 || strokes.is_empty() {
                strokes.push(Vec::new());
            }
            strokes
                .last_mut()
                .expect("a stroke was opened")
                .push((point.x * size, point.y * size));
        }
        Ok(strokes)
    }

    fn scripts(
        &mut self,
        mut base: Ink,
        index: u32,
        sub: Option<&[Numbered]>,
        sup: Option<&[Numbered]>,
        scale: f64,
    ) -> Result<Ink, FormulaError> {
        let label = self.label(index);
        let small = scale * self.options.script_scale * (1. + self.jitter(0.06));
        let limits = takes_limits(&label);
        let (mut lower, mut upper) = (None, None);
        let lean = self.options.pen.slant / self.options.pen.width;
        // The top hook end and the foot end of the last sign, as written: ∬
        // takes its bounds after both signs, ∮ by its sign, not its ring.
        let ends = is_integral(&label).then(|| {
            let height = base.bottom - base.top;
            let stroke = base
                .items
                .iter()
                .rev()
                .find(|item| {
                    let (t, b) = item
                        .points
                        .iter()
                        .fold((f64::MAX, f64::MIN), |(t, b), p| (t.min(p.1), b.max(p.1)));
                    b - t > 0.5 * height
                })
                .or(base.items.last())
                .expect("the sign has ink");
            let written = |p: &(f64, f64)| p.0 - p.1 * lean;
            (
                written(&stroke.points[0]),
                written(stroke.points.last().expect("the sign has ink")),
            )
        });
        if let Some(row) = sub {
            self.script += 1;
            let ink = self.row(row, small);
            self.script -= 1;
            let mut ink = ink?;
            if limits {
                let centre = (base.x0 + base.x1) / 2.;
                ink.translate(
                    centre - (ink.x0 + ink.x1) / 2.,
                    base.bottom + 0.2 * H * scale - ink.top,
                );
            } else if is_integral(&label) {
                // Just below the foot, slightly right of it.
                let foot = ends.expect("an integral").1;
                let top = base.bottom + (INTEGRAL_BOUND_CLEAR + self.jitter(0.04)) * H * scale;
                ink.translate(0., top - ink.top);
                let x = foot + (INTEGRAL_LOWER_X + self.jitter(0.05)) * H * scale;
                ink.translate(x - ink.written(lean).0, 0.);
            } else {
                let x = base.x1 + SUB_GAP * H * scale;
                let baseline = SUB_DROP * H * scale
                    + base.bottom.max(0.) * 0.6
                    + self.jitter(0.05 * H * scale);
                ink.translate(x - ink.x0, baseline);
            }
            lower = Some(ink);
        }
        // A superscript of primes only, `f^{\prime}` as the formula editor
        // writes `f'`: written as primes after the base, at full size.
        let primes = sup.is_some_and(|row| {
            !row.is_empty()
                && row.iter().all(|n| {
                    matches!(n, Numbered::Symbol { index, sub: None, sup: None }
                        if self.label(*index) == "'")
                })
        });
        if let (true, Some(row)) = (primes, sup) {
            let lean = self.options.pen.slant / self.options.pen.width;
            let mut ink = self.row(row, scale)?;
            let top = (base.top + PRIME_DROP * H * scale).min(-PRIME_TOP * H * scale);
            let x = base.written(lean).1 + PRIME_GAP * H * scale;
            let dy = top - ink.top;
            ink.translate(x - ink.written(lean).0, dy);
            upper = Some(ink);
        } else if let Some(row) = sup {
            self.script += 1;
            let ink = self.row(row, small);
            self.script -= 1;
            let mut ink = ink?;
            if limits {
                let centre = (base.x0 + base.x1) / 2.;
                ink.translate(
                    centre - (ink.x0 + ink.x1) / 2.,
                    base.top - 0.2 * H * scale - ink.bottom,
                );
            } else if is_integral(&label) {
                // Just above the top hook, slightly right of its end.
                let hook = ends.expect("an integral").0;
                let bottom = base.top - (INTEGRAL_BOUND_CLEAR + self.jitter(0.04)) * H * scale;
                ink.translate(0., bottom - ink.bottom);
                let x = hook + (INTEGRAL_UPPER_X + self.jitter(0.05)) * H * scale;
                ink.translate(x - ink.written(lean).0, 0.);
            } else {
                let x = base.x1 + SUP_GAP * H * scale;
                let top = base.top.min(-H * scale);
                let baseline = top - SUP_CLEAR * H * scale + self.jitter(0.05 * H * scale);
                ink.translate(x - ink.x0, baseline);
            }
            upper = Some(ink);
        }
        // Scripts follow their base. Limits are written in either order.
        let upper_first = limits && self.noise() > 0.;
        let order = if upper_first {
            [upper, lower]
        } else {
            [lower, upper]
        };
        for ink in order.into_iter().flatten() {
            base.append(ink);
        }
        Ok(base)
    }

    /// A group and the mark over or under it, written after the group: an
    /// arrow's shaft in its direction, then its head as one stroke (or the
    /// shaft and the upper barb, then the lower barb), or a single line.
    fn accent(&mut self, index: u32, body: &[Numbered], scale: f64) -> Result<Ink, FormulaError> {
        let label = self.label(index);
        let mut ink = self.row(body, scale)?;
        let lean = self.options.pen.slant / self.options.pen.width;
        let (left, right) = ink.written(lean);
        let middle = (left + right) / 2.;
        let unit = H * scale;
        // An arrow's head reaches below its shaft, a tilde swings below its
        // middle: the gap is to the lowest point of the mark.
        let reach = match label.as_str() {
            "\\vec" | "\\overrightarrow" | "\\overleftarrow" => 0.55 * ARROW_HEAD,
            "\\tilde" => TILDE_SWING,
            _ => 0.,
        };
        let y = if label == "\\underline" {
            ink.bottom.max(0.) + ACCENT_GAP * unit
        } else {
            ink.top - (ACCENT_GAP + reach) * unit
        } + self.jitter(0.03 * unit);
        // Half the mark's length: a short mark centred over its letter, or
        // a long one from the group's left edge to a little past its right.
        let (x0, x1) = match label.as_str() {
            "\\vec" | "\\bar" => {
                let half = ((right - left) / 2. + VEC_MARGIN * unit).max(VEC_HALF * unit);
                (middle - half, middle + half)
            }
            "\\hat" | "\\tilde" => {
                let half = ((right - left) / 2.).max(0.3 * unit);
                (middle - half, middle + half)
            }
            "\\dot" | "\\ddot" => (middle, middle),
            _ => (
                left - ACCENT_OVERHANG * unit,
                right + 2. * ACCENT_OVERHANG * unit,
            ),
        };
        // Back from written to layout coordinates at each point's height.
        let at = |x: f64, y: f64| (x + y * lean, y);
        let tilt = self.jitter(0.03 * unit);
        let (a, b) = (at(x0, y + tilt), at(x1, y - tilt));
        let dot = |x: f64| line(&[at(x - 0.03 * unit, y), at(x + 0.03 * unit, y + 0.06 * unit)]);
        let (length, half) = (ARROW_HEAD * unit, 0.55 * ARROW_HEAD * unit);
        let strokes = match label.as_str() {
            "\\overline" | "\\underline" | "\\bar" => vec![line(&[a, b])],
            // ˆ in one stroke, up and down.
            "\\hat" => vec![line(&[
                at(x0, y),
                at(middle, y - HAT_HEIGHT * unit),
                at(x1, y),
            ])],
            // ˜ in one stroke from the left: up, down, up.
            "\\tilde" => {
                let swing = TILDE_SWING * unit;
                let width = x1 - x0;
                let mut stroke = vec![at(x0, y + 0.3 * swing)];
                curve(
                    at(x0, y + 0.3 * swing),
                    at(x0 + width / 3., y - 2.2 * swing),
                    at(x0 + 2. * width / 3., y + 2.2 * swing),
                    at(x1, y - 0.3 * swing),
                    &mut stroke,
                );
                vec![stroke]
            }
            "\\dot" => vec![dot(middle)],
            "\\ddot" => {
                let gap = DOT_GAP * unit / 2.;
                vec![dot(middle - gap), dot(middle + gap)]
            }
            _ => {
                let leftward = label == "\\overleftarrow";
                let (start, tip) = if leftward { (b, a) } else { (a, b) };
                let back = if leftward { length } else { -length };
                let upper = (tip.0 + back, tip.1 - half);
                let lower = (tip.0 + back, tip.1 + half);
                let variant = self.habit(&label, 2);
                self.symbols[index as usize].variant = variant as u8;
                if variant == 0 {
                    vec![line(&[start, tip]), line(&[upper, tip, lower])]
                } else {
                    vec![line(&[start, tip, upper]), line(&[tip, lower])]
                }
            }
        };
        ink.append(Ink::new(index, strokes));
        Ok(ink)
    }

    fn fraction(
        &mut self,
        index: u32,
        numerator: &[Numbered],
        denominator: &[Numbered],
        scale: f64,
    ) -> Result<Ink, FormulaError> {
        // In a script or a bound, smaller again and closer to the bar.
        let (shrink, gap) = if self.script > 0 {
            (SCRIPT_FRACTION, SCRIPT_FRACTION_GAP)
        } else {
            (0.85, 1.)
        };
        let inner = scale * (shrink + self.jitter(0.05));
        let mut top = self.row(numerator, inner)?;
        let mut bottom = self.row(denominator, inner)?;
        let width = top.width().max(bottom.width())
            + FRACTION_OVERHANG * H * scale
            + self.jitter(0.08 * H * scale);
        let axis = AXIS * scale;
        let gap = FRACTION_GAP * gap * H * scale;
        let (top_dy, bottom_dy) = (axis - gap - top.bottom, axis + gap - bottom.top);
        // The pen's shear (`x * width - y * slant`) moves ink right the
        // higher it lies: place each part so that, once written, the middle
        // of its ink is the middle of the bar.
        let pen = &self.options.pen;
        let written = |x: f64, y: f64| x * pen.width - y * pen.slant;
        let bar_middle = written(width / 2., axis);
        let offset = |part: &Ink, dy: f64| {
            if part.items.is_empty() {
                // An empty box: its middle under the bar's.
                return (bar_middle - written((part.x0 + part.x1) / 2., axis)) / pen.width;
            }
            let (low, high) = part
                .items
                .iter()
                .flat_map(|item| &item.points)
                .map(|&(x, y)| written(x, y + dy))
                .fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
            (bar_middle - (low + high) / 2.) / pen.width
        };
        let (top_dx, bottom_dx) = (offset(&top, top_dy), offset(&bottom, bottom_dy));
        top.translate(top_dx + self.noise() * FRACTION_JITTER * H * scale, top_dy);
        bottom.translate(
            bottom_dx + self.noise() * FRACTION_JITTER * H * scale,
            bottom_dy,
        );
        let tilt = self.jitter(0.04 * H * scale);
        let bar = Ink::new(
            index,
            vec![line(&[(0., axis - tilt), (width, axis + tilt)])],
        );
        let variant = self.habit("\\frac", 2);
        self.symbols[index as usize].variant = variant as u8;
        let mut ink = if variant == 0 {
            let mut ink = top;
            ink.append(bar);
            ink
        } else {
            let mut ink = bar;
            ink.append(top);
            ink
        };
        ink.append(bottom);
        Ok(ink)
    }

    fn root(
        &mut self,
        index: u32,
        root_index: Option<&[Numbered]>,
        radicand: &[Numbered],
        scale: f64,
    ) -> Result<Ink, FormulaError> {
        let mut inside = self.row(radicand, scale)?;
        let left = 0.6 * H * scale;
        inside.translate(left + 0.12 * H * scale - inside.x0, 0.);
        let top = inside.top - ROOT_CLEAR * H * scale;
        let bottom = inside.bottom.max(0.) + 0.08 * H * scale;
        let end = inside.x1 + 0.12 * H * scale;
        let tick = [
            (0., -0.25 * H * scale),
            (0.15 * H * scale, -0.38 * H * scale),
            (0.33 * H * scale, bottom),
            (left, top),
        ];
        let variant = self.habit("\\sqrt", 2);
        self.symbols[index as usize].variant = variant as u8;
        let mut ink = match root_index {
            Some(row) => {
                let small = scale * self.options.script_scale * 0.8;
                let mut ink = self.row(row, small)?;
                ink.translate(0.3 * H * scale - ink.x1, -0.45 * H * scale - ink.bottom);
                ink
            }
            None => Ink::new(index, Vec::new()),
        };
        if variant == 0 {
            let mut sign = tick.to_vec();
            sign.push((end, top));
            ink.append(Ink::new(index, vec![line(&sign)]));
            ink.append(inside);
        } else {
            ink.append(Ink::new(index, vec![line(&tick)]));
            ink.append(inside);
            ink.append(Ink::new(index, vec![line(&[(left, top), (end, top)])]));
        }
        Ok(ink)
    }
}

fn grid_strokes(path: glyphs::Path, map: impl Fn(f64, f64) -> (f64, f64)) -> Vec<Vec<(f64, f64)>> {
    glyphs::strokes(path)
        .into_iter()
        .map(|stroke| {
            let mapped: Vec<(f64, f64)> = stroke.into_iter().map(|(x, y)| map(x, y)).collect();
            // Resample straight segments to the output step.
            let mut out = vec![mapped[0]];
            for pair in mapped.windows(2) {
                out.extend(line(pair).into_iter().skip(1));
            }
            out
        })
        .collect()
}

/// The share of the first, teaching variant when the seed chooses, for the
/// symbols whose usual form is clearly the more common: σ is mostly written
/// clockwise from the top of its bowl.
fn default_share(form: &str) -> Option<f64> {
    match form {
        "\\sigma" => Some(0.75),
        // Most writers draw a vector's arrow as soon as its letters.
        ARROWS_LATE => Some(0.75),
        _ => None,
    }
}

/// The print form of a hand's letters, for units: its school features
/// (the École ones for a hand without them) with no lead-in, no loops
/// above or below the body, the print r, s and z, plain capitals, no slant
/// and no exit stroke after the letter.
fn print_forms(hand: FrenchHand) -> LetterForms {
    let base = hand.school_features().unwrap_or_default();
    LetterForms {
        hand,
        school: Some(SchoolFeatures {
            lead_in: LeadIn::None,
            no_lead_in_before: "",
            mid_height_joins: false,
            eyelets: false,
            upper_loops: false,
            broken_upper_loops: false,
            lower_loops: false,
            lower_hook: true,
            r_form: RForm::Script,
            s_form: SForm::Script,
            z_form: ZForm::Script,
            lift_before_rounds: false,
            join_capitals: false,
            print_capitals: true,
            slant: 0.,
            ..base
        }),
        unjoined: true,
    }
}

/// Extra room on each side of a symbol, in x-heights. Relations get a thick
/// space, operators and arrows a medium one.
fn extra_spacing(label: &str) -> f64 {
    match label {
        "=" | "\\neq" | "<" | ">" | "\\leq" | "\\geq" | "\\approx" => RELATION_SPACE,
        "+" | "-" | "\\pm" | "\\times" | "\\div" | "\\to" | "\\circ" | "\\wedge" | "\\ast"
        | ":" => OPERATOR_SPACE,
        "\\Colon" | "\\nsubset" | "\\nsubseteq" | "\\nsupset" | "\\nsupseteq" | "\\nless"
        | "\\ngtr" | "\\nleq" | "\\ngeq" | "\\napprox" | "\\nRightarrow" | "\\nLeftrightarrow" => {
            RELATION_SPACE
        }
        "\\setminus" => OPERATOR_SPACE,
        "\\perp" | "\\Rightarrow" | "\\Leftarrow" | "\\Leftrightarrow" | "\\in" | "\\notin"
        | "\\ni" | "\\notni" | "\\subset" | "\\supset" | "\\subseteq" | "\\supseteq" => {
            RELATION_SPACE
        }
        "\\leftarrow" | "\\leftrightarrow" | "\\mapsto" | "\\cup" | "\\cap" | "\\vee" => {
            OPERATOR_SPACE
        }
        // The French interval and coordinate separator: [0 ; 1], (x ; y).
        ";" => SEMICOLON_SPACE,
        _ if text_word(label).is_some() => WORD_SPACE,
        _ => 0.,
    }
}

/// Scale a capital letter about its baseline and left edge to `height`, so
/// that it stands as tall as a digit. Cursive capitals are taller.
fn capital_height(strokes: &mut [Vec<(f64, f64)>], height: f64) {
    let points = strokes.iter().flatten();
    let (x0, top) = points.fold((f64::MAX, 0f64), |(x, t), &(px, py)| (x.min(px), t.min(py)));
    if -top <= height {
        return;
    }
    let factor = height / -top;
    for (x, y) in strokes.iter_mut().flatten() {
        *x = x0 + (*x - x0) * factor;
        *y *= factor;
    }
}

/// A delimiter stretched from `top` to `bottom`.
fn delimiter(
    label: &str,
    top: f64,
    bottom: f64,
    scale: f64,
    pen: &CursiveOptions,
) -> Vec<Vec<(f64, f64)>> {
    let height = bottom - top;
    let w = (0.25 * H * scale + 0.08 * height).min(0.6 * H * scale + 0.04 * height);
    let mid = (top + bottom) / 2.;
    let mut stroke = Vec::new();
    match label {
        "(" | ")" => {
            let flip = |x: f64| if label == "(" { x } else { w - x };
            stroke.push((flip(w), top));
            curve(
                (flip(w), top),
                (flip(0.), top + 0.3 * height),
                (flip(0.), bottom - 0.3 * height),
                (flip(w), bottom),
                &mut stroke,
            );
        }
        "[" => stroke = line(&[(w, top), (0., top), (0., bottom), (w, bottom)]),
        "]" => stroke = line(&[(0., top), (w, top), (w, bottom), (0., bottom)]),
        "\\{" | "\\}" => {
            // A little wider than a parenthesis, so that a tall brace keeps
            // its shoulders clear of the cusp.
            let w = w + 0.04 * height;
            let flip = |x: f64| if label == "\\{" { x } else { w - x };
            // A brace over several rows stands upright and keeps its width
            // in every hand: undo the pen's shear (`x * width - y * slant`)
            // about the cusp, so that both arms mirror each other.
            let upright = |(x, y): (f64, f64)| ((x + (y - mid) * pen.slant) / pen.width, y);
            let mut arms = vec![(flip(w), top)];
            curve(
                (flip(w), top),
                (flip(0.2 * w), top),
                (flip(0.6 * w), mid),
                (flip(0.), mid),
                &mut arms,
            );
            curve(
                (flip(0.), mid),
                (flip(0.6 * w), mid),
                (flip(0.2 * w), bottom),
                (flip(w), bottom),
                &mut arms,
            );
            stroke = arms.into_iter().map(upright).collect();
        }
        // ‖: two bars, each top to bottom.
        "\\lVert" | "\\rVert" => {
            let x = 0.1 * H * scale;
            let gap = 0.2 * H * scale;
            return vec![
                line(&[(x, top), (x, bottom)]),
                line(&[(x + gap, top), (x + gap, bottom)]),
            ];
        }
        _ => stroke = line(&[(0.1 * H * scale, top), (0.1 * H * scale, bottom)]),
    }
    vec![stroke]
}

/// Vertical extent of each delimiter: the ink between it and its partner,
/// or a default height. Opening and closing brackets pair by nesting, and
/// bars pair in order.
fn delimiter_extents(
    labels: &[Option<String>],
    parts: &[Option<Ink>],
    scale: f64,
) -> Vec<(f64, f64)> {
    let default = (-DELIMITER_TOP * H * scale, DELIMITER_BOTTOM * H * scale);
    let mut partner: Vec<Option<usize>> = vec![None; labels.len()];
    let mut open: Vec<usize> = Vec::new();
    let mut bar: Option<usize> = None;
    for (i, label) in labels.iter().enumerate() {
        match label.as_deref() {
            Some("(" | "[" | "\\{" | "\\lVert") => open.push(i),
            Some(")" | "]" | "\\}" | "\\rVert") => {
                if let Some(j) = open.pop() {
                    partner[i] = Some(j);
                    partner[j] = Some(i);
                }
            }
            Some("|") => match bar.take() {
                Some(j) => {
                    partner[i] = Some(j);
                    partner[j] = Some(i);
                }
                None => bar = Some(i),
            },
            _ => {}
        }
    }
    (0..labels.len())
        .map(|i| {
            let Some(j) = partner[i] else { return default };
            let (a, b) = (i.min(j), i.max(j));
            parts[a + 1..b]
                .iter()
                .flatten()
                .fold(default, |(top, bottom), ink| {
                    (
                        top.min(ink.top - DELIMITER_PAD * H * scale),
                        bottom.max(ink.bottom + DELIMITER_PAD * H * scale),
                    )
                })
        })
        .collect()
}
