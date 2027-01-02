//! Confidence: GRADE's certainty rating, computed from the record and reported in the IPCC's confidence words
//! (docs/design.typ, "Confidence").
//!
//! The rating starts high when a pre-registered prediction rests on four or more independent units, and low otherwise
//! (exploratory or post-hoc reads, single runs, papers). Each concern found lowers it one level, however many pieces of
//! evidence show it; an effect of a ratio of 100 or more in one pool of cells raises it one level.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::belief::{ratio, tested_log_ratios};
use crate::record::{Concern, Directness, Informativeness, Kind, Leaf, Scope, Source, Tree, Tuning, pool_of};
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

/// The confidence in a claim together with the count of settings where it was tested. A setting is a cell of the claim's
/// scope, with the cells of one pool counted once. Outside this library only `Weighed::of` makes one, and
/// `words::confidence` says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rated {
    word: Confidence,
    tested: usize,
    settings: usize,
    counted: Counted,
}

/// Whose settings a `Rated` counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Counted {
    /// The claim's own: it is tested directly.
    Claim,
    /// Those of one part, at any depth, of a claim made of others: a part that gives the claim its word.
    Part,
}

impl Rated {
    /// The confidence word.
    pub fn word(self) -> Confidence {
        self.word
    }

    /// The settings where it was tested: those of the scope that hold direct and informative evidence that was read.
    pub fn tested(self) -> usize {
        self.tested
    }

    /// The settings of the scope, at least 1 and at least `tested`.
    pub fn settings(self) -> usize {
        self.settings
    }

    /// Whose settings these are.
    pub fn counted(self) -> Counted {
        self.counted
    }

    /// Which of two parts gives a claim its confidence: the one with the lower word; of two with one word, the one
    /// tested in the smaller share of its settings; of two with one share, the one with more settings. Two parts that
    /// compare equal read the same, so the order of the parts changes nothing.
    fn weaker(&self, other: &Rated) -> Ordering {
        self.word
            .cmp(&other.word)
            .then_with(|| (self.tested * other.settings).cmp(&(other.tested * self.settings)))
            .then_with(|| other.settings.cmp(&self.settings))
    }
}

/// A claim's confidence: a leaf's own rating; for a parent, the lowest of its parts', as GRADE rates a conclusion by
/// its weakest critical outcome, with the count of the part that gives it.
pub(crate) fn rated(tree: &Tree, name: &str) -> Rated {
    match &tree.claims[name].kind {
        Kind::Leaf(leaf) => {
            let scope: BTreeSet<&str> = leaf.cells.iter().map(|cell| pool_of(&tree.pools, cell)).collect();
            // Evidence from outside the scope tests none of its settings.
            let tested = tested_log_ratios(&leaf.evidence).keys().filter(|pool| scope.contains(*pool)).count();
            Rated { word: grade(leaf).confidence(), tested, settings: scope.len(), counted: Counted::Claim }
        }
        Kind::Parent(parent) => {
            let weakest = parent.parts.iter().map(|part| rated(tree, part)).min_by(Rated::weaker);
            Rated { counted: Counted::Part, ..weakest.expect("the reading refuses a parent without parts") }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A claim made of others says the lowest word of its parts and the count of a part that has that word, the least
    /// tested one, whatever the order of the parts.
    #[test]
    fn the_part_that_gives_a_confidence_does_not_depend_on_the_order_of_the_parts() {
        let words = [Confidence::Low, Confidence::High];
        let parts: Vec<Rated> = words
            .into_iter()
            .flat_map(|word| {
                (1..=4).flat_map(move |settings| {
                    (0..=settings).map(move |tested| Rated { word, tested, settings, counted: Counted::Claim })
                })
            })
            .collect();
        for a in &parts {
            for b in &parts {
                let first = *[*a, *b].iter().min_by(|x, y| x.weaker(y)).expect("two parts");
                let second = *[*b, *a].iter().min_by(|x, y| x.weaker(y)).expect("two parts");
                assert_eq!(first, second, "{a:?} and {b:?}");
                assert_eq!(first.word, a.word.min(b.word), "{a:?} and {b:?}");
                for part in [a, b].into_iter().filter(|part| part.word == first.word) {
                    let (chosen, other) = (first.tested * part.settings, part.tested * first.settings);
                    assert!(chosen <= other, "{a:?} and {b:?}: {part:?} is tested in a smaller share");
                }
            }
        }
    }
}
