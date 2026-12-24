//! Confidence: GRADE's certainty rating, computed from the record and reported in the IPCC's confidence words
//! (docs/design.typ, "Confidence").
//!
//! The rating starts high when a pre-registered prediction rests on four or more independent units, and low otherwise
//! (exploratory or post-hoc reads, single runs, papers). Each concern found lowers it one level, however many pieces of
//! evidence show it; an effect of a ratio of 100 or more in one pool of cells raises it one level.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::belief::{ratio, tested_log_ratios};
use crate::record::{Concern, Directness, Informativeness, Kind, Leaf, Scope, Source, Tree, Tuning};
use crate::scale::{Confidence, RATIOS};

/// The independent units a registered prediction needs for the rating to start high.
pub const HIGH_START_UNITS: u32 = 4;

/// Where GRADE's rating starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// A pre-registered prediction on four or more independent units.
    High,
    /// Anything else.
    Low,
}

/// A reason to lower the rating by one level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Downgrade {
    /// An asymmetry in some setup.
    RiskOfBias,
    /// Cells or groups that point in opposite directions.
    Inconsistency,
    /// Evidence from outside the claim's cells, a paper from another scope, or a record marked indirect.
    Indirectness,
    /// Fewer than four independent units in all, each group's or lineage's units counted once.
    Imprecision,
    /// Arms not run or not explained, or a reading chosen among several.
    SelectiveReporting,
    /// A prediction registered after its method was tuned on the cell it tests.
    Tuned,
}

/// A reason to raise the rating by one level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upgrade {
    /// A cell whose evidence nets to a ratio of 100 or more, either way.
    LargeEffect,
}

impl fmt::Display for Grade {
    /// The start, then each downgrade with a minus and each upgrade with a plus: "high -indirectness".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.start {
            Start::High => "high",
            Start::Low => "low",
        })?;
        for d in &self.downgrades {
            f.write_str(match d {
                Downgrade::RiskOfBias => " -bias",
                Downgrade::Inconsistency => " -inconsistency",
                Downgrade::Indirectness => " -indirectness",
                Downgrade::Imprecision => " -imprecision",
                Downgrade::SelectiveReporting => " -selective",
                Downgrade::Tuned => " -tuned",
            })?;
        }
        for u in &self.upgrades {
            f.write_str(match u {
                Upgrade::LargeEffect => " +large",
            })?;
        }
        Ok(())
    }
}

/// A claim's rating: where it starts and what moves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grade {
    /// The start.
    pub start: Start,
    /// The downgrades found.
    pub downgrades: Vec<Downgrade>,
    /// The upgrades found.
    pub upgrades: Vec<Upgrade>,
}

impl Grade {
    /// The rating in the IPCC's words: high is 4 and low 2 at the start, each downgrade subtracts 1 and each upgrade
    /// adds 1. A high rating that was also upgraded is "very high"; below "very low" it stays "very low".
    pub fn confidence(&self) -> Confidence {
        let start: i32 = match self.start {
            Start::High => 4,
            Start::Low => 2,
        };
        match start - self.downgrades.len() as i32 + self.upgrades.len() as i32 {
            ..=1 => Confidence::VeryLow,
            2 => Confidence::Low,
            3 => Confidence::Medium,
            4 => Confidence::High,
            5.. => Confidence::VeryHigh,
        }
    }
}

/// The rating of a claim tested directly, from the evidence that has been read.
pub fn grade(leaf: &Leaf) -> Grade {
    // An uninformative record is no evidence for the rating, as it is none for the belief.
    let read: Vec<_> = leaf
        .evidence
        .iter()
        .filter(|e| ratio(e).is_some() && e.informativeness == Informativeness::Informative)
        .collect();
    let start = if read.iter().any(|e| matches!(e.source, Source::Prediction(_)) && e.units >= HIGH_START_UNITS) {
        Start::High
    } else {
        Start::Low
    };

    let mut units: BTreeMap<&str, u32> = BTreeMap::new();
    for e in &read {
        let u = units.entry(e.lineage.as_str()).or_insert(0);
        *u = (*u).max(e.units);
    }
    let directions: BTreeSet<bool> =
        read.iter().filter_map(|e| ratio(e).map(|r| r.ln())).filter(|ln| *ln != 0.0).map(|ln| ln > 0.0).collect();
    let pools = tested_log_ratios(&leaf.evidence);

    let mut downgrades = Vec::new();
    if read.iter().any(|e| e.concerns.contains(&Concern::Asymmetric)) {
        downgrades.push(Downgrade::RiskOfBias);
    }
    if directions.len() == 2 {
        downgrades.push(Downgrade::Inconsistency);
    }
    if read.iter().any(|e| {
        !leaf.cells.contains(&e.cell)
            || matches!(e.source, Source::Paper(_, scope) if scope != Scope::Same)
            || e.directness == Directness::Indirect
    }) {
        downgrades.push(Downgrade::Indirectness);
    }
    if units.values().sum::<u32>() < HIGH_START_UNITS {
        downgrades.push(Downgrade::Imprecision);
    }
    if read.iter().any(|e| e.concerns.contains(&Concern::Selective)) {
        downgrades.push(Downgrade::SelectiveReporting);
    }
    if read.iter().any(|e| matches!(&e.source, Source::Prediction(p) if p.tuning == Tuning::Tuned)) {
        downgrades.push(Downgrade::Tuned);
    }

    let large = RATIOS[RATIOS.len() - 1].ln();
    let upgrades = if pools.values().any(|r| r.abs() >= large - 1e-9) { vec![Upgrade::LargeEffect] } else { vec![] };
    Grade { start, downgrades, upgrades }
}

/// A claim's confidence: a leaf's own rating; for a parent, the lowest of its parts', as GRADE rates a conclusion by
/// its weakest critical outcome.
pub(crate) fn confidence(tree: &Tree, name: &str) -> Confidence {
    match &tree.claims[name].kind {
        Kind::Leaf(leaf) => grade(leaf).confidence(),
        Kind::Parent(parent) => {
            parent.parts.iter().map(|p| confidence(tree, p)).min().expect("the reading refuses a parent without parts")
        }
    }
}
