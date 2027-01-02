//! What a reading says in sentences, for a reader who has not read the design note. A program reads the numbers in
//! `Weighed`; a person reads these.

use prodrome_fpl::fpl::Instant;
use prodrome_term::term::Term;

use crate::belief::{Effect, Moved, Ratio, ratio, unmarked};
use crate::bounds::Interval;
use crate::context::{Above, Context, Edge, Exhibit, Stands};
use crate::grade::{Counted, Rated};
use crate::record::{
    Claim, Concern, End, Evidence, Film, Forecast, Mark, Measure, Measurement, Outcome, Prediction, Prior, Proposal,
    Remark, Rule, Run, Scope, Source, State, Status, Written,
};
use crate::scale::{Likelihood, Step};
use crate::weighed::Numbers;
use crate::worth::OpenTest;

/// A probability as whole percents: "63%". One that would round to 0 or to 100 is said as a bound, because no evidence
/// makes a belief certain.
pub fn chance(p: f64) -> String {
    match format!("{:.0}", 100.0 * p).as_str() {
        "0" => "below 1%".into(),
        "100" => "above 99%".into(),
        said => format!("{said}%"),
    }
}

/// How far a probability or a fulfillment moves, in hundredths of the whole: "34 points".
fn points(far: f64) -> String {
    match format!("{:.0}", 100.0 * far).as_str() {
        "1" => "1 point".into(),
        said => format!("{said} points"),
    }
}

/// How sure we are: the IPCC's word with its number, or the two ends where the belief is only an interval.
pub fn sure(belief: Interval) -> String {
    match belief.point {
        Some(p) => sentence(&format!("{}, {}", Likelihood::of(p), chance(p))),
        None => sentence(&range(belief)),
    }
}

/// The two ends of an interval with words around them, or one number where both ends read the same. An end of 0% or 100%
/// is reached, so it is not said as a bound.
fn ends(belief: Interval, before: &str, between: &str) -> String {
    let (low, high) = (chance(belief.low), chance(belief.high));
    if low == high { low } else { format!("{before}{:.0}%{between}{:.0}%", 100.0 * belief.low, 100.0 * belief.high) }
}

/// An interval in a sentence: "between 27% and 60%".
fn range(belief: Interval) -> String {
    ends(belief, "between ", " and ")
}

/// A belief as a number alone, for the end of a row: "63%", or "27% to 60%" where it is only an interval.
pub fn number(belief: Interval) -> String {
    match belief.point {
        Some(p) => chance(p),
        None => ends(belief, "", " to "),
    }
}

/// What a claim is called: the sentence that a person wrote, or its name where they wrote none.
pub fn title(name: &str, claim: &Claim) -> String {
    if claim.says.trim().is_empty() { name.to_owned() } else { sentence(&claim.says) }
}

/// The most letters that stand over a window of a phone beside the name of the list.
const SHORT: usize = 30;

/// A title as a name that stands in one line: its first words, and dots where it has more.
pub fn short(title: &str) -> String {
    if title.chars().count() <= SHORT {
        return title.to_owned();
    }
    let mut short = String::new();
    for word in title.split_whitespace() {
        if short.chars().count() + word.chars().count() >= SHORT {
            break;
        }
        short.push_str(word);
        short.push(' ');
    }
    // A first word that is longer than a name is cut inside it.
    let cut = if short.is_empty() { title.chars().take(SHORT - 1).collect() } else { short.trim_end().to_owned() };
    cut + "…"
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

/// What came out, and what it did to the belief: "The run on 1 December came out against the claim: from 70% to 62%."
pub fn step(step: &Moved, seen: Instant) -> String {
    let (from, to) = (chance(step.from), chance(step.to));
    let way = way(step);
    let did = match step.effect {
        Effect::Neutral => format!("said nothing either way, and left it at {to}"),
        Effect::Moved if from == to => format!("came out {way} the claim, and left it at about {to}"),
        Effect::Moved => format!("came out {way} the claim: from {from} to {to}"),
        Effect::Repeated => format!("came out {way} the claim, but counts with an earlier result and left it at {to}"),
        Effect::StandIn => format!(
            "came out {way} the claim, but does not count: it was measured on a stand-in, and the claim speaks of most of its settings"
        ),
        Effect::Certain => format!("came out {way} the claim, whose belief had no further to go: it stays {to}"),
    };
    sentence(&format!("{} {did}.", piece(step, seen)))
}

fn way(step: &Moved) -> &'static str {
    if step.ratio.ln() > 0.0 { "for" } else { "against" }
}

/// What kind of evidence it is and its day: "the run on 1 December".
pub fn piece(step: &Moved, seen: Instant) -> String {
    let what = match &step.evidence.source {
        Source::Prediction(Prediction { outcome: Outcome::Runs { .. }, .. }) => "the runs",
        Source::Prediction(_) => "the run",
        Source::Reading(_) => "the observation",
        Source::Paper(..) => "the paper read",
    };
    format!("{what} on {}", day(step.evidence.at, seen))
}

/// The confidence in a claim, which is never said without the count of the settings where it was tested: "high confidence,
/// tested in 1 of 3 settings". A setting is what the records call a cell. For a claim made of others the count is that of
/// the part that gives the word, and the phrase says so.
pub fn confidence(rated: Rated) -> String {
    let from = match rated.counted() {
        Counted::Claim => "",
        Counted::Part => "from a part ",
    };
    let tested = match (rated.tested(), rated.settings()) {
        (tested, 1) => format!("tested in {tested} of 1 setting"),
        (tested, settings) => format!("tested in {tested} of {settings} settings"),
    };
    format!("{} confidence, {from}{tested}", rated.word())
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
        Some(_) => format!(" It is worth {:.0}% of the goal.", 100.0 * numbers.usefulness),
    };
    let confidence = sentence(&confidence(numbers.confidence));
    format!("{confidence}. Its chance of holding in a new setting is {next}.{worth}")
}

/// What a belief was before: "It was 30%".
pub fn was(p: f64) -> String {
    format!("It was {}", chance(p))
}

/// Where a belief began.
pub fn prior(prior: &Prior) -> String {
    format!("It began at {}, set by {}.", chance(prior.p), prior.by)
}

/// What a test would make of the belief in its claim, for the end of a row: "no 43%, yes 73%".
pub fn either(test: &OpenTest) -> String {
    let (yes, no) = (chance(test.after.held), chance(test.after.failed));
    if yes == no { format!("{yes} either way") } else { format!("no {no}, yes {yes}") }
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

/// What an open test would make of the belief.
fn awaited(test: &OpenTest) -> String {
    let (yes, no) = (chance(test.after.held), chance(test.after.failed));
    if yes == no {
        format!("It would leave the belief at {yes} either way.")
    } else {
        format!("A no would make the belief {no}, and a yes {yes}.")
    }
}

/// An open test in a list: what it is, what it said, what it would make of the belief, and how many runs test it.
pub fn open(exhibit: &Exhibit<'_>) -> (String, String) {
    let said = predicted(exhibit.evidence);
    let should = match exhibit.stands {
        Stands::Open(test) => Some(awaited(test)),
        Stands::Read(_) | Stands::Aside => None,
    };
    let marks = exhibit.remarks.iter().map(|remark| format!("{}.", marked(remark.mark)));
    let all: Vec<String> = said.into_iter().chain(should).chain(marks).chain(tested_by(&exhibit.runs)).collect();
    (named(exhibit.evidence), all.join(" "))
}

/// How many runs test a prediction and how they stand, each going run by its name: "2 runs test it: 1 was lost, and
/// hour-2 is still going."
pub fn tested_by(runs: &[(&str, &Run)]) -> Option<String> {
    let count = |of: fn(&End) -> bool| {
        runs.iter().filter(|(_, run)| matches!(&run.state, State::Ended { end, .. } if of(end))).count()
    };
    let ended = [
        (count(|end| matches!(end, End::Well)), "ended well"),
        (count(|end| matches!(end, End::Failed(_))), "failed"),
        (count(|end| matches!(end, End::Lost(_))), "was lost"),
    ];
    let going: Vec<&str> = runs.iter().filter(|(_, run)| run.state == State::Going).map(|(name, _)| *name).collect();
    let mut parts: Vec<String> =
        ended.into_iter().filter(|(n, _)| *n > 0).map(|(n, word)| format!("{n} {word}")).collect();
    match going.as_slice() {
        [] => {}
        [one] => parts.push(format!("{one} is still going")),
        [first @ .., last] => parts.push(format!("{} and {last} are still going", first.join(", "))),
    }
    let last = parts.pop()?;
    let stand = if parts.is_empty() { last } else { format!("{}, and {last}", parts.join(", ")) };
    let n = runs.len();
    Some(format!("{} it: {stand}.", if n == 1 { "1 run tests".to_owned() } else { format!("{n} runs test") }))
}

fn launched(name: &str, record: &Written, seen: Instant) -> String {
    format!("Launched by {} on {}, as {name}", record.by, day(record.at, seen))
}

/// Whether a run is going, or how it ended: "It is going", or "It failed: out of memory".
pub fn state(run: &Run, seen: Instant) -> String {
    ended("It", run, seen).map_or_else(|| "It is going".to_owned(), |(said, _)| said)
}

/// Who launched a run and when, under a page that names it already.
pub fn launch(run: &Run, seen: Instant) -> String {
    format!("Launched by {} on {}", run.written.by, day(run.written.at, seen))
}

/// How long a run that is going has been: "Since 9 November".
pub fn since(run: &Run, seen: Instant) -> String {
    format!("Since {}", day(run.written.at, seen))
}

/// What a run is for, as a reader calls it: the claims that it tests, or its name where it tests none.
pub fn testing(name: &str, claims: &[String]) -> String {
    match claims {
        [] => name.to_owned(),
        [one] => format!("Testing: {one}"),
        [one, rest @ ..] => format!("Testing: {one}, and {} more", rest.len()),
    }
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

/// What a film shows and which file it is, so that a person who holds the file can tell: "The attic over one night. It
/// is 4 MB, run hour-2 made it, and its SHA-256 is 3f9a0c1d 77e2…". The 64 digits stand in groups of eight, because one
/// word of 64 is wider than a phone.
pub fn film(film: &Film, run: &str) -> String {
    let digits = film.sha256.to_hex();
    let groups: Vec<&str> = (0..digits.len()).step_by(8).map(|at| &digits[at..at + 8]).collect();
    format!(
        "{} It is {}, run {run} made it, and its SHA-256 is {}.",
        closed(&sentence(film.shows.as_str())),
        size(film.bytes.get()),
        groups.join(" ")
    )
}

/// `words` with a full stop, unless they end a sentence already.
fn closed(words: &str) -> String {
    if words.ends_with(['.', '!', '?']) { words.to_owned() } else { format!("{words}.") }
}

/// A number of bytes in the largest unit that leaves at least 1, with one decimal below 10.
fn size(bytes: u64) -> String {
    let (mut of, mut unit) = (bytes as f64, "bytes");
    for larger in ["kB", "MB", "GB", "TB"] {
        if of < 1000.0 {
            break;
        }
        (of, unit) = (of / 1000.0, larger);
    }
    match unit {
        "bytes" if bytes == 1 => "1 byte".to_owned(),
        "bytes" => format!("{bytes} bytes"),
        unit if of < 10.0 => format!("{} {unit}", times(of)),
        unit => format!("{of:.0} {unit}"),
    }
}

/// What stands where a picture names something that this reading does not hold.
pub const UNREAD: &str =
    "A picture that this reading does not hold: it names a number or a film that is not read here.";

/// What the bars of a picture measure: "Energy, on seven test days", and no thing where they differ in it.
pub fn caption<'a>(numbers: impl IntoIterator<Item = &'a Measure>) -> String {
    let mut numbers = numbers.into_iter();
    let Some(first) = numbers.next() else { return String::new() };
    let on =
        if numbers.all(|other| other.on == first.on) { format!(", on {}", first.on.as_str()) } else { String::new() };
    sentence(&format!("{}{on}", first.quantity.as_str()))
}

/// Why bars that a correction has left without a common scale have none.
pub const APART: &str = "These are no longer one quantity in one unit with none below 0, so they have no bars.";

/// Who wrote a micropaper and when.
pub fn micropaper(record: &Written, seen: Instant) -> String {
    format!("A micropaper, written by {} on {}", record.by, day(record.at, seen))
}

/// What stands at the words of a finding with a claim that has fallen (`weighed::Shifted::fell`).
pub const TOO_MUCH: &str = "We are less sure of this than when it was written, so its words may say too much.";

/// A claim under a finding that is believed otherwise than when its words were written: "It was 99% when this was
/// written".
pub fn then(then: Interval) -> String {
    format!("It was {} when this was written", number(then))
}

/// A micropaper in a list, one of whose claims has fallen: "A belief under it has fallen since, from 99% to 85%".
pub fn fell(then: Interval, now: Interval) -> String {
    format!("A belief under it has fallen since, from {} to {}", number(then), number(now))
}

/// A number in a picture, or in its words, that was corrected after the words.
pub fn corrected(at: Instant, seen: Instant) -> String {
    format!("A number here was corrected on {}, and the picture has the new one", day(at, seen))
}

/// What stands beside the words of a finding whose claim is believed otherwise than when they were written. The claim is
/// named where the finding rests on several.
pub fn shifted(claim: Option<&str>, then: Interval, now: Interval) -> String {
    let which = claim.map_or("The belief".to_owned(), |title| format!("The belief in \"{title}\""));
    format!("{which} has moved since these words were written. Then: {}. Now: {}.", sure(then), sure(now))
}

/// How many findings of a micropaper, out of `of`, rest on a belief that has fallen: "Since this was written, a belief
/// under 1 of its 2 findings has fallen".
pub fn fallen(fallen: usize, of: usize) -> String {
    let which = match of {
        1 => "its finding".to_owned(),
        of => format!("{fallen} of its {of} findings"),
    };
    format!("Since this was written, a belief under {which} has fallen")
}

/// What the date of newer evidence says.
pub fn newer(at: Instant, seen: Instant) -> String {
    format!("Newer evidence than its words, of {}", day(at, seen))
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

/// One line of the history of a piece of evidence.
#[derive(Clone, Debug)]
pub struct Told<'a> {
    /// The sentence.
    pub said: String,
    /// What stands under it.
    pub under: String,
    /// The run it is the launch of, by name, so that a page can open it.
    pub run: Option<&'a str>,
}

/// What the store says of one piece of evidence, in the order it happened. What all of it changes in the count stands
/// last.
pub fn told<'a>(exhibit: &Exhibit<'a>, seen: Instant) -> Vec<Told<'a>> {
    let evidence = exhibit.evidence;
    let mut rows: Vec<(Instant, Told<'a>)> = Vec::new();
    let row = |said: String, under: String| Told { said, under, run: None };
    let first = evidence.written.at;
    match &evidence.source {
        Source::Prediction(prediction) => {
            rows.extend(predicted(evidence).map(|said| (first, row(said, written(&evidence.written, seen)))));
            rows.extend(exhibit.runs.iter().map(|(name, run)| {
                let going = if run.state == State::Going { ". It is going" } else { "" };
                let under = launched(name, &run.written, seen) + going;
                (run.written.at, Told { said: format!("The run: {}", run.command), under, run: Some(name) })
            }));
            rows.extend(exhibit.runs.iter().filter_map(|(name, run)| match &run.state {
                State::Going => None,
                State::Ended { written, .. } => {
                    let (said, under) = ended(name, run, seen)?;
                    Some((written.at, row(said, under)))
                }
            }));
            rows.extend(prediction.read.iter().map(|(record, outcome)| {
                let one = Evidence {
                    source: Source::Prediction(Prediction { outcome: *outcome, ..prediction.clone() }),
                    ..evidence.clone()
                };
                (record.at, row(came_out(&one), written(record, seen)))
            }));
        }
        Source::Reading(step) => {
            let said = format!("{} {}", came_out(evidence), judged(*step));
            rows.push((first, row(said, written(&evidence.written, seen))));
        }
        Source::Paper(step, scope) => {
            let scope = match scope {
                Scope::Same => "It studied what this claim is about.",
                Scope::Near => "It studied something close to what this claim is about.",
                Scope::Far => "It studied something far from what this claim is about.",
            };
            let said = format!("{} {} {scope}", came_out(evidence), judged(*step));
            rows.push((first, row(said, written(&evidence.written, seen))));
        }
    }
    rows.extend(evidence.concerns.iter().map(|concern| {
        let said = match concern {
            Concern::Asymmetric => "The two sides of the comparison were not treated alike.",
            Concern::Selective => "Some of the results were left out, or chosen among several.",
        };
        (evidence.at, row(said.to_owned(), String::new()))
    }));
    rows.extend(exhibit.remarks.iter().map(|r| {
        let (said, under) = remark(r, seen);
        (r.written.at, row(said, under))
    }));
    rows.sort_by_key(|(at, _)| *at);
    let counted = counted(exhibit).map(|said| row(said, String::new()));
    rows.into_iter().map(|(_, row)| row).chain(counted).collect()
}

/// What a mark says of the record it marks.
fn marked(mark: Mark) -> &'static str {
    match mark {
        Mark::Tuned => "Its method had been tuned here",
        Mark::Indirect => "It uses a stand-in for what the claim is about",
        Mark::Uninformative => "It would come out so for the other reason too",
        Mark::Withdrawn => "It was withdrawn before anybody read it",
        Mark::Most => "It speaks of most of the settings it is about, not of each",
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
    let lifts =
        proposal.lifts.iter().map(|(claim, by)| format!("It would raise what {claim} delivers by {}.", points(*by)));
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
