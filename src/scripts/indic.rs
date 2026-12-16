//! Brahmic syllables. A syllable is a cluster of consonants joined by a
//! virama, an optional dependent vowel sign and optional marks. Bodies are
//! written left to right, then the headline of the word, then the signs and
//! marks above it. All coordinates are local: the headline is y=0 and the
//! baseline is y=13. Paths of signs are relative to the anchor of the base.
mod beng;
mod deva;
mod taml;

use super::{strokes::draw, Unit};
use crate::{handwriting::Pen, letters::Cubic, Gesture, LayoutError};

const SCALE: f64 = 0.05;
const GAP: f64 = 0.7;
const ZWNJ: char = '\u{200c}';
const ZWJ: char = '\u{200d}';

/// Body of an independent letter. `stem` is the x of the vertical
/// stroke when the letter has one. Half forms drop a rightmost stem.
#[derive(Clone, Copy)]
pub(super) struct Glyph {
    pub w: f64,
    pub stem: Option<f64>,
    pub body: &'static str,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Place {
    /// Own slot before the cluster, written first.
    Pre,
    /// Stem before the cluster with a curl reaching over it.
    PreCurl,
    /// Own slot after the cluster. Its stem becomes the new anchor.
    Post,
    /// Stem after the cluster with a curl reaching back over it.
    PostCurl,
    /// Relative to the anchor, written with the body.
    Below,
    /// Relative to the anchor, written after the headline.
    Above,
    /// Relative to the horizontal centre of the last base.
    BelowCentre,
    AboveCentre,
}

/// One drawn part of a dependent sign. `w` is the advance of Pre and Post.
pub(super) type Part = (Place, f64, &'static str);
/// An independent vowel written as another vowel followed by signs.
pub(super) type Composition = Option<(char, &'static [char])>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    Consonant,
    Vowel,
    Sign,
    Virama,
    Nukta,
    /// Base-free glyph that interrupts the headline (digit, danda).
    Free,
}

/// A dependent vowel may reshape its consonant. The sign keeps its
/// own path and source index.
type VowelForm = fn(char, char) -> Option<(Glyph, &'static [Part])>;

pub(super) struct Script {
    pub headline: bool,
    /// Whether a dead consonant with a stem loses it before the next one.
    pub half_forms: bool,
    pub ra: Option<char>,
    pub kind: fn(char) -> Option<Kind>,
    pub glyph: fn(char) -> Option<Glyph>,
    /// Independent vowels written as another vowel plus signs.
    pub compose: fn(char) -> Composition,
    pub sign: fn(char) -> Option<&'static [Part]>,
    pub vowel_form: Option<VowelForm>,
    pub ligature: fn(char, char) -> Option<Glyph>,
    pub virama: &'static [Part],
    pub nukta: &'static [Part],
    pub reph: &'static [Part],
    pub rakar: &'static [Part],
    pub rakar_stemless: &'static [Part],
    /// Final consonants after a virama written as a sign (Bengali ya-phala).
    pub phala: &'static [(char, &'static [Part])],
}

fn script(c: char) -> Option<&'static Script> {
    match c {
        '\u{900}'..='\u{97f}' => Some(&deva::SCRIPT),
        '\u{980}'..='\u{9ff}' => Some(&beng::SCRIPT),
        '\u{b80}'..='\u{bff}' => Some(&taml::SCRIPT),
        _ => None,
    }
}

/// Starts a run.
pub(super) fn letter(c: char) -> bool {
    script(c).is_some()
}

/// Continues a run of the same script, including join controls.
pub(super) fn continues(first: char, c: char) -> bool {
    matches!(c, ZWJ | ZWNJ) || script(c).is_some_and(|s| std::ptr::eq(s, script(first).unwrap()))
}

struct Ink {
    pen: Pen,
    /// Strokes delayed until after the headline, in writing order.
    above: Vec<(f64, f64, u32, &'static str)>,
    /// Headline segments: start, end and owner.
    lines: Vec<(f64, f64, u32)>,
}

impl Ink {
    fn path(&mut self, data: &'static str, at: u32, dx: f64, dy: f64) {
        draw(
            &mut self.pen,
            data,
            at,
            |a, b| ((dx + a) * SCALE, (dy + b - 13.) * SCALE),
            false,
        );
    }
    fn stroke(&mut self, at: u32, start: (f64, f64), curves: &[[(f64, f64); 3]]) {
        let map = |(a, b): (f64, f64)| (a * SCALE, (b - 13.) * SCALE);
        self.pen.push(map(start), at, false);
        for [p, q, r] in curves {
            self.pen.trace(Cubic(map(*p), map(*q), map(*r)), at);
        }
    }
}

fn line(a: (f64, f64), b: (f64, f64)) -> [(f64, f64); 3] {
    [a, b, b]
}

struct Base {
    x: f64,
    glyph: Glyph,
}

impl Base {
    fn anchor(&self) -> f64 {
        self.x + self.glyph.stem.unwrap_or(self.glyph.w - 2.)
    }
    fn centre(&self) -> f64 {
        self.x + self.glyph.stem.map_or(self.glyph.w / 2., |s| s / 2.)
    }
}

/// Lay out one run of a single Brahmic script. Returns ink and advance.
pub(super) fn word(units: &[Unit]) -> Result<(Gesture, f64), LayoutError> {
    let s = script(units[0].c).unwrap();
    let unsupported = |c: char| LayoutError::UnsupportedCharacter(c);
    let kind = |c: char| (s.kind)(c).ok_or(unsupported(c));
    let mut ink = Ink {
        pen: Pen::default(),
        above: Vec::new(),
        lines: Vec::new(),
    };
    let mut x = 0.;
    // Start of the current headline segment and its owner.
    let mut segment: Option<(f64, u32)> = None;
    let mut i = 0;
    while i < units.len() {
        let u = units[i];
        if matches!(u.c, ZWJ | ZWNJ) {
            i += 1;
            continue;
        }
        let k = kind(u.c)?;
        if k == Kind::Free {
            if let Some((start, at)) = segment.take() {
                ink.lines.push((start, x - GAP, at));
            }
            let g = (s.glyph)(u.c).ok_or(unsupported(u.c))?;
            ink.path(g.body, u.at, x, 0.);
            x += g.w + GAP;
            i += 1;
            continue;
        }
        // Collect the consonant cluster or the independent vowel.
        let mut cluster: Vec<(char, u32, Option<u32>)> = Vec::new();
        let mut viramas: Vec<u32> = Vec::new();
        let mut dead = None;
        let mut signs: Vec<(char, u32)> = Vec::new();
        let mut independent = None;
        match k {
            Kind::Consonant => loop {
                let c = units[i];
                i += 1;
                let mut nukta = None;
                if i < units.len() && kind(units[i].c).ok() == Some(Kind::Nukta) {
                    nukta = Some(units[i].at);
                    i += 1;
                }
                cluster.push((c.c, c.at, nukta));
                if i < units.len() && kind(units[i].c).ok() == Some(Kind::Virama) {
                    let v = units[i].at;
                    i += 1;
                    // ZWJ keeps the half form, ZWNJ shows the virama.
                    let forced = i < units.len() && units[i].c == ZWNJ;
                    if !forced && i < units.len() && units[i].c == ZWJ && i + 1 < units.len() {
                        i += 1;
                    }
                    if !forced && i < units.len() && kind(units[i].c).ok() == Some(Kind::Consonant)
                    {
                        viramas.push(v);
                        continue;
                    }
                    dead = Some(v);
                }
                break;
            },
            Kind::Vowel => {
                let (v, extra) = (s.compose)(u.c).unwrap_or((u.c, &[]));
                independent = Some((v, u.at));
                signs.extend(extra.iter().map(|&c| (c, u.at)));
                i += 1;
            }
            _ => return Err(unsupported(u.c)),
        }
        while i < units.len() && matches!(kind(units[i].c).ok(), Some(Kind::Sign)) {
            signs.push((units[i].c, units[i].at));
            i += 1;
        }
        // A nukta or virama without a base is unsupported.
        if i < units.len() && matches!(kind(units[i].c).ok(), Some(Kind::Nukta | Kind::Virama)) {
            return Err(unsupported(units[i].c));
        }
        // Reph: an initial ra before another consonant goes above the end.
        let mut reph = None;
        if cluster.len() > 1 && Some(cluster[0].0) == s.ra && cluster[0].2.is_none() {
            reph = Some(cluster[0].1);
            cluster.remove(0);
            viramas.remove(0);
        }
        // Rakar: a final ra after a virama becomes a stroke on the stem.
        let mut rakar = None;
        if cluster.len() > 1 && Some(cluster.last().unwrap().0) == s.ra && dead.is_none() {
            rakar = Some(cluster.pop().unwrap().1);
            viramas.pop();
        }
        let mut parts: Vec<(&'static [Part], u32)> = Vec::new();
        if cluster.len() > 1 && dead.is_none() {
            let last = cluster.last().unwrap();
            if let Some(&(_, p)) = s.phala.iter().find(|f| f.0 == last.0 && last.2.is_none()) {
                parts.push((p, last.1));
                cluster.pop();
                viramas.pop();
            }
        }
        // Only a live final consonant can take a contextual vowel.
        let form = s
            .vowel_form
            .filter(|_| dead.is_none())
            .and_then(|get| get(cluster.last()?.0, signs.first()?.0));
        for (i, &(c, at)) in signs.iter().enumerate() {
            let sign = form
                .filter(|_| i == 0)
                .map(|(_, sign)| sign)
                .or_else(|| (s.sign)(c))
                .ok_or(unsupported(c))?;
            parts.push((sign, at));
        }
        if segment.is_none() {
            segment = Some((x, u.at));
        }
        // Signs written before the cluster in their own slot.
        let mut curl = None;
        for &(p, at) in &parts {
            for &(place, w, data) in p {
                match place {
                    Place::Pre => {
                        ink.path(data, at, x, 0.);
                        x += w;
                    }
                    Place::PreCurl => {
                        curl = Some((x + w / 2., at));
                        x += w;
                    }
                    _ => (),
                }
            }
        }
        let start = x;
        // Bodies of the cluster.
        let mut bases: Vec<Base> = Vec::new();
        if let Some((v, at)) = independent {
            let glyph = (s.glyph)(v).ok_or(unsupported(v))?;
            draw_base(&mut ink, &glyph, at, x, true);
            bases.push(Base { x, glyph });
            x += glyph.w;
        }
        let mut j = 0;
        while j < cluster.len() {
            let (c, at, nukta) = cluster[j];
            let live = j + 1 == cluster.len();
            if !live && nukta.is_none() {
                if let Some(glyph) = (s.ligature)(c, cluster[j + 1].0) {
                    draw_base(&mut ink, &glyph, at, x, true);
                    bases.push(Base { x, glyph });
                    x += glyph.w;
                    j += 2;
                    if j < cluster.len() {
                        // The ligature itself is dead before the next one.
                        let b = bases.last().unwrap();
                        let anchor = b.anchor();
                        place(&mut ink, s.virama, viramas[j - 1], anchor, b.centre());
                        x += GAP;
                    }
                    continue;
                }
            }
            let glyph = form
                .filter(|_| live)
                .map(|(glyph, _)| glyph)
                .or_else(|| (s.glyph)(c))
                .ok_or(unsupported(c))?;
            let half = !live && s.half_forms && glyph.stem.is_some();
            // Overlap the two-unit right bearing and one unit of the
            // next body. Only drop a stem in that margin: ka and pha
            // have central stems with a curve continuing to the right.
            let half_width = glyph.w - 3.;
            let keep_stem = !half || glyph.stem.is_some_and(|s| s < half_width);
            draw_base(&mut ink, &glyph, at, x, keep_stem);
            let b = Base { x, glyph };
            if let Some(n) = nukta {
                place(&mut ink, s.nukta, n, b.anchor(), b.centre());
            }
            if !live && !half {
                place(&mut ink, s.virama, viramas[j], b.anchor(), b.centre());
            }
            x += if half {
                half_width
            } else if live {
                glyph.w
            } else {
                glyph.w + GAP
            };
            bases.push(b);
            j += 1;
        }
        let last = bases.last().unwrap();
        let mut anchor = last.anchor();
        let centre = last.centre();
        if let Some(at) = rakar {
            let data = if last.glyph.stem.is_some() {
                s.rakar
            } else {
                s.rakar_stemless
            };
            place(&mut ink, data, at, anchor, centre);
        }
        if let Some(v) = dead {
            place(&mut ink, s.virama, v, anchor, centre);
        }
        if let Some((sx, at)) = curl {
            let end = anchor;
            ink.stroke(
                at,
                (sx, 13.),
                &[
                    line((sx, 13.), (sx, 0.)),
                    [(sx, -6.), (end, -7.), (end + 0.5, -1.)],
                ],
            );
        }
        for &(p, at) in &parts {
            for &(place_, w, data) in p {
                match place_ {
                    Place::Below => ink.path(data, at, anchor, 0.),
                    Place::BelowCentre => ink.path(data, at, centre, 0.),
                    Place::Post => {
                        ink.path(data, at, x, 0.);
                        anchor = x + w / 2.;
                        x += w;
                    }
                    Place::PostCurl => {
                        let sx = x + w / 2.;
                        let from = start + 1.;
                        ink.stroke(
                            at,
                            (from, -1.),
                            &[
                                [(from, -7.), (sx, -6.), (sx, 0.)],
                                line((sx, 0.), (sx, 13.)),
                            ],
                        );
                        anchor = sx;
                        x += w;
                    }
                    Place::Above => ink.above.push((anchor, 0., at, data)),
                    Place::AboveCentre => ink.above.push((centre, 0., at, data)),
                    Place::Pre | Place::PreCurl => (),
                }
            }
        }
        if let Some(at) = reph {
            for &(_, _, data) in s.reph {
                ink.above.push((anchor, 0., at, data));
            }
        }
        x += GAP;
    }
    if let Some((start, at)) = segment.take() {
        ink.lines.push((start, x - GAP, at));
    }
    if s.headline {
        for (a, b, at) in std::mem::take(&mut ink.lines) {
            if b > a {
                ink.stroke(
                    at,
                    (a, 0.),
                    &[[
                        (a + (b - a) / 3., -0.3),
                        (a + 2. * (b - a) / 3., 0.2),
                        (b, 0.),
                    ]],
                );
            }
        }
    }
    for (dx, dy, at, data) in std::mem::take(&mut ink.above) {
        ink.path(data, at, dx, dy);
    }
    let advance = (x - GAP).max(0.) * SCALE + 0.07;
    Ok((
        Gesture {
            points: ink.pen.points,
            ..Default::default()
        },
        advance,
    ))
}

fn draw_base(ink: &mut Ink, g: &Glyph, at: u32, x: f64, with_stem: bool) {
    ink.path(g.body, at, x, 0.);
    if let (Some(s), true) = (g.stem, with_stem) {
        let sx = x + s;
        ink.stroke(at, (sx, 0.), &[line((sx, 0.), (sx, 13.))]);
    }
}

fn place(ink: &mut Ink, parts: &'static [Part], at: u32, anchor: f64, centre: f64) {
    for &(p, _, data) in parts {
        match p {
            Place::Below => ink.path(data, at, anchor, 0.),
            Place::BelowCentre => ink.path(data, at, centre, 0.),
            Place::Above => ink.above.push((anchor, 0., at, data)),
            Place::AboveCentre => ink.above.push((centre, 0., at, data)),
            _ => ink.path(data, at, anchor, 0.),
        }
    }
}
