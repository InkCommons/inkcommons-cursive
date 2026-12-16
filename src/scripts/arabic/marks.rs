//! Detached strokes for one connected group. Work in the same frame as
//! the skeleton, before slant and variation are applied to the whole run.
use super::{draw, Pen, Unit, SCALE};
use crate::PenPoint;

pub(super) fn supported(c: char) -> bool {
    matches!(c, '\u{64b}'..='\u{652}' | '\u{670}')
}

pub(super) struct Pending<'a> {
    cluster: &'a [Unit],
    x: f64,
    center: f64,
    dots: &'static str,
    top: f64,
    bottom: f64,
}

impl<'a> Pending<'a> {
    pub(super) fn new(
        cluster: &'a [Unit],
        x: f64,
        center: f64,
        dots: &'static str,
        body: &[PenPoint],
    ) -> Self {
        let mut pending = Self {
            cluster,
            x,
            center: x + center * SCALE,
            dots,
            top: -5. * SCALE,
            bottom: 0.,
        };
        pending.include(body);
        pending
    }

    // Clear the actual ascender, descender and dots of this contextual form.
    fn include(&mut self, ink: &[PenPoint]) {
        if self.cluster.len() > 1 {
            for p in ink {
                self.top = self.top.min(p.y);
                self.bottom = self.bottom.max(p.y);
            }
        }
    }

    fn vocalize(&mut self, pen: &mut Pen, c: char) {
        // Paths are centered at x=0 with y increasing from top to bottom.
        let (height, path) = match c {
            '\u{64b}' | '\u{64d}' => (4., "2 0 -2 1.5;2 2.5 -2 4"), // fathatan, kasratan
            '\u{64c}' => (5., "2 2 c 0 3 0 0 2 0 q 4 2 0 5;-1 0 q -3 1 -2 3"), // dammatan
            '\u{64e}' | '\u{650}' => (1.5, "2 0 -2 1.5"),           // fatha, kasra
            '\u{64f}' => (5., "1 2.5 c -2 3 -2 0 0 0 c 3 0 2 4 -2 5"), // damma
            '\u{651}' => (3., "2 0 q 2.5 4 0 2 0 0.5 q 0 3 -2 3 q -3 3 -2.5 1"), // shadda
            '\u{652}' => (3., "0 0 c 2 0 2 3 0 3 c -2 3 -2 0 0 0"), // sukun
            '\u{670}' => (5., "0 0 0.5 5"),                         // superscript alef
            _ => unreachable!("validated Arabic combining mark"),
        };
        let gap = 2.5 * SCALE;
        let y = if matches!(c, '\u{64d}' | '\u{650}') {
            let y = self.bottom + gap;
            self.bottom = y + height * SCALE;
            y
        } else {
            self.top -= gap + height * SCALE;
            self.top
        };
        draw(
            pen,
            path,
            self.cluster[0].at,
            |a, b| (self.center + a * SCALE, y + b * SCALE),
            false,
        );
    }
}

pub(super) fn finish(pen: &mut Pen, pending: &mut Vec<Pending<'_>>) {
    for mark in pending.iter_mut().filter(|m| !m.dots.is_empty()) {
        let start = pen.points.len();
        draw(
            pen,
            mark.dots,
            mark.cluster[0].at,
            |a, b| (mark.x + a * SCALE, (b - 10.) * SCALE),
            false,
        );
        mark.include(&pen.points[start..]);
    }
    for mut mark in pending.drain(..) {
        // Canonical order puts vowels before shadda. Write shadda nearest
        // the body, even if the input used the opposite order.
        let vowels = &mark.cluster[1..];
        let shadda = |u: &&Unit| u.c == '\u{651}';
        for u in vowels
            .iter()
            .filter(shadda)
            .chain(vowels.iter().filter(|u| !shadda(u)))
        {
            mark.vocalize(pen, u.c);
        }
    }
}
