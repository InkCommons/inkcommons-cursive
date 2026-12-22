//! Synthetic timing illustration; not a fit of a Sigma-Lognormal letter.
use inkcommons_cursive::{
    layout_text,
    sigma_lognormal::{sample, Primitive},
};

fn main() {
    let ink = layout_text("i", 7).expect("synthetic Cursive sample");
    let end = ink
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, p)| p.pen_down == 0)
        .map(|(i, _)| i)
        .unwrap_or(ink.len());
    let stroke = &ink[..end];
    assert!(stroke.len() >= 2);
    let mut length = 0.0;
    let mut distances = vec![0.0];
    for pair in stroke.windows(2) {
        length += (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y);
        distances.push(length);
    }
    let duration = stroke.last().unwrap().time_ms - stroke[0].time_ms;
    assert!(duration > 0.0 && length > 0.0);
    let primitive = Primitive {
        onset_ms: 0.0,
        mu: (duration * 0.00032).ln(),
        sigma: 0.4,
        length: 1.0,
        start_angle: 0.0,
        end_angle: 0.0,
    };
    let simulated = sample(&[primitive], (0.0, 0.0), duration, duration / 200.0, 0).unwrap();
    let finish = simulated.last().unwrap().x;
    println!("kind,time,progress,x,y");
    for (p, distance) in stroke.iter().zip(distances) {
        println!(
            "current,{:.9},{:.9},{:.9},{:.9}",
            (p.time_ms - stroke[0].time_ms) / duration,
            distance / length,
            p.x,
            p.y
        );
    }
    for p in simulated {
        println!(
            "sigma,{:.9},{:.9},{:.9},{:.9}",
            p.time_ms / duration,
            p.x / finish,
            p.x,
            p.y
        );
    }
}
