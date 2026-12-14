//! Belief: a prior updated by Bayes' rule in log-odds, each piece of evidence a likelihood ratio against a named rival
//! (docs/design.typ, "Belief"). Bayes' rule lives here and nowhere else.
//!
//! Evidence from one unit counts once in each direction: within a unit and a pool, a claim takes the strongest ratio
//! for it and the strongest against it. A unit is the runs of one group, or the runs of every group of a lineage, which
//! were made one after another on one question. A pool is one cell, or every cell of a declared pool, which are
//! samples of one system under one learner configuration. A claim's belief adds every pool's log ratio to the prior's
//! log-odds. Its generality, the belief that it holds in the next cell of its scope, is the mean of a Beta
//! distribution over the pools tested directly: evidence marked indirect moves the belief by a discounted ratio and
//! adds no pool to the generality.

use std::collections::BTreeMap;

use crate::record::{Directness, Evidence, Forecast, Informativeness, Outcome, Source};
use crate::scale::Step;

/// A likelihood ratio, P(evidence | claim) / P(evidence | rival).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ratio {
    /// On the coarse scale: typed by hand, or rounded from two registered probabilities.
    Coarse(Step),
    /// Computed by the tool from runs read one by one, never typed.
    Exact(f64),
}

impl Ratio {
    /// The ratio's natural logarithm.
    pub fn ln(self) -> f64 {
        match self {
            Ratio::Coarse(step) => step.ratio().ln(),
            Ratio::Exact(r) => r.ln(),
        }
    }

    /// The ratio moved `k` steps of the coarse scale toward 1, stopping there. An exact ratio is first rounded to the
    /// nearest step, which is at most one step beyond it, so a ratio that moves at least one step is never farther from
    /// 1 than it was. With `k` of 0 an exact ratio stays exact.
    pub fn toward_one(self, k: u8) -> Ratio {
        match (self, k) {
            (ratio, 0) => ratio,
            (Ratio::Coarse(step), k) => Ratio::Coarse(step.toward_one(k)),
            (Ratio::Exact(r), k) => Ratio::Coarse(Step::nearest(r).toward_one(k)),
        }
    }
}

/// The ratio a piece of evidence carries, or `None` for a prediction not yet read.
///
/// A stated prediction's ratio is P(held | claim) / P(held | rival) if it held and the same for failing if it failed,
/// rounded to the coarse scale. Read on several runs, it is the exact ratio of the counts, each run independent. A
/// paper's ratio moves one step toward 1 for a near scope and two for a far one, a prediction's moves one step for a
/// tuned method (`Tuning`), and any evidence moves one step for an indirect cell (`Directness`): `Evidence::steps`. A
/// prediction marked uninformative (`Informativeness`) carries exactly 1 once it is read, whatever its outcome and its
/// other marks: its rival would have met the line too.
pub fn ratio(evidence: &Evidence) -> Option<Ratio> {
    if evidence.informativeness == Informativeness::Uninformative {
        return match &evidence.source {
            Source::Prediction(prediction) => match prediction.outcome {
                Outcome::Open | Outcome::Void | Outcome::Contested => None,
                Outcome::Held | Outcome::Failed | Outcome::Runs { .. } => Some(Ratio::Exact(1.0)),
            },
            Source::Reading(_) | Source::Paper(..) => unreachable!("the reading marks only a prediction uninformative"),
        };
    }
    let carried = match &evidence.source {
        Source::Reading(step) | Source::Paper(step, _) => Some(Ratio::Coarse(*step)),
        Source::Prediction(prediction) => match (prediction.forecast, prediction.outcome) {
            (_, Outcome::Open | Outcome::Void | Outcome::Contested) => None,
            (Forecast::Unstated(step), _) => Some(Ratio::Coarse(step)),
            (Forecast::Stated { held_if_claim: h, held_if_rival: r }, Outcome::Held) => {
                Some(Ratio::Coarse(Step::nearest(h / r)))
            }
            (Forecast::Stated { held_if_claim: h, held_if_rival: r }, Outcome::Failed) => {
                Some(Ratio::Coarse(Step::nearest((1.0 - h) / (1.0 - r))))
            }
            (Forecast::Stated { held_if_claim: h, held_if_rival: r }, Outcome::Runs { held, failed }) => {
                Some(Ratio::Exact(((h / r).ln() * held as f64 + ((1.0 - h) / (1.0 - r)).ln() * failed as f64).exp()))
            }
        },
    };
    carried.map(|ratio| ratio.toward_one(evidence.steps()))
}

/// The log of each pool's combined ratio: per unit (a group, or a lineage of groups), the strongest log ratio for plus
/// the strongest against, over the evidence from every cell of the pool. A cell that no pool names is a pool of its
/// own. Every piece of evidence moves the belief, an indirect one by its discounted ratio.
pub fn pool_log_ratios(evidence: &[Evidence]) -> BTreeMap<&str, f64> {
    combined(evidence.iter())
}

/// The log of each tested pool's combined ratio, found as `pool_log_ratios` finds it but from the direct, informative
/// evidence alone. A pool whose every piece of evidence is indirect or uninformative is not tested: indirect evidence
/// stands in for the claim's cell, and uninformative evidence would have come out the same if the rival were true, so
/// neither is a trial of the claim.
pub fn tested_log_ratios(evidence: &[Evidence]) -> BTreeMap<&str, f64> {
    combined(
        evidence
            .iter()
            .filter(|e| e.directness == Directness::Direct && e.informativeness == Informativeness::Informative),
    )
}

fn combined<'a>(evidence: impl Iterator<Item = &'a Evidence>) -> BTreeMap<&'a str, f64> {
    let mut units: BTreeMap<(&str, &str), (f64, f64)> = BTreeMap::new();
    for e in evidence {
        if let Some(r) = ratio(e) {
            let (best_for, best_against) = units.entry((e.pool.as_str(), e.lineage.as_str())).or_insert((0.0, 0.0));
            *best_for = best_for.max(r.ln());
            *best_against = best_against.min(r.ln());
        }
    }
    let mut pools: BTreeMap<&str, f64> = BTreeMap::new();
    for ((pool, _), (best_for, best_against)) in units {
        *pools.entry(pool).or_insert(0.0) += best_for + best_against;
    }
    pools
}

/// The probability after adding `log_ratio` to the log-odds of `prior`.
pub fn posterior(prior: f64, log_ratio: f64) -> f64 {
    let log_odds = (prior / (1.0 - prior)).ln() + log_ratio;
    1.0 / (1.0 + (-log_odds).exp())
}

/// The probability that a claim with this prior and evidence holds in the pools it was tested in.
pub fn belief(prior: f64, evidence: &[Evidence]) -> f64 {
    posterior(prior, pool_log_ratios(evidence).values().sum())
}

/// A Beta distribution over the share of a scope's pools in which a claim holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beta {
    /// The weight of holding.
    pub a: f64,
    /// The weight of failing.
    pub b: f64,
}

impl Beta {
    /// The belief that the claim holds in the next cell of its scope.
    pub fn mean(self) -> f64 {
        self.a / (self.a + self.b)
    }

    /// The concentration: how many pools' worth of evidence it holds, the prior's two included.
    pub fn weight(self) -> f64 {
        self.a + self.b
    }
}

/// The Beta over pools: it starts at the prior with the weight of two pools, Beta(2 prior, 2 (1 - prior)), and each
/// informative pool adds its own belief as a fractional success. A pool whose evidence nets to a ratio of 1 adds
/// nothing.
pub fn generality(prior: f64, evidence: &[Evidence]) -> Beta {
    let beliefs: Vec<f64> =
        tested_log_ratios(evidence).values().filter(|r| **r != 0.0).map(|r| posterior(prior, *r)).collect();
    Beta {
        a: 2.0 * prior + beliefs.iter().sum::<f64>(),
        b: 2.0 * (1.0 - prior) + beliefs.iter().map(|p| 1.0 - p).sum::<f64>(),
    }
}

/// How far a test is expected to move a belief `p`, from the probabilities that it holds under the claim and under its
/// rival: the probability of each outcome times the distance the outcome moves the belief. A test whose ratios move
/// `steps` steps toward 1 (a tuned method, an indirect cell) moves it by the ratios it will carry.
pub fn movement(p: f64, held_if_claim: f64, held_if_rival: f64, steps: u8) -> f64 {
    let carried = |exact: f64| Ratio::Exact(exact).toward_one(steps).ln();
    let held = p * held_if_claim + (1.0 - p) * held_if_rival;
    let if_held = posterior(p, carried(held_if_claim / held_if_rival));
    let if_failed = posterior(p, carried((1.0 - held_if_claim) / (1.0 - held_if_rival)));
    held * (if_held - p).abs() + (1.0 - held) * (if_failed - p).abs()
}
