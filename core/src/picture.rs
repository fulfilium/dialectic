//! A belief drawn over time (docs/design.typ, "The picture of a belief"): what stands where, for a view that only draws.
//! A height is a share of the picture, from 0 to 1, and a width is a time.

use std::time::Duration;

use prodrome_fpl::fpl::Instant;

use crate::belief::Moved;
use crate::record::{Claim, Leaf};
use crate::scale::Likelihood;

/// The probability at the top of the picture, and one less it at the foot: beyond them a line stays at the edge.
const TOP: f64 = 0.998;

/// How high a probability stands: by its log-odds, with 0.5 in the middle. Bayes' rule adds log-odds, so a piece of
/// evidence makes a step of the same height wherever the belief stood before it.
pub fn height(p: f64) -> f64 {
    let log_odds = |p: f64| (p / (1.0 - p)).ln();
    (0.5 + log_odds(p) / (2.0 * log_odds(TOP))).clamp(0.0, 1.0)
}

/// The seven words as the scale at the side, from the least likely up, each with the height where it begins.
pub fn words() -> [(Likelihood, f64); 7] {
    Likelihood::ALL.map(|word| (word, height(word.floor())))
}

/// A belief from the day its claim was written to the instant of the reading.
#[derive(Clone, Debug)]
pub struct Picture {
    /// The instant at its left edge: the claim's first record, or its first evidence where that is dated earlier.
    pub from: Instant,
    /// The instant at its right edge.
    pub to: Instant,
    /// The belief before any evidence, and for how long it stood.
    pub first: (f64, Duration),
    /// The belief after each piece of evidence, in the order of time, and for how long it stood.
    pub steps: Vec<(f64, Duration)>,
}

impl Picture {
    /// The picture of the belief in `claim`, a claim tested directly, whose steps are `course`, read at `seen`.
    pub fn of(claim: &Claim, leaf: &Leaf, course: &[Moved], seen: Instant) -> Picture {
        let from = course.first().map_or(claim.written.at, |step| step.evidence.at.min(claim.written.at));
        let ends = course.iter().skip(1).map(|step| step.evidence.at).chain([seen]);
        let held = |from: Instant, to: Instant| {
            (to - from).to_std().expect("a course is in the order of its dates, and a reading holds nothing later")
        };
        let begin = course.first().map_or_else(|| crate::belief::held(leaf), |step| step.from);
        let first = (begin, held(from, course.first().map_or(seen, |step| step.evidence.at)));
        let steps = course.iter().zip(ends).map(|(step, end)| (step.to, held(step.evidence.at, end))).collect();
        Picture { from, to: seen, first, steps }
    }
}
