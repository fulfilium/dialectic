//! A parent claim's belief from its parts' beliefs, by probability (docs/design.typ, "Higher-level conclusions"),
//! and its generality from its parts' generalities, by the same rule. A parent stated generally cannot read its
//! parts' beliefs for that: a part's belief says the part is true where it was tested, so one tested system would
//! establish a parent about every system.
//!
//! Whatever the correlation of the parts, the probability that all of them hold lies in the Fréchet interval
//! [max(0, sum p - (n - 1)), min p], and that some part holds in [max p, min(1, sum p)]. A point estimate exists only
//! where the record marks the parts: the product rule for independent parts, and the least or the greatest for parts
//! that share runs.

use std::collections::BTreeMap;

use crate::belief::{held, next};
use crate::record::{Correlation, Kind, Leaf, Rule, Tree};

/// What is known of a claim's belief.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    /// The lowest belief consistent with the parts.
    pub low: f64,
    /// The highest.
    pub high: f64,
    /// The belief the correlation marks allow, if every mark below this claim gives one.
    pub point: Option<f64>,
}

impl Interval {
    /// A known belief.
    pub fn exact(p: f64) -> Interval {
        Interval { low: p, high: p, point: Some(p) }
    }
}

/// The interval of "all" (`Rule::All`) or "any" over parts with these intervals, for every joint distribution.
pub fn frechet(rule: Rule, parts: &[Interval]) -> (f64, f64) {
    let n = parts.len() as f64;
    match rule {
        Rule::All => (
            (parts.iter().map(|i| i.low).sum::<f64>() - (n - 1.0)).max(0.0),
            parts.iter().map(|i| i.high).fold(1.0, f64::min),
        ),
        Rule::Any => {
            (parts.iter().map(|i| i.low).fold(0.0, f64::max), parts.iter().map(|i| i.high).sum::<f64>().min(1.0))
        }
    }
}

/// The point estimate of a parent under its correlation mark, from its parts' points.
pub fn point(rule: Rule, correlation: Correlation, points: &[f64]) -> Option<f64> {
    match (correlation, rule) {
        (Correlation::Unmarked, _) => None,
        (Correlation::Independent, Rule::All) => Some(points.iter().product()),
        (Correlation::Independent, Rule::Any) => Some(1.0 - points.iter().map(|p| 1.0 - p).product::<f64>()),
        (Correlation::Correlated, Rule::All) => Some(points.iter().copied().fold(1.0, f64::min)),
        (Correlation::Correlated, Rule::Any) => Some(points.iter().copied().fold(0.0, f64::max)),
    }
}

/// Every claim's belief.
pub(crate) fn beliefs(tree: &Tree) -> BTreeMap<&str, Interval> {
    composed(tree, tree.claims.keys(), None, |_, leaf| Interval::exact(held(leaf)))
}

/// Every claim's belief that it holds in the next cell of its scope: a claim tested directly reads the mean of its
/// Beta over pools, or the expected share where it speaks of most of its scope (`belief::next`), and a parent composes its parts' next cells as it composes their beliefs.
pub(crate) fn next_cells(tree: &Tree) -> BTreeMap<&str, Interval> {
    composed(tree, tree.claims.keys(), None, |_, leaf| Interval::exact(next(leaf)))
}

/// The interval of each of `roots` and of every claim that it is composed of, from the interval of each claim tested
/// directly, with the claim that `fixed` names, if any, held at the given probability instead of its own.
pub(crate) fn composed<'a>(
    tree: &'a Tree,
    roots: impl IntoIterator<Item = &'a String>,
    fixed: Option<(&str, f64)>,
    leaf: impl Fn(&str, &Leaf) -> Interval,
) -> BTreeMap<&'a str, Interval> {
    let mut known = BTreeMap::new();
    for name in roots {
        visit(tree, fixed, &leaf, name, &mut known);
    }
    known
}

fn visit<'a>(
    tree: &'a Tree,
    fixed: Option<(&str, f64)>,
    leaf: &impl Fn(&str, &Leaf) -> Interval,
    name: &'a str,
    known: &mut BTreeMap<&'a str, Interval>,
) -> Interval {
    if let Some(i) = known.get(name) {
        return *i;
    }
    let interval = match (fixed, &tree.claims[name].kind) {
        (Some((held, p)), _) if held == name => Interval::exact(p),
        (_, Kind::Leaf(l)) => leaf(name, l),
        (_, Kind::Parent(parent)) => {
            let parts: Vec<Interval> = parent.parts.iter().map(|p| visit(tree, fixed, leaf, p, known)).collect();
            let (low, high) = frechet(parent.rule, &parts);
            let points: Option<Vec<f64>> = parts.iter().map(|i| i.point).collect();
            Interval { low, high, point: points.and_then(|ps| point(parent.rule, parent.correlation, &ps)) }
        }
    };
    known.insert(name, interval);
    interval
}
