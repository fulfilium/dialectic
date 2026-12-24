//! A belief drawn over time (docs/design.typ, "The picture of a belief"): what stands where, for a view that only draws.
//! Both axes are shares of the picture, from 0 to 1.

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

/// The seven words as the scale at the side, from the least likely up, each with the heights where it begins and ends.
pub fn words() -> [(Likelihood, f64, f64); 7] {
    Likelihood::ALL.map(|word| {
        let next = Likelihood::ALL.iter().find(|other| **other > word);
        (word, height(word.floor()), next.map_or(1.0, |next| height(next.floor())))
    })
}

/// A belief from the day its claim was written to the instant of the reading.
#[derive(Clone, Debug)]
pub struct Picture<'a> {
    /// The instant at its left edge: the claim's first record, or its first evidence where that is dated earlier.
    pub from: Instant,
    /// The instant at its right edge.
    pub to: Instant,
    /// The level stretches of the line, in the order of time. The first is the prior.
    pub stretches: Vec<Stretch<'a>>,
}

/// The belief between two pieces of evidence.
#[derive(Clone, Copy, Debug)]
pub struct Stretch<'a> {
    /// The piece it begins with, or none for the prior.
    pub step: Option<&'a Moved>,
    /// The belief.
    pub belief: f64,
    /// Where it ends in time. It begins where the one before it ends, and the last ends at 1.
    pub until: f64,
}

impl<'a> Picture<'a> {
    /// The picture of the belief in `claim`, a claim tested directly, whose steps are `course`, read at `seen`.
    pub fn of(claim: &Claim, leaf: &Leaf, course: &'a [Moved], seen: Instant) -> Picture<'a> {
        let from = course.first().map_or(claim.written.at, |step| step.evidence.at.min(claim.written.at));
        let since = |at: Instant| (at - from).num_milliseconds() as f64;
        let share = |at: Instant| if since(seen) == 0.0 { 0.0 } else { since(at) / since(seen) };
        let ends = course.iter().map(|step| share(step.evidence.at)).chain([1.0]);
        let begin = course.first().map_or_else(|| crate::belief::held(leaf), |step| step.from);
        let levels = [(None, begin)].into_iter().chain(course.iter().map(|step| (Some(step), step.to)));
        let stretches = levels.zip(ends).map(|((step, belief), until)| Stretch { step, belief, until }).collect();
        Picture { from, to: seen, stretches }
    }
}
