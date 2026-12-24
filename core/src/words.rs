//! What a reading says in sentences, for a reader who has not read the design note. A program reads the numbers in
//! `Weighed`; a person reads these.

use prodrome_fpl::fpl::Instant;
use prodrome_term::term::Term;

use crate::belief::Moved;
use crate::bounds::Interval;
use crate::context::{Above, Context, Edge, Exhibit, Stands};
use crate::record::{
    Claim, Concern, Evidence, Forecast, Mark, Outcome, Prediction, Prior, Proposal, Remark, Rule, Scope, Source,
    Status, Written,
};
use crate::rows::Of;
use crate::scale::{Likelihood, Step};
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

/// What came out, and what it did to the belief: "The run on 1 December came out against the claim: from 0.70 to 0.62."
pub fn step(step: &Moved, seen: Instant) -> String {
    let log = step.ratio.ln();
    let (from, to) = (chance(step.from), chance(step.to));
    // Runs that held as often as they failed give a ratio of 1 up to the last bits.
    let did = if log.abs() < 1e-9 {
        format!("said nothing either way, and left it at {to}")
    } else {
        let way = if log > 0.0 { "for" } else { "against" };
        if step.from == step.to {
            format!("came out {way} the claim, but counts with an earlier result and left it at {to}")
        } else if from == to {
            format!("came out {way} the claim, and left it at about {to}")
        } else {
            format!("came out {way} the claim: from {from} to {to}")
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

/// What a prediction said before it was read: "If the claim is true, it should hold 9 times in 10. If the reason is another
/// (the first week was unusually mild), 2 times in 10." A rival is a sentence or a noun, so it stands in brackets.
pub fn line(held_if_claim: f64, held_if_rival: f64, rival: &str) -> String {
    let (held, other) = (odds(held_if_claim), odds(held_if_rival));
    format!("If the claim is true, it should hold {held}. If the reason is another ({rival}), {other}.")
}

/// A probability of whole thousandths as a count: "9 times in 10", "85 times in 100".
fn odds(p: f64) -> String {
    let thousandths = (p * 1000.0).round() as u32;
    let (count, of) = match thousandths {
        n if n % 100 == 0 => (n / 100, "10"),
        n if n % 10 == 0 => (n / 10, "100"),
        n => (n, "1,000"),
    };
    format!("{count} {} in {of}", if count == 1 { "time" } else { "times" })
}

/// Who wrote a record, and when: "Written by lead on 10 September".
pub fn written(record: &Written, seen: Instant) -> String {
    format!("Written by {} on {}", record.by, day(record.at, seen))
}

/// What a piece of evidence is called: its name as a command takes it, and the cell it was measured in.
pub fn named(evidence: &Evidence) -> String {
    format!("{}, in {}", evidence.id, evidence.cell)
}

/// A piece of evidence in a list: what it is and did, then its kind and its day.
pub fn exhibit(exhibit: &Exhibit<'_>, seen: Instant) -> (String, String) {
    let name = named(exhibit.evidence);
    match exhibit.stands {
        Stands::Read(moved) if moved.from != moved.to => {
            let (from, to) = (chance(moved.from), chance(moved.to));
            let did = if from == to { format!("still {to}") } else { format!("{from} to {to}") };
            (format!("{name}: {did}"), sentence(&piece(moved, seen)))
        }
        Stands::Read(_) | Stands::Open(_) | Stands::Aside => (name, did(exhibit, seen)),
    }
}

/// What a piece of evidence did to the belief, or should do.
pub fn did(exhibit: &Exhibit<'_>, seen: Instant) -> String {
    match exhibit.stands {
        Stands::Read(moved) => step(moved, seen),
        Stands::Open(test) => awaited(test),
        Stands::Aside => came_out(exhibit.evidence).to_owned(),
    }
}

/// How far an open test should move the belief.
fn awaited(test: &OpenTest) -> String {
    match test.movement {
        movement if hardly(movement) => "Nobody has read it yet. It should hardly move the belief.".into(),
        movement => format!("Nobody has read it yet. It should move the belief by about {movement:.2}."),
    }
}

/// An open test in a list: what it is and what it said, then who has taken it.
pub fn open(exhibit: &Exhibit<'_>, seen: Instant) -> (String, String) {
    let taken = exhibit.runs.iter().map(|(name, run)| {
        format!(" {} launched it on {}, as {name}.", sentence(&run.written.by), day(run.written.at, seen))
    });
    let said = predicted(exhibit.evidence).unwrap_or_default();
    (named(exhibit.evidence), said + &taken.collect::<String>())
}

/// What a prediction said before it was read, or none for evidence that nobody predicted.
fn predicted(evidence: &Evidence) -> Option<String> {
    match &evidence.source {
        Source::Prediction(prediction) => Some(match prediction.forecast {
            Forecast::Stated { held_if_claim, held_if_rival } => line(held_if_claim, held_if_rival, &prediction.rival),
            Forecast::Unstated(step) => {
                format!("It named no probabilities. {} The other reason: {}.", judged(step), prediction.rival)
            }
        }),
        Source::Reading(_) | Source::Paper(..) => None,
    }
}

/// What a ratio typed by hand says.
fn judged(step: Step) -> String {
    let times = |ratio: f64| format!("{ratio:.0} times");
    match step.ratio() {
        1.0 => "Its writer judged it as likely if the claim is true as if it is not.".into(),
        ratio if ratio > 1.0 => {
            format!("Its writer judged it {} as likely if the claim is true as if it is not.", times(ratio))
        }
        ratio => format!("Its writer judged it {} as likely if the claim is not true as if it is.", times(1.0 / ratio)),
    }
}

fn came_out(evidence: &Evidence) -> &'static str {
    match &evidence.source {
        Source::Prediction(Prediction { outcome, .. }) => match outcome {
            Outcome::Open => "Nobody has read it yet.",
            Outcome::Held => "It held.",
            Outcome::Failed => "It failed.",
            Outcome::Runs { .. } => "It was read run by run.",
            Outcome::Void => "It was withdrawn before anybody read it, so it moves nothing.",
            Outcome::Contested => "Two outcomes were written apart, so it moves nothing.",
        },
        Source::Reading(_) => "An observation, which nobody predicted.",
        Source::Paper(..) => "A paper, which nobody predicted here.",
    }
}

/// What the store says of one piece of evidence, in the order it happened: each a sentence, and what stands under it.
pub fn told(exhibit: &Exhibit<'_>, seen: Instant) -> Vec<(String, String)> {
    let Exhibit { evidence, .. } = exhibit;
    let mut rows = Vec::new();
    match &evidence.source {
        Source::Prediction(prediction) => {
            rows.extend(predicted(evidence).map(|said| (said, written(&evidence.written, seen))));
            rows.extend(exhibit.runs.iter().map(|(name, run)| {
                let launched = format!("Launched by {} on {}, as {name}", run.written.by, day(run.written.at, seen));
                (format!("The run: {}", run.command), launched)
            }));
            let came = match prediction.outcome {
                Outcome::Runs { held, failed } => format!("It held in {held} of {} runs.", held + failed),
                _ => came_out(evidence).to_owned(),
            };
            let read: Vec<String> = prediction.read.iter().map(|record| written(record, seen)).collect();
            rows.push((came, read.join(". ")));
        }
        Source::Reading(step) => {
            rows.push((format!("{} {}", came_out(evidence), judged(*step)), written(&evidence.written, seen)));
        }
        Source::Paper(step, scope) => {
            let scope = match scope {
                Scope::Same => "It studied what this claim is about.",
                Scope::Near => "It studied something close to this claim, so it counts a step less.",
                Scope::Far => "It studied something far from this claim, so it counts two steps less.",
            };
            let judged = judged(*step);
            rows.push((format!("{} {judged} {scope}", came_out(evidence)), written(&evidence.written, seen)));
        }
    }
    rows.extend(evidence.concerns.iter().map(|concern| {
        let said = match concern {
            Concern::Asymmetric => "The two sides of the comparison were not treated alike.",
            Concern::Selective => "Some of the results were left out, or chosen among several.",
        };
        (said.to_owned(), String::new())
    }));
    rows.extend(exhibit.remarks.iter().map(|r| remark(r, seen)));
    rows
}

/// What a later record says of an earlier one: the reason, and who wrote it.
pub fn remark(remark: &Remark, seen: Instant) -> (String, String) {
    let said = match remark.mark {
        Mark::Tuned => "Its method had been tuned here, so it counts a step less",
        Mark::Indirect => "It was measured on a stand-in, so it counts a step less",
        Mark::Uninformative => "It would have held for the other reason too, so it counts for nothing",
        Mark::Withdrawn => "It was withdrawn",
        Mark::Most => "It speaks of most of the places it is about, not of each",
        Mark::Closed => "It was closed",
    };
    let why = if remark.why.trim().is_empty() { ".".to_owned() } else { format!(": {}", remark.why) };
    (format!("{said}{why}"), written(&remark.written, seen))
}

/// What a claim is for, in a store with a goal.
pub fn purpose(context: &Context<'_>) -> &'static str {
    match &context.up {
        Some(up) if up.is_empty() => "The goal names this claim.",
        Some(_) => "It leads to the goal by these claims.",
        None => "Nothing written here leads from it to the goal.",
    }
}

/// How a claim bears on the one above it, which is "it" here.
pub fn edge(above: &Above<'_>) -> &'static str {
    match above.edge {
        Edge::Serves(_) => "the claim serves it",
        Edge::Part(Rule::All) => "it holds when the claim and the others hold",
        Edge::Part(Rule::Any) => "it holds when the claim or another holds",
    }
}

/// What a proposal costs and where it stands.
pub fn proposal(proposal: &Proposal) -> String {
    let stands = match proposal.status {
        Status::Open => "It is still to do",
        Status::Done => "It is done",
        Status::Dropped => "It was dropped",
        Status::Contested => "It was closed as done and as dropped, by writers who did not see each other",
    };
    format!("{stands}. It costs {} hours and works with {}.", proposal.cost, chance(proposal.works))
}

/// The picture of a belief, for a reader who does not see it.
pub fn way(from: f64, to: f64, pieces: usize) -> String {
    match pieces {
        0 => format!("The belief over time: {} from the start, with no evidence yet.", chance(from)),
        1 => format!("The belief over time: from {} to {} by one piece of evidence.", chance(from), chance(to)),
        _ => format!("The belief over time: from {} to {} by {pieces} pieces of evidence.", chance(from), chance(to)),
    }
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
