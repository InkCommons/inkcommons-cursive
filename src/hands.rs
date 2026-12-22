//! Named interpretations, not a calendar of mandatory handwriting changes.
use crate::CursiveOptions;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum FrenchHand {
    #[default]
    Connected = 0,
    Everyday = 1,
    Anglaise = 2,
    Ronde = 3,
    Manuscript = 4,
    /// Approximation informed by Éduscol 2020, Dumont and Marelle.
    Ecole = 5,
    Anglaise1900 = 6,
    Traditionnelle = 7,
    /// Approximation of DGESCO 2013 Écriture A.
    Eduscol2013A = 8,
    /// Approximation of DGESCO 2013 Écriture B.
    Eduscol2013B = 9,
}

impl FrenchHand {
    /// All hands in stable ABI order.
    pub const ALL: [Self; 10] = [
        Self::Connected,
        Self::Everyday,
        Self::Anglaise,
        Self::Ronde,
        Self::Manuscript,
        Self::Ecole,
        Self::Anglaise1900,
        Self::Traditionnelle,
        Self::Eduscol2013A,
        Self::Eduscol2013B,
    ];

    /// Decode the numeric ID used by C and WebAssembly.
    pub fn from_id(id: u32) -> Option<Self> {
        Self::ALL.get(id as usize).copied()
    }

    /// Stable spelling shared with the Python wrapper.
    pub fn name(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Everyday => "everyday",
            Self::Anglaise => "anglaise",
            Self::Ronde => "ronde",
            Self::Manuscript => "manuscript",
            Self::Ecole => "ecole",
            Self::Anglaise1900 => "anglaise-1900",
            Self::Traditionnelle => "traditionnelle",
            Self::Eduscol2013A => "eduscol-2013-a",
            Self::Eduscol2013B => "eduscol-2013-b",
        }
    }

    /// Look up a hand by its case-sensitive name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|hand| hand.name() == name)
    }

    /// Pen settings can be edited independently of the actual letter forms.
    pub fn pen(self) -> CursiveOptions {
        let (width, slant, variation, speed, pressure_min, pressure_max) = match self {
            Self::Connected => return CursiveOptions::default(),
            Self::Everyday => (1.07, 0.075, 1.53, 1.31, 0.29, 0.52),
            Self::Anglaise => (0.85, 0.50, 0.48, 0.87, 0.04, 0.98),
            Self::Ronde => (1.13, 0.0, 0.29, 0.79, 0.09, 1.0),
            Self::Manuscript => (0.83, 0.20, 1.02, 0.93, 0.07, 0.78),
            _ => return self.school_features().unwrap().pen(),
        };
        CursiveOptions {
            width,
            slant,
            variation,
            speed,
            pressure_min,
            pressure_max,
            ..Default::default()
        }
    }

    // Directional ink weight. The broad edge in ronde darkens both sides
    // of an oval. The pointed pen in anglaise releases on the upstroke.
    pub(crate) fn weight(self, (dx, dy): (f64, f64)) -> f64 {
        match self {
            Self::Ronde => (0.925 * dy - 0.38 * dx).abs().powf(1.65),
            Self::Anglaise | Self::Anglaise1900 => (dy - 0.08 * dx).clamp(0., 1.).powf(2.35),
            Self::Manuscript => (0.72 * dy + 0.69 * dx).abs().powi(3),
            _ => (dy - 0.18 * dx).clamp(0., 1.).powf(1.35),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout_french_hand, layout_text, FrenchStyle};

    #[test]
    fn hand_changes_paths_even_with_identical_pen_settings() {
        let options = CursiveOptions {
            variation: 0.,
            slant: 0.,
            ..Default::default()
        };
        let paths: Vec<_> = FrenchHand::ALL
            .into_iter()
            .map(|hand| {
                layout_french_hand("InkCommons", 7, &options, &FrenchStyle::default(), hand)
                    .unwrap()
                    .into_iter()
                    .map(|p| (p.x, p.y))
                    .collect::<Vec<_>>()
            })
            .collect();
        for (i, p) in paths.iter().enumerate() {
            assert!(!paths[..i].contains(p));
        }
    }

    #[test]
    fn hands_preserve_stroke_order_and_pen_limits() {
        for (id, hand) in FrenchHand::ALL.into_iter().enumerate() {
            assert_eq!(FrenchHand::from_id(id as u32), Some(hand));
            assert_eq!(FrenchHand::from_name(hand.name()), Some(hand));
            let options = hand.pen();
            for text in [
                "InkCommons",
                "Il était une fois",
                "abcdefghijklmnopqrstuvwxyz àâäçéèêëîïôöùûü",
                "Obsidian Ardoisix La plume",
            ] {
                let p =
                    layout_french_hand(text, 7, &options, &FrenchStyle::default(), hand).unwrap();
                assert!(p.windows(2).all(|w| w[1].time_ms > w[0].time_ms));
                assert!(p.iter().all(|p| p.x.is_finite()
                    && p.y.is_finite()
                    && (options.pressure_min..=options.pressure_max).contains(&p.pressure)));
                if text == "InkCommons" {
                    let starts: Vec<_> = p
                        .iter()
                        .filter(|p| p.pen_down == 0)
                        .map(|p| p.letter)
                        .collect();
                    let expected: &[u32] = match hand {
                        // The ornate I in École ends with a left foot before n.
                        FrenchHand::Ecole => &[0, 1, 3, 4, 7],
                        FrenchHand::Anglaise1900 => &[0, 1, 3, 4],
                        FrenchHand::Traditionnelle => &[0, 1, 3, 4, 7],
                        FrenchHand::Eduscol2013A => &[0, 0, 0, 1, 3, 4, 7],
                        FrenchHand::Eduscol2013B => &[0, 0, 0, 1, 3, 4],
                        _ => &[0, 3],
                    };
                    assert_eq!(starts, expected);
                }
                if hand == FrenchHand::Connected {
                    assert_eq!(p, layout_text(text, 7).unwrap());
                }
            }
        }
        assert_eq!(FrenchHand::from_id(10), None);
    }

    #[test]
    fn broad_edge_shades_both_sides_of_a_round() {
        let up = (0., -1.);
        let down = (0., 1.);
        assert_eq!(FrenchHand::Ronde.weight(up), FrenchHand::Ronde.weight(down));
        assert!(FrenchHand::Ronde.weight(up) > 0.8);
        assert!(FrenchHand::Anglaise.weight(up) < 0.01);
        assert!(FrenchHand::Anglaise.weight(down) > 0.95);
    }
}
