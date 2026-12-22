use inkcommons_cursive::{
    export_inkml, inkcommons_export_inkml_v1, layout_french_hand, layout_text, FrenchHand,
    FrenchStyle, InkmlError, PenPoint,
};
use roxmltree::Document;
use serde_json::{json, Value};

const NS: &str = "http://www.w3.org/2003/InkML";
const XML: &str = "http://www.w3.org/XML/1998/namespace";

fn profile(xml: &str) -> Value {
    let doc = Document::parse(xml).unwrap();
    let node = doc
        .root_element()
        .children()
        .find(|n| {
            n.has_tag_name((NS, "annotation")) && n.attribute("type") == Some("inkcommons-profile")
        })
        .unwrap();
    assert_eq!(node.attribute("encoding"), Some("application/json"));
    serde_json::from_str(node.text().unwrap()).unwrap()
}

#[test]
fn round_trip_channels_ids_and_character_ranges() {
    let text = "éitaxe à l’été ! 3,2 ± 0,1 µm ² ³ ÷ ≤ ≥ ⩽ ⩾";
    for hand in FrenchHand::ALL {
        let points =
            layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
        let xml = export_inkml(text, &points, hand.name(), 7, "fr").unwrap();
        let doc = Document::parse(&xml).unwrap();
        let root = doc.root_element();
        assert!(root.has_tag_name((NS, "ink")));
        let channels: Vec<_> = root
            .descendants()
            .filter(|n| n.has_tag_name((NS, "channel")))
            .map(|n| n.attribute("name").unwrap())
            .collect();
        assert_eq!(channels, ["X", "Y", "T", "F"]);

        let profile = profile(&xml);
        assert_eq!(profile.as_object().unwrap().len(), 4);
        assert_eq!(profile["version"], 1);
        assert_eq!(profile.get("recognition"), Some(&Value::Null));
        let ids = profile["traceIds"].as_array().unwrap();
        let mut strokes = Vec::new();
        for trace in root.children().filter(|n| n.has_tag_name((NS, "trace"))) {
            let id = trace.attribute((XML, "id")).unwrap();
            assert_eq!(id, format!("t{}", strokes.len()));
            assert_eq!(ids[strokes.len()], id);
            let mut stroke = Vec::new();
            for sample in trace.text().unwrap().split(',') {
                let values: Vec<f64> = sample
                    .split_whitespace()
                    .map(|n| n.parse().unwrap())
                    .collect();
                stroke.push((values, None));
            }
            strokes.push(stroke);
        }
        assert_eq!(strokes.len(), ids.len());

        // Reconstruct point labels solely from the profile. Any duplicate,
        // missing or out-of-bounds assignment fails the round trip.
        let spans = profile["truthSpans"].as_array().unwrap();
        let mut letters = text.chars().enumerate().filter(|(_, c)| !c.is_whitespace());
        for span in spans {
            let (i, _) = letters.next().unwrap();
            assert_eq!(span["kind"], "character");
            assert_eq!(span["chars"], json!({"start":i, "end":i+1}));
            let ink = span["ink"].as_array().unwrap();
            assert!(!ink.is_empty());
            for range in ink {
                let index = |key: &str| range[key].as_u64().unwrap() as usize;
                let (stroke, start, end) = (index("stroke"), index("start"), index("end"));
                assert!(start < end);
                for (_, letter) in &mut strokes[stroke][start..end] {
                    assert_eq!(letter.replace(i as u32), None);
                }
            }
        }
        assert_eq!(letters.next(), None);
        let mut expected = points.iter();
        for stroke in strokes {
            for (j, (values, letter)) in stroke.iter().enumerate() {
                let p = expected.next().unwrap();
                let tolerances = [5.1e-6, 5.1e-6, 5.1e-3, 5.1e-5];
                for ((value, exact), tolerance) in values
                    .iter()
                    .zip([p.x, p.y, p.time_ms, p.pressure])
                    .zip(tolerances)
                {
                    assert!((value - exact).abs() <= tolerance, "{value} vs {exact}");
                }
                assert_eq!(p.pen_down == 0, j == 0);
                assert_eq!(*letter, Some(p.letter));
            }
        }
        assert!(expected.next().is_none());
    }
}

#[test]
fn delayed_accent_dot_and_crossbar_revisit_their_base_scalars() {
    let text = "e\u{301}itaxe";
    let hand = FrenchHand::Ecole;
    let generate = || {
        let points =
            layout_french_hand(text, 7, &hand.pen(), &FrenchStyle::default(), hand).unwrap();
        export_inkml(text, &points, hand.name(), 7, "fr").unwrap()
    };
    let xml = generate();
    assert_eq!(xml, generate());
    let p = profile(&xml);
    for (i, scalar) in [0, 2, 3].into_iter().enumerate() {
        let span = &p["truthSpans"][i];
        assert_eq!(span["chars"]["start"], scalar);
        assert_eq!(span["ink"].as_array().unwrap().len(), 2);
        assert_eq!(span["ink"][0]["stroke"], 0);
        assert_eq!(span["ink"][1]["stroke"], 4 + i);
    }
}

#[test]
fn disjoint_runs_single_point_traces_and_xml_character_data() {
    let text = "𝓐&<]]>\r\n\"'";
    let hand = "A&B <test>\r";
    let points = [(0, 0), (1, 1), (0, 1), (1, 0)].map(|(letter, pen_down)| PenPoint {
        letter,
        pen_down,
        ..Default::default()
    });
    let xml = export_inkml(text, &points, hand, u64::MAX, "en-US").unwrap();
    let doc = Document::parse(&xml).unwrap();
    let annotation = |kind| {
        doc.root_element()
            .children()
            .find(|n| n.attribute("type") == Some(kind))
            .unwrap()
            .text()
            .unwrap()
    };
    assert_eq!(annotation("truth"), text);
    assert_eq!(annotation("hand"), hand);
    assert_eq!(annotation("seed"), u64::MAX.to_string());
    assert_eq!(annotation("language"), "en-US");
    assert_eq!(
        annotation("source"),
        concat!("inkcommons-cursive ", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(
        profile(&xml)["truthSpans"],
        json!([
            {"kind":"character","chars":{"start":0,"end":1},"ink":[
                {"stroke":0,"start":0,"end":1},{"stroke":0,"start":2,"end":3}]},
            {"kind":"character","chars":{"start":1,"end":2},"ink":[
                {"stroke":0,"start":1,"end":2},{"stroke":1,"start":0,"end":1}]}
        ])
    );
}

#[test]
fn reject_invalid_samples_and_annotations() {
    let mut points = layout_text("é", 0).unwrap();
    let export = |text, points: &[PenPoint], tag| export_inkml(text, points, "connected", 0, tag);
    assert_eq!(export("é", &[], "fr"), Err(InkmlError::NoInk));
    assert_eq!(
        export("\0", &points, "fr"),
        Err(InkmlError::InvalidXmlCharacter)
    );
    assert_eq!(
        export("é", &points, "fr_FR"),
        Err(InkmlError::InvalidLanguage)
    );
    points[0].letter = 1;
    assert_eq!(export("é", &points, "fr"), Err(InkmlError::InvalidLetter));
    points[0].letter = 0;
    points[0].time_ms = f64::NAN;
    assert_eq!(export("é", &points, "fr"), Err(InkmlError::NonFiniteSample));
}

#[test]
fn abi_queries_bytes_and_never_partially_writes() {
    let text = "été";
    let points = layout_text(text, 0).unwrap();
    let expected = export_inkml(text, &points, "connected", 0, "fr").unwrap();
    let call = |out, capacity| unsafe {
        inkcommons_export_inkml_v1(
            text.as_ptr(),
            text.len(),
            points.as_ptr(),
            points.len(),
            b"connected".as_ptr(),
            9,
            0,
            b"fr".as_ptr(),
            2,
            out,
            capacity,
        )
    };
    let len = call(std::ptr::null_mut(), 0);
    assert_eq!(len, expected.len() as isize);
    let mut bytes = vec![0; expected.len()];
    assert_eq!(call(bytes.as_mut_ptr(), bytes.len() - 1), -3);
    assert!(bytes.iter().all(|b| *b == 0));
    assert_eq!(call(bytes.as_mut_ptr(), bytes.len()), len);
    assert_eq!(bytes, expected.as_bytes());
}

#[test]
fn landing_after_an_immediate_mark_starts_the_next_letter() {
    use inkcommons_cursive::{layout_french_with_marks, MarkSchedule, MarkTiming, Writer};
    let hand = FrenchHand::Ecole;
    let immediate = Some(MarkTiming::Letter);
    for text in ["il", "tl", "él", "e\u{301}l"] {
        let next = text.chars().count() - 1;
        let gesture = layout_french_with_marks(
            text,
            7,
            &hand.pen(),
            &FrenchStyle::default(),
            hand,
            &Writer::default(),
            MarkSchedule {
                dots: immediate,
                accents: immediate,
                t_bars: immediate,
            },
        )
        .unwrap();
        let traces: Vec<_> = gesture.points.chunk_by(|_, q| q.pen_down != 0).collect();
        assert_eq!(traces.len(), 3, "{text}");
        assert!(
            traces[2].iter().all(|p| p.letter as usize == next),
            "{text}"
        );
        assert_eq!(traces[2][0].x, traces[0].last().unwrap().x);
        assert_eq!(traces[2][0].y, traces[0].last().unwrap().y);
        let xml = export_inkml(text, &gesture.points, hand.name(), 7, "fr").unwrap();
        let spans = &profile(&xml)["truthSpans"];
        assert_eq!(spans[0]["ink"].as_array().unwrap().len(), 2);
        assert_eq!(spans[1]["chars"]["start"], next);
        assert_eq!(
            spans[1]["ink"],
            json!([{"stroke": 2, "start": 0, "end": traces[2].len()}])
        );
    }
}
