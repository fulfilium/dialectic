//! What a reading says in sentences, for a reader who has not read the design note. A program reads the numbers in
//! `Weighed`; a person reads these.

use prodrome_fpl::fpl::Instant;
use prodrome_term::term::Term;

use crate::belief::{Effect, Moved, Ratio, ratio, unmarked};
use crate::bounds::Interval;
use crate::context::{Above, Context, Edge, Exhibit, Stands};
use crate::record::{
    Claim, Concern, End, Evidence, Forecast, Mark, Measure, Measurement, Outcome, Prediction, Prior, Proposal, Remark,
    Rule, Run, Scope, Source, State, Status, Written,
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
    let (from, to) = (chance(step.from), chance(step.to));
    let way = way(step);
    let did = match step.effect {
        Effect::Neutral => format!("said nothing either way, and left it at {to}"),
        Effect::Moved if from == to => format!("came out {way} the claim, and left it at about {to}"),
        Effect::Moved => format!("came out {way} the claim: from {from} to {to}"),
        Effect::Repeated => format!("came out {way} the claim, but counts with an earlier result and left it at {to}"),
        Effect::StandIn => format!(
            "came out {way} the claim, but does not count: it was measured on a stand-in, and the claim speaks of most of its places"
        ),
        Effect::Certain => format!("came out {way} the claim, whose belief had no further to go: it stays {to}"),
    };
    sentence(&format!("{} {did}.", piece(step, seen)))
}

fn way(step: &Moved) -> &'static str {
    if step.ratio.ln() > 0.0 { "for" } else { "against" }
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
        format!("Run \"{}\" to move it, up or down, by {movement:.2} on average", evidence.id)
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
        Stands::Read(moved) if moved.effect == Effect::Moved => {
            let (from, to) = (chance(moved.from), chance(moved.to));
            let did = if from == to { format!("{} it, still {to}", way(moved)) } else { format!("{from} to {to}") };
            (format!("{name}: {did}"), sentence(&piece(moved, seen)))
        }
        Stands::Read(_) | Stands::Open(_) | Stands::Aside => (name, did(exhibit, seen)),
    }
}

/// What a piece of evidence did to the belief, or should do.
pub fn did(exhibit: &Exhibit<'_>, seen: Instant) -> String {
    match exhibit.stands {
        Stands::Read(moved) => step(moved, seen),
        Stands::Open(test) => format!("Nobody has read it yet. {}", awaited(test)),
        Stands::Aside => format!("{} It moves nothing.", came_out(exhibit.evidence)),
    }
}

/// How far an open test should move the belief.
fn awaited(test: &OpenTest) -> String {
    match test.movement {
        movement if hardly(movement) => "It should hardly move the belief.".into(),
        movement => format!("It should move the belief, up or down, by {movement:.2} on average."),
    }
}

/// An open test in a list: what it is, what it said, how far it should move the belief, and who has taken it.
pub fn open(exhibit: &Exhibit<'_>, seen: Instant) -> (String, String) {
    let said = predicted(exhibit.evidence);
    let should = match exhibit.stands {
        Stands::Open(test) => Some(awaited(test)),
        Stands::Read(_) | Stands::Aside => None,
    };
    let marks = exhibit.remarks.iter().map(|remark| format!("{}.", marked(remark.mark)));
    let taken = exhibit.runs.iter().map(|(name, run)| {
        let ended = ended("It", run, seen).map_or(String::new(), |(said, by)| format!(" {said}. {by}."));
        format!("{}.{ended}", launched(name, &run.written, seen))
    });
    let all: Vec<String> = said.into_iter().chain(should).chain(marks).chain(taken).collect();
    (named(exhibit.evidence), all.join(" "))
}

fn launched(name: &str, record: &Written, seen: Instant) -> String {
    format!("Launched by {} on {}, as {name}", record.by, day(record.at, seen))
}

/// How a run ended and who wrote so, or none while it is going. `whose` is the run's name, or "It" under the words that name
/// it already.
fn ended(whose: &str, run: &Run, seen: Instant) -> Option<(String, String)> {
    match &run.state {
        State::Going => None,
        State::Ended { end, written: by } => {
            let said = match end {
                End::Well => format!("{whose} ended well"),
                End::Failed(why) => format!("{whose} failed: {}", why.as_str()),
                End::Lost(why) => format!("{whose} was lost, and nobody saw it end: {}", why.as_str()),
            };
            Some((said, written(by, seen)))
        }
    }
}

/// What the store says of a run itself, in the order it happened. A run that nobody ended is said to be going, because the
/// store knows no more.
pub fn run(name: &str, run: &Run, seen: Instant) -> Vec<(String, String)> {
    let end =
        ended("It", run, seen).unwrap_or_else(|| ("It is going".to_owned(), "Nobody has written its end".to_owned()));
    vec![(format!("The run: {}", run.command), launched(name, &run.written, seen)), end]
}

/// A number with its unit, which is not said where it is 1: "312.5 kWh".
pub fn amount(of: &Measure) -> String {
    match of.unit.as_str() {
        "1" => of.value.get().to_string(),
        unit => format!("{} {unit}", of.value.get()),
    }
}

/// A measurement: what came out and on what, and who wrote it, with every number that it stands in place of.
pub fn measurement(measurement: &Measurement, seen: Instant) -> (String, String) {
    fn said(of: &Measure) -> String {
        sentence(&format!("{}: {}, on {}", of.quantity.as_str(), amount(of), of.on.as_str()))
    }
    fn replaced(by: &Measurement, seen: Instant) -> String {
        let old = by.replaces.iter().map(|old| {
            let Written { by, at } = &old.written;
            format!(". It replaces what {by} wrote on {}: \"{}\"{}", day(*at, seen), said(&old.of), replaced(old, seen))
        });
        old.collect()
    }
    (said(&measurement.of), written(&measurement.written, seen) + &replaced(measurement, seen))
}

/// What a prediction said before it was read, or none for evidence that nobody predicted.
fn predicted(evidence: &Evidence) -> Option<String> {
    match &evidence.source {
        Source::Prediction(prediction) => Some(match prediction.forecast {
            Forecast::Stated { held_if_claim, held_if_rival } => line(held_if_claim, held_if_rival, &prediction.rival),
            Forecast::Unstated(step) => format!(
                "It was predicted without probabilities. {} The other reason: {}.",
                judged(step),
                prediction.rival
            ),
        }),
        Source::Reading(_) | Source::Paper(..) => None,
    }
}

/// What a ratio typed by hand says.
fn judged(step: Step) -> String {
    format!("Its writer judged what came out {}.", likely(step.ratio()))
}

/// A ratio above 1 with one decimal, or none where it is whole.
fn times(ratio: f64) -> String {
    let said = format!("{ratio:.1}");
    said.strip_suffix(".0").unwrap_or(&said).to_owned()
}

/// What a likelihood ratio says.
fn likely(ratio: f64) -> String {
    if ratio.ln().abs() < 1e-9 {
        "as likely if the claim is true as if it is not".into()
    } else if ratio > 1.0 {
        format!("{} times as likely if the claim is true as if it is not", times(ratio))
    } else {
        format!("{} times as likely if the claim is not true as if it is", times(1.0 / ratio))
    }
}

/// How much less a piece of evidence counts for its marks and the scope of its paper, if they change it.
fn counted(exhibit: &Exhibit<'_>) -> Option<String> {
    match exhibit.stands {
        Stands::Read(step) if step.effect != Effect::StandIn => {}
        Stands::Read(_) | Stands::Open(_) | Stands::Aside => return None,
    }
    let strength = |ratio: Ratio| ratio.ln().abs();
    let (whole, carried) = (strength(unmarked(exhibit.evidence)?), strength(ratio(exhibit.evidence)?));
    if (whole - carried).abs() < 1e-9 {
        None
    } else if carried < 1e-9 {
        Some("So it counts for nothing.".into())
    } else {
        let (counts, not) = (times(carried.exp()), times(whole.exp()));
        Some(format!("So it counts for less: as if what came out were {counts} times as likely, and not {not} times."))
    }
}

fn came_out(evidence: &Evidence) -> String {
    match &evidence.source {
        Source::Prediction(Prediction { outcome, .. }) => match outcome {
            Outcome::Open => "Nobody has read it yet.".into(),
            Outcome::Held => "It held.".into(),
            Outcome::Failed => "It failed.".into(),
            Outcome::Runs { held, failed } => format!("It held in {held} of {} runs.", held + failed),
            Outcome::Void => "It was withdrawn before anybody read it.".into(),
            Outcome::Contested => "Its writers disagree on what came out.".into(),
        },
        Source::Reading(_) => "An observation, which nobody predicted.".into(),
        Source::Paper(..) => "A paper, which nobody predicted here.".into(),
    }
}

/// What the store says of one piece of evidence, in the order it happened: each a sentence, and what stands under it. What
/// all of it changes in the count stands last.
pub fn told(exhibit: &Exhibit<'_>, seen: Instant) -> Vec<(String, String)> {
    let evidence = exhibit.evidence;
    let mut rows: Vec<(Instant, (String, String))> = Vec::new();
    let first = evidence.written.at;
    match &evidence.source {
        Source::Prediction(prediction) => {
            rows.extend(predicted(evidence).map(|said| (first, (said, written(&evidence.written, seen)))));
            rows.extend(exhibit.runs.iter().map(|(name, run)| {
                (run.written.at, (format!("The run: {}", run.command), launched(name, &run.written, seen)))
            }));
            rows.extend(exhibit.runs.iter().filter_map(|(name, run)| match &run.state {
                State::Going => None,
                State::Ended { written, .. } => Some((written.at, ended(name, run, seen)?)),
            }));
            rows.extend(prediction.read.iter().map(|(record, outcome)| {
                let one = Evidence {
                    source: Source::Prediction(Prediction { outcome: *outcome, ..prediction.clone() }),
                    ..evidence.clone()
                };
                (record.at, (came_out(&one), written(record, seen)))
            }));
        }
        Source::Reading(step) => {
            let said = format!("{} {}", came_out(evidence), judged(*step));
            rows.push((first, (said, written(&evidence.written, seen))));
        }
        Source::Paper(step, scope) => {
            let scope = match scope {
                Scope::Same => "It studied what this claim is about.",
                Scope::Near => "It studied something close to what this claim is about.",
                Scope::Far => "It studied something far from what this claim is about.",
            };
            let said = format!("{} {} {scope}", came_out(evidence), judged(*step));
            rows.push((first, (said, written(&evidence.written, seen))));
        }
    }
    rows.extend(evidence.concerns.iter().map(|concern| {
        let said = match concern {
            Concern::Asymmetric => "The two sides of the comparison were not treated alike.",
            Concern::Selective => "Some of the results were left out, or chosen among several.",
        };
        (evidence.at, (said.to_owned(), String::new()))
    }));
    rows.extend(exhibit.remarks.iter().map(|r| (r.written.at, remark(r, seen))));
    rows.sort_by_key(|(at, _)| *at);
    rows.into_iter().map(|(_, row)| row).chain(counted(exhibit).map(|said| (said, String::new()))).collect()
}

/// What a mark says of the record it marks.
fn marked(mark: Mark) -> &'static str {
    match mark {
        Mark::Tuned => "Its method had been tuned here",
        Mark::Indirect => "It uses a stand-in for what the claim is about",
        Mark::Uninformative => "It would come out so for the other reason too",
        Mark::Withdrawn => "It was withdrawn before anybody read it",
        Mark::Most => "It speaks of most of the places it is about, not of each",
        Mark::Closed => "It was closed",
    }
}

/// What a later record says of an earlier one: the reason, and who wrote it.
pub fn remark(remark: &Remark, seen: Instant) -> (String, String) {
    let why = if remark.why.trim().is_empty() { ".".to_owned() } else { format!(": {}", remark.why) };
    (marked(remark.mark).to_owned() + &why, written(&remark.written, seen))
}

/// What a claim is for, in a store with a goal.
pub fn purpose(context: &Context<'_>) -> &'static str {
    match &context.up {
        Some(up) if up.is_empty() => "The goal names this claim.",
        Some(_) => "It leads to the goal by these claims.",
        None => "Nothing written here leads from it to the goal.",
    }
}

/// When a claim made of others holds, as the heading over them.
pub fn rule(rule: Rule) -> &'static str {
    match rule {
        Rule::All => "Holds when all of these hold",
        Rule::Any => "Holds when one of these holds",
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

/// What a proposal is called: what its writer meant to do, or its name where they wrote nothing.
pub fn intent(name: &str, proposal: &Proposal) -> String {
    if proposal.intent.trim().is_empty() { name.to_owned() } else { sentence(&proposal.intent) }
}

/// Where a proposal stands, what it costs, and what it would test and deliver, each a sentence.
pub fn proposal(proposal: &Proposal) -> Vec<String> {
    let stands = match proposal.status {
        Status::Open => "It is still to do.",
        Status::Done => "It is done.",
        Status::Dropped => "It was dropped.",
        Status::Contested => "It was closed as done and as dropped, by writers who did not see each other.",
    };
    let hours = if proposal.cost == 1.0 { "1 hour".to_owned() } else { format!("{} hours", proposal.cost) };
    let cost = format!("It costs {hours}, and its writer expects it to succeed {}.", odds(proposal.works));
    let tests = proposal.tests.iter().map(|test| {
        let (held, other) = (odds(test.held_if_claim), odds(test.held_if_rival));
        format!("It would test {}: if that is true, the test should hold {held}, and if not, {other}.", test.claim)
    });
    let lifts = proposal.lifts.iter().map(|(claim, by)| format!("It would raise what {claim} delivers by {by:.2}."));
    [stands.to_owned(), cost].into_iter().chain(tests).chain(lifts).collect()
}

/// The picture of a belief, for a reader who does not see it.
pub fn drawn(from: f64, to: f64, pieces: usize) -> String {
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
