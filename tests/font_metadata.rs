#![cfg(feature = "font")]
use inkcommons_cursive::font::{
    build, parse_date, CopyrightMode, FontMetadata, FontParams, BASE_COPYRIGHT, PRESETS,
};
use read_fonts::{FontRef, TableProvider};

fn names(data: &[u8]) -> Vec<(u16, String)> {
    let face = FontRef::new(data).unwrap();
    let name = face.name().unwrap();
    name.name_record()
        .iter()
        .map(|r| {
            assert_eq!(
                (r.platform_id(), r.encoding_id(), r.language_id()),
                (3, 1, 0x409)
            );
            let text = r.string(name.string_data()).unwrap().to_string();
            (r.name_id().to_u16(), text)
        })
        .collect()
}

fn name(data: &[u8], id: u16) -> Option<String> {
    names(data).into_iter().find(|r| r.0 == id).map(|r| r.1)
}

// FNV-1a: no hashing dependency, enough to pin exact bytes.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

fn table(data: &[u8], tag: &[u8; 4]) -> Vec<u8> {
    let face = FontRef::new(data).unwrap();
    face.table_data(read_fonts::types::Tag::new(tag))
        .unwrap()
        .as_bytes()
        .to_vec()
}

#[test]
fn default_metadata_is_unchanged() {
    let data = build(&FontParams::default()).unwrap();
    // The name table does not depend on floating-point outlines, so its
    // exact bytes are pinned across targets.
    assert_eq!(
        fnv(&table(&data, b"name")),
        0x3acabf7f28f43942,
        "name table changed"
    );
    let records = names(&data);
    let ids: Vec<u16> = records.iter().map(|r| r.0).collect();
    assert_eq!(ids, [0, 1, 2, 3, 4, 5, 6, 13, 14]);
    assert_eq!(records[0].1, BASE_COPYRIGHT);
    assert_eq!(records[3].1, "1.000;INKC;InkConnectedRegular");
    assert_eq!(records[5].1, "Version 1.000");
    assert_eq!(records[8].1, "https://openfontlicense.org/");
    let face = FontRef::new(&data).unwrap();
    let head = face.head().unwrap();
    assert_eq!(head.created().as_secs(), 3_800_000_000);
    assert_eq!(head.modified().as_secs(), 3_800_000_000);
    assert_eq!(head.font_revision().to_f64(), 1.);
    assert_eq!(face.os2().unwrap().ach_vend_id().to_be_bytes(), *b"INKC");
    // Spelling out the defaults yields the same bytes.
    let explicit = FontParams {
        metadata: FontMetadata {
            vendor_id: Some("INKC".into()),
            version: Some("1.000".into()),
            created: Some(parse_date("2024-05-31T11:33:20Z").unwrap()),
            ..Default::default()
        },
        ..Default::default()
    };
    assert!(build(&explicit).unwrap() == data);
    for preset in PRESETS {
        assert!(!FontParams::preset(preset)
            .unwrap()
            .to_query()
            .contains("copyright"));
    }
}

fn author() -> FontMetadata {
    FontMetadata {
        copyright: Some("Copyright (c) 2027 Ada Example".into()),
        designer: Some("Ada Example".into()),
        designer_url: Some("https://example.org/ada".into()),
        manufacturer: Some("Example Press".into()),
        vendor_url: Some("https://example.org/".into()),
        vendor_id: Some("EXa".into()),
        version: Some("2.015".into()),
        version_label: Some("notebook build".into()),
        description: Some("Cursive for my class.\nSecond line.".into()),
        created: Some(parse_date("2027-01-02").unwrap()),
        modified: Some(parse_date("2027-03-04T05:06:07Z").unwrap()),
        ..Default::default()
    }
}

#[test]
fn each_field_lands_in_its_record() {
    let params = FontParams {
        family: "Ada Notes".into(),
        metadata: author(),
        ..Default::default()
    };
    let data = build(&params).unwrap();
    let records = names(&data);
    let ids: Vec<u16> = records.iter().map(|r| r.0).collect();
    assert_eq!(ids, [0, 1, 2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14]);
    assert_eq!(
        name(&data, 0).unwrap(),
        format!("{BASE_COPYRIGHT}; Copyright (c) 2027 Ada Example")
    );
    assert_eq!(name(&data, 3).unwrap(), "2.015;EXa;AdaNotesRegular");
    assert_eq!(name(&data, 5).unwrap(), "Version 2.015; notebook build");
    assert_eq!(name(&data, 6).unwrap(), "AdaNotesRegular");
    assert_eq!(name(&data, 8).unwrap(), "Example Press");
    assert_eq!(name(&data, 9).unwrap(), "Ada Example");
    assert_eq!(
        name(&data, 10).unwrap(),
        "Cursive for my class.\nSecond line."
    );
    assert_eq!(name(&data, 11).unwrap(), "https://example.org/");
    assert_eq!(name(&data, 12).unwrap(), "https://example.org/ada");
    // Derived fonts keep the OFL.
    assert!(name(&data, 13)
        .unwrap()
        .starts_with("SIL OPEN FONT LICENSE"));
    assert_eq!(name(&data, 14).unwrap(), "https://openfontlicense.org/");
    let face = FontRef::new(&data).unwrap();
    let head = face.head().unwrap();
    assert_eq!(head.created().as_secs(), 1_798_848_000 + 2_082_844_800);
    assert_eq!(head.modified().as_secs(), 1_804_136_767 + 2_082_844_800);
    assert!((head.font_revision().to_f64() - 2.015).abs() < 1e-4);
    assert_eq!(face.os2().unwrap().ach_vend_id().to_be_bytes(), *b"EXa ");
    // Outlines are unaffected.
    let plain = build(&FontParams {
        family: "Ada Notes".into(),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(table(&data, b"glyf"), table(&plain, b"glyf"));
    assert_eq!(table(&data, b"GSUB"), table(&plain, b"GSUB"));
    // Created alone also sets modified; the unique ID prefix is explicit.
    let data = build(&FontParams {
        metadata: FontMetadata {
            created: Some(0),
            unique_id: Some("Ada:2027".into()),
            ..Default::default()
        },
        ..Default::default()
    })
    .unwrap();
    let head = FontRef::new(&data).unwrap().head().unwrap();
    assert_eq!(head.modified().as_secs(), 2_082_844_800);
    assert_eq!(name(&data, 3).unwrap(), "Ada:2027;InkConnectedRegular");
}

#[test]
fn replace_versus_append() {
    let mut params = FontParams::default();
    params.metadata.copyright = Some("Copyright (c) 2027 Ada Example".into());
    let appended = name(&build(&params).unwrap(), 0).unwrap();
    assert_eq!(
        appended,
        format!("{BASE_COPYRIGHT}; Copyright (c) 2027 Ada Example")
    );
    params.metadata.copyright_mode = CopyrightMode::Replace;
    params.metadata.license = Some("All rights reserved.".into());
    params.metadata.license_url = Some("https://example.org/license".into());
    let data = build(&params).unwrap();
    assert_eq!(name(&data, 0).unwrap(), "Copyright (c) 2027 Ada Example");
    assert_eq!(name(&data, 13).unwrap(), "All rights reserved.");
    assert_eq!(name(&data, 14).unwrap(), "https://example.org/license");
    // A replacement needs a notice; licence overrides need a replacement.
    params.metadata.copyright = None;
    assert!(build(&params).is_err());
    let mut params = FontParams::default();
    params.metadata.license_url = Some("https://example.org/license".into());
    assert!(build(&params).is_err());
}

#[test]
fn rejects_invalid_metadata() {
    let bad: [fn(&mut FontMetadata); 12] = [
        |m| m.designer = Some(" ".into()),
        |m| m.designer = Some("a\nb".into()),
        |m| m.copyright = Some("x".repeat(513)),
        |m| m.description = Some("bell\u{7}".into()),
        |m| m.designer_url = Some("ftp://example.org".into()),
        |m| m.vendor_url = Some("https://example.org/a b".into()),
        |m| m.vendor_id = Some("ABCDE".into()),
        |m| m.vendor_id = Some("A-B".into()),
        |m| m.vendor_id = Some("É".into()),
        |m| m.version = Some("1".into()),
        |m| m.version = Some("40000.0".into()),
        |m| m.created = Some(-3_000_000_000),
    ];
    for (i, edit) in bad.iter().enumerate() {
        let mut params = FontParams::default();
        edit(&mut params.metadata);
        assert!(build(&params).is_err(), "case {i}");
        assert!(
            FontParams::from_query(&params.to_query()).is_err(),
            "query {i}"
        );
    }
}

#[test]
fn metadata_round_trips_through_queries() {
    let mut params = FontParams::preset("ecole").unwrap();
    params.metadata = author();
    params.metadata.copyright_mode = CopyrightMode::Replace;
    params.metadata.license = Some("Licence & conditions ; voir le site".into());
    let query = params.to_query();
    assert!(query.contains("&designer=Ada%20Example"));
    assert!(query.contains("&modified=2027-03-04T05%3A06%3A07Z"));
    assert!(query.contains("&copyright_mode=replace"));
    assert_eq!(FontParams::from_query(&query).unwrap(), params);
    let from_link = FontParams::from_query(
        "v=1&preset=ecole&designer=Ada+Example&vendor_id=EXa&created=2027-01-02&created=",
    )
    .unwrap();
    assert_eq!(from_link.metadata.designer.as_deref(), Some("Ada Example"));
    assert_eq!(from_link.metadata.created, None);
    assert!(FontParams::from_query("v=1&created=yesterday").is_err());
    assert!(FontParams::from_query("v=1&copyright_mode=steal").is_err());
    let mut cli = FontParams::default();
    cli.set("vendor_id", "EXa").unwrap();
    cli.set("created", "1700000000").unwrap();
    assert_eq!(cli.metadata.created, Some(1_700_000_000));
}
