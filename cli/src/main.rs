//! `dialectic COMMAND`: writes a project's records into a Prodrome store, and prints what a reading of the store
//! computes (docs/design.typ).
//!
//! - `init DIR` begins a store.
//! - `claim`, `compose`, `predict`, `recall`, `outcome`, `count`, `tuned`, `indirect`, `uninformative`, `most`, `void`, `observe`, `paper`,
//!   `lineage`, `pool`, `run`, `goal`, `serve`, `propose`, `done` and `drop` each append one event under `--actor`, dated `--at` (the clock when it is absent), and print the new
//!   object's name. A record that a reading of the store would refuse is not written.
//! - `show` prints each claim's belief, likelihood word, generality to the next pool of cells, tested pools over the
//!   pools of its scope, confidence and usefulness, then the goal as a Prodrome term and its value, then each lineage of
//!   groups and each pool of cells that the reading counts as one unit of evidence; `moved` prints the claims whose belief has moved, the last first; `tests` prints the
//!   claims with an open prediction by the most urgent one of each, and `tests CLAIM` every open prediction on a claim; `score` prints the Brier score of each registrant's stated predictions, beside the base rate's;
//!   `plan` prints the open proposals that can start, ranked by the Gittins index of their best chain, then those that
//!   wait on others; `why CLAIM` prints how the belief in a claim came about; `json` prints the confirmed reading as one JSON object for a program (each claim's statement, numbers at full
//!   precision, and its evidence with outcomes).
//!   Each reads the store at `--at` (every write when it is absent). With `--untrusted ACTOR`, it reads that actor's
//!   results as claims, and after the confirmed reading prints the lines of the reading that trusts every writer where
//!   the two differ.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufWriter, ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;

use dialectic::Weighed;
use dialectic::belief::tested_log_ratios;
use dialectic::bounds::Interval;
use dialectic::context::{Context, Edge, Exhibit, Node, Stands};
use dialectic::grade::grade;
use dialectic::plan::{DISCOUNT, plan};
use dialectic::reading::tree;
use dialectic::record::{
    Bearing, Concern, Correlation, Directness, Evidence, Forecast, Informativeness, Kind, Leaf, Mark, Outcome,
    Proposal, Reach, Remark, Rule, Scope, Source, Status, Tree, Written, pool_of,
};
use dialectic::rows::Of;
use dialectic::scale::{Likelihood, Step};
use dialectic::schema::{Closing, On, Record, Verdict, event};
use dialectic::score::{base_rate, brier, scored};
use dialectic::store::{self, Trust};
use dialectic::words;
use dialectic::worth::{OpenTest, goal};
use prodrome_data::event::Actor;
use prodrome_fpl::fpl::{Instant, iso, mk_ref, parse_iso};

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
  dialectic goal NAME --rule all|any --part CLAIM... [--p P] WRITE
  dialectic serve CHILD --to PARENT --weight W WRITE
  dialectic propose NAME --says TEXT --cost HOURS [--test CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL...]
            [--adopt CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL...] [--delivers CLAIM:DELTA...] [--requires PROPOSAL...]
            [--works P] WRITE
  dialectic done PROPOSAL WRITE
  dialectic drop PROPOSAL --why TEXT WRITE
  dialectic show|moved|score|json --store DIR [--at INSTANT] [--untrusted ACTOR...]
  dialectic tests [CLAIM] --store DIR [--at INSTANT] [--untrusted ACTOR...]
  dialectic why CLAIM --store DIR [--at INSTANT] [--untrusted ACTOR...]
  dialectic context NAME --store DIR [--json] [--at INSTANT] [--untrusted ACTOR...]
  dialectic plan --store DIR [--discount G] [--at INSTANT] [--untrusted ACTOR...]
where WRITE is --store DIR --actor ACTOR [--at INSTANT]; P, D, W and DELTA are numbers in [0, 1] with at most three
decimals (W above 0), HOURS is a positive number of hours of
the scarce resource, G is a discount per hour in (0, 1] (0.99 when absent), and R is a ratio of the coarse scale:
1/100, 1/20, 1/5, 1/2, 1, 2, 5, 20 or 100";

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

/// The record a write command describes.
fn record(command: &str, args: &mut Args, dag: &store::History) -> Result<Record, String> {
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
    let record = record(command, &mut args, &dag)?;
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

/// A text as a JSON string.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn number(x: f64) -> String {
    format!("{x}")
}

fn interval(i: Interval) -> String {
    let point = i.point.map_or("null".to_owned(), number);
    format!("{{\"low\": {}, \"high\": {}, \"point\": {point}}}", number(i.low), number(i.high))
}

fn list(items: Vec<String>) -> String {
    format!("[{}]", items.join(", "))
}

fn texts(items: &mut dyn Iterator<Item = &str>) -> String {
    list(items.map(quoted).collect())
}

/// A piece of evidence's kind and outcome, in one word each.
fn kind_and_outcome(evidence: &Evidence) -> (&'static str, &'static str) {
    match &evidence.source {
        Source::Reading(_) => ("reading", "read"),
        Source::Paper(..) => ("paper", "read"),
        Source::Prediction(p) => ("prediction", outcome_word(p.outcome)),
    }
}

fn outcome_word(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Open => "open",
        Outcome::Held => "held",
        Outcome::Failed => "failed",
        Outcome::Runs { .. } => "counted",
        Outcome::Void => "withdrawn",
        Outcome::Contested => "contested",
    }
}

fn status(proposal: &Proposal) -> &'static str {
    match proposal.status {
        Status::Open => "open",
        Status::Done => "done",
        Status::Dropped => "dropped",
        Status::Contested => "contested",
    }
}

fn rule_word(rule: Rule) -> &'static str {
    match rule {
        Rule::All => "all",
        Rule::Any => "any",
    }
}

/// The reading as one JSON object, for a program: what `show` prints, with each number at full precision, each
/// claim's statement, and each piece of evidence with its outcome.
fn json(read: &Weighed) -> Vec<String> {
    let tree = &read.tree;
    let mut claims = Vec::new();
    for (name, claim) in &tree.claims {
        let numbers = &read.claims[name];
        let mut fields = vec![
            format!("\"name\": {}", quoted(name)),
            format!("\"says\": {}", quoted(&claim.says)),
            format!("\"belief\": {}", interval(numbers.belief)),
            format!(
                "\"likelihood\": {}",
                numbers.belief.point.map_or("null".to_owned(), |p| quoted(&Likelihood::of(p).to_string()))
            ),
            format!("\"next_cell\": {}", interval(numbers.next)),
            format!("\"confidence\": {}", quoted(&numbers.confidence.to_string())),
            format!("\"usefulness\": {}", number(numbers.usefulness)),
        ];
        match &claim.kind {
            Kind::Leaf(leaf) => {
                let evidence = leaf.evidence.iter().map(|e| {
                    let (kind, outcome) = kind_and_outcome(e);
                    format!(
                        "{{\"id\": {}, \"kind\": \"{kind}\", \"outcome\": \"{outcome}\", \"cell\": {}, \"group\": {}, \"at\": {}, \"indirect\": {}, \"uninformative\": {}}}",
                        quoted(&e.id),
                        quoted(&e.cell),
                        quoted(&e.group),
                        quoted(&iso(e.at)),
                        e.directness == Directness::Indirect,
                        e.informativeness == Informativeness::Uninformative
                    )
                });
                fields.extend([
                    "\"kind\": \"tested\"".to_owned(),
                    format!("\"prior\": {}", number(leaf.prior.p)),
                    format!("\"why\": {}", quoted(&leaf.prior.why)),
                    format!("\"cells\": {}", texts(&mut leaf.cells.iter().map(String::as_str))),
                    format!(
                        "\"reach\": \"{}\"",
                        match leaf.reach {
                            Reach::Tested => "tested",
                            Reach::Most => "most",
                        }
                    ),
                    format!("\"tested_pools\": {}", tested_log_ratios(&leaf.evidence).len()),
                    format!("\"scope_pools\": {}", scope_pools(tree, leaf)),
                    format!("\"grade\": {}", quoted(&grade(leaf).to_string())),
                    format!("\"evidence\": {}", list(evidence.collect())),
                ]);
            }
            Kind::Parent(parent) => fields.extend([
                "\"kind\": \"composed\"".to_owned(),
                format!("\"rule\": \"{}\"", rule_word(parent.rule)),
                format!(
                    "\"correlation\": \"{}\"",
                    match parent.correlation {
                        Correlation::Unmarked => "unmarked",
                        Correlation::Independent => "independent",
                        Correlation::Correlated => "correlated",
                    }
                ),
                format!("\"parts\": {}", texts(&mut parent.parts.iter().map(String::as_str))),
            ]),
        }
        claims.push(format!("{{{}}}", fields.join(", ")));
    }
    let goal = match &read.goal {
        Some((goal, value)) => {
            format!("{{\"term\": {}, \"value\": {}}}", quoted(&dialectic::print_term(goal)), number(*value))
        }
        None => "null".to_owned(),
    };
    let serves = tree.serves.iter().map(|s| {
        format!(
            "{{\"child\": {}, \"parent\": {}, \"weight\": {}}}",
            quoted(&s.child),
            quoted(&s.parent),
            number(s.weight)
        )
    });
    let ranked = plan(read, DISCOUNT);
    let proposals = tree.proposals.iter().map(|(name, proposal)| {
        let w = read.worths[name];
        let rank = ranked.iter().find(|r| r.name == name);
        let status = status(proposal);
        format!(
            "{{\"name\": {}, \"says\": {}, \"status\": \"{status}\", \"cost\": {}, \"works\": {}, \"value\": {}, \"information\": {}, \"adoption\": {}, \"progress\": {}, \"index\": {}, \"startable\": {}, \"chain\": {}, \"requires\": {}}}",
            quoted(name),
            quoted(&proposal.intent),
            number(proposal.cost),
            number(proposal.works),
            number(w.value),
            number(w.information),
            number(w.adoption),
            number(w.progress),
            rank.map_or("null".to_owned(), |r| number(r.index)),
            rank.is_some_and(|r| r.waiting.is_empty()),
            rank.map_or("[]".to_owned(), |r| texts(&mut r.chain.iter().copied())),
            texts(&mut proposal.requires.iter().map(String::as_str)),
        )
    });
    vec![format!(
        "{{\"at\": {}, \"goal\": {goal}, \"claims\": {}, \"serves\": {}, \"proposals\": {}}}",
        quoted(&iso(tree.at)),
        list(claims),
        list(serves.collect()),
        list(proposals.collect())
    )]
}

/// `context`, as one JSON object for a program.
fn context_json(read: &Weighed, name: &str, untrusted: &[&str]) -> Result<Vec<String>, String> {
    let object = match node(read, name)? {
        Node::Claim(context) => claim_json(&context),
        Node::Evidence(exhibit) => exhibit_json(&exhibit),
        Node::Proposal(proposal, remarks, claims) => format!(
            "{{\"proposal\": {}, \"says\": {}, \"status\": \"{}\", \"cost\": {}, \"works\": {}, \"tests\": {}, \"lifts\": {}, \"requires\": {}, \"remarks\": {}, \"claims\": {}}}",
            quoted(name),
            quoted(&proposal.intent),
            status(proposal),
            number(proposal.cost),
            number(proposal.works),
            list(proposal.tests.iter().map(bearing_json).collect()),
            list(
                proposal
                    .lifts
                    .iter()
                    .map(|(claim, by)| format!("{{\"claim\": {}, \"by\": {}}}", quoted(claim), number(*by)))
                    .collect()
            ),
            texts(&mut proposal.requires.iter().map(String::as_str)),
            remarks_json(remarks),
            list(claims.iter().map(|context| claim_json(context)).collect())
        ),
    };
    Ok(vec![format!(
        "{{\"at\": {}, \"untrusted\": {}, \"node\": {object}}}",
        quoted(&iso(read.tree.at)),
        texts(&mut untrusted.iter().copied())
    )])
}

fn bearing_json(test: &Bearing) -> String {
    format!(
        "{{\"claim\": {}, \"held_if_claim\": {}, \"held_if_rival\": {}, \"adopt\": {}}}",
        quoted(&test.claim),
        number(test.held_if_claim),
        number(test.held_if_rival),
        test.adopt
    )
}

fn written_json(written: &Written) -> String {
    format!("{{\"by\": {}, \"at\": {}}}", quoted(&written.by), quoted(&iso(written.at)))
}

fn remarks_json(remarks: &[Remark]) -> String {
    let remark = |remark: &Remark| {
        let mark = match remark.mark {
            Mark::Tuned => "tuned",
            Mark::Indirect => "indirect",
            Mark::Uninformative => "uninformative",
            Mark::Withdrawn => "withdrawn",
            Mark::Most => "most",
            Mark::Closed => "closed",
        };
        format!(
            "{{\"mark\": \"{mark}\", \"why\": {}, \"written\": {}}}",
            quoted(&remark.why),
            written_json(&remark.written)
        )
    };
    list(remarks.iter().map(remark).collect())
}

fn concern_word(concern: Concern) -> &'static str {
    match concern {
        Concern::Asymmetric => "asymmetric",
        Concern::Selective => "selective",
    }
}

fn exhibit_json(exhibit: &Exhibit<'_>) -> String {
    let e = exhibit.evidence;
    let (kind, outcome) = kind_and_outcome(e);
    let mut fields = vec![
        format!("\"evidence\": {}", quoted(&e.id)),
        format!("\"claim\": {}", quoted(exhibit.claim)),
        format!("\"kind\": \"{kind}\", \"outcome\": \"{outcome}\""),
        format!("\"cell\": {}", quoted(&e.cell)),
        format!("\"concerns\": {}", texts(&mut e.concerns.iter().map(|c| concern_word(*c)))),
        format!("\"written\": {}", written_json(&e.written)),
    ];
    if let Source::Reading(ratio) | Source::Paper(ratio, _) = &e.source {
        fields.push(format!("\"ratio\": {}", quoted(ratio.label())));
    }
    if let Source::Paper(_, scope) = &e.source {
        let scope = match scope {
            Scope::Same => "same",
            Scope::Near => "near",
            Scope::Far => "far",
        };
        fields.push(format!("\"scope\": \"{scope}\""));
    }
    if let Source::Prediction(prediction) = &e.source {
        fields.push(format!("\"rival\": {}", quoted(&prediction.rival)));
        match prediction.forecast {
            Forecast::Stated { held_if_claim, held_if_rival } => {
                fields.push(format!("\"held_if_claim\": {}", number(held_if_claim)));
                fields.push(format!("\"held_if_rival\": {}", number(held_if_rival)));
            }
            Forecast::Unstated(step) => fields.push(format!("\"ratio\": {}", quoted(step.label()))),
        }
        if let Outcome::Runs { held, failed } = prediction.outcome {
            fields.push(format!("\"held\": {held}, \"failed\": {failed}"));
        }
        let read = prediction.read.iter().map(|(record, outcome)| {
            format!("{{\"outcome\": \"{}\", \"written\": {}}}", outcome_word(*outcome), written_json(record))
        });
        fields.push(format!("\"read\": {}", list(read.collect())));
    }
    match exhibit.stands {
        Stands::Read(step) => {
            fields.push(format!("\"from\": {}, \"to\": {}", number(step.from), number(step.to)));
        }
        Stands::Open(test) => fields.push(format!("\"movement\": {}", number(test.movement))),
        Stands::Aside => {}
    }
    let runs = exhibit.runs.iter().map(|(name, run)| {
        format!(
            "{{\"name\": {}, \"command\": {}, \"written\": {}}}",
            quoted(name),
            quoted(&run.command),
            written_json(&run.written)
        )
    });
    fields.push(format!("\"runs\": {}", list(runs.collect())));
    fields.push(format!("\"remarks\": {}", remarks_json(exhibit.remarks)));
    format!("{{{}}}", fields.join(", "))
}

fn claim_json(context: &Context<'_>) -> String {
    let names = |names: &[&str]| texts(&mut names.iter().copied());
    let above = context.above.iter().map(|above| {
        let edge = match above.edge {
            Edge::Serves(weight) => format!("\"serves\": {}", number(weight)),
            Edge::Part(rule) => format!("\"part\": \"{}\"", rule_word(rule)),
        };
        format!("{{\"claim\": {}, {edge}, \"siblings\": {}}}", quoted(above.parent), names(&above.siblings))
    });
    let mut fields = vec![
        format!("\"claim\": {}", quoted(context.name)),
        format!("\"says\": {}", quoted(&context.claim.says)),
        format!("\"written\": {}", written_json(&context.claim.written)),
        format!("\"belief\": {}", interval(context.numbers.belief)),
        format!("\"next_cell\": {}", interval(context.numbers.next)),
        format!("\"confidence\": {}", quoted(&context.numbers.confidence.to_string())),
        format!("\"usefulness\": {}", number(context.numbers.usefulness)),
        format!("\"way_to_goal\": {}", context.up.as_deref().map_or("null".to_owned(), names)),
        format!("\"above\": {}", list(above.collect())),
        format!("\"beneath\": {}", names(&context.beneath)),
    ];
    match &context.claim.kind {
        Kind::Leaf(leaf) => fields.push(format!(
            "\"prior\": {{\"p\": {}, \"by\": {}, \"why\": {}}}",
            number(leaf.prior.p),
            quoted(&leaf.prior.by),
            quoted(&leaf.prior.why)
        )),
        Kind::Parent(parent) => {
            fields.push(format!("\"rule\": \"{}\"", rule_word(parent.rule)));
            fields.push(format!("\"parts\": {}", texts(&mut parent.parts.iter().map(String::as_str))));
        }
    }
    for (field, exhibits) in [("moved", &context.moved), ("idle", &context.idle), ("open", &context.open)] {
        fields.push(format!("\"{field}\": {}", list(exhibits.iter().map(exhibit_json).collect())));
    }
    fields.push(format!("\"remarks\": {}", remarks_json(context.remarks)));
    format!("{{{}}}", fields.join(", "))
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

/// What surrounds a claim, a piece of evidence or a proposal, for whoever takes it up.
fn context(read: &Weighed, name: &str) -> Result<Vec<String>, String> {
    let seen = read.tree.at;
    Ok(match node(read, name)? {
        Node::Claim(context) => claim_lines(read, &context),
        Node::Evidence(exhibit) => {
            let claim = &read.tree.claims[exhibit.claim];
            let head = vec![format!("on {}: {}", exhibit.claim, words::title(exhibit.claim, claim))];
            [indented(vec![words::exhibit(&exhibit, seen)]), head, indented(words::told(&exhibit, seen))].concat()
        }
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
                .flat_map(|of| [vec!["what surrounds that claim:".to_owned()], claim_lines(read, of)].concat())
                .collect();
            [head, requires, remarks, claims].concat()
        }
    })
}

fn node<'a>(read: &'a Weighed, name: &str) -> Result<Node<'a>, String> {
    Node::of(read, name).ok_or(format!("{name} is not a claim, a piece of evidence or a proposal here"))
}

fn indented(rows: Vec<(String, String)>) -> Vec<String> {
    let row = |(said, under): (String, String)| {
        if under.is_empty() { format!("  {said}") } else { format!("  {said} [{under}]") }
    };
    rows.into_iter().map(row).collect()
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
        let told = indented(words::told(exhibit, seen)).into_iter().map(|line| format!("  {line}"));
        indented(vec![words::exhibit(exhibit, seen)]).into_iter().chain(told).collect::<Vec<_>>()
    };
    lines.extend(section("what moved it, the latest first:".into(), context.moved.iter().flat_map(evidence).collect()));
    lines.extend(section("what moved nothing:".into(), context.idle.iter().flat_map(evidence).collect()));
    let open = context.open.iter().map(|exhibit| words::open(exhibit, seen)).collect();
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
        ("json", _) => Ok(json(read)),
        ("plan", _) => Ok(plan_lines(read, discount)),
        ("context", Some(name)) if as_json => context_json(read, name, &names),
        ("context", Some(name)) => context(read, name),
        ("context", None) => Err("context needs the name of a claim, a piece of evidence or a proposal".to_owned()),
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
        "show" | "moved" | "tests" | "score" | "json" | "plan" | "why" | "context" => read(command, args),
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
