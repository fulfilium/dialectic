//! What a reading says in sentences, for a reader who has not read the design note. A program reads the numbers in
//! `Weighed`; a person reads these.

use prodrome_fpl::fpl::Instant;

use crate::belief::Moved;
use crate::bounds::Interval;
use crate::record::{Prior, Source};
use crate::rows::Of;
use crate::scale::Likelihood;
use crate::weighed::Numbers;
use crate::worth::OpenTest;

/// A probability with two decimals. No evidence makes a belief 0 or 1, so one that would round to either is said as a
/// bound.
pub fn chance(p: f64) -> String {
    match format!("{p:.2}").as_str() {
        "0.00" => "below 0.01".into(),
        "1.00" => "above 0.99".into(),
        said => said.into(),
    }
}

/// How sure we are: the IPCC's word with its number, or the two ends where the belief is only an interval.
pub fn sure(belief: Interval) -> String {
    match belief.point {
        Some(p) => sentence(&format!("{}, {}", Likelihood::of(p), chance(p))),
        None => sentence(&range(belief)),
    }
}

/// The two ends of an interval, which can be 0 and 1.
fn range(belief: Interval) -> String {
    format!("between {:.2} and {:.2}", belief.low, belief.high)
}

/// The day of `at`, with its year where that is not the year of `seen`, the instant of the reading.
pub fn day(at: Instant, seen: Instant) -> String {
    let year = |at: Instant| at.format("%Y").to_string();
    at.format(if year(at) == year(seen) { "%-d %B" } else { "%-d %B %Y" }).to_string()
}

/// What the instant of a reading says. A store without a record is read at the least instant.
pub fn as_of(at: Instant) -> String {
    if at == Instant::MIN {
        "The store holds no record".into()
    } else {
        at.format("As of %-d %B %Y at %H:%M").to_string()
    }
}

/// What came out, and what it did to the belief: "The run on 1 December came out against it: from 0.70 to 0.62."
pub fn step(step: &Moved, seen: Instant) -> String {
    let log = step.ratio.ln();
    let way = if log > 0.0 {
        "came out for it"
    } else if log < 0.0 {
        "came out against it"
    } else {
        "says nothing either way"
    };
    let (from, to) = (chance(step.from), chance(step.to));
    let moved = if from == to { format!(" and leaves it at {to}") } else { format!(": from {from} to {to}") };
    sentence(&format!("{} {way}{moved}.", piece(step, seen)))
}

/// How far a claim's evidence took its belief from its prior: "0.50 to 0.77 by 3 results, last 1 December".
pub fn moves(steps: &Of<Moved>, seen: Instant) -> String {
    let by = match steps.rest.len() {
        0 => piece(&steps.first, seen),
        more => format!("{} results, last {}", more + 1, day(steps.first.evidence.at, seen)),
    };
    let (from, to) = (chance(steps.from()), chance(steps.to()));
    if from == to { format!("Still {to} after {by}") } else { format!("{from} to {to} by {by}") }
}

fn piece(step: &Moved, seen: Instant) -> String {
    let what = match step.evidence.source {
        Source::Prediction(_) => "the run",
        Source::Reading(_) => "the observation",
        Source::Paper(..) => "the paper read",
    };
    format!("{what} on {}", day(step.evidence.at, seen))
}

/// What stands beside a belief: how good its evidence is, whether it would hold where nobody has looked, and what it is
/// worth to the goal.
pub fn standing(numbers: &Numbers) -> String {
    let next = match numbers.next.point {
        Some(p) => chance(p),
        None => range(numbers.next),
    };
    let goal = match numbers.usefulness {
        0.0 => "The goal does not depend on it.".to_owned(),
        useful if hardly(useful) => "The goal hardly depends on it.".to_owned(),
        useful => format!("It is worth {useful:.2} to the goal."),
    };
    format!(
        "Our confidence in the evidence is {}. Where nobody has tried it yet, its chance is {next}. {goal}",
        numbers.confidence
    )
}

/// Where a belief began.
pub fn prior(prior: &Prior) -> String {
    format!("It began at {}, set by {}.", chance(prior.p), prior.by)
}

/// The test of a claim that is worth the most, and how many others are open.
pub fn test(tests: &Of<OpenTest>) -> String {
    let OpenTest { evidence, movement, .. } = &tests.first;
    let run = if hardly(*movement) {
        format!("Run \"{}\", which should hardly move it", evidence.id)
    } else {
        format!("Run \"{}\" to move it by about {movement:.2}", evidence.id)
    };
    let others = match tests.rest.len() {
        0 => String::new(),
        more => format!("; {more} more open"),
    };
    run + &others
}

/// What a test tells apart: the chance that its line holds if the claim is true, and if its rival is.
pub fn line(test: &OpenTest) -> String {
    let (held, rival) = test.held_if;
    format!("Its line holds with {held:.2} if this is true, and with {rival:.2} if instead {}", test.rival)
}

/// Whether a number rounds to 0 in two decimals.
fn hardly(x: f64) -> bool {
    x < 0.005
}

/// `words` as a sentence begins: with a capital, unless the first word has one already, as "pH" does.
pub fn sentence(words: &str) -> String {
    let first = words.split(char::is_whitespace).next().unwrap_or_default();
    if first.contains(char::is_uppercase) {
        return words.to_owned();
    }
    let mut chars = words.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}
