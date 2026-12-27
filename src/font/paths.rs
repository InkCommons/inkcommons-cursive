use super::{FontParams, EM};
use crate::{
    handwriting::{dynamics, high_join, plan_with_advance},
    school::LetterForms,
    FrenchHand, FrenchStyle, OrnateCapitals, PressureContrast, Writer,
};
use kurbo::Point;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Entry {
    Fresh,
    Low,
    High,
}

#[derive(Clone, Copy)]
pub(super) struct Form {
    pub ch: char,
    pub li: bool,
    pub ornate: bool,
    pub entry: Entry,
    pub terminal: bool,
    pub variant: i8,
}
impl Form {
    pub fn new(ch: char) -> Self {
        Self {
            ch,
            li: false,
            ornate: false,
            entry: Entry::Fresh,
            terminal: ch.is_lowercase(),
            variant: 0,
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Sample {
    pub xy: Point,
    pub pressure: f64,
}

pub(super) type Stroke = Vec<Sample>;
pub(super) struct Component {
    pub ch: char,
    pub bodies: Vec<Stroke>,
    pub marks: Vec<Stroke>,
}
pub(super) struct Drawing {
    pub components: Vec<Component>,
    pub advance: u16,
    pub exit: Entry,
}

// Ease the planner's endpoints into the shared anchors in font coordinates.
fn anchor(stroke: &mut Stroke, height: f64, entry: bool) {
    if entry {
        stroke.reverse()
    }
    let mut previous = stroke[0].xy;
    let delta = height - previous.y;
    let mut arc = 0.;
    for sample in stroke.iter_mut() {
        arc += sample.xy.distance(previous);
        previous = sample.xy;
        let t = 1. - arc / (0.20 * EM);
        if t <= 0. {
            break;
        }
        sample.xy.y += delta * t * t * (3. - 2. * t);
    }
    if entry {
        stroke.reverse()
    }
}

impl FontParams {
    pub(super) fn draw(&self, form: Form) -> Result<Drawing, &'static str> {
        let ch = form.ch;
        if ch.is_whitespace() {
            let factor = if matches!(ch, ' ' | '\u{a0}') {
                1.
            } else {
                0.5
            };
            return Ok(Drawing {
                advance: (EM * factor * self.pen.word_spacing).round() as u16,
                components: vec![Component {
                    ch,
                    bodies: vec![],
                    marks: vec![],
                }],
                exit: Entry::Fresh,
            });
        }
        let prefix = match form.entry {
            Entry::Fresh => "",
            Entry::Low => "l",
            Entry::High => "o",
        };
        let suffix = if form.terminal { "" } else { "l" };
        let text = format!("{prefix}{ch}{}{suffix}", if form.li { "i" } else { "" });
        let begin = prefix.len() as u32;
        let end = begin + 1 + form.li as u32;
        // An explicit ornate choice overrides a school's print default.
        // Keep the original print metrics for its plain capitals.
        let mut school = self.school_forms.then_some(self.school);
        if let Some(model) = school.as_mut().filter(|_| form.ornate) {
            model.print_capitals = false;
        }
        let forms = LetterForms {
            hand: self.hand,
            school,
            unjoined: false,
        };
        let style = FrenchStyle {
            ornate_capitals: if form.ornate {
                OrnateCapitals::Always
            } else {
                OrnateCapitals::Never
            },
            o_exit: self.join_height,
            ..Default::default()
        };
        let writer = Writer {
            pen_angle: self.nib_angle,
            ..Default::default()
        };
        let seed = u64::from(self.seed) + ch as u64 + ((form.variant + 1) as u64) * 101;
        let (mut gesture, starts) = plan_with_advance(
            &text,
            seed,
            &self.pen,
            &style,
            &forms,
            &writer,
            Default::default(),
        )
        .map_err(|_| "Unsupported glyph or options")?;
        let nib = match school.map(|s| s.contrast) {
            Some(PressureContrast::Pointed) => FrenchHand::Anglaise,
            Some(_) => FrenchHand::Ecole,
            None => self.hand,
        };
        let points = &mut gesture.points;
        dynamics(points, &self.pen, nib, writer);
        let first = points
            .iter()
            .position(|p| p.letter == begin)
            .ok_or("Missing body")?;
        let origin = if begin == 0 { 0. } else { points[first - 1].x };
        let following = points.iter().position(|p| p.letter == end);
        let joined = following.is_some_and(|i| points[i].pen_down != 0);
        let last = if form.li { 'i' } else { ch };
        let exit = if !joined {
            Entry::Fresh
        } else if high_join(school.as_ref(), last) {
            Entry::High
        } else {
            Entry::Low
        };
        let scale = self.x_height * EM / 0.42;
        let sx = scale * self.letter_width * (1. + 0.065 * f64::from(form.variant));
        // After a lift the advance stops at the pen position, not at the first
        // ink of the probe letter, whose own start would be counted twice.
        let next = match following {
            Some(i) if joined => points[i - 1].x,
            _ => starts[end as usize] * self.pen.width,
        };
        let advance = ((next - origin) * sx + EM * self.letter_spacing)
            .round()
            .max(1.) as u16;
        let height = |entry| {
            self.x_height
                * EM
                * if entry == Entry::High {
                    self.join_height
                } else if school.is_some_and(|s| s.mid_height_joins) {
                    0.5
                } else {
                    0.09
                }
        };
        let sample = |i: usize| {
            let p = points[i];
            Sample {
                xy: Point::new((p.x - origin) * sx, -p.y * scale),
                pressure: p.pressure,
            }
        };
        let mut components = Vec::new();
        for index in begin..end {
            let mut bodies: Vec<Stroke> = Vec::new();
            let mut marks: Vec<Stroke> = Vec::new();
            for (i, p) in points.iter().enumerate().filter(|(_, p)| p.letter == index) {
                let target = if gesture.marks.iter().any(|m| m.range.contains(&i)) {
                    &mut marks
                } else {
                    &mut bodies
                };
                if p.pen_down == 0 {
                    target.push(Vec::new())
                } else if target.is_empty() {
                    target.push(vec![sample(i - 1)])
                }
                target.last_mut().unwrap().push(sample(i));
            }
            if bodies.is_empty() {
                return Err("Missing stroke");
            }
            if index == begin && begin != 0 {
                anchor(&mut bodies[0], height(form.entry), false)
            }
            if index + 1 == end && joined {
                anchor(bodies.last_mut().unwrap(), height(exit), true)
            }
            components.push(Component {
                ch: if index == begin { ch } else { 'i' },
                bodies,
                marks,
            });
        }
        Ok(Drawing {
            components,
            advance,
            exit,
        })
    }
}

// Iterative Douglas-Peucker. For a variable-width centerline preserve
// pressure extrema too, even on a perfectly straight stem.
pub(super) fn simplify<T: Copy>(
    points: &[T],
    tolerance: f64,
    sample: impl Fn(T) -> (Point, f64),
) -> Vec<T> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut out = vec![points[0]];
    let mut pending = vec![(0, points.len() - 1)];
    while let Some((a, b)) = pending.pop() {
        let (start, r0) = sample(points[a]);
        let (end, r1) = sample(points[b]);
        let line = end - start;
        let norm = line.hypot2().max(1e-12);
        let mut max = tolerance * tolerance;
        let mut split = None;
        for (i, &item) in points.iter().enumerate().take(b).skip(a + 1) {
            let (xy, r) = sample(item);
            let d = xy - start;
            let t = (d.dot(line) / norm).clamp(0., 1.);
            let error = (d - line * t).hypot2() + (r - r0 - t * (r1 - r0)).powi(2);
            if error > max {
                split = Some(i);
                max = error
            }
        }
        if let Some(i) = split {
            pending.push((i, b));
            pending.push((a, i))
        } else {
            out.push(points[b])
        }
    }
    out
}

impl Drawing {
    pub fn record(&self, id: u16, out: &mut Vec<u8>) -> Result<(), &'static str> {
        let word = |out: &mut Vec<u8>, n: usize| out.extend((n as u16).to_be_bytes());
        word(out, id as usize);
        word(out, self.components.len());
        for component in &self.components {
            let reduce = |s: &Stroke| {
                simplify(&s.iter().map(|p| p.xy).collect::<Vec<_>>(), 0.45, |pt| {
                    (pt, 0.)
                })
            };
            let bodies: Vec<_> = component.bodies.iter().map(reduce).collect();
            let mut marks = Vec::new();
            for stroke in &component.marks {
                for pair in reduce(stroke).windows(2) {
                    marks.extend_from_slice(pair)
                }
            }
            if bodies.len() > 8
                || bodies.iter().map(Vec::len).sum::<usize>() > 1024
                || marks.len() > 8
            {
                return Err("Gesture exceeds ICgs sample limit");
            }
            out.extend((component.ch as u32).to_be_bytes());
            word(out, bodies.first().map_or(0, Vec::len));
            word(out, marks.len() / 2);
            let samples = |out: &mut Vec<u8>, points: &[Point]| {
                for p in points {
                    for v in [p.x, p.y] {
                        if v.abs() > 2. * EM {
                            return Err("Gesture exceeds two em. Reduce width or x-height");
                        }
                        out.extend((v.round() as i16).to_be_bytes());
                    }
                }
                Ok(())
            };
            if let Some(body) = bodies.first() {
                samples(out, body)?
            }
            samples(out, &marks)?;
            word(out, bodies.len().saturating_sub(1));
            for body in bodies.iter().skip(1) {
                word(out, body.len());
                samples(out, body)?
            }
        }
        Ok(())
    }
}
