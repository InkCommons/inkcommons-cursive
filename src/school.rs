//! Independent choices for French school cursive. Distances are in x-heights.
use crate::{CursiveOptions, FrenchHand};

/// Height of the approach stroke at a fresh start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeadIn {
    Baseline,
    MidHeight,
    None,
    /// Start m, n, p, v, w and z at half the body height and other approaches on the baseline.
    Ecole,
}

/// A continuous loop or a corner at the start of the eye.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EForm {
    Looped,
    Broken,
}

/// A rising point with a shoulder, or a print-like stem and arch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RForm {
    Cursive,
    Script,
}

/// The closed cursive s may keep its exit even at a word boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SForm {
    /// Closed bowl with a connecting stroke even at word end.
    Closed,
    /// Closed bowl with a connecting stroke only inside a word.
    DropFinalExit,
    /// École's open bowl with a connecting stroke only inside a word.
    Open,
    /// Print-like s.
    Script,
}

/// Choose the descending z independently of the shape of g, j and y.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZForm {
    Looped,
    Script,
}

/// Recommended pressure range and response to stroke direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PressureContrast {
    Monoline,
    Light,
    Pointed,
}

/// Ruling targets measured from the baseline, before pen variation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SchoolProportions {
    /// Height of b, f, h, k and l (1 to 5).
    pub upper_height: f64,
    /// Positive depth of descenders, including p and q (0.25 to 4).
    pub lower_depth: f64,
    /// Height of the t stem (1 to 5).
    pub t_height: f64,
    /// Height of the d stem (1 to 5).
    pub d_height: f64,
}

impl SchoolProportions {
    pub(crate) fn valid(self) -> bool {
        [self.upper_height, self.t_height, self.d_height]
            .into_iter()
            .all(|h| (1.0..=5.).contains(&h))
            && (0.25..=4.).contains(&self.lower_depth)
    }
}

/// Editable school model. Defaults to [`FrenchHand::Ecole`].
/// Use [`FrenchHand::school_features`] to start from another preset and
/// [`crate::layout_school`] to draw the result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SchoolFeatures {
    /// Approach after a lift. A joined stroke starts at the preceding exit.
    pub lead_in: LeadIn,
    /// Base letters that start directly on their bowl, even with a lead-in.
    pub no_lead_in_before: &'static str,
    /// Bring exits to half the body height instead of alternating low and high.
    pub mid_height_joins: bool,
    /// Small turns on b, v, w and cursive r and s.
    pub eyelets: bool,
    /// Loops above the body on b, f, h, k and l.
    pub upper_loops: bool,
    /// Put a corner at the approach to the upper loop on b, f, h and l.
    pub broken_upper_loops: bool,
    /// Loops below the baseline on f, g, j and y. Without loops above or
    /// below, f starts with a hook at the t height and ends with its bar,
    /// a separate stroke from which the next letter joins.
    pub lower_loops: bool,
    /// End unlooped g, j and y with a left hook, and f without any loop.
    pub lower_hook: bool,
    /// Shape of e, including accented forms.
    pub e_form: EForm,
    /// Shoulder or script r.
    pub r_form: RForm,
    /// Shape and word-final exit of s.
    pub s_form: SForm,
    /// Descending or script z.
    pub z_form: ZForm,
    /// Restart before o, a, c, d, g, x, q and their relatives.
    pub lift_before_rounds: bool,
    /// Defer supplementary strokes to the word boundary instead of the next lift.
    pub marks_after_word: bool,
    /// Base letters that end the current stroke even within a word.
    pub no_join_after: &'static str,
    /// Allow capitals with a connecting stroke to join the following lowercase.
    pub join_capitals: bool,
    /// Use simple capitals throughout.
    pub print_capitals: bool,
    /// Horizontal shear, from -0.5 to 0.5. For 10° use `10_f64.to_radians().tan()`.
    pub slant: f64,
    /// Synthetic contrast between upstrokes and downstrokes.
    pub contrast: PressureContrast,
    /// Optional ruling. Without one, retain the original freehand proportions.
    pub proportions: Option<SchoolProportions>,
}

impl Default for SchoolFeatures {
    fn default() -> Self {
        Self {
            lead_in: LeadIn::Ecole,
            no_lead_in_before: "acdgoxqœæ",
            mid_height_joins: false,
            eyelets: false,
            upper_loops: true,
            broken_upper_loops: false,
            lower_loops: true,
            lower_hook: false,
            e_form: EForm::Looped,
            r_form: RForm::Cursive,
            s_form: SForm::Open,
            z_form: ZForm::Looped,
            lift_before_rounds: true,
            marks_after_word: true,
            no_join_after: "",
            join_capitals: true,
            print_capitals: false,
            slant: 0.04,
            contrast: PressureContrast::Light,
            proportions: None,
        }
    }
}

impl SchoolFeatures {
    /// École for ruled paper, with one interline per lowercase body.
    /// Full loops occupy three interlines above and two below the baseline.
    /// Compact loops occupy two above and one below. Block capitals lift
    /// before the next lowercase letter.
    pub fn lined(compact: bool, block: bool) -> Self {
        let upper_height = if compact { 2. } else { 3. };
        let stem = if compact { 1.5 } else { 2. };
        Self {
            proportions: Some(SchoolProportions {
                upper_height,
                lower_depth: upper_height - 1.,
                t_height: stem,
                d_height: stem,
            }),
            print_capitals: block,
            join_capitals: !block,
            ..Self::default()
        }
    }

    /// Model B's f: a hook at the top, a stem with the left hook of g, j and
    /// y, then the bar as a second stroke that carries the join.
    pub(crate) fn hooked_f(&self) -> bool {
        !self.upper_loops && !self.lower_loops
    }

    pub(crate) fn entry(&self, base: char) -> LeadIn {
        if self.no_lead_in_before.contains(base) {
            LeadIn::None
        } else if self.lead_in == LeadIn::Ecole {
            match base {
                'm' | 'n' | 'p' | 'v' | 'w' | 'z' => LeadIn::MidHeight,
                _ => LeadIn::Baseline,
            }
        } else {
            self.lead_in
        }
    }

    /// Recommended pen for this model. Explicit pen settings can override it.
    pub fn pen(&self) -> CursiveOptions {
        let (pressure_min, pressure_max) = match self.contrast {
            PressureContrast::Monoline => (0.55, 0.55),
            PressureContrast::Light => (0.43, 0.70),
            PressureContrast::Pointed => (0.04, 0.98),
        };
        CursiveOptions {
            slant: self.slant,
            variation: if self.mid_height_joins { 0. } else { 0.32 },
            speed: 0.92,
            pressure_min,
            pressure_max,
            ..Default::default()
        }
    }
}

/// Named and customized runs share the same planner and base glyphs.
pub(crate) struct LetterForms {
    pub hand: FrenchHand,
    pub school: Option<SchoolFeatures>,
    /// Letters standing on their own, as a formula writes units: no exit
    /// stroke is added after the last letter of a word.
    pub unjoined: bool,
}

impl From<FrenchHand> for LetterForms {
    fn from(hand: FrenchHand) -> Self {
        Self {
            hand,
            school: hand.school_features(),
            unjoined: false,
        }
    }
}

impl FrenchHand {
    /// Editable traits of a school hand. Other writing traditions return None.
    pub fn school_features(self) -> Option<SchoolFeatures> {
        let seyes = SchoolProportions {
            upper_height: 3.,
            lower_depth: 2.,
            t_height: 2.,
            d_height: 2.,
        };
        // The 10/8/10 ruling gives 1.25 units on either side of the body.
        let ministry = SchoolProportions {
            upper_height: 2.25,
            lower_depth: 1.25,
            t_height: 1.625,
            d_height: 2.25,
        };
        let upright = SchoolFeatures {
            lead_in: LeadIn::Baseline,
            join_capitals: false,
            marks_after_word: false,
            slant: 0.,
            contrast: PressureContrast::Monoline,
            ..Default::default()
        };
        Some(match self {
            Self::Ecole => SchoolFeatures::default(),
            Self::Anglaise1900 | Self::Traditionnelle => {
                let traditional = SchoolFeatures {
                    eyelets: true,
                    s_form: SForm::Closed,
                    proportions: Some(seyes),
                    ..upright
                };
                if self == Self::Anglaise1900 {
                    SchoolFeatures {
                        slant: 0.45,
                        contrast: PressureContrast::Pointed,
                        lift_before_rounds: false,
                        no_lead_in_before: "",
                        ..traditional
                    }
                } else {
                    traditional
                }
            }
            Self::Eduscol2013A => SchoolFeatures {
                lead_in: LeadIn::MidHeight,
                no_lead_in_before: "acdg",
                mid_height_joins: true,
                broken_upper_loops: true,
                s_form: SForm::DropFinalExit,
                e_form: EForm::Broken,
                print_capitals: true,
                proportions: Some(ministry),
                ..upright
            },
            Self::Eduscol2013B => SchoolFeatures {
                lead_in: LeadIn::None,
                upper_loops: false,
                lower_loops: false,
                lower_hook: true,
                e_form: EForm::Broken,
                r_form: RForm::Script,
                s_form: SForm::Script,
                z_form: ZForm::Script,
                no_join_after: "gjy",
                lift_before_rounds: false,
                print_capitals: true,
                proportions: Some(ministry),
                ..upright
            },
            _ => return None,
        })
    }
}
