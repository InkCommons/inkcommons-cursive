//! Experimental horizontal Latin shaping for trusted fonts with an ICgs table.
//! The font owns the geometry. InkCommons controls stroke order and dynamics.
use crate::handwriting::{dynamics, Pen};
use crate::letters::{self, Point};
use crate::{CapitalContext, CursiveOptions, FrenchHand, OrnateCapitals, PenPoint, Writer};
use harfrust::{Buffer, Direction, Feature, Font, ShapeOptions, ShaperFont, Tag};
use read_fonts::{FontRef, TableProvider};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidFont,
    MissingGestures,
    InvalidGestures,
    UnsupportedVersion,
    InvalidInput,
    Shaping,
    UnsupportedCluster(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub glyph: u32,
    /// Unicode scalar index, including for non-ASCII text.
    pub cluster: u32,
    /// Horizontal advance and placement offsets in font units.
    pub advance: i32,
    pub offset: (i32, i32),
}

pub struct Run {
    pub glyphs: Vec<Placement>,
    pub points: Vec<PenPoint>,
}

/// The study font supplies two alternate sets for its lowercase letters.
/// The mixed mode uses only the prefix, so appending text keeps prior choices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LetterForms {
    #[default]
    Regular,
    Compact,
    Open,
    Mixed {
        seed: u32,
    },
}

impl LetterForms {
    fn choose(self, position: usize, ch: char, previous: Option<(char, u32)>) -> u32 {
        match self {
            Self::Regular => 0,
            Self::Compact => 1,
            Self::Open => 2,
            Self::Mixed { seed } => {
                // Use a composed character index, independent of byte length,
                // variation in glyph count and the timing of secondary strokes.
                let mut x = (position as u32).wrapping_mul(0x9e3779b9);
                if previous.is_some() {
                    x = x.wrapping_add(seed);
                }
                x = (x ^ (x >> 16)).wrapping_mul(0x85ebca6b);
                x = (x ^ (x >> 13)).wrapping_mul(0xc2b2ae35);
                x ^= x >> 16;
                if let Some((last, choice)) = previous {
                    if last == 'l' && ch == 'i' {
                        return choice;
                    }
                    if letters::base(last) == letters::base(ch) {
                        return (choice + 1 + (x & 1)) % 3;
                    }
                    x % 3
                } else {
                    // Cycle the first lowercase form so even a one-letter
                    // sample visibly changes when advancing to the next seed.
                    (x % 3 + seed % 3) % 3
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub ligatures: bool,
    pub letter_forms: LetterForms,
    pub ornate_capitals: OrnateCapitals,
    pub defer_marks: bool,
    pub speed: f64,
    pub writer: Writer,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ligatures: true,
            letter_forms: LetterForms::Regular,
            ornate_capitals: OrnateCapitals::Sentence,
            defer_marks: true,
            speed: 1.,
            writer: Writer::default(),
        }
    }
}

type Sample = (i16, i16);
struct Component {
    source: char,
    strokes: Vec<Vec<Sample>>,
    marks: Vec<(Sample, Sample)>,
}

struct Reader<'a>(&'a [u8], i32);

impl Reader<'_> {
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], Error> {
        let (bytes, rest) = self.0.split_first_chunk().ok_or(Error::InvalidGestures)?;
        self.0 = rest;
        Ok(*bytes)
    }

    fn count(&mut self, max: u16) -> Result<u16, Error> {
        let n = u16::from_be_bytes(self.bytes()?);
        if n > max {
            return Err(Error::InvalidGestures);
        }
        Ok(n)
    }

    fn sample(&mut self) -> Result<Sample, Error> {
        let x = i16::from_be_bytes(self.bytes()?);
        let y = i16::from_be_bytes(self.bytes()?);
        // Keep the distance-based mark sampler bounded even with a small em.
        if i32::from(x).abs().max(i32::from(y).abs()) > self.1 {
            return Err(Error::InvalidGestures);
        }
        Ok((x, y))
    }

    fn component(&mut self, version: u16) -> Result<Component, Error> {
        let source =
            char::from_u32(u32::from_be_bytes(self.bytes()?)).ok_or(Error::InvalidGestures)?;
        let n = self.count(1024)?;
        let m = self.count(4)?;
        let blank = matches!(source, ' ' | '\u{a0}' | '\u{2009}' | '\u{202f}');
        if (blank && (n != 0 || m != 0)) || (!blank && n < 2) {
            return Err(Error::InvalidGestures);
        }
        let mut strokes = Vec::new();
        if !blank {
            strokes.push(
                (0..n)
                    .map(|_| self.sample())
                    .collect::<Result<Vec<_>, _>>()?,
            );
        }
        let marks = (0..m)
            .map(|_| Ok((self.sample()?, self.sample()?)))
            .collect::<Result<_, Error>>()?;
        if version == 2 {
            let mut remaining = 1024 - n;
            for _ in 0..self.count(if blank { 0 } else { 7 })? {
                let size = self.count(remaining)?;
                if size < 2 {
                    return Err(Error::InvalidGestures);
                }
                remaining -= size;
                strokes.push((0..size).map(|_| self.sample()).collect::<Result<_, _>>()?);
            }
        }
        Ok(Component {
            source,
            strokes,
            marks,
        })
    }
}

/// A parsed font can be reused across text and timing changes.
pub struct GestureFont {
    font: Font,
    records: BTreeMap<u32, Vec<Component>>,
}

impl GestureFont {
    pub fn new(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > 4 * 1024 * 1024 {
            return Err(Error::InvalidFont);
        }
        let sfnt = FontRef::new(bytes).map_err(|_| Error::InvalidFont)?;
        let data = sfnt
            .table_data(Tag::new(b"ICgs"))
            .ok_or(Error::MissingGestures)?;
        let font = Font::new(bytes.to_vec(), 0).ok_or(Error::InvalidFont)?;
        if !(16..=16384).contains(&font.units_per_em()) {
            return Err(Error::InvalidFont);
        }
        let glyph_count = sfnt.maxp().map_err(|_| Error::InvalidFont)?.num_glyphs();
        let mut reader = Reader(data.as_bytes(), i32::from(font.units_per_em()) * 2);
        let version = u16::from_be_bytes(reader.bytes()?);
        if !matches!(version, 1 | 2) {
            return Err(Error::UnsupportedVersion);
        }
        let mut records = BTreeMap::new();
        for _ in 0..reader.count(512)? {
            let id = u16::from_be_bytes(reader.bytes()?) as u32;
            let len = reader.count(8)?;
            if id == 0 || id >= u32::from(glyph_count) || len == 0 || records.contains_key(&id) {
                return Err(Error::InvalidGestures);
            }
            let components = (0..len)
                .map(|_| reader.component(version))
                .collect::<Result<_, _>>()?;
            records.insert(id, components);
        }
        if !reader.0.is_empty() || records.is_empty() {
            return Err(Error::InvalidGestures);
        }
        Ok(Self { font, records })
    }

    pub fn layout(&self, text: &str, settings: Settings) -> Result<Run, Error> {
        let options = CursiveOptions {
            speed: settings.speed,
            slant: 0.,
            ..Default::default()
        };
        if !options.valid()
            || !settings.writer.valid()
            || text.chars().take(129).count() > 128
            || text.trim().is_empty()
        {
            return Err(Error::InvalidInput);
        }
        // Compose French accents without losing the source scalar indices.
        let mut input = text.chars().enumerate().peekable();
        let mut chars = Vec::new();
        let mut buf = Buffer::new();
        let mut context = CapitalContext::Sentence;
        let mut previous = None;
        let mut features = vec![Feature::new(
            Tag::new(b"liga"),
            settings.ligatures as u32,
            ..,
        )];
        while let Some((i, mut ch)) = input.next() {
            if let Some(composed) = input
                .peek()
                .and_then(|&(_, mark)| letters::compose(ch, mark))
            {
                input.next();
                ch = composed;
            }
            let index = i as u32;
            let tag = if ch.is_lowercase() {
                let choice = settings.letter_forms.choose(chars.len(), ch, previous);
                previous = Some((ch, choice));
                match choice {
                    1 => Some(b"ss02"),
                    2 => Some(b"ss03"),
                    _ => None,
                }
            } else {
                previous = None;
                (ch.is_uppercase() && settings.ornate_capitals.applies(context)).then_some(b"ss01")
            };
            if let Some(tag) = tag {
                features.push(Feature {
                    tag: Tag::new(tag),
                    value: 1,
                    start: index,
                    end: index + 1,
                });
            }
            context = context.after(ch);
            chars.push((index, ch));
            buf.push(ch as u32, index);
        }
        buf.set_direction(Direction::LeftToRight);
        buf.guess_segment_properties();
        harfrust::shape(
            &ShaperFont::new(&self.font),
            &mut buf,
            ShapeOptions::new().features(&features),
        )
        .map_err(|_| Error::Shaping)?;
        let mut glyphs = Vec::new();
        let mut pen = Pen::default();
        let mut cursor = 0i64;
        let mut next = 0usize;
        let mut pending = Vec::new();
        let mut exit = None;
        let em = f64::from(self.font.units_per_em());
        for (g, p) in buf.glyph_infos().iter().zip(buf.glyph_positions()) {
            let unsupported = Error::UnsupportedCluster(g.cluster);
            let record = self.records.get(&g.glyph_id).ok_or(unsupported)?;
            // This profile requires contiguous, non-overlapping scalar ranges.
            // Reject reordering, missing glyphs and stale IDs.
            if chars.get(next).map(|c| c.0) != Some(g.cluster) || p.y_advance != 0 {
                return Err(unsupported);
            }
            let map = |(x, y): Sample| -> Point {
                (
                    (cursor + i64::from(p.x_offset) + i64::from(x)) as f64 / em,
                    -(f64::from(p.y_offset) + f64::from(y)) / em,
                )
            };
            for component in record {
                let &(index, ch) = chars.get(next).ok_or(unsupported)?;
                if ch != component.source {
                    return Err(unsupported);
                }
                next += 1;
                // Complete the previous word before drawing punctuation or
                // starting a detached capital. Extra body strokes stay local.
                if !ch.is_lowercase() {
                    pen.finish_marks(&mut pending);
                    exit = None;
                }
                for (i, stroke) in component.strokes.iter().enumerate() {
                    let start = map(stroke[0]);
                    if i != 0 || exit != Some(start) {
                        pen.push(start, index, false);
                    }
                    for &sample in &stroke[1..] {
                        let point = map(sample);
                        pen.push(point, index, true);
                        exit = Some(point);
                    }
                }
                for &(a, b) in &component.marks {
                    let (a, b) = if component.source == 't' && settings.writer.reverse_t() {
                        (b, a)
                    } else {
                        (a, b)
                    };
                    pending.push((index, map(a), map(b)));
                }
                if !settings.defer_marks && !pending.is_empty() {
                    pen.finish_marks(&mut pending);
                    exit = None;
                }
            }
            glyphs.push(Placement {
                glyph: g.glyph_id,
                cluster: g.cluster,
                advance: p.x_advance,
                offset: (p.x_offset, p.y_offset),
            });
            cursor += i64::from(p.x_advance);
        }
        if let Some(&(index, _)) = chars.get(next) {
            return Err(Error::UnsupportedCluster(index));
        }
        pen.finish_marks(&mut pending);
        dynamics(
            &mut pen.points,
            &options,
            FrenchHand::Connected,
            settings.writer,
        );
        Ok(Run {
            glyphs,
            points: pen.points,
        })
    }
}
