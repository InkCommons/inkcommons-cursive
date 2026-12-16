//! Synthetic samples following the InkCommons InkML annotation profile v1.
use crate::PenPoint;
use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InkmlError {
    NoInk,
    InvalidLanguage,
    InvalidXmlCharacter,
    InvalidLetter,
    NonFiniteSample,
    IndexOverflow,
}

const HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ink xmlns="http://www.w3.org/2003/InkML">
  <context>
    <traceFormat>
      <channel name="X" type="decimal"/>
      <channel name="Y" type="decimal"/>
      <channel name="T" type="decimal" units="ms"/>
      <channel name="F" type="decimal"/>
    </traceFormat>
  </context>
"#;

fn annotation(out: &mut String, kind: &str, value: &str) -> Result<(), InkmlError> {
    write!(out, r#"  <annotation type="{kind}">"#).unwrap();
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            '\t' | '\n' | ' '..='\u{fffd}' | '\u{10000}'.. => out.push(c),
            _ => return Err(InkmlError::InvalidXmlCharacter),
        }
    }
    out.push_str("</annotation>\n");
    Ok(())
}

// Only fixed strings and decimal indices enter the JSON, so its contents
// are also safe as XML character data. All free text goes through annotation().
fn profile(out: &mut String, points: &[PenPoint], scalars: usize) -> Result<(), InkmlError> {
    if scalars > u32::MAX as usize || points.len() > u32::MAX as usize {
        return Err(InkmlError::IndexOverflow);
    }
    out.push_str(r#"  <annotation type="inkcommons-profile" encoding="application/json">"#);
    out.push_str(r#"{"version":1,"traceIds":["#);
    let mut ranges = vec![String::new(); scalars];
    for (stroke, samples) in strokes(points).enumerate() {
        if stroke != 0 {
            out.push(',');
        }
        write!(out, r#""t{stroke}""#).unwrap();
        // A joined stroke can span letters. A later stroke can revisit any
        // earlier letter, so accumulate runs by source index in drawing order.
        let mut start = 0;
        for run in samples.chunk_by(|a, b| a.letter == b.letter) {
            let ink = ranges
                .get_mut(run[0].letter as usize)
                .ok_or(InkmlError::InvalidLetter)?;
            let end = start + run.len();
            if !ink.is_empty() {
                ink.push(',');
            }
            write!(ink, r#"{{"stroke":{stroke},"start":{start},"end":{end}}}"#).unwrap();
            start = end;
        }
    }
    out.push_str(r#"],"truthSpans":["#);
    let mut separator = "";
    for (start, ink) in ranges.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
        let end = start + 1;
        write!(out, r#"{separator}{{"kind":"character","chars":{{"start":{start},"end":{end}}},"ink":[{ink}]}}"#).unwrap();
        separator = ",";
    }
    out.push_str("],\"recognition\":null}</annotation>\n");
    Ok(())
}

fn strokes(points: &[PenPoint]) -> impl Iterator<Item = &[PenPoint]> {
    points.chunk_by(|_, next| next.pen_down != 0)
}

/// Export the original text and its ordered layout samples as UTF-8 InkML.
///
/// Pass the same hand name and seed used for layout and a BCP 47 language
/// tag (or "und"). Each scalar referenced by `PenPoint::letter` gets one span.
/// Spaces and combining marks without their own samples keep their positions
/// in the transcription. No normalization, resampling or rounding is applied.
pub fn export_inkml(
    text: &str,
    points: &[PenPoint],
    hand: &str,
    seed: u64,
    language: &str,
) -> Result<String, InkmlError> {
    if points.is_empty() {
        return Err(InkmlError::NoInk);
    }
    oxilangtag::LanguageTag::parse(language).map_err(|_| InkmlError::InvalidLanguage)?;
    let mut out = String::from(HEADER);
    annotation(&mut out, "truth", text)?;
    annotation(
        &mut out,
        "source",
        concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION")),
    )?;
    annotation(&mut out, "hand", hand)?;
    annotation(&mut out, "seed", &seed.to_string())?;
    annotation(&mut out, "language", language)?;
    profile(&mut out, points, text.chars().count())?;
    for (i, samples) in strokes(points).enumerate() {
        write!(out, r#"  <trace xml:id="t{i}">"#).unwrap();
        for (j, p) in samples.iter().enumerate() {
            if ![p.x, p.y, p.time_ms, p.pressure]
                .iter()
                .all(|v| v.is_finite())
            {
                return Err(InkmlError::NonFiniteSample);
            }
            if j != 0 {
                out.push_str(", ");
            }
            decimal(&mut out, p.x, 5);
            out.push(' ');
            decimal(&mut out, p.y, 5);
            out.push(' ');
            decimal(&mut out, p.time_ms, 2);
            out.push(' ');
            decimal(&mut out, p.pressure, 4);
        }
        out.push_str("</trace>\n");
    }
    out.push_str("</ink>\n");
    Ok(out)
}

/// Return the UTF-8 byte length, filling a non-null output without a trailing
/// NUL. Returns -1 for invalid arguments, -2 for invalid ink or annotations
/// and -3 for insufficient capacity. Errors leave the output untouched.
///
/// # Safety
/// Inputs must point to readable UTF-8 byte buffers and an aligned, initialized
/// array of `count` PenPoints. Non-null output must point to a disjoint writable
/// buffer of `capacity` bytes.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_export_inkml_v1(
    text: *const u8,
    text_len: usize,
    points: *const PenPoint,
    count: usize,
    hand: *const u8,
    hand_len: usize,
    seed: u64,
    language: *const u8,
    language_len: usize,
    output: *mut u8,
    capacity: usize,
) -> isize {
    if text.is_null() || points.is_null() || hand.is_null() || language.is_null() {
        return -1;
    }
    let decode = |ptr, len| std::str::from_utf8(std::slice::from_raw_parts(ptr, len));
    let (Ok(text), Ok(hand), Ok(language)) = (
        decode(text, text_len),
        decode(hand, hand_len),
        decode(language, language_len),
    ) else {
        return -1;
    };
    let points = std::slice::from_raw_parts(points, count);
    let Ok(xml) = export_inkml(text, points, hand, seed, language) else {
        return -2;
    };
    if !output.is_null() {
        if capacity < xml.len() {
            return -3;
        }
        std::ptr::copy_nonoverlapping(xml.as_ptr(), output, xml.len());
    }
    xml.len() as isize
}

/// Write a finite value with at most `places` decimals, without trailing
/// zeros or negative zero. Fixed precision keeps files small and makes output
/// identical across platforms whose math libraries differ in the last bits.
fn decimal(out: &mut String, value: f64, places: usize) {
    let mut text = format!("{value:.places$}");
    if text.contains('.') {
        let trimmed = text.trim_end_matches('0').trim_end_matches('.').len();
        text.truncate(trimmed);
    }
    if text == "-0" {
        text = String::from("0");
    }
    out.push_str(&text);
}

#[cfg(test)]
mod decimal_tests {
    use super::decimal;

    #[test]
    fn rounds_and_trims() {
        for (value, places, expected) in [
            (0.0, 5, "0"),
            (-0.000001, 5, "0"),
            (1.5, 2, "1.5"),
            (12.576470522287313, 2, "12.58"),
            (-0.004264973280333208, 5, "-0.00426"),
            (1144.0, 2, "1144"),
        ] {
            let mut out = String::new();
            decimal(&mut out, value, places);
            assert_eq!(out, expected, "{value}");
        }
    }
}
