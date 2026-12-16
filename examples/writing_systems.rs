//! Single-threaded WebAssembly bridge for the offline study.
use inkcommons_cursive::{layout_page, Flow, FrenchHand, LayoutError, PageOptions, PenPoint};
use std::cell::RefCell;

const SEED: u64 = 7;

struct Sample {
    text: String,
    hand: FrenchHand,
    points: Vec<PenPoint>,
}

thread_local! {
    static INPUT: RefCell<[u8; 512]> = const { RefCell::new([0; 512]) };
    static POINTS: RefCell<Vec<[f64; 6]>> = const { RefCell::new(Vec::new()) };
    static SAMPLE: RefCell<Option<Sample>> = const { RefCell::new(None) };
    static INKML: RefCell<String> = const { RefCell::new(String::new()) };
}

#[no_mangle]
pub extern "C" fn input() -> *mut u8 {
    INPUT.with(|input| input.borrow_mut().as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn points() -> *const [f64; 6] {
    POINTS.with(|output| output.borrow().as_ptr())
}

/// Export the last successful layout. Supply a BCP 47 tag in input, or
/// pass zero for "und". Returns the UTF-8 byte length, or zero on error.
#[no_mangle]
pub extern "C" fn export_inkml(language_size: usize) -> usize {
    let xml = SAMPLE.with_borrow(|sample| {
        let sample = sample.as_ref()?;
        INPUT.with_borrow(|input| {
            let language = if language_size == 0 {
                "und"
            } else {
                std::str::from_utf8(input.get(..language_size)?).ok()?
            };
            inkcommons_cursive::export_inkml(
                &sample.text,
                &sample.points,
                sample.hand.name(),
                SEED,
                language,
            )
            .ok()
        })
    });
    INKML.with_borrow_mut(|out| {
        *out = xml.unwrap_or_default();
        out.len()
    })
}

/// Read the exported bytes here until the next export.
#[no_mangle]
pub extern "C" fn inkml() -> *const u8 {
    INKML.with_borrow(|out| out.as_ptr())
}

/// Copy the hand name into the input buffer. Zero marks the end of the list.
#[no_mangle]
pub extern "C" fn hand_name(id: u32) -> usize {
    let Some(hand) = FrenchHand::from_id(id) else {
        return 0;
    };
    let name = hand.name().as_bytes();
    INPUT.with(|input| input.borrow_mut()[..name.len()].copy_from_slice(name));
    name.len()
}

#[no_mangle]
pub extern "C" fn generate(size: usize, direction: u32) -> i32 {
    generate_hand(size, direction, FrenchHand::Connected as u32)
}

#[no_mangle]
pub extern "C" fn generate_hand(size: usize, direction: u32, id: u32) -> i32 {
    POINTS.with(|output| output.borrow_mut().clear());
    SAMPLE.set(None);
    let Some(hand) = FrenchHand::from_id(id) else {
        return -1;
    };
    let flow = match direction {
        0 => Flow::Auto,
        1 => Flow::LeftToRight,
        2 => Flow::RightToLeft,
        3 => Flow::VerticalRl,
        4 => Flow::VerticalLr,
        _ => return -1,
    };
    INPUT.with(|input| {
        let input = input.borrow();
        let Some(text) = input.get(..size).and_then(|b| std::str::from_utf8(b).ok()) else {
            return -1;
        };
        let settings = PageOptions {
            hand,
            pen: hand.pen(),
            flow,
            line_pitch: if direction >= 3 { 1.8 } else { 3.2 },
            ..Default::default()
        };
        match layout_page(text, SEED, &settings) {
            Ok(ink) => POINTS.with(|out| {
                let mut out = out.borrow_mut();
                out.extend(ink.points.iter().map(|p| {
                    [
                        p.x,
                        p.y,
                        p.pressure,
                        p.time_ms,
                        f64::from(p.pen_down),
                        f64::from(p.letter),
                    ]
                }));
                SAMPLE.set(Some(Sample {
                    text: text.to_owned(),
                    hand,
                    points: ink.points,
                }));
                out.len() as i32
            }),
            Err(LayoutError::UnsupportedCharacter(c)) => -4 - (c as i32),
            Err(LayoutError::Empty) => 0,
            Err(_) => -1,
        }
    })
}
