//! The laws that belief, the parent bounds, the likelihood words, the goal's terms and the store's schema keep.

use std::collections::BTreeMap;

use dialectic::belief::{belief, generality, movement, ratio};
use dialectic::bounds::{Interval, frechet, point};
use dialectic::record::{Correlation, Evidence, Forecast, Outcome, Prediction, Rule, Source};
use dialectic::scale::{Likelihood, Step};
use dialectic::worth::{goal, price, value};
use prodrome_fpl::fpl::{Instant, mk_ref, parse_iso};

const PRIOR: f64 = 0.3;

fn at() -> Instant {
    parse_iso("2026-09-01T09:00:00").expect("an instant")
}

fn reading(id: &str, cell: &str, group: &str, r: &str) -> Evidence {
    Evidence {
        id: id.into(),
        at: at(),
        cell: cell.into(),
        group: group.into(),
        units: 1,
        concerns: vec![],
        source: Source::Reading(Step::written(r).expect("a coarse ratio")),
    }
}

fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.is_empty() {
        return vec![vec![]];
    }
    let mut all = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, first.clone());
            all.push(p);
        }
    }
    all
}

/// Evidence from one group of runs moves a belief once for and once against, whatever its order or repetition.
///
/// The guard is against counting one run many times: several predictions read from the same seed group, or learners
/// that share data, are one piece of evidence (docs/design.typ, question 4).
#[test]
fn a_run_counts_once_in_each_direction() {
    let base = [
        reading("for", "mild", "runs", "5"),
        reading("against", "mild", "runs", "1/2"),
        reading("elsewhere", "cold", "other", "20"),
    ];
    let expected = belief(PRIOR, &base);
    let extras = [
        reading("repeat", "mild", "runs", "5"),
        reading("weaker", "mild", "runs", "2"),
        reading("weaker-against", "mild", "runs", "1/2"),
        reading("blank", "mild", "runs", "1"),
    ];
    for mask in 0..(1 << extras.len()) {
        let added: Vec<Evidence> =
            extras.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, e)| e.clone()).collect();
        let all: Vec<Evidence> = base.iter().cloned().chain(added).collect();
        for order in permutations(&all) {
            let value = belief(PRIOR, &order);
            let ids: Vec<&str> = order.iter().map(|e| e.id.as_str()).collect();
            assert!((value - expected).abs() < 1e-12, "{ids:?}: {value} against {expected}");
        }
    }
}

/// A ratio of 1 moves nothing: a reading of ratio 1 leaves the belief and the generality where they were, and a
/// prediction that the rival passes as often as the claim has a ratio of 1 whatever its outcome, and is expected to
/// move nothing (ACH's deletion of evidence without diagnostic value).
#[test]
fn a_ratio_of_one_moves_nothing() {
    let cases = [
        vec![],
        vec![reading("a", "mild", "g", "5")],
        vec![reading("a", "mild", "g", "1/20"), reading("b", "cold", "h", "2")],
    ];
    for (k, evidence) in cases.iter().enumerate() {
        for cell in ["mild", "hot"] {
            let mut more = evidence.clone();
            more.push(reading("blank", cell, "fresh", "1"));
            assert_eq!(belief(PRIOR, &more), belief(PRIOR, evidence), "case {k}, a blank in {cell}: belief");
            assert_eq!(
                generality(PRIOR, &more),
                generality(PRIOR, evidence),
                "case {k}, a blank in {cell}: generality"
            );
        }
    }
    for q in [0.05, 0.3, 0.5, 0.9, 0.99] {
        for outcome in [Outcome::Held, Outcome::Failed, Outcome::Runs { held: 3, failed: 2 }] {
            let e = Evidence {
                source: Source::Prediction(Prediction {
                    by: "tester".into(),
                    registered: at(),
                    rival: "chance".into(),
                    forecast: Forecast::Stated { held_if_claim: q, held_if_rival: q },
                    outcome,
                }),
                ..reading("p", "mild", "g", "1")
            };
            let ln = ratio(&e).expect("a read outcome").ln();
            assert!(ln.abs() < 1e-12, "P(held) = {q} under both, {outcome:?}: log ratio {ln}");
        }
        for p in [0.1, 0.4, 0.8] {
            assert!(movement(p, q, q).abs() < 1e-12, "P(held) = {q} under both, belief {p}: it moves");
        }
    }
}

/// A small generator of numbers in [0, 1), so that the law below needs no dependency.
struct Xorshift(u64);

impl Xorshift {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The Fréchet interval of "all" and of "any" contains the probability of every joint distribution of the parts with
/// those marginals, and the point estimates the correlation marks allow lie inside it.
#[test]
fn the_parent_interval_contains_every_consistent_assignment() {
    let mut rng = Xorshift(0x9e3779b97f4a7c15);
    for n in 1..=4usize {
        for trial in 0..2000 {
            // A random joint distribution over the 2^n outcomes, some of its mass pushed to the corners so that the
            // extremes of correlation are visited too.
            let mut weights: Vec<f64> = (0..1 << n).map(|_| rng.next().powi(4)).collect();
            let total: f64 = weights.iter().sum();
            weights.iter_mut().for_each(|w| *w /= total);
            let marginal = |i: usize| -> f64 {
                weights.iter().enumerate().filter(|(o, _)| o & (1 << i) != 0).map(|(_, w)| w).sum()
            };
            let parts: Vec<Interval> = (0..n).map(|i| Interval::exact(marginal(i))).collect();
            let points: Vec<f64> = parts.iter().map(|i| i.low).collect();
            let all = weights[(1 << n) - 1];
            let any = 1.0 - weights[0];
            for (rule, truth) in [(Rule::All, all), (Rule::Any, any)] {
                let (low, high) = frechet(rule, &parts);
                assert!(
                    low - 1e-12 <= truth && truth <= high + 1e-12,
                    "n {n}, trial {trial}, {rule:?}: {truth} outside [{low}, {high}]"
                );
                for mark in [Correlation::Independent, Correlation::Correlated] {
                    let p = point(rule, mark, &points).expect("a marked parent has a point");
                    assert!(
                        low - 1e-12 <= p && p <= high + 1e-12,
                        "n {n}, trial {trial}, {rule:?} {mark:?}: {p} outside [{low}, {high}]"
                    );
                }
            }
        }
    }
}

/// The IPCC's seven core terms, each read as the narrowest that applies, partition [0, 1] into intervals in order.
#[test]
fn the_likelihood_words_partition_the_unit_interval() {
    assert_eq!(Likelihood::ALL[0].floor(), 0.0, "the first word starts at 0");
    for pair in Likelihood::ALL.windows(2) {
        assert!(pair[0].floor() < pair[1].floor(), "{} starts below {}", pair[0], pair[1]);
    }
    for k in 0..=100_000 {
        let p = k as f64 / 100_000.0;
        let w = Likelihood::of(p);
        let next = Likelihood::ALL.iter().find(|v| **v > w).map_or(f64::INFINITY, |v| v.floor());
        assert!(w.floor() <= p && p < next, "{p} reads {w}, whose interval is [{}, {next})", w.floor());
    }
}

/// The complement read through Prodrome's gate is 1 - x, so "any" is the De Morgan dual of "all": the greatest without
/// an exponent, and 1 - M_p(1 - x) with one.
#[test]
fn any_is_the_dual_of_all() {
    let deliveries = [[0.0, 0.0], [0.2, 0.7], [0.5, 0.5], [1.0, 0.3], [0.999, 0.0005]];
    let parts = || vec![mk_ref("a".to_owned()).expect("an id"), mk_ref("b".to_owned()).expect("an id")];
    for p in [None, Some(0.0), Some(-1.0), Some(-4.0)] {
        let all = goal(Rule::All, parts(), p).expect("a goal over a and b");
        let any = goal(Rule::Any, parts(), p).expect("a goal over a and b");
        for [a, b] in deliveries {
            let pair = |x: f64, y: f64| BTreeMap::from([("a".to_owned(), x), ("b".to_owned(), y)]);
            let dual = 1.0 - value(&all, &pair(1.0 - a, 1.0 - b), at());
            let read = value(&any, &pair(a, b), at());
            assert!((read - dual).abs() < 1e-12, "{p:?} at ({a}, {b}): any {read}, 1 - all(1 - x) {dual}");
            if p.is_none() {
                assert!((read - a.max(b)).abs() < 1e-12, "any at ({a}, {b}) is {read}, not the greatest");
            }
        }
    }
}

/// The price of a test is 1 - u m, except that Prodrome's mean reads a member below 0.001 as 0.001: a test that cannot
/// move a belief costs 1 - 0.001 u, never 1. The guard is against a change of that clamp in Prodrome, which would move
/// every price of a weak test without a word here (docs/design.typ, "Usefulness and urgency").
#[test]
fn a_price_floors_each_factor_at_a_thousandth() {
    for u in [0.001, 0.3, 0.5, 1.0] {
        for m in [0.0, 0.0002, 0.001, 0.05, 0.336, 1.0] {
            let expected = 1.0 - u * f64::max(m, 0.001);
            let read = price(u, m, at());
            assert!((read - expected).abs() < 1e-12, "u {u}, m {m}: price {read}, not {expected}");
        }
    }
}

/// The schema a store is opened at is pinned by its name, the SHA-256 of its text. Changing an event's fields would
/// leave every store already written unreadable, so a change of schema must be a new name, made on purpose: new events
/// in a new text that keeps every old event unchanged (docs/design.typ, "Records in a store").
#[test]
fn the_schema_is_the_one_stores_were_written_at() {
    let name = dialectic::schema::declaration().name().as_str().to_owned();
    assert_eq!(
        name, "ad7ae9ea73940a49970d776073be3390c08e22486b0b073d41166a83fa4bf5b1",
        "the schema's text changed; old stores' events must still parse under the new one"
    );
}
