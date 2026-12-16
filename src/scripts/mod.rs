//! Position whole gestures by resolved direction. Draw in logical order.
//! Horizontal lines start at the left or right origin. Columns start at y=0.
mod alphabet;
mod arabic;
mod east;
mod strokes;

use crate::handwriting::{dynamics, plan_latin, Pen};
use crate::{CursiveOptions, FrenchHand, FrenchStyle, LayoutError, PenPoint, Writer};
use unicode_bidi::{Level, ParagraphBidiInfo};
use unicode_bidi_mirroring::get_mirrored;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum Flow {
    #[default]
    Auto,
    LeftToRight,
    RightToLeft,
    VerticalRl,
    VerticalLr,
}

#[derive(Clone, Copy, Debug)]
pub struct PageOptions {
    pub flow: Flow,
    pub line_pitch: f64,
    pub pen: CursiveOptions,
    pub style: FrenchStyle,
    pub hand: FrenchHand,
    pub writer: Writer,
}
impl Default for PageOptions {
    fn default() -> Self {
        Self {
            flow: Flow::Auto,
            line_pitch: 3.2,
            pen: Default::default(),
            style: Default::default(),
            hand: Default::default(),
            writer: Default::default(),
        }
    }
}

/// Pen samples in replay order, indexed by source Unicode scalar.
#[derive(Debug, Default, PartialEq)]
pub struct Gesture {
    pub points: Vec<PenPoint>,
}

#[derive(Clone, Copy)]
struct Unit {
    c: char,
    at: u32,
    level: Level,
}

struct Run {
    level: Level,
    advance: f64,
    origin: f64,
    ink: Gesture,
}

fn blank() -> Gesture {
    Gesture { points: Vec::new() }
}

fn append(target: &mut Gesture, mut source: Gesture, dx: f64, dy: f64) {
    for p in &mut source.points {
        p.x += dx;
        p.y += dy;
    }
    target.points.extend(source.points);
}

fn units(line: &str, flow: Flow, offset: u32) -> Result<(Vec<Unit>, bool), LayoutError> {
    let base = match flow {
        Flow::RightToLeft => Some(Level::rtl()),
        Flow::Auto => None,
        _ => Some(Level::ltr()),
    };
    let bidi = ParagraphBidiInfo::new(line, base);
    let levels = bidi.reordered_levels(0..line.len());
    let mut at = offset;
    let mut units = Vec::new();
    for (pos, g) in line.grapheme_indices(true) {
        let level = levels[pos];
        let base = g.chars().next().unwrap();
        for (i, mut c) in g.nfc().enumerate() {
            // A leading join control can cluster with the preceding space.
            // Give it the level of the Arabic letter it modifies.
            let level = if arabic::control(c) && !arabic::letter(base) {
                let end = pos + g.len();
                if !line[end..].starts_with(arabic::letter) {
                    return Err(LayoutError::UnsupportedCharacter(c));
                }
                levels[end]
            } else if i == 0 || (arabic::letter(base) && arabic::control(c)) {
                level
            } else {
                return Err(LayoutError::UnsupportedCharacter(c));
            };
            if level.is_rtl() {
                c = get_mirrored(c).unwrap_or(c);
            }
            units.push(Unit { c, at, level });
        }
        at += g.chars().count() as u32;
    }
    Ok((units, bidi.paragraph_level.is_rtl()))
}

fn latin(units: &[Unit], seed: u64, settings: &PageOptions) -> Result<(Gesture, f64), LayoutError> {
    let text = units.iter().map(|u| u.c).collect::<String>();
    let mut ink = Gesture {
        points: plan_latin(
            &text,
            seed,
            &settings.pen,
            &settings.style,
            settings.hand,
            &settings.writer,
        )?,
    };
    let mut x = 0f64;
    for p in &mut ink.points {
        x = x.max(p.x);
        p.letter = units[p.letter as usize].at;
    }
    Ok((ink, x + 0.07))
}

fn space(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{2009}' | '\u{202f}')
}

// Deform the whole body and its marks together. Nearby points share
// the same displacement, including the two ends of a pen connection.
fn vary(ink: &mut Gesture, seed: u64, index: u32, amount: f64) {
    if amount == 0. {
        return;
    }
    let phase = (seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(index as u64)
        >> 32) as f64
        / u32::MAX as f64
        * std::f64::consts::TAU
        + f64::from(index) * 2.4;
    for p in &mut ink.points {
        let (x, y) = (p.x, p.y);
        p.x += amount * 0.018 * (phase + 3.2 * x + 1.5 * y).sin();
        p.y += amount * 0.022 * (phase + 2.3 * x - 1.7 * y).cos();
    }
}

fn horizontal(
    units: &[Unit],
    rtl: bool,
    seed: u64,
    settings: &PageOptions,
) -> Result<Gesture, LayoutError> {
    // Keep an entire Latin line in the original shaper. This preserves even
    // whitespace advances, the PRNG sequence and delayed mark ordering.
    if !rtl && units.iter().all(|u| u.level.is_ltr() && u.c < '\u{3000}') {
        match latin(units, seed, settings) {
            Ok((g, _)) => return Ok(g),
            Err(LayoutError::UnsupportedCharacter(_)) => (),
            Err(e) => return Err(e),
        }
    }
    let mut i = 0;
    let mut runs = Vec::new();
    let mut fragment = *settings;
    while i < units.len() {
        let Unit { c, at, level } = units[i];
        let start = i;
        i += 1;
        let mut shaped_latin = false;
        let (mut ink, advance) = if space(c) {
            (
                blank(),
                settings.pen.word_spacing
                    * if matches!(c, '\u{2009}' | '\u{202f}') {
                        0.5
                    } else {
                        1.
                    },
            )
        } else if arabic::in_word(c) {
            while i < units.len() && arabic::in_word(units[i].c) && units[i].level == level {
                i += 1;
            }
            arabic::word(&units[start..i])?
        } else if let Some((g, marks)) = alphabet::form(c) {
            let mut pen = Pen::default();
            let scale = 0.057;
            strokes::draw(
                &mut pen,
                g.1,
                at,
                |x, y| (scale * x, scale * (y - 10.)),
                false,
            );
            if let Some(data) = marks {
                strokes::draw(
                    &mut pen,
                    data,
                    at,
                    |x, y| (scale * x, scale * (y - 10.)),
                    false,
                );
            }
            (Gesture { points: pen.points }, (g.0 as f64 + 1.6) * scale)
        } else if east::is_cell(c) {
            (east::cell(c, at)?, east::PITCH)
        } else {
            shaped_latin = true;
            // A Latin word is a single shaping run. Keep punctuation and
            // numbers in their own bidi level and never join across scripts.
            if latin_letter(c) {
                while i < units.len() && units[i].level == level && latin_letter(units[i].c) {
                    i += 1;
                }
            }
            latin(&units[start..i], seed.wrapping_add(start as u64), &fragment)?
        };
        for unit in &units[start..i] {
            fragment.style.capital_context = fragment.style.capital_context.after(unit.c);
        }
        if !shaped_latin {
            vary(&mut ink, seed, at, settings.pen.variation);
        }
        runs.push(Run {
            ink,
            level,
            advance,
            origin: 0.,
        });
    }
    let levels = runs.iter().map(|r| r.level).collect::<Vec<_>>();
    let mut cursor = if rtl {
        -runs.iter().map(|r| r.advance).sum::<f64>()
    } else {
        0.
    };
    for i in ParagraphBidiInfo::reorder_visual(&levels) {
        runs[i].origin = cursor;
        cursor += runs[i].advance;
    }
    let mut out = blank();
    for run in runs {
        append(&mut out, run.ink, run.origin, 0.);
    }
    Ok(out)
}

fn latin_letter(c: char) -> bool {
    c.is_alphabetic() && (c <= '\u{024f}' || ('\u{1e00}'..='\u{1eff}').contains(&c))
}

/// Compose up to 128 Unicode scalars, including explicit line breaks.
/// In vertical mode a newline starts the next column. Unsupported groups
/// fail atomically. The returned order is the replay order.
pub fn layout_page(text: &str, seed: u64, settings: &PageOptions) -> Result<Gesture, LayoutError> {
    if !settings.writer.valid()
        || !settings.pen.valid()
        || !(0.40..=1.).contains(&settings.style.o_exit)
        || !(0.5..=12.).contains(&settings.line_pitch)
    {
        return Err(LayoutError::InvalidOptions);
    }
    if text.chars().take(129).count() > 128 {
        return Err(LayoutError::TooLong);
    }
    if text.trim().is_empty() {
        return Err(LayoutError::Empty);
    }
    let mut out = blank();
    let mut offset = 0;
    let vertical = matches!(settings.flow, Flow::VerticalLr | Flow::VerticalRl);
    let mut pen = settings.pen;
    // Slant belongs to a cell or a baseline, never to the page as a whole.
    if vertical {
        pen.slant = 0.;
    }
    let mut baselines = Vec::new();
    for (line_no, line) in text.split('\n').enumerate() {
        let next_offset = offset + line.chars().count() as u32 + 1;
        let line = line.strip_suffix('\r').unwrap_or(line);
        let pitch = line_no as f64 * settings.line_pitch;
        if !line.chars().all(space) {
            let (items, rtl) = units(line, settings.flow, offset)?;
            if vertical {
                let x = if settings.flow == Flow::VerticalRl {
                    -pitch
                } else {
                    pitch
                };
                let mut y = 0.;
                for u in items {
                    if space(u.c) {
                        y += settings.pen.word_spacing;
                        continue;
                    }
                    let mut g = east::cell(u.c, u.at)?;
                    vary(&mut g, seed, u.at, settings.pen.variation);
                    append(&mut out, g, x / pen.width, y + 1.);
                    y += east::PITCH;
                }
            } else {
                let g = horizontal(&items, rtl, seed.wrapping_add(line_no as u64), settings)?;
                baselines.push((out.points.len()..out.points.len() + g.points.len(), pitch));
                append(&mut out, g, 0., pitch);
            }
        }
        offset = next_offset;
    }
    if out.points.is_empty() {
        return Err(LayoutError::Empty);
    }
    dynamics(&mut out.points, &pen, settings.hand, settings.writer);
    // Cancel only the shear of the baseline offset, after computing
    // pressure and timing in the same frame on every line.
    for (range, baseline) in baselines {
        if baseline != 0. {
            for p in &mut out.points[range] {
                p.x += baseline * pen.slant;
            }
        }
    }
    Ok(out)
}

/// Versioned C layout options. Flow codes follow the order of `Flow`.
#[repr(C)]
pub struct PageOptionsV1 {
    pub settings: crate::FrenchOptionsV3,
    pub flow: u32,
    pub line_pitch: f64,
}

/// Query size with null output. Unsupported scalars return -4 minus the
/// scalar value. Other errors follow the layout_text buffer convention.
///
/// # Safety
/// Caller provides an aligned initialized options struct and non-overlapping
/// buffers as for `inkcommons_layout_text`. No buffer is retained.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_layout_page_v1(
    text: *const u8,
    len: usize,
    seed: u64,
    hand: u32,
    options: *const PageOptionsV1,
    size: usize,
    output: *mut crate::PenPoint,
    capacity: usize,
) -> isize {
    if text.is_null()
        || len > 1024
        || options.is_null()
        || size != std::mem::size_of::<PageOptionsV1>()
    {
        return -1;
    }
    let Ok(source) = std::str::from_utf8(std::slice::from_raw_parts(text, len)) else {
        return -1;
    };
    let opts = &*options;
    let s = &opts.settings;
    let Some(hand) = FrenchHand::from_id(hand) else {
        return -1;
    };
    let Some(writer) = Writer::from_ids(
        s.handedness,
        s.position,
        s.crossbar,
        s.paper_rotation,
        s.pen_angle,
    ) else {
        return -1;
    };
    let flags = s.style.flags;
    if flags & !0x303 != 0 {
        return -1;
    };
    let flow = match opts.flow {
        0 => Flow::Auto,
        1 => Flow::LeftToRight,
        2 => Flow::RightToLeft,
        3 => Flow::VerticalRl,
        4 => Flow::VerticalLr,
        _ => return -1,
    };
    let style = FrenchStyle {
        ornate_capitals: crate::OrnateCapitals::from_id((flags >> 8) & 3).unwrap(),
        capital_context: Default::default(),
        lift_before_rounds: flags & 1 != 0,
        defer_marks: flags & 2 == 0,
        o_exit: s.style.o_exit,
    };
    let settings = PageOptions {
        flow,
        pen: s.style.pen,
        hand,
        style,
        writer,
        line_pitch: opts.line_pitch,
    };
    match layout_page(source, seed, &settings) {
        Ok(ink) => crate::write_points(&ink.points, output, capacity),
        Err(LayoutError::InvalidOptions) => -1,
        Err(LayoutError::UnsupportedCharacter(c)) => -4 - (c as isize),
        Err(_) => -2,
    }
}
