//! Static French handwriting fonts, for native and WebAssembly clients.
mod layout;
mod metadata;
mod outline;
mod params;
mod paths;

pub use metadata::{format_date, parse_date, CopyrightMode, FontMetadata, BASE_COPYRIGHT};
pub use params::{Capitals, FontParams, METADATA_KEYS, PRESETS};
const EM: f64 = 2048.;

use kurbo::BezPath;
use write_fonts::{
    tables::{
        cmap::Cmap,
        glyf::{Bbox, GlyfLocaBuilder, Glyph, SimpleGlyph},
        head::{Flags, Head},
        hhea::Hhea,
        hmtx::{Hmtx, LongMetric},
        maxp::Maxp,
        name::{Name, NameRecord},
        os2::{Os2, SelectionFlags},
        post::Post,
    },
    types::{Fixed, GlyphId, LongDateTime, NameId, Tag, Version16Dot16},
    FontBuilder,
};

fn names(params: &FontParams) -> Name {
    let full = format!("{} {}", params.family, params.style);
    let mut ps: String = full
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(63)
        .collect();
    if ps.is_empty() {
        ps = "InkCommonsRegular".into()
    }
    let mut records = params.metadata.records(&ps);
    records.extend([
        (1, params.family.clone()),
        (2, params.style.clone()),
        (4, full),
        (6, ps),
    ]);
    records.sort_by_key(|r| r.0);
    Name::new(
        records
            .into_iter()
            .map(|(id, s): (u16, String)| NameRecord::new(3, 1, 0x409, NameId::new(id), s.into()))
            .collect(),
    )
}

fn notdef() -> Glyph {
    let mut path = BezPath::new();
    for rect in [[80., 0., 940., 1400.], [155., 1325., 865., 75.]] {
        let [a, b, c, d] = rect;
        path.move_to((a, b));
        path.line_to((a, d));
        path.line_to((c, d));
        path.line_to((c, b));
        path.close_path();
    }
    SimpleGlyph::from_bezpath(&path).unwrap().into()
}

/// Build an installable static TrueType font. No filesystem or system fonts required.
pub fn build(params: &FontParams) -> Result<Vec<u8>, &'static str> {
    params.validate()?;
    let plan = params.plan()?;
    let n = plan.glyphs.len() as u16 + 1;
    let mut builder = GlyfLocaBuilder::new();
    let mut metrics = Vec::new();
    let mut bounds = Bbox::default();
    let mut max_points = 0;
    let mut max_contours = 0;
    let mut right = i16::MAX;
    let mut gestures = Vec::from(2u16.to_be_bytes());
    gestures.extend((n - 1).to_be_bytes());
    let mut add = |glyph: Glyph, advance: u16| {
        let bbox = glyph.bbox().unwrap_or_default();
        bounds = bounds.union(bbox);
        right = right.min(advance as i16 - bbox.x_max);
        if let Glyph::Simple(simple) = &glyph {
            max_points = max_points.max(simple.contours.iter().map(|c| c.len()).sum::<usize>());
            max_contours = max_contours.max(simple.contours.len());
        }
        metrics.push(LongMetric::new(advance, bbox.x_min));
        builder.add_glyph(&glyph).map_err(|_| "Invalid glyf data")?;
        Ok::<(), &'static str>(())
    };
    add(notdef(), 1024)?;
    for (i, (_, drawing)) in plan.glyphs.iter().enumerate() {
        add(outline::outline(drawing, params)?, drawing.advance)?;
        if params.gestures {
            drawing.record(i as u16 + 1, &mut gestures)?
        }
    }
    let (glyf, loca, format) = builder.build();
    let (created, modified) = params.metadata.timestamps();
    let head = Head {
        font_revision: Fixed::from_f64(params.metadata.revision()),
        units_per_em: EM as u16,
        flags: Flags::BASELINE_AT_Y_0 | Flags::LSB_AT_X_0,
        lowest_rec_ppem: 8,
        created: LongDateTime::new(created),
        modified: LongDateTime::new(modified),
        x_min: bounds.x_min,
        y_min: bounds.y_min,
        x_max: bounds.x_max,
        y_max: bounds.y_max,
        index_to_loc_format: format as i16,
        ..Default::default()
    };
    let units = |v: f64| (v * EM).round() as i16;
    let asc = units(params.ascender);
    let desc = units(params.descender);
    let hhea = Hhea {
        ascender: asc.into(),
        descender: (-desc).into(),
        caret_slope_rise: 1000,
        caret_slope_run: (params.pen.slant * 1000.) as i16,
        advance_width_max: metrics.iter().map(|m| m.advance).max().unwrap().into(),
        min_left_side_bearing: bounds.x_min.into(),
        min_right_side_bearing: right.into(),
        x_max_extent: bounds.x_max.into(),
        number_of_h_metrics: n,
        ..Default::default()
    };
    let os2 = Os2 {
        x_avg_char_width: (metrics.iter().map(|m| u32::from(m.advance)).sum::<u32>() / u32::from(n))
            as i16,
        us_weight_class: (params.weight * 13000.).clamp(100., 900.) as u16,
        fs_selection: SelectionFlags::REGULAR | SelectionFlags::USE_TYPO_METRICS,
        us_first_char_index: 32,
        us_last_char_index: *plan.cmap.keys().last().unwrap() as u16,
        ul_unicode_range_1: 7,
        ul_unicode_range_2: (1 << 5) | (1 << 9) | (1 << 6),
        ul_code_page_range_1: Some(1),
        ul_code_page_range_2: Some(0),
        ach_vend_id: Tag::new(&params.metadata.vendor_tag()),
        s_typo_ascender: asc,
        s_typo_descender: -desc,
        us_win_ascent: asc.max(bounds.y_max) as u16,
        us_win_descent: desc.max(-bounds.y_min) as u16,
        sx_height: Some(units(params.x_height)),
        s_cap_height: Some(units(params.x_height * 2.6)),
        y_strikeout_size: units(params.weight),
        y_strikeout_position: units(params.x_height * 0.5),
        us_default_char: Some(0),
        us_break_char: Some(32),
        us_max_context: Some(2),
        ..Default::default()
    };
    let post = Post {
        version: Version16Dot16::VERSION_3_0,
        italic_angle: Fixed::from_f64(-params.pen.slant.atan().to_degrees()),
        underline_position: (-190i16).into(),
        underline_thickness: units(params.weight).into(),
        ..Default::default()
    };
    let maxp = Maxp {
        num_glyphs: n,
        max_points: Some(max_points as u16),
        max_contours: Some(max_contours as u16),
        max_composite_points: Some(0),
        max_composite_contours: Some(0),
        max_zones: Some(1),
        max_twilight_points: Some(0),
        max_storage: Some(0),
        max_function_defs: Some(0),
        max_instruction_defs: Some(0),
        max_stack_elements: Some(0),
        max_size_of_instructions: Some(0),
        max_component_elements: Some(0),
        max_component_depth: Some(0),
    };
    let cmap = Cmap::from_mappings(plan.cmap.into_iter().map(|(c, id)| (c, GlyphId::from(id))))
        .map_err(|_| "Conflicting character mappings")?;
    let mut font = FontBuilder::new();
    macro_rules! tables {
        ($($table:expr),+) => {
            $(font.add_table(&$table).map_err(|_|concat!("Cannot encode ",stringify!($table)))?;)+
        };
    }
    tables!(
        head,
        hhea,
        os2,
        post,
        maxp,
        cmap,
        Hmtx::new(metrics, vec![]),
        names(params),
        glyf,
        loca,
        plan.gsub
    );
    if let Some(gpos) = plan.gpos {
        tables!(gpos);
    }
    if params.gestures {
        font.add_raw(Tag::new(b"ICgs"), gestures);
    }
    Ok(font.build())
}

thread_local! {
    static FFI_RESULT: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// C ABI for Python and other local hosts. Build a font from a version 1
/// settings query (see [`FontParams::from_query`]), including metadata keys.
/// Returns the font size, or the negated length of a UTF-8 error message,
/// or `isize::MIN` for invalid arguments. Copy the font or message with
/// [`inkcommons_font_take_v1`] on the same thread before the next call.
///
/// # Safety
/// `query` must point to `len` readable bytes.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_font_build_v1(query: *const u8, len: usize) -> isize {
    if query.is_null() || len > 1 << 20 {
        return isize::MIN;
    }
    let result = std::str::from_utf8(std::slice::from_raw_parts(query, len))
        .map_err(|_| "Invalid UTF-8")
        .and_then(FontParams::from_query)
        .and_then(|params| build(&params));
    let (data, sign) = match result {
        Ok(data) => (data, 1),
        Err(message) => (message.as_bytes().to_vec(), -1),
    };
    let size = data.len() as isize * sign;
    FFI_RESULT.set(data);
    size
}

/// Copy the last result of [`inkcommons_font_build_v1`]. Returns the number
/// of bytes copied, or -3 when `capacity` is too small.
///
/// # Safety
/// `output` must point to `capacity` writable bytes.
#[no_mangle]
pub unsafe extern "C" fn inkcommons_font_take_v1(output: *mut u8, capacity: usize) -> isize {
    FFI_RESULT.with_borrow(|data| {
        if output.is_null() || capacity < data.len() {
            return -3;
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), output, data.len());
        data.len() as isize
    })
}
