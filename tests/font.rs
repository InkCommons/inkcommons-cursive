#![cfg(feature = "font")]
use inkcommons_cursive::font::{build, FontParams, PRESETS};
use read_fonts::{tables::glyf::Glyph, types::GlyphId, FontRef, TableProvider};

#[test]
fn every_preset_has_complete_bounded_outlines() {
    for preset in PRESETS {
        let p = FontParams::preset(preset).unwrap();
        let data = build(&p).unwrap_or_else(|e| panic!("{preset}: {e}"));
        let face = FontRef::new(&data).unwrap();
        let head = face.head().unwrap();
        assert_eq!(head.units_per_em(), 2048);
        let loca = face.loca(None).unwrap();
        let glyf = face.glyf().unwrap();
        let cmap = face.cmap().unwrap();
        let mut blank = 0;
        let mut curved = 0;
        assert_eq!(loca.len(), face.maxp().unwrap().num_glyphs() as usize);
        assert!(loca.all_offsets_are_ascending());
        for ch in (' '..='~').chain(
            "àâäçéèêëîïôöùûüÿæœÀÂÄÇÉÈÊËÎÏÔÖÙÛÜŸÆŒ«»‹›’‘“”€…·•°–—‐‑−×′″\u{a0}\u{2009}\u{202f}"
                .chars(),
        ) {
            let id = cmap.map_codepoint(ch as u32).unwrap();
            assert_ne!(id, GlyphId::NOTDEF);
            assert_eq!(
                loca.get(id, &glyf).unwrap().glyph().is_none(),
                ch.is_whitespace()
            );
        }
        for i in 0..loca.len() {
            let slot = loca.get(GlyphId::new(i as u32), &glyf).unwrap();
            match slot.glyph() {
                None => blank += 1,
                Some(Glyph::Simple(g)) => {
                    assert!(
                        g.num_points() >= 3 && g.x_min() < g.x_max() && g.y_min() < g.y_max(),
                        "{preset} {i}"
                    );
                    assert!(
                        head.x_min() <= g.x_min()
                            && head.y_min() <= g.y_min()
                            && head.x_max() >= g.x_max()
                            && head.y_max() >= g.y_max()
                    );
                    for pt in g.points() {
                        assert!(
                            (g.x_min()..=g.x_max()).contains(&pt.x)
                                && (g.y_min()..=g.y_max()).contains(&pt.y)
                        );
                        if !pt.on_curve {
                            curved += 1
                        }
                    }
                }
                _ => panic!("Unexpected composite"),
            }
        }
        assert_eq!(blank, 4);
        assert!(curved > 100);
        face.gsub().unwrap();
        face.gpos().unwrap();
        face.name().unwrap();
        face.os2().unwrap();
        face.hhea().unwrap();
        face.post().unwrap();
    }
}

#[test]
fn repeatable_and_optional_tables() {
    let p = FontParams {
        kerning: false,
        alternates: false,
        ligatures: false,
        ornate: false,
        ..Default::default()
    };
    let data = build(&p).unwrap();
    assert!(data == build(&p).unwrap());
    assert!(FontRef::new(&data).unwrap().gpos().is_err());
    assert_ne!(data.len(), build(&FontParams::default()).unwrap().len());
}

#[cfg(feature = "opentype")]
#[test]
fn shape_contexts_and_replay() {
    use inkcommons_cursive::opentype::{GestureFont, LetterForms, Settings};
    for preset in ["connected", "ecole", "eduscol-2013-a", "eduscol-2013-b"] {
        let mut p = FontParams::preset(preset).unwrap();
        p.gestures = true;
        let data = build(&p).unwrap();
        let face = GestureFont::new(&data).unwrap();
        let run = |s| face.layout(s, Settings::default()).unwrap();
        let ids = |s| {
            run(s)
                .glyphs
                .into_iter()
                .map(|g| g.glyph)
                .collect::<Vec<_>>()
        };
        let strokes = |s| run(s).points.iter().filter(|p| p.pen_down == 0).count();
        assert_eq!(ids("li").len(), 1);
        assert_eq!(ids("ob").len(), 2);
        assert_ne!(ids("ob")[1], ids("b")[0]);
        assert_eq!(strokes("ob"), 1);
        assert_eq!(ids("ob")[1] == ids("lb")[1], p.school.mid_height_joins);
        assert_eq!(ids("je")[1] == ids("e")[0], preset == "eduscol-2013-b");
        assert_eq!(ids("bo")[1] == ids("o")[0], p.school.lift_before_rounds);
        assert_ne!(ids("le")[1], ids("lel")[1]);
        if preset == "connected" {
            let bonbon = ids("bonbon");
            assert_eq!(bonbon.len(), 6);
            assert_eq!(bonbon[1], bonbon[4]);
            assert_eq!(bonbon[2], ids("onn")[1]);
            assert_eq!(bonbon[3], ids("nbe")[1]);
            assert_eq!(bonbon[5], ids("on")[1]);
            assert_eq!(strokes("bonbon"), 1);
            let alt = face
                .layout(
                    "me",
                    Settings {
                        letter_forms: LetterForms::Compact,
                        ..Default::default()
                    },
                )
                .unwrap();
            assert_ne!(ids("me")[0], alt.glyphs[0].glyph);
        }
        run("À Noël, Émilie écrit « bonjour » à l’école. 2 500 €");
    }
}

#[cfg(feature = "opentype")]
#[test]
fn capital_modes_are_part_of_the_font() {
    use inkcommons_cursive::{
        font::Capitals,
        opentype::{GestureFont, Settings},
        OrnateCapitals,
    };
    for name in PRESETS {
        let expected = if name.starts_with("eduscol-") || name.starts_with("ecriture-") {
            Capitals::Plain
        } else {
            Capitals::Ornate
        };
        assert_eq!(FontParams::preset(name).unwrap().capitals, expected);
    }
    let font = |name, mode| {
        let query = format!("v=1&preset={name}&capitals={mode}&gestures=true");
        let p = FontParams::from_query(&query).unwrap();
        assert_eq!(FontParams::from_query(&p.to_query()).unwrap(), p);
        GestureFont::new(&build(&p).unwrap()).unwrap()
    };
    let ids = |face: &GestureFont, text: &str, ornate_capitals| {
        face.layout(
            text,
            Settings {
                ornate_capitals,
                ..Default::default()
            },
        )
        .unwrap()
        .glyphs
        .into_iter()
        .map(|g| g.glyph)
        .collect::<Vec<_>>()
    };
    // Never leaves ss01 off. The exported font alone determines the result.
    let normal = |face: &GestureFont, text: &str| ids(face, text, OrnateCapitals::Never);
    let ornate = font("marelle", "ornate");
    let plain = font("marelle", "plain");
    let word = font("marelle", "word");
    let text = "Émilie Le Paris";
    assert_ne!(normal(&plain, text), normal(&ornate, text));
    assert_eq!(normal(&word, text), normal(&ornate, text));
    assert_eq!(
        ids(&plain, text, OrnateCapitals::Always),
        normal(&ornate, text)
    );
    let a = normal(&ornate, "A")[0];
    let b = normal(&plain, "A")[0];
    assert_ne!(a, b);
    assert_eq!(normal(&word, "AAA"), [a, b, b]);
    for prefix in ["a", "é", "li", "9", "AA"] {
        assert_eq!(normal(&word, &format!("{prefix}A")).last(), Some(&b));
    }
    for prefix in ["", "a ", "l’", "x-", "«", "a\u{a0}"] {
        assert_eq!(normal(&word, &format!("{prefix}A")).last(), Some(&a));
    }
    assert_eq!(normal(&word, "aPaul"), normal(&plain, "aPaul"));
    assert_eq!(ids(&word, "AAA", OrnateCapitals::Always), [a, a, a]);
    for preset in ["eduscol-2013-a", "eduscol-2013-b"] {
        let custom = font(preset, "word");
        let caps = normal(&custom, "AA");
        assert_ne!(caps[0], caps[1]);
        // The ornate E is continuous, the print E has four separate strokes.
        let run = custom.layout("EE", Settings::default()).unwrap();
        let strokes = |letter| {
            run.points
                .iter()
                .filter(|p| p.letter == letter && p.pen_down == 0)
                .count()
        };
        assert_eq!((strokes(0), strokes(1)), (1, 4));
    }
}
