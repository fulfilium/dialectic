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

use prodrome_fpl::fpl::{
    Env, FplError, Instant, Member, Prodrome, Standing, Stores, link_term, mk_conj, mk_flat, mk_gate, mk_importance,
    mk_least,
};
use prodrome_term::term::Term;

use crate::belief::moved;
use crate::bounds::beliefs;
use crate::record::{Evidence, Forecast, Informativeness, Kind, Outcome, Prediction, Rule, Source, Tree};

/// The complement 1 - x of a term, as Prodrome's `Gate(x, Flat(0))`.
pub fn not(term: Term) -> Result<Term, FplError> {
    mk_gate(term, mk_flat(0.0)?)
}

/// A goal over `parts`: "all" is the least of them without an exponent and their power mean with one (p in [-32, 0]);
/// "any" is the complement of "all" over their complements.
///
/// # Errors
///
/// No parts, or an exponent outside [-32, 0].
pub fn goal(rule: Rule, parts: Vec<Term>, p: Option<f64>) -> Result<Term, FplError> {
    let mean = |terms: Vec<Term>| match p {
        None => mk_least(terms),
        Some(p) => mk_conj(terms, p),
    };
    match rule {
        Rule::All => mean(parts),
        Rule::Any => not(mean(parts.into_iter().map(not).collect::<Result<Vec<_>, _>>()?)?),
    }
}

/// The value at `at` of a term whose every `Ref` names one of `deliveries`, each bound to that constant.
///
/// The deliveries are the functions of one prodrome, and the term is linked as a term that no entity refers to.
pub fn value(term: &Term, deliveries: &BTreeMap<String, f64>, at: Instant) -> f64 {
    let specs: BTreeMap<String, Term> = deliveries
        .iter()
        .map(|(name, d)| (name.clone(), mk_flat(d.clamp(0.0, 1.0)).expect("a clamped delivery is in [0, 1]")))
        .collect();
    let stores = Stores::new().with(Prodrome::Legacy, Member { specs, env: Env::new() });
    let Standing::Term(read) = link_term(term, &Prodrome::Legacy, &stores).fulfillment(at, &Env::new()) else {
        unreachable!("the reading checked that the goal names only claims that deliver, and a claim is on no loop")
    };
    read.expect("a term of constants has a value")
}

/// Each claim the goal names, with its expected delivery: the claims in `fixed` held at the given belief.
pub fn expected(tree: &Tree, fixed: &BTreeMap<&str, f64>) -> BTreeMap<String, f64> {
    let known = beliefs(tree, fixed);
    tree.delivers
        .iter()
        .map(|(name, d)| {
            let p = known[name].point.expect("the reading checked that the goal names only claims with a point belief");
            (name.clone(), p * d)
        })
        .collect()
}

/// How much a claim's holding adds to the goal, every claim it does not decide at its own belief. Zero for a claim
/// the goal does not reach, and in a tree with no goal.
fn direct(tree: &Tree, name: &str) -> f64 {
    let Some(goal) = &tree.goal else { return 0.0 };
    let at = |p: f64| value(goal, &expected(tree, &BTreeMap::from([(name, p)])), tree.at);
    at(1.0) - at(0.0)
}

/// A claim's usefulness: what its holding adds to the goal directly, plus, for each goal edge that it serves, the
/// edge's weight times the usefulness of the claim served, at most 1. A goal edge changes no delivery, belief or
/// value of the goal; it says only that the child is relevant to the parent. The edges are acyclic (`reading::tree`).
pub fn usefulness(tree: &Tree, name: &str) -> f64 {
    let pulled: f64 =
        tree.serves.iter().filter(|s| s.child == name).map(|s| s.weight * usefulness(tree, &s.parent)).sum();
    (direct(tree, name) + pulled).clamp(0.0, 1.0)
}

/// The price at `at` of a test: `1 - u m`, written as the term `Not(Importance(2, Conj([u, m], 0)))`, since the
/// product of two numbers is the square of their geometric mean. Prodrome's mean reads a member below 0.001 as 0.001,
/// so a test that cannot move the belief costs at least 0.999 and never quite 1.
pub fn price(usefulness: f64, movement: f64, at: Instant) -> f64 {
    let term = || -> Result<Term, FplError> {
        not(mk_importance(2.0, mk_conj(vec![mk_flat(usefulness.clamp(0.0, 1.0))?, mk_flat(movement)?], 0.0)?)?)
    };
    value(&term().expect("a usefulness and a movement are in [0, 1]"), &BTreeMap::new(), at)
}

/// The claims with their usefulness, the most useful first and those equally useful by name.
pub fn by_usefulness(tree: &Tree) -> Vec<(&str, f64)> {
    let mut all: Vec<(&str, f64)> = tree.claims.keys().map(|name| (name.as_str(), usefulness(tree, name))).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    all
}

/// A registered prediction that nobody has read, with what reading it is worth.
#[derive(Clone, Debug)]
pub struct OpenTest<'a> {
    /// The claim it tests.
    pub claim: &'a str,
    /// Its record.
    pub evidence: &'a Evidence,
    /// What was registered.
    pub prediction: &'a Prediction,
    /// P(held | claim) and P(held | rival).
    pub held_if: (f64, f64),
    /// The usefulness of its claim.
    pub usefulness: f64,
    /// How far it is expected to move the belief in its claim.
    pub movement: f64,
    /// `price` of the two at the tree's instant: low is urgent.
    pub price: f64,
}

/// The open tests, the most urgent first. A test whose rival would meet its line too moves nothing.
pub fn open_tests(tree: &Tree) -> Vec<OpenTest<'_>> {
    let mut all = Vec::new();
    for (claim, c) in &tree.claims {
        let Kind::Leaf(leaf) = &c.kind else { continue };
        let useful = usefulness(tree, claim);
        for evidence in &leaf.evidence {
            let Source::Prediction(prediction) = &evidence.source else { continue };
            let (Outcome::Open, Forecast::Stated { held_if_claim, held_if_rival }) =
                (prediction.outcome, prediction.forecast)
            else {
                continue;
            };
            let movement = match evidence.informativeness {
                Informativeness::Informative => moved(leaf, held_if_claim, held_if_rival, evidence.steps()),
                Informativeness::Uninformative => 0.0,
            };
            all.push(OpenTest {
                claim,
                evidence,
                prediction,
                held_if: (held_if_claim, held_if_rival),
                usefulness: useful,
                movement,
                price: price(useful, movement, tree.at),
            });
        }
    }
    all.sort_by(|a, b| a.price.total_cmp(&b.price));
    all
}
