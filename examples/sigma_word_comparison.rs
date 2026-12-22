//! Generate two synthetic versions of the same word for a visual comparison.
fn main() {
    let word = "bonjour";
    let original = inkcommons_cursive::layout_text(word, 7).expect("ordinary synthetic word");
    let sigma = inkcommons_cursive::sigma_lognormal::layout_text(word, 7, 3.0)
        .expect("experimental synthetic word");
    println!("kind,x,y,time,down");
    for (name, points) in [("current", original), ("sigma", sigma)] {
        for p in points {
            println!(
                "{name},{:.9},{:.9},{:.9},{}",
                p.x, p.y, p.time_ms, p.pen_down
            );
        }
    }
}
