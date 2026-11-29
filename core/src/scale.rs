//! The fixed scales a belief is written and reported on: the coarse likelihood ratios, the IPCC's likelihood words and
//! its confidence words (docs/design.typ, "Belief and confidence").

use std::fmt;

/// The ratios of the coarse scale, from strongest against to strongest for. `Step(k)` is `RATIOS[k + 4]`.
pub const RATIOS: [f64; 9] = [1.0 / 100.0, 1.0 / 20.0, 1.0 / 5.0, 1.0 / 2.0, 1.0, 2.0, 5.0, 20.0, 100.0];

/// The ratios as they are written, in a command and in a stored record: `LABELS[k]` names `RATIOS[k]`.
pub const LABELS: [&str; 9] = ["1/100", "1/20", "1/5", "1/2", "1", "2", "5", "20", "100"];

/// A step of the coarse ratio scale: 0 is a ratio of 1, 4 is 100 and -4 is 1/100.
///
/// A ratio typed by hand must be one of these, written as in [`LABELS`]. A ratio the tool computes from two registered
/// probabilities is rounded to the nearest step in log space, against false precision.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Step(i8);

impl Step {
    /// The step written `label`, one of [`LABELS`].
    pub fn written(label: &str) -> Option<Step> {
        LABELS.iter().position(|l| *l == label).map(|k| Step(k as i8 - 4))
    }

    /// How the step is written.
    pub fn label(self) -> &'static str {
        LABELS[(self.0 + 4) as usize]
    }

    /// The step nearest to `ratio` in log space. A ratio beyond 100 or below 1/100 takes the end of the scale.
    pub fn nearest(ratio: f64) -> Step {
        let distance = |s: &Step| (s.ratio().ln() - ratio.ln()).abs();
        (-4..=4).map(Step).min_by(|a, b| distance(a).total_cmp(&distance(b))).expect("the scale has nine steps")
    }

    /// The ratio of this step.
    pub fn ratio(self) -> f64 {
        RATIOS[(self.0 + 4) as usize]
    }

    /// This step moved `k` steps toward a ratio of 1, stopping there: how a paper from another scope is discounted.
    pub fn toward_one(self, k: u8) -> Step {
        let k = k as i8;
        Step(self.0.signum() * (self.0.abs() - k).max(0))
    }
}

/// The IPCC's seven core likelihood terms (Mastrandrea et al., 2010), each read as the narrowest that applies, so that
/// they partition [0, 1].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Likelihood {
    /// 0 to 1%.
    ExceptionallyUnlikely,
    /// 1 to 10%.
    VeryUnlikely,
    /// 10 to 33%.
    Unlikely,
    /// 33 to 66%.
    AboutAsLikelyAsNot,
    /// 66 to 90%.
    Likely,
    /// 90 to 99%.
    VeryLikely,
    /// 99 to 100%.
    VirtuallyCertain,
}

impl Likelihood {
    /// Every term, from the least likely up.
    pub const ALL: [Likelihood; 7] = [
        Likelihood::ExceptionallyUnlikely,
        Likelihood::VeryUnlikely,
        Likelihood::Unlikely,
        Likelihood::AboutAsLikelyAsNot,
        Likelihood::Likely,
        Likelihood::VeryLikely,
        Likelihood::VirtuallyCertain,
    ];

    /// The lowest probability at which this term is the narrowest that applies.
    pub fn floor(self) -> f64 {
        match self {
            Likelihood::ExceptionallyUnlikely => 0.0,
            Likelihood::VeryUnlikely => 0.01,
            Likelihood::Unlikely => 0.10,
            Likelihood::AboutAsLikelyAsNot => 0.33,
            Likelihood::Likely => 0.66,
            Likelihood::VeryLikely => 0.90,
            Likelihood::VirtuallyCertain => 0.99,
        }
    }

    /// The term for a probability in [0, 1].
    pub fn of(p: f64) -> Likelihood {
        *Likelihood::ALL.iter().rev().find(|w| p >= w.floor()).unwrap_or(&Likelihood::ExceptionallyUnlikely)
    }
}

impl fmt::Display for Likelihood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Likelihood::ExceptionallyUnlikely => "exceptionally unlikely",
            Likelihood::VeryUnlikely => "very unlikely",
            Likelihood::Unlikely => "unlikely",
            Likelihood::AboutAsLikelyAsNot => "about as likely as not",
            Likelihood::Likely => "likely",
            Likelihood::VeryLikely => "very likely",
            Likelihood::VirtuallyCertain => "virtually certain",
        })
    }
}

/// The IPCC's five confidence qualifiers, which dialectic computes from GRADE's rating (`grade`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    /// GRADE's very low.
    VeryLow,
    /// GRADE's low.
    Low,
    /// GRADE's moderate.
    Medium,
    /// GRADE's high.
    High,
    /// GRADE's high, also upgraded.
    VeryHigh,
}

impl fmt::Display for Confidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(match self {
            Confidence::VeryLow => "very low",
            Confidence::Low => "low",
            Confidence::Medium => "medium",
            Confidence::High => "high",
            Confidence::VeryHigh => "very high",
        })
    }
}
