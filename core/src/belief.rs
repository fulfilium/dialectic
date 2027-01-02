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
//!
//! A claim that says it holds in most of its scope (`Reach::Most`) is a statement about a share, and each pool is one
//! draw: `Share` weighs the shares above one half against those below it. Added as log ratios, the pools would say
//! that such a claim is certain once it has held often, however often it has failed as well.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::record::{Directness, Evidence, Forecast, Informativeness, Leaf, Outcome, Reach, Source};
use crate::scale::Step;

/// A likelihood ratio, P(evidence | claim) / P(evidence | rival).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ratio {
    /// On the coarse scale: typed by hand, or rounded from two registered probabilities.
    Coarse(Step),
    /// Computed by the tool from runs read one by one, never typed.
    Exact(f64),
}

impl fmt::Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ratio::Coarse(step) => f.pad(step.label()),
            Ratio::Exact(ratio) => write!(f, "{ratio:.3}"),
        }
    }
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
    let unmarked = unmarked(evidence)?;
    Some(match evidence.informativeness {
        Informativeness::Informative => unmarked.toward_one(evidence.steps()),
        Informativeness::Uninformative => Ratio::Exact(1.0),
    })
}

/// The ratio a piece of evidence would carry without its marks and its paper's scope, or `None` for a prediction not yet
/// read.
pub fn unmarked(evidence: &Evidence) -> Option<Ratio> {
    match &evidence.source {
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
    }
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

/// What the pools say of the share t of a scope in which a claim holds. A pool whose evidence has the ratio r is t r +
/// (1 - t) times as likely as if the claim failed there: with the chance t it is a pool where the claim holds. The product over the pools is
/// kept in the basis t^k (1 - t)^(n - k), where every term is positive, so nothing cancels. The shares are taken as evenly
/// likely within each half, and the prior is the probability of the upper half.
struct Share {
    /// The coefficient of t^k (1 - t)^(n - k), for k from 0 to n.
    terms: Vec<f64>,
}

impl Share {
    /// The share with no pool read.
    fn unread() -> Share {
        Share { terms: vec![1.0] }
    }

    /// The share after one more pool, with the weights it gives to holding there and to failing there.
    fn after(&self, holds: f64, fails: f64) -> Share {
        let mut terms = vec![0.0; self.terms.len() + 1];
        for (k, term) in self.terms.iter().enumerate() {
            terms[k] += term * fails;
            terms[k + 1] += term * holds;
        }
        Share { terms }
    }

    /// The share after a pool with this log ratio. Only the ratio of the two weights matters, so they sum to 1.
    fn read(&self, ln_ratio: f64) -> Share {
        let holds = 1.0 / (1.0 + (-ln_ratio).exp());
        self.after(holds, 1.0 - holds)
    }

    /// The integrals of the product over the shares below one half and over those above it. Over the upper half,
    /// t^k (1 - t)^(n - k) integrates to P(X <= k) / ((n + 1) C(n, k)), where X counts the heads of n + 1 fair coins.
    fn halves(&self) -> (f64, f64) {
        let n = self.terms.len() - 1;
        let (mut below, mut above) = (0.0, 0.0);
        // C(n, k), the probability of k heads among n + 1 coins, and that of at most k.
        let (mut choose, mut heads) = (1.0, 0.5_f64.powi(n as i32 + 1));
        let mut at_most = heads;
        for (k, term) in self.terms.iter().enumerate() {
            let whole = term / ((n + 1) as f64 * choose);
            above += whole * at_most;
            below += whole * (1.0 - at_most);
            choose *= (n - k) as f64 / (k + 1) as f64;
            heads *= (n + 1 - k) as f64 / (k + 1) as f64;
            at_most += heads;
        }
        (below, above)
    }

    /// The belief that the claim holds in more than half of its scope.
    fn most(&self, prior: f64) -> f64 {
        let (below, above) = self.halves();
        prior * above / (prior * above + (1.0 - prior) * below)
    }

    /// The belief that the claim holds in one pool drawn from its scope: the expected share.
    fn next(&self, prior: f64) -> f64 {
        let weigh = |(below, above): (f64, f64)| prior * above + (1.0 - prior) * below;
        weigh(self.after(1.0, 0.0).halves()) / weigh(self.halves())
    }
}

/// The share that the evidence leaves: the direct, informative evidence alone, as the generality is found, because a
/// pool that stands in for the claim's is no draw from its scope.
fn share(evidence: &[Evidence]) -> Share {
    tested_log_ratios(evidence).values().filter(|r| **r != 0.0).fold(Share::unread(), |share, r| share.read(*r))
}

/// The belief in a claim tested directly, by what it says of its scope.
pub fn held(leaf: &Leaf) -> f64 {
    match leaf.reach {
        Reach::Tested => belief(leaf.prior.p, &leaf.evidence),
        Reach::Most => share(&leaf.evidence).most(leaf.prior.p),
    }
}

/// The belief that a claim tested directly holds in the next pool of its scope.
///
/// The Beta counts each pool at the claim's belief there, found from the prior alone, so under a low prior a pool with a
/// weak ratio for the claim counts for less than half a success however many pools agree with it. The share learns from the pools how
/// often the claim holds, and reads each of them by that.
pub fn next(leaf: &Leaf) -> f64 {
    match leaf.reach {
        Reach::Tested => generality(leaf.prior.p, &leaf.evidence).mean(),
        Reach::Most => share(&leaf.evidence).next(leaf.prior.p),
    }
}

/// The belief, from `evidence`, that a claim tested directly holds in the pool of a test, which a forecast of that test
/// needs: a claim about the pools it is tested in holds there if it holds, and a claim about most of its scope may fail
/// there and still hold.
pub fn here(leaf: &Leaf, evidence: &[Evidence]) -> f64 {
    match leaf.reach {
        Reach::Tested => belief(leaf.prior.p, evidence),
        Reach::Most => share(evidence).next(leaf.prior.p),
    }
}

/// One piece of evidence, and the belief in its claim before and after it is read.
#[derive(Clone, Debug)]
pub struct Moved {
    /// The evidence.
    pub evidence: Evidence,
    /// Its ratio.
    pub ratio: Ratio,
    /// The belief before it.
    pub from: f64,
    /// The belief after it.
    pub to: f64,
    /// Whether it moved the belief, and why not where it did not.
    pub effect: Effect,
}

/// What a piece of evidence did to a belief.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// It moved the belief.
    Moved,
    /// Its ratio is 1.
    Neutral,
    /// Its cell stands in for the claim's, and the claim speaks of most of its scope, of which a stand-in is no draw.
    StandIn,
    /// A result of its unit has counted already in its direction.
    Repeated,
    /// The belief is as near to 0 or 1 as a number can say.
    Certain,
}

/// Two numbers nearer than this are one number that was computed in two orders.
const SAME: f64 = 1e-9;

fn effect(leaf: &Leaf, evidence: &Evidence, ratio: Ratio, from: f64, to: f64) -> Effect {
    if ratio.ln().abs() < SAME {
        Effect::Neutral
    } else if leaf.reach == Reach::Most && evidence.directness == Directness::Indirect {
        Effect::StandIn
    } else if (to - from).abs() >= SAME {
        Effect::Moved
    } else if from.min(1.0 - from) < SAME {
        Effect::Certain
    } else {
        Effect::Repeated
    }
}

/// How the belief in a claim came about: its evidence in the order of its dates, with the belief after each piece, under
/// the lineages, pools and marks that this reading holds. An open or withdrawn test is no step of it.
pub fn course(leaf: &Leaf) -> Vec<Moved> {
    let mut read: Vec<(&Evidence, Ratio)> = leaf.evidence.iter().filter_map(|e| Some((e, ratio(e)?))).collect();
    read.sort_by(|(a, _), (b, _)| a.at.cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
    let mut so_far = Leaf { evidence: Vec::new(), ..leaf.clone() };
    let mut to = held(&so_far);
    read.into_iter()
        .map(|(evidence, ratio)| {
            so_far.evidence.push(evidence.clone());
            let from = std::mem::replace(&mut to, held(&so_far));
            Moved { effect: effect(leaf, evidence, ratio, from, to), evidence: evidence.clone(), ratio, from, to }
        })
        .collect()
}

/// The rival explanations that the predictions on a claim name, each once.
pub fn rivals(leaf: &Leaf) -> BTreeSet<&str> {
    let named = leaf.evidence.iter().filter_map(|e| match &e.source {
        Source::Prediction(prediction) => Some(prediction.rival.as_str()),
        Source::Reading(_) | Source::Paper(..) => None,
    });
    named.collect()
}

/// What a belief would be after an open test is read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct After {
    /// If its line holds.
    pub held: f64,
    /// If its line fails.
    pub failed: f64,
}

/// The belief in `leaf` after its open prediction `id` is read, by either outcome. It is the belief that the reading will
/// have once the outcome is written, with the same marks and the same counting of evidence that shares runs.
pub fn after(leaf: &Leaf, id: &str) -> After {
    let read = |outcome: Outcome| {
        let mut leaf = leaf.clone();
        for evidence in leaf.evidence.iter_mut().filter(|evidence| evidence.id == id) {
            if let Source::Prediction(prediction) = &mut evidence.source {
                prediction.outcome = outcome;
            }
        }
        held(&leaf)
    };
    After { held: read(Outcome::Held), failed: read(Outcome::Failed) }
}

/// How far a test in a pool not yet read is expected to move the belief in `leaf`, as `movement` finds it.
pub fn moved(leaf: &Leaf, held_if_claim: f64, held_if_rival: f64, steps: u8) -> f64 {
    match leaf.reach {
        Reach::Tested => movement(held(leaf), held_if_claim, held_if_rival, steps),
        Reach::Most => {
            let read = share(&leaf.evidence);
            let (p, prior) = (read.most(leaf.prior.p), leaf.prior.p);
            let chance = read.next(prior);
            let line_holds = chance * held_if_claim + (1.0 - chance) * held_if_rival;
            let after = |exact: f64| (read.read(Ratio::Exact(exact).toward_one(steps).ln()).most(prior) - p).abs();
            line_holds * after(held_if_claim / held_if_rival)
                + (1.0 - line_holds) * after((1.0 - held_if_claim) / (1.0 - held_if_rival))
        }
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
