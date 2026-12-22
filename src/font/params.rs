use super::metadata::{format_date, parse_date, CopyrightMode, FontMetadata};
use crate::{
    CursiveOptions, EForm, FrenchHand, LeadIn, PressureContrast, RForm, SForm, SchoolFeatures,
    SchoolProportions, ZForm,
};

pub const PRESETS: &[&str] = &[
    "connected",
    "everyday",
    "anglaise",
    "ronde",
    "manuscript",
    "ecole",
    "ecole-lined",
    "ecole-compact",
    "ecole-block",
    "ecole-block-compact",
    "anglaise-1900",
    "traditionnelle",
    "eduscol-2013-a",
    "eduscol-2013-b",
    "marelle",
    "seyes",
    "ecriture-a",
    "ecriture-b",
    "light",
    "bold",
    "compact",
    "wide",
];

/// Capital forms used by the installed font, without selecting a stylistic set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capitals {
    Plain,
    Ornate,
    /// Use plain capitals after an alphanumeric character via OpenType calt.
    Word,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FontParams {
    pub hand: FrenchHand,
    pub school: SchoolFeatures,
    pub school_forms: bool,
    pub pen: CursiveOptions,
    /// Full stroke width at medium pressure, in em.
    pub weight: f64,
    pub nib_angle: f64,
    pub contrast: f64,
    pub letter_width: f64,
    pub join_height: f64,
    pub seed: u32,
    pub x_height: f64,
    pub ascender: f64,
    pub descender: f64,
    pub letter_spacing: f64,
    pub ligatures: bool,
    pub capitals: Capitals,
    /// Allow ornate outlines, including the optional ss01 set.
    pub ornate: bool,
    pub alternates: bool,
    pub kerning: bool,
    pub gestures: bool,
    pub family: String,
    pub style: String,
    /// Optional author, vendor, version, licence and date records.
    pub metadata: FontMetadata,
}

impl Default for FontParams {
    fn default() -> Self {
        Self::preset("connected").unwrap()
    }
}

impl FontParams {
    pub fn preset(name: &str) -> Result<Self, &'static str> {
        let lined = match name {
            "ecole-lined" => Some(SchoolFeatures::lined(false, false)),
            "ecole-compact" => Some(SchoolFeatures::lined(true, false)),
            "ecole-block" => Some(SchoolFeatures::lined(false, true)),
            "ecole-block-compact" => Some(SchoolFeatures::lined(true, true)),
            _ => None,
        };
        let hand = match name {
            _ if lined.is_some() => FrenchHand::Ecole,
            "marelle" => FrenchHand::Ecole,
            "seyes" => FrenchHand::Traditionnelle,
            "ecriture-a" => FrenchHand::Eduscol2013A,
            "ecriture-b" => FrenchHand::Eduscol2013B,
            "light" | "bold" | "compact" | "wide" => FrenchHand::Connected,
            _ => FrenchHand::from_name(name).ok_or("Unknown preset")?,
        };
        let pen = hand.pen();
        let school = lined.or_else(|| hand.school_features());
        let title = name
            .split('-')
            .map(|s| s[..1].to_uppercase() + &s[1..])
            .collect::<Vec<_>>()
            .join(" ");
        Ok(Self {
            hand,
            school_forms: school.is_some(),
            school: school.unwrap_or(SchoolFeatures {
                slant: pen.slant,
                lift_before_rounds: false,
                ..Default::default()
            }),
            pen,
            weight: match name {
                "light" => 0.018,
                "bold" => 0.054,
                "ronde" => 0.045,
                "anglaise" | "anglaise-1900" => 0.038,
                _ => 0.031,
            },
            nib_angle: 0.,
            contrast: 0.9,
            letter_width: match name {
                "compact" => 0.8,
                "wide" => 1.24,
                _ => 1.,
            },
            join_height: 0.84,
            seed: 1,
            x_height: 0.36,
            ascender: 1.17,
            descender: 0.76,
            letter_spacing: 0.,
            ligatures: true,
            capitals: if school.is_some_and(|s| s.print_capitals) {
                Capitals::Plain
            } else {
                Capitals::Ornate
            },
            ornate: true,
            alternates: true,
            kerning: true,
            gestures: false,
            family: format!("Ink {title}"),
            style: "Regular".into(),
            metadata: FontMetadata::default(),
        })
    }

    pub(super) fn validate(&self) -> Result<(), &'static str> {
        if !self.pen.valid()
            || self.school.proportions.is_some_and(|p| !p.valid())
            || !(-180.0..=180.).contains(&self.nib_angle)
            || !(0.008..=0.09).contains(&self.weight)
            || !(0.0..=1.).contains(&self.contrast)
            || !(0.6..=1.5).contains(&self.letter_width)
            || !(0.4..=1.).contains(&self.join_height)
            || !(0.22..=0.52).contains(&self.x_height)
            || !(0.6..=2.6).contains(&self.ascender)
            || !(0.2..=2.2).contains(&self.descender)
            || !(-0.04..=0.3).contains(&self.letter_spacing)
        {
            return Err("Invalid pen, proportions or metrics");
        }
        for name in [&self.family, &self.style] {
            if name.trim().is_empty()
                || name.chars().count() > 48
                || name.chars().any(char::is_control)
            {
                return Err("Use 1–48 printable characters for each name");
            }
        }
        self.metadata.validate()
    }

    /// Apply one decoded option, also used by the command line.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), &'static str> {
        if let Some(field) = self.metadata.field(key) {
            return field.read(value);
        }
        let mut found = false;
        self.fields(|k, field| {
            if key == k {
                field.read(value)?;
                found = true;
            }
            Ok(())
        })?;
        if found {
            Ok(())
        } else {
            Err("Unknown font parameter")
        }
    }

    /// Version 1 accepts a preset followed by any number of overrides.
    pub fn from_query(query: &str) -> Result<Self, &'static str> {
        let mut fields = query.split('&');
        if fields.next() != Some("v=1") {
            return Err("Unknown settings version");
        }
        let mut params = Self::default();
        for field in fields {
            let (key, value) = field.split_once('=').ok_or("Expected key=value")?;
            let value = decode(value)?;
            if key == "preset" {
                params = Self::preset(&value)?;
            } else {
                params.set(key, &value)?;
            }
        }
        params.validate()?;
        Ok(params)
    }

    pub fn to_query(&self) -> String {
        use std::fmt::Write;
        let mut query = String::from("v=1");
        self.clone()
            .fields(|key, field| {
                write!(query, "&{key}=").unwrap();
                encode(&mut query, &field.show());
                Ok(())
            })
            .unwrap();
        // Metadata keys appear only when set, so default links stay unchanged.
        let (mut meta, mut base) = (self.metadata.clone(), FontMetadata::default());
        for key in METADATA_KEYS {
            let value = meta.field(key).unwrap().show();
            if value != base.field(key).unwrap().show() {
                write!(query, "&{key}=").unwrap();
                encode(&mut query, &value);
            }
        }
        query
    }

    // One schema for both the browser's preset values and CLI overrides.
    fn fields(
        &mut self,
        mut visit: impl FnMut(&str, &mut dyn Field) -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        macro_rules! fields {
            ($obj:ident: $($name:ident),+) => {
                $(visit(stringify!($name), &mut $obj.$name)?;)+
            };
        }
        fields!(self: hand, school_forms, weight, nib_angle, contrast, letter_width, join_height, seed);
        fields!(self: x_height, ascender, descender, letter_spacing);
        fields!(self: ligatures, capitals, ornate, alternates, kerning, gestures, family, style);
        let pen = &mut self.pen;
        fields!(pen: width, slant, variation, speed, word_spacing, pressure_min, pressure_max);
        let school = &mut self.school;
        school.slant = pen.slant;
        fields!(school: lead_in, mid_height_joins, eyelets, upper_loops, broken_upper_loops, lower_loops, lower_hook);
        fields!(school: e_form, r_form, s_form, z_form);
        fields!(school: lift_before_rounds, marks_after_word, join_capitals, print_capitals);
        visit("pressure_model", &mut school.contrast)?;
        visit(
            "no_lead_in_before",
            &mut Letters(&mut school.no_lead_in_before),
        )?;
        visit("no_join_after", &mut Letters(&mut school.no_join_after))?;
        let mut ruling = school.proportions.is_some();
        visit("ruling", &mut ruling)?;
        let mut dims = school.proportions.unwrap_or(SchoolProportions {
            upper_height: 3.,
            lower_depth: 2.,
            t_height: 2.,
            d_height: 2.,
        });
        fields!(dims: upper_height, lower_depth, t_height, d_height);
        school.proportions = ruling.then_some(dims);
        Ok(())
    }
}

/// Optional metadata keys, in URL order. Empty values clear a field.
pub const METADATA_KEYS: &[&str] = &[
    "copyright",
    "copyright_mode",
    "designer",
    "designer_url",
    "manufacturer",
    "vendor_url",
    "vendor_id",
    "version",
    "version_label",
    "description",
    "license",
    "license_url",
    "unique_id",
    "created",
    "modified",
];

impl FontMetadata {
    fn field(&mut self, key: &str) -> Option<&mut dyn Field> {
        Some(match key {
            "copyright" => &mut self.copyright,
            "copyright_mode" => &mut self.copyright_mode,
            "designer" => &mut self.designer,
            "designer_url" => &mut self.designer_url,
            "manufacturer" => &mut self.manufacturer,
            "vendor_url" => &mut self.vendor_url,
            "vendor_id" => &mut self.vendor_id,
            "version" => &mut self.version,
            "version_label" => &mut self.version_label,
            "description" => &mut self.description,
            "license" => &mut self.license,
            "license_url" => &mut self.license_url,
            "unique_id" => &mut self.unique_id,
            "created" => &mut self.created,
            "modified" => &mut self.modified,
            _ => return None,
        })
    }
}

fn encode(query: &mut String, value: &str) {
    use std::fmt::Write;
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._".contains(&byte) {
            query.push(byte as char)
        } else {
            write!(query, "%{byte:02X}").unwrap()
        }
    }
}

fn decode(s: &str) -> Result<String, &'static str> {
    let mut bytes = s.bytes();
    let mut out = Vec::new();
    while let Some(b) = bytes.next() {
        out.push(match b {
            b'+' => b' ',
            b'%' => {
                let mut digit = || {
                    bytes
                        .next()
                        .and_then(|b| (b as char).to_digit(16))
                        .ok_or("Bad URL escape")
                };
                (digit()? * 16 + digit()?) as u8
            }
            _ => b,
        })
    }
    String::from_utf8(out).map_err(|_| "Invalid UTF-8")
}

trait Field {
    fn read(&mut self, s: &str) -> Result<(), &'static str>;
    fn show(&self) -> String;
}
macro_rules! scalar { ($($ty:ty),+) => {$(
    impl Field for $ty {
        fn read(&mut self,s:&str)->Result<(), &'static str>{ *self=s.parse().map_err(|_|"Invalid value")?; Ok(()) }
        fn show(&self)->String { self.to_string() }
    }
)+}; }
scalar!(bool, u32, f64, String);
impl Field for FrenchHand {
    fn read(&mut self, s: &str) -> Result<(), &'static str> {
        *self = Self::from_name(s).ok_or("Invalid hand")?;
        Ok(())
    }
    fn show(&self) -> String {
        self.name().into()
    }
}
impl Field for Option<String> {
    fn read(&mut self, s: &str) -> Result<(), &'static str> {
        *self = (!s.is_empty()).then(|| s.to_owned());
        Ok(())
    }
    fn show(&self) -> String {
        self.clone().unwrap_or_default()
    }
}
impl Field for Option<i64> {
    fn read(&mut self, s: &str) -> Result<(), &'static str> {
        *self = if s.is_empty() {
            None
        } else {
            Some(parse_date(s)?)
        };
        Ok(())
    }
    fn show(&self) -> String {
        self.map(format_date).unwrap_or_default()
    }
}
struct Letters<'a>(&'a mut &'static str);
impl Field for Letters<'_> {
    fn read(&mut self, s: &str) -> Result<(), &'static str> {
        *self.0 = ["", "acdg", "acdgoxqœæ", "fgjy", "gjy", "j", "q", "fgjqy"]
            .into_iter()
            .find(|&v| v == s)
            .ok_or("Unknown letter group")?;
        Ok(())
    }
    fn show(&self) -> String {
        self.0.to_string()
    }
}
macro_rules! choices { ($ty:ty: $($v:ident => $s:literal),+) => {
    impl Field for $ty {
        fn read(&mut self,s:&str)->Result<(), &'static str>{ *self=match s {$($s=>Self::$v,)+ _=>return Err("Invalid choice")};Ok(()) }
        fn show(&self)->String{match self {$(Self::$v=>$s,)+}.into()}
    }
}; }
choices!(Capitals: Plain=>"plain",Ornate=>"ornate",Word=>"word");
choices!(LeadIn: Baseline=>"baseline",MidHeight=>"mid",None=>"none",Ecole=>"ecole");
choices!(EForm: Looped=>"looped",Broken=>"broken");
choices!(RForm: Cursive=>"cursive",Script=>"script");
choices!(SForm: Closed=>"closed",DropFinalExit=>"drop",Open=>"open",Script=>"script");
choices!(ZForm: Looped=>"looped",Script=>"script");
choices!(CopyrightMode: Append=>"append",Replace=>"replace");
choices!(PressureContrast: Monoline=>"monoline",Light=>"light",Pointed=>"pointed");

#[test]
fn settings_round_trip() {
    for name in PRESETS {
        let mut params = FontParams::preset(name).unwrap();
        params.family = "École + & ?".into();
        assert_eq!(FontParams::from_query(&params.to_query()).unwrap(), params);
    }
    for bad in [
        "v=2",
        "v=1&width=NaN",
        "v=1&style=%",
        "v=1&hand=z",
        "v=1&family=",
    ] {
        assert!(FontParams::from_query(bad).is_err());
    }
}
