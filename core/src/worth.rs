//! Usefulness and price, as Prodrome terms read by Prodrome's evaluator (docs/design.typ, "Usefulness and urgency").
//!
//! A question's goal is an FPL term whose `Ref(claim)` leaves read each claim's expected delivery: its belief times
//! what it delivers if it holds. A claim's usefulness is the goal with the claim holding, less the goal with it failing.
//! The price of a test is 1 - usefulness x expected movement of the belief, so that low is urgent, as in Prodrome.
//!
//! Prodrome's terms have a power mean (`Conj`, p in [-32, 0]), the least (`Least`), an importance (`Importance`, x^w)
//! and a gate (`Gate`, max(1 - gate, body)) but no complement. The complement is a gate over nothing:
//! `Gate(x, Flat(0))` reads max(1 - x, 0) = 1 - x, the implication of falsehood. "Any" is then "all" by De Morgan.

use std::collections::BTreeMap;

use prodrome_fpl::fpl::{Env, FplError, Instant, fulfillment, link, mk_conj, mk_flat, mk_gate, mk_importance};
use prodrome_term::term::Term;

use crate::bounds::beliefs;
use crate::record::Tree;

/// The complement 1 - x of a term, as Prodrome's `Gate(x, Flat(0))`.
pub fn not(term: Term) -> Result<Term, FplError> {
    mk_gate(term, mk_flat(0.0)?)
}

/// The value of a term that holds no `Ref` once `deliveries` are bound, each name to a constant.
///
/// Every term here is built of constants, so the instant it is read at does not matter.
pub fn value(term: &Term, deliveries: &BTreeMap<String, f64>) -> f64 {
    let specs: BTreeMap<String, Term> = deliveries
        .iter()
        .map(|(name, d)| (name.clone(), mk_flat(d.clamp(0.0, 1.0)).expect("a clamped delivery is in [0, 1]")))
        .collect();
    let closed = link(term, &specs).expect("`read` checked that the goal names only claims that deliver");
    fulfillment(&closed, Instant::default(), &Env::new()).expect("a term of constants has a value")
}

/// Each delivering claim's expected delivery, with the claims in `fixed` held at the given belief.
pub fn expected(tree: &Tree, fixed: &BTreeMap<&str, f64>) -> BTreeMap<String, f64> {
    let known = beliefs(tree, fixed);
    tree.delivers
        .iter()
        .map(|(name, d)| {
            let p = known[name].point.expect("`read` checked that the goal names only claims with a point belief");
            (name.clone(), p * d)
        })
        .collect()
}

/// How much a claim's holding adds to the goal, every claim it does not decide at its own belief. Zero for a claim
/// the goal does not reach.
pub fn usefulness(tree: &Tree, name: &str) -> f64 {
    let at = |p: f64| value(&tree.goal, &expected(tree, &BTreeMap::from([(name, p)])));
    at(1.0) - at(0.0)
}

/// The price of a test: `1 - u m`, written as the term `Not(Importance(2, Conj([u, m], 0)))`, since the product of two
/// numbers is the square of their geometric mean. Prodrome's mean reads a member below 0.001 as 0.001, so a test that
/// cannot move the belief costs at least 0.999 and never quite 1.
pub fn price(usefulness: f64, movement: f64) -> f64 {
    let term = || -> Result<Term, FplError> {
        not(mk_importance(2.0, mk_conj(vec![mk_flat(usefulness.clamp(0.0, 1.0))?, mk_flat(movement)?], 0.0)?)?)
    };
    value(&term().expect("a usefulness and a movement are in [0, 1]"), &BTreeMap::new())
}
