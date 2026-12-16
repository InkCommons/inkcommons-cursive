//! Small single-threaded bridge for the offline study. Only the fixture font is loaded.
use inkcommons_cursive::opentype::{GestureFont, LetterForms, Settings};
use inkcommons_cursive::OrnateCapitals;
use std::cell::RefCell;

const FONT: &[u8] = include_bytes!("../../tests/fixtures/ink-study.ttf");
thread_local! {
    static FACE: GestureFont = GestureFont::new(FONT).unwrap();
    static INPUT: RefCell<[u8; 512]> = const {RefCell::new([0;512])};
    static POINTS: RefCell<Vec<[f64;6]>> = const {RefCell::new(Vec::new())};
    static GLYPHS: RefCell<Vec<[i32;3]>> = const {RefCell::new(Vec::new())};
}

#[no_mangle]
pub fn input() -> *mut u8 {
    INPUT.with_borrow_mut(|b| b.as_mut_ptr())
}
#[no_mangle]
pub fn points() -> *const f64 {
    POINTS.with_borrow(|p| p.as_ptr().cast())
}
#[no_mangle]
pub fn glyphs() -> *const i32 {
    GLYPHS.with_borrow(|p| p.as_ptr().cast())
}
#[no_mangle]
pub fn glyph_count() -> usize {
    GLYPHS.with_borrow(Vec::len)
}

// A native build would collide with the C library symbol of the same name.
#[cfg_attr(target_arch = "wasm32", no_mangle)]
pub fn write(
    len: usize,
    ligatures: bool,
    defer_marks: bool,
    capitals: u32,
    forms: u32,
    seed: u32,
) -> usize {
    POINTS.with_borrow_mut(Vec::clear);
    GLYPHS.with_borrow_mut(Vec::clear);
    INPUT
        .with_borrow(|buf| {
            let text = std::str::from_utf8(buf.get(..len)?).ok()?;
            let settings = Settings {
                ligatures,
                letter_forms: match forms {
                    0 => LetterForms::Regular,
                    1 => LetterForms::Compact,
                    2 => LetterForms::Open,
                    3 => LetterForms::Mixed { seed },
                    _ => return None,
                },
                ornate_capitals: OrnateCapitals::from_id(capitals)?,
                defer_marks,
                ..Default::default()
            };
            let run = FACE.with(|font| font.layout(text, settings)).ok()?;
            GLYPHS.with_borrow_mut(|g| {
                g.extend(
                    run.glyphs
                        .iter()
                        .map(|p| [p.glyph as i32, p.cluster as i32, p.advance]),
                )
            });
            POINTS.with_borrow_mut(|out| {
                out.extend(run.points.iter().map(|p| {
                    [
                        p.x,
                        p.y,
                        p.pressure,
                        p.time_ms,
                        f64::from(p.pen_down),
                        f64::from(p.letter),
                    ]
                }))
            });
            Some(run.points.len())
        })
        .unwrap_or(0)
}
