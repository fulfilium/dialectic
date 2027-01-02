//! `cargo run --release -p dialectic --example generated -- DIR [RUNS]` writes the generated store into the new directory
//! DIR, with RUNS runs of ten measurements each, to open it with the page or the command line and measure them.

#[path = "../tests/generated/mod.rs"]
mod generated;

use dialectic::Error;
use dialectic::record::{End, Measure, Said};
use dialectic::schema::{Record, event};
use dialectic::store::Store;
use generated::Xorshift;
use prodrome_declared::{Datum, Real};
use prodrome_fpl::fpl::parse_iso;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = std::env::args().nth(1).ok_or("usage: generated DIR [RUNS]")?;
    let runs = std::env::args().nth(2).map_or(Ok(0), |runs| runs.parse())?;
    let store = generated::write(dir.as_ref())?;
    add_runs(&store, runs)?;
    println!("{} objects in {dir}", store.dag()?.held().count());
    Ok(())
}

/// Adds `count` runs to a store that `write` made, each with ten measurements, and lists the objects again. Every tenth
/// run is going, and of the others every ninth was lost. Each tests a line of the store.
fn add_runs(store: &Store, count: usize) -> Result<(), Error> {
    let error = |e: &dyn std::fmt::Display| Error(e.to_string());
    let said = |words: String| Said::new(words).expect("words");
    let dag = store.dag().map_err(|e| error(&e))?;
    let lines: Vec<_> = dag
        .held()
        .filter_map(|(hash, object)| match (object.event()?.constructor(), object.event()?.data()) {
            // The fields of `On` follow the stamp: the claim, the cell, the group.
            ("Predicted", [_, _, _, _, _, Datum::Text(group), ..]) => Some((*hash, group.clone())),
            _ => None,
        })
        .collect();
    let mut rng = Xorshift(0x2545f4914f6cdd1d);
    let start = parse_iso("2026-06-01T00:00:00").map_err(|e| Error(e.0))?;
    let mut events = Vec::new();
    for k in 0..count {
        let name = format!("run-{k}");
        let at = |minutes: u64| start + std::time::Duration::from_secs(60 * (20 * k as u64 + minutes));
        let (test, group) = &lines[k % lines.len()];
        let command = format!("heat --house {} --seed {k}", k % 20);
        events.push(event(&name, at(0), "ada", &Record::Run { group: group.clone(), tests: vec![*test], command })?);
        for q in 0..10 {
            let value = Real::new((rng.next() * 1e4).round() / 1e2).map_err(|e| error(&e))?;
            let of = Measure {
                quantity: said(format!("energy of week {q}")),
                value,
                unit: said("kWh".into()),
                on: said(format!("house {}", k % 20)),
            };
            events.push(event(&name, at(q + 1), "ada", &Record::Measurement { of, replaces: vec![] })?);
        }
        if k % 10 != 0 {
            let end = if k % 9 == 0 { End::Lost(said("the machine is gone".into())) } else { End::Well };
            events.push(event(&name, at(11), "ada", &Record::End(end))?);
        }
    }
    drop(dag);
    store.append_all(events).map_err(|e| Error(e.why.to_string()))?;
    store.manifest().map_err(|e| error(&e))?;
    Ok(())
}
