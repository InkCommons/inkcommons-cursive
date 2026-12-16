//! Top-to-bottom composition. Shape sideways words in their own frame so
//! connections, bidi placement and returns to earlier letters survive rotation.
use super::{append, east, horizontal, space, vary, Flow, Gesture, LayoutError, PageOptions, Unit};
use unicode_vo::{char_orientation, Orientation};

fn sideways(c: char) -> bool {
    !space(c)
        && !c.is_ascii_digit()
        && !east::is_cell(c)
        && c != '…'
        && matches!(
            char_orientation(c),
            Orientation::Rotated | Orientation::TransformedOrRotated
        )
}

pub(super) fn line(
    out: &mut Gesture,
    items: &[Unit],
    column: &mut usize,
    seed: u64,
    settings: &PageOptions,
) -> Result<(), LayoutError> {
    let pitch = if settings.flow == Flow::VerticalRl {
        -settings.line_pitch
    } else {
        settings.line_pitch
    };
    let limit = settings
        .max_column_cells
        .map_or(f64::INFINITY, |n| f64::from(n) * east::PITCH);
    let mut fragment = *settings;
    let mut y = 0.;
    let mut i = 0;
    while i < items.len() {
        let start = i;
        let Unit { c, at, .. } = items[i];
        i += 1;
        let (ink, advance) = if space(c) || c == '　' {
            let advance = match c {
                '　' => east::PITCH,
                '\u{2009}' | '\u{202f}' => settings.pen.word_spacing / 2.,
                _ => settings.pen.word_spacing,
            };
            (Gesture::default(), advance)
        } else if east::is_cell(c) || c == '…' {
            let mut ink = east::vertical_cell(c, at)?;
            vary(&mut ink, seed, at, settings.pen.variation);
            for p in &mut ink.points {
                p.y += 1.;
            }
            (ink, east::PITCH)
        } else {
            // Tate-chu-yoko applies to a whole short number, never to
            // successive pairs cut out of a longer number.
            let rotate = if c.is_ascii_digit() {
                while i < items.len() && items[i].c.is_ascii_digit() {
                    i += 1;
                }
                i - start > 2
            } else if sideways(c) {
                while i < items.len() && sideways(items[i].c) {
                    i += 1;
                }
                true
            } else {
                // Upright non-CJK symbols, e.g. the multiplication sign.
                false
            };
            let ink = horizontal(
                &items[start..i],
                false,
                seed.wrapping_add(at as u64),
                &fragment,
            )?;
            place_run(ink, rotate, settings)
        };
        for unit in &items[start..i] {
            fragment.style.capital_context = fragment.style.capital_context.after(unit.c);
        }
        // Decide after shaping. Ignore rounding error at an exact fit, and
        // let trailing whitespace overflow without creating empty columns.
        if !ink.points.is_empty() && y > 0. && y + advance > limit + 1e-9 {
            *column += 1;
            y = 0.;
        }
        let x = *column as f64 * pitch / settings.pen.width;
        append(out, ink, x, y);
        y += advance;
    }
    Ok(())
}

fn place_run(mut ink: Gesture, rotate: bool, settings: &PageOptions) -> (Gesture, f64) {
    // Measure the actual ink, including overhangs and delayed marks.
    let mut left = f64::INFINITY;
    let mut right = f64::NEG_INFINITY;
    let mut top = f64::INFINITY;
    let mut bottom = f64::NEG_INFINITY;
    for p in &mut ink.points {
        if rotate {
            // Apply the horizontal hand's width and shear *before* rotation.
            // Compensate for the page-wide x stretch applied by dynamics.
            let pen = settings.pen;
            (p.x, p.y) = (-p.y / pen.width, p.x * pen.width - p.y * pen.slant);
        }
        left = left.min(p.x);
        right = right.max(p.x);
        top = top.min(p.y);
        bottom = bottom.max(p.y);
    }
    let (advance, scale) = if rotate {
        (bottom - top + 0.16, 1.)
    } else {
        (
            east::PITCH,
            (1.2 / (right - left).max(bottom - top)).min(1.),
        )
    };
    for p in &mut ink.points {
        p.x = 0.66 + (p.x - (left + right) / 2.) * scale;
        p.y = advance / 2. + (p.y - (top + bottom) / 2.) * scale;
    }
    (ink, advance)
}
