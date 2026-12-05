//! Scored forecasting: each stated prediction implies a forecast that it holds, scored by Brier's rule against its
//! outcome (docs/design.typ, "Scored forecasting").
//!
//! The forecast is P(held) = p P(held | claim) + (1 - p) P(held | rival), with p the claim's belief from the evidence
//! read before the prediction was registered: the store's history says which came first. The bar is the base rate: the
//! share of all read predictions that held, stated or not, as a constant forecast.

use crate::belief::{belief, ratio};
use crate::record::{Evidence, Forecast, Kind, Outcome, Source, Tree};

/// One outcome of a stated prediction, with the forecast its registrant made.
#[derive(Clone, Debug, PartialEq)]
pub struct Scored {
    /// The claim.
    pub claim: String,
    /// The prediction.
    pub id: String,
    /// Who registered it.
    pub by: String,
    /// The forecast that it holds.
    pub forecast: f64,
    /// Whether it held.
    pub held: bool,
}

/// Brier's score of a forecast: the squared distance from the outcome. Lower is better.
pub fn brier(forecast: f64, held: bool) -> f64 {
    (forecast - if held { 1.0 } else { 0.0 }).powi(2)
}

/// Whether each read run of a prediction held: a line read as a whole is one run.
fn outcomes(outcome: Outcome) -> Vec<bool> {
    match outcome {
        Outcome::Open | Outcome::Void | Outcome::Contested => vec![],
        Outcome::Held => vec![true],
        Outcome::Failed => vec![false],
        Outcome::Runs { held, failed } => {
            std::iter::repeat_n(true, held as usize).chain(std::iter::repeat_n(false, failed as usize)).collect()
        }
    }
}

/// The scored outcomes of every stated prediction in the tree, by claim and by name.
pub fn scored(tree: &Tree) -> Vec<Scored> {
    let mut all = Vec::new();
    for (claim, c) in &tree.claims {
        let Kind::Leaf(leaf) = &c.kind else { continue };
        for e in &leaf.evidence {
            let Source::Prediction(prediction) = &e.source else {
                continue;
            };
            let Forecast::Stated { held_if_claim, held_if_rival } = prediction.forecast else {
                continue;
            };
            let before: Vec<Evidence> =
                leaf.evidence.iter().filter(|b| ratio(b).is_some() && b.at < prediction.registered).cloned().collect();
            let p = belief(leaf.prior.p, &before);
            let forecast = p * held_if_claim + (1.0 - p) * held_if_rival;
            for held in outcomes(prediction.outcome) {
                all.push(Scored { claim: claim.clone(), id: e.id.clone(), by: prediction.by.clone(), forecast, held });
            }
        }
    }
    all
}

/// The share of read predictions that held, stated or not, and how many outcomes it counts.
pub fn base_rate(tree: &Tree) -> (f64, usize) {
    let held: Vec<bool> = tree
        .claims
        .values()
        .filter_map(|c| match &c.kind {
            Kind::Leaf(leaf) => Some(&leaf.evidence),
            Kind::Parent(_) => None,
        })
        .flatten()
        .filter_map(|e| match &e.source {
            Source::Prediction(p) => Some(outcomes(p.outcome)),
            Source::Reading(_) | Source::Paper(..) => None,
        })
        .flatten()
        .collect();
    (held.iter().filter(|h| **h).count() as f64 / held.len().max(1) as f64, held.len())
}
