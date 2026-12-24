//! Synthetic French cursive gestures and independent raster tracing primitives.

#[cfg(feature = "multiscript")]
mod scripts;
#[cfg(feature = "multiscript")]
pub use scripts::{
    inkcommons_layout_page_v1, inkcommons_layout_page_v2, layout_page, Flow, PageOptions,
    PageOptionsV1, PageOptionsV2,
};
mod capitals;
#[cfg(feature = "font")]
pub mod font;
pub use capitals::{CapitalContext, OrnateCapitals};
mod hands;
mod handwriting;
mod inkml;
pub use hands::FrenchHand;
pub use inkml::{export_inkml, inkcommons_export_inkml_v1, InkmlError};
mod letters;
mod math;
pub use math::{
    formula_forms, formula_labels, formula_latex, formula_truth, layout_formula,
    layout_formula_latex, parse_formula_latex, Ductus, FormulaEdge, FormulaError, FormulaGesture,
    FormulaNode, FormulaOptions, FormulaRelation, FormulaSymbol, LatexError, FORMULA_X_HEIGHT,
};
mod school;
pub mod sigma_lognormal;
pub use school::{
    EForm, LeadIn, PressureContrast, RForm, SForm, SchoolFeatures, SchoolProportions, ZForm,
};
#[cfg(feature = "opentype")]
pub mod opentype;
mod style;
pub use style::{Allograph, GlobalStyle, Jitter, JoinStyle, Mode, ShapeModel, StyleProfile};
mod symbols;
mod writer;
pub use writer::{Crossbar, HandPosition, Handedness, Writer};

pub use handwriting::{
    layout_french, layout_french_hand, layout_french_styled, layout_french_with_marks,
    layout_french_writer, layout_school, layout_school_styled, layout_school_with_marks,
    layout_school_with_options, layout_text, layout_text_with_options, CursiveOptions, FrenchStyle,
    Gesture, LayoutError, MarkSchedule, MarkSpan, MarkTiming, PenPoint,
};

use std::collections::{BTreeMap, HashSet};

const MAX_PIXELS: usize = 4_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceError {
    InvalidDimensions,
    InvalidBandWidth,
    NoInk,
}

/// Thin a grayscale raster, then assign each skeleton pixel a deterministic
/// illustrative traversal order. The input is row-major; -1 denotes background.
/// The order is synthetic and is not recorded timing or pressure information.
pub fn trace_mask(
    mask: &[u8],
    width: usize,
    height: usize,
    band_width: usize,
) -> Result<Vec<i32>, TraceError> {
    let len = width
        .checked_mul(height)
        .ok_or(TraceError::InvalidDimensions)?;
    if width == 0 || height == 0 || len > MAX_PIXELS || len != mask.len() {
        return Err(TraceError::InvalidDimensions);
    }
    if band_width == 0 {
        return Err(TraceError::InvalidBandWidth);
    }
    let (pw, ph) = (width + 2, height + 2);
    let mut image = vec![false; pw * ph];
    for y in 0..height {
        for x in 0..width {
            image[(y + 1) * pw + x + 1] = mask[y * width + x] > 80;
        }
    }
    for _ in 0..64 {
        let mut changed = false;
        for phase in 0..2 {
            let mut remove = Vec::new();
            for y in 1..ph - 1 {
                for x in 1..pw - 1 {
                    let p = y * pw + x;
                    if !image[p] {
                        continue;
                    }
                    let n = [
                        image[p - pw],
                        image[p - pw + 1],
                        image[p + 1],
                        image[p + pw + 1],
                        image[p + pw],
                        image[p + pw - 1],
                        image[p - 1],
                        image[p - pw - 1],
                    ];
                    let count = n.iter().filter(|v| **v).count();
                    let transitions = (0..8).filter(|i| !n[*i] && n[(*i + 1) % 8]).count();
                    let gates = if phase == 0 {
                        !(n[0] && n[2] && n[4]) && !(n[2] && n[4] && n[6])
                    } else {
                        !(n[0] && n[2] && n[6]) && !(n[0] && n[4] && n[6])
                    };
                    if (2..=6).contains(&count) && transitions == 1 && gates {
                        remove.push(p);
                    }
                }
            }
            if !remove.is_empty() {
                changed = true;
            }
            for p in remove {
                image[p] = false;
            }
        }
        if !changed {
            break;
        }
    }
    let mut points = Vec::new();
    for y in 0..height {
        for x in 0..width {
            if image[(y + 1) * pw + x + 1] {
                points.push((y, x));
            }
        }
    }
    let minimum_x = points.iter().map(|p| p.1).min().ok_or(TraceError::NoInk)?;
    let mut bands: BTreeMap<usize, HashSet<(usize, usize)>> = BTreeMap::new();
    for point in points {
        bands
            .entry((point.1 - minimum_x) / band_width)
            .or_default()
            .insert(point);
    }
    let mut output = vec![-1; len];
    let mut previous: Option<(usize, usize)> = None;
    let mut tick = 0i32;
    for (_, mut remaining) in bands {
        while !remaining.is_empty() {
            let start = *remaining
                .iter()
                .min_by_key(|&&(y, x)| match previous {
                    Some((py, px)) => {
                        let dx = x.abs_diff(px) as u64;
                        let dy = y.abs_diff(py) as u64;
                        (dx * dx + dy * dy, x, y)
                    }
                    None => (x as u64, x, y),
                })
                .expect("nonempty band");
            let mut stack = vec![start];
            while let Some((y, x)) = stack.pop() {
                if !remaining.remove(&(y, x)) {
                    continue;
                }
                output[y * width + x] = tick;
                tick += 1;
                previous = Some((y, x));
                let mut neighbors = Vec::new();
                for dy in -1isize..=1 {
                    for dx in -1isize..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let (ny, nx) = (y as isize + dy, x as isize + dx);
                        if ny >= 0 && nx >= 0 && remaining.contains(&(ny as usize, nx as usize)) {
                            neighbors.push((ny as usize, nx as usize));
                        }
                    }
                }
                neighbors.sort_by_key(|&(ny, nx)| (nx, -(ny.abs_diff(y) as isize), ny));
                stack.extend(neighbors);
            }
        }
    }
    Ok(output)
}

/// C ABI for Python or other local hosts.
/// Returns 0 on success, 1 for invalid arguments and 2 for empty ink.
///
/// # Safety
/// Input and output must point to valid, properly aligned, non-overlapping
/// arrays of `len` elements for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_trace_mask(
    input: *const u8,
    output: *mut i32,
    width: usize,
    height: usize,
    len: usize,
    band_width: usize,
) -> i32 {
    if input.is_null()
        || output.is_null()
        || width.checked_mul(height) != Some(len)
        || len > MAX_PIXELS
    {
        return 1;
    }
    let pixels = std::slice::from_raw_parts(input, len);
    match trace_mask(pixels, width, height, band_width) {
        Ok(result) => {
            std::ptr::copy_nonoverlapping(result.as_ptr(), output, len);
            0
        }
        Err(TraceError::NoInk) => 2,
        Err(_) => 1,
    }
}

/// Return the required point count, or fill `output` when capacity is enough.
/// Negative results indicate invalid UTF-8/arguments (-1), unsupported text (-2),
/// or insufficient output capacity (-3).
///
/// # Safety
/// `text` must point to `len` valid bytes. If `output` is non-null, it must
/// point to `capacity` properly aligned, writable, non-overlapping PenPoints.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_layout_text(
    text: *const u8,
    len: usize,
    seed: u64,
    output: *mut PenPoint,
    capacity: usize,
) -> isize {
    layout_text_ffi(
        text,
        len,
        seed,
        &CursiveOptions::default(),
        (
            &FrenchStyle::default(),
            FrenchHand::Connected,
            Writer::default(),
            MarkSchedule::default(),
        ),
        output,
        capacity,
    )
}

/// Configure synthetic rendering. `options_size` must equal the size of
/// `CursiveOptions`; invalid arguments or options return -1.
///
/// # Safety
/// Pointers must be valid and non-overlapping as for `inkcommons_layout_text`;
/// `options` must point to an initialized, aligned `CursiveOptions`.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_layout_text_with_options(
    text: *const u8,
    len: usize,
    seed: u64,
    options: *const CursiveOptions,
    options_size: usize,
    output: *mut PenPoint,
    capacity: usize,
) -> isize {
    if options.is_null() || options_size != std::mem::size_of::<CursiveOptions>() {
        return -1;
    }
    layout_text_ffi(
        text,
        len,
        seed,
        &*options,
        (
            &FrenchStyle::default(),
            FrenchHand::Connected,
            Writer::default(),
            MarkSchedule::default(),
        ),
        output,
        capacity,
    )
}

/// Versioned ABI. Flag 1 lifts before rounds, flag 2 marks immediately.
/// Bits 2..7 optionally override accents, dots and t bars (see MarkSchedule::from_bits).
/// Bits 8..9 select ornate capitals (sentence, word, always, never).
/// No Rust booleans or enums cross the FFI boundary.
#[repr(C)]
pub struct FrenchOptionsV1 {
    pub pen: CursiveOptions,
    pub o_exit: f64,
    pub flags: u32,
}

impl FrenchOptionsV1 {
    fn decode(&self) -> Option<(FrenchStyle, MarkSchedule)> {
        let style = FrenchStyle {
            ornate_capitals: OrnateCapitals::from_id(self.flags >> 8)?,
            capital_context: Default::default(),
            lift_before_rounds: self.flags & 1 != 0,
            defer_marks: self.flags & 2 == 0,
            o_exit: self.o_exit,
        };
        let marks = MarkSchedule::from_bits((self.flags >> 2) & 0x3f)?;
        Some((style, marks))
    }
}

/// Generate French gestures with explicit join and mark policies.
///
/// # Safety
/// Same pointer contract as `inkcommons_layout_text_with_options`, with
/// an initialized, aligned `FrenchOptionsV1` for the settings.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_layout_french_v1(
    text: *const u8,
    len: usize,
    seed: u64,
    options: *const FrenchOptionsV1,
    options_size: usize,
    output: *mut PenPoint,
    capacity: usize,
) -> isize {
    if options.is_null() || options_size != std::mem::size_of::<FrenchOptionsV1>() {
        return -1;
    }
    layout_hand_ffi(
        text,
        len,
        seed,
        &*options,
        (FrenchHand::Connected, Writer::default()),
        output,
        capacity,
    )
}

/// Look up a hand ID by UTF-8 name, or return -1 for an unknown name.
///
/// # Safety
/// A non-null `name` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_hand_id(name: *const u8, len: usize) -> i32 {
    if name.is_null() {
        return -1;
    }
    std::str::from_utf8(std::slice::from_raw_parts(name, len))
        .ok()
        .and_then(FrenchHand::from_name)
        .map_or(-1, |hand| hand as i32)
}

/// Get the recommended pen settings of a named hand by ID.
///
/// # Safety
/// `out` must point to a writable and aligned CursiveOptions.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_hand_pen(hand: u32, out: *mut CursiveOptions) -> i32 {
    let Some(hand) = FrenchHand::from_id(hand) else {
        return -1;
    };
    if out.is_null() {
        return -1;
    }
    out.write(hand.pen());
    0
}

/// Generate a named hand while keeping the v1 pen and join options intact.
///
/// # Safety
/// The same pointer contract as `inkcommons_layout_french_v1` applies.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_layout_french_v2(
    text: *const u8,
    len: usize,
    seed: u64,
    hand: u32,
    options: *const FrenchOptionsV1,
    options_size: usize,
    output: *mut PenPoint,
    capacity: usize,
) -> isize {
    let Some(hand) = FrenchHand::from_id(hand) else {
        return -1;
    };
    if options.is_null() || options_size != std::mem::size_of::<FrenchOptionsV1>() {
        return -1;
    }
    layout_hand_ffi(
        text,
        len,
        seed,
        &*options,
        (hand, Writer::default()),
        output,
        capacity,
    )
}

/// Version 3 keeps the previous flags and adds explicit writer parameters.
#[repr(C)]
pub struct FrenchOptionsV3 {
    pub style: FrenchOptionsV1,
    pub handedness: u32,
    pub position: u32,
    pub crossbar: u32,
    pub paper_rotation: f64,
    pub pen_angle: f64,
}

/// # Safety
/// Same buffer contract as v2, with a fully initialized FrenchOptionsV3.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_layout_french_v3(
    text: *const u8,
    len: usize,
    seed: u64,
    hand: u32,
    options: *const FrenchOptionsV3,
    options_size: usize,
    output: *mut PenPoint,
    capacity: usize,
) -> isize {
    let Some(hand) = FrenchHand::from_id(hand) else {
        return -1;
    };
    if options.is_null() || options_size != std::mem::size_of::<FrenchOptionsV3>() {
        return -1;
    }
    let options = &*options;
    let Some(writer) = Writer::from_ids(
        options.handedness,
        options.position,
        options.crossbar,
        options.paper_rotation,
        options.pen_angle,
    ) else {
        return -1;
    };
    layout_hand_ffi(
        text,
        len,
        seed,
        &options.style,
        (hand, writer),
        output,
        capacity,
    )
}

unsafe fn layout_hand_ffi(
    text: *const u8,
    len: usize,
    seed: u64,
    options: &FrenchOptionsV1,
    (hand, writer): (FrenchHand, Writer),
    output: *mut PenPoint,
    capacity: usize,
) -> isize {
    let Some((style, schedule)) = options.decode() else {
        return -1;
    };
    layout_text_ffi(
        text,
        len,
        seed,
        &options.pen,
        (&style, hand, writer, schedule),
        output,
        capacity,
    )
}

unsafe fn layout_text_ffi(
    text: *const u8,
    len: usize,
    seed: u64,
    options: &CursiveOptions,
    (style, hand, writer, schedule): (&FrenchStyle, FrenchHand, Writer, MarkSchedule),
    output: *mut PenPoint,
    capacity: usize,
) -> isize {
    if text.is_null() || len > 1024 {
        return -1;
    }
    let source = match std::str::from_utf8(std::slice::from_raw_parts(text, len)) {
        Ok(value) => value,
        Err(_) => return -1,
    };
    let result =
        match layout_french_with_marks(source, seed, options, style, hand, &writer, schedule) {
            Ok(value) => value.points,
            Err(LayoutError::InvalidOptions) => return -1,
            Err(_) => return -2,
        };
    write_points(&result, output, capacity)
}

unsafe fn write_points(result: &[PenPoint], output: *mut PenPoint, capacity: usize) -> isize {
    if output.is_null() {
        return result.len() as isize;
    }
    if capacity < result.len() {
        return -3;
    }
    std::ptr::copy_nonoverlapping(result.as_ptr(), output, result.len());
    result.len() as isize
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_layout_abi_keeps_capacity_checks_and_default_profile() {
        let text = "école";
        let expected = layout_text(text, 0).unwrap();
        let mut out = vec![PenPoint::default(); expected.len()];
        // The text and output are disjoint, initialized allocations.
        unsafe {
            let count =
                inkcommons_layout_text(text.as_ptr(), text.len(), 0, std::ptr::null_mut(), 0);
            assert_eq!(count, expected.len() as isize);
            let pen = CursiveOptions::default();
            let call = |buffer: &mut [PenPoint]| {
                inkcommons_layout_text_with_options(
                    text.as_ptr(),
                    text.len(),
                    0,
                    &pen,
                    std::mem::size_of_val(&pen),
                    buffer.as_mut_ptr(),
                    buffer.len(),
                )
            };
            assert_eq!(call(&mut out[..1]), -3);
            assert_eq!(out[0], PenPoint::default());
            assert_eq!(call(&mut out), count);
        }
        assert_eq!(out, expected);
    }

    #[test]
    fn rejects_invalid_and_empty() {
        assert_eq!(trace_mask(&[], 0, 0, 2), Err(TraceError::InvalidDimensions));
        assert_eq!(
            trace_mask(&[0; 9], 3, 3, 0),
            Err(TraceError::InvalidBandWidth)
        );
        assert_eq!(trace_mask(&[0; 9], 3, 3, 2), Err(TraceError::NoInk));
    }
    #[test]
    fn traces_are_deterministic_and_contiguous() {
        let mut m = [0u8; 100];
        for y in 2..8 {
            for x in 1..4 {
                m[y * 10 + x] = 255;
            }
        }
        for y in 2..8 {
            for x in 6..9 {
                m[y * 10 + x] = 255;
            }
        }
        let a = trace_mask(&m, 10, 10, 3).unwrap();
        assert_eq!(a, trace_mask(&m, 10, 10, 3).unwrap());
        let mut ticks: Vec<_> = a.iter().copied().filter(|v| *v >= 0).collect();
        ticks.sort_unstable();
        assert!(!ticks.is_empty());
        assert_eq!(ticks, (0..ticks.len() as i32).collect::<Vec<_>>());
    }
}
