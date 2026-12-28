//! LaTeX to a formula layout tree, and back to canonical LaTeX.
//!
//! The parser reads the canonical, space-separated LaTeX of the InkCommons
//! maths recogniser (`x ^ { 2 } + \frac { a } { b }`) and the usual LaTeX of
//! formula editors such as MathLive (`x^2+\frac{a}{b}`, `\le`, `\left(`,
//! `\mathrm{d}`, `\dfrac`, spacing commands). Synonyms map to the one label
//! of the maths vocabulary v1 (`\le`, `\leqslant` → `\leq`), so a formula
//! is always written with one form per symbol. Spacing commands, `\left`,
//! `\right` and font commands are dropped: the layout spaces symbols itself.
//! A space between a number and the units that end a row (`0{,}25\,\mathrm{s}`)
//! marks those units (`mark_units`), so the layout can space them and write
//! them upright; their labels stay their letters.

use super::{
    extra_spacing, formula_forms, formula_labels, formula_truth, is_accent, is_integral, text_word,
    FormulaNode, RELATION_SPACE,
};

/// Why a LaTeX source could not become a layout tree. `at` is a byte offset
/// in the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LatexError {
    /// Nothing to write.
    Empty,
    /// A command or character outside the maths vocabulary v1.
    Unsupported { at: usize, token: String },
    /// A missing brace, argument or script base.
    Syntax { at: usize },
    /// Too deep or too long.
    TooLarge,
}

const MAX_SOURCE: usize = 4096;
const MAX_DEPTH: usize = 16;

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Open,
    Close,
    OpenBracket,
    CloseBracket,
    Sup,
    Sub,
    /// `&`, between the cells of a matrix row.
    Cell,
    /// `~`, a non-breaking space.
    Tie,
    Command(String),
    Char(char),
    /// The raw argument of `\text{…}` (or `\textrm`, `\mbox`…): words.
    Text(String),
}

fn tokens(source: &str) -> Result<Vec<(usize, Token)>, LatexError> {
    let mut out = Vec::new();
    let mut chars = source.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let token = match c {
            c if c.is_whitespace() => continue,
            '{' => Token::Open,
            '}' => Token::Close,
            '[' => Token::OpenBracket,
            ']' => Token::CloseBracket,
            '^' => Token::Sup,
            '_' => Token::Sub,
            '~' => Token::Tie,
            '&' => Token::Cell,
            '\\' => {
                let mut name = String::new();
                while let Some(&(_, next)) = chars.peek() {
                    if !next.is_ascii_alphabetic() {
                        break;
                    }
                    name.push(next);
                    chars.next();
                }
                if name.is_empty() {
                    let Some((_, next)) = chars.next() else {
                        return Err(LatexError::Syntax { at });
                    };
                    name.push(next);
                }
                if matches!(
                    name.as_str(),
                    "text" | "textrm" | "textit" | "textnormal" | "mbox"
                ) && chars.peek().is_some_and(|&(_, c)| c == '{')
                {
                    // Words in running text: read as written, spaces kept.
                    chars.next();
                    let mut text = String::new();
                    loop {
                        match chars.next() {
                            Some((_, '}')) => break,
                            Some((_, '{' | '\\')) | None => return Err(LatexError::Syntax { at }),
                            Some((_, c)) => text.push(c),
                        }
                    }
                    out.push((at, Token::Text(text)));
                    continue;
                }
                if name == "char" {
                    // `\char"0391` or `\char913`: the character itself.
                    let hex = chars.peek().is_some_and(|&(_, c)| c == '"');
                    if hex {
                        chars.next();
                    }
                    let mut digits = String::new();
                    while let Some(&(_, c)) = chars.peek() {
                        let digit = if hex {
                            c.is_ascii_hexdigit()
                        } else {
                            c.is_ascii_digit()
                        };
                        if !digit || digits.len() >= 8 {
                            break;
                        }
                        digits.push(c);
                        chars.next();
                    }
                    let code = u32::from_str_radix(&digits, if hex { 16 } else { 10 }).ok();
                    match code.and_then(char::from_u32) {
                        Some(c) => Token::Char(c),
                        None => {
                            return Err(LatexError::Unsupported {
                                at,
                                token: "\\char".into(),
                            })
                        }
                    }
                } else {
                    Token::Command(name)
                }
            }
            c => Token::Char(c),
        };
        // `\doubleprime` and ″ (‴) are two (three) primes. After `^` or `_`
        // they are the script's one argument, so they become a group:
        // `f^\doubleprime` reads as `f^{\prime\prime}`.
        // `\not\in` is ∉, `\not\ni` ∌, `\not\exists` ∄, `\not=` ≠.
        if let Some((_, Token::Command(not))) = out.last() {
            if not == "not" {
                let negated = match &token {
                    Token::Command(name) => match name.as_str() {
                        "in" => Some("notin"),
                        "ni" | "owns" => Some("notni"),
                        "exists" => Some("nexists"),
                        "subset" => Some("nsubset"),
                        "subseteq" => Some("nsubseteq"),
                        "supset" => Some("nsupset"),
                        "supseteq" => Some("nsupseteq"),
                        "lt" => Some("nless"),
                        "gt" => Some("ngtr"),
                        "le" | "leq" | "leqslant" => Some("nleq"),
                        "ge" | "geq" | "geqslant" => Some("ngeq"),
                        "approx" => Some("napprox"),
                        "Rightarrow" | "implies" => Some("nRightarrow"),
                        "Leftrightarrow" | "iff" => Some("nLeftrightarrow"),
                        _ => None,
                    },
                    Token::Char('=') => Some("neq"),
                    Token::Char('<') => Some("nless"),
                    Token::Char('>') => Some("ngtr"),
                    _ => None,
                };
                if let Some(negated) = negated {
                    out.last_mut().expect("checked").1 = Token::Command(negated.into());
                    continue;
                }
            }
        }
        let primes = match &token {
            Token::Command(name) if name == "doubleprime" => 2,
            Token::Char('″') => 2,
            Token::Char('‴') => 3,
            _ => 0,
        };
        if primes == 0 {
            out.push((at, token));
            continue;
        }
        let script = matches!(out.last(), Some((_, Token::Sup | Token::Sub)));
        if script {
            out.push((at, Token::Open));
        }
        for _ in 0..primes {
            out.push((at, Token::Command("prime".into())));
        }
        if script {
            out.push((at, Token::Close));
        }
    }
    Ok(out)
}

/// Commands that only space, size or style: dropped.
fn ignored(name: &str) -> bool {
    matches!(
        name,
        "," | ";"
            | ":"
            | "!"
            | " "
            | "quad"
            | "qquad"
            | "left"
            | "right"
            | "big"
            | "Big"
            | "bigg"
            | "Bigg"
            | "bigl"
            | "bigr"
            | "Bigl"
            | "Bigr"
            | "displaystyle"
            | "textstyle"
            | "limits"
            | "nolimits"
            | "middle"
            | "\\"
    )
}

/// A space a source may put between a value and its unit: `\,`, `\:`,
/// `\;`, `\ ` or `~`. Wider spaces (`\quad`) separate clauses.
fn unit_space(token: &Token) -> bool {
    match token {
        Token::Tie => true,
        Token::Command(name) => matches!(name.as_str(), "," | ":" | ";" | " "),
        _ => false,
    }
}

/// A number, as a unit follows it: a digit, with a power of ten
/// (`10^{-3}`) but not a degree sign.
fn is_number(node: &FormulaNode) -> bool {
    match node {
        FormulaNode::Symbol {
            label,
            sub: None,
            sup,
        } => {
            label.len() == 1
                && label.as_bytes()[0].is_ascii_digit()
                && !sup.as_deref().is_some_and(
                    |sup| matches!(sup, [FormulaNode::Symbol { label, .. }] if label == "\\circ"),
                )
        }
        _ => false,
    }
}

/// Mark the units of a row: after a number and a space (`unit_space`),
/// one-letter units (Latin letters, µ, Ω), each with an optional power,
/// side by side or joined by `/`, `.` or `\cdot`, up to the end of the row
/// or a relation: `0{,}25\,\mathrm{s}`, `25\,\mathrm{m}/\mathrm{s}`,
/// `9{,}8\,\mathrm{m.s^{-2}}`. Their labels become unit forms
/// (`\mathrm{s}`), labelled as their letters: the canonical LaTeX keeps
/// `s`. `starts` are the indices that follow such spaces. A row with an
/// integral sign before the run keeps its letters: `3\,dx` is a
/// differential.
fn mark_units(row: &mut [FormulaNode], starts: &[usize]) {
    let letter = |node: &FormulaNode| match node {
        FormulaNode::Symbol {
            label, sub: None, ..
        } => {
            (label.len() == 1 && label.as_bytes()[0].is_ascii_alphabetic())
                || matches!(label.as_str(), "\\mu" | "\\Omega")
        }
        _ => false,
    };
    let joiner = |node: &FormulaNode| {
        matches!(node, FormulaNode::Symbol { label, sub: None, sup: None }
            if matches!(label.as_str(), "/" | "." | "\\cdot"))
    };
    let relation = |node: &FormulaNode| match node {
        FormulaNode::Symbol { label, .. } => extra_spacing(label) == RELATION_SPACE,
        _ => false,
    };
    for &start in starts {
        // A degree sign added after the space: `20\,^{\circ}\mathrm{C}`.
        if !is_number(&row[start - 1]) {
            continue;
        }
        let integral = row[..start]
            .iter()
            .any(|n| matches!(n, FormulaNode::Symbol { label, .. } if is_integral(label)));
        let end = row[start..]
            .iter()
            .position(relation)
            .map_or(row.len(), |i| start + i);
        let run = &row[start..end];
        // Letters, with one joiner at most between two of them.
        let valid = !integral
            && run.first().is_some_and(letter)
            && run.last().is_some_and(letter)
            && run.iter().all(|n| letter(n) || joiner(n))
            && run.windows(2).all(|w| letter(&w[0]) || letter(&w[1]));
        if !valid {
            continue;
        }
        for node in &mut row[start..end] {
            match node {
                FormulaNode::Symbol { label, .. }
                    if !matches!(label.as_str(), "/" | "." | "\\cdot") =>
                {
                    *label = format!("\\mathrm{{{label}}}");
                }
                _ => {}
            }
        }
    }
}

/// Font and operator-name commands whose argument is written as is.
fn transparent(name: &str) -> bool {
    matches!(
        name,
        "mathrm"
            | "mathit"
            | "mathbf"
            | "mathsf"
            | "mathtt"
            | "mathnormal"
            | "text"
            | "textrm"
            | "operatorname"
            | "boldsymbol"
            | "bm"
            | "mathbb"
            | "mathcal"
    )
}

/// The label of a command or character in the maths vocabulary v1.
fn label(token: &Token) -> Option<String> {
    let name = match token {
        Token::Char(c) => {
            let text = match c {
                '−' | '–' => "-".to_string(),
                '×' => "\\times".to_string(),
                '÷' => "\\div".to_string(),
                '·' | '⋅' => "\\cdot".to_string(),
                '≤' | '⩽' => "\\leq".to_string(),
                '≥' | '⩾' => "\\geq".to_string(),
                '≠' => "\\neq".to_string(),
                '≈' => "\\approx".to_string(),
                '±' => "\\pm".to_string(),
                '→' => "\\to".to_string(),
                '∞' => "\\infty".to_string(),
                '*' | '∗' => "\\ast".to_string(),
                '∧' => "\\wedge".to_string(),
                '⊥' => "\\perp".to_string(),
                '‖' => return Some("\\Vert".into()),
                // Greek capitals drawn like Latin ones are Latin capitals, as
                // the recogniser reads them.
                'Α' => "A".to_string(),
                'Β' => "B".to_string(),
                'Ε' => "E".to_string(),
                'Ζ' => "Z".to_string(),
                'Η' => "H".to_string(),
                'Ι' => "I".to_string(),
                'Κ' => "K".to_string(),
                'Μ' => "M".to_string(),
                'Ν' => "N".to_string(),
                'Ο' => "O".to_string(),
                'Ρ' => "P".to_string(),
                'Τ' => "T".to_string(),
                'Χ' => "X".to_string(),
                c @ ('α'..='ω'
                | 'Γ'
                | 'Δ'
                | 'Θ'
                | 'Λ'
                | 'Ξ'
                | 'Π'
                | 'Σ'
                | 'Υ'
                | 'Φ'
                | 'Ψ'
                | 'Ω'
                | 'ϑ'
                | 'ϕ'
                | 'ϖ'
                | 'ϰ'
                | 'ϱ'
                | 'ϵ') => {
                    return greek(*c).filter(|l| formula_forms().any(|f| f == l));
                }
                '′' => "'".to_string(),
                'ℓ' => "\\ell".to_string(),
                '⇒' => "\\Rightarrow".to_string(),
                '⇐' => "\\Leftarrow".to_string(),
                '⇔' => "\\Leftrightarrow".to_string(),
                '←' => "\\leftarrow".to_string(),
                '↔' => "\\leftrightarrow".to_string(),
                '↦' => "\\mapsto".to_string(),
                '∃' => "\\exists".to_string(),
                '∄' => "\\nexists".to_string(),
                '∀' => "\\forall".to_string(),
                '¬' => "\\neg".to_string(),
                '∈' => "\\in".to_string(),
                '∉' => "\\notin".to_string(),
                '∋' => "\\ni".to_string(),
                '∌' => "\\notni".to_string(),
                '∪' => "\\cup".to_string(),
                '∩' => "\\cap".to_string(),
                '∨' => "\\vee".to_string(),
                '⊂' => "\\subset".to_string(),
                '⊃' => "\\supset".to_string(),
                '⊆' => "\\subseteq".to_string(),
                '⊇' => "\\supseteq".to_string(),
                '∁' => "\\complement".to_string(),
                '∅' => "\\emptyset".to_string(),
                '∂' => "\\partial".to_string(),
                '∬' => "\\iint".to_string(),
                '∭' => "\\iiint".to_string(),
                'ℕ' => "\\mathbb{N}".to_string(),
                'ℤ' => "\\mathbb{Z}".to_string(),
                '𝔻' => "\\mathbb{D}".to_string(),
                'ℚ' => "\\mathbb{Q}".to_string(),
                'ℝ' => "\\mathbb{R}".to_string(),
                'ℂ' => "\\mathbb{C}".to_string(),
                '∖' => "\\setminus".to_string(),
                '∷' => "\\Colon".to_string(),
                '∇' => "\\nabla".to_string(),
                '∮' => "\\oint".to_string(),
                '⊄' => "\\nsubset".to_string(),
                '⊈' => "\\nsubseteq".to_string(),
                '⊅' => "\\nsupset".to_string(),
                '⊉' => "\\nsupseteq".to_string(),
                '≮' => "\\nless".to_string(),
                '≯' => "\\ngtr".to_string(),
                '≰' => "\\nleq".to_string(),
                '≱' => "\\ngeq".to_string(),
                '≉' => "\\napprox".to_string(),
                '⇏' => "\\nRightarrow".to_string(),
                '⇎' => "\\nLeftrightarrow".to_string(),
                c => c.to_string(),
            };
            return formula_forms().any(|l| l == text).then_some(text);
        }
        Token::Command(name) => name.as_str(),
        _ => return None,
    };
    let canonical = match name {
        "le" | "leqslant" | "leq" => "leq",
        "ge" | "geqslant" | "geq" => "geq",
        "ne" | "neq" => "neq",
        "lt" => return Some("<".into()),
        "gt" => return Some(">".into()),
        "rightarrow" | "longrightarrow" | "rarr" => "to",
        "lbrace" | "{" => return Some("\\{".into()),
        "rbrace" | "}" => return Some("\\}".into()),
        "vert" | "mid" | "lvert" | "rvert" => return Some("|".into()),
        "lparen" => return Some("(".into()),
        "rparen" => return Some(")".into()),
        "lbrack" => return Some("[".into()),
        "rbrack" => return Some("]".into()),
        "prime" => return Some("'".into()),
        "cdotp" | "centerdot" => "cdot",
        "ast" | "star" => "ast",
        "colon" => return Some(":".into()),
        "land" => "wedge",
        "lor" => "vee",
        "implies" | "Longrightarrow" | "rArr" | "Rarr" => "Rightarrow",
        "impliedby" | "Longleftarrow" | "lArr" | "Larr" => "Leftarrow",
        "iff" | "Longleftrightarrow" | "lrArr" | "Harr" | "Lrarr" => "Leftrightarrow",
        "gets" | "longleftarrow" | "larr" => "leftarrow",
        "longleftrightarrow" | "harr" | "lrarr" => "leftrightarrow",
        "longmapsto" => "mapsto",
        "lnot" => "neg",
        "owns" => "ni",
        "varnothing" => "emptyset",
        "varUpsilon" => "Upsilon",
        "Alpha" => return Some("A".into()),
        "Beta" => return Some("B".into()),
        "Epsilon" => return Some("E".into()),
        "Zeta" => return Some("Z".into()),
        "Eta" => return Some("H".into()),
        "Iota" => return Some("I".into()),
        "Kappa" => return Some("K".into()),
        "Mu" => return Some("M".into()),
        "Nu" => return Some("N".into()),
        "Omicron" => return Some("O".into()),
        "Rho" => return Some("P".into()),
        "Tau" => return Some("T".into()),
        "Chi" => return Some("X".into()),
        "smallsetminus" => "setminus",
        "nleqslant" | "nle" => "nleq",
        "ngeqslant" | "nge" => "ngeq",
        // `\|` and `\Vert`: a norm bar, opening or closing by its place.
        "|" | "Vert" => return Some("\\Vert".into()),
        "exponentialE" => return Some("e".into()),
        "imaginaryI" => return Some("i".into()),
        "differentialD" => return Some("d".into()),
        other => other,
    };
    let text = format!("\\{canonical}");
    (text != "\\sqrt" && formula_forms().any(|l| l == text)).then_some(text)
}

/// The command of a Greek letter written as its character: ε is the
/// `\varepsilon` form and ϵ `\epsilon`, φ `\varphi` and ϕ `\phi`.
fn greek(c: char) -> Option<String> {
    let name = match c {
        'α' => "alpha",
        'β' => "beta",
        'γ' => "gamma",
        'δ' => "delta",
        'ϵ' => "epsilon",
        'ε' => "varepsilon",
        'ζ' => "zeta",
        'η' => "eta",
        'θ' => "theta",
        'ϑ' => "vartheta",
        'ι' => "iota",
        'κ' => "kappa",
        'ϰ' => "varkappa",
        'λ' => "lambda",
        'μ' => "mu",
        'ν' => "nu",
        'ξ' => "xi",
        'ο' => "omicron",
        'π' => "pi",
        'ϖ' => "varpi",
        'ρ' => "rho",
        'ϱ' => "varrho",
        'σ' => "sigma",
        'ς' => "varsigma",
        'τ' => "tau",
        'υ' => "upsilon",
        'ϕ' => "phi",
        'φ' => "varphi",
        'χ' => "chi",
        'ψ' => "psi",
        'ω' => "omega",
        'Γ' => "Gamma",
        'Δ' => "Delta",
        'Θ' => "Theta",
        'Λ' => "Lambda",
        'Ξ' => "Xi",
        'Π' => "Pi",
        'Σ' => "Sigma",
        'Υ' => "Upsilon",
        'Φ' => "Phi",
        'Ψ' => "Psi",
        'Ω' => "Omega",
        _ => return None,
    };
    Some(format!("\\{name}"))
}

struct Parser {
    tokens: Vec<(usize, Token)>,
    at: usize,
    end: usize,
    /// Inside a matrix: `&`, `\\` and `\end` close a cell.
    matrix: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at).map(|(_, t)| t)
    }

    fn offset(&self) -> usize {
        self.tokens.get(self.at).map_or(self.end, |(at, _)| *at)
    }

    fn expect(&mut self, token: Token) -> Result<(), LatexError> {
        if self.peek() == Some(&token) {
            self.at += 1;
            Ok(())
        } else {
            Err(LatexError::Syntax { at: self.offset() })
        }
    }

    /// A row until `}`, `]` (inside a root index) or the end.
    fn row(&mut self, depth: usize, in_index: bool) -> Result<Vec<FormulaNode>, LatexError> {
        if depth > MAX_DEPTH {
            return Err(LatexError::TooLarge);
        }
        let mut row: Vec<FormulaNode> = Vec::new();
        // Where a space after a number puts what follows: maybe units.
        let mut unit_starts: Vec<usize> = Vec::new();
        loop {
            match self.peek() {
                None | Some(Token::Close) => break,
                Some(Token::CloseBracket) if in_index => break,
                Some(Token::Cell) if self.matrix > 0 => break,
                Some(Token::Command(name))
                    if self.matrix > 0 && (name == "\\" || name == "end") =>
                {
                    break
                }
                // Alignment marks outside a matrix: nothing to write.
                Some(Token::Cell) => self.at += 1,
                Some(token) if unit_space(token) => {
                    if row.last().is_some_and(is_number) && unit_starts.last() != Some(&row.len()) {
                        unit_starts.push(row.len());
                    }
                    self.at += 1;
                }
                Some(Token::Sup | Token::Sub) => {
                    // Scripts on the last symbol of the row, as in `{x}^2`.
                    let at = self.offset();
                    let Some(
                        FormulaNode::Symbol { .. }
                        | FormulaNode::Root { .. }
                        | FormulaNode::Accent { .. },
                    ) = row.last()
                    else {
                        return Err(LatexError::Syntax { at });
                    };
                    let last = row.last_mut().unwrap();
                    self.scripts(last, depth)?;
                }
                _ => {
                    let mut nodes = self.atom(depth)?;
                    if let Some(last) = nodes.last_mut() {
                        if matches!(self.peek(), Some(Token::Sup | Token::Sub)) {
                            if matches!(last, FormulaNode::Fraction { .. }) {
                                return Err(LatexError::Syntax { at: self.offset() });
                            }
                            self.scripts(last, depth)?;
                        }
                    }
                    row.extend(nodes);
                }
            }
        }
        mark_units(&mut row, &unit_starts);
        pair_norms(&mut row);
        absolute_values(&mut row).map_err(|()| LatexError::Unsupported {
            at: self.offset(),
            token: "\\mathrm{abs}".into(),
        })?;
        Ok(row)
    }

    fn scripts(&mut self, node: &mut FormulaNode, depth: usize) -> Result<(), LatexError> {
        while let Some(kind @ (Token::Sup | Token::Sub)) = self.peek().cloned() {
            let at = self.offset();
            self.at += 1;
            let script = self.argument(depth + 1)?;
            let slot = match (&mut *node, kind) {
                (
                    FormulaNode::Symbol { sup, .. }
                    | FormulaNode::Root { sup, .. }
                    | FormulaNode::Accent { sup, .. },
                    Token::Sup,
                ) => sup,
                (
                    FormulaNode::Symbol { sub, .. }
                    | FormulaNode::Root { sub, .. }
                    | FormulaNode::Accent { sub, .. },
                    _,
                ) => sub,
                _ => return Err(LatexError::Syntax { at }),
            };
            if slot.is_some() {
                // `x^2^3` is ambiguous in LaTeX too.
                return Err(LatexError::Syntax { at });
            }
            // An empty script, `x^{}`, is an empty box: typing is not over.
            *slot = Some(script);
        }
        Ok(())
    }

    /// A braced group or a single token, as the argument of a command or script.
    fn argument(&mut self, depth: usize) -> Result<Vec<FormulaNode>, LatexError> {
        while self.peek() == Some(&Token::Tie) {
            self.at += 1;
        }
        if self.peek() == Some(&Token::Open) {
            self.at += 1;
            let row = self.row(depth, false)?;
            self.expect(Token::Close)?;
            return Ok(row);
        }
        if self.peek().is_none() {
            return Err(LatexError::Syntax { at: self.end });
        }
        self.atom(depth)
    }

    /// One symbol, group, fraction or root, before its scripts. Groups give
    /// their nodes; ignored commands give none.
    fn atom(&mut self, depth: usize) -> Result<Vec<FormulaNode>, LatexError> {
        let at = self.offset();
        let Some(token) = self.peek().cloned() else {
            return Err(LatexError::Syntax { at });
        };
        self.at += 1;
        match token {
            Token::Open => {
                let row = self.row(depth + 1, false)?;
                self.expect(Token::Close)?;
                Ok(row)
            }
            Token::Text(text) => {
                // One symbol per word, `\text{pair}`: the layout writes it
                // as a joined cursive word with a word space around it.
                let mut words = Vec::new();
                for word in text.split_whitespace() {
                    let form = format!("\\text{{{word}}}");
                    if text_word(&form).is_none() {
                        return Err(LatexError::Unsupported { at, token: form });
                    }
                    words.push(FormulaNode::symbol(&form));
                }
                Ok(words)
            }
            Token::Tie => Ok(Vec::new()),
            Token::OpenBracket => Ok(vec![FormulaNode::symbol("[")]),
            Token::CloseBracket => Ok(vec![FormulaNode::symbol("]")]),
            Token::Command(name) if ignored(&name) => {
                // `\left.` and `\right.` are invisible delimiters.
                if matches!(name.as_str(), "left" | "right" | "middle")
                    && self.peek() == Some(&Token::Char('.'))
                {
                    self.at += 1;
                }
                Ok(Vec::new())
            }
            Token::Command(name) if name == "placeholder" => {
                // A formula editor's empty slot, `\placeholder[id]{}`:
                // nothing to write, its box stays empty.
                if self.peek() == Some(&Token::OpenBracket) {
                    self.at += 1;
                    while !matches!(self.peek(), None | Some(Token::CloseBracket)) {
                        self.at += 1;
                    }
                    self.expect(Token::CloseBracket)?;
                }
                if self.peek() == Some(&Token::Open) {
                    self.argument(depth + 1)?;
                }
                Ok(Vec::new())
            }
            Token::Command(name) if transparent(&name) => {
                let row = self.argument(depth + 1)?;
                // ℕ ℤ 𝔻 ℚ ℝ ℂ: the double-struck letters of the number sets.
                if name == "mathbb" {
                    if let [FormulaNode::Symbol {
                        label,
                        sub: None,
                        sup: None,
                    }] = row.as_slice()
                    {
                        let form = format!("\\mathbb{{{label}}}");
                        if formula_forms().any(|l| l == form) {
                            return Ok(vec![FormulaNode::symbol(&form)]);
                        }
                    }
                }
                // `\operatorname{sin}`, `\mathrm{ln}`: the function's own label.
                let word: Option<String> = row
                    .iter()
                    .map(|node| match node {
                        FormulaNode::Symbol {
                            label,
                            sub: None,
                            sup: None,
                        } if label.len() == 1 => Some(label.clone()),
                        _ => None,
                    })
                    .collect();
                if let Some(word) = word.filter(|w| w.len() > 1) {
                    // `\mathrm{abs}(x)` is |x|: the row rewrites it.
                    if word == "abs" {
                        return Ok(vec![FormulaNode::symbol(ABS)]);
                    }
                    let text = format!("\\{word}");
                    if formula_labels().any(|l| l == text) {
                        return Ok(vec![FormulaNode::symbol(&text)]);
                    }
                }
                Ok(row)
            }
            Token::Command(name)
                if is_accent(&format!("\\{name}"))
                    || matches!(name.as_str(), "widehat" | "widetilde") =>
            {
                // One form per mark: `\widehat` is `\hat`, `\widetilde` `\tilde`.
                let name = match name.as_str() {
                    "widehat" => "hat".to_string(),
                    "widetilde" => "tilde".to_string(),
                    _ => name,
                };
                let mut body = self.argument(depth + 1)?;
                // `\vec{i}` and `\vec{j}`: the dotless letters under the arrow.
                if name == "vec" {
                    if let [FormulaNode::Symbol {
                        label,
                        sub: None,
                        sup: None,
                    }] = body.as_mut_slice()
                    {
                        match label.as_str() {
                            "i" => *label = "\\imath".into(),
                            "j" => *label = "\\jmath".into(),
                            _ => {}
                        }
                    }
                }
                Ok(vec![FormulaNode::Accent {
                    label: format!("\\{name}"),
                    body,
                    sub: None,
                    sup: None,
                }])
            }
            Token::Command(name) if name == "begin" => self.environment(at, depth),
            Token::Command(name)
                if matches!(name.as_str(), "frac" | "dfrac" | "tfrac" | "cfrac") =>
            {
                // An empty numerator or denominator is an empty box.
                let numerator = self.argument(depth + 1)?;
                let denominator = self.argument(depth + 1)?;
                Ok(vec![FormulaNode::Fraction {
                    numerator,
                    denominator,
                }])
            }
            Token::Command(name) if name == "sqrt" => {
                let index = if self.peek() == Some(&Token::OpenBracket) {
                    self.at += 1;
                    let index = self.row(depth + 1, true)?;
                    self.expect(Token::CloseBracket)?;
                    (!index.is_empty()).then_some(index)
                } else {
                    None
                };
                let radicand = self.argument(depth + 1)?;
                Ok(vec![FormulaNode::Root {
                    index,
                    radicand,
                    sub: None,
                    sup: None,
                }])
            }
            token => match label(&token) {
                Some(label) => Ok(vec![FormulaNode::symbol(&label)]),
                None => Err(LatexError::Unsupported {
                    at,
                    token: match token {
                        Token::Command(name) => format!("\\{name}"),
                        Token::Char(c) => c.to_string(),
                        _ => String::new(),
                    },
                }),
            },
        }
    }
}

impl Parser {
    /// The name in `{…}` after `\begin` or `\end`.
    fn environment_name(&mut self) -> Result<String, LatexError> {
        self.expect(Token::Open)?;
        let mut name = String::new();
        while let Some(Token::Char(c)) = self.peek() {
            name.push(*c);
            self.at += 1;
        }
        self.expect(Token::Close)?;
        Ok(name)
    }

    /// A matrix environment, after its `\begin`: the grid, in its brackets.
    fn environment(&mut self, at: usize, depth: usize) -> Result<Vec<FormulaNode>, LatexError> {
        let name = self.environment_name()?;
        let brackets = match name.as_str() {
            "matrix" => None,
            "pmatrix" => Some(("(", ")")),
            "bmatrix" => Some(("[", "]")),
            "vmatrix" => Some(("|", "|")),
            _ => {
                return Err(LatexError::Unsupported {
                    at,
                    token: format!("\\begin{{{name}}}"),
                })
            }
        };
        if depth > MAX_DEPTH {
            return Err(LatexError::TooLarge);
        }
        self.matrix += 1;
        let mut rows: Vec<Vec<Vec<FormulaNode>>> = vec![Vec::new()];
        loop {
            let cell = self.row(depth + 1, false)?;
            rows.last_mut().expect("a row").push(cell);
            match self.peek() {
                Some(Token::Cell) => self.at += 1,
                Some(Token::Command(c)) if c == "\\" => {
                    self.at += 1;
                    rows.push(Vec::new());
                }
                Some(Token::Command(c)) if c == "end" => {
                    self.at += 1;
                    break;
                }
                _ => return Err(LatexError::Syntax { at: self.offset() }),
            }
        }
        self.matrix -= 1;
        if self.environment_name()? != name {
            return Err(LatexError::Syntax { at: self.offset() });
        }
        // A last `\\` before `\end` opens no row.
        if rows.len() > 1 && rows.last().is_some_and(|r| r.len() == 1 && r[0].is_empty()) {
            rows.pop();
        }
        let matrix = FormulaNode::Matrix { rows };
        Ok(match brackets {
            None => vec![matrix],
            Some((open, close)) => vec![
                FormulaNode::symbol(open),
                matrix,
                FormulaNode::symbol(close),
            ],
        })
    }
}

/// The marker `\mathrm{abs}` leaves for `absolute_values`.
const ABS: &str = "\\mathrm{abs}";

/// `\|` and `\Vert` bars of a row, as norm bars: the first opens, the next
/// closes, and so on.
fn pair_norms(row: &mut [FormulaNode]) {
    let mut open = false;
    for node in row {
        if let FormulaNode::Symbol { label, .. } = node {
            if label == "\\Vert" {
                *label = if open { "\\rVert" } else { "\\lVert" }.into();
                open = !open;
            }
        }
    }
}

/// `\mathrm{abs}(x)` as |x|: the parentheses that follow become bars.
/// Without them there is nothing to write.
fn absolute_values(row: &mut Vec<FormulaNode>) -> Result<(), ()> {
    let is = |node: &FormulaNode, text: &str| matches!(node, FormulaNode::Symbol { label, sub: None, sup: None } if label == text);
    while let Some(at) = row.iter().position(|n| is(n, ABS)) {
        if !row.get(at + 1).is_some_and(|n| is(n, "(")) {
            return Err(());
        }
        let mut depth = 0;
        let mut close = None;
        for (i, node) in row.iter().enumerate().skip(at + 1) {
            if is(node, "(") {
                depth += 1;
            } else if is(node, ")") {
                depth -= 1;
                if depth == 0 {
                    close = Some(i);
                    break;
                }
            }
        }
        let close = close.ok_or(())?;
        for i in [at + 1, close] {
            if let FormulaNode::Symbol { label, .. } = &mut row[i] {
                *label = "|".into();
            }
        }
        row.remove(at);
    }
    Ok(())
}

/// Read LaTeX as a formula layout tree in the maths vocabulary v1.
pub fn parse_formula_latex(source: &str) -> Result<Vec<FormulaNode>, LatexError> {
    if source.len() > MAX_SOURCE {
        return Err(LatexError::TooLarge);
    }
    let mut parser = Parser {
        tokens: tokens(source)?,
        at: 0,
        end: source.len(),
        matrix: 0,
    };
    let row = parser.row(0, false)?;
    if parser.peek().is_some() {
        return Err(LatexError::Syntax {
            at: parser.offset(),
        });
    }
    if row.is_empty() {
        return Err(LatexError::Empty);
    }
    Ok(row)
}

/// The canonical LaTeX of a tree, as the maths recogniser writes it: one
/// token per symbol, separated by spaces, scripts and arguments in braces.
pub fn formula_latex(row: &[FormulaNode]) -> String {
    let mut out = Vec::new();
    write_row(row, &mut out);
    out.join(" ")
}

fn write_group(row: &[FormulaNode], out: &mut Vec<String>) {
    out.push("{".into());
    write_row(row, out);
    out.push("}".into());
}

fn write_scripts(
    sub: &Option<Vec<FormulaNode>>,
    sup: &Option<Vec<FormulaNode>>,
    out: &mut Vec<String>,
) {
    if let Some(sub) = sub {
        out.push("_".into());
        write_group(sub, out);
    }
    if let Some(sup) = sup {
        out.push("^".into());
        write_group(sup, out);
    }
}

fn write_row(row: &[FormulaNode], out: &mut Vec<String>) {
    for node in row {
        match node {
            FormulaNode::Symbol { label, sub, sup } => {
                out.push(formula_truth(label).to_string());
                write_scripts(sub, sup, out);
            }
            FormulaNode::Fraction {
                numerator,
                denominator,
            } => {
                out.push("\\frac".into());
                write_group(numerator, out);
                write_group(denominator, out);
            }
            FormulaNode::Root {
                index,
                radicand,
                sub,
                sup,
            } => {
                out.push("\\sqrt".into());
                if let Some(index) = index {
                    out.push("[".into());
                    write_row(index, out);
                    out.push("]".into());
                }
                write_group(radicand, out);
                write_scripts(sub, sup, out);
            }
            FormulaNode::Accent {
                label,
                body,
                sub,
                sup,
            } => {
                out.push(label.clone());
                write_group(body, out);
                write_scripts(sub, sup, out);
            }
            FormulaNode::Matrix { rows } => {
                out.push("\\begin{matrix}".into());
                for (i, row) in rows.iter().enumerate() {
                    if i > 0 {
                        out.push("\\\\".into());
                    }
                    for (j, cell) in row.iter().enumerate() {
                        if j > 0 {
                            out.push("&".into());
                        }
                        write_row(cell, out);
                    }
                }
                out.push("\\end{matrix}".into());
            }
        }
    }
}
