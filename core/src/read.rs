//! Reading a tree from TOML, and checking it once.
//!
//! A file has a `claim` table and a `goal`. A leaf claim has `says`, `prior`, `prior_by`, `prior_why`, `cells` and
//! `evidence`; a parent has `says` and exactly one of `all` and `any` over other claims' names, with an optional
//! `correlation` ("independent" or "correlated"). A claim the goal names has `delivers`, in [0, 1].
//!
//! A piece of evidence has `kind` ("prediction", "reading" or "paper"), `id`, `cell`, `group`, `seeds` (default 1) and
//! `concerns` (any of "asymmetric" and "selective"). A prediction has `by`, `rival` and `outcome` ("open", "held",
//! "failed" or `{ held = k, failed = m }` for runs read one by one), and either `held_if_claim` and `held_if_rival` or,
//! when it was registered without them, a coarse `ratio`. A reading has a coarse `ratio`; a paper has a coarse `ratio`
//! and a `scope` ("same", "near" or "far").
//!
//! The goal is `all = [...]` or `any = [...]` over claim names and nested goals, with an optional exponent `p` in
//! [-32, 0]; without `p` it is the least (for `all`) or the greatest (for `any`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use prodrome_fpl::fpl::{mk_conj, mk_least, mk_ref};
use prodrome_term::term::Term;
use serde::Deserialize;

use crate::bounds::beliefs;
use crate::record::{
    Claim, Concern, Correlation, Evidence, Forecast, Kind, Leaf, Outcome, Parent, Prediction, Prior, Rule, Scope,
    Source, Tree,
};
use crate::scale::Step;
use crate::worth::not;

/// Why a file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn fail<T>(message: impl Into<String>) -> Result<T, Error> {
    Err(Error(message.into()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTree {
    claim: BTreeMap<String, RawClaim>,
    goal: RawGoal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawClaim {
    says: String,
    prior: Option<f64>,
    prior_by: Option<String>,
    prior_why: Option<String>,
    cells: Option<Vec<String>>,
    evidence: Option<Vec<RawEvidence>>,
    all: Option<Vec<String>>,
    any: Option<Vec<String>>,
    correlation: Option<String>,
    delivers: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEvidence {
    kind: String,
    id: String,
    cell: String,
    group: String,
    seeds: Option<u32>,
    concerns: Option<Vec<String>>,
    by: Option<String>,
    rival: Option<String>,
    held_if_claim: Option<f64>,
    held_if_rival: Option<f64>,
    ratio: Option<f64>,
    outcome: Option<RawOutcome>,
    scope: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawOutcome {
    Word(String),
    Runs { held: u32, failed: u32 },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGoal {
    all: Option<Vec<RawPart>>,
    any: Option<Vec<RawPart>>,
    p: Option<f64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawPart {
    Claim(String),
    Goal(RawGoal),
}

/// Reads and checks a tree.
///
/// # Errors
///
/// A claim name that is not a Prodrome todo id; a prior outside (0, 1) or without its author and reason; a leaf with
/// no cells; a ratio typed off the coarse scale; a probability outside (0, 1); a field that does not belong to its
/// kind; a part or a goal that names an unknown claim; parts that loop; a delivery outside [0, 1]; a goal that names a
/// claim without a delivery, or one whose belief is only an interval; an exponent outside [-32, 0].
pub fn read(text: &str) -> Result<Tree, Error> {
    let raw: RawTree = toml::from_str(text).map_err(|e| Error(e.to_string()))?;
    let mut claims = BTreeMap::new();
    let mut delivers = BTreeMap::new();
    for (name, c) in raw.claim {
        mk_ref(name.clone()).map_err(|e| Error(format!("{name}: {}", e.0)))?;
        if let Some(d) = c.delivers {
            if !(0.0..=1.0).contains(&d) {
                return fail(format!("{name}: delivers {d}, outside [0, 1]"));
            }
            delivers.insert(name.clone(), d);
        }
        let claim = claim(&name, c).map_err(|e| Error(format!("{name}: {}", e.0)))?;
        claims.insert(name, claim);
    }
    check_parts(&claims)?;
    let goal = goal(&raw.goal, &delivers)?;
    let tree = Tree { claims, delivers, goal };
    let known = beliefs(&tree, &BTreeMap::new());
    if let Some(name) = tree.delivers.keys().find(|name| known[*name].point.is_none()) {
        return fail(format!(
            "{name}: it delivers to the goal, but its belief is only an interval; mark its parts' correlation"
        ));
    }
    Ok(tree)
}

fn claim(name: &str, c: RawClaim) -> Result<Claim, Error> {
    let rule = match (c.all, c.any) {
        (None, None) => None,
        (Some(parts), None) => Some((Rule::All, parts)),
        (None, Some(parts)) => Some((Rule::Any, parts)),
        (Some(_), Some(_)) => return fail("a parent says one of `all` and `any`, not both"),
    };
    let kind = match rule {
        Some((rule, parts)) => {
            if c.prior.is_some() || c.prior_by.is_some() || c.prior_why.is_some() || c.cells.is_some() {
                return fail("a parent's belief comes from its parts: it has no prior and no cells");
            }
            if c.evidence.is_some() {
                return fail("a parent's belief comes from its parts: evidence goes on a part");
            }
            if parts.is_empty() || parts.iter().any(|p| p == name) {
                return fail("a parent needs parts other than itself");
            }
            let correlation = match c.correlation.as_deref() {
                None => Correlation::Unmarked,
                Some("independent") => Correlation::Independent,
                Some("correlated") => Correlation::Correlated,
                Some(other) => {
                    return fail(format!("correlation {other:?} is not \"independent\" or \"correlated\""));
                }
            };
            Kind::Parent(Parent { rule, parts, correlation })
        }
        None => {
            if c.correlation.is_some() {
                return fail("only a parent has a correlation");
            }
            let (Some(p), Some(by), Some(why)) = (c.prior, c.prior_by, c.prior_why) else {
                return fail("a leaf needs a prior, who set it (prior_by) and why (prior_why)");
            };
            if !(p > 0.0 && p < 1.0) {
                return fail(format!("a prior must lie strictly between 0 and 1, got {p}"));
            }
            if by.trim().is_empty() || why.trim().is_empty() {
                return fail("a prior needs who set it (prior_by) and why (prior_why)");
            }
            let cells = c.cells.unwrap_or_default();
            if cells.is_empty() {
                return fail("a leaf needs the cells of its scope");
            }
            let raw = c.evidence.unwrap_or_default();
            let mut ids = BTreeSet::new();
            let mut evidence = Vec::new();
            for e in raw {
                if !ids.insert(e.id.clone()) {
                    return fail(format!("evidence {} is recorded twice", e.id));
                }
                let id = e.id.clone();
                evidence.push(self::evidence(e).map_err(|err| Error(format!("{id}: {}", err.0)))?);
            }
            Kind::Leaf(Leaf { prior: Prior { p, by, why }, cells, evidence })
        }
    };
    Ok(Claim { says: c.says, kind })
}

fn coarse(ratio: Option<f64>) -> Result<Step, Error> {
    let Some(r) = ratio else {
        return fail("it needs a ratio on the coarse scale");
    };
    Step::typed(r).ok_or_else(|| Error(format!("ratio {r} is not one of 1/100, 1/20, 1/5, 1/2, 1, 2, 5, 20, 100")))
}

fn probability(name: &str, p: f64) -> Result<f64, Error> {
    if p > 0.0 && p < 1.0 { Ok(p) } else { fail(format!("{name} must lie strictly between 0 and 1, got {p}")) }
}

fn evidence(e: RawEvidence) -> Result<Evidence, Error> {
    let concerns = e
        .concerns
        .unwrap_or_default()
        .iter()
        .map(|c| match c.as_str() {
            "asymmetric" => Ok(Concern::Asymmetric),
            "selective" => Ok(Concern::Selective),
            other => fail(format!("concern {other:?} is not \"asymmetric\" or \"selective\"")),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let only = |allowed: &[&str]| -> Result<(), Error> {
        let given = [
            ("by", e.by.is_some()),
            ("rival", e.rival.is_some()),
            ("held_if_claim", e.held_if_claim.is_some()),
            ("held_if_rival", e.held_if_rival.is_some()),
            ("ratio", e.ratio.is_some()),
            ("outcome", e.outcome.is_some()),
            ("scope", e.scope.is_some()),
        ];
        match given.iter().find(|(field, present)| *present && !allowed.contains(field)) {
            Some((field, _)) => fail(format!("a {} has no `{field}`", e.kind)),
            None => Ok(()),
        }
    };
    let source = match e.kind.as_str() {
        "reading" => {
            only(&["ratio"])?;
            Source::Reading(coarse(e.ratio)?)
        }
        "paper" => {
            only(&["ratio", "scope"])?;
            let scope = match e.scope.as_deref() {
                Some("same") => Scope::Same,
                Some("near") => Scope::Near,
                Some("far") => Scope::Far,
                _ => return fail("a paper needs a scope: \"same\", \"near\" or \"far\""),
            };
            Source::Paper(coarse(e.ratio)?, scope)
        }
        "prediction" => {
            only(&["by", "rival", "held_if_claim", "held_if_rival", "ratio", "outcome"])?;
            let (Some(by), Some(rival)) = (e.by.clone(), e.rival.clone()) else {
                return fail("a prediction names who registered it (by) and the rival it is tested against (rival)");
            };
            let forecast = match (e.held_if_claim, e.held_if_rival, e.ratio) {
                (Some(h), Some(r), None) => Forecast::Stated {
                    held_if_claim: probability("held_if_claim", h)?,
                    held_if_rival: probability("held_if_rival", r)?,
                },
                (None, None, Some(_)) => Forecast::Unstated(coarse(e.ratio)?),
                _ => {
                    return fail("a prediction states held_if_claim and held_if_rival, or else a coarse ratio");
                }
            };
            let outcome = match &e.outcome {
                None => {
                    return fail("a prediction has an outcome: \"open\", \"held\", \"failed\" or runs");
                }
                Some(RawOutcome::Word(w)) => match w.as_str() {
                    "open" => Outcome::Open,
                    "held" => Outcome::Held,
                    "failed" => Outcome::Failed,
                    other => {
                        return fail(format!("outcome {other:?} is not \"open\", \"held\" or \"failed\""));
                    }
                },
                Some(RawOutcome::Runs { held, failed }) => {
                    if held + failed == 0 {
                        return fail("an outcome over runs counts at least one run");
                    }
                    if e.seeds.is_some() {
                        return fail("an outcome over runs counts its own units; it has no `seeds`");
                    }
                    if matches!(forecast, Forecast::Unstated(_)) {
                        return fail("an exact ratio over runs needs held_if_claim and held_if_rival");
                    }
                    Outcome::Runs { held: *held, failed: *failed }
                }
            };
            Source::Prediction(Prediction { by, rival, forecast, outcome })
        }
        other => {
            return fail(format!("kind {other:?} is not \"prediction\", \"reading\" or \"paper\""));
        }
    };
    let units = match &source {
        Source::Prediction(Prediction { outcome: Outcome::Runs { held, failed }, .. }) => held + failed,
        _ => e.seeds.unwrap_or(1),
    };
    if units == 0 {
        return fail("seeds counts at least one");
    }
    Ok(Evidence { id: e.id, cell: e.cell, group: e.group, units, concerns, source })
}

/// Refuses parts that name unknown claims, and parts that loop.
fn check_parts(claims: &BTreeMap<String, Claim>) -> Result<(), Error> {
    fn walk<'a>(
        claims: &'a BTreeMap<String, Claim>,
        name: &'a str,
        path: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Result<(), Error> {
        if done.contains(name) {
            return Ok(());
        }
        if path.contains(&name) {
            return fail(format!("the parts loop: {} -> {name}", path.join(" -> ")));
        }
        let Kind::Parent(parent) = &claims[name].kind else {
            done.insert(name);
            return Ok(());
        };
        path.push(name);
        for part in &parent.parts {
            if !claims.contains_key(part) {
                return fail(format!("{name}: its part {part} is not a claim"));
            }
            walk(claims, part, path, done)?;
        }
        path.pop();
        done.insert(name);
        Ok(())
    }
    let mut done = BTreeSet::new();
    for name in claims.keys() {
        walk(claims, name, &mut Vec::new(), &mut done)?;
    }
    Ok(())
}

/// The goal as a Prodrome term over `Ref(claim)` leaves.
fn goal(g: &RawGoal, delivers: &BTreeMap<String, f64>) -> Result<Term, Error> {
    let (rule, parts) = match (&g.all, &g.any) {
        (Some(parts), None) => (Rule::All, parts),
        (None, Some(parts)) => (Rule::Any, parts),
        _ => return fail("a goal says exactly one of `all` and `any`"),
    };
    if parts.is_empty() {
        return fail("a goal needs a part");
    }
    let mut terms = Vec::new();
    for part in parts {
        let term = match part {
            RawPart::Claim(name) => {
                if !delivers.contains_key(name) {
                    return fail(format!("the goal names {name}, which is not a claim with `delivers`"));
                }
                mk_ref(name.clone()).map_err(|e| Error(e.0))?
            }
            RawPart::Goal(inner) => goal(inner, delivers)?,
        };
        terms.push(term);
    }
    let fpl = |e: prodrome_fpl::fpl::FplError| Error(format!("goal: {}", e.0));
    let mean = |terms: Vec<Term>| match g.p {
        None => mk_least(terms),
        Some(p) => mk_conj(terms, p),
    };
    match rule {
        Rule::All => mean(terms).map_err(fpl),
        Rule::Any => {
            let complements = terms.into_iter().map(not).collect::<Result<Vec<_>, _>>().map_err(fpl)?;
            not(mean(complements).map_err(fpl)?).map_err(fpl)
        }
    }
}
