//! `dialectic COMMAND`: writes a project's records into a Prodrome store, and prints what a reading of the store
//! computes (docs/design.typ).
//!
//! - `init DIR` begins a store.
//! - `claim`, `compose`, `predict`, `recall`, `outcome`, `count`, `tuned`, `indirect`, `uninformative`, `most`, `void`, `observe`, `paper`,
//!   `lineage`, `pool`, `run`, `end`, `measure`, `film`, `number`, `bars`, `finding`, `part`, `micropaper`, `goal`, `serve`, `propose`, `done` and `drop` each append one event under `--actor`, dated `--at` (the clock when it is absent), and print the new
//!   object's name. A record that a reading of the store would refuse is not written.
//! - `show` prints each claim's belief, likelihood word, generality to the next pool of cells, tested pools over the
//!   pools of its scope, confidence and usefulness, then the goal as a Prodrome term and its value, then each lineage of
//!   groups and each pool of cells that the reading counts as one unit of evidence; `moved` prints the claims whose belief has moved, the last first; `tests` prints the
//!   claims with an open prediction by the most urgent one of each, and `tests CLAIM` every open prediction on a claim; `score` prints the Brier score of each registrant's stated predictions, beside the base rate's;
//!   `plan` prints the open proposals that can start, ranked by the Gittins index of their best chain, then those that
//!   wait on others; `runs` prints the runs that are going, the longest first, and how many have ended; `why CLAIM` prints how the belief in a claim came about; `context NAME` prints what surrounds a claim, a piece of
//!   evidence, a proposal or a run, and prints a micropaper; `json`, and `context` with `--json`, print one JSON object for a program (`json.rs`).
//!   Each reads the store at `--at` (every write when it is absent). With `--untrusted ACTOR`, it reads that actor's
//!   results as claims, and after the confirmed reading prints the lines of the reading that trusts every writer where
//!   the two differ.

mod json;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufWriter, ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;

use dialectic::Weighed;
use dialectic::belief::tested_log_ratios;
use dialectic::bounds::Interval;
use dialectic::context::{Context, Exhibit, Node};
use dialectic::finding::{Drawing, Drawn, draw};
use dialectic::grade::grade;
use dialectic::plan::{DISCOUNT, plan};
use dialectic::reading::{checked, tree};
use dialectic::record::{
    Concern, Correlation, Directness, End, Evidence, Film, Finding, Informativeness, Kind, Leaf, Measure, Micropaper,
    NonEmpty, Outcome, Reach, Rule, Said, Scope, Section, Source, State, Status, Telling, Tree, pool_of,
};
use dialectic::rows::Of;
use dialectic::scale::{Likelihood, Step};
use dialectic::schema::{Closing, On, Record, Verdict, event};
use dialectic::score::{base_rate, brier, scored};
use dialectic::store::{self, Trust};
use dialectic::weighed::{Dated, Since};
use dialectic::words;
use dialectic::worth::{OpenTest, goal};
use prodrome_data::event::{Actor, Hash};
use prodrome_declared::Real;
use prodrome_fpl::fpl::{Instant, iso, mk_ref, parse_iso};
use sha2::{Digest, Sha256};
use std::num::NonZeroU64;

const USAGE: &str = "usage:
  dialectic init DIR
  dialectic claim NAME --says TEXT --prior P --why TEXT --cell CELL... [--rival TEXT...] [--delivers D] WRITE
  dialectic compose NAME --says TEXT --rule all|any --part CLAIM... [--correlation independent|correlated]
            [--delivers D] WRITE
  dialectic predict NAME --claim CLAIM --cell CELL --group GROUP [--seeds K] --rival TEXT --held-if-claim P
            --held-if-rival P WRITE
  dialectic recall NAME --claim CLAIM --cell CELL --group GROUP [--seeds K] --rival TEXT --ratio R
            --outcome held|failed [--concern asymmetric|selective...] WRITE
  dialectic outcome NAME held|failed [--concern ...] WRITE
  dialectic count NAME --held K --failed K [--concern ...] WRITE
  dialectic tuned NAME --why TEXT WRITE
  dialectic indirect NAME --why TEXT WRITE
  dialectic uninformative NAME --why TEXT WRITE
  dialectic most CLAIM --why TEXT WRITE
  dialectic void NAME --why TEXT WRITE
  dialectic observe NAME --claim CLAIM --cell CELL --group GROUP [--seeds K] --ratio R [--concern ...] WRITE
  dialectic paper NAME --claim CLAIM --cell CELL --group GROUP [--seeds K] --ratio R --scope same|near|far
            [--concern ...] WRITE
  dialectic lineage NAME --group GROUP... WRITE
  dialectic pool NAME --cell CELL... WRITE
  dialectic run NAME --group GROUP --test PREDICTION... --command TEXT WRITE
  dialectic end RUN well WRITE
  dialectic end RUN failed|lost --why TEXT WRITE
  dialectic measure RUN --name TEXT --value X --unit TEXT --on TEXT [--replaces NAME] WRITE
  dialectic film RUN FILE --size WIDExHIGH --shows TEXT WRITE
  dialectic number FINDING --of RUN --name TEXT [--on TEXT] --before TEXT --after TEXT WRITE
  dialectic bars FINDING --name TEXT [--on TEXT] --bar LABEL=RUN... WRITE
  dialectic finding FINDING --says TEXT --claim CLAIM... --picture OBJECT WRITE
  dialectic part MICROPAPER --heading TEXT --words TEXT [--picture OBJECT...] WRITE
  dialectic micropaper MICROPAPER --title TEXT --asks TEXT --section OBJECT... [--builds-on TEXT...] WRITE
  dialectic goal NAME --rule all|any --part CLAIM... [--p P] WRITE
  dialectic serve CHILD --to PARENT --weight W WRITE
  dialectic propose NAME --says TEXT --cost HOURS [--test CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL...]
            [--adopt CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL...] [--delivers CLAIM:DELTA...] [--requires PROPOSAL...]
            [--works P] WRITE
  dialectic done PROPOSAL WRITE
  dialectic drop PROPOSAL --why TEXT WRITE
  dialectic show|moved|runs|score|json --store DIR [--at INSTANT] [--untrusted ACTOR...]
  dialectic tests [CLAIM] --store DIR [--at INSTANT] [--untrusted ACTOR...]
  dialectic why CLAIM --store DIR [--at INSTANT] [--untrusted ACTOR...]
  dialectic context NAME --store DIR [--json] [--at INSTANT] [--untrusted ACTOR...]
  dialectic plan --store DIR [--discount G] [--at INSTANT] [--untrusted ACTOR...]
where WRITE is --store DIR --actor ACTOR [--at INSTANT]; P, D, W and DELTA are numbers in [0, 1] with at most three
decimals (W above 0), X is a finite number, whose unit is 1 where it has none, HOURS is a positive number of hours of
the scarce resource, G is a discount per hour in (0, 1] (0.99 when absent), and R is a ratio of the coarse scale:
1/100, 1/20, 1/5, 1/2, 1, 2, 5, 20 or 100; OBJECT is the name that a write printed";

/// A command's words: its positional arguments, and its flags, each with its values in order.
struct Args {
    positional: Vec<String>,
    flags: BTreeMap<String, Vec<String>>,
}

impl Args {
    fn parse(words: &[String]) -> Result<Args, String> {
        let mut args = Args { positional: Vec::new(), flags: BTreeMap::new() };
        let mut words = words.iter();
        while let Some(word) = words.next() {
            match word.strip_prefix("--") {
                Some("json") => _ = args.flags.insert("json".to_owned(), Vec::new()),
                Some(flag) => {
                    let value = words.next().ok_or(format!("--{flag} needs a value"))?;
                    args.flags.entry(flag.to_owned()).or_default().push(value.clone());
                }
                None => args.positional.push(word.clone()),
            }
        }
        Ok(args)
    }

    fn many(&mut self, flag: &str) -> Vec<String> {
        self.flags.remove(flag).unwrap_or_default()
    }

    /// Whether the flag, which takes no value, is given.
    fn given(&mut self, flag: &str) -> bool {
        self.flags.remove(flag).is_some()
    }

    fn maybe(&mut self, flag: &str) -> Result<Option<String>, String> {
        match self.many(flag).as_slice() {
            [] => Ok(None),
            [one] => Ok(Some(one.clone())),
            _ => Err(format!("--{flag} is given more than once")),
        }
    }

    fn need(&mut self, flag: &str) -> Result<String, String> {
        self.maybe(flag)?.ok_or(format!("--{flag} is needed"))
    }

    /// Refuses a flag or a word that the command did not read.
    fn done(self, positional: usize) -> Result<(), String> {
        if let Some(flag) = self.flags.keys().next() {
            return Err(format!("--{flag} is not a flag of this command"));
        }
        match self.positional.get(positional) {
            Some(word) => Err(format!("{word:?} is not an argument of this command")),
            None => Ok(()),
        }
    }
}

/// A number in [0, 1] with at most three decimals, in thousandths.
fn thousandths(text: &str) -> Result<i64, String> {
    let refused = || format!("{text} is not a number from 0 to 1 with at most three decimals");
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty() || fraction.len() > 3 || !(whole.chars().chain(fraction.chars())).all(|c| c.is_ascii_digit()) {
        return Err(refused());
    }
    let n = whole.parse::<i64>().map_err(|_| refused())? * 1000 + format!("{fraction:0<3}").parse::<i64>().unwrap_or(0);
    if n > 1000 { Err(refused()) } else { Ok(n) }
}

/// A number with at most three decimals, in thousandths, from `low` to `high` thousandths.
fn scaled(text: &str, low: i64, high: i64) -> Result<i64, String> {
    let refused = || {
        format!(
            "{text} is not a number from {} to {} with at most three decimals",
            low as f64 / 1000.0,
            high as f64 / 1000.0
        )
    };
    let n = (text.parse::<f64>().map_err(|_| refused())? * 1000.0).round();
    if (n / 1000.0 - text.parse::<f64>().unwrap_or(f64::NAN)).abs() > 1e-9 || n < low as f64 || n > high as f64 {
        return Err(refused());
    }
    Ok(n as i64)
}

/// `CLAIM:a[:b]`: the claim, then `count` numbers in [0, 1].
fn claim_with(flag: &str, text: &str, count: usize) -> Result<(String, Vec<i64>), String> {
    let mut parts = text.rsplitn(count + 1, ':');
    let numbers: Option<Vec<&str>> = (0..count).map(|_| parts.next()).collect();
    match (parts.next(), numbers) {
        (Some(claim), Some(mut numbers)) => {
            numbers.reverse();
            Ok((claim.to_owned(), numbers.into_iter().map(thousandths).collect::<Result<_, _>>()?))
        }
        _ => Err(format!("--{flag} {text} is not CLAIM followed by {count} number(s), joined by colons")),
    }
}

fn instant(text: &str) -> Result<Instant, String> {
    parse_iso(text).map_err(|e| e.0)
}

fn count(flag: &str, text: &str) -> Result<u32, String> {
    text.parse().map_err(|_| format!("--{flag} {text} is not a count"))
}

fn ratio(text: &str) -> Result<Step, String> {
    Step::written(text).ok_or(format!("ratio {text} is not one of 1/100, 1/20, 1/5, 1/2, 1, 2, 5, 20, 100"))
}

fn concerns(args: &mut Args) -> Result<Vec<Concern>, String> {
    args.many("concern")
        .iter()
        .map(|c| match c.as_str() {
            "asymmetric" => Ok(Concern::Asymmetric),
            "selective" => Ok(Concern::Selective),
            other => Err(format!("concern {other} is not asymmetric or selective")),
        })
        .collect()
}

fn rule(text: &str) -> Result<Rule, String> {
    match text {
        "all" => Ok(Rule::All),
        "any" => Ok(Rule::Any),
        other => Err(format!("rule {other} is not all or any")),
    }
}

fn verdict(text: &str) -> Result<Verdict, String> {
    match text {
        "held" => Ok(Verdict::Held),
        "failed" => Ok(Verdict::Failed),
        other => Err(format!("outcome {other} is not held or failed")),
    }
}

fn on(args: &mut Args) -> Result<On, String> {
    Ok(On {
        claim: args.need("claim")?,
        cell: args.need("cell")?,
        group: args.need("group")?,
        seeds: args.maybe("seeds")?.map_or(Ok(1), |s| count("seeds", &s))?,
    })
}

/// The words of a flag, which are not blank.
fn said(args: &mut Args, flag: &str) -> Result<Said, String> {
    Said::new(args.need(flag)?).ok_or(format!("--{flag} says something"))
}

/// The object that a flag names: the name that a write printed.
fn object(flag: &str, text: &str) -> Result<Hash, String> {
    Hash::new(text).map_err(|_| format!("--{flag} {text} is not the name of an object, as a write prints it"))
}

/// The measurement of `quantity` on `run` that stands, for a view that names it; `on` says which thing it was measured
/// on, where the run has it on several.
fn measurement(read: &Tree, run: &str, quantity: &str, on: Option<&str>) -> Result<Hash, String> {
    let measured = read.runs.get(run).ok_or(format!("{run} is not a run here"))?.measurements.iter();
    let named = measured.filter(|m| m.of.quantity.as_str() == quantity && on.is_none_or(|on| m.of.on.as_str() == on));
    match named.map(|m| m.object).collect::<Vec<_>>().as_slice() {
        [one] => Ok(*one),
        [] => {
            Err(format!("{run} has no measurement of {quantity}{}", on.map_or(String::new(), |on| format!(" on {on}"))))
        }
        _ => Err(format!("{run} measures {quantity} on several things; --on says which")),
    }
}

/// The film `file`, as a run made it.
fn film(file: &str, args: &mut Args) -> Result<Film, String> {
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    let size = args.need("size")?;
    let sides = size.split_once('x').and_then(|(wide, high)| Some((wide.parse().ok()?, high.parse().ok()?)));
    let (wide, high) = sides.ok_or(format!("--size {size} is not WIDExHIGH, such as 640x360"))?;
    Ok(Film {
        sha256: Hash::of_digest(Sha256::digest(&bytes).into()),
        bytes: u64::try_from(bytes.len()).ok().and_then(NonZeroU64::new).ok_or(format!("{file} is empty"))?,
        wide,
        high,
        shows: said(args, "shows")?,
    })
}

/// The record a write command describes, of the entity `name`.
fn record(command: &str, name: &str, args: &mut Args, dag: &store::History) -> Result<Record, String> {
    Ok(match command {
        "claim" => Record::Claim {
            says: args.need("says")?,
            prior: thousandths(&args.need("prior")?)?,
            why: args.need("why")?,
            cells: args.many("cell"),
            rivals: args.many("rival"),
            delivers: args.maybe("delivers")?.map_or(Ok(0), |d| thousandths(&d))?,
        },
        "compose" => Record::Parent {
            says: args.need("says")?,
            rule: rule(&args.need("rule")?)?,
            parts: args.many("part"),
            correlation: match args.maybe("correlation")?.as_deref() {
                None => Correlation::Unmarked,
                Some("independent") => Correlation::Independent,
                Some("correlated") => Correlation::Correlated,
                Some(other) => return Err(format!("correlation {other} is not independent or correlated")),
            },
            delivers: args.maybe("delivers")?.map_or(Ok(0), |d| thousandths(&d))?,
        },
        "predict" => Record::Prediction {
            on: on(args)?,
            rival: args.need("rival")?,
            held_if_claim: thousandths(&args.need("held-if-claim")?)?,
            held_if_rival: thousandths(&args.need("held-if-rival")?)?,
        },
        "recall" => Record::Recall {
            on: on(args)?,
            rival: args.need("rival")?,
            ratio: ratio(&args.need("ratio")?)?,
            verdict: verdict(&args.need("outcome")?)?,
            concerns: concerns(args)?,
        },
        "outcome" => {
            let word = args.positional.get(1).ok_or("an outcome is held or failed")?.clone();
            args.positional.remove(1);
            Record::Outcome { verdict: verdict(&word)?, concerns: concerns(args)? }
        }
        "count" => Record::Count {
            held: count("held", &args.need("held")?)?,
            failed: count("failed", &args.need("failed")?)?,
            concerns: concerns(args)?,
        },
        "tuned" => Record::Tuning { reason: args.need("why")? },
        "indirect" => Record::Indirectness { reason: args.need("why")? },
        "uninformative" => Record::Uninformativeness { reason: args.need("why")? },
        "most" => Record::Most { reason: args.need("why")? },
        "void" => Record::Void { reason: args.need("why")? },
        "lineage" => Record::Lineage { groups: args.many("group") },
        "pool" => Record::Pool { cells: args.many("cell") },
        "observe" => Record::Reading { on: on(args)?, ratio: ratio(&args.need("ratio")?)?, concerns: concerns(args)? },
        "paper" => Record::Paper {
            on: on(args)?,
            ratio: ratio(&args.need("ratio")?)?,
            scope: match args.need("scope")?.as_str() {
                "same" => Scope::Same,
                "near" => Scope::Near,
                "far" => Scope::Far,
                other => return Err(format!("scope {other} is not same, near or far")),
            },
            concerns: concerns(args)?,
        },
        "run" => Record::Run {
            group: args.need("group")?,
            tests: args
                .many("test")
                .iter()
                .map(|name| store::registration(dag, name).ok_or(format!("{name} is not a registered prediction")))
                .collect::<Result<_, _>>()?,
            command: args.need("command")?,
        },
        "end" => {
            let word = args.positional.get(1).ok_or("a run ends well, failed or lost")?.clone();
            args.positional.remove(1);
            Record::End(match word.as_str() {
                "well" => End::Well,
                "failed" => End::Failed(said(args, "why")?),
                "lost" => End::Lost(said(args, "why")?),
                other => return Err(format!("end {other} is not well, failed or lost")),
            })
        }
        "measure" => {
            let value = args.need("value")?;
            let number = value.parse().ok().and_then(|x| Real::new(x).ok());
            let of = Measure {
                quantity: said(args, "name")?,
                value: number.ok_or(format!("--value {value} is not a finite number"))?,
                unit: said(args, "unit")?,
                on: said(args, "on")?,
            };
            let replaces = match args.maybe("replaces")? {
                None => Vec::new(),
                Some(quantity) => match store::standing(dag, name, &quantity, of.on.as_str()).map_err(|e| e.0)? {
                    none if none.is_empty() => {
                        return Err(format!(
                            "{name} has no measurement of {quantity} on {} to replace",
                            of.on.as_str()
                        ));
                    }
                    standing => standing,
                },
            };
            Record::Measurement { of, replaces }
        }
        "film" => {
            let file = args.positional.get(1).ok_or("film needs the file that the run made")?.clone();
            args.positional.remove(1);
            Record::Film(film(&file, args)?)
        }
        "number" => {
            let run = args.need("of")?;
            let on = args.maybe("on")?;
            let read = checked(dag, None, &Trust::default()).map_err(|e| e.0)?;
            let of = measurement(&read, &run, &args.need("name")?, on.as_deref())?;
            Record::Quote { before: args.need("before")?, of, after: args.need("after")? }
        }
        "bars" => {
            let quantity = args.need("name")?;
            let on = args.maybe("on")?;
            let read = checked(dag, None, &Trust::default()).map_err(|e| e.0)?;
            let bar = |text: &String| {
                let (label, run) = text.rsplit_once('=').ok_or(format!("--bar {text} is not LABEL=RUN"))?;
                let label = Said::new(label).ok_or(format!("--bar {text} needs a label"))?;
                Ok::<_, String>((label, measurement(&read, run, &quantity, on.as_deref())?))
            };
            let bars = args.many("bar").iter().map(bar).collect::<Result<Vec<_>, _>>()?;
            Record::Chart { bars: NonEmpty::of(bars).ok_or("--bar is needed")? }
        }
        "finding" => Record::Finding {
            says: said(args, "says")?,
            claims: NonEmpty::of(args.many("claim")).ok_or("--claim is needed")?,
            picture: object("picture", &args.need("picture")?)?,
        },
        "part" => Record::Telling {
            heading: said(args, "heading")?,
            words: said(args, "words")?,
            pictures: args.many("picture").iter().map(|p| object("picture", p)).collect::<Result<_, _>>()?,
        },
        "micropaper" => {
            let sections = args.many("section").iter().map(|s| object("section", s)).collect::<Result<Vec<_>, _>>()?;
            Record::Micropaper {
                title: said(args, "title")?,
                asks: said(args, "asks")?,
                sections: NonEmpty::of(sections).ok_or("--section is needed")?,
                builds_on: args
                    .many("builds-on")
                    .into_iter()
                    .map(|on| Said::new(on).ok_or("--builds-on says something".to_owned()))
                    .collect::<Result<_, _>>()?,
            }
        }
        "goal" => {
            let parts = args.many("part").into_iter().map(|p| mk_ref(p).map_err(|e| e.0)).collect::<Result<_, _>>()?;
            let p = args.maybe("p")?.map(|p| p.parse::<f64>().map_err(|_| format!("--p {p} is not a number")));
            Record::Goal { term: goal(rule(&args.need("rule")?)?, parts, p.transpose()?).map_err(|e| e.0)? }
        }
        "serve" => {
            let parent = args.need("to")?;
            let weight = thousandths(&args.need("weight")?)?;
            let child = args.positional.first().ok_or("serve needs the claim that serves")?.clone();
            Record::Serve { child, parent, weight }
        }
        "propose" => Record::Proposal {
            intent: args.need("says")?,
            cost: scaled(&args.need("cost")?, 1, i64::MAX / 2)?,
            tests: args
                .many("test")
                .iter()
                .map(|t| claim_with("test", t, 2).map(|(claim, n)| (claim, n[0], n[1])))
                .collect::<Result<_, _>>()?,
            adopts: args
                .many("adopt")
                .iter()
                .map(|t| claim_with("adopt", t, 2).map(|(claim, n)| (claim, n[0], n[1])))
                .collect::<Result<_, _>>()?,
            lifts: args
                .many("delivers")
                .iter()
                .map(|d| claim_with("delivers", d, 1).map(|(claim, n)| (claim, n[0])))
                .collect::<Result<_, _>>()?,
            requires: args.many("requires"),
            works: args.maybe("works")?.map_or(Ok(1000), |w| thousandths(&w))?,
        },
        "done" => Record::Close { closing: Closing::Done, reason: String::new() },
        "drop" => Record::Close { closing: Closing::Dropped, reason: args.need("why")? },
        other => return Err(format!("{other} is not a command\n{USAGE}")),
    })
}

/// The entity a write command names: the first word, and for a goal edge the pair, since a claim may serve several.
fn entity(command: &str, args: &Args) -> Result<String, String> {
    let first = args.positional.first().ok_or(format!("{command} needs the name of its record"))?;
    match (command, args.flags.get("to").map(Vec::as_slice)) {
        ("serve", Some([parent])) => Ok(format!("{first}>{parent}")),
        ("serve", _) => Err("--to needs one parent".to_owned()),
        _ => Ok(first.clone()),
    }
}

/// Appends the record a write command describes, and answers its object's name.
fn write(command: &str, mut args: Args) -> Result<String, String> {
    let name = entity(command, &args)?;
    let dir = args.need("store")?;
    let actor = args.need("actor")?;
    let at = match args.maybe("at")? {
        Some(text) => instant(&text)?,
        None => chrono::Local::now().naive_local(),
    };
    let s = store::open(&dir);
    let dag = s.dag().map_err(|e| e.to_string())?;
    let record = record(command, &name, &mut args, &dag)?;
    args.done(1)?;
    let written = store::write(&s, event(&name, at, &actor, &record).map_err(|e| e.0)?).map_err(|e| e.0)?;
    Ok(written.to_hex())
}

fn show(read: &Weighed) -> Vec<String> {
    let tree = &read.tree;
    let said = |interval: Interval| match interval.point {
        Some(p) => format!("{p:.3}"),
        None => format!("[{:.3}, {:.3}]", interval.low, interval.high),
    };
    let mut lines = vec![format!(
        "{:<20} {:<16} {:<23} {:<16} {:<6} {:<11} {:<11} grade",
        "claim", "belief", "likelihood", "next cell", "cells", "confidence", "usefulness"
    )];
    for (name, claim) in &tree.claims {
        let numbers = &read.claims[name];
        let belief = said(numbers.belief);
        let next = said(numbers.next);
        let word = numbers.belief.point.map_or("-".to_owned(), |p| Likelihood::of(p).to_string());
        let (cells, notes) = match &claim.kind {
            Kind::Leaf(leaf) => (
                format!("{}/{}", tested_log_ratios(&leaf.evidence).len(), scope_pools(tree, leaf)),
                grade(leaf).to_string(),
            ),
            Kind::Parent(parent) => {
                let rule = match parent.rule {
                    Rule::All => "all",
                    Rule::Any => "any",
                };
                let correlation = match parent.correlation {
                    Correlation::Unmarked => "unmarked",
                    Correlation::Independent => "independent",
                    Correlation::Correlated => "correlated",
                };
                ("-".to_owned(), format!("{rule} of {}, {correlation}", parent.parts.join(", ")))
            }
        };
        lines.push(format!(
            "{name:<20} {belief:<16} {word:<23} {next:<16} {cells:<6} {:<11} {:<11.3} {notes}",
            numbers.confidence.to_string(),
            numbers.usefulness,
        ));
    }
    match &read.goal {
        Some((goal, value)) => {
            lines.push(format!("goal: {}", dialectic::print_term(goal)));
            lines.push(format!("goal at the expected deliveries: {value:.3}"));
        }
        None => lines.push("goal: none written".to_owned()),
    }
    for serve in &tree.serves {
        lines.push(format!("serves: {} -> {} with weight {:.3}", serve.child, serve.parent, serve.weight));
    }
    for lineage in &tree.lineages {
        let names: Vec<&str> = lineage.names.iter().map(String::as_str).collect();
        let groups: Vec<&str> = lineage.groups.iter().map(String::as_str).collect();
        lines.push(format!("lineage {}: {}", names.join(", "), groups.join(", ")));
    }
    let withdrawn: Vec<&str> = tree
        .claims
        .values()
        .filter_map(|claim| match &claim.kind {
            Kind::Leaf(leaf) => Some(&leaf.evidence),
            Kind::Parent(_) => None,
        })
        .flatten()
        .filter(|e| matches!(&e.source, Source::Prediction(p) if p.outcome == Outcome::Void))
        .map(|e| e.id.as_str())
        .collect();
    if !withdrawn.is_empty() {
        lines.push(format!("withdrawn: {}", withdrawn.join(", ")));
    }
    let marked = |marked: &dyn Fn(&Evidence) -> bool| -> Vec<&str> {
        tree.claims
            .values()
            .filter_map(|claim| match &claim.kind {
                Kind::Leaf(leaf) => Some(&leaf.evidence),
                Kind::Parent(_) => None,
            })
            .flatten()
            .filter(|e| marked(e))
            .map(|e| e.id.as_str())
            .collect()
    };
    for (word, ids) in [
        ("indirect", marked(&|e| e.directness == Directness::Indirect)),
        ("uninformative", marked(&|e| e.informativeness == Informativeness::Uninformative)),
    ] {
        if !ids.is_empty() {
            lines.push(format!("{word}: {}", ids.join(", ")));
        }
    }
    let most: Vec<&str> = tree
        .claims
        .iter()
        .filter(|(_, claim)| matches!(&claim.kind, Kind::Leaf(leaf) if leaf.reach == Reach::Most))
        .map(|(name, _)| name.as_str())
        .collect();
    if !most.is_empty() {
        lines.push(format!("said of most of their scope: {}", most.join(", ")));
    }
    for pool in &tree.pools {
        let names: Vec<&str> = pool.names.iter().map(String::as_str).collect();
        let cells: Vec<&str> = pool.cells.iter().map(String::as_str).collect();
        lines.push(format!("pool {}: {}", names.join(", "), cells.join(", ")));
    }
    lines
}

/// The number of pools in a claim's scope: its cells, with the cells of one pool counted once.
fn scope_pools(tree: &Tree, leaf: &Leaf) -> usize {
    leaf.cells.iter().map(|c| pool_of(&tree.pools, c)).collect::<BTreeSet<_>>().len()
}

/// The open proposals that can start, by index, then those that wait on others.
fn plan_lines(read: &Weighed, discount: f64) -> Vec<String> {
    let mut lines = vec![format!(
        "{:<7} {:<7} {:<12} {:<9} {:<9} {:<8} {:<20} chain",
        "index", "value", "information", "adoption", "progress", "cost", "proposal"
    )];
    let ranked = plan(read, discount);
    let row = |r: &dialectic::plan::Ranked| {
        let cost = read.tree.proposals[r.name].cost;
        format!(
            "{:<7.4} {:<7.4} {:<12.4} {:<9.4} {:<9.4} {:<8.2} {:<20} {}",
            r.index,
            r.worth.value,
            r.worth.information,
            r.worth.adoption,
            r.worth.progress,
            cost,
            r.name,
            r.chain.join(" -> ")
        )
    };
    let (ready, waiting): (Vec<_>, Vec<_>) = ranked.iter().partition(|r| r.waiting.is_empty());
    lines.extend(ready.into_iter().map(row));
    if !waiting.is_empty() {
        lines.push("waiting on others:".to_owned());
        lines.extend(waiting.into_iter().map(|r| format!("{}   (needs {})", row(r), r.waiting.join(", "))));
    }
    lines
}

/// The claims whose belief has moved, the one that moved last first, each with the way its evidence took it.
fn moved(read: &Weighed) -> Vec<String> {
    let head = format!("{:<6} {:<6} {:<7} {:<20} {:<12} claim", "from", "to", "pieces", "last", "evidence");
    let rows = read.latest.iter().map(|of| {
        let last = &of.first.evidence;
        let (from, to, pieces) = (of.from(), of.to(), of.rows().count());
        format!("{from:<6.3} {to:<6.3} {pieces:<7} {:<20} {:<12} {}", iso(last.at), last.id, of.claim)
    });
    std::iter::once(head).chain(rows).collect()
}

/// The claims with an open test, each with its most urgent one and how many more it has; of one claim, every open test.
fn tests(read: &Weighed, claim: Option<&str>) -> Result<Vec<String>, String> {
    let mut lines = vec![format!(
        "{:<6} {:<9} {:<11} {:<20} {:<12} {:<5} {:<8} {:<8} rival",
        "price", "movement", "usefulness", "claim", "prediction", "more", "P(h|H)", "P(h|R)"
    )];
    let row = |name: &str, t: &OpenTest, more: String| {
        let (h, r) = t.held_if;
        format!(
            "{:<6.3} {:<9.3} {:<11.3} {name:<20} {:<12} {more:<5} {h:<8.2} {r:<8.2} {}",
            t.price, t.movement, t.usefulness, t.evidence.id, t.rival
        )
    };
    match claim {
        None => lines.extend(read.tests.iter().map(|of| row(&of.claim, &of.first, of.rest.len().to_string()))),
        Some(name) if read.claims.contains_key(name) => {
            let own = read.tests.iter().filter(|of| of.claim == name).flat_map(Of::rows);
            lines.extend(own.map(|t| row(name, t, "-".to_owned())));
        }
        Some(name) => return Err(format!("{name} is not a claim here")),
    }
    for (name, claim) in read.tree.claims.iter().filter(|(name, _)| claim.is_none_or(|only| only == *name)) {
        let Kind::Leaf(leaf) = &claim.kind else { continue };
        for e in leaf
            .evidence
            .iter()
            .filter(|e| matches!(&e.source, Source::Prediction(p) if p.outcome == Outcome::Contested))
        {
            lines.push(format!("contested: {} on {name}: two outcomes were written apart, so it moves nothing", e.id));
        }
    }
    Ok(lines)
}

/// How the belief in a claim tested directly came about: its prior, then each piece of evidence with the belief after it.
fn why(read: &Weighed, name: &str) -> Result<Vec<String>, String> {
    let claim = read.tree.claims.get(name).ok_or(format!("{name} is not a claim here"))?;
    let Kind::Leaf(leaf) = &claim.kind else {
        return Err(format!("{name} is composed of other claims; ask why of its parts"));
    };
    let mut lines =
        vec![claim.says.clone(), format!("{:.3}  prior by {}: {}", leaf.prior.p, leaf.prior.by, leaf.prior.why)];
    lines.extend(read.claims[name].course.iter().map(|m| {
        format!(
            "{:.3}  {} {} at a ratio of {}, in {}",
            m.to,
            iso(m.evidence.at),
            m.evidence.id,
            m.ratio,
            m.evidence.cell
        )
    }));
    Ok(lines)
}

/// The runs that are going, the longest first, each with the claims its tests bear on, and how many have ended.
fn runs(read: &Weighed) -> Vec<String> {
    let mut lines = vec![format!("{:<20} {:<12} {:<16} tests", "launched", "by", "run")];
    lines.extend(read.going.iter().map(|name| {
        let run = &read.tree.runs[name];
        let on = |test: &String| match Exhibit::of(read, test) {
            Some(exhibit) => format!("{test} on {}", exhibit.claim),
            None => test.clone(),
        };
        let tests: Vec<String> = run.tests.iter().map(on).collect();
        let tests = if tests.is_empty() { "-".to_owned() } else { tests.join(", ") };
        format!("{:<20} {:<12} {name:<16} {tests}", iso(run.written.at), run.written.by)
    }));
    let mut ends = [0; 3];
    for run in read.tree.runs.values() {
        match &run.state {
            State::Going => {}
            State::Ended { end: End::Well, .. } => ends[0] += 1,
            State::Ended { end: End::Failed(_), .. } => ends[1] += 1,
            State::Ended { end: End::Lost(_), .. } => ends[2] += 1,
        }
    }
    let [well, failed, lost] = ends;
    lines.push(format!("going: {}; ended well: {well}; failed: {failed}; lost: {lost}", read.going.len()));
    lines
}

/// What surrounds a claim, a piece of evidence, a proposal or a run, for whoever takes it up.
fn context(read: &Weighed, name: &str) -> Result<Vec<String>, String> {
    let seen = read.tree.at;
    Ok(match node(read, name)? {
        Node::Claim(context) => claim_lines(read, &context),
        Node::Evidence(exhibit) => {
            let claim = &read.tree.claims[exhibit.claim];
            let head = vec![format!("on {}: {}", exhibit.claim, words::title(exhibit.claim, claim))];
            [indented(vec![words::exhibit(&exhibit, seen)]), head, indented(history(&exhibit, seen))].concat()
        }
        Node::Run(name, run, tests) => {
            let section = |heading: &str, rows: Vec<(String, String)>| {
                if rows.is_empty() { Vec::new() } else { [vec![heading.to_owned()], indented(rows)].concat() }
            };
            let measured = run.measurements.iter().map(|m| words::measurement(m, seen)).collect();
            let tested = tests.iter().map(|exhibit| {
                let (said, under) = words::exhibit(exhibit, seen);
                let claim = words::title(exhibit.claim, &read.tree.claims[exhibit.claim]);
                (format!("{said} [{under}]"), format!("on {}: {claim}", exhibit.claim))
            });
            let films = run.films.iter().map(|film| (words::film(film, name), String::new()));
            [
                indented(words::run(name, run, seen)),
                section("measured:", measured),
                section("it made:", films.collect()),
                section("it tests:", tested.collect()),
            ]
            .concat()
        }
        Node::Micropaper(micropaper, dated) => printed(read, name, micropaper, dated),
        Node::Proposal(proposal, remarks, claims) => {
            let head = [vec![format!("{name}: {}", words::intent(name, proposal))], words::proposal(proposal)].concat();
            let done = |other: &&String| read.tree.proposals[*other].status == Status::Done;
            let waits = proposal.requires.iter().filter(|other| !done(other));
            let requires = match proposal.status {
                Status::Open => waits.map(|other| format!("It waits for {other}.")).collect(),
                Status::Done | Status::Dropped | Status::Contested => Vec::new(),
            };
            let remarks = indented(remarks.iter().map(|r| words::remark(r, seen)).collect());
            let claims = claims
                .iter()
                .flat_map(|of| [vec![format!("what surrounds {}:", of.name)], claim_lines(read, of)].concat())
                .collect();
            [head, requires, remarks, claims].concat()
        }
    })
}

fn node<'a>(read: &'a Weighed, name: &str) -> Result<Node<'a>, String> {
    Node::of(read, name)
        .ok_or(format!("{name} is not a claim, a piece of evidence, a proposal, a run or a micropaper here"))
}

/// A micropaper as a page shows it: its question, then each finding with its picture and the claims it rests on, with
/// what is told between them.
fn printed(read: &Weighed, name: &str, micropaper: &Micropaper, dated: &Dated) -> Vec<String> {
    let seen = read.tree.at;
    let mut lines = vec![format!("{name}: {}", words::sentence(micropaper.title.as_str()))];
    let moved = dated.moved();
    if moved > 0 {
        lines.push(words::moved_findings(moved, micropaper.findings().count()));
    }
    lines.push(format!("It answers: {}", micropaper.asks.as_str()));
    lines.push(words::written(&micropaper.written, seen));
    for (section, since) in micropaper.sections().zip(&dated.sections) {
        match section {
            Section::Finding(finding) => lines.extend(stated(read, finding, since)),
            Section::Telling(telling) => lines.extend(told(read, telling, since)),
        }
    }
    if !micropaper.builds_on.is_empty() {
        lines.push("it builds on:".to_owned());
        lines.extend(micropaper.builds_on.iter().map(|on| format!("  {}", on.as_str())));
    }
    lines
}

/// A finding: its statement, what has been learned since, its picture and the claims it rests on.
fn stated(read: &Weighed, finding: &Finding, since: &Since) -> Vec<String> {
    let seen = read.tree.at;
    let several = !finding.claims.rest.is_empty();
    let mut lines = vec![format!("{}: {}", finding.name, finding.says.as_str())];
    lines.extend(indented_lines(
        since
            .shifted
            .iter()
            .map(|s| {
                let title = several.then(|| words::title(&s.claim, &read.tree.claims[&s.claim]));
                words::shifted(title.as_deref(), s.then, s.now)
            })
            .chain(since.newer.map(|at| words::newer(at, seen)))
            .collect(),
    ));
    lines.extend(indented_lines(drawing(draw(&finding.picture, &read.tree.runs))));
    lines.push("  it rests on:".to_owned());
    lines.extend(finding.claims.iter().map(|claim| {
        let title = words::title(claim, &read.tree.claims[claim]);
        format!("    {claim}: {title} ({})", words::sure(read.claims[claim].belief))
    }));
    lines
}

/// A section that only tells.
fn told(read: &Weighed, telling: &Telling, since: &Since) -> Vec<String> {
    let mut lines = vec![format!("{}:", telling.heading.as_str()), format!("  {}", telling.words.as_str())];
    lines.extend(since.newer.map(|at| format!("  {}", words::newer(at, read.tree.at))));
    for picture in &telling.pictures {
        lines.extend(indented_lines(drawing(draw(picture, &read.tree.runs))));
    }
    lines
}

fn indented_lines(lines: Vec<String>) -> Vec<String> {
    lines.into_iter().map(|line| format!("  {line}")).collect()
}

/// A drawing in lines, each number with the run it was measured on.
fn drawing(drawing: Drawing<'_>) -> Vec<String> {
    let number = |label: &Said, number: Drawn<'_>| {
        format!("{}: {} [{}]", label.as_str(), words::amount(&number.measurement.of), number.run)
    };
    match drawing {
        Drawing::Number { before, number, after } => {
            vec![format!("{before}{}{after} [{}]", words::amount(&number.measurement.of), number.run)]
        }
        Drawing::Bars(bars) => {
            let caption = words::caption(bars.iter().map(|bar| &bar.number.measurement.of));
            std::iter::once(caption).chain(bars.iter().map(|bar| number(bar.label, bar.number))).collect()
        }
        Drawing::Apart(rows) => std::iter::once(words::APART.to_owned())
            .chain(rows.iter().map(|(label, drawn)| number(label, *drawn)))
            .collect(),
        Drawing::Film { run, film } => vec![words::film(film, run)],
        Drawing::Unread => vec![words::UNREAD.to_owned()],
    }
}

fn indented(rows: Vec<(String, String)>) -> Vec<String> {
    let row = |(said, under): (String, String)| {
        if under.is_empty() { format!("  {said}") } else { format!("  {said} [{under}]") }
    };
    rows.into_iter().map(row).collect()
}

/// The history of a piece of evidence, each line with what stands under it.
fn history(exhibit: &Exhibit<'_>, seen: Instant) -> Vec<(String, String)> {
    words::told(exhibit, seen).into_iter().map(|told| (told.said, told.under)).collect()
}

fn claim_lines(read: &Weighed, context: &Context<'_>) -> Vec<String> {
    let seen = read.tree.at;
    let row = |name: &&str| {
        let title = words::title(name, &read.tree.claims[*name]);
        format!("  {name}: {title} ({})", words::sure(read.claims[*name].belief))
    };
    let section = |heading: String, rows: Vec<String>| {
        if rows.is_empty() { rows } else { [vec![heading], rows].concat() }
    };
    let mut lines = vec![
        format!("{}: {}", context.name, words::title(context.name, context.claim)),
        format!(
            "{}. {}",
            words::sure(context.numbers.belief),
            words::standing(context.numbers, read.tree.goal.as_ref())
        ),
    ];
    if read.tree.goal.is_some() {
        lines.push(words::purpose(context).to_owned());
    }
    lines.extend(section("way to the goal:".into(), context.up.iter().flatten().map(row).collect()));
    for above in &context.above {
        lines.push(format!("above it: {}: {}", row(&above.parent).trim_start(), words::edge(above)));
        lines.extend(section(format!("beside it, for {}:", above.parent), above.siblings.iter().map(row).collect()));
    }
    if let Kind::Parent(parent) = &context.claim.kind {
        let parts = parent.parts.iter().map(|part| row(&part.as_str())).collect();
        lines.extend(section(format!("{}:", words::rule(parent.rule).to_lowercase()), parts));
    }
    lines.extend(section("beneath it:".into(), context.beneath.iter().map(row).collect()));
    let evidence = |exhibit: &Exhibit<'_>| {
        let told = indented(history(exhibit, seen)).into_iter().map(|line| format!("  {line}"));
        indented(vec![words::exhibit(exhibit, seen)]).into_iter().chain(told).collect::<Vec<_>>()
    };
    lines.extend(section("what moved it, the latest first:".into(), context.moved.iter().flat_map(evidence).collect()));
    lines.extend(section("what moved nothing:".into(), context.idle.iter().flat_map(evidence).collect()));
    let open = context.open.iter().map(words::open).collect();
    lines.extend(section("open predictions:".into(), indented(open)));
    let prior = match &context.claim.kind {
        Kind::Leaf(leaf) => vec![(words::prior(&leaf.prior), words::sentence(&leaf.prior.why))],
        Kind::Parent(_) => Vec::new(),
    };
    let reasons = prior.into_iter().chain(context.remarks.iter().map(|r| words::remark(r, seen))).collect();
    lines.extend(section("reasons:".into(), indented(reasons)));
    lines
}

fn score(tree: &Tree) -> Vec<String> {
    let mut by: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    let all = scored(tree);
    for s in &all {
        by.entry(s.by.as_str()).or_default().push(brier(s.forecast, s.held));
    }
    let mut lines = vec![format!("{:<20} {:<9} brier", "registrant", "outcomes")];
    for (name, scores) in &by {
        lines.push(format!("{name:<20} {:<9} {:.3}", scores.len(), scores.iter().sum::<f64>() / scores.len() as f64));
    }
    let (rate, n) = base_rate(tree);
    lines.push(format!(
        "{:<20} {n:<9} {:.3}   (a constant forecast of {rate:.3}: the bar to beat)",
        "base rate",
        rate * (1.0 - rate)
    ));
    lines
}

/// The lines a read command prints: the confirmed reading, then, where a writer is untrusted and the reading that
/// trusts every writer differs, its lines that the confirmed reading does not have.
fn read(command: &str, mut args: Args) -> Result<Vec<String>, String> {
    let discount = match command {
        "plan" => match args.maybe("discount")? {
            None => DISCOUNT,
            Some(g) => match g.parse::<f64>() {
                Ok(g) if g > 0.0 && g <= 1.0 => g,
                _ => return Err(format!("--discount {g} is not a number in (0, 1]")),
            },
        },
        _ => DISCOUNT,
    };
    let subject = args.positional.first().cloned();
    let as_json = command == "json" || (command == "context" && args.given("json"));
    let dir = args.need("store")?;
    let at = args.maybe("at")?.map(|t| instant(&t)).transpose()?;
    let untrusted = args
        .many("untrusted")
        .into_iter()
        .map(|a| Actor::new(a).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    args.done(usize::from(matches!(command, "why" | "tests" | "context")))?;
    let dag = store::open(&dir).dag().map_err(|e| e.to_string())?;
    let trust = Trust::except(untrusted);
    let names: Vec<&str> = trust.untrusted().iter().map(Actor::as_str).collect();
    let render = |read: &Weighed| match (command, &subject) {
        ("show", _) => Ok(show(read)),
        ("tests", claim) => tests(read, claim.as_deref()),
        ("moved", _) => Ok(moved(read)),
        ("runs", _) => Ok(runs(read)),
        ("json", _) => Ok(vec![json::reading(read, &names).to_string()]),
        ("plan", _) => Ok(plan_lines(read, discount)),
        ("context", Some(name)) if as_json => Ok(vec![json::node(read, name, &node(read, name)?, &names).to_string()]),
        ("context", Some(name)) => context(read, name),
        ("context", None) => {
            Err("context needs the name of a claim, a piece of evidence, a proposal or a run".to_owned())
        }
        ("why", Some(claim)) => why(read, claim),
        ("why", None) => Err("why needs the name of a claim".to_owned()),
        _ => Ok(score(&read.tree)),
    };
    let weighed = |trust: &Trust| tree(&dag, at, trust).map(Weighed::of).map_err(|e| e.0);
    let confirmed = weighed(&trust)?;
    let whom = if names.is_empty() {
        "trusting every writer".to_owned()
    } else {
        format!("not trusting {}", names.join(", "))
    };
    let shown = render(&confirmed)?;
    if as_json {
        return Ok(shown);
    }
    let mut lines = vec![format!("read at {}, {whom}", iso(confirmed.tree.at))];
    if !names.is_empty() {
        let claimed = render(&weighed(&Trust::default())?)?;
        let differing: Vec<String> = claimed.into_iter().filter(|line| !shown.contains(line)).collect();
        lines.extend(shown);
        if !differing.is_empty() {
            lines.push("trusting every writer, it reads instead:".to_owned());
            lines.extend(differing);
        }
    } else {
        lines.extend(shown);
    }
    Ok(lines)
}

fn print(lines: &[String]) -> std::io::Result<()> {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for line in lines {
        writeln!(out, "{line}")?;
    }
    out.flush()
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = words.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let result = Args::parse(rest).and_then(|args| match command.as_str() {
        "init" => match args.positional.as_slice() {
            [dir] if args.flags.is_empty() => {
                store::init(Path::new(dir)).map(|genesis| vec![genesis.to_hex()]).map_err(|e| e.0)
            }
            _ => Err(USAGE.to_owned()),
        },
        "show" | "moved" | "runs" | "tests" | "score" | "json" | "plan" | "why" | "context" => read(command, args),
        _ => write(command, args).map(|name| vec![name]),
    });
    match result {
        Ok(lines) => match print(&lines) {
            Ok(()) => ExitCode::SUCCESS,
            // The reader, such as `head`, has seen enough.
            Err(e) if e.kind() == ErrorKind::BrokenPipe => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("dialectic {command}: {e}");
                ExitCode::FAILURE
            }
        },
        Err(e) => {
            eprintln!("dialectic {command}: {e}");
            ExitCode::FAILURE
        }
    }
}
