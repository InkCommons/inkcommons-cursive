//! Capitales ornées (ornate capitals) are a layout choice independent of the hand.
use crate::letters::{Cubic, Point};
use crate::symbols::Stroke;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum OrnateCapitals {
    #[default]
    Sentence,
    Word,
    Always,
    Never,
}

impl OrnateCapitals {
    pub fn from_id(id: u32) -> Option<Self> {
        Some(match id {
            0 => Self::Sentence,
            1 => Self::Word,
            2 => Self::Always,
            3 => Self::Never,
            _ => return None,
        })
    }

    pub fn applies(self, at: CapitalContext) -> bool {
        match self {
            Self::Sentence => at == CapitalContext::Sentence,
            Self::Word => at != CapitalContext::Inside,
            Self::Always => true,
            Self::Never => false,
        }
    }
}

/// Context before the next character, including across layout fragments.
/// This punctuation heuristic does not infer abbreviations or proper names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum CapitalContext {
    #[default]
    Sentence,
    Word,
    Inside,
}

impl CapitalContext {
    pub fn from_id(id: u32) -> Option<Self> {
        Some(match id {
            0 => Self::Sentence,
            1 => Self::Word,
            2 => Self::Inside,
            _ => return None,
        })
    }

    pub fn after(self, c: char) -> Self {
        match c {
            '.' | '!' | '?' | '…' | '。' | '！' | '？' | '؟' | '\n' => Self::Sentence,
            c if c.is_alphanumeric() => Self::Inside,
            '\u{300}'..='\u{36f}' => self,
            _ if self == Self::Sentence => Self::Sentence,
            _ => Self::Word,
        }
    }
}

/// Why a capital is written plain regardless of the ornate setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlainToken {
    /// Two or more capitals without lowercase letters.
    Acronym,
    /// Next to digits or after a number: an identifier or a unit symbol.
    Numeric,
}

/// Capitals that are always written plain, whatever the ornate setting.
///
/// Ornate capitals only begin ordinary words. A whitespace-separated token is
/// written with plain capitals, detached from each other, when it is
/// - an acronym: two or more capitals and no lowercase letter (LED, USB, DC);
/// - an identifier: a capital and a digit (TP1, R1, D1, 5V, A4);
/// - a unit with a degree sign (°C, 70°C);
/// - a short unit after a number (5 V, 330 Ω, 20 mA, 10 kHz).
///
/// Capitals of tokens with a digit, a degree sign or after a number stand
/// as tall as the digits beside them.
///
/// Returns one entry per `char` of `text`, set on the capitals of such tokens.
pub(crate) fn plain_tokens(text: &str) -> Vec<Option<PlainToken>> {
    let chars: Vec<char> = text.chars().collect();
    let mut plain = vec![None; chars.len()];
    let mut after_number = false;
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        let token = &chars[start..i];
        let letters = token.iter().filter(|c| c.is_alphabetic()).count();
        let upper = token.iter().filter(|c| c.is_uppercase()).count();
        let lower = token.iter().any(|c| c.is_lowercase());
        let digit = token.iter().any(|c| c.is_numeric());
        let degree = token.contains(&'°');
        let unit = after_number && letters <= 3 && !digit;
        let kind = if digit || degree || (unit && upper > 0) {
            Some(PlainToken::Numeric)
        } else if upper >= 2 && !lower {
            Some(PlainToken::Acronym)
        } else {
            None
        };
        if upper > 0 {
            for (k, c) in token.iter().enumerate() {
                if c.is_uppercase() {
                    plain[start + k] = kind;
                }
            }
        }
        after_number = token
            .iter()
            .rev()
            .find(|c| c.is_alphanumeric())
            .is_some_and(|c| c.is_numeric());
    }
    plain
}

fn lines(points: &[Point]) -> Stroke {
    (
        points[0],
        points.windows(2).map(|p| Cubic(p[0], p[1], p[1])).collect(),
    )
}

// Detached, handwritten block capitals. The same pen, dynamics, slant and
// variation apply to these paths as to the cursive lowercase that follows.
pub(crate) fn plain(c: char) -> Option<(f64, Vec<Stroke>)> {
    let line = |x, y, a, b| lines(&[(x, y), (a, b)]);
    let stem = || line(0.16, 2.52, 0.16, 0.);
    let bowl = || {
        (
            (0.16, 2.5),
            vec![Cubic((2.02, 2.8), (2.14, 1.08), (0.16, 1.20))],
        )
    };
    let oval = || {
        (
            (0.99, 2.54),
            vec![
                Cubic((-0.15, 2.6), (-0.18, 0.), (0.94, 0.)),
                Cubic((2.11, -0.01), (2.12, 2.55), (0.99, 2.54)),
            ],
        )
    };
    let arc = || {
        (
            (1.73, 2.20),
            vec![
                Cubic((1.11, 3.03), (0.10, 2.31), (0.12, 1.20)),
                Cubic((0.13, 0.14), (0.93, -0.42), (1.72, 0.35)),
            ],
        )
    };
    let mut strokes = Vec::new();
    let w = match c {
        'A' => {
            strokes.push(lines(&[(0.05, 0.), (0.97, 2.55), (1.88, 0.)]));
            strokes.push(line(0.38, 1.01, 1.56, 1.04));
            1.94
        }
        'B' => {
            strokes.push(stem());
            strokes.push(bowl());
            strokes.push((
                (0.16, 1.20),
                vec![Cubic((2.26, 1.41), (2.2, -0.18), (0.16, 0.02))],
            ));
            1.81
        }
        'C' => {
            strokes.push(arc());
            1.82
        }
        'D' => {
            strokes.push(stem());
            strokes.push((
                (0.16, 2.51),
                vec![Cubic((2.44, 2.81), (2.42, -0.22), (0.16, 0.01))],
            ));
            1.98
        }
        'E' | 'F' => {
            strokes.push(stem());
            strokes.push(line(0.16, 2.5, 1.6, 2.53));
            strokes.push(line(0.16, 1.26, 1.35, 1.29));
            if c == 'E' {
                strokes.push(line(0.16, 0., 1.64, 0.03));
            }
            1.72
        }
        'G' => {
            strokes.push(arc());
            strokes.push(lines(&[(1.72, 0.35), (1.72, 1.16), (1.03, 1.16)]));
            1.91
        }
        'H' => {
            strokes.push(stem());
            strokes.push(line(1.71, 2.5, 1.71, 0.));
            strokes.push(line(0.16, 1.22, 1.71, 1.25));
            1.84
        }
        'I' => {
            strokes.push(line(0.42, 2.52, 0.42, 0.));
            strokes.push(line(0.08, 2.52, 0.77, 2.52));
            strokes.push(line(0.08, 0., 0.77, 0.));
            0.84
        }
        'J' => {
            strokes.push((
                (1.19, 2.52),
                vec![
                    Cubic((1.19, 1.88), (1.23, 0.81), (1.18, 0.52)),
                    Cubic((1.09, -0.21), (0.20, -0.11), (0.09, 0.45)),
                ],
            ));
            1.37
        }
        'K' => {
            strokes.push(stem());
            strokes.push(line(1.68, 2.52, 0.16, 1.03));
            strokes.push(line(0.54, 1.4, 1.79, 0.));
            1.86
        }
        'L' => {
            strokes.push(lines(&[(0.16, 2.53), (0.16, 0.), (1.52, 0.03)]));
            1.60
        }
        'M' => {
            strokes.push(lines(&[
                (0.13, 0.),
                (0.17, 2.53),
                (1.20, 0.61),
                (2.17, 2.53),
                (2.21, 0.),
            ]));
            2.35
        }
        'N' => {
            strokes.push(lines(&[(0.16, 0.), (0.16, 2.53), (1.80, 0.), (1.80, 2.53)]));
            1.94
        }
        'O' | 'Q' => {
            strokes.push(oval());
            if c == 'Q' {
                strokes.push(line(1.14, 0.68, 1.94, -0.12));
            }
            1.98
        }
        'P' | 'R' => {
            strokes.push(stem());
            strokes.push(bowl());
            if c == 'R' {
                strokes.push(line(0.77, 1.23, 1.74, 0.));
            }
            1.80
        }
        'S' => {
            strokes.push((
                (1.59, 2.18),
                vec![
                    Cubic((1.1, 2.98), (-0.86, 2.22), (0.93, 1.26)),
                    Cubic((2.68, 0.39), (0.85, -0.58), (0.11, 0.39)),
                ],
            ));
            1.78
        }
        'T' => {
            strokes.push(line(0.03, 2.50, 1.90, 2.52));
            strokes.push(line(0.96, 2.51, 0.96, 0.));
            1.93
        }
        'U' => {
            strokes.push((
                (0.15, 2.53),
                vec![
                    Cubic((0.15, 2.10), (0.14, 1.17), (0.15, 0.78)),
                    Cubic((0.16, -0.25), (1.76, -0.26), (1.76, 0.78)),
                    Cubic((1.76, 1.35), (1.76, 2.15), (1.76, 2.53)),
                ],
            ));
            1.90
        }
        'V' => {
            strokes.push(lines(&[(0.07, 2.53), (0.99, 0.), (1.91, 2.53)]));
            1.98
        }
        'W' => {
            strokes.push(lines(&[
                (0.06, 2.53),
                (0.69, 0.),
                (1.36, 1.99),
                (2.03, 0.),
                (2.64, 2.53),
            ]));
            2.7
        }
        'X' => {
            strokes.push(line(0.09, 2.53, 1.77, 0.));
            strokes.push(line(1.79, 2.53, 0.07, 0.));
            1.89
        }
        'Y' => {
            strokes.push(lines(&[(0.06, 2.53), (0.98, 1.23), (0.98, 0.)]));
            strokes.push(line(1.89, 2.53, 0.98, 1.23));
            1.96
        }
        'Z' => {
            strokes.push(lines(&[
                (0.09, 2.50),
                (1.74, 2.52),
                (0.08, 0.),
                (1.82, 0.02),
            ]));
            1.91
        }
        'Æ' | 'Œ' => {
            if c == 'Æ' {
                strokes.push(line(0.06, 0., 1.8, 2.52));
                strokes.push(line(0.75, 1.05, 1.8, 1.05));
            } else {
                strokes.push(oval());
            }
            strokes.push(lines(&[(3.15, 2.52), (1.80, 2.52), (1.8, 0.), (3.15, 0.)]));
            strokes.push(line(1.8, 1.25, 2.93, 1.26));
            3.24
        }
        _ => return None,
    };
    Some((w, strokes))
}

#[cfg(test)]
mod tests {
    use super::{plain_tokens, PlainToken};

    fn marked(text: &str) -> String {
        text.chars()
            .zip(plain_tokens(text))
            .filter_map(|(c, p)| p.map(|_| c))
            .collect()
    }

    #[test]
    fn acronyms_identifiers_and_units_are_plain() {
        assert_eq!(marked("Status LED"), "LED");
        assert_eq!(marked("Check TP1 now"), "TP");
        assert_eq!(marked("R1 D1 J1 +5V USB-C I/O"), "RDJVUSBCIO");
        assert_eq!(marked("Format A4, LED."), "ALED");
        assert_eq!(marked("64.2 °C"), "C");
        assert_eq!(marked("Target 70°C"), "C");
        assert_eq!(marked("5 V, 330 Ω, 20 mA, 10 kHz"), "VΩAH");
        assert_eq!(marked("I am Alice. Wi-Fi ChatGPT x²"), "");
        assert_eq!(marked("3 Pears and 2 Apples"), "");
        let kinds = plain_tokens("LED TP1 °C");
        assert_eq!(kinds[0], Some(PlainToken::Acronym));
        assert_eq!(kinds[4], Some(PlainToken::Numeric));
        assert_eq!(kinds[9], Some(PlainToken::Numeric));
    }
}
