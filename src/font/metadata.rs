//! Optional authorship and version records for generated fonts.
//!
//! Every field is optional. The default value reproduces the historical
//! output byte for byte.

/// The notice that always accompanies the base outlines unless replaced.
pub const BASE_COPYRIGHT: &str = "Copyright (c) 2026 Sébastien Celles";
const BASE_VENDOR: &str = "INKC";
const BASE_VERSION: &str = "1.000";
/// 2024-05-31T11:33:20Z, the historical fixed `head` timestamp (Unix seconds).
pub const BASE_TIMESTAMP: i64 = 3_800_000_000 - EPOCH_1904;
/// Seconds between 1904-01-01 (OpenType epoch) and 1970-01-01.
const EPOCH_1904: i64 = 2_082_844_800;
/// Largest accepted date, 9999-12-31T23:59:59Z.
const MAX_TIMESTAMP: i64 = 253_402_300_799;

/// How a provided copyright notice combines with the base notice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CopyrightMode {
    /// Keep the base notice and add the provided one: `"<base>; <notice>"`.
    /// Required for fonts derived from the InkCommons outlines (OFL 1.1 §2).
    #[default]
    Append,
    /// Use only the provided notice. Reserved for the copyright holder of the
    /// base design, or for fonts built entirely from the caller's own outlines.
    Replace,
}

/// Authorship, vendor, version, licence and date records of the font.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FontMetadata {
    /// Extra copyright notice, name ID 0. See [`CopyrightMode`].
    pub copyright: Option<String>,
    pub copyright_mode: CopyrightMode,
    /// Name ID 9.
    pub designer: Option<String>,
    /// Name ID 12, an http(s) URL.
    pub designer_url: Option<String>,
    /// Name ID 8.
    pub manufacturer: Option<String>,
    /// Name ID 11, an http(s) URL.
    pub vendor_url: Option<String>,
    /// OS/2 achVendID, 1–4 ASCII letters or digits, padded with spaces.
    pub vendor_id: Option<String>,
    /// Numeric `major.minor` revision such as `1.002`: `head.fontRevision`
    /// and name ID 5 `Version 1.002`.
    pub version: Option<String>,
    /// Free text appended to name ID 5: `Version 1.002; <label>`.
    pub version_label: Option<String>,
    /// Name ID 10.
    pub description: Option<String>,
    /// Name ID 13 override. Requires [`CopyrightMode::Replace`].
    pub license: Option<String>,
    /// Name ID 14 override. Requires [`CopyrightMode::Replace`].
    pub license_url: Option<String>,
    /// Name ID 3 prefix before `;<PostScript name>`. Defaults to
    /// `<version>;<vendor id>`.
    pub unique_id: Option<String>,
    /// `head.created` in Unix seconds.
    pub created: Option<i64>,
    /// `head.modified` in Unix seconds. Defaults to `created`.
    pub modified: Option<i64>,
}

/// Single-line text: printable, no line breaks.
fn line(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.chars().count() <= max && !value.chars().any(char::is_control)
}

/// Paragraph text: printable plus line breaks and tabs.
fn text(value: &str, max: usize) -> bool {
    !value.trim().is_empty()
        && value.chars().count() <= max
        && !value
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
}

fn url(value: &str) -> bool {
    line(value, 512)
        && (value.starts_with("https://") || value.starts_with("http://"))
        && !value.chars().any(char::is_whitespace)
}

/// `major.minor` with 1–5 major digits up to 32767 and 1–5 minor digits.
fn version(value: &str) -> Option<f64> {
    let (major, minor) = value.split_once('.')?;
    let digits = |s: &str, n| (1..=n).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(major, 5) || !digits(minor, 5) {
        return None;
    }
    let number: f64 = value.parse().ok()?;
    (number < 32768.).then_some(number)
}

impl FontMetadata {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    pub(super) fn validate(&self) -> Result<(), &'static str> {
        let check = |value: &Option<String>, ok: fn(&str) -> bool, err| match value {
            Some(v) if !ok(v) => Err(err),
            _ => Ok(()),
        };
        check(
            &self.copyright,
            |v| line(v, 512),
            "Copyright: use 1–512 printable characters on one line",
        )?;
        check(
            &self.designer,
            |v| line(v, 128),
            "Designer: use 1–128 printable characters",
        )?;
        check(
            &self.manufacturer,
            |v| line(v, 128),
            "Manufacturer: use 1–128 printable characters",
        )?;
        check(
            &self.version_label,
            |v| line(v, 128),
            "Version label: use 1–128 printable characters",
        )?;
        check(
            &self.unique_id,
            |v| line(v, 128),
            "Unique ID: use 1–128 printable characters",
        )?;
        check(
            &self.description,
            |v| text(v, 2048),
            "Description: use 1–2048 printable characters",
        )?;
        check(
            &self.license,
            |v| text(v, 16384),
            "License: use 1–16384 printable characters",
        )?;
        for value in [&self.designer_url, &self.vendor_url, &self.license_url] {
            check(
                value,
                url,
                "URLs must start with https:// or http:// and contain no spaces",
            )?;
        }
        check(
            &self.vendor_id,
            |v| (1..=4).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric()),
            "Vendor ID: use 1–4 ASCII letters or digits",
        )?;
        check(
            &self.version,
            |v| version(v).is_some(),
            "Version: use major.minor digits, such as 1.002",
        )?;
        for date in [self.created, self.modified].into_iter().flatten() {
            if !(-EPOCH_1904..=MAX_TIMESTAMP).contains(&date) {
                return Err("Dates must fall between 1904 and 9999");
            }
        }
        if self.copyright_mode == CopyrightMode::Replace && self.copyright.is_none() {
            return Err("Replacing the copyright notice requires a notice");
        }
        if (self.license.is_some() || self.license_url.is_some())
            && self.copyright_mode != CopyrightMode::Replace
        {
            return Err("License overrides require copyright_mode=replace");
        }
        Ok(())
    }

    /// Name ID 0.
    pub fn copyright_notice(&self) -> String {
        match (&self.copyright, self.copyright_mode) {
            (None, _) => BASE_COPYRIGHT.into(),
            (Some(own), CopyrightMode::Append) => format!("{BASE_COPYRIGHT}; {own}"),
            (Some(own), CopyrightMode::Replace) => own.clone(),
        }
    }

    pub(super) fn version_text(&self) -> &str {
        self.version.as_deref().unwrap_or(BASE_VERSION)
    }

    /// `head.fontRevision`.
    pub(super) fn revision(&self) -> f64 {
        self.version.as_deref().and_then(version).unwrap_or(1.)
    }

    pub(super) fn vendor_tag(&self) -> [u8; 4] {
        let mut tag = *b"    ";
        let id = self.vendor_id.as_deref().unwrap_or(BASE_VENDOR);
        tag[..id.len()].copy_from_slice(id.as_bytes());
        tag
    }

    /// `head` created and modified, in seconds since 1904-01-01.
    pub(super) fn timestamps(&self) -> (i64, i64) {
        let created = self.created.unwrap_or(BASE_TIMESTAMP);
        let modified = self.modified.or(self.created).unwrap_or(BASE_TIMESTAMP);
        (created + EPOCH_1904, modified + EPOCH_1904)
    }

    /// Name records owned by the metadata, sorted by name ID. `ps` is the
    /// PostScript name (ID 6), which keeps its own derivation rules.
    pub(super) fn records(&self, ps: &str) -> Vec<(u16, String)> {
        let unique = match &self.unique_id {
            Some(prefix) => format!("{prefix};{ps}"),
            None => format!(
                "{};{};{ps}",
                self.version_text(),
                self.vendor_id.as_deref().unwrap_or(BASE_VENDOR)
            ),
        };
        let mut version = format!("Version {}", self.version_text());
        if let Some(label) = &self.version_label {
            version.push_str("; ");
            version.push_str(label);
        }
        let mut records = vec![(0, self.copyright_notice()), (3, unique), (5, version)];
        let optional = [
            (8, &self.manufacturer),
            (9, &self.designer),
            (10, &self.description),
            (11, &self.vendor_url),
            (12, &self.designer_url),
        ];
        records.extend(
            optional
                .into_iter()
                .filter_map(|(id, v)| Some((id, v.clone()?))),
        );
        records.push((
            13,
            self.license
                .clone()
                .unwrap_or_else(|| include_str!("OFL.txt").into()),
        ));
        records.push((
            14,
            self.license_url
                .clone()
                .unwrap_or_else(|| "https://openfontlicense.org/".into()),
        ));
        records
    }
}

/// Parse Unix seconds, `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS]Z` (UTC).
pub fn parse_date(value: &str) -> Result<i64, &'static str> {
    const ERR: &str = "Dates use Unix seconds, YYYY-MM-DD or YYYY-MM-DDTHH:MM:SSZ";
    if let Ok(seconds) = value.parse::<i64>() {
        return Ok(seconds);
    }
    let (date, time) = match value.split_once('T') {
        Some((d, t)) => (d, Some(t.strip_suffix('Z').ok_or(ERR)?)),
        None => (value, None),
    };
    let num = |s: &str, n: usize| {
        (s.len() == n && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse::<i64>().unwrap())
            .ok_or(ERR)
    };
    let mut parts = date.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(ERR);
    };
    let (y, m, d) = (num(y, 4)?, num(m, 2)?, num(d, 2)?);
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days_in = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if !(1..=12).contains(&m) || !(1..=days_in[m as usize - 1]).contains(&d) {
        return Err(ERR);
    }
    let mut seconds = 0;
    if let Some(time) = time {
        let fields: Vec<_> = time.split(':').collect();
        if !(2..=3).contains(&fields.len()) {
            return Err(ERR);
        }
        let (h, min) = (num(fields[0], 2)?, num(fields[1], 2)?);
        let s = fields.get(2).map_or(Ok(0), |s| num(s, 2))?;
        if h > 23 || min > 59 || s > 59 {
            return Err(ERR);
        }
        seconds = h * 3600 + min * 60 + s;
    }
    Ok(days_from_civil(y, m, d) * 86400 + seconds)
}

/// Format Unix seconds as `YYYY-MM-DD`, or `YYYY-MM-DDTHH:MM:SSZ` when not midnight.
pub fn format_date(seconds: i64) -> String {
    let (days, rest) = (seconds.div_euclid(86400), seconds.rem_euclid(86400));
    let (y, m, d) = civil_from_days(days);
    if rest == 0 {
        format!("{y:04}-{m:02}-{d:02}")
    } else {
        let (h, min, s) = (rest / 3600, rest / 60 % 60, rest % 60);
        format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{s:02}Z")
    }
}

// Howard Hinnant's civil calendar algorithms, proleptic Gregorian.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[test]
fn dates_round_trip() {
    assert_eq!(parse_date("1970-01-01"), Ok(0));
    assert_eq!(parse_date("2024-05-31T11:33:20Z"), Ok(BASE_TIMESTAMP));
    assert_eq!(format_date(BASE_TIMESTAMP), "2024-05-31T11:33:20Z");
    assert_eq!(parse_date("1904-01-01"), Ok(-EPOCH_1904));
    assert_eq!(parse_date("9999-12-31T23:59:59Z"), Ok(MAX_TIMESTAMP));
    for s in [
        0,
        1,
        -1,
        951_782_400,
        1_766_102_400,
        MAX_TIMESTAMP,
        -EPOCH_1904,
    ] {
        assert_eq!(parse_date(&format_date(s)), Ok(s));
    }
    for bad in [
        "2026-02-29",
        "2026-13-01",
        "2026-1-01",
        "2026-01-01T24:00Z",
        "2026-01-01T10:00",
        "x",
    ] {
        assert!(parse_date(bad).is_err(), "{bad}");
    }
    assert_eq!(parse_date("2024-02-29"), Ok(1_709_164_800));
}
