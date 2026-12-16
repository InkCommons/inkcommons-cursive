//! Experimental horizontal Latin shaping for trusted fonts with an ICgs table.
//! The font owns the geometry. InkCommons controls stroke order and dynamics.
use crate::handwriting::{dynamics, Pen};
use crate::letters::Point;
use crate::{CursiveOptions, FrenchHand, PenPoint, Writer};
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

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub ligatures: bool,
    pub defer_marks: bool,
    pub speed: f64,
    pub writer: Writer,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            ligatures: true,
            defer_marks: true,
            speed: 1.,
            writer: Writer::default(),
        }
    }
}

type Sample = (i16, i16);
struct Component {
    source: char,
    body: Vec<Sample>,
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

    fn component(&mut self) -> Result<Component, Error> {
        let source =
            char::from_u32(u32::from_be_bytes(self.bytes()?)).ok_or(Error::InvalidGestures)?;
        let n = self.count(1024)?;
        let m = self.count(4)?;
        if (source == ' ' && (n != 0 || m != 0)) || (source != ' ' && n < 2) {
            return Err(Error::InvalidGestures);
        }
        let body = (0..n).map(|_| self.sample()).collect::<Result<_, _>>()?;
        let marks = (0..m)
            .map(|_| Ok((self.sample()?, self.sample()?)))
            .collect::<Result<_, Error>>()?;
        Ok(Component {
            source,
            body,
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
        if u16::from_be_bytes(reader.bytes()?) != 1 {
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
                .map(|_| reader.component())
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
        let chars: Vec<_> = text.chars().collect();
        let mut buf = Buffer::new();
        for (i, c) in chars.iter().enumerate() {
            buf.push(*c as u32, i as u32);
        }
        buf.set_direction(Direction::LeftToRight);
        buf.guess_segment_properties();
        let liga = Feature::new(Tag::new(b"liga"), settings.ligatures as u32, ..);
        harfrust::shape(
            &ShaperFont::new(&self.font),
            &mut buf,
            ShapeOptions::new().features(&[liga]),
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
            // Reject reordering, missing glyphs, normalization and stale IDs.
            if g.cluster as usize != next || p.y_advance != 0 {
                return Err(unsupported);
            }
            let map = |(x, y): Sample| -> Point {
                (
                    (cursor + i64::from(p.x_offset) + i64::from(x)) as f64 / em,
                    -(f64::from(p.y_offset) + f64::from(y)) / em,
                )
            };
            for component in record {
                let index = next as u32;
                if chars.get(next) != Some(&component.source) {
                    return Err(unsupported);
                }
                next += 1;
                if component.source == ' ' {
                    pen.finish_marks(&mut pending);
                    exit = None;
                    continue;
                }
                let start = map(component.body[0]);
                if exit != Some(start) {
                    pen.push(start, index, false);
                }
                for &sample in &component.body[1..] {
                    let point = map(sample);
                    pen.push(point, index, true);
                    exit = Some(point);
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
        if next != chars.len() {
            return Err(Error::UnsupportedCluster(next as u32));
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
