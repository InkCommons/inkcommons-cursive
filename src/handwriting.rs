//! Ordered, letter-based vector trajectories for an experimental cursive hand.
use crate::letters::{self, Cubic, Point};
use crate::school::LetterForms;
use crate::style::{Allograph, ExtraNoise, StyleProfile};
use crate::{FrenchHand, LeadIn, PressureContrast, RForm, SchoolFeatures, Writer};

/// One generated point. Coordinates use an abstract unit with a baseline at 0.
/// `pen_down == 0` is an explicit pen lift; pressure and timing are synthetic.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PenPoint {
    pub x: f64,
    pub y: f64,
    pub pressure: f64,
    pub time_ms: f64,
    pub letter: u32,
    pub pen_down: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub enum LayoutError {
    Empty,
    TooLong,
    UnsupportedCharacter(char),
    InvalidOptions,
}

/// Synthetic style parameters. Slant is a horizontal shear in x-height units;
/// speed scales all elapsed times, including pen-up pauses.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursiveOptions {
    pub width: f64,
    pub slant: f64,
    pub variation: f64,
    pub speed: f64,
    pub word_spacing: f64,
    pub pressure_min: f64,
    pub pressure_max: f64,
}

impl Default for CursiveOptions {
    fn default() -> Self {
        Self {
            width: 1.0,
            slant: 0.18,
            variation: 1.0,
            speed: 1.0,
            word_spacing: 0.48,
            pressure_min: 0.18,
            pressure_max: 0.92,
        }
    }
}

impl CursiveOptions {
    pub(crate) fn valid(&self) -> bool {
        (0.5..=2.0).contains(&self.width)
            && (-0.5..=0.5).contains(&self.slant)
            && (0.0..=2.0).contains(&self.variation)
            && (0.1..=5.0).contains(&self.speed)
            && (0.1..=2.0).contains(&self.word_spacing)
            && (0.0..=1.0).contains(&self.pressure_min)
            && (0.0..=1.0).contains(&self.pressure_max)
            && self.pressure_min <= self.pressure_max
    }
}

/// Generate ordered paths by letter. The supported glyph set is intentionally
/// limited; unsupported characters are rejected rather than approximated.
pub fn layout_text(text: &str, seed: u64) -> Result<Vec<PenPoint>, LayoutError> {
    layout_text_with_options(text, seed, &CursiveOptions::default())
}

pub fn layout_text_with_options(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
) -> Result<Vec<PenPoint>, LayoutError> {
    #[cfg(feature = "multiscript")]
    return crate::layout_page(
        text,
        seed,
        &crate::PageOptions {
            pen: *options,
            ..Default::default()
        },
    )
    .map(|g| g.points);
    #[cfg(not(feature = "multiscript"))]
    layout_french(text, seed, options, &FrenchStyle::default())
}

/// French cursive variants, independent of global pen settings.
#[derive(Clone, Copy, Debug)]
pub struct FrenchStyle {
    /// Select which existing uppercase letters receive ornate forms.
    pub ornate_capitals: crate::OrnateCapitals,
    /// Where this fragment starts in the surrounding text.
    pub capital_context: crate::CapitalContext,
    /// Ecole always lifts before rounds and x.
    pub lift_before_rounds: bool,
    /// Defer to the next lift, or to the word boundary for Ecole.
    pub defer_marks: bool,
    /// Height at the right edge of o, in body heights.
    pub o_exit: f64,
}

impl Default for FrenchStyle {
    fn default() -> Self {
        Self {
            ornate_capitals: Default::default(),
            capital_context: Default::default(),
            lift_before_rounds: false,
            defer_marks: true,
            o_exit: 0.84,
        }
    }
}

/// When to return to a letter for a supplementary stroke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MarkTiming {
    Letter = 1,
    Lift = 2,
    Word = 3,
}

/// Unspecified categories inherit FrenchStyle::defer_marks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkSchedule {
    pub accents: Option<MarkTiming>,
    pub dots: Option<MarkTiming>,
    pub t_bars: Option<MarkTiming>,
}

impl MarkSchedule {
    /// Two bits per category, in order accents, dots, t bars. Zero inherits.
    pub fn from_bits(bits: u32) -> Option<Self> {
        use MarkTiming::*;
        let decode = |shift: u32| {
            [None, Some(Letter), Some(Lift), Some(Word)][((bits >> shift) & 3) as usize]
        };
        (bits < 64).then(|| Self {
            accents: decode(0),
            dots: decode(2),
            t_bars: decode(4),
        })
    }

    fn timing(self, ch: char, inherited: MarkTiming, plain: bool, segment: usize) -> MarkTiming {
        match ch {
            'i' | 'j' => self.dots,
            't' => self.t_bars,
            // Ornate A starts with a crossbar, then any accent strokes.
            _ if !plain && segment == 0 && letters::base(ch) == 'A' => None,
            'F' | 'Z' | 'Æ' | 'Œ' => None,
            _ => self.accents,
        }
        .unwrap_or(inherited)
    }
}

/// Index range of a supplementary stroke, including the initial pen lift.
#[derive(Debug, PartialEq, Eq)]
pub struct MarkSpan {
    pub range: std::ops::Range<usize>,
    pub timing: MarkTiming,
}

/// Pen samples in replay order, indexed by source Unicode scalar.
#[derive(Debug, Default, PartialEq)]
pub struct Gesture {
    pub points: Vec<PenPoint>,
    /// Supplementary strokes scheduled in Latin runs.
    pub marks: Vec<MarkSpan>,
}

struct Mark {
    letter: u32,
    start: Point,
    end: Point,
    timing: MarkTiming,
}

const BODY: f64 = 0.42;
/// Space after a lift that ends a letter's exit, in layout units.
pub(crate) const LIFT_GAP: f64 = 0.12;

/// Band around the body, in body heights, that style stretches leave alone.
const OVERSHOOT: f64 = 0.25;

struct Frame {
    origin: f64,
    baseline: f64,
    width: f64,
    height: f64,
    lean: f64,
    bow: f64,
    /// Stretch above the body and below the baseline (style profile).
    ascender: f64,
    descender: f64,
}

impl Frame {
    /// Leftmost sampled ink of a glyph, including its marks, after the
    /// final pen shear `x * width - y * slant`.
    fn left(&self, glyph: &letters::Glyph, sheared: impl Fn(Point) -> f64) -> f64 {
        let marks = glyph
            .marks
            .iter()
            .flat_map(|&(a, b)| [self.map(a), self.map(b)]);
        self.samples(glyph)
            .into_iter()
            .chain(marks)
            .map(sheared)
            .fold(f64::INFINITY, f64::min)
    }

    /// Sampled points of a glyph's strokes in world coordinates, before the
    /// final pen shear, marks left out.
    fn samples(&self, glyph: &letters::Glyph) -> Vec<Point> {
        let mut out = Vec::new();
        let strokes = std::iter::once((glyph.start, glyph.path.as_slice()))
            .chain(glyph.extra.iter().map(|(s, p)| (*s, p.as_slice())));
        for (start, path) in strokes {
            let mut a = start;
            out.push(self.map(a));
            for &Cubic(b, c, d) in path {
                for step in 1..=16 {
                    let t = f64::from(step) / 16.;
                    let u = 1. - t;
                    let at = |i: fn(Point) -> f64| {
                        u * u * u * i(a)
                            + 3. * u * u * t * i(b)
                            + 3. * u * t * t * i(c)
                            + t * t * t * i(d)
                    };
                    out.push(self.map((at(|p| p.0), at(|p| p.1))));
                }
                a = d;
            }
        }
        out
    }

    // Smooth displacement in local coordinates keeps retraced points aligned.
    fn map(&self, (x, y): Point) -> Point {
        // Overshoots and curve handles near the body lines keep their place.
        let y = if y > 1. + OVERSHOOT && self.ascender != 1. {
            1. + OVERSHOOT + (y - 1. - OVERSHOOT) * self.ascender
        } else if y < -OVERSHOOT && self.descender != 1. {
            -OVERSHOOT + (y + OVERSHOOT) * self.descender
        } else {
            y
        };
        let bend = self.bow * (x * 3.1 + y * 1.7).sin();
        (
            self.origin + BODY * (x * self.width + y * self.lean + bend),
            self.baseline - BODY * (y * self.height + self.bow * (x * 2.7 - y * 0.9).sin()),
        )
    }
}

#[derive(Default)]
pub(crate) struct Pen {
    pub(crate) points: Vec<PenPoint>,
    last: Point,
}

impl Pen {
    pub(crate) fn push(&mut self, (x, y): Point, letter: u32, down: bool) {
        self.points.push(PenPoint {
            x,
            y,
            letter,
            pen_down: down as u8,
            ..Default::default()
        });
        self.last = (x, y);
    }

    pub(crate) fn trace(&mut self, curve: Cubic, letter: u32) {
        let (a, b, c, d) = (self.last, curve.0, curve.1, curve.2);
        // Bound each chord, including long loops and near-stationary cusps.
        let longest = [distance(a, b), distance(b, c), distance(c, d)]
            .into_iter()
            .fold(0., f64::max);
        let count = (longest * 3. / 0.024).ceil().max(5.) as usize;
        for i in 1..=count {
            let t = i as f64 / count as f64;
            let u = 1. - t;
            let at = |a: f64, b: f64, c: f64, d: f64| {
                u * u * u * a + 3. * u * t * (u * b + t * c) + t * t * t * d
            };
            self.push(
                (at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1)),
                letter,
                true,
            );
        }
    }

    #[cfg(feature = "opentype")]
    pub(crate) fn finish_marks(&mut self, pending: &mut Vec<(u32, Point, Point)>) {
        let mut previous = None;
        for (letter, a, b) in pending.drain(..) {
            if previous != Some((letter, a)) {
                self.push(a, letter, false);
            }
            self.trace(Cubic(a, b, b), letter);
            previous = Some((letter, b));
        }
    }

    fn finish_scheduled_marks(
        &mut self,
        pending: &mut Vec<Mark>,
        spans: &mut Vec<MarkSpan>,
        lift: bool,
        word: bool,
    ) {
        // The last letter can have an immediate mark of its own. Complete
        // it before returning to earlier letters, preserving ties in order.
        if lift {
            pending.sort_by_key(|mark| mark.timing as u8);
        }
        let mut previous = None;
        pending.retain(|mark| {
            let Mark {
                letter,
                start: a,
                end: b,
                timing,
            } = *mark;
            if !word && (timing == MarkTiming::Word || (timing == MarkTiming::Lift && !lift)) {
                return true;
            }
            if previous != Some((letter, a)) {
                spans.push(MarkSpan {
                    range: self.points.len()..self.points.len(),
                    timing,
                });
                self.push(a, letter, false);
            }
            self.trace(Cubic(a, b, b), letter);
            spans.last_mut().unwrap().range.end = self.points.len();
            previous = Some((letter, b));
            false
        });
    }
}

/// A join along a profile's curve, given from the exit at (0, 0) to the
/// entry at (1, 0), with y up and lengths in chord lengths.
fn trace_join(pen: &mut Pen, a: Point, b: Point, curve: &[Point], letter: u32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    // World y points down: "up" is the chord turned anticlockwise on paper.
    let map = |(u, v): Point| (a.0 + u * dx + v * dy, a.1 + u * dy - v * dx);
    let mut points: Vec<Point> = curve.iter().copied().map(map).collect();
    points[0] = a;
    let last = points.len() - 1;
    points[last] = b;
    let n = points.len();
    for i in 0..n - 1 {
        let (p, q, r, s) = (
            points[i.saturating_sub(1)],
            points[i],
            points[i + 1],
            points[(i + 2).min(n - 1)],
        );
        pen.trace(
            Cubic(
                (q.0 + (r.0 - p.0) / 6., q.1 + (r.1 - p.1) / 6.),
                (r.0 - (s.0 - q.0) / 6., r.1 - (s.1 - q.1) / 6.),
                r,
            ),
            letter,
        );
    }
}

/// A profile's letter template in place of the hand's glyph, when its
/// strokes match the glyph's main stroke, extra strokes and marks.
/// `width` is the pen's width factor, applied to all ink at the end: the
/// template's x is divided by it, so the writer's letters keep their own
/// width while the hand's letters are fitted around them.
fn template(
    glyph: &letters::Glyph,
    allograph: &Allograph,
    scale: f64,
    width: f64,
    noise: &mut ExtraNoise,
) -> Option<letters::Glyph> {
    let empty = glyph.path.is_empty();
    let fits = !empty && allograph.strokes.len() == 1 + glyph.extra.len() + glyph.marks.len();
    if !fits && !allograph.own_structure {
        return None;
    }
    let mut strokes: Vec<Vec<Point>> = allograph
        .strokes
        .iter()
        .map(|s| s.sample(scale, noise))
        .collect();
    // The later strokes (a returned stem, a dot, an accent) keep their place
    // on the first: each keeps its own change of shape, but moves with the
    // first stroke's point nearest to its mean start, not by its own draw.
    if let Some((first, rest)) = strokes.split_first_mut() {
        let first_mean = &allograph.strokes[0].mean;
        let centre = |p: &[Point]| {
            let n = p.len().max(1) as f64;
            let (x, y) = p.iter().fold((0., 0.), |a, q| (a.0 + q.0, a.1 + q.1));
            (x / n, y / n)
        };
        for (s, model) in rest.iter_mut().zip(&allograph.strokes[1..]) {
            let (own, mean) = (centre(s), centre(&model.mean));
            let k = (0..first_mean.len())
                .min_by(|&a, &b| {
                    distance(first_mean[a], model.mean[0])
                        .total_cmp(&distance(first_mean[b], model.mean[0]))
                })
                .unwrap_or(0);
            let carry = (first[k].0 - first_mean[k].0, first[k].1 - first_mean[k].1);
            let shift = (carry.0 - (own.0 - mean.0), carry.1 - (own.1 - mean.1));
            for p in s.iter_mut() {
                p.0 += shift.0;
                p.1 += shift.1;
            }
        }
    }
    for p in strokes.iter_mut().flatten() {
        p.0 /= width;
    }
    let length = |s: &[Point]| s.windows(2).map(|w| distance(w[0], w[1])).sum::<f64>();
    // Marks: the glyph's count of shortest later strokes when the template
    // fits it; in the writer's own structure, the short later strokes
    // above the body (dots, accents, bars), deferred like the hand's marks.
    let is_mark: Vec<usize> = if fits {
        let mut rest: Vec<usize> = (1..strokes.len()).collect();
        rest.sort_by(|&a, &b| {
            length(&strokes[a])
                .total_cmp(&length(&strokes[b]))
                .then(a.cmp(&b))
        });
        rest.into_iter().take(glyph.marks.len()).collect()
    } else {
        (1..strokes.len())
            .filter(|&i| {
                let low = strokes[i].iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
                length(&strokes[i]) < OWN_MARK_LENGTH && low >= OWN_MARK_FLOOR
            })
            .collect()
    };
    // Catmull-Rom spline through the points, as cubic Bézier segments.
    let curve = |p: &[Point]| -> Vec<Cubic> {
        let n = p.len();
        (0..n - 1)
            .map(|i| {
                let (a, b, c, d) = (
                    p[i.saturating_sub(1)],
                    p[i],
                    p[i + 1],
                    p[(i + 2).min(n - 1)],
                );
                Cubic(
                    (b.0 + (c.0 - a.0) / 6., b.1 + (c.1 - a.1) / 6.),
                    (c.0 - (d.0 - b.0) / 6., c.1 - (d.1 - b.1) / 6.),
                    c,
                )
            })
            .collect()
    };
    let (mut extra, mut mark_strokes) = (Vec::new(), Vec::new());
    for (i, s) in strokes.iter().enumerate().skip(1) {
        if is_mark.contains(&i) {
            mark_strokes.push((s[0], s[s.len() - 1]));
        } else {
            extra.push((s[0], curve(s)));
        }
    }
    let right = strokes.iter().flatten().map(|p| p.0).fold(0., f64::max);
    // In its own structure, the letter joins on from the end of its last
    // body stroke when that stroke ends low on its right, like an exit (the
    // stem of a d drawn after its bowl, heading right). Otherwise the pen lifts after the
    // letter and leaves a lift's gap.
    let body: Vec<&Vec<Point>> = strokes
        .iter()
        .enumerate()
        .filter(|(i, _)| !is_mark.contains(i))
        .map(|(_, s)| s)
        .collect();
    let body_right = body
        .iter()
        .copied()
        .flatten()
        .map(|p| p.0)
        .fold(0., f64::max);
    let exits = body.last().is_some_and(|s| {
        let (x, y) = s[s.len() - 1];
        let (u, v) = s[s.len().saturating_sub(2)];
        // Low, on the right, and heading right rather than down.
        y < OWN_EXIT_HEIGHT && x >= body_right - OWN_EXIT_REACH && x - u > 0.5 * (y - v).abs()
    });
    Some(letters::Glyph {
        start: strokes[0][0],
        path: curve(&strokes[0]),
        extra,
        advance: if fits {
            glyph.advance.map(|_| right)
        } else if body.len() == 1 || exits {
            None
        } else {
            Some(right + LIFT_GAP / BODY)
        },
        marks: mark_strokes,
    })
}

/// A later stroke of a writer's own letter structure shorter than this,
/// in body heights, and wholly above [`OWN_MARK_FLOOR`], is a mark.
const OWN_MARK_LENGTH: f64 = 1.2;
/// Lowest point of a mark of a writer's own letter structure, in body heights.
const OWN_MARK_FLOOR: f64 = 1.1;
/// A last body stroke ending below this height, in body heights, ...
const OWN_EXIT_HEIGHT: f64 = 0.6;
/// ... and at most this far left of the letter's right edge, is an exit.
const OWN_EXIT_REACH: f64 = 0.35;

/// Gap kept between a writer's letter and its neighbour, in body heights.
const CLEARANCE: f64 = 0.04;
/// Height of the bands compared for clearance, in body heights.
const CLEARANCE_BAND: f64 = 0.25;
/// Radius around a join where neighbouring letters may touch, in body heights.
const JOIN_ZONE: f64 = 0.3;

/// How far to move a letter right so that, band by band, its ink starts
/// [CLEARANCE] after the previous letter's ink, except near the join (the
/// previous exit `exit` and, when joined, the letter's start `start`).
fn clearance(previous: &[Point], exit: Point, letter: &[Point], start: Point, joined: bool) -> f64 {
    let band = |y: f64| (y / (BODY * CLEARANCE_BAND)).floor() as i64;
    let near = |p: Point, q: Point| distance(p, q) < JOIN_ZONE * BODY;
    let mut right: std::collections::BTreeMap<i64, f64> = std::collections::BTreeMap::new();
    for &p in previous.iter().filter(|&&p| !near(p, exit)) {
        let r = right.entry(band(p.1)).or_insert(f64::NEG_INFINITY);
        *r = r.max(p.0);
    }
    letter
        .iter()
        .filter(|&&p| !(joined && near(p, start)) && !near(p, exit))
        .filter_map(|p| right.get(&band(p.1)).map(|r| r + CLEARANCE * BODY - p.0))
        .fold(0., f64::max)
}

fn distance(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

// Integrate motion in writing coordinates before the optional display shear.
// Over a short arc, compare incoming/outgoing directions. Slow down in tight
// bends and taper at lifts. Filtering is by distance, independent of knot count.
pub(crate) fn dynamics(
    points: &mut [PenPoint],
    options: &CursiveOptions,
    hand: FrenchHand,
    writer: Writer,
) {
    dynamics_styled(points, options, hand, writer, &StyleProfile::NEUTRAL);
}

/// [`dynamics`] with a style profile's pauses, bend slowdown and pressure
/// curve. The display transform of the profile is applied by the caller.
pub(crate) fn dynamics_styled(
    points: &mut [PenPoint],
    options: &CursiveOptions,
    hand: FrenchHand,
    writer: Writer,
    profile: &StyleProfile,
) {
    let global = &profile.global;
    // Resolve the tangent in the nib frame before evaluating the style's pressure law.
    let (sin, cos) = (-writer.nib_rotation()).to_radians().sin_cos();
    let mut time = 0.;
    let mut previous = None;
    for stroke in points.chunk_by_mut(|_, b| b.pen_down != 0) {
        let xy = |p: &PenPoint| (p.x, p.y);
        if let Some(last) = previous {
            time += (75. + distance(last, xy(&stroke[0])).sqrt() * 65.) * global.pause;
        }
        previous = stroke.last().map(xy);
        let mut arc = vec![0.; stroke.len()];
        for (i, pair) in stroke.windows(2).enumerate() {
            arc[i + 1] = arc[i] + distance(xy(&pair[0]), xy(&pair[1]));
        }
        let length = arc[arc.len() - 1];
        let (mut lo, mut hi) = (0, 0);
        let mut load = 0.;
        for i in 0..stroke.len() {
            while lo + 1 < i && arc[lo + 1] < arc[i] - 0.044 {
                lo += 1;
            }
            while hi + 1 < stroke.len() && arc[hi] < arc[i] + 0.044 {
                hi += 1;
            }
            let (a, b, c) = (xy(&stroke[lo]), xy(&stroke[i]), xy(&stroke[hi]));
            let unit = |p: Point, q: Point| {
                let d = distance(p, q).max(1e-10);
                ((q.0 - p.0) / d, (q.1 - p.1) / d)
            };
            let (v, w) = (unit(a, b), unit(b, c));
            let bend = (1. - v.0 * w.0 - v.1 * w.1).clamp(0., 2.);
            let edge = arc[i].min(length - arc[i]);
            let taper = (edge / 0.115).min(1.);
            let ds = if i > 0 { arc[i] - arc[i - 1] } else { 0. };
            if i > 0 {
                time += (ds
                    * (192. + 183. * global.bend_slowdown * bend.sqrt() + 110. * (1. - taper)))
                    .max(0.001);
            }
            let direction = unit(a, c);
            let weight = hand.weight((
                cos * direction.0 - sin * direction.1,
                sin * direction.0 + cos * direction.1,
            ));
            load += (weight - load) * (1. - (-ds / 0.027).exp());
            let mut pressure = if length < 0.05 {
                0.73
            } else {
                (0.04 + 0.96 * load) * (0.16 + 0.84 * taper)
            };
            if !global.pressure_curve.is_empty() {
                let s = if length > 0. { arc[i] / length } else { 0. };
                pressure = (pressure * profile.pressure_at(s)).clamp(0., 1.);
            }
            stroke[i].pressure =
                options.pressure_min + pressure * (options.pressure_max - options.pressure_min);
            stroke[i].time_ms = time / options.speed;
        }
    }
    for p in points {
        p.x = p.x * options.width - p.y * options.slant;
    }
}

pub fn layout_french(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
) -> Result<Vec<PenPoint>, LayoutError> {
    layout_french_hand(text, seed, options, style, FrenchHand::Connected)
}

/// Compose the selected letter forms with explicit pen and joining options.
pub fn layout_french_hand(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    hand: FrenchHand,
) -> Result<Vec<PenPoint>, LayoutError> {
    layout_french_writer(text, seed, options, style, hand, &Writer::default())
}

/// Generate the same letter forms with an explicit writer and pen setup.
pub fn layout_french_writer(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    hand: FrenchHand,
    writer: &Writer,
) -> Result<Vec<PenPoint>, LayoutError> {
    Ok(layout_french_with_marks(
        text,
        seed,
        options,
        style,
        hand,
        writer,
        MarkSchedule::default(),
    )?
    .points)
}

/// Schedule supplementary strokes independently while keeping the legacy point layout.
pub fn layout_french_with_marks(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    hand: FrenchHand,
    writer: &Writer,
    schedule: MarkSchedule,
) -> Result<Gesture, LayoutError> {
    layout_french_styled(
        text,
        seed,
        options,
        style,
        hand,
        writer,
        schedule,
        &StyleProfile::NEUTRAL,
    )
}

/// [`layout_french_with_marks`] in a writer's style. The neutral profile
/// draws exactly what [`layout_french_with_marks`] draws.
#[allow(clippy::too_many_arguments)]
pub fn layout_french_styled(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    hand: FrenchHand,
    writer: &Writer,
    schedule: MarkSchedule,
    profile: &StyleProfile,
) -> Result<Gesture, LayoutError> {
    let (mut ink, _) = plan_styled(
        text,
        seed,
        options,
        style,
        &hand.into(),
        writer,
        schedule,
        profile,
    )?;
    dynamics_styled(&mut ink.points, options, hand, *writer, profile);
    profile.place(&mut ink.points);
    Ok(ink)
}

/// Draw a customized French school hand with its recommended pen.
pub fn layout_school(
    text: &str,
    seed: u64,
    features: &SchoolFeatures,
) -> Result<Vec<PenPoint>, LayoutError> {
    layout_school_with_options(
        text,
        seed,
        &features.pen(),
        &FrenchStyle::default(),
        features,
    )
}

/// Draw a customized French school hand with explicit pen and style overrides.
pub fn layout_school_with_options(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    features: &SchoolFeatures,
) -> Result<Vec<PenPoint>, LayoutError> {
    Ok(layout_school_with_marks(
        text,
        seed,
        options,
        style,
        features,
        &Writer::default(),
        MarkSchedule::default(),
    )?
    .points)
}

/// Draw a customized school model with the same writer and mark timing controls
/// as [`layout_french_with_marks`].
pub fn layout_school_with_marks(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    features: &SchoolFeatures,
    writer: &Writer,
    schedule: MarkSchedule,
) -> Result<Gesture, LayoutError> {
    layout_school_styled(
        text,
        seed,
        options,
        style,
        features,
        writer,
        schedule,
        &StyleProfile::NEUTRAL,
    )
}

/// [`layout_school_with_marks`] in a writer's style. The neutral profile
/// draws exactly what [`layout_school_with_marks`] draws.
#[allow(clippy::too_many_arguments)]
pub fn layout_school_styled(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    features: &SchoolFeatures,
    writer: &Writer,
    schedule: MarkSchedule,
    profile: &StyleProfile,
) -> Result<Gesture, LayoutError> {
    let forms = LetterForms {
        hand: FrenchHand::Ecole,
        school: Some(*features),
        unjoined: false,
    };
    let (mut ink, _) = plan_styled(
        text, seed, options, style, &forms, writer, schedule, profile,
    )?;
    let nib = if features.contrast == PressureContrast::Pointed {
        FrenchHand::Anglaise
    } else {
        FrenchHand::Ecole
    };
    dynamics_styled(&mut ink.points, options, nib, *writer, profile);
    profile.place(&mut ink.points);
    Ok(ink)
}

pub(crate) fn plan_latin(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    forms: &LetterForms,
    writer: &Writer,
    schedule: MarkSchedule,
) -> Result<Gesture, LayoutError> {
    plan_with_advance(text, seed, options, style, forms, writer, schedule).map(|(ink, _)| ink)
}

pub(crate) fn high_join(school: Option<&SchoolFeatures>, ch: char) -> bool {
    match school {
        Some(s) if s.mid_height_joins => false,
        Some(s) if ch == 'r' => s.r_form == RForm::Script,
        Some(s) if ch == 'b' => s.upper_loops || s.eyelets,
        // The bar of a hooked f carries the join at body height.
        Some(s) if ch == 'f' && s.hooked_f() => true,
        _ => letters::high(ch),
    }
}

pub(crate) fn plan_with_advance(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    forms: &LetterForms,
    writer: &Writer,
    schedule: MarkSchedule,
) -> Result<(Gesture, Vec<f64>), LayoutError> {
    plan_styled(
        text,
        seed,
        options,
        style,
        forms,
        writer,
        schedule,
        &StyleProfile::NEUTRAL,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_styled(
    text: &str,
    seed: u64,
    options: &CursiveOptions,
    style: &FrenchStyle,
    forms: &LetterForms,
    writer: &Writer,
    schedule: MarkSchedule,
    profile: &StyleProfile,
) -> Result<(Gesture, Vec<f64>), LayoutError> {
    let school = forms.school.as_ref();
    let global = &profile.global;
    let jitter = global.jitter;
    if school
        .and_then(|s| s.proportions)
        .is_some_and(|p| !p.valid())
        || !profile.valid()
        || !writer.valid()
        || !options.valid()
        || !(0.40..=1.0).contains(&style.o_exit)
    {
        return Err(LayoutError::InvalidOptions);
    }
    if text.trim().is_empty() {
        return Err(LayoutError::Empty);
    }
    if text.chars().count() > 128 {
        return Err(LayoutError::TooLong);
    }
    let mut random = seed;
    let mut noise = || {
        random = random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((random >> 32) as f64 / u32::MAX as f64 * 2. - 1.) * options.variation
    };
    let mut extra = ExtraNoise::new(seed);
    let mut letter_noise = ExtraNoise::letters(seed);
    let mut join_noise = ExtraNoise::joins(seed);
    let mut pen = Pen::default();
    let mut pending = Vec::new();
    let mut marks = Vec::new();
    let (mut cursor, mut baseline, mut lean) = (0., 0., 0.);
    let mut prev = None;
    // Ink of the previous letter, and whether it was a profile template.
    let mut previous_ink: Option<(Vec<Point>, bool)> = None;
    // Rightmost ink of a capital that ended with a lift, before the next letter.
    let mut capital_edge: Option<f64> = None;
    // After a space: how far the previous word's ink reaches right of its
    // end, to add before the next word (#56).
    let mut word_start: Option<f64> = None;
    // Pen position at the start of each character, then after the last one.
    let mut starts = vec![0.; text.chars().count() + 1];
    let high_exit = |ch| high_join(school, ch);
    let sheared = |(x, y): Point| x * options.width - y * options.slant;
    let inherited = match (style.defer_marks, school) {
        (false, _) => MarkTiming::Letter,
        (true, Some(s)) if s.marks_after_word => MarkTiming::Word,
        (true, _) => MarkTiming::Lift,
    };
    let mut context = style.capital_context;
    let identifiers = crate::capitals::plain_tokens(text);
    let mut input = text.chars().enumerate().peekable();
    let mut chars = std::iter::from_fn(|| {
        let (index, mut ch) = input.next()?;
        if let Some(composed) = input
            .peek()
            .and_then(|&(_, mark)| letters::compose(ch, mark))
        {
            ch = composed;
            input.next();
        }
        Some((index, ch))
    })
    .peekable();
    while let Some((index, ch)) = chars.next() {
        starts[index] = cursor;
        let after_capital = capital_edge.take();
        // Acronyms, identifiers and units keep plain capitals when a plain
        // form exists (see capitals::plain_tokens).
        let identifier =
            identifiers[index].filter(|_| crate::capitals::plain(letters::base(ch)).is_some());
        let plain = ch.is_uppercase()
            && (school.is_some_and(|s| s.print_capitals)
                || identifier.is_some()
                || !style.ornate_capitals.applies(context));
        context = context.after(ch);
        if matches!(ch, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}') {
            // Ink of the word, its marks included, past the cursor.
            let ink = pen
                .points
                .iter()
                .filter(|p| p.pen_down != 0)
                .map(|p| sheared((p.x, p.y)));
            let marks = pending
                .iter()
                .flat_map(|m: &Mark| [sheared(m.start), sheared(m.end)]);
            let end = sheared((cursor, 0.));
            let right_overhang = (ink.chain(marks).fold(end, f64::max) - end) / options.width;
            let narrow = matches!(ch, '\u{202f}' | '\u{2009}');
            let mut space = options.word_spacing * if narrow { 0.5 } else { 1. };
            if jitter.word_spacing > 0. {
                space *= 1. + jitter.word_spacing * extra.next();
            }
            cursor += space;
            baseline = 0.;
            prev = None;
            previous_ink = None;
            word_start = Some(word_start.unwrap_or(right_overhang));
            continue;
        }
        // A writer's own form of a symbol replaces the engine's.
        let own_symbol = profile.own(ch) && crate::symbols::symbol(ch).is_some();
        if let Some((advance, strokes)) = crate::symbols::symbol(ch).filter(|_| !own_symbol) {
            word_start = None;
            let frame = Frame {
                origin: cursor,
                baseline,
                width: 1.,
                height: 1.,
                lean: 0.,
                bow: 0.,
                ascender: global.ascender,
                descender: global.descender,
            };
            for (start, path) in strokes {
                pen.push(frame.map(start), index as u32, false);
                for Cubic(a, b, c) in path {
                    pen.trace(
                        Cubic(frame.map(a), frame.map(b), frame.map(c)),
                        index as u32,
                    );
                }
            }
            cursor += BODY * (advance + 0.12);
            prev = None;
            previous_ink = None;
            continue;
        }
        // The micro sign is lowercase in Unicode but starts a detached unit.
        let next = chars.peek().map(|&(_, ch)| ch).filter(|&ch| ch != 'µ');
        let terminal = next.is_none_or(|n| !n.is_lowercase());
        // Decide lifts on the outgoing side so mark scheduling and the
        // next letter's entry always agree, even across a pen-up move.
        let lift_rounds = style.lift_before_rounds || school.is_some_and(|s| s.lift_before_rounds);
        let before_round = lift_rounds && next.is_some_and(letters::round);
        let before_x = lift_rounds && school.is_some() && next == Some('x');
        // A hooked f starts on its upper hook, never from a join.
        let before_f = next == Some('f') && school.is_some_and(|s| s.hooked_f());
        let outgoing = next
            .filter(|_| !terminal)
            .and_then(|n| profile.joins.get(&(ch, n)));
        let incoming = prev.and_then(|p| profile.joins.get(&(p, ch)));
        // The profile's connection rate can lift where the hand joins.
        let profile_lift = !(before_round || before_x || before_f)
            && outgoing.is_some_and(|j| j.lifts(options.variation, &mut join_noise));
        let detached_exit = ch == 'X'
            || (ch == 'q' && school.is_none())
            || school.is_some_and(|s| {
                (!s.join_capitals && ch.is_uppercase())
                    || s.no_join_after.contains(letters::base(ch))
            })
            || profile_lift;
        let joined = prev.is_some() && !ch.is_uppercase() && !own_symbol;
        let high = prev.is_some_and(high_exit);
        let rhythm = noise() * 0.055 * jitter.rhythm;
        let hand_glyph = if own_symbol {
            None
        } else if plain {
            letters::plain_capital(ch, terminal || detached_exit)
        } else {
            letters::glyph(forms, ch, joined, high, terminal, style.o_exit, rhythm)
        };
        let from_hand = hand_glyph.is_some();
        // A character the hand lacks can still be written in the writer's
        // own form; it starts from an empty glyph.
        let mut glyph = match hand_glyph {
            Some(g) => g,
            None if profile.own(ch) => letters::Glyph {
                start: (0., 0.),
                path: Vec::new(),
                extra: Vec::new(),
                advance: None,
                marks: Vec::new(),
            },
            None => return Err(LayoutError::UnsupportedCharacter(ch)),
        };
        let mut replaced = false;
        if let Some(allograph) = profile.allograph(ch, options.variation, &mut letter_noise) {
            let scale = options.variation * jitter.shape;
            if let Some(t) = template(&glyph, allograph, scale, options.width, &mut letter_noise) {
                glyph = t;
                replaced = true;
            }
        }
        if !from_hand && !replaced {
            return Err(LayoutError::UnsupportedCharacter(ch));
        }
        // A fresh lead-in needs its own space. Overlap the preceding
        // exit with the bowl only when the next stroke starts on the bowl.
        if let (Some(s), Some(round)) = (school, next.filter(|_| before_round)) {
            if !detached_exit
                && glyph.advance.is_none()
                && (ch.is_lowercase() || letters::base(ch) == 'C')
                && s.entry(letters::base(round)) == LeadIn::None
            {
                if s.mid_height_joins {
                    glyph.advance = Some(glyph.end().0 - 0.26);
                } else {
                    glyph.exit_to_round(high_exit(ch));
                }
            }
        }
        // Fit detached print capitals to the same ruling as the upper loops,
        // in both 2013 models (figures pp. 17 and 26).
        // Join heights from the profile, in body heights from the baseline.
        if let Some(h) = outgoing
            .and_then(|j| j.exit_height)
            .filter(|_| !detached_exit)
        {
            glyph.set_exit_height(h);
        }
        if let Some(h) = incoming.and_then(|j| j.entry_height).filter(|_| joined) {
            glyph.set_entry_height(h);
        }
        let mut scale = 1.;
        if let Some(model) = school.filter(|s| plain && s.print_capitals) {
            if model.mid_height_joins && letters::base(ch) == 'I' {
                // Stem, baseline bar, top bar (model A, plate 21).
                glyph.extra.reverse();
            }
            if let Some(ruling) = model.proportions {
                scale = ruling.upper_height / 2.52;
            }
        } else if plain && identifier == Some(crate::capitals::PlainToken::Numeric) {
            // Plain capitals are 2.52 units tall, digits 2.
            scale = 2. / 2.52;
        } else if ch.is_uppercase() && forms.hand == FrenchHand::Ecole {
            if let Some(ruling) = school
                .filter(|s| s.join_capitals)
                .and_then(|s| s.proportions)
            {
                scale = ruling.upper_height / if plain { 2.52 } else { 2.74 };
            }
        }
        baseline = baseline * 0.64 + noise() * 0.026 * jitter.baseline;
        lean = lean * 0.48 + noise() * 0.046 * jitter.lean;
        let mut frame = Frame {
            origin: cursor,
            baseline,
            width: scale * (1. + noise() * 0.091 * jitter.width),
            height: scale * (1. + noise() * 0.098 * jitter.height),
            lean,
            bow: noise() * 0.025 * jitter.bow,
            ascender: global.ascender,
            descender: global.descender,
        };
        // A detached capital ends the cursive run. Without an incoming join
        // the first lowercase letter starts one lift after the capital's ink,
        // instead of keeping the empty room of an absent lead-in.
        if let Some(edge) = after_capital.filter(|_| ch.is_lowercase() && !joined) {
            let gap = (frame.left(&glyph, sheared) - edge) / options.width;
            frame.origin += (LIFT_GAP - gap).min(0.);
        }
        // The first letter of a word can reach left of its start: the loop
        // of a j, g or p, the lead-in of an f. The space between words counts
        // from its leftmost ink, so the words never close up (#56).
        if let Some(right) = word_start.take() {
            let start = sheared(frame.map((0., 0.)));
            let left = frame.left(&glyph, sheared);
            frame.origin += right + ((start - left) / options.width).max(0.);
        }
        // A writer's letter keeps clear of its neighbour's ink: at every
        // height, its leftmost ink stays right of the previous letter's
        // rightmost ink, around the join where the two meet by design.
        if let Some((ink, _)) = previous_ink.as_ref().filter(|(_, t)| *t || replaced) {
            frame.origin += clearance(
                ink,
                pen.last,
                &frame.samples(&glyph),
                frame.map(glyph.start),
                joined,
            );
        }
        let index = index as u32;
        let drawn_from = pen.points.len();
        if !joined {
            pen.push(frame.map(glyph.start), index, false);
        }
        let mut path = glyph.path;
        // Match the preceding exit tangent in world space, even with
        // different letter heights. Keep the handle short at a high join.
        if joined && pen.points.last().is_some_and(|p| p.pen_down != 0) {
            let p = &pen.points[pen.points.len() - 2];
            let v = (pen.last.0 - p.x, pen.last.1 - p.y);
            let d = v.0.hypot(v.1);
            let length = distance(pen.last, frame.map(path[0].0));
            let curve = incoming.and_then(|j| j.curve.as_ref());
            if let Some(curve) = curve {
                let first = path.remove(0);
                let (a, b) = (pen.last, frame.map(first.2));
                let scale = options.variation * jitter.shape;
                trace_join(&mut pen, a, b, &curve.sample(scale, &mut join_noise), index);
            } else if d > 1e-8 && v.0 > 0. {
                let handle = length.min(if high { 0.065 } else { 0.13 }) / d;
                let first = path.remove(0);
                pen.trace(
                    Cubic(
                        (pen.last.0 + handle * v.0, pen.last.1 + handle * v.1),
                        frame.map(first.1),
                        frame.map(first.2),
                    ),
                    index,
                );
            }
        }
        for Cubic(a, b, c) in path {
            pen.trace(Cubic(frame.map(a), frame.map(b), frame.map(c)), index);
        }
        for (start, path) in glyph.extra {
            pen.push(frame.map(start), index, false);
            for Cubic(a, b, c) in path {
                pen.trace(Cubic(frame.map(a), frame.map(b), frame.map(c)), index);
            }
        }
        cursor = pen.last.0;
        let ink: Vec<Point> = pen.points[drawn_from..]
            .iter()
            .filter(|p| p.letter == index && p.pen_down != 0)
            .map(|p| (p.x, p.y))
            .collect();
        if replaced {
            // A writer's letter may end left of its own ink (an s, a d):
            // the next letter starts after it.
            let right = ink.iter().map(|p| p.0).fold(cursor, f64::max);
            cursor = cursor.max(right - CLEARANCE * BODY);
        }
        previous_ink = Some((ink, replaced));
        if ch == 's' && terminal && forms.hand == FrenchHand::Connected {
            cursor = frame.map((0.94, 0.)).0;
        }
        if let Some(width) = glyph.advance {
            cursor = frame.map((width, 0.)).0;
        } else if detached_exit {
            cursor += if ch == 'X' { BODY * 2.0 } else { LIFT_GAP };
        }
        if ch.is_lowercase()
            && next.is_some_and(char::is_uppercase)
            && school.is_some_and(|s| s.print_capitals && s.mid_height_joins)
        {
            cursor += 0.16 * BODY;
        }
        if global.letter_spacing != 0. {
            cursor += BODY * global.letter_spacing;
        }
        // A t bar is a separate stroke. Reverse only its anchors, before the
        // normal mark scheduler computes pen lifts, pressure and timing.
        if ch == 't' && writer.reverse_t() {
            for (start, end) in &mut glyph.marks {
                std::mem::swap(start, end);
            }
        }
        let mut immediate = false;
        for (segment, (a, b)) in glyph.marks.into_iter().enumerate() {
            let timing = schedule.timing(ch, inherited, plain, segment);
            immediate |= timing == MarkTiming::Letter;
            pending.push(Mark {
                letter: index,
                start: frame.map(a),
                end: frame.map(b),
                timing,
            });
        }
        let boundary = terminal
            || glyph.advance.is_some()
            || detached_exit
            || before_round
            || before_x
            || before_f;
        // A lift before a round letter, after q or before a capital does
        // not end a word. Keep word marks pending across these lifts.
        let word_end = next.is_none_or(|n| !n.is_alphabetic());
        if boundary || immediate {
            let continuation = pen.last;
            pen.finish_scheduled_marks(&mut pending, &mut marks, boundary, word_end);
            if !boundary {
                // Landing starts the next trace. A decomposed accent can occupy
                // an extra scalar between the two base letters.
                let &(next_index, _) = chars.peek().expect("a join has a following letter");
                pen.push(continuation, next_index as u32, false);
            }
        }
        if ch.is_uppercase() && boundary {
            let ink = pen
                .points
                .iter()
                .filter(|p| p.letter == index)
                .map(|p| sheared((p.x, p.y)));
            let accents = pending
                .iter()
                .filter(|m| m.letter == index)
                .flat_map(|m| [sheared(m.start), sheared(m.end)]);
            capital_edge = Some(ink.chain(accents).fold(f64::NEG_INFINITY, f64::max));
        }
        prev = (!boundary).then_some(ch);
    }
    starts[text.chars().count()] = cursor;
    Ok((
        Gesture {
            points: pen.points,
            marks,
        },
        starts,
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn word_has_explicit_capital_lift_and_ordered_letters() {
        let p = layout_text("InkCommons", 7).unwrap();
        assert_eq!(p.iter().filter(|x| x.pen_down == 0).count(), 2);
        assert_eq!(
            p.iter().filter(|x| x.pen_down == 0).nth(1).unwrap().letter,
            3
        );
        assert_eq!(p.last().unwrap().letter, 9);
        assert!(p
            .windows(2)
            .all(|p| p[1].letter >= p[0].letter && p[1].time_ms >= p[0].time_ms));
        assert!(p.iter().all(|p| (0.0..=1.0).contains(&p.pressure)));
        assert_eq!(p, layout_text("InkCommons", 7).unwrap());
        assert_ne!(p, layout_text("InkCommons", 8).unwrap());
    }

    #[test]
    fn capital_c_starts_high_and_joins_the_next_letter() {
        let p = layout_text("Co", 7).unwrap();
        assert!(p[0].y < -0.7);
        assert_eq!(p.iter().filter(|x| x.pen_down == 0).count(), 1);
        assert_eq!(p.last().unwrap().letter, 1);
    }
    #[test]
    fn dots_and_spaces_are_explicit_pen_lifts() {
        let p = layout_text("i i", 1).unwrap();
        assert_eq!(p.iter().filter(|p| p.pen_down == 0).count(), 4);
        assert_eq!(
            layout_text("☃", 1),
            Err(LayoutError::UnsupportedCharacter('☃'))
        );
    }

    #[test]
    fn high_o_exit_is_carried_into_the_next_letter() {
        let points = layout_text("om", 3).unwrap();
        let end = points.iter().rposition(|p| p.letter == 0).unwrap();
        let o_exit = points[end];
        let m_start = points[end + 1];
        assert!(o_exit.y < -0.3);
        assert_eq!(m_start.pen_down, 1);
        assert!((m_start.x - o_exit.x).hypot(m_start.y - o_exit.y) < 0.08);
    }

    #[test]
    fn bridges_retrace_the_first_downstroke_without_a_pen_lift() {
        let options = CursiveOptions {
            variation: 0.0,
            slant: 0.0,
            ..Default::default()
        };
        for letter in ["m", "n"] {
            let points = layout_text_with_options(letter, 0, &options).unwrap();
            assert_eq!(points.iter().filter(|p| p.pen_down == 0).count(), 1);
            // Detect the first turn and its retrace geometrically, independent
            // of how many samples the cubic required.
            let bottom = points
                .windows(3)
                .position(|p| p[1].y > p[0].y && p[1].y > p[2].y)
                .unwrap()
                + 1;
            assert!(points[bottom].y.abs() < 0.01);
            let before = points[..bottom].iter().rev().find(|p| p.y < -0.10).unwrap();
            let after = points[bottom..].iter().find(|p| p.y < -0.10).unwrap();
            assert!((before.x - after.x).abs() < 0.015);
            assert!(points[bottom..]
                .iter()
                .any(|p| p.y < -0.40 && p.x > after.x + 0.12));
        }
    }

    #[test]
    fn k_has_a_tall_loop_with_a_nearly_straight_downstroke() {
        let options = CursiveOptions {
            variation: 0.0,
            slant: 0.0,
            ..Default::default()
        };
        let k = layout_text_with_options("k", 0, &options).unwrap();
        let n = layout_text_with_options("n", 0, &options).unwrap();
        let min_y = |p: &[PenPoint]| p.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
        assert!(min_y(&k) < min_y(&n) * 2.3);
        let top = k.iter().position(|p| p.y == min_y(&k)).unwrap();
        let stem = &k[top..];
        let upper = stem.iter().find(|p| p.y > -0.78).unwrap();
        let lower = stem.iter().find(|p| p.y > -0.10).unwrap();
        assert!((upper.x - lower.x).abs() < 0.03);
        assert!(k[..top].iter().any(|p| p.y < -0.8 && p.x > upper.x + 0.15));
        assert!(k[..top].iter().any(|p| p.y > -0.3 && p.x < upper.x));
        assert_eq!(k.iter().filter(|p| p.pen_down == 0).count(), 1);
    }

    #[test]
    fn joins_are_continuous_across_a_range_of_hands() {
        for seed in 0..24 {
            for pair in ["In", "nk", "Co", "om", "mo", "on", "ns", "mm"] {
                let p = layout_text(pair, seed).unwrap();
                let i = p.iter().position(|p| p.letter == 1).unwrap();
                let (a, b, c) = (p[i - 2], p[i - 1], p[i]);
                assert_eq!(c.pen_down, 1);
                let u = (b.x - a.x, b.y - a.y);
                let v = (c.x - b.x, c.y - b.y);
                let cosine = (u.0 * v.0 + u.1 * v.1) / (u.0.hypot(u.1) * v.0.hypot(v.1));
                assert!(cosine > 0.95, "{pair} seed {seed}: {cosine}");
            }
        }
    }

    #[test]
    fn lifts_and_exit_height_are_independent() {
        let options = CursiveOptions {
            variation: 0.,
            ..Default::default()
        };
        let style = FrenchStyle {
            lift_before_rounds: true,
            o_exit: 0.5,
            ..Default::default()
        };
        let p = layout_french("Com", 7, &options, &style).unwrap();
        let o: Vec<_> = p.iter().filter(|p| p.letter == 1).collect();
        assert_eq!(o[0].pen_down, 0);
        assert!(o[0].y < -0.3 && o[1].x < o[0].x);
        assert!((o.last().unwrap().y + BODY * 0.5).abs() < 1e-8);
        assert_eq!(p.iter().filter(|p| p.pen_down == 0).count(), 2);
        let q = layout_text("qui", 0).unwrap();
        assert_eq!(q.iter().find(|p| p.letter == 1).unwrap().pen_down, 0);
    }

    #[test]
    fn pressure_builds_on_descents_and_speed_changes_through_turns() {
        let p = layout_text("l", 7).unwrap();
        let top = p.iter().position(|p| p.y < -0.9).unwrap();
        let average = |s: &[PenPoint]| s.iter().map(|p| p.pressure).sum::<f64>() / s.len() as f64;
        assert!(average(&p[top..]) > average(&p[..top]) + 0.2);
        let speeds: Vec<_> = p
            .windows(2)
            .map(|p| (p[1].x - p[0].x).hypot(p[1].y - p[0].y) / (p[1].time_ms - p[0].time_ms))
            .collect();
        assert!(speeds.iter().any(|s| *s < 0.003) && speeds.iter().any(|s| *s > 0.0045));
    }

    #[test]
    fn full_lowercase_inventory_is_finite_and_ordered() {
        for text in [
            "abcdefghijklmnopqrstuvwxyz",
            "àâäçéèêëîïôöùûü",
            "InkCommons Obsidian Ardoisix",
            "Il était une fois",
        ] {
            let p = layout_text(text, 765).unwrap();
            assert!(p
                .iter()
                .all(|p| p.x.is_finite() && p.y.is_finite() && p.pressure.is_finite()));
            assert!(p.windows(2).all(|p| p[1].time_ms > p[0].time_ms));
            for (i, c) in text.chars().enumerate() {
                if c != ' ' {
                    assert!(p.iter().any(|p| p.letter == i as u32 && p.pen_down == 1));
                }
            }
        }
    }

    #[test]
    fn parameters_change_only_requested_channels_and_are_reproducible() {
        let base = CursiveOptions {
            variation: 0.0,
            slant: 0.0,
            ..Default::default()
        };
        let plain = layout_text_with_options("Co", 1, &base).unwrap();
        assert_eq!(plain, layout_text_with_options("Co", 42, &base).unwrap());
        let styled = CursiveOptions {
            slant: 0.2,
            speed: 2.0,
            pressure_min: 0.3,
            pressure_max: 0.6,
            ..base
        };
        let changed = layout_text_with_options("Co", 1, &styled).unwrap();
        for (a, b) in plain.iter().zip(&changed) {
            assert!((b.x - (a.x - a.y * 0.2)).abs() < 1e-10);
            assert_eq!(b.y, a.y);
            assert!((b.time_ms * 2.0 - a.time_ms).abs() < 1e-10);
            assert!((0.3..=0.6).contains(&b.pressure));
            assert_eq!(b.pen_down, a.pen_down);
        }
        assert_eq!(
            layout_text_with_options("Co", 1, &CursiveOptions { speed: 0.0, ..base }),
            Err(LayoutError::InvalidOptions)
        );
        assert_eq!(
            layout_text_with_options(
                "Co",
                1,
                &CursiveOptions {
                    slant: f64::NAN,
                    ..base
                }
            ),
            Err(LayoutError::InvalidOptions)
        );
    }
}
