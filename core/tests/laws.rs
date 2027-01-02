//! The laws that belief, the parent bounds, the likelihood words, the goal's terms and the store's schema keep.

use std::collections::BTreeMap;
use std::sync::Arc;

use dialectic::belief::{
    belief, course, generality, held, here, moved, movement, next, pool_log_ratios, posterior, ratio, tested_log_ratios,
};
use dialectic::bounds::{Interval, frechet, point};
use dialectic::finding::{Drawing, Drawn, draw};
use dialectic::grade::grade;
use dialectic::news::News;
use dialectic::picture;
use dialectic::record::{
    Correlation, Directness, End, Evidence, Forecast, Informativeness, Kind, Leaf, Measure, Measurement, Micropaper,
    NonEmpty, Outcome, Picture, Prediction, Prior, Reach, Rule, Said, Scope, Source, State, Tree, Tuning, Written,
};
use dialectic::rows::{Of, by_claim};
use dialectic::scale::{LABELS, Likelihood, Step};
use dialectic::schema::{On, Record, Verdict, event};
use dialectic::score::scored;
use dialectic::store::{self, Trust};
use dialectic::worth::{goal, price, value};
use dialectic::{Error, Weighed, plan, reading};
use prodrome_data::event::{Actor, Hash, canonical_envelope};
use prodrome_declared::{Declaration, Declared, Form, Real};
use prodrome_fpl::fpl::{Instant, mk_ref, parse_iso};
use prodrome_store::store::{Overlay, Replica, Sender, sync};

mod generated;

use generated::Xorshift;

const PRIOR: f64 = 0.3;

fn at() -> Instant {
    parse_iso("2026-09-01T09:00:00").expect("an instant")
}

fn reading(id: &str, cell: &str, group: &str, r: &str) -> Evidence {
    Evidence {
        id: id.into(),
        written: Written { by: "tester".into(), at: at() },
        at: at(),
        cell: cell.into(),
        pool: cell.into(),
        group: group.into(),
        lineage: group.into(),
        units: 1,
        concerns: vec![],
        directness: Directness::Direct,
        informativeness: Informativeness::Informative,
        source: Source::Reading(Step::written(r).expect("a coarse ratio")),
    }
}

fn prediction(id: &str, cell: &str, group: &str, forecast: Forecast, outcome: Outcome, tuning: Tuning) -> Evidence {
    Evidence {
        source: Source::Prediction(Prediction { rival: "chance".into(), forecast, outcome, read: vec![], tuning }),
        ..reading(id, cell, group, "1")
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
        for (outcome, tuning) in [Outcome::Held, Outcome::Failed, Outcome::Runs { held: 3, failed: 2 }]
            .into_iter()
            .flat_map(|o| [(o, Tuning::Blind), (o, Tuning::Tuned)])
        {
            let e =
                prediction("p", "mild", "g", Forecast::Stated { held_if_claim: q, held_if_rival: q }, outcome, tuning);
            let ln = ratio(&e).expect("a read outcome").ln();
            assert!(ln.abs() < 1e-12, "P(held) = {q} under both, {outcome:?}, {tuning:?}: log ratio {ln}");
        }
        for p in [0.1, 0.4, 0.8] {
            for tuning in [Tuning::Blind, Tuning::Tuned] {
                assert!(
                    movement(p, q, q, tuning.steps()).abs() < 1e-12,
                    "P(held) = {q} under both, belief {p}, {tuning:?}: it moves"
                );
            }
        }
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

/// In the picture of a belief each of the seven words has a tenth of the height, which its name needs, the first begins at
/// the foot, and a ratio is a step of one height wherever the belief stands.
#[test]
fn a_ratio_is_one_height_in_the_picture() {
    let bands = picture::words();
    assert_eq!(bands[0].1, 0.0);
    let ends = bands[1..].iter().map(|(_, end)| *end).chain([1.0]);
    assert!(bands.iter().zip(ends).all(|((_, begin), end)| end - begin >= 0.1), "{bands:?}");
    let rise = |p: f64| picture::height(posterior(p, 5f64.ln())) - picture::height(p);
    for k in 1..=95 {
        let p = k as f64 / 100.0;
        assert!((rise(p) - rise(0.5)).abs() < 1e-12, "a ratio of 5 at {p}");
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

/// The ratio a tuned prediction carries is never farther from 1 than the ratio it would carry blind, on the side of 1
/// where it was, and a coarse ratio moves exactly one step; so a test expected to move a belief by some distance is
/// expected to move it by no more once tuned. The guard is against a mark that adds evidence where it should discount
/// (docs/design.typ, "Evidence that is not independent").
#[test]
fn a_tuned_mark_never_moves_a_ratio_away_from_one() {
    let mut rng = Xorshift(0x2545f4914f6cdd1d);
    let mut cases: Vec<(String, Forecast, Outcome)> = LABELS
        .iter()
        .flat_map(|label| {
            let step = Step::written(label).expect("a label of the scale");
            [Outcome::Held, Outcome::Failed].map(|o| (format!("unstated {label}, {o:?}"), Forecast::Unstated(step), o))
        })
        .collect();
    for k in 0..400 {
        let (h, r) = (0.01 + 0.98 * rng.next(), 0.01 + 0.98 * rng.next());
        let forecast = Forecast::Stated { held_if_claim: h, held_if_rival: r };
        for outcome in [Outcome::Held, Outcome::Failed, Outcome::Runs { held: 1 + k % 5, failed: k % 3 }] {
            cases.push((format!("stated {h:.3} against {r:.3}, {outcome:?}"), forecast, outcome));
        }
    }
    for (case, forecast, outcome) in &cases {
        let blind = ratio(&prediction("p", "mild", "g", *forecast, *outcome, Tuning::Blind)).expect("read").ln();
        let tuned = ratio(&prediction("p", "mild", "g", *forecast, *outcome, Tuning::Tuned)).expect("read").ln();
        assert!(tuned.abs() <= blind.abs() + 1e-12, "{case}: tuned {tuned}, blind {blind}");
        assert!(tuned * blind >= 0.0, "{case}: the mark moved the ratio across 1");
        if let Forecast::Unstated(step) = forecast {
            assert_eq!(tuned, step.toward_one(1).ratio().ln(), "{case}: a coarse ratio moves one step");
        }
    }
    for _ in 0..2000 {
        let (h, r, p) = (0.01 + 0.98 * rng.next(), 0.01 + 0.98 * rng.next(), 0.02 + 0.96 * rng.next());
        let (blind, tuned) = (movement(p, h, r, Tuning::Blind.steps()), movement(p, h, r, Tuning::Tuned.steps()));
        assert!(tuned <= blind + 1e-12, "belief {p}, {h:.3} against {r:.3}: tuned moves {tuned}, blind {blind}");
    }
}

/// Counting several groups as one lineage never counts a direction for more than the groups do apart: within each
/// cell, the evidence for a claim is at most the sum of its groups' strongest, and the evidence against likewise. The
/// guard is against a lineage that adds evidence where it should merge it. (The net of the two directions can grow,
/// because a lineage counts a failure once, as a group does: the law is of each direction, and docs/design.typ says
/// why.)
#[test]
fn a_lineage_never_counts_a_direction_for_more_than_its_groups_do_apart() {
    let mut rng = Xorshift(0x9e3779b97f4a7c15);
    for trial in 0..3000 {
        let groups = 1 + (rng.next() * 5.0) as usize;
        let evidence: Vec<Evidence> = (0..1 + (rng.next() * 8.0) as usize)
            .map(|k| {
                let label = LABELS[(rng.next() * LABELS.len() as f64) as usize];
                let group = format!("g{}", (rng.next() * groups as f64) as usize);
                reading(&format!("e{k}"), ["mild", "cold"][(rng.next() * 2.0) as usize], &group, label)
            })
            .collect();
        // A random assignment of the groups to lineages, named by the least group of each, as the reading names them.
        let lineage_of: Vec<usize> = (0..groups).map(|_| (rng.next() * groups as f64) as usize).collect();
        let joined: Vec<Evidence> = evidence
            .iter()
            .map(|e| {
                let g: usize = e.group[1..].parse().expect("a group index");
                let least = (0..groups).filter(|h| lineage_of[*h] == lineage_of[g]).min().expect("g itself");
                Evidence { lineage: format!("g{least}"), ..e.clone() }
            })
            .collect();
        for (side, keep) in [("for", (|ln: f64| ln >= 0.0) as fn(f64) -> bool), ("against", |ln: f64| ln <= 0.0)] {
            let only = |all: &[Evidence]| -> BTreeMap<String, f64> {
                let kept: Vec<Evidence> = all.iter().filter(|e| keep(ratio(e).expect("read").ln())).cloned().collect();
                pool_log_ratios(&kept).into_iter().map(|(cell, ln)| (cell.to_owned(), ln)).collect()
            };
            let (apart, together) = (only(&evidence), only(&joined));
            for (cell, ln) in &together {
                let separate = apart[cell];
                let fewer = if side == "for" { *ln <= separate + 1e-12 } else { *ln >= separate - 1e-12 };
                assert!(fewer, "trial {trial}, {side}, {cell}: a lineage counts {ln}, the groups apart {separate}");
            }
        }
    }
}

/// Counting several cells as one pool never counts a direction for more than the cells do apart: within each pool of a
/// random assignment, the evidence for a claim is at most the sum of its cells' strongest, and the evidence against
/// likewise. The guard is against a pool that adds evidence where it should merge it.
#[test]
fn a_pool_never_counts_a_direction_for_more_than_its_cells_do_apart() {
    let mut rng = Xorshift(0x2545f4914f6cdd1d);
    for trial in 0..3000 {
        let cells = 1 + (rng.next() * 5.0) as usize;
        let evidence: Vec<Evidence> = (0..1 + (rng.next() * 8.0) as usize)
            .map(|k| {
                let label = LABELS[(rng.next() * LABELS.len() as f64) as usize];
                let cell = format!("c{}", (rng.next() * cells as f64) as usize);
                reading(&format!("e{k}"), &cell, ["g0", "g1"][(rng.next() * 2.0) as usize], label)
            })
            .collect();
        // A random assignment of the cells to pools, named by the least cell of each, as the reading names them.
        let pool_of: Vec<usize> = (0..cells).map(|_| (rng.next() * cells as f64) as usize).collect();
        let least = |c: usize| (0..cells).filter(|h| pool_of[*h] == pool_of[c]).min().expect("c itself");
        let pooled: Vec<Evidence> = evidence
            .iter()
            .map(|e| {
                let c: usize = e.cell[1..].parse().expect("a cell index");
                Evidence { pool: format!("c{}", least(c)), ..e.clone() }
            })
            .collect();
        for (side, keep) in [("for", (|ln: f64| ln >= 0.0) as fn(f64) -> bool), ("against", |ln: f64| ln <= 0.0)] {
            let only = |all: &[Evidence]| -> BTreeMap<String, f64> {
                let kept: Vec<Evidence> = all.iter().filter(|e| keep(ratio(e).expect("read").ln())).cloned().collect();
                pool_log_ratios(&kept).into_iter().map(|(pool, ln)| (pool.to_owned(), ln)).collect()
            };
            let (apart, together) = (only(&evidence), only(&pooled));
            for (pool, ln) in &together {
                let separate: f64 = (0..cells)
                    .filter(|c| format!("c{}", least(*c)) == *pool)
                    .filter_map(|c| apart.get(&format!("c{c}")))
                    .sum();
                let fewer = if side == "for" { *ln <= separate + 1e-12 } else { *ln >= separate - 1e-12 };
                assert!(fewer, "trial {trial}, {side}, {pool}: a pool counts {ln}, the cells apart {separate}");
            }
        }
    }
}

/// A fresh store in a scratch directory, which the caller removes.
fn scratch(label: &str) -> (std::path::PathBuf, store::Store) {
    let dir = std::env::temp_dir().join(format!("dialectic-laws-{}-{label}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    store::init(&dir).expect("a fresh store");
    let s = store::open(&dir);
    (dir, s)
}

/// Appends one record to a store, dated `when` and written by `actor`.
fn append(s: &store::Store, name: &str, when: &str, actor: &str, record: &Record) -> Result<(), Error> {
    let instant = parse_iso(when).expect("an instant");
    store::write(s, event(name, instant, actor, record)?).map(|_| ())
}

/// The history of a scratch store that holds `records`, written in order as (name, instant, actor, record).
fn written(label: &str, records: &[(String, &str, &str, Record)]) -> Arc<store::History> {
    let (dir, s) = scratch(label);
    for (name, when, actor, record) in records {
        append(&s, name, when, actor, record).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    let dag = s.dag().expect("the history");
    let _ = std::fs::remove_dir_all(&dir);
    dag
}

fn claim() -> Record {
    Record::Claim {
        says: "the home stays warm".into(),
        prior: 300,
        why: "no evidence yet".into(),
        cells: vec!["mild".into(), "cold".into()],
        rivals: vec!["chance".into()],
        delivers: 0,
    }
}

fn on(cell: &str, group: &str) -> On {
    On { claim: "warm".into(), cell: cell.into(), group: group.into(), seeds: 4 }
}

fn observed(cell: &str, group: &str, ratio: &str) -> Record {
    Record::Reading { on: on(cell, group), ratio: Step::written(ratio).expect("a coarse ratio"), concerns: vec![] }
}

fn lineage(groups: &[&str]) -> Record {
    Record::Lineage { groups: groups.iter().map(|g| (*g).to_owned()).collect() }
}

fn pool(cells: &[&str]) -> Record {
    Record::Pool { cells: cells.iter().map(|c| (*c).to_owned()).collect() }
}

fn warm(tree: &Tree) -> &dialectic::Leaf {
    let Kind::Leaf(leaf) = &tree.claims["warm"].kind else { panic!("warm is a leaf") };
    leaf
}

fn read(dag: &store::History, when: Option<&str>) -> Result<Tree, Error> {
    reading::tree(dag, when.map(|w| parse_iso(w).expect("an instant")), &Trust::default())
}

fn record(
    name: &str,
    when: &'static str,
    actor: &'static str,
    record: Record,
) -> (String, &'static str, &'static str, Record) {
    (name.to_owned(), when, actor, record)
}

fn leaf_belief(tree: &Tree) -> f64 {
    belief(warm(tree).prior.p, &warm(tree).evidence)
}

/// A lineage that holds one group, or groups that no evidence names, changes no belief, generality or rating. A
/// lineage of one group is not shown.
#[test]
fn a_lineage_of_one_group_changes_nothing() {
    let base = || {
        vec![
            record("warm", "2026-09-01T09:00:00", "lead", claim()),
            record("a", "2026-09-02T09:00:00", "lead", observed("mild", "g1", "5")),
            record("b", "2026-09-02T09:05:00", "lead", observed("mild", "g2", "1/2")),
            record("c", "2026-09-02T09:10:00", "lead", observed("cold", "g3", "20")),
        ]
    };
    let without = read(&written("one", &base()), None).expect("a tree");
    let cases = [
        ("one group with evidence", lineage(&["g2"]), 0),
        ("a group with no evidence", lineage(&["nowhere"]), 0),
        ("groups with no evidence", lineage(&["nowhere", "never"]), 1),
    ];
    for (case, declared, shown) in cases {
        let mut records = base();
        records.push(record("pair", "2026-09-03T09:00:00", "lead", declared));
        let with = read(&written("one", &records), None).expect("a tree");
        let (a, b) = (warm(&without), warm(&with));
        assert_eq!(belief(a.prior.p, &a.evidence), belief(b.prior.p, &b.evidence), "{case}: belief");
        assert_eq!(generality(a.prior.p, &a.evidence), generality(b.prior.p, &b.evidence), "{case}: generality");
        assert_eq!(grade(a), grade(b), "{case}: rating");
        assert_eq!(with.lineages.len(), shown, "{case}: the lineages shown");
    }
}

/// Lineages join through a shared group, whatever the order they were declared in, and a reading at an instant before
/// a declaration does not see it. Twenty follow-ups that each agree count as one when they are declared one lineage,
/// and as twenty when they are not (the failure that lineages answer).
#[test]
fn lineages_join_through_a_shared_group_and_belong_to_their_instant() {
    let groups: Vec<String> = (0..20).map(|k| format!("g{k:02}")).collect();
    let history = |declarations: Vec<(String, &'static str, &'static str, Record)>| {
        let mut records = vec![record("warm", "2026-09-01T09:00:00", "lead", claim())];
        for (k, group) in groups.iter().enumerate() {
            records.push(record(&format!("e{k:02}"), "2026-09-02T09:00:00", "lead", observed("mild", group, "2")));
        }
        records.extend(declarations);
        written("join", &records)
    };
    let names = |range: std::ops::Range<usize>| groups[range].iter().map(String::as_str).collect::<Vec<_>>();
    let first = record("first", "2026-09-03T09:00:00", "lead", lineage(&names(0..10)));
    let second = record("second", "2026-09-03T10:00:00", "lead", lineage(&names(9..20)));

    let apart = read(&history(vec![]), None).expect("a tree");
    let forward = read(&history(vec![first.clone(), second.clone()]), None).expect("a tree");
    let backward = read(&history(vec![second.clone(), first.clone()]), None).expect("a tree");
    assert_eq!(forward.lineages, backward.lineages, "the order of the declarations changed the lineages");
    assert_eq!(forward.lineages.len(), 1, "g09 is in both, so the two lineages are one");
    assert_eq!(forward.lineages[0].groups.len(), 20, "the joined lineage holds every group");
    assert_eq!(forward.lineages[0].names.len(), 2, "the joined lineage keeps both names");
    let prior = warm(&apart).prior.p;
    let one_ratio_of_2 = 2.0 * prior / (1.0 - prior);
    assert!(
        (leaf_belief(&forward) - one_ratio_of_2 / (1.0 + one_ratio_of_2)).abs() < 1e-12,
        "one lineage is one ratio"
    );
    assert!(leaf_belief(&apart) > 0.999, "twenty groups that agree count as twenty: {}", leaf_belief(&apart));

    let dag = history(vec![first, second]);
    let before = read(&dag, Some("2026-09-03T08:00:00")).expect("a tree");
    assert_eq!(leaf_belief(&before), leaf_belief(&apart), "a reading before both declarations sees none");
    assert!(before.lineages.is_empty());
    let between = read(&dag, Some("2026-09-03T09:30:00")).expect("a tree");
    assert_eq!(between.lineages.len(), 1);
    assert_eq!(between.lineages[0].groups.len(), 10, "a reading between them sees the first alone");
    assert!(leaf_belief(&between) > leaf_belief(&forward), "the second half counts apart until it is declared");

    let (dir, s) = scratch("empty");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    assert!(append(&s, "none", "2026-09-02T09:00:00", "lead", &lineage(&[])).is_err(), "no groups: written");
    let _ = std::fs::remove_dir_all(dir);
}

/// A pool that holds one cell, or cells that no evidence names, changes no belief, generality or rating. A pool of one
/// cell is not shown.
#[test]
fn a_pool_of_one_cell_changes_nothing() {
    let base = || {
        vec![
            record("warm", "2026-09-01T09:00:00", "lead", claim()),
            record("a", "2026-09-02T09:00:00", "lead", observed("mild", "g1", "5")),
            record("b", "2026-09-02T09:05:00", "lead", observed("mild", "g2", "1/2")),
            record("c", "2026-09-02T09:10:00", "lead", observed("cold", "g3", "20")),
        ]
    };
    let without = read(&written("pone", &base()), None).expect("a tree");
    let cases = [
        ("one cell with evidence", pool(&["cold"]), 0),
        ("a cell with no evidence", pool(&["nowhere"]), 0),
        ("cells with no evidence", pool(&["nowhere", "never"]), 1),
    ];
    for (case, declared, shown) in cases {
        let mut records = base();
        records.push(record("family", "2026-09-03T09:00:00", "lead", declared));
        let with = read(&written("pone", &records), None).expect("a tree");
        let (a, b) = (warm(&without), warm(&with));
        assert_eq!(belief(a.prior.p, &a.evidence), belief(b.prior.p, &b.evidence), "{case}: belief");
        assert_eq!(generality(a.prior.p, &a.evidence), generality(b.prior.p, &b.evidence), "{case}: generality");
        assert_eq!(grade(a), grade(b), "{case}: rating");
        assert_eq!(with.pools.len(), shown, "{case}: the pools shown");
    }
}

/// Pools join through a shared cell, whatever the order they were declared in, and a reading at an instant before a
/// declaration does not see it. Twenty cells read by one group, each agreeing, count as one sample when they are
/// declared one pool, and as twenty when they are not (the over-count that pools answer). A pool is one cell where the
/// scope's cells are counted.
#[test]
fn pools_join_through_a_shared_cell_and_belong_to_their_instant() {
    let cells: Vec<String> = (0..20).map(|k| format!("c{k:02}")).collect();
    let history = |declarations: Vec<(String, &'static str, &'static str, Record)>| {
        let mut records = vec![record("warm", "2026-09-01T09:00:00", "lead", claim())];
        for (k, cell) in cells.iter().enumerate() {
            records.push(record(&format!("e{k:02}"), "2026-09-02T09:00:00", "lead", observed(cell, "family", "2")));
        }
        records.extend(declarations);
        written("pjoin", &records)
    };
    let names = |range: std::ops::Range<usize>| cells[range].iter().map(String::as_str).collect::<Vec<_>>();
    let first = record("first", "2026-09-03T09:00:00", "lead", pool(&names(0..10)));
    let second = record("second", "2026-09-03T10:00:00", "lead", pool(&names(9..20)));

    let apart = read(&history(vec![]), None).expect("a tree");
    let forward = read(&history(vec![first.clone(), second.clone()]), None).expect("a tree");
    let backward = read(&history(vec![second.clone(), first.clone()]), None).expect("a tree");
    assert_eq!(forward.pools, backward.pools, "the order of the declarations changed the pools");
    assert_eq!(forward.pools.len(), 1, "c09 is in both, so the two pools are one");
    assert_eq!(forward.pools[0].cells.len(), 20, "the joined pool holds every cell");
    assert_eq!(forward.pools[0].names.len(), 2, "the joined pool keeps both names");
    assert_eq!(pool_log_ratios(&warm(&forward).evidence).len(), 1, "one pool is one tested cell");
    let prior = warm(&apart).prior.p;
    let one_ratio_of_2 = 2.0 * prior / (1.0 - prior);
    assert!((leaf_belief(&forward) - one_ratio_of_2 / (1.0 + one_ratio_of_2)).abs() < 1e-12, "one pool is one ratio");
    assert!(leaf_belief(&apart) > 0.999, "twenty cells that agree count as twenty: {}", leaf_belief(&apart));

    let dag = history(vec![first, second]);
    let before = read(&dag, Some("2026-09-03T08:00:00")).expect("a tree");
    assert_eq!(leaf_belief(&before), leaf_belief(&apart), "a reading before both declarations sees none");
    assert!(before.pools.is_empty());
    let between = read(&dag, Some("2026-09-03T09:30:00")).expect("a tree");
    assert_eq!(between.pools.len(), 1);
    assert_eq!(between.pools[0].cells.len(), 10, "a reading between them sees the first alone");
    assert!(leaf_belief(&between) > leaf_belief(&forward), "the second half counts apart until it is declared");

    let (dir, s) = scratch("pempty");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    assert!(append(&s, "none", "2026-09-02T09:00:00", "lead", &pool(&[])).is_err(), "no cells: written");
    let _ = std::fs::remove_dir_all(dir);
}

/// A parent generalizes no further than its parts. Its next cell is its rule over its parts' next cells, never over
/// their beliefs, and the rule is monotone: parts that are each no more general than they are believed give a parent
/// that is no more general than it is believed, in the interval and in the point of either mark. The guard is against
/// a parent stated about every system that reads 1 because one of its parts held on one system.
#[test]
fn a_parent_generalizes_no_further_than_its_parts() {
    let mut rng = Xorshift(0x2545f4914f6cdd1d);
    for n in 1..=4usize {
        for trial in 0..2000 {
            let believed: Vec<f64> = (0..n).map(|_| rng.next()).collect();
            let general: Vec<f64> = believed.iter().map(|b| b * rng.next()).collect();
            let intervals = |ps: &[f64]| ps.iter().map(|p| Interval::exact(*p)).collect::<Vec<_>>();
            for rule in [Rule::All, Rule::Any] {
                let (low, high) = frechet(rule, &intervals(&believed));
                let (next_low, next_high) = frechet(rule, &intervals(&general));
                assert!(next_low <= low + 1e-12 && next_high <= high + 1e-12, "n {n}, trial {trial}, {rule:?}");
                for mark in [Correlation::Independent, Correlation::Correlated] {
                    let p = point(rule, mark, &believed).expect("a marked parent has a point");
                    let next = point(rule, mark, &general).expect("a marked parent has a point");
                    assert!(next <= p + 1e-12, "n {n}, trial {trial}, {rule:?} {mark:?}: {next} above {p}");
                }
            }
        }
    }

    let parent = Record::Parent {
        says: "some home stays warm".into(),
        rule: Rule::Any,
        parts: vec!["warm".into()],
        correlation: Correlation::Correlated,
        delivers: 0,
    };
    let tree = read(
        &written(
            "pnext",
            &[
                record("warm", "2026-09-01T09:00:00", "lead", claim()),
                record("some", "2026-09-01T10:00:00", "lead", parent),
                record("e", "2026-09-02T09:00:00", "lead", observed("mild", "runs", "100")),
            ],
        ),
        None,
    )
    .expect("a tree");
    let some = &Weighed::of(tree.clone()).claims["some"];
    let (believed, next) = (some.belief, some.next);
    assert_eq!(believed.point, Some(leaf_belief(&tree)), "the parent's belief is its one part's");
    let general = generality(warm(&tree).prior.p, &warm(&tree).evidence).mean();
    assert_eq!(next, Interval::exact(general), "the parent's next cell is its one part's");
    assert!(general < leaf_belief(&tree) - 0.2, "one mild home of two cells: {general} against {}", leaf_belief(&tree));
}

/// A tuned mark discounts the prediction it names and no other, from its own instant on, and only if its writer is
/// trusted; the store does not write a mark that names no registered prediction, or that is dated before the
/// registration. The rating takes one downgrade for the marks.
#[test]
fn a_tuned_mark_discounts_its_prediction_from_its_own_instant() {
    let predicted = || Record::Prediction {
        on: on("mild", "runs"),
        rival: "chance".into(),
        held_if_claim: 800,
        held_if_rival: 100,
    };
    let held = || Record::Outcome { verdict: Verdict::Held, concerns: vec![] };
    let tuning = || Record::Tuning { reason: "the method was tuned in this cell".into() };
    let mut records = vec![
        record("warm", "2026-09-01T09:00:00", "lead", claim()),
        record("p", "2026-09-02T09:00:00", "lead", predicted()),
        record("q", "2026-09-02T09:05:00", "lead", predicted()),
        record("p", "2026-09-03T09:00:00", "lead", held()),
        record("q", "2026-09-03T09:00:00", "lead", held()),
    ];
    let blind = read(&written("blind", &records), None).expect("a tree");
    records.push(record("p", "2026-09-04T09:00:00", "assistant", tuning()));
    let dag = written("tuned", &records);
    let ratio_of = |tree: &Tree, id: &str| {
        ratio(warm(tree).evidence.iter().find(|e| e.id == id).expect("evidence")).expect("read").ln().exp()
    };
    let tuned = read(&dag, None).expect("a tree");
    assert!((ratio_of(&blind, "p") - 5.0).abs() < 1e-9, "8 rounds to 5");
    assert!((ratio_of(&tuned, "p") - 2.0).abs() < 1e-9, "one step toward 1 from 5 is 2");
    assert!((ratio_of(&tuned, "q") - 5.0).abs() < 1e-9, "q is not marked");
    assert!(grade(warm(&tuned)).to_string().contains("-tuned"), "the mark downgrades");
    assert!(!grade(warm(&blind)).to_string().contains("-tuned"), "no mark, no downgrade");
    let before = read(&dag, Some("2026-09-03T12:00:00")).expect("a tree");
    assert!((ratio_of(&before, "p") - 5.0).abs() < 1e-9, "a reading before the mark does not see it");
    let distrust = Trust::except([Actor::new("assistant".to_owned()).expect("an actor")]);
    let claims = reading::tree(&dag, None, &distrust).expect("a tree");
    assert!((ratio_of(&claims, "p") - 5.0).abs() < 1e-9, "an untrusted writer's mark is a claim and moves nothing");

    let (dir, s) = scratch("refused");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "p", "2026-09-02T09:00:00", "lead", &predicted()).expect("a prediction");
    for (case, name, when) in [
        ("a name with no prediction", "nothing", "2026-09-04T09:00:00"),
        ("a mark before its registration", "p", "2026-09-01T12:00:00"),
    ] {
        assert!(append(&s, name, when, "lead", &tuning()).is_err(), "{case}: the store wrote it");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// An indirect record's ratio is never farther from 1 than the ratio it would carry direct, on the side of 1 where it
/// was; a coarse ratio moves one step, two with a tuned mark, which the two marks add; so a test expected to move a
/// belief by some distance is expected to move it by no more with each mark. The guard is against a mark that adds
/// evidence where it should discount.
#[test]
fn an_indirect_mark_moves_a_ratio_toward_one_and_adds_to_a_tuned_mark() {
    let mut rng = Xorshift(0x9e3779b97f4a7c15);
    let indirect = |e: Evidence| Evidence { directness: Directness::Indirect, ..e };
    let mut cases: Vec<(String, Forecast, Outcome)> = LABELS
        .iter()
        .flat_map(|label| {
            let step = Step::written(label).expect("a label of the scale");
            [Outcome::Held, Outcome::Failed].map(|o| (format!("unstated {label}, {o:?}"), Forecast::Unstated(step), o))
        })
        .collect();
    for k in 0..400 {
        let (h, r) = (0.01 + 0.98 * rng.next(), 0.01 + 0.98 * rng.next());
        let forecast = Forecast::Stated { held_if_claim: h, held_if_rival: r };
        for outcome in [Outcome::Held, Outcome::Failed, Outcome::Runs { held: 1 + k % 5, failed: k % 3 }] {
            cases.push((format!("stated {h:.3} against {r:.3}, {outcome:?}"), forecast, outcome));
        }
    }
    for (case, forecast, outcome) in &cases {
        let direct = prediction("p", "mild", "g", *forecast, *outcome, Tuning::Blind);
        let tuned = prediction("p", "mild", "g", *forecast, *outcome, Tuning::Tuned);
        let ln = |e: &Evidence| ratio(e).expect("read").ln();
        let (plain, once, twice) = (ln(&direct), ln(&indirect(direct.clone())), ln(&indirect(tuned.clone())));
        assert!(once.abs() <= plain.abs() + 1e-12 && once * plain >= 0.0, "{case}: indirect {once}, direct {plain}");
        assert!(twice.abs() <= ln(&tuned).abs() + 1e-12 && twice * plain >= 0.0, "{case}: both {twice}");
        assert!(twice.abs() <= once.abs() + 1e-12, "{case}: a second mark moved the ratio away from 1");
        if let Forecast::Unstated(step) = forecast {
            assert_eq!(once, step.toward_one(1).ratio().ln(), "{case}: one step");
            assert_eq!(twice, step.toward_one(2).ratio().ln(), "{case}: two marks, two steps");
        }
    }
    for _ in 0..2000 {
        let (h, r, p) = (0.01 + 0.98 * rng.next(), 0.01 + 0.98 * rng.next(), 0.02 + 0.96 * rng.next());
        let moved: Vec<f64> = (0..3).map(|steps| movement(p, h, r, steps)).collect();
        assert!(moved[1] <= moved[0] + 1e-12 && moved[2] <= moved[1] + 1e-12, "belief {p}, {h:.3} against {r:.3}");
    }
}

/// Marking a record indirect leaves the claim's tested pools and its next cell exactly as they are with the record
/// left out, and moves its belief from where the record put it toward where the record left out puts it, never past.
/// So a mark never adds a pool that has no direct evidence, never lifts the next cell above what the other records
/// give, and marking the only record in a cell removes that cell from the tested pools. The guard is against a
/// stand-in cell that counts as a trial of the claim.
#[test]
fn an_indirect_record_is_no_tested_pool_and_moves_belief_only_toward_the_record_left_out() {
    let mut rng = Xorshift(0x1234_5678_9abc_def1);
    let cells = ["mild", "cold", "hot"];
    let pooled = |e: Evidence, pool: &str| Evidence { pool: pool.into(), ..e };
    for k in 0..600 {
        let label = |rng: &mut Xorshift| LABELS[(rng.next() * LABELS.len() as f64) as usize % LABELS.len()];
        let base: Vec<Evidence> = (0..k % 4)
            .map(|j| {
                let cell = cells[(rng.next() * 3.0) as usize % 3];
                let group = format!("g{}", (rng.next() * 3.0) as usize % 3);
                pooled(reading(&format!("b{j}"), cell, &group, label(&mut rng)), if k % 2 == 0 { cell } else { "mild" })
            })
            .collect();
        let cell = cells[(rng.next() * 3.0) as usize % 3];
        let group = format!("g{}", (rng.next() * 3.0) as usize % 3);
        let stand_in = pooled(reading("r", cell, &group, label(&mut rng)), if k % 2 == 0 { cell } else { "mild" });
        let marked = Evidence { directness: Directness::Indirect, ..stand_in.clone() };
        let case = format!("case {k}: {base:?} and {stand_in:?}");

        let (unmarked, with_mark) = ([base.clone(), vec![stand_in]].concat(), [base.clone(), vec![marked]].concat());
        assert_eq!(tested_log_ratios(&with_mark), tested_log_ratios(&base), "{case}: tested pools");
        assert!(tested_log_ratios(&with_mark).len() <= tested_log_ratios(&unmarked).len(), "{case}: more pools");
        assert_eq!(generality(PRIOR, &with_mark), generality(PRIOR, &base), "{case}: generality");
        let (left_out, after, before) = (belief(PRIOR, &base), belief(PRIOR, &with_mark), belief(PRIOR, &unmarked));
        let (low, high) = (left_out.min(before), left_out.max(before));
        assert!(after >= low - 1e-12 && after <= high + 1e-12, "{case}: {left_out}, {after}, {before}");
    }

    let alone = [reading("a", "mild", "g1", "5"), reading("r", "hot", "g2", "20")];
    let marked_alone = [alone[0].clone(), Evidence { directness: Directness::Indirect, ..alone[1].clone() }];
    assert_eq!(tested_log_ratios(&alone).len(), 2, "two cells, two tested pools");
    assert_eq!(
        tested_log_ratios(&marked_alone).keys().copied().collect::<Vec<_>>(),
        ["mild"],
        "the only record of hot"
    );
}

/// A mark on a record in a store: it discounts that record and no other, from its own instant on and only for a reader
/// that trusts its writer, on a prediction (open or read), a reading or a paper; it adds to a tuned mark; it takes the
/// record's cell out of the tested pools unless another record there is direct; and the rating takes one
/// `-indirectness`. The store refuses a second mark, a mark on a name with no record, a mark dated before the
/// record's registration, and a mark on a claim, which names no cell.
#[test]
fn an_indirect_mark_discounts_its_record_from_its_own_instant() {
    let predicted = || Record::Prediction {
        on: on("mild", "runs"),
        rival: "chance".into(),
        held_if_claim: 800,
        held_if_rival: 100,
    };
    let held = || Record::Outcome { verdict: Verdict::Held, concerns: vec![] };
    let paper = Record::Paper {
        on: on("cold", "papers"),
        ratio: Step::written("20").expect("a coarse ratio"),
        scope: Scope::Same,
        concerns: vec![],
    };
    let indirect = || Record::Indirectness { reason: "a control stands in for the method".into() };
    let tuning = || Record::Tuning { reason: "the method was tuned in this cell".into() };
    let base = vec![
        record("warm", "2026-09-01T09:00:00", "lead", claim()),
        record("p", "2026-09-02T09:00:00", "lead", predicted()),
        record("open", "2026-09-02T09:05:00", "lead", predicted()),
        record("r", "2026-09-02T09:10:00", "lead", observed("cold", "g2", "5")),
        record("z", "2026-09-02T09:15:00", "lead", paper),
        record("p", "2026-09-03T09:00:00", "lead", held()),
    ];
    let direct = read(&written("direct", &base), None).expect("a tree");
    let ratio_of = |tree: &Tree, id: &str| {
        ratio(warm(tree).evidence.iter().find(|e| e.id == id).expect("evidence")).map(|r| r.ln().exp())
    };
    let pools =
        |tree: &Tree| tested_log_ratios(&warm(tree).evidence).keys().map(|k| (*k).to_owned()).collect::<Vec<_>>();
    assert_eq!(pools(&direct), ["cold", "mild"], "p and open are in mild, r and z in cold");
    assert!(!grade(warm(&direct)).to_string().contains("-indirectness"), "no mark, no downgrade");
    assert!((ratio_of(&direct, "p").expect("read") - 5.0).abs() < 1e-9, "8 rounds to 5");

    let steps = [
        ("p", 2.0, vec!["cold"], "a prediction after its outcome: 5 reads 2, and mild has no direct record left"),
        ("r", 2.0, vec!["cold"], "a reading: 5 reads 2; z is direct and keeps cold tested"),
        ("z", 5.0, vec![], "a paper of the claim's scope: 20 reads 5; no direct record is left"),
    ];
    let mut records = base.clone();
    for (n, (id, expected, expected_pools, case)) in steps.iter().enumerate() {
        let when = ["2026-09-04T09:00:00", "2026-09-04T09:01:00", "2026-09-04T09:02:00"][n];
        records.push(record(id, when, "assistant", indirect()));
        let dag = written("marked", &records);
        let tree = read(&dag, None).expect("a tree");
        assert!((ratio_of(&tree, id).expect("read") - expected).abs() < 1e-9, "{case}: {:?}", ratio_of(&tree, id));
        let pools_now = pools(&tree);
        assert_eq!(pools_now, *expected_pools, "{case}: tested pools");
        assert!(grade(warm(&tree)).to_string().contains("-indirectness"), "{case}: the rating");
        let before = read(&dag, Some("2026-09-03T12:00:00")).expect("a tree");
        assert_eq!(ratio_of(&before, id), ratio_of(&direct, id), "{case}: a reading before the mark does not see it");
        assert_eq!(pools(&before), pools(&direct), "{case}: nor its pools");
        let distrust = Trust::except([Actor::new("assistant".to_owned()).expect("an actor")]);
        let claims = reading::tree(&dag, None, &distrust).expect("a tree");
        assert_eq!(ratio_of(&claims, id), ratio_of(&direct, id), "{case}: an untrusted mark is a claim");
        assert_eq!(pools(&claims), pools(&direct), "{case}: and moves no pool");
    }
    assert_eq!(pools(&read(&written("all", &records), None).expect("a tree")), Vec::<String>::new(), "all marked");

    let mut both = base.clone();
    both.push(record("p", "2026-09-04T09:00:00", "lead", tuning()));
    both.push(record("p", "2026-09-04T09:01:00", "lead", indirect()));
    both.push(record("open", "2026-09-04T09:02:00", "lead", indirect()));
    let tree = read(&written("both", &both), None).expect("a tree");
    assert!((ratio_of(&tree, "p").expect("read") - 1.0).abs() < 1e-9, "5 moves two steps, to 1");
    assert_eq!(ratio_of(&tree, "open"), None, "an open test has no ratio yet");
    let open = warm(&tree).evidence.iter().find(|e| e.id == "open").expect("open");
    assert_eq!(open.steps(), 1, "but it is priced by the ratio it will carry");

    let (dir, s) = scratch("irefused");
    for (name, when, record) in [
        ("warm", "2026-09-01T09:00:00", claim()),
        ("p", "2026-09-02T09:00:00", predicted()),
        ("r", "2026-09-02T09:10:00", observed("cold", "g2", "5")),
    ] {
        append(&s, name, when, "lead", &record).expect("a record");
    }
    for (case, name, when) in [
        ("a name with no record", "nothing", "2026-09-04T09:00:00"),
        ("a mark before its registration", "p", "2026-09-01T12:00:00"),
        ("a mark on a claim", "warm", "2026-09-04T09:00:00"),
    ] {
        assert!(append(&s, name, when, "lead", &indirect()).is_err(), "{case}: the store wrote it");
    }
    for name in ["p", "r"] {
        append(&s, name, "2026-09-04T09:00:00", "lead", &indirect()).expect("a mark");
        assert!(append(&s, name, "2026-09-05T09:00:00", "lead", &indirect()).is_err(), "{name}: a second mark");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// A prediction marked uninformative carries a ratio of exactly 1 once it is read, whatever its forecast, its outcome
/// and its other marks. So the claim's belief, its generality, its tested pools and its rating are those of the store
/// where the prediction's outcome was never written, and the prediction's cell is no tested pool. The mark leaves the
/// outcome and the registrant's forecast in place, so the score of the marked prediction, and of every prediction
/// registered before its outcome, is unchanged. The mark reaches a reader from its own instant on and only if the
/// reader trusts its writer; an open prediction marked uninformative moves nothing. The store refuses a second mark, a
/// mark on a name with no record, a mark dated before the registration and a mark on a claim or a reading. The guard
/// is against a test that the rival would have passed too moving a belief.
#[test]
fn an_uninformative_prediction_moves_nothing_and_is_still_scored() {
    let predicted = |name: &str, cell: &str, held_if_claim: i64, held_if_rival: i64| {
        let on = On { claim: "warm".into(), cell: cell.into(), group: format!("g-{name}"), seeds: 4 };
        Record::Prediction { on, rival: "chance".into(), held_if_claim, held_if_rival }
    };
    let uninformative = || Record::Uninformativeness { reason: "a constant command meets the line too".into() };
    let indirect = || Record::Indirectness { reason: "a control stands in for the method".into() };
    let tuning = || Record::Tuning { reason: "the method was tuned in this cell".into() };
    let base = |outcome: Option<Record>| {
        let mut records = vec![
            record("warm", "2026-09-01T09:00:00", "lead", claim()),
            record("e", "2026-09-01T10:00:00", "lead", observed("mild", "e-runs", "5")),
            record("q", "2026-09-01T11:00:00", "lead", predicted("q", "mild", 700, 200)),
            record("p", "2026-09-02T09:00:00", "lead", predicted("p", "cold", 800, 100)),
        ];
        records.extend(outcome.map(|o| record("p", "2026-09-03T09:00:00", "lead", o)));
        records.push(record(
            "q",
            "2026-09-03T10:00:00",
            "lead",
            Record::Outcome { verdict: Verdict::Held, concerns: vec![] },
        ));
        records
    };
    let outcomes = [
        ("held", Record::Outcome { verdict: Verdict::Held, concerns: vec![] }),
        ("failed", Record::Outcome { verdict: Verdict::Failed, concerns: vec![] }),
        ("three of four", Record::Count { held: 3, failed: 1, concerns: vec![] }),
    ];
    let general = |tree: &Tree| generality(warm(tree).prior.p, &warm(tree).evidence);
    let pools =
        |tree: &Tree| tested_log_ratios(&warm(tree).evidence).keys().map(|k| (*k).to_owned()).collect::<Vec<_>>();
    let ratio_of = |tree: &Tree, id: &str| ratio(warm(tree).evidence.iter().find(|e| e.id == id).expect("evidence"));
    let without = read(&written("ubase", &base(None)), None).expect("a tree");
    for (case, outcome) in outcomes {
        let plain = read(&written("uplain", &base(Some(outcome.clone()))), None).expect("a tree");
        for (marks, extra) in [("alone", vec![]), ("tuned and indirect", vec![tuning(), indirect()])] {
            let mut records = base(Some(outcome.clone()));
            for (n, mark) in extra.into_iter().enumerate() {
                records.push(record("p", ["2026-09-04T09:00:00", "2026-09-04T09:01:00"][n], "lead", mark));
            }
            records.push(record("p", "2026-09-04T09:05:00", "assistant", uninformative()));
            let dag = written("umarked", &records);
            let tree = read(&dag, None).expect("a tree");
            let case = format!("{case}, {marks}");
            assert_eq!(ratio_of(&tree, "p").map(|r| r.ln()), Some(0.0), "{case}: a ratio of exactly 1");
            assert!((leaf_belief(&tree) - leaf_belief(&without)).abs() < 1e-12, "{case}: belief");
            assert_eq!(general(&tree), general(&without), "{case}: generality");
            assert_eq!(pools(&tree), pools(&without), "{case}: tested pools");
            assert_eq!(pools(&tree), ["mild"], "{case}: cold has no informative record");
            assert_eq!(grade(warm(&tree)).to_string(), grade(warm(&without)).to_string(), "{case}: rating");
            let p = warm(&tree).evidence.iter().find(|e| e.id == "p").expect("p");
            assert!(matches!(&p.source, Source::Prediction(q) if q.outcome != Outcome::Open), "{case}: outcome kept");
            let (marked, unmarked) = (scored(&tree), scored(&plain));
            assert!(unmarked.iter().any(|s| s.id == "p"), "{case}: p is scored");
            assert_eq!(marked, unmarked, "{case}: the score");

            let before = read(&dag, Some("2026-09-03T12:00:00")).expect("a tree");
            assert_eq!(ratio_of(&before, "p"), ratio_of(&plain, "p"), "{case}: a reading before the marks");
            let distrust = Trust::except([Actor::new("assistant".to_owned()).expect("an actor")]);
            let claims = reading::tree(&dag, None, &distrust).expect("a tree");
            assert!(ratio_of(&claims, "p").is_some_and(|r| r.ln() != 0.0 || marks != "alone"), "{case}: untrusted");
        }
    }

    let mut open = base(None);
    open.push(record("p", "2026-09-04T09:00:00", "lead", uninformative()));
    let tree = read(&written("uopen", &open), None).expect("a tree");
    assert_eq!(ratio_of(&tree, "p"), None, "an open test has no ratio");
    assert!((leaf_belief(&tree) - leaf_belief(&without)).abs() < 1e-12, "an open mark moves nothing");

    let (dir, s) = scratch("urefused");
    for (name, when, record) in [
        ("warm", "2026-09-01T09:00:00", claim()),
        ("p", "2026-09-02T09:00:00", predicted("p", "cold", 800, 100)),
        ("r", "2026-09-02T09:10:00", observed("cold", "g2", "5")),
    ] {
        append(&s, name, when, "lead", &record).expect("a record");
    }
    for (case, name, when) in [
        ("a name with no record", "nothing", "2026-09-04T09:00:00"),
        ("a mark before its registration", "p", "2026-09-01T12:00:00"),
        ("a mark on a claim", "warm", "2026-09-04T09:00:00"),
        ("a mark on a reading", "r", "2026-09-04T09:00:00"),
    ] {
        assert!(append(&s, name, when, "lead", &uninformative()).is_err(), "{case}: the store wrote it");
    }
    append(&s, "p", "2026-09-04T09:00:00", "lead", &uninformative()).expect("a mark");
    assert!(append(&s, "p", "2026-09-05T09:00:00", "lead", &uninformative()).is_err(), "a second mark");
    append(&s, "p", "2026-09-06T09:00:00", "lead", &Record::Outcome { verdict: Verdict::Failed, concerns: vec![] })
        .expect("an outcome after the mark: the mark names the registration, not the result");
    let _ = std::fs::remove_dir_all(dir);
}

/// A claim said of most of its scope, read on one pool for each of `ratios`.
fn most(prior: f64, ratios: &[&str]) -> Leaf {
    let evidence =
        ratios.iter().enumerate().map(|(k, r)| reading(&format!("e{k}"), &format!("cell-{k}"), "runs", r)).collect();
    Leaf {
        prior: Prior { p: prior, by: "lead".into(), why: "no evidence yet".into() },
        cells: vec!["cell-0".into()],
        reach: Reach::Most,
        evidence,
    }
}

/// A claim said of most of its scope is a statement about a share, and each pool is one draw from it. With nothing read
/// it is its prior, and a pool with a ratio of 1 leaves it there. Its belief and its next pool are the integrals they are
/// defined as. The belief mirrors: every ratio and the prior turned round, in any order, give one minus it. One pool,
/// however decisive, multiplies its odds by less than 3. The belief expected after a test is the belief before it, and
/// the expected movement weighs the two movements by the chance of each outcome. Forty pools that all hold weakly bring
/// the next one near certain, where the Beta under a low prior stays below one half. The guard is against a claim about
/// most systems that reads as certain because it held often, however often it failed as well.
#[test]
fn a_claim_about_most_of_its_scope_weighs_its_failures() {
    let inverse = |r: &str| r.strip_prefix("1/").map_or_else(|| format!("1/{r}"), str::to_owned);
    let mixed = ["5", "1/2", "2", "1/20", "100", "1/5", "20"];
    let cases: [(&str, Vec<&str>); 5] = [
        ("nothing read", vec![]),
        ("one held", vec!["100"]),
        ("a mixture", mixed.to_vec()),
        ("forty that held", vec!["5"; 40]),
        ("half of forty", ["100", "1/100"].repeat(20)),
    ];
    for prior in [0.05, 0.35, 0.5, 0.9] {
        for (case, ratios) in &cases {
            let claim = most(prior, ratios);
            let p = held(&claim);
            // The definition, by the midpoint rule: shares evenly likely within each half, the upper half with the prior.
            let steps = 20_000;
            let (mut below, mut above, mut mean) = (0.0, 0.0, 0.0);
            for k in 0..steps {
                let t = (f64::from(k) + 0.5) / f64::from(steps);
                let seen: f64 = ratios
                    .iter()
                    .map(|r| {
                        let r = Step::written(r).expect("a coarse ratio").ratio();
                        (t * r + 1.0 - t) / (1.0 + r)
                    })
                    .product();
                let weight = if t > 0.5 { prior * seen } else { (1.0 - prior) * seen };
                *(if t > 0.5 { &mut above } else { &mut below }) += weight;
                mean += t * weight;
            }
            let (defined, share) = (above / (above + below), mean / (above + below));
            assert!((p - defined).abs() < 1e-6, "{case} at {prior}: {p}, by its definition {defined}");
            let chance = next(&claim);
            assert_eq!(chance, here(&claim, &claim.evidence), "{case} at {prior}: a test's pool is the next pool");
            assert!(
                (chance - share).abs() < 1e-6,
                "{case} at {prior}: the next pool {chance}, by its definition {share}"
            );

            let mut blank = ratios.clone();
            blank.insert(ratios.len() / 2, "1");
            assert!((held(&most(prior, &blank)) - p).abs() < 1e-12, "{case} at {prior}: a ratio of 1 moved it");
            let turned: Vec<String> = ratios.iter().rev().map(|r| inverse(r)).collect();
            let turned: Vec<&str> = turned.iter().map(String::as_str).collect();
            assert!((held(&most(1.0 - prior, &turned)) - (1.0 - p)).abs() < 1e-9, "{case} at {prior}: its mirror");

            // A test whose probabilities stand in a coarse ratio in both outcomes: 5/6 and 1/6 are 5 and 1/5.
            let (h, r) = (5.0 / 6.0, 1.0 / 6.0);
            let after = |more: &str| {
                let mut read = ratios.clone();
                read.push(more);
                held(&most(prior, &read))
            };
            let line_holds = chance * h + (1.0 - chance) * r;
            let (up, down) = (after("5"), after("1/5"));
            assert!(
                (line_holds * up + (1.0 - line_holds) * down - p).abs() < 1e-9,
                "{case} at {prior}: expected change"
            );
            let expected = line_holds * (up - p).abs() + (1.0 - line_holds) * (down - p).abs();
            assert!((moved(&claim, h, r, 0) - expected).abs() < 1e-9, "{case} at {prior}: its movement");
        }
        assert_eq!(held(&most(prior, &[])), prior, "nothing read, at {prior}");
        for r in LABELS {
            let odds = |p: f64| p / (1.0 - p);
            let factor = odds(held(&most(prior, &[r]))) / odds(prior);
            assert!(factor < 3.0 && factor > 1.0 / 3.0, "one pool of {r} at {prior} multiplies the odds by {factor}");
        }
    }
    let agreed = most(0.3, &["2"; 40]);
    assert!(next(&agreed) > 0.9, "forty of forty held: {}", next(&agreed));
    assert!(generality(0.3, &agreed.evidence).mean() < 0.5, "the Beta over the same pools");
    let half = most(0.35, &["100", "1/100"].repeat(20));
    assert!(held(&half) < 0.5, "twenty held and twenty failed: {}", held(&half));
    assert!(belief(0.35, &most(0.35, &["100", "100", "1/100"]).evidence) > 0.98, "the same pools added as log ratios");
}

/// The course of a belief ends at the belief, holds each piece of evidence that carries a ratio once, and is in the order
/// of their dates, for a claim read either way. A history made from a store's prints alone reads as the store does, and an
/// object that does not hash to its name is left out and counted.
#[test]
fn a_course_ends_at_the_belief_and_a_history_reads_from_its_prints() {
    let records = [
        record("warm", "2026-09-01T09:00:00", "lead", claim()),
        record("late", "2026-09-04T09:00:00", "lead", observed("mild", "g1", "20")),
        record("early", "2026-09-02T09:05:00", "lead", observed("cold", "g2", "1/5")),
        record("blank", "2026-09-03T09:05:00", "lead", observed("cold", "g3", "1")),
    ];
    let dag = written("course", &records);
    let tree = read(&dag, None).expect("a tree");
    for reach in [Reach::Tested, Reach::Most] {
        let leaf = Leaf { reach, ..warm(&tree).clone() };
        let steps = course(&leaf);
        assert_eq!(steps.iter().map(|m| m.evidence.id.as_str()).collect::<Vec<_>>(), ["early", "blank", "late"]);
        assert_eq!(steps.last().expect("a step").to, held(&leaf), "{reach:?}: the last step is the belief");
        assert!(
            steps.windows(2).all(|pair| pair[0].to == pair[1].from),
            "{reach:?}: a step begins where the last one ended"
        );
        assert_eq!(steps[1].from, steps[1].to, "{reach:?}: a ratio of 1 is a step that moves nothing");
    }

    let prints = || dag.held().map(|(name, object)| (*name, canonical_envelope(object).into_bytes()));
    let (again, left_out) = store::history(prints());
    assert_eq!((leaf_belief(&read(&again, None).expect("a tree")), left_out), (leaf_belief(&tree), 0));
    let last = dag.linearise().expect("an order").last().copied().expect("an object");
    let broken = prints().map(|(name, print)| (name, if name == last { b"no object".to_vec() } else { print }));
    assert_eq!(store::history(broken).1, 1, "the broken one is left out");
}

/// The mark that a claim is said of most of its scope changes how its belief and its next cell are read, from the mark's
/// instant on and only for a reader that trusts its writer; its tested pools and its rating stay. The store refuses a
/// second mark, a mark on a name with no record, on a parent claim, a prediction or a reading, and a mark dated before
/// the claim.
#[test]
fn a_most_mark_reads_the_pools_as_draws() {
    let mark = || Record::Most { reason: "it says most homes".into() };
    let base = || {
        vec![
            record("warm", "2026-09-01T09:00:00", "lead", claim()),
            record("a", "2026-09-02T09:00:00", "lead", observed("mild", "g1", "20")),
            record("b", "2026-09-02T09:05:00", "lead", observed("cold", "g2", "1/5")),
        ]
    };
    let mut records = base();
    records.push(record("warm", "2026-09-03T09:00:00", "assistant", mark()));
    let dag = written("most", &records);
    let without = read(&written("most", &base()), None).expect("a tree");
    let with = read(&dag, None).expect("a tree");
    let numbers = |tree: &Tree| Weighed::of(tree.clone()).claims["warm"].clone();
    let known = |tree: &Tree| numbers(tree).belief.point.expect("a leaf has a point");
    assert_eq!((warm(&without).reach, warm(&with).reach), (Reach::Tested, Reach::Most));
    assert_eq!(known(&without), leaf_belief(&without), "an unmarked claim adds its log ratios");
    assert_eq!(known(&with), held(warm(&with)));
    assert!(known(&with) < known(&without) - 0.1, "{} against {}", known(&with), known(&without));
    assert_eq!(numbers(&with).next.point, Some(next(warm(&with))), "the next cell is the expected share");
    assert_eq!(tested_log_ratios(&warm(&with).evidence), tested_log_ratios(&warm(&without).evidence), "the pools");
    assert_eq!(grade(warm(&with)), grade(warm(&without)), "the rating");
    assert_eq!(known(&read(&dag, Some("2026-09-02T12:00:00")).expect("a tree")), known(&without), "before the mark");
    let distrusting = Trust::except([Actor::new("assistant").expect("a name")]);
    assert_eq!(known(&reading::tree(&dag, None, &distrusting).expect("a tree")), known(&without), "an untrusted mark");

    let (dir, s) = scratch("mrefused");
    let parent = Record::Parent {
        says: "all of it".into(),
        rule: Rule::All,
        parts: vec!["warm".into()],
        correlation: Correlation::Correlated,
        delivers: 0,
    };
    let predicted =
        Record::Prediction { on: on("cold", "g3"), rival: "chance".into(), held_if_claim: 800, held_if_rival: 100 };
    for (name, when, record) in [
        ("warm", "2026-09-02T09:00:00", claim()),
        ("all", "2026-09-02T09:05:00", parent),
        ("p", "2026-09-02T09:10:00", predicted),
        ("r", "2026-09-02T09:15:00", observed("cold", "g2", "5")),
    ] {
        append(&s, name, when, "lead", &record).expect("a record");
    }
    for (case, name, when) in [
        ("a name with no record", "nothing", "2026-09-04T09:00:00"),
        ("a mark before the claim", "warm", "2026-09-01T12:00:00"),
        ("a mark on a parent", "all", "2026-09-04T09:00:00"),
        ("a mark on a prediction", "p", "2026-09-04T09:00:00"),
        ("a mark on a reading", "r", "2026-09-04T09:00:00"),
    ] {
        assert!(append(&s, name, when, "lead", &mark()).is_err(), "{case}: the store wrote it");
    }
    append(&s, "warm", "2026-09-04T09:00:00", "lead", &mark()).expect("a mark");
    assert!(append(&s, "warm", "2026-09-05T09:00:00", "lead", &mark()).is_err(), "a second mark");
    let _ = std::fs::remove_dir_all(dir);
}

/// A withdrawn prediction is as if it had never been registered, for every number: the belief, the generality, the
/// rating and the score are those of the store without it, whatever it had forecast, from the withdrawal's instant on
/// and only for a reader that trusts its writer. A test that was read is never withdrawn, and a withdrawn test is
/// never read: the store writes neither, so a failure cannot be withdrawn. The guard is against a withdrawal that
/// removes evidence.
#[test]
fn a_withdrawn_prediction_moves_nothing_and_a_read_one_is_not_withdrawn() {
    let predicted = |held_if_claim: i64, held_if_rival: i64| Record::Prediction {
        on: on("mild", "runs"),
        rival: "chance".into(),
        held_if_claim,
        held_if_rival,
    };
    let settled = |verdict| Record::Outcome { verdict, concerns: vec![] };
    let void = || Record::Void { reason: "the runs trained the wrong tree".into() };
    let base = vec![
        record("warm", "2026-09-01T09:00:00", "lead", claim()),
        record("q", "2026-09-02T09:00:00", "lead", predicted(800, 100)),
        record("q", "2026-09-03T09:00:00", "lead", settled(Verdict::Held)),
    ];
    let without = read(&written("vbase", &base), None).expect("a tree");
    for (held_if_claim, held_if_rival) in [(800, 100), (100, 800), (500, 500), (999, 1)] {
        let mut records = base.clone();
        records.push(record("p", "2026-09-02T10:00:00", "lead", predicted(held_if_claim, held_if_rival)));
        records.push(record("p", "2026-09-04T09:00:00", "assistant", void()));
        let dag = written("void", &records);
        let with = read(&dag, None).expect("a tree");
        let p = warm(&with).evidence.iter().find(|e| e.id == "p").expect("the withdrawn prediction is kept");
        assert!(matches!(&p.source, Source::Prediction(q) if q.outcome == Outcome::Void));
        assert_eq!(ratio(p), None, "a withdrawn prediction has no ratio");
        assert_eq!(leaf_belief(&with), leaf_belief(&without));
        let general = |tree: &Tree| generality(warm(tree).prior.p, &warm(tree).evidence);
        assert_eq!(general(&with), general(&without));
        assert_eq!(grade(warm(&with)).to_string(), grade(warm(&without)).to_string());
        assert_eq!(scored(&with).len(), scored(&without).len(), "a withdrawn forecast is not scored");
        let before = read(&dag, Some("2026-09-03T12:00:00")).expect("a tree");
        let open = warm(&before).evidence.iter().find(|e| e.id == "p").expect("p");
        assert!(matches!(&open.source, Source::Prediction(q) if q.outcome == Outcome::Open), "before, it is open");
        let distrust = Trust::except([Actor::new("assistant".to_owned()).expect("an actor")]);
        let claims = reading::tree(&dag, None, &distrust).expect("a tree");
        let kept = warm(&claims).evidence.iter().find(|e| e.id == "p").expect("p");
        assert!(matches!(&kept.source, Source::Prediction(q) if q.outcome == Outcome::Open), "an untrusted withdrawal");
    }

    let (dir, s) = scratch("vrefused");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "p", "2026-09-02T09:00:00", "lead", &predicted(800, 100)).expect("a prediction");
    append(&s, "q", "2026-09-02T09:00:00", "lead", &predicted(800, 100)).expect("a prediction");
    append(&s, "q", "2026-09-03T09:00:00", "lead", &settled(Verdict::Failed)).expect("an outcome");
    for (case, name, when) in [
        ("a name with no prediction", "nothing", "2026-09-04T09:00:00"),
        ("a withdrawal before its registration", "p", "2026-09-01T12:00:00"),
        ("a withdrawal of a prediction that failed", "q", "2026-09-04T09:00:00"),
    ] {
        assert!(append(&s, name, when, "lead", &void()).is_err(), "{case}: the store wrote it");
    }
    append(&s, "p", "2026-09-04T09:00:00", "lead", &void()).expect("a withdrawal");
    assert!(
        append(&s, "p", "2026-09-05T09:00:00", "lead", &settled(Verdict::Held)).is_err(),
        "an outcome after a withdrawal: the store wrote it"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// A launch of runs that test nothing, so that it needs no prediction.
fn launched() -> Record {
    Record::Run { group: "runs".into(), tests: vec![], command: "heat --house 3".into() }
}

fn said(words: &str) -> Said {
    Said::new(words).expect("words")
}

fn energy(value: f64, on: &str, replaces: Vec<Hash>) -> Record {
    let value = Real::new(value).expect("a finite number");
    Record::Measurement { of: Measure { quantity: said("energy"), value, unit: said("kWh"), on: said(on) }, replaces }
}

/// A copy of `store` in which `records` of the run `r` are written, each without the checks of `store::write`.
fn copy<'a>(store: &'a store::Store, records: &[Record]) -> Overlay<Declared, &'a store::Store> {
    let copy = Overlay::new(store);
    for record in records {
        let when = parse_iso("2026-09-02T09:00:00").expect("an instant");
        copy.append(event("r", when, "lead", record).expect("an event")).expect("a record");
    }
    copy
}

/// The tree of the copies of `store` joined in their order.
fn joined(store: &store::Store, copies: &[Overlay<Declared, &store::Store>]) -> Result<Tree, Error> {
    let all = Overlay::new(store);
    for copy in copies {
        sync(copy, &all, Sender::Keeper).expect("the copies join");
    }
    read(&all.held().expect("the join").dag, None)
}

fn ended(tree: &Tree) -> Option<&End> {
    match &tree.runs["r"].state {
        State::Going => None,
        State::Ended { end, .. } => Some(end),
    }
}

/// The measurements of the run `r` that stand, without the names of their objects, which hold what each was written over.
fn measured(tree: &Tree) -> Vec<(String, String, f64)> {
    let said = |m: &Measurement| (m.of.quantity.as_str().to_owned(), m.of.on.as_str().to_owned(), m.of.value.get());
    tree.runs["r"].measurements.iter().map(said).collect()
}

/// A run is going until its end is written. Ends written apart, in any order, read as the one that says most was seen, so a
/// run is never two things, and in one store an end never goes back to one that says less.
#[test]
fn a_run_is_going_or_ended_in_one_way() {
    let ends = [End::Lost(said("the machine is gone")), End::Well, End::Failed(said("the log was cut"))];
    let (dir, s) = scratch("ends");
    append(&s, "r", "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    assert_eq!(ended(&joined(&s, &[]).expect("a tree")), None);
    for order in permutations(&[0, 1, 2]) {
        for some in 1..=3 {
            let apart: Vec<_> = order[..some].iter().map(|k| copy(&s, &[Record::End(ends[*k].clone())])).collect();
            let most = order[..some].iter().max().expect("an end");
            assert_eq!(ended(&joined(&s, &apart).expect("a tree")), Some(&ends[*most]), "{:?}", &order[..some]);
        }
    }

    for (k, end) in ends.iter().enumerate() {
        let day = format!("2026-09-0{}T09:00:00", k + 2);
        append(&s, "r", &day, "watcher", &Record::End(end.clone())).expect("it says more");
        for less in &ends[..k] {
            let back = append(&s, "r", "2026-09-06T09:00:00", "lead", &Record::End(less.clone()));
            assert!(back.is_err(), "{end:?} went back to {less:?}");
        }
    }
    let dag = s.dag().expect("the history");
    for (when, end) in [
        ("2026-09-01T12:00:00", None),
        ("2026-09-02T12:00:00", Some(&ends[0])),
        ("2026-09-03T12:00:00", Some(&ends[1])),
    ] {
        assert_eq!(ended(&read(&dag, Some(when)).expect("a tree")), end, "{when}");
    }
    let distrust = Trust::except([Actor::new("watcher".to_owned()).expect("an actor")]);
    assert_eq!(ended(&reading::tree(&dag, None, &distrust).expect("a tree")), None, "an end is a result");

    for (case, run, when) in
        [("no launch", "none", "2026-09-07T09:00:00"), ("before its launch", "r", "2026-08-01T09:00:00")]
    {
        let end = Record::End(End::Failed(said("out of memory")));
        assert!(append(&s, run, when, "lead", &end).is_err(), "an end with {case}");
        assert!(append(&s, run, when, "lead", &energy(1.0, "house 3", vec![])).is_err(), "a measurement with {case}");
    }
    assert!(Said::new(" \n").is_none(), "a blank reason says nothing");
    let _ = std::fs::remove_dir_all(dir);
}

/// A measurement never changes: a corrected one is another object that names what it replaces, and an earlier instant reads
/// the number as it stood. One quantity has one number on one thing, so a second number that replaces nothing is refused,
/// and two corrections written apart are a conflict until one that has seen both.
#[test]
fn a_measurement_never_changes_and_a_correction_names_what_it_replaces() {
    let (dir, s) = scratch("measured");
    for run in ["r", "other"] {
        append(&s, run, "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    }
    let stands = |on: &str| store::standing(&s.dag().expect("the history"), "r", "energy", on).expect("they read");
    append(&s, "r", "2026-09-02T08:00:00", "lead", &energy(312.5, "house 3", vec![])).expect("a measurement");
    let first = stands("a house that is the only one, so that it need not be named");
    assert_eq!(first.len(), 1);
    append(&s, "r", "2026-09-02T08:00:00", "lead", &energy(290.0, "house 4", vec![])).expect("another house");
    assert_eq!((stands("house 3"), stands("house 5").len()), (first.clone(), 0));
    for (case, run, replaces) in [("replaces nothing", "r", vec![]), ("replaces another run's", "other", first.clone())]
    {
        let second = append(&s, run, "2026-09-03T09:00:00", "lead", &energy(310.0, "house 3", replaces));
        assert!(second.is_err(), "a number that {case}");
    }

    let apart = [310.0, 311.0].map(|value| copy(&s, &[energy(value, "house 3", first.clone())]));
    assert!(joined(&s, &apart).is_err(), "two corrections that did not see each other");
    for copy in &apart {
        copy.flush().expect("the store takes what a copy holds");
    }
    let both = stands("house 3");
    assert_eq!(both.len(), 2);
    append(&s, "r", "2026-09-04T09:00:00", "lead", &energy(309.0, "house 3", both)).expect("one that has seen both");

    let dag = s.dag().expect("the history");
    let house_3 = |when: Option<&str>| measured(&read(&dag, when).expect("a tree"))[0].2;
    assert_eq!((house_3(Some("2026-09-02T08:30:00")), house_3(None)), (312.5, 309.0));
    let now = read(&dag, None).expect("a tree");
    let replaced = &now.runs["r"].measurements[0].replaces;
    assert_eq!(replaced.len(), 2, "both corrections are kept");
    assert!(
        replaced.iter().all(|m| m.replaces.len() == 1 && m.replaces[0].object == first[0]),
        "and what they replaced"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// What is said of a run reads the same in whatever order it was written, and it moves no belief.
#[test]
fn the_order_of_what_is_said_of_a_run_changes_nothing() {
    let (dir, s) = scratch("order");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "a", "2026-09-01T09:00:00", "lead", &observed("mild", "runs", "5")).expect("a reading");
    append(&s, "r", "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    let before = read(&s.dag().expect("the history"), None).expect("a tree");
    let records = [
        energy(312.5, "house 3", vec![]),
        Record::End(End::Well),
        energy(290.0, "house 4", vec![]),
        energy(0.0, "the attic", vec![]),
    ];
    for order in permutations(&records) {
        let tree = joined(&s, &[copy(&s, &order)]).expect("a tree");
        let all = [("house 3", 312.5), ("house 4", 290.0), ("the attic", 0.0)];
        assert_eq!(measured(&tree), all.map(|(on, value)| ("energy".to_owned(), on.to_owned(), value)));
        assert_eq!(ended(&tree), Some(&End::Well));
        assert_eq!(leaf_belief(&tree), leaf_belief(&before));
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Writes `record` to `name` and answers its object's name.
fn object(s: &store::Store, name: &str, when: &str, record: &Record) -> Hash {
    let when = parse_iso(when).expect("an instant");
    store::write(s, event(name, when, "lead", record).expect("an event")).expect("a record")
}

fn chart(bars: &[(&str, Hash)]) -> Record {
    let bars = bars.iter().map(|(label, of)| (said(label), *of));
    Record::Chart { bars: NonEmpty::of(bars).expect("a bar") }
}

fn found(picture: Hash, claims: &[&str]) -> Record {
    Record::Finding {
        says: said("It used less energy."),
        claims: NonEmpty::of(claims.iter().map(|c| (*c).to_owned())).expect("a claim"),
        picture,
    }
}

fn story(sections: &[Hash]) -> Record {
    Record::Micropaper {
        title: said("The controller saves a seventh"),
        asks: said("Can it use less?"),
        sections: NonEmpty::of(sections.iter().copied()).expect("a section"),
        builds_on: vec![],
    }
}

fn section() -> Record {
    Record::Telling { heading: said("How"), words: said("We measured."), pictures: vec![] }
}

/// A drawing without the names of its objects, which depend on what each was written over.
fn shown(drawing: Drawing<'_>) -> String {
    let of = |n: Drawn<'_>| {
        let m = n.measurement;
        format!("{} {:?} {}", n.run, m.of, m.written.by)
    };
    match drawing {
        Drawing::Number { before, number, after } => format!("number {before} {} {after}", of(number)),
        Drawing::Bars(bars) => {
            bars.iter().map(|b| format!("bar {:?} {} {};", b.label, of(b.number), b.share)).collect()
        }
        Drawing::Apart(rows) => rows.iter().map(|(label, n)| format!("row {label:?} {};", of(*n))).collect(),
        Drawing::Film { run, film } => format!("film {run} {film:?}"),
        Drawing::Unread => "unread".to_owned(),
    }
}

/// A view depends only on the records it names: its drawing from a store equals its drawing from the measurements it
/// names, what replaced them, and their runs. A reader who does not trust the writer of a number reads no drawing of it.
#[test]
fn a_view_depends_only_on_what_it_names() {
    let write_named = |s: &store::Store| {
        for run in ["a", "b"] {
            append(s, run, "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
        }
        let first = object(s, "a", "2026-09-02T09:00:00", &energy(1.0, "house 3", vec![]));
        let second = object(s, "b", "2026-09-02T09:00:00", &energy(0.9, "house 3", vec![]));
        append(s, "b", "2026-09-04T09:00:00", "lead", &energy(0.8, "house 3", vec![second])).expect("a correction");
        (first, second)
    };
    let tree =
        |s: &store::Store, trust: &Trust| reading::tree(&s.dag().expect("it reads"), None, trust).expect("a tree");
    let (dir, whole) = scratch("view-whole");
    append(&whole, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    let (first, second) = write_named(&whole);
    append(&whole, "c", "2026-09-01T09:00:00", "lead", &launched()).expect("another run");
    for (run, on) in [("a", "house 4"), ("c", "house 3")] {
        append(&whole, run, "2026-09-03T09:00:00", "lead", &energy(7.0, on, vec![])).expect("another number");
    }
    append(&whole, "a", "2026-09-05T09:00:00", "lead", &Record::End(End::Well)).expect("an end");
    let view = object(&whole, "f", "2026-09-06T09:00:00", &chart(&[("thermostat", first), ("learned", second)]));
    let finding = object(&whole, "f", "2026-09-06T09:00:00", &found(view, &["warm"]));
    append(&whole, "m", "2026-09-06T09:00:00", "lead", &story(&[finding])).expect("a micropaper");
    let (only_dir, only) = scratch("view-named");
    write_named(&only);

    let all = tree(&whole, &Trust::default());
    let picture: &Picture = &all.micropapers["m"].findings.first.finding.picture;
    let named = tree(&only, &Trust::default());
    assert_eq!(shown(draw(picture, &all.runs)), shown(draw(picture, &named.runs)));
    assert!(shown(draw(picture, &all.runs)).contains("Real(0.8)"), "a corrected number is drawn as it stands");
    let distrust = Trust::except([Actor::new("lead".to_owned()).expect("an actor")]);
    assert_eq!(shown(draw(picture, &tree(&whole, &distrust).runs)), "unread", "a number is a result");
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_dir_all(only_dir);
}

/// Records added in another order give the same page: the finding, its views and parts, and the numbers they draw.
#[test]
fn records_added_in_another_order_give_the_same_page() {
    let (dir, s) = scratch("page-order");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "r", "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    let when = parse_iso("2026-09-02T09:00:00").expect("an instant");
    let apart = |name: &str, record: Record| {
        let copy = Overlay::new(&s);
        let object = copy.append(event(name, when, "lead", &record).expect("an event")).expect("a record");
        (copy, object)
    };
    let (measured, of) = apart("r", energy(312.5, "house 3", vec![]));
    let (number, quote) = apart("f", Record::Quote { before: "It used ".into(), of, after: " kWh".into() });
    let (bars, view) = apart("f", chart(&[("learned", of)]));
    let telling = Record::Telling { heading: said("How"), words: said("We measured."), pictures: vec![quote] };
    let (part, telling) = apart("m", telling);
    let (finding, object) = apart("f", found(view, &["warm"]));
    let (paper, _) = apart("m", story(&[object, telling]));
    let (end, _) = apart("r", Record::End(End::Well));
    let copies = [measured, number, bars, part, finding, paper, end];
    let page = |order: &[usize]| {
        let all = Overlay::new(&s);
        for k in order {
            sync(&copies[*k], &all, Sender::Keeper).expect("the copies join");
        }
        let tree = read(&all.held().expect("the join").dag, None).expect("a tree");
        let micropaper: &Micropaper = &tree.micropapers["m"];
        let pictures = micropaper.sections().flat_map(|section| match section {
            dialectic::record::Section::Finding(finding) => vec![&finding.picture],
            dialectic::record::Section::Telling(telling) => telling.pictures.iter().collect(),
        });
        let drawn: Vec<String> = pictures.map(|p| shown(draw(p, &tree.runs))).collect();
        format!("{micropaper:?} {drawn:?}")
    };
    let first = page(&[0, 1, 2, 3, 4, 5, 6]);
    for order in permutations(&[0, 1, 2, 3, 4, 5, 6]) {
        assert_eq!(page(&order), first, "{order:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// A finding whose claim is believed otherwise than when its words were written says so, with both beliefs, whether a
/// newer result or a later record about an old one moved it.
#[test]
fn a_finding_says_what_was_believed_when_it_was_written() {
    let (dir, s) = scratch("believed");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "a", "2026-09-01T09:00:00", "lead", &observed("mild", "runs", "5")).expect("a reading");
    append(&s, "r", "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    let of = object(&s, "r", "2026-09-02T09:00:00", &energy(1.0, "house 3", vec![]));
    let view = object(&s, "f", "2026-09-03T09:00:00", &chart(&[("learned", of)]));
    let finding = object(&s, "f", "2026-09-03T09:00:00", &found(view, &["warm"]));
    append(&s, "m", "2026-09-03T09:00:00", "lead", &story(&[finding])).expect("a micropaper");
    let shifted = || {
        let read = Weighed::of(read(&s.dag().expect("the history"), None).expect("a tree"));
        let since = &read.micropapers[0].sections[0];
        let both = since.shifted.iter().map(|s| (s.then.point, s.now.point)).collect::<Vec<_>>();
        (both, since.newer.is_some())
    };
    assert_eq!(shifted(), (vec![], false), "as written");
    let reason = Record::Indirectness { reason: "a bench".into() };
    append(&s, "a", "2026-09-04T09:00:00", "lead", &reason).expect("a mark");
    let (both, newer) = shifted();
    assert!(!newer, "a mark is no newer evidence");
    let [(Some(then), Some(now))] = both[..] else { panic!("one claim moved: {both:?}") };
    assert!(then > now, "it was {then} and is {now}");
    let read = Weighed::of(read(&s.dag().expect("the history"), None).expect("a tree"));
    assert_eq!(read.micropapers[0].fallen(), 1, "a belief that fell by more than five points is counted");
    let _ = std::fs::remove_dir_all(dir);
}

/// The numbers that an open test shows for a yes and for a no are those that the store reads once its outcome is
/// written, also where its runs have counted already and where it carries a mark.
#[test]
fn an_open_test_says_what_its_outcome_will_make_of_the_belief() {
    for (case, group, marked) in
        [("fresh runs", "others", false), ("runs that counted", "runs", false), ("a marked test", "others", true)]
    {
        let read_after = |verdict: Option<Verdict>| {
            let predicted = Record::Prediction {
                on: on("mild", group),
                rival: "chance".into(),
                held_if_claim: 800,
                held_if_rival: 300,
            };
            let mut records = vec![
                record("warm", "2026-09-01T09:00:00", "lead", claim()),
                record("a", "2026-09-01T10:00:00", "lead", observed("mild", "runs", "5")),
                record("p", "2026-09-02T09:00:00", "lead", predicted),
            ];
            let tuned = Record::Tuning { reason: "the method was tuned in this cell".into() };
            records.extend(marked.then(|| record("p", "2026-09-02T10:00:00", "lead", tuned)));
            let outcome = verdict.map(|verdict| Record::Outcome { verdict, concerns: vec![] });
            records.extend(outcome.map(|outcome| record("p", "2026-09-03T09:00:00", "lead", outcome)));
            Weighed::of(read(&written("after", &records), None).expect("a tree"))
        };
        let belief = |verdict| read_after(Some(verdict)).claims["warm"].belief.low;
        let after = read_after(None).tests[0].first.after;
        assert_eq!((after.held, after.failed), (belief(Verdict::Held), belief(Verdict::Failed)), "{case}");
    }
}

/// What is new is the difference of two readings: nothing between a reading and itself, and for a reader who has seen
/// nothing, each micropaper, and each claim whose belief is no longer the one it was stated with.
#[test]
fn what_is_new_is_the_difference_of_two_readings() {
    let (dir, s) = scratch("news");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "r", "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    let of = object(&s, "r", "2026-09-02T09:00:00", &energy(1.0, "house 3", vec![]));
    let view = object(&s, "f", "2026-09-03T09:00:00", &chart(&[("learned", of)]));
    let finding = object(&s, "f", "2026-09-03T09:00:00", &found(view, &["warm"]));
    append(&s, "m", "2026-09-03T09:00:00", "lead", &story(&[finding])).expect("a micropaper");
    append(&s, "a", "2026-09-04T09:00:00", "lead", &observed("mild", "runs", "5")).expect("a reading");
    append(&s, "b", "2026-09-05T09:00:00", "lead", &observed("cold", "others", "1/2")).expect("a reading");
    let dag = s.dag().expect("the history");
    let at = |when| Weighed::of(read(&dag, when).expect("a tree"));
    let (story, held, now) = (at(Some("2026-09-03T09:00:00")), at(Some("2026-09-04T09:00:00")), at(None));
    assert!(News::of(Some(&now), &now).is_empty());
    let belief = |read: &Weighed| read.claims["warm"].belief.low;
    for (case, then, papers, was) in [
        ("nothing seen", None, 1, 0.3),
        ("the story seen", Some(&story), 0, belief(&story)),
        ("the first result seen", Some(&held), 0, belief(&held)),
    ] {
        let news = News::of(then, &now);
        assert_eq!(news.micropapers.len(), papers, "{case}");
        assert_eq!((news.moved[0].was, news.moved[0].now), (was, belief(&now)), "{case}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// A record that arrives after a person looked is new, whatever its date: what they saw is the records below the heads of
/// the store as it was read, and not an instant.
#[test]
fn a_record_with_an_early_date_that_arrives_late_is_new() {
    let (dir, s) = scratch("late");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "r", "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    let of = object(&s, "r", "2026-09-02T09:00:00", &energy(1.0, "house 3", vec![]));
    append(&s, "b", "2026-09-05T09:00:00", "lead", &observed("cold", "others", "1/2")).expect("a reading");
    let looked = s.dag().expect("the history").tips();
    let view = object(&s, "f", "2026-09-03T09:00:00", &chart(&[("learned", of)]));
    let finding = object(&s, "f", "2026-09-03T09:00:00", &found(view, &["warm"]));
    append(&s, "m", "2026-09-03T09:00:00", "lead", &story(&[finding])).expect("a micropaper");
    append(&s, "a", "2026-09-04T09:00:00", "lead", &observed("mild", "runs", "5")).expect("a reading");
    let dag = s.dag().expect("the history");
    let of = |dag: &store::History| Weighed::of(read(dag, None).expect("a tree"));
    let news = |heads| News::of(Some(&of(&store::below(&dag, heads))), &of(&dag));
    let late = news(looked);
    assert_eq!(late.micropapers, ["m"]);
    assert_eq!(late.moved.iter().map(|change| change.claim.as_str()).collect::<Vec<_>>(), ["warm"]);
    assert!(news(dag.tips()).is_empty(), "the store below all of its heads is the store");
    let _ = std::fs::remove_dir_all(dir);
}

/// A finding with no claim the store holds cannot be written, and neither can a micropaper with no finding.
#[test]
fn a_finding_rests_on_claims_that_the_store_holds() {
    let (dir, s) = scratch("finding-claims");
    append(&s, "warm", "2026-09-01T09:00:00", "lead", &claim()).expect("a claim");
    append(&s, "r", "2026-09-01T09:00:00", "lead", &launched()).expect("a launch");
    let of = object(&s, "r", "2026-09-02T09:00:00", &energy(1.0, "house 3", vec![]));
    let view = object(&s, "f", "2026-09-03T09:00:00", &chart(&[("learned", of)]));
    for (case, claims, when) in [
        ("a claim the store lacks", &["cold"][..], "2026-09-04T09:00:00"),
        ("one claim it holds and one it lacks", &["warm", "cold"], "2026-09-04T09:00:00"),
        ("a claim named twice", &["warm", "warm"], "2026-09-04T09:00:00"),
        ("a claim written after it", &["warm"], "2026-08-01T09:00:00"),
    ] {
        assert!(append(&s, "f", when, "lead", &found(view, claims)).is_err(), "{case}");
    }
    let finding = object(&s, "f", "2026-09-04T09:00:00", &found(view, &["warm"]));
    let told = object(&s, "m", "2026-09-04T09:00:00", &section());
    for (case, sections) in [("only a section that tells", &[told][..]), ("a view as a section", &[finding, view])] {
        assert!(append(&s, "m", "2026-09-05T09:00:00", "lead", &story(sections)).is_err(), "{case}");
    }
    let before = append(&s, "m", "2026-08-01T09:00:00", "lead", &story(&[finding]));
    assert!(before.is_err(), "a micropaper dated before the claim of its finding");
    for name in ["m", "n"] {
        append(&s, name, "2026-09-05T09:00:00", "lead", &story(&[told, finding])).expect("one finding in two stories");
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// The schema a store is opened at is pinned by its name, the SHA-256 of its text, and every event and register of the
/// first schema stores were written at is in it unchanged. Changing an event's fields would leave every store already
/// written unreadable, so a change of schema is new events in a new text that keeps every old event unchanged
/// (docs/design.typ, "Records in a store").
#[test]
fn the_schema_keeps_every_event_stores_were_written_at() {
    let first_text = include_str!("schema_first.py");
    let first = Declaration::admit(first_text).expect("the first schema is admitted");
    assert_eq!(
        first.name().to_hex(),
        "ad7ae9ea73940a49970d776073be3390c08e22486b0b073d41166a83fa4bf5b1",
        "the fixture is not the first schema's text"
    );
    let old = Form::parse(first_text).expect("the first schema parses");
    let new = Form::parse(&dialectic::schema::form().print()).expect("the schema parses as its text prints it");
    for event in &old.events {
        assert!(new.events.contains(event), "the event {} changed or is gone", event.name);
    }
    for register in &old.registers {
        assert!(new.registers.contains(register), "the register {} changed or is gone", register.name);
    }
    let name = dialectic::schema::declaration().name().to_hex();
    assert_eq!(
        name, "0f4db8af849de9df7550d8b72be241950e5e7cb3e1becc5a1327f29281727912",
        "the schema's text changed; the old events must still be in it"
    );
}

/// A claim tested directly, delivering `delivers` thousandths to the goal if it holds.
fn delivering(prior: i64, delivers: i64) -> Record {
    Record::Claim {
        says: "a claim".into(),
        prior,
        why: "a test".into(),
        cells: vec!["mild".into()],
        rivals: vec!["chance".into()],
        delivers,
    }
}

fn serving(child: &str, parent: &str, weight: i64) -> Record {
    Record::Serve { child: child.into(), parent: parent.into(), weight }
}

fn proposing(cost: i64, works: i64, tests: &[(&str, i64, i64)], lifts: &[(&str, i64)], requires: &[&str]) -> Record {
    Record::Proposal {
        intent: "an action".into(),
        cost,
        tests: tests.iter().map(|(c, a, b)| ((*c).to_owned(), *a, *b)).collect(),
        adopts: vec![],
        lifts: lifts.iter().map(|(c, d)| ((*c).to_owned(), *d)).collect(),
        requires: requires.iter().map(|r| (*r).to_owned()).collect(),
        works,
    }
}

/// A store with the goal `top`, which delivers all, and the claims `side`, `leaf` and `other`, which the goal does not
/// name; `edges` are written after them, then `rest`.
fn goal_store(label: &str, edges: Vec<Record>, rest: Vec<(&'static str, Record)>) -> Arc<store::History> {
    let goal =
        Record::Goal { term: goal(Rule::All, vec![mk_ref("top".to_owned()).expect("a ref")], None).expect("a goal") };
    let mut records = vec![
        record("top", "2026-01-01T00:00:00", "lead", delivering(500, 1000)),
        record("side", "2026-01-01T00:01:00", "lead", delivering(500, 0)),
        record("leaf", "2026-01-01T00:01:10", "lead", delivering(400, 0)),
        record("other", "2026-01-01T00:01:20", "lead", delivering(300, 0)),
        record("goal", "2026-01-01T00:02:00", "lead", goal),
    ];
    for (i, edge) in edges.into_iter().enumerate() {
        let name =
            if let Record::Serve { child, parent, .. } = &edge { format!("{child}>{parent}") } else { format!("e{i}") };
        records.push((name, "2026-01-02T00:00:00", "lead", edge));
    }
    for (name, rest) in rest {
        records.push((name.to_owned(), "2026-01-03T00:00:00", "lead", rest));
    }
    written(label, &records)
}

/// Serving moves usefulness and nothing else: it leaves the goal's value, every belief and the usefulness of every claim
/// that is not below the parent unchanged. A claim that serves nothing and is not reached by the goal has usefulness
/// 0. A child's pull through one parent is at most the parent's usefulness, and a chain pulls less at each step.
#[test]
fn serving_moves_usefulness_and_nothing_else() {
    let weighed = |label, edges| Weighed::of(read(&goal_store(label, edges, vec![]), None).expect("a tree"));
    let usefulness = |read: &Weighed, name: &str| read.claims[name].usefulness;
    let beliefs = |read: &Weighed| read.claims.values().map(|n| n.belief).collect::<Vec<_>>();
    let apart = weighed("apart", vec![]);
    for name in ["side", "leaf", "other"] {
        assert_eq!(usefulness(&apart, name), 0.0, "{name} serves nothing and the goal does not reach it");
    }
    for weight in [100, 500, 1000] {
        let edges = vec![serving("side", "top", weight), serving("leaf", "side", weight)];
        let served = weighed("served", edges);
        let w = weight as f64 / 1000.0;
        assert_eq!(served.goal, apart.goal, "weight {weight}: serving moved the goal");
        assert_eq!(beliefs(&served), beliefs(&apart), "weight {weight}: a belief moved");
        for name in ["top", "other"] {
            assert_eq!(
                usefulness(&served, name),
                usefulness(&apart, name),
                "weight {weight}: {name} is not below the edge"
            );
        }
        let (top, side, leaf) = (usefulness(&served, "top"), usefulness(&served, "side"), usefulness(&served, "leaf"));
        assert!(side > 0.0 && side <= top + 1e-12, "weight {weight}: side pulls {side} from {top}");
        assert!((side - w * top).abs() < 1e-12, "weight {weight}: side pulls {side}, not {}", w * top);
        assert!(leaf > 0.0 && leaf <= side + 1e-12, "weight {weight}: leaf pulls {leaf} from {side}");
    }
}

/// A goal edge never closes a loop, never gives a parent more than all of its mean to its servers, and a proposal never
/// requires itself, directly or through others.
#[test]
fn loops_and_overweight_are_refused() {
    let (dir, s) = scratch("loops-write");
    for name in ["top", "side"] {
        append(&s, name, "2026-01-01T00:00:00", "lead", &delivering(500, 1000)).expect("a claim");
    }
    append(&s, "side>top", "2026-01-02T00:00:00", "lead", &serving("side", "top", 500)).expect("an edge");
    assert!(
        append(&s, "top>side", "2026-01-02T00:01:00", "lead", &serving("top", "side", 100)).is_err(),
        "a loop of edges"
    );
    assert!(append(&s, "top>top", "2026-01-02T00:02:00", "lead", &serving("top", "top", 100)).is_err(), "a self edge");
    append(&s, "third", "2026-01-01T00:03:00", "lead", &delivering(500, 1000)).expect("a claim");
    assert!(
        append(&s, "third>top", "2026-01-02T00:03:00", "lead", &serving("third", "top", 600)).is_err(),
        "weights above 1"
    );
    append(&s, "a", "2026-01-03T00:00:00", "lead", &proposing(1000, 1000, &[], &[], &[])).expect("a proposal");
    append(&s, "b", "2026-01-03T00:01:00", "lead", &proposing(1000, 1000, &[], &[], &["a"])).expect("a proposal");
    assert!(
        append(&s, "a", "2026-01-03T00:02:00", "lead", &proposing(1000, 1000, &[], &[], &["b"])).is_err(),
        "a loop of requirements"
    );
    assert!(
        append(&s, "b", "2026-01-03T00:03:00", "lead", &proposing(1000, 1000, &[], &[], &["b"])).is_err(),
        "a self requirement"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// An index is the best ratio over the chain's prefixes, and the first prefix is the proposal alone, so no index falls
/// below the proposal's own value per cost. A proposal whose tests and lifts name only claims of usefulness 0 is worth 0.
#[test]
fn an_index_is_at_least_the_proposals_own_ratio_and_a_useless_one_is_worth_nothing() {
    let proposals = vec![
        ("first", proposing(2000, 900, &[("side", 900, 200)], &[], &[])),
        ("second", proposing(1000, 800, &[("side", 800, 100)], &[("top", 600)], &["first"])),
        ("third", proposing(3000, 500, &[], &[("top", 900)], &["second"])),
        ("useless", proposing(1000, 1000, &[("far", 900, 100)], &[("far", 1000)], &[])),
    ];
    let mut records = vec![("far", delivering(500, 1000))];
    records.extend(proposals);
    let dag = goal_store("plan", vec![serving("side", "top", 500)], records);
    let read = Weighed::of(read(&dag, None).expect("a tree"));
    for discount in [0.5, 0.9, 0.99, 1.0] {
        for ranked in plan::plan(&read, discount) {
            let own = ranked.worth.value / read.tree.proposals[ranked.name].cost;
            assert!(
                ranked.index >= own - 1e-12,
                "{} at {discount}: index {} below its own {own}",
                ranked.name,
                ranked.index
            );
            if ranked.name == "useless" {
                assert_eq!(ranked.index, 0.0, "a proposal that bears on nothing the goal reaches has index 0");
            }
        }
    }
}

/// A test of a method adopted if its line holds is worth the claim's usefulness times P(claim) P(held | claim): the
/// chance the method works and the line shows it, since a method adopted when false adds nothing and one left out costs
/// nothing. So the worth lies in [0, u], grows with the belief, and is the same test's information only by accident:
/// movement is 0 for a sure claim, where adoption is worth u P(held | claim).
#[test]
fn an_adopted_method_is_worth_its_usefulness_times_the_chance_it_works_and_shows_it() {
    let proposal = |name: &'static str, claim: &str, adopt: bool| {
        let test = vec![((claim).to_owned(), 750, 250)];
        let (tests, adopts) = if adopt { (vec![], test) } else { (test, vec![]) };
        (
            name,
            Record::Proposal {
                intent: "try a method".into(),
                cost: 1000,
                tests,
                adopts,
                lifts: vec![],
                requires: vec![],
                works: 1000,
            },
        )
    };
    let records = vec![
        proposal("adopt-side", "side", true),
        proposal("read-side", "side", false),
        proposal("adopt-leaf", "leaf", true),
    ];
    let dag = goal_store("adopt", vec![serving("side", "top", 500), serving("leaf", "top", 500)], records);
    let read = Weighed::of(read(&dag, None).expect("a tree"));
    let worth = |name: &str| read.worths[name];
    for (name, claim, prior) in [("adopt-side", "side", 0.5), ("adopt-leaf", "leaf", 0.4)] {
        let w = worth(name);
        let u = read.claims[claim].usefulness;
        assert!((w.adoption - u * prior * 0.75).abs() < 1e-12, "{name}: {} against {}", w.adoption, u * prior * 0.75);
        assert!(w.information == 0.0 && w.progress == 0.0 && (0.0..=u).contains(&w.adoption), "{name}: {w:?}");
    }
    let read_side = worth("read-side");
    assert!(read_side.adoption == 0.0 && read_side.information > 0.0, "a plain test informs and adopts nothing");
    let side = worth("adopt-side").adoption;
    let leaf = worth("adopt-leaf").adoption;
    assert!(side > leaf, "at equal usefulness the likelier method is worth more to adopt: {side} against {leaf}");
}

/// A list told by claim: each claim stands once, in the order of the claims' first rows in the list, and holds exactly
/// its own rows in their order (docs/design.typ, "A row is a claim"). Told again, it is the same.
#[test]
fn a_list_told_by_claim_keeps_every_row_and_the_order_of_the_first() {
    let mut rng = Xorshift(0x2545f4914f6cdd1d);
    for _ in 0..200 {
        let list: Vec<(String, usize)> = (0..rng.below(20)).map(|k| (format!("claim-{}", rng.below(6)), k)).collect();
        let told = by_claim(list.clone());
        assert!(told.is_sorted_by(|a, b| a.first < b.first), "{told:?}");
        for of in &told {
            let own: Vec<usize> = list.iter().filter(|(claim, _)| *claim == of.claim).map(|(_, k)| *k).collect();
            assert_eq!(of.rows().copied().collect::<Vec<_>>(), own, "{}", of.claim);
        }
        let mut rows: Vec<usize> = told.iter().flat_map(Of::rows).copied().collect();
        rows.sort_unstable();
        assert_eq!(rows, (0..list.len()).collect::<Vec<_>>(), "no row is lost and none stands twice");
        let again = by_claim(told.iter().flat_map(|of| of.rows().map(|row| (of.claim.clone(), *row))));
        assert_eq!(again, told);
    }
}

/// The numbers and orders of a reading are the ones their definitions give, over a store of the size a project reaches:
/// a claim's usefulness is the goal with the claim held at 1 less the goal with it at 0, plus the weighted usefulness of
/// what it serves, at most 1 (docs/design.typ, "Goal edges"). Here each is found afresh from the tree, for one claim at a
/// time, as the definition says it and as no view may.
#[test]
fn a_reading_holds_the_numbers_their_definitions_give() {
    fn point_of(tree: &Tree, name: &str, fixed: (&str, f64)) -> f64 {
        match &tree.claims[name].kind {
            _ if fixed.0 == name => fixed.1,
            Kind::Leaf(leaf) => held(leaf),
            Kind::Parent(parent) => {
                let parts: Vec<f64> = parent.parts.iter().map(|part| point_of(tree, part, fixed)).collect();
                point(parent.rule, parent.correlation, &parts).expect("every parent of the generated store is marked")
            }
        }
    }
    fn usefulness(tree: &Tree, name: &str) -> f64 {
        let goal_at = |p: f64| {
            let delivered =
                tree.delivers.iter().map(|(named, d)| (named.clone(), point_of(tree, named, (name, p)) * d)).collect();
            value(tree.goal.as_ref().expect("a goal"), &delivered, tree.at)
        };
        let served = tree.serves.iter().filter(|s| s.child == name).map(|s| s.weight * usefulness(tree, &s.parent));
        (goal_at(1.0) - goal_at(0.0) + served.sum::<f64>()).clamp(0.0, 1.0)
    }
    let (dir, _) = scratch("generated");
    let dag = generated::write(&dir.join("store")).expect("a store").dag().expect("its history");
    assert_eq!(dag.held().count(), generated::OBJECTS);
    let read = Weighed::of(read(&dag, None).expect("a tree"));
    assert_eq!(read.claims.len(), generated::CLAIMS);
    for (name, numbers) in &read.claims {
        let expected = usefulness(&read.tree, name);
        assert!((numbers.usefulness - expected).abs() < 1e-12, "{name}: {}, not {expected}", numbers.usefulness);
        assert_eq!(numbers.belief.point, Some(point_of(&read.tree, name, ("", 0.0))), "{name}");
    }
    let useful = |name: &String| read.claims[name].usefulness;
    assert!(
        read.by_usefulness.is_sorted_by(|a, b| (useful(b), a) <= (useful(a), b)),
        "the most useful first, then by name"
    );
    assert_eq!(read.by_usefulness.len(), read.claims.len());
    assert!(
        read.latest.iter().map(|of| &of.first).is_sorted_by_key(|m| std::cmp::Reverse((m.evidence.at, &m.evidence.id))),
        "the claim that moved last first"
    );
    assert!(read.tests.is_sorted_by(|a, b| a.first.price <= b.first.price), "the most urgent first");
    for of in &read.latest {
        assert_eq!(Some(of.to()), read.claims[&of.claim].belief.point, "{}: its steps end at its belief", of.claim);
        let Kind::Leaf(leaf) = &read.tree.claims[&of.claim].kind else { panic!("only evidence moves a belief") };
        assert!((of.from() - leaf.prior.p).abs() < 1e-12, "{}: its steps begin at its prior", of.claim);
    }

    // Each order holds everything it orders: the steps that moved a belief, and the predictions that nobody has read.
    let leaves = || {
        read.tree.claims.values().filter_map(|claim| match &claim.kind {
            Kind::Leaf(leaf) => Some(leaf),
            Kind::Parent(_) => None,
        })
    };
    let sorted = |mut ids: Vec<String>| {
        ids.sort();
        ids
    };
    let moved = leaves().flat_map(course).filter(|step| step.from != step.to).map(|step| step.evidence.id);
    assert_eq!(
        sorted(read.latest.iter().flat_map(Of::rows).map(|m| m.evidence.id.clone()).collect()),
        sorted(moved.collect())
    );
    let open = |e: &&Evidence| matches!(&e.source, Source::Prediction(p) if p.outcome == Outcome::Open);
    let unread = leaves().flat_map(|leaf| leaf.evidence.iter().filter(open)).map(|e| e.id.clone());
    assert_eq!(
        sorted(read.tests.iter().flat_map(Of::rows).map(|t| t.evidence.id.clone()).collect()),
        sorted(unread.collect())
    );
    let _ = std::fs::remove_dir_all(&dir);
}
