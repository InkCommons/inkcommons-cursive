use inkcommons_cursive::{
    layout_french_hand, layout_school, FrenchHand, FrenchStyle, LayoutError, LeadIn, PenPoint,
    SchoolFeatures, SchoolProportions,
};
use FrenchHand::{Anglaise1900, Eduscol2013A as A, Eduscol2013B as B, Traditionnelle};

#[test]
fn edit_one_feature_at_a_time() {
    let original = SchoolFeatures::default();
    let draw = |text: &str, features: &SchoolFeatures| layout_school(text, 7, features).unwrap();
    let text = "Équipe, axe et joli";
    let hand = FrenchHand::Ecole;
    assert_eq!(
        draw(text, &original),
        layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap()
    );
    let mut model = original;
    model.eyelets = true;
    assert_ne!(draw("v", &original), draw("v", &model));
    assert_eq!(draw("l", &original), draw("l", &model));
    model.lead_in = LeadIn::MidHeight;
    assert!(draw("l", &model)[0].y < -0.18);
    assert_eq!(draw("a", &original), draw("a", &model));

    let starts = |features: &SchoolFeatures| {
        draw("ita", features)
            .into_iter()
            .filter(|p| p.pen_down == 0)
            .map(|p| p.letter)
            .collect::<Vec<_>>()
    };
    assert_eq!(starts(&model), [0, 2, 0, 1]);
    model.marks_after_word = false;
    assert_eq!(starts(&model), [0, 0, 1, 2]);
    model.lift_before_rounds = false;
    assert_eq!(starts(&model), [0, 0, 1]);
}

#[test]
fn reject_invalid_rulings_before_sampling() {
    let model = SchoolFeatures {
        proportions: Some(SchoolProportions {
            upper_height: f64::INFINITY,
            lower_depth: 2.,
            t_height: 2.,
            d_height: 2.,
        }),
        ..Default::default()
    };
    assert_eq!(
        layout_school("l", 0, &model),
        Err(LayoutError::InvalidOptions)
    );
}

const BODY: f64 = 0.42;

fn draw(hand: FrenchHand, text: &str) -> Vec<PenPoint> {
    let mut pen = hand.pen();
    pen.variation = 0.;
    pen.slant = 0.;
    layout_french_hand(text, 7, &pen, &FrenchStyle::default(), hand).unwrap()
}

fn first_stroke(points: &[PenPoint]) -> &[PenPoint] {
    points.chunk_by(|_, b| b.pen_down != 0).next().unwrap()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} vs {b}");
}

#[test]
fn editable_presets_match_named_paths_and_ids() {
    for (i, hand) in [FrenchHand::Ecole, Anglaise1900, Traditionnelle, A, B]
        .into_iter()
        .enumerate()
    {
        let text = "Cyril, bonbon arbre rose savoir wagon jeu zèbre";
        assert_eq!(hand as usize, 5 + i);
        let model = hand.school_features().unwrap();
        assert_eq!(
            layout_school(text, 7, &model).unwrap(),
            layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap()
        );
    }
}

#[test]
fn historical_starts_closed_s_and_detached_capitals() {
    for hand in [Anglaise1900, Traditionnelle] {
        for letter in ["u", "n", "m", "l", "v", "s"] {
            close(draw(hand, letter)[0].y, 0.);
        }
        let s = draw(hand, "s");
        assert!(s.last().unwrap().x > BODY);
        assert!(s
            .iter()
            .enumerate()
            .any(|(i, a)| s.iter().skip(i + 10).any(|b| (a.x, a.y) == (b.x, b.y))));
        let p = draw(hand, "In");
        assert_eq!(p.iter().find(|p| p.letter == 1).unwrap().pen_down, 0);
    }
    assert!(Anglaise1900.pen().slant > 0.3);
    let l = draw(Anglaise1900, "l");
    let top = l.iter().position(|p| p.y == -3. * BODY).unwrap();
    let mean = |p: &[PenPoint]| p.iter().map(|p| p.pressure).sum::<f64>() / p.len() as f64;
    assert!(mean(&l[top..]) > mean(&l[..top]) + 0.2);
}

#[test]
fn upright_rulings_control_stems_and_descenders() {
    for (hand, upper, depth, t, d) in [
        (Traditionnelle, 3., 2., 2., 2.),
        (A, 2.25, 1.25, 1.625, 2.25),
    ] {
        close(hand.pen().slant, 0.);
        for letter in ["b", "h", "k", "f", "l", "t", "d"] {
            let path = draw(hand, letter);
            let peak = first_stroke(&path).iter().map(|p| -p.y).fold(0., f64::max);
            close(
                peak / BODY,
                match letter {
                    "t" => t,
                    "d" => d,
                    _ => upper,
                },
            );
            assert!(path.iter().all(|p| p.pressure == path[0].pressure));
        }
        for letter in ["f", "g", "j", "y", "z", "p", "q"] {
            let path = draw(hand, letter);
            let stroke = first_stroke(&path);
            let low = stroke.iter().map(|p| p.y).fold(0., f64::max);
            close(low / BODY, depth);
            if matches!(letter, "p" | "q") {
                let x = stroke.iter().find(|p| p.y == low).unwrap().x;
                assert!(stroke
                    .iter()
                    .filter(|p| p.y > BODY * 0.5)
                    .all(|p| (p.x - x).abs() < 0.01));
            } else {
                assert!(stroke.last().unwrap().y < 0.);
            }
        }
    }
}

#[test]
fn model_a_mid_height_round_restarts_and_final_s() {
    for letter in ["b", "r", "n", "m", "v", "w", "y", "l", "e", "o", "q", "s"] {
        let path = draw(A, &format!("{letter}u"));
        close(path[0].y, -BODY / 2.);
        let i = path.iter().position(|p| p.letter == 1).unwrap();
        close(path[i - 1].y, -BODY / 2.);
        assert_eq!(path[i].pen_down, 1);
    }
    for letter in ["a", "c", "d", "g", "à", "ç"] {
        let path = draw(A, &format!("u{letter}"));
        let i = path.iter().position(|p| p.letter == 1).unwrap();
        assert_eq!(path[i].pen_down, 0);
        assert!(path[i].y < -0.3 && path[i + 1].x < path[i].x);
        assert!(path[i + 1..]
            .iter()
            .take_while(|p| p.pen_down != 0)
            .any(|p| (p.x - path[i - 1].x).hypot(p.y - path[i - 1].y) < 0.015));
    }
    let final_s = draw(A, "s");
    let medial = draw(A, "su");
    let exit = medial.iter().rposition(|p| p.letter == 0).unwrap();
    assert!(exit > final_s.len());
    assert!(final_s
        .iter()
        .zip(&medial)
        .all(|(p, q)| (p.x, p.y) == (q.x, q.y)));
    let end = final_s.last().unwrap();
    assert!(end.x < 0.15);
    assert!(final_s[..final_s.len() - 1]
        .iter()
        .any(|p| (p.x, p.y) == (end.x, end.y)));
}

#[test]
fn model_b_direct_starts_hooks_and_contextual_breaks() {
    for letter in 'a'..='z' {
        let path = draw(B, &letter.to_string());
        assert!(path[0].y < -BODY * 0.49, "{letter}");
    }
    for letter in ["g", "j", "y", "f"] {
        let path = draw(B, letter);
        let hook: Vec<_> = first_stroke(&path).iter().filter(|p| p.y > 0.04).collect();
        assert!(hook
            .windows(2)
            .all(|p| p[1].y >= p[0].y && p[1].x <= p[0].x + 1e-10));
        assert!(hook[0].x - hook.last().unwrap().x > 0.18);
    }
    for letter in ["r", "s", "z"] {
        assert!(draw(B, letter).iter().all(|p| p.y < 0.02));
    }
    for pair in ["je", "jy", "go", "an", "on", "ru"] {
        let path = draw(B, pair);
        let next = path.iter().find(|p| p.letter == 1).unwrap();
        assert_eq!(
            next.pen_down,
            u8::from(!matches!(pair, "je" | "jy" | "go")),
            "{pair}"
        );
    }
}

#[test]
fn model_a_corners_keep_the_pen_down() {
    for letter in ["e", "b", "h", "f", "l"] {
        let path = draw(A, letter);
        assert_eq!(path.iter().filter(|p| p.pen_down == 0).count(), 1);
        // Look for a change of heading over 35 degrees at the start of
        // the eye or ascender, before the pen reaches the top.
        let height = if letter == "e" { 0.52 } else { 1. };
        assert!(
            path.windows(3).any(|p| {
                let (u, v) = (
                    (p[1].x - p[0].x, p[1].y - p[0].y),
                    (p[2].x - p[1].x, p[2].y - p[1].y),
                );
                (p[1].y + height * BODY).abs() < 1e-8
                    && u.0 * v.0 + u.1 * v.1 < 0.819 * u.0.hypot(u.1) * v.0.hypot(v.1)
            }),
            "{letter}"
        );
    }
}

#[test]
fn round_lift_respects_the_custom_entry_and_depth() {
    let mut model = A.school_features().unwrap();
    model.lead_in = LeadIn::None;
    model.proportions.as_mut().unwrap().lower_depth = 0.25;
    let mut pen = model.pen();
    pen.variation = 0.;
    let path = inkcommons_cursive::layout_school_with_options(
        "uq",
        0,
        &pen,
        &FrenchStyle::default(),
        &model,
    )
    .unwrap();
    let i = path.iter().position(|p| p.letter == 1).unwrap();
    assert_eq!(path[i].pen_down, 0);
    assert!(path[i..]
        .iter()
        .any(|p| (p.x - path[i - 1].x).hypot(p.y - path[i - 1].y) < 0.015));
    close(path.iter().map(|p| p.y).fold(0., f64::max), BODY * 0.25);
}

#[test]
fn model_a_ruling_and_stroke_order() {
    let path = draw(A, "InkCommons");
    let lifts: Vec<_> = path.iter().filter(|p| p.pen_down == 0).collect();
    assert_eq!(
        lifts.iter().map(|p| p.letter).collect::<Vec<_>>(),
        [0, 0, 0, 1, 3, 4, 7]
    );
    close(lifts[0].y, -2.25 * BODY);
    close(lifts[1].y, 0.);
    close(lifts[2].y, -2.25 * BODY);
    for (index, ch) in "InkCommons".chars().enumerate() {
        let points = path.iter().filter(|p| p.letter == index as u32);
        let top = points.clone().map(|p| -p.y / BODY).fold(0., f64::max);
        let bottom = points.map(|p| -p.y / BODY).fold(3., f64::min);
        if ch != 'C' {
            close(top, if matches!(ch, 'I' | 'k') { 2.25 } else { 1. });
            close(bottom, 0.);
        } else {
            // The common print C has a slight optical overshoot.
            assert!((top - 2.25).abs() < 0.06 && bottom.abs() < 0.06);
        }
    }
}

#[test]
fn model_a_hook_flows_into_a_short_attack() {
    for pair in ["om", "on", "ôm", "mm"] {
        let path = draw(A, pair);
        let join = path.iter().position(|p| p.letter == 1).unwrap() - 1;
        let entry = &path[join..];
        close(entry[0].y, -0.5 * BODY);
        let peak = entry
            .iter()
            .position(|p| (p.y + BODY).abs() < 1e-8)
            .unwrap();
        assert!((entry[peak].x - entry[0].x) < 0.25 * BODY);
        assert!(entry[..=peak]
            .windows(2)
            .all(|p| p[1].pen_down == 1 && p[1].y < p[0].y));
        if !pair.starts_with('m') {
            let start = path[..join]
                .iter()
                .rposition(|p| (p.y + BODY).abs() < 1e-8)
                .unwrap();
            let hook = &path[start..=join];
            let lowest = hook.iter().map(|p| -p.y / BODY).fold(1., f64::min);
            assert!((0.3..0.45).contains(&lowest));
            assert!(hook.windows(2).all(|p| p[0].x <= p[1].x));
        }
    }
}

// Split a layout into its pen-down strokes, in writing order.
fn strokes(points: &[PenPoint]) -> Vec<&[PenPoint]> {
    points.chunk_by(|_, b| b.pen_down != 0).collect()
}

fn height(p: &PenPoint) -> f64 {
    -p.y / BODY
}

// DGESCO 2013, model B: no looped ascenders or descenders (pp. 24 and 26).
// The f starts on a hook turned to the right at the height of t, descends to
// the lower line and ends with the left hook of g, j and y. The bar at body
// height is a second stroke, from left to right (ductus p. 31).
#[test]
fn model_b_f_has_two_hooks_then_a_bar() {
    let f = draw(B, "f");
    let parts = strokes(&f);
    assert_eq!(parts.len(), 2);
    let (body, bar) = (parts[0], parts[1]);
    let stem = body
        .iter()
        .find(|p| (height(p) - 0.5).abs() < 0.05)
        .unwrap()
        .x;
    // Top hook: starts right of the stem and reaches the t height only.
    close(body.iter().map(height).fold(0., f64::max), 1.625);
    assert!(body[0].x - stem > 0.25 * BODY);
    assert!(height(&body[0]) > 1.5);
    let top = body
        .iter()
        .position(|p| (height(p) - 1.625).abs() < 1e-8)
        .unwrap();
    assert!(body[..=top].windows(2).all(|p| p[1].x <= p[0].x + 1e-12));
    // Stem to the descender line, then the same left hook as g, j and y.
    close(body.iter().map(height).fold(0., f64::min), -1.25);
    let g = draw(B, "g");
    let hook = |path: &[PenPoint]| {
        let stroke = first_stroke(path);
        let x = stroke.iter().find(|p| height(p) < -0.5).unwrap().x;
        let end = stroke.last().unwrap();
        (end.x - x, height(end))
    };
    let (dx, dy) = hook(&f);
    assert!(dx < -0.18, "{dx}");
    close(dy, -1.25);
    let (gx, _) = hook(&g);
    assert!((dx - gx).abs() < 1e-8, "{dx} vs {gx}");
    // The bar: one horizontal stroke at body height, left to right, across
    // the stem.
    assert!(bar.iter().all(|p| (height(p) - 1.).abs() < 1e-8));
    assert!(bar.windows(2).all(|p| p[1].x > p[0].x));
    assert!(bar[0].x < stem - 0.1 * BODY && bar.last().unwrap().x > stem + 0.25 * BODY);
}

// Specimens p. 44 and 48 (fez, wharf) run the bar into the next letter. The
// text on p. 27 only refuses joins after j and g, and y keeps its break.
#[test]
fn model_b_joins_from_the_end_of_the_f_bar() {
    for word in ["fe", "fez", "fi", "fa", "fr", "fl"] {
        let path = draw(B, word);
        let next = path.iter().position(|p| p.letter == 1).unwrap();
        assert_eq!(path[next].pen_down, 1, "{word}");
        // The join leaves from the end of the bar, the last stroke of f.
        let bar = strokes(&path[..next]).pop().unwrap();
        assert!(bar.len() > 2 && bar.iter().all(|p| (height(p) - 1.).abs() < 1e-8));
        assert_eq!(path[..next].iter().filter(|p| p.pen_down == 0).count(), 2);
    }
    for word in ["ye", "je", "ge"] {
        let path = draw(B, word);
        assert_eq!(path.iter().find(|p| p.letter == 1).unwrap().pen_down, 0);
    }
    // The f always starts on its upper hook, so the pen lifts before it.
    for word in ["ef", "rf", "af", "ff"] {
        let path = draw(B, word);
        let i = path.iter().position(|p| p.letter == 1).unwrap();
        assert_eq!(path[i].pen_down, 0, "{word}");
        assert!(height(&path[i]) > 1.5, "{word}");
    }
}

// Model B reuses the print capitals of model A, as tall as the ascenders
// (figure p. 26).
#[test]
fn model_b_capitals_reach_the_ascender_line() {
    for hand in [A, B] {
        for capital in "ABDEFHIKLMNPRTZ".chars() {
            let path = draw(hand, &capital.to_string());
            let top = path.iter().map(height).fold(0., f64::max);
            let bottom = path.iter().map(height).fold(3., f64::min);
            assert!((top - 2.25).abs() < 0.03, "{hand:?} {capital}: {top}");
            assert!(bottom.abs() < 0.03, "{hand:?} {capital}: {bottom}");
        }
    }
}

// Model A, pp. 17 and 22: the lower loop of f closes on the stem at about
// half the body height, and the exit leaves at mid-height.
#[test]
fn model_a_f_closes_its_lower_loop_on_the_stem() {
    let f = draw(A, "f");
    assert_eq!(strokes(&f).len(), 1);
    let bottom = f
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.y.total_cmp(&b.1.y))
        .unwrap()
        .0;
    close(height(&f[bottom]), -1.25);
    // The rise on the right of the loop ends where it meets the stem.
    let closure = bottom
        + f[bottom..]
            .windows(2)
            .position(|p| p[1].y > p[0].y)
            .unwrap();
    let h = height(&f[closure]);
    assert!((0.4..=0.5).contains(&h), "{h}");
    let stem = f[..bottom]
        .windows(2)
        .find(|p| (height(&p[0]) - h) * (height(&p[1]) - h) <= 0.)
        .unwrap()[0]
        .x;
    assert!(
        (f[closure].x - stem).abs() < 0.03 * BODY,
        "{} {stem}",
        f[closure].x
    );
    close(height(f.last().unwrap()), 0.5);
    // No crossbar and no stroke on the baseline after the descent.
    assert!(f[closure..].iter().all(|p| height(p) > 0.2));
}

#[test]
fn ecole_starts_arches_halfway_up_and_keeps_incoming_joins() {
    let hand = FrenchHand::Ecole;
    let path = draw(hand, "m n p v w z");
    let starts: Vec<_> = path.iter().filter(|p| p.pen_down == 0).collect();
    assert_eq!(starts.len(), 6);
    for p in starts {
        close(p.y, -BODY / 2.);
    }
    for letter in ["m", "n", "p", "v", "w", "z"] {
        let path = draw(hand, letter);
        let peak = path.iter().position(|p| p.y < -0.95 * BODY).unwrap();
        assert!(path[..=peak]
            .windows(2)
            .all(|p| p[1].y < p[0].y && p[1].x > p[0].x));
        let baseline = SchoolFeatures {
            lead_in: LeadIn::Baseline,
            ..Default::default()
        };
        assert!(layout_school(letter, 7, &baseline).unwrap()[0].y.abs() < 0.02);
        for prefix in ["i", "o"] {
            let word = format!("{prefix}{letter}");
            let joined = layout_school(&word, 7, &SchoolFeatures::default()).unwrap();
            assert_eq!(joined, layout_school(&word, 7, &baseline).unwrap());
            assert_eq!(joined.iter().find(|p| p.letter == 1).unwrap().pen_down, 1);
        }
    }
    close(draw(hand, "s")[0].y, 0.);
}

#[test]
fn lined_school_variants_fit_the_same_body_and_detach_block_initials() {
    for compact in [false, true] {
        let top = if compact { 2. } else { 3. };
        for block in [false, true] {
            let model = SchoolFeatures::lined(compact, block);
            let mut pen = model.pen();
            pen.variation = 0.;
            let draw = |word: &str| {
                inkcommons_cursive::layout_school_with_options(
                    word,
                    7,
                    &pen,
                    &FrenchStyle::default(),
                    &model,
                )
                .unwrap()
            };
            let peak = |word: &str| draw(word).iter().map(height).fold(0., f64::max);
            assert!((peak("l") - top).abs() < 0.04);
            assert!((peak("A") - top).abs() < 0.16);
            assert!((peak("o") - 1.).abs() < 0.04);
            for c in ["p", "q", "g", "z"] {
                let depth = -draw(c).iter().map(height).fold(0., f64::min);
                assert!((depth - (top - 1.)).abs() < 0.04, "{c} {depth}");
            }
            assert_eq!(
                draw("Lu").iter().find(|p| p.letter == 1).unwrap().pen_down,
                u8::from(!block)
            );
        }
    }
}
