//! What a reading says in sentences, for a reader who has not read the design note. A program reads the numbers in
//! `Weighed`; a person reads these.

use prodrome_fpl::fpl::Instant;
use prodrome_term::term::Term;

use crate::belief::Moved;
use crate::bounds::Interval;
use crate::record::{Claim, Outcome, Prediction, Prior, Source};
use crate::rows::Of;
use crate::scale::Likelihood;
use crate::weighed::Numbers;
use crate::worth::OpenTest;

/// A probability with two decimals. One that would round to 0 or 1 is said as a bound, because no evidence makes a belief
/// certain.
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

/// The two ends of an interval, which can be 0 and 1, or one number where both ends read the same.
fn range(belief: Interval) -> String {
    let (low, high) = (chance(belief.low), chance(belief.high));
    if low == high { low } else { format!("between {:.2} and {:.2}", belief.low, belief.high) }
}

/// What a claim is called: the sentence that a person wrote, or its name where they wrote none.
pub fn title(name: &str, claim: &Claim) -> String {
    if claim.says.trim().is_empty() { name.to_owned() } else { sentence(&claim.says) }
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
    let (from, to) = (chance(step.from), chance(step.to));
    // Runs that held as often as they failed give a ratio of 1 up to the last bits.
    let did = if log.abs() < 1e-9 {
        format!("said nothing either way, and left it at {to}")
    } else {
        let way = if log > 0.0 { "for" } else { "against" };
        if step.from == step.to {
            format!("came out {way} it, but counts with an earlier result and left it at {to}")
        } else if from == to {
            format!("came out {way} it, and left it at about {to}")
        } else {
            format!("came out {way} it: from {from} to {to}")
        }
    };
    sentence(&format!("{} {did}.", piece(step, seen)))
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
    let what = match &step.evidence.source {
        Source::Prediction(Prediction { outcome: Outcome::Runs { .. }, .. }) => "the runs",
        Source::Prediction(_) => "the run",
        Source::Reading(_) => "the observation",
        Source::Paper(..) => "the paper read",
    };
    format!("{what} on {}", day(step.evidence.at, seen))
}

/// What stands beside a belief: how good its evidence is, whether it would hold in the next cell, and what it is worth to
/// the goal, if one is written.
pub fn standing(numbers: &Numbers, goal: Option<&Term>) -> String {
    let next = match numbers.next.point {
        Some(p) => chance(p),
        None => range(numbers.next),
    };
    let worth = match goal {
        None => String::new(),
        Some(_) if hardly(numbers.usefulness) => " As things stand, it adds next to nothing to the goal.".to_owned(),
        Some(_) => format!(" It is worth {:.2} to the goal.", numbers.usefulness),
    };
    format!(
        "Our confidence in the evidence is {}. Its chance of holding somewhere new is {next}.{worth}",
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
    format!(
        "Its line holds with {} if this is true, and with {} if the reason is another: {}",
        chance(held),
        chance(rival),
        test.rival
    )
}

/// Whether a number rounds to 0 in two decimals.
fn hardly(x: f64) -> bool {
    x < 0.005
}

/// `words` as a sentence begins: with a capital, unless the first word has one already, as "pH" does, or is a symbol of
/// one letter, as "p" is.
pub fn sentence(words: &str) -> String {
    let first = words.split(char::is_whitespace).next().unwrap_or_default();
    if first.contains(char::is_uppercase) || (first.chars().count() == 1 && first != "a") {
        return words.to_owned();
    }
    let mut chars = words.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}
