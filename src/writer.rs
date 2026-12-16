//! Optional, illustrative writing gestures, separate from a calligraphic style.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Handedness {
    #[default]
    Right,
    Left,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HandPosition {
    #[default]
    Below,
    Beside,
    Above,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Crossbar {
    /// Compare two possible ways of crossing a lowercase t.
    #[default]
    Auto,
    LeftToRight,
    RightToLeft,
}

/// Both angles are clockwise degrees. The paper rotates on the desk and
/// the pen rotates relative to the selected posture. Coordinates stay on
/// the page so letter slant is independent of the desk setup.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Writer {
    pub handedness: Handedness,
    pub position: HandPosition,
    pub crossbar: Crossbar,
    pub paper_rotation: f64,
    pub pen_angle: f64,
}

impl Writer {
    pub fn reverse_t(self) -> bool {
        match self.crossbar {
            Crossbar::Auto => self.handedness == Handedness::Left,
            Crossbar::RightToLeft => true,
            Crossbar::LeftToRight => false,
        }
    }

    pub(crate) fn valid(self) -> bool {
        (-90.0..=90.0).contains(&self.paper_rotation) && (-180.0..=180.0).contains(&self.pen_angle)
    }

    // Schematic positions for the animated pen, not population averages.
    fn posture_offset(self) -> f64 {
        let angle = match self.position {
            HandPosition::Below => 0.,
            HandPosition::Beside => -45.,
            HandPosition::Above => -90.,
        };
        match self.handedness {
            Handedness::Right => angle,
            Handedness::Left => -angle,
        }
    }

    pub(crate) fn nib_rotation(self) -> f64 {
        self.posture_offset() + self.pen_angle - self.paper_rotation
    }

    /// Direction from nib to grip in the page frame, clockwise from +x.
    pub fn grip_angle(self) -> f64 {
        let home = match self.handedness {
            Handedness::Right => 45.,
            Handedness::Left => 135.,
        };
        home + self.nib_rotation()
    }

    /// Shared ID mapping for the WebAssembly bridge and C API.
    pub fn from_ids(
        side: u32,
        position: u32,
        crossbar: u32,
        paper_rotation: f64,
        pen_angle: f64,
    ) -> Option<Self> {
        let writer = Self {
            handedness: *[Handedness::Right, Handedness::Left].get(side as usize)?,
            position: *[
                HandPosition::Below,
                HandPosition::Beside,
                HandPosition::Above,
            ]
            .get(position as usize)?,
            crossbar: *[Crossbar::Auto, Crossbar::LeftToRight, Crossbar::RightToLeft]
                .get(crossbar as usize)?,
            paper_rotation,
            pen_angle,
        };
        writer.valid().then_some(writer)
    }
}
