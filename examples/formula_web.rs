//! Single-threaded WebAssembly bridge for handwritten formulas. The browser
//! writes UTF-8 LaTeX into `input()`, calls `layout(len, seed, hand, flags)`
//! and copies the points from `points()` before the next call. Each point is
//! six numbers: x, y (output units, y down, baseline at 0), pressure, time in
//! ms, symbol number in reading order and pen down (0 starts a stroke).
//! `canonical()` then holds the formula's canonical LaTeX, `labels()` the
//! symbol labels separated by newlines, both as UTF-8 of `text_len()` bytes.
//!
//! Build: `cargo build --release --example formula_web --no-default-features
//! --target wasm32-unknown-unknown`.
use inkcommons_cursive::{
    formula_latex, layout_formula, parse_formula_latex, Ductus, FormulaError, FormulaOptions,
    FrenchHand, LatexError,
};
use std::cell::RefCell;

const INPUT_SIZE: usize = 4096;

thread_local! {
    static INPUT: RefCell<[u8; INPUT_SIZE]> = const { RefCell::new([0; INPUT_SIZE]) };
    static POINTS: RefCell<Vec<[f64; 6]>> = const { RefCell::new(Vec::new()) };
    static TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    static ERROR_AT: RefCell<usize> = const { RefCell::new(0) };
}

#[no_mangle]
pub extern "C" fn input() -> *mut u8 {
    INPUT.with_borrow_mut(|input| input.as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn input_size() -> usize {
    INPUT_SIZE
}

#[no_mangle]
pub extern "C" fn points() -> *const [f64; 6] {
    POINTS.with_borrow(|points| points.as_ptr())
}

#[no_mangle]
pub extern "C" fn text() -> *const u8 {
    TEXT.with_borrow(|text| text.as_ptr())
}

#[no_mangle]
pub extern "C" fn text_len() -> usize {
    TEXT.with_borrow(|text| text.len())
}

/// Byte offset of the last LaTeX error.
#[no_mangle]
pub extern "C" fn error_at() -> usize {
    ERROR_AT.with_borrow(|at| *at)
}

/// Number of hands; `hand_name(i)` puts the name of hand `i` in `text()`.
#[no_mangle]
pub extern "C" fn hand_count() -> u32 {
    FrenchHand::ALL.len() as u32
}

#[no_mangle]
pub extern "C" fn hand_name(hand: u32) -> usize {
    let name = FrenchHand::from_id(hand).map_or("", |hand| hand.name());
    TEXT.with_borrow_mut(|text| {
        text.clear();
        text.push_str(name);
        text.len()
    })
}

/// Lay out the LaTeX in `input()[..len]`. Flags: bit 0 seeded stroke-order
/// variants (else the teaching order), bit 1 ornate capitals. Returns the
/// point count, or -1 for invalid arguments, -2 for a LaTeX syntax error,
/// -3 for an unsupported symbol (at `error_at()`), -4 for a formula too
/// large and -5 for an empty formula.
#[no_mangle]
pub extern "C" fn layout(len: usize, seed: u64, hand: u32, flags: u32) -> i32 {
    let Some(hand) = FrenchHand::from_id(hand) else {
        return -1;
    };
    let source = INPUT.with_borrow(|input| {
        input
            .get(..len)
            .and_then(|bytes| std::str::from_utf8(bytes).ok())
            .map(str::to_owned)
    });
    let Some(source) = source else { return -1 };
    let fail = |code: i32, at: usize| {
        ERROR_AT.set(at);
        code
    };
    let row = match parse_formula_latex(&source) {
        Ok(row) => row,
        Err(LatexError::Syntax { at }) => return fail(-2, at),
        Err(LatexError::Unsupported { at, .. }) => return fail(-3, at),
        Err(LatexError::TooLarge) => return fail(-4, 0),
        Err(LatexError::Empty) => return fail(-5, 0),
    };
    let options = FormulaOptions {
        pen: hand.pen(),
        hand,
        ductus: if flags & 1 != 0 {
            Ductus::Seeded
        } else {
            Ductus::Default
        },
        ornate_capitals: flags & 2 != 0,
        ..FormulaOptions::default()
    };
    let gesture = match layout_formula(&row, seed, &options) {
        Ok(gesture) => gesture,
        Err(FormulaError::UnsupportedSymbol(_)) => return fail(-3, 0),
        Err(FormulaError::TooDeep | FormulaError::TooLarge) => return fail(-4, 0),
        Err(_) => return -1,
    };
    POINTS.with_borrow_mut(|points| {
        points.clear();
        points.extend(gesture.points.iter().map(|p| {
            [
                p.x,
                p.y,
                p.pressure,
                p.time_ms,
                p.letter as f64,
                p.pen_down as f64,
            ]
        }));
    });
    let labels: Vec<&str> = gesture.symbols.iter().map(|s| s.label.as_str()).collect();
    TEXT.set(formula_latex(&row) + "\n" + &labels.join("\n"));
    gesture.points.len() as i32
}
