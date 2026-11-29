//! `dialectic COMMAND TREE.toml`: reads a tree and prints what it computes (docs/design.typ).
//!
//! - `show`: each claim's belief, likelihood word, generality to the next cell, tested cells, confidence and
//!   usefulness; then the goal as a Prodrome term and its value.
//! - `tests`: each open prediction with its price, most urgent first.
//! - `score`: the Brier score of each registrant's stated predictions, beside the base rate's.

use std::collections::BTreeMap;
use std::process::ExitCode;

use dialectic::belief::{belief, cell_log_ratios, generality, movement};
use dialectic::bounds::beliefs;
use dialectic::grade::{confidence, grade};
use dialectic::record::{Correlation, Forecast, Kind, Outcome, Rule, Source, Tree};
use dialectic::scale::Likelihood;
use dialectic::score::{base_rate, brier, scored};
use dialectic::worth::{expected, price, usefulness, value};

const USAGE: &str = "usage: dialectic show|tests|score TREE.toml";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [command, path] = args.as_slice() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let tree = match std::fs::read_to_string(path)
        .map_err(|e| e.to_string())
        .and_then(|text| dialectic::read(&text).map_err(|e| e.to_string()))
    {
        Ok(tree) => tree,
        Err(e) => {
            eprintln!("{path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    match command.as_str() {
        "show" => show(&tree),
        "tests" => tests(&tree),
        "score" => score(&tree),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn show(tree: &Tree) {
    let known = beliefs(tree, &BTreeMap::new());
    println!(
        "{:<20} {:<16} {:<23} {:<10} {:<6} {:<11} {:<11} grade",
        "claim", "belief", "likelihood", "next cell", "cells", "confidence", "usefulness"
    );
    for (name, claim) in &tree.claims {
        let interval = known[name];
        let belief = match interval.point {
            Some(p) => format!("{p:.3}"),
            None => format!("[{:.3}, {:.3}]", interval.low, interval.high),
        };
        let word = interval.point.map_or("-".to_owned(), |p| Likelihood::of(p).to_string());
        let (next, cells, notes) = match &claim.kind {
            Kind::Leaf(leaf) => (
                format!("{:.3}", generality(leaf.prior.p, &leaf.evidence).mean()),
                format!("{}/{}", cell_log_ratios(&leaf.evidence).len(), leaf.cells.len()),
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
                ("-".to_owned(), "-".to_owned(), format!("{rule} of {}, {correlation}", parent.parts.join(", ")))
            }
        };
        println!(
            "{name:<20} {belief:<16} {word:<23} {next:<10} {cells:<6} {:<11} {:<11.3} {notes}",
            confidence(tree, name).to_string(),
            usefulness(tree, name),
        );
    }
    println!("goal: {}", dialectic::print_term(&tree.goal));
    println!("goal at the expected deliveries: {:.3}", value(&tree.goal, &expected(tree, &BTreeMap::new())));
}

fn tests(tree: &Tree) {
    let mut rows = Vec::new();
    for (name, claim) in &tree.claims {
        let Kind::Leaf(leaf) = &claim.kind else {
            continue;
        };
        let p = belief(leaf.prior.p, &leaf.evidence);
        let u = usefulness(tree, name);
        for e in &leaf.evidence {
            let Source::Prediction(prediction) = &e.source else {
                continue;
            };
            let (Outcome::Open, Forecast::Stated { held_if_claim, held_if_rival }) =
                (prediction.outcome, prediction.forecast)
            else {
                continue;
            };
            let m = movement(p, held_if_claim, held_if_rival);
            rows.push((price(u, m), m, u, name, &e.id, held_if_claim, held_if_rival, &prediction.rival));
        }
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!(
        "{:<6} {:<9} {:<11} {:<20} {:<12} {:<8} {:<8} rival",
        "price", "movement", "usefulness", "claim", "prediction", "P(h|H)", "P(h|R)"
    );
    for (price, m, u, name, id, h, r, rival) in rows {
        println!("{price:<6.3} {m:<9.3} {u:<11.3} {name:<20} {id:<12} {h:<8.2} {r:<8.2} {rival}");
    }
}

fn score(tree: &Tree) {
    let mut by: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    let all = scored(tree);
    for s in &all {
        by.entry(s.by.as_str()).or_default().push(brier(s.forecast, s.held));
    }
    println!("{:<20} {:<9} brier", "registrant", "outcomes");
    for (name, scores) in &by {
        println!("{name:<20} {:<9} {:.3}", scores.len(), scores.iter().sum::<f64>() / scores.len() as f64);
    }
    let (rate, n) = base_rate(tree);
    println!(
        "{:<20} {n:<9} {:.3}   (a constant forecast of {rate:.3}: the bar to beat)",
        "base rate",
        rate * (1.0 - rate)
    );
}
