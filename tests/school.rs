use inkcommons_cursive::{
    layout_french_hand, layout_school, FrenchHand, FrenchStyle, LayoutError, LeadIn,
    SchoolFeatures, SchoolProportions,
};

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
