//! Trusted, built-in stroke descriptions. Each semicolon lifts the pen.
//! A pair draws a line, q takes control and endpoint, c takes two controls
//! and endpoint. Coordinates increase rightwards and downwards.
use crate::{
    handwriting::Pen,
    letters::{Cubic, Point},
};
pub(super) fn draw(
    pen: &mut Pen,
    data: &'static str,
    index: u32,
    map: impl Fn(f64, f64) -> Point,
    join: bool,
) {
    for (n, path) in data.split(';').enumerate() {
        let mut tokens = path.split_ascii_whitespace();
        let pair = |s: &mut std::str::SplitAsciiWhitespace| {
            let mut num = || s.next().unwrap().parse::<f64>().unwrap();
            map(num(), num())
        };
        let mut a = pair(&mut tokens);
        if n > 0 || !join {
            pen.push(a, index, false);
        }
        // A joined letter shares its entry point with the preceding exit.
        while let Some(cmd) = tokens.next() {
            let curve = match cmd {
                "c" => Cubic(pair(&mut tokens), pair(&mut tokens), pair(&mut tokens)),
                "q" => {
                    let b = pair(&mut tokens);
                    let end = pair(&mut tokens);
                    let handle = |p: Point| ((p.0 + 2. * b.0) / 3., (p.1 + 2. * b.1) / 3.);
                    Cubic(handle(a), handle(end), end)
                }
                x => {
                    let b = map(x.parse().unwrap(), tokens.next().unwrap().parse().unwrap());
                    Cubic(a, b, b)
                }
            };
            a = curve.2;
            pen.trace(curve, index);
        }
    }
}
