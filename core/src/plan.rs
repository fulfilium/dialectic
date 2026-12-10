//! Proposals ranked by value per cost (docs/design.typ, "Proposals and the plan").
//!
//! A proposal's value is its chance of working times what it would teach, what it would adopt and what it would
//! deliver. What it would teach is each test's claim's usefulness times the expected movement of that claim's belief,
//! which `belief::movement` computes from the two registered probabilities, as the price of a test does. A test of a
//! method that is adopted if its line holds is worth what the adoption adds instead: the claim's usefulness times the
//! chance that the claim holds and the line shows it, P(claim) P(held | claim). Movement alone would count a failure as
//! much as a success and has an expectation of no change in belief, so it values an action that builds as it values one
//! that only reads. A method adopted when its claim is false adds nothing, and one left out costs nothing. What it would
//! deliver is each lifted claim's usefulness times the rise. A proposal that needs another cannot start first, so its
//! rank is the Gittins index of the best chain of proposals that starts at it: the greatest ratio, over the chain's
//! prefixes, of the discounted value to the discounted cost, each step counted only if the steps before it worked.

use std::collections::BTreeMap;

use crate::belief::{belief, movement};
use crate::record::{Kind, Proposal, Status, Tree, Tuning};
use crate::worth::usefulness;

/// The discount per hour of cost.
pub const DISCOUNT: f64 = 0.99;

/// What a proposal is worth, in the goal's fulfillment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Worth {
    /// The usefulness of each claim it tests times the expected movement of that claim's belief, summed.
    pub information: f64,
    /// The usefulness of each method it would adopt times P(claim) P(held | claim), summed.
    pub adoption: f64,
    /// The usefulness of each claim it lifts times the lift, summed.
    pub progress: f64,
    /// Its chance of working times information, adoption and progress.
    pub value: f64,
}

/// The worth of `proposal`.
pub fn worth(tree: &Tree, proposal: &Proposal) -> Worth {
    let belief_of = |claim: &str| {
        let Kind::Leaf(leaf) = &tree.claims[claim].kind else {
            unreachable!("the reading checked that a proposal tests only claims tested directly")
        };
        belief(leaf.prior.p, &leaf.evidence)
    };
    // Sums that start from 0.0 and not from the empty sum, which is -0.0 and would print as a loss.
    let sum = |adopt: bool, of: &dyn Fn(f64, f64, f64) -> f64| {
        proposal
            .tests
            .iter()
            .filter(|test| test.adopt == adopt)
            .map(|test| {
                usefulness(tree, &test.claim) * of(belief_of(&test.claim), test.held_if_claim, test.held_if_rival)
            })
            .fold(0.0, |total, x| total + x)
    };
    let information = sum(false, &|p, h, r| movement(p, h, r, Tuning::Blind));
    let adoption = sum(true, &|p, h, _| p * h);
    let progress = proposal.lifts.iter().map(|(claim, lift)| usefulness(tree, claim) * lift).fold(0.0, |t, x| t + x);
    Worth { information, adoption, progress, value: proposal.works * (information + adoption + progress) }
}

/// An open proposal with its rank.
#[derive(Clone, Debug, PartialEq)]
pub struct Ranked<'a> {
    /// Its name.
    pub name: &'a str,
    /// What it is worth by itself.
    pub worth: Worth,
    /// The index of its best chain.
    pub index: f64,
    /// The best chain, which starts at it.
    pub chain: Vec<&'a str>,
    /// The proposals it requires that are not done: it can start when there are none.
    pub waiting: Vec<&'a str>,
}

/// The open proposals ranked: those that can start by index, greatest first, then those that wait on others. A waiting
/// proposal's index counts its chain as if its requirements were done.
pub fn plan(tree: &Tree, discount: f64) -> Vec<Ranked<'_>> {
    let open: BTreeMap<&str, &Proposal> =
        tree.proposals.iter().filter(|(_, p)| p.status == Status::Open).map(|(n, p)| (n.as_str(), p)).collect();
    let worths: BTreeMap<&str, Worth> = open.iter().map(|(n, p)| (*n, worth(tree, p))).collect();
    let done = |name: &str| tree.proposals[name].status == Status::Done;
    let mut ranked: Vec<Ranked> = open
        .iter()
        .map(|(name, proposal)| {
            let mut best = (f64::NEG_INFINITY, vec![*name]);
            let mut chain = vec![*name];
            extend(
                &open,
                &worths,
                &done,
                discount,
                &mut chain,
                &mut best,
                Sums { time: 0.0, alive: 1.0, gain: 0.0, spent: 0.0 },
            );
            Ranked {
                name,
                worth: worths[name],
                index: best.0,
                chain: best.1,
                waiting: proposal.requires.iter().map(String::as_str).filter(|r| !done(r)).collect(),
            }
        })
        .collect();
    ranked.sort_by(|a, b| a.waiting.is_empty().cmp(&b.waiting.is_empty()).reverse().then(b.index.total_cmp(&a.index)));
    ranked
}

/// The discounted sums along a chain so far.
#[derive(Clone, Copy)]
struct Sums {
    /// The cost of the steps before the next one, in hours.
    time: f64,
    /// The probability that every step so far worked.
    alive: f64,
    /// The discounted value so far.
    gain: f64,
    /// The discounted cost so far.
    spent: f64,
}

/// Adds the last step of `chain` to `sums`, records the chain if its ratio is the best, and goes on to every open
/// proposal that requires that step and whose other requirements are done or earlier in the chain.
fn extend<'a>(
    open: &BTreeMap<&'a str, &Proposal>,
    worths: &BTreeMap<&'a str, Worth>,
    done: &impl Fn(&str) -> bool,
    discount: f64,
    chain: &mut Vec<&'a str>,
    best: &mut (f64, Vec<&'a str>),
    sums: Sums,
) {
    let last = *chain.last().expect("a chain has a step");
    let step = open[last];
    let weight = discount.powf(sums.time) * sums.alive;
    let sums = Sums {
        time: sums.time + step.cost,
        alive: sums.alive * step.works,
        gain: sums.gain + weight * worths[last].value,
        spent: sums.spent + weight * step.cost,
    };
    let ratio = sums.gain / sums.spent;
    if ratio > best.0 {
        *best = (ratio, chain.clone());
    }
    for (next, proposal) in open {
        let ready = proposal.requires.iter().all(|r| done(r) || chain.contains(&r.as_str()));
        if !chain.contains(next) && proposal.requires.iter().any(|r| r == last) && ready {
            chain.push(next);
            extend(open, worths, done, discount, chain, best, sums);
            chain.pop();
        }
    }
}
