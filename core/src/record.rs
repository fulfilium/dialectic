//! A tree: the claims, their priors, their evidence and the goal, as a store reads at one instant (docs/design.typ,
//! "The kinds of record"). Only `reading::tree` builds one, and it checks what it builds; nothing after it checks
//! the tree again.

use std::collections::BTreeMap;

use prodrome_fpl::fpl::Instant;
use prodrome_term::term::Term;

use crate::scale::Step;

/// Claims, what each delivers to the goal if it holds, and the goal over them, at one instant.
#[derive(Clone, Debug)]
pub struct Tree {
    /// The instant it was read at: every record in it is dated at or before it, and the goal is valued at it.
    pub at: Instant,
    /// The claims, by name. A name is a Prodrome todo id, so that the goal can refer to it.
    pub claims: BTreeMap<String, Claim>,
    /// The fulfillment in (0, 1] that the goal gets from each claim it names, if the claim holds.
    pub delivers: BTreeMap<String, f64>,
    /// The goal, if one is written: a Prodrome term whose `Ref(name)` leaves read each claim's expected delivery.
    pub goal: Option<Term>,
}

/// A statement, and what its belief is computed from.
#[derive(Clone, Debug)]
pub struct Claim {
    /// What the claim says.
    pub says: String,
    /// A leaf weighs evidence; a parent composes other claims.
    pub kind: Kind,
}

/// The two kinds of claim.
#[derive(Clone, Debug)]
pub enum Kind {
    /// A claim tested directly.
    Leaf(Leaf),
    /// A claim that holds when its parts hold (`All`) or when one of them does (`Any`).
    Parent(Parent),
}

/// A claim tested directly: a prior, a scope and evidence.
#[derive(Clone, Debug)]
pub struct Leaf {
    /// The probability set before any evidence, with who set it and why.
    pub prior: Prior,
    /// The cells of its scope: where it is meant to hold (a climate, a house type, a realm).
    pub cells: Vec<String>,
    /// What bears on it, in the order it was recorded.
    pub evidence: Vec<Evidence>,
}

/// A prior with its source.
#[derive(Clone, Debug)]
pub struct Prior {
    /// The probability, in (0, 1).
    pub p: f64,
    /// Who set it: the actor of the record that wrote it.
    pub by: String,
    /// Why.
    pub why: String,
}

/// A claim composed of others.
#[derive(Clone, Debug)]
pub struct Parent {
    /// How the parts compose.
    pub rule: Rule,
    /// The names of the parts.
    pub parts: Vec<String>,
    /// What the record says about how the parts are correlated.
    pub correlation: Correlation,
}

/// How a parent's parts compose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// Every part holds.
    All,
    /// Some part holds.
    Any,
}

/// What a record says about how a parent's parts are correlated. Only a mark allows a point estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Correlation {
    /// Nothing is said: the parent reports the Fréchet interval alone.
    Unmarked,
    /// The parts share no runs: the product rule.
    Independent,
    /// The parts share runs or seed groups: they move together, so "all" is the least and "any" the greatest.
    Correlated,
}

/// One prediction, reading or paper, as it bears on one claim in one cell.
#[derive(Clone, Debug)]
pub struct Evidence {
    /// The prediction or paper.
    pub id: String,
    /// The instant of the record its ratio is read from: a prediction's outcome (its registration while it is open),
    /// or the record of a reading or a paper.
    pub at: Instant,
    /// The cell of the claim's scope it was measured in, or the cell it is read into for a paper.
    pub cell: String,
    /// The runs it reads. Evidence from one group counts once in each direction.
    pub group: String,
    /// The independent units it rests on: seeds, with learners that share data counted as one.
    pub units: u32,
    /// What GRADE would mark against it.
    pub concerns: Vec<Concern>,
    /// Where it comes from, and how its ratio is found.
    pub source: Source,
}

/// Where a piece of evidence comes from.
#[derive(Clone, Debug)]
pub enum Source {
    /// A line registered before the run.
    Prediction(Prediction),
    /// A result read without a registered line: exploratory or post hoc. Its ratio is typed on the coarse scale.
    Reading(Step),
    /// A paper: its ratio in its own scope, and how far that scope is from the claim's.
    Paper(Step, Scope),
}

/// A prediction registered before its run.
#[derive(Clone, Debug)]
pub struct Prediction {
    /// Who registered it: the actor of its registration. Its forecast is scored under this name.
    pub by: String,
    /// The instant of its registration. Its forecast is made from the evidence read before it.
    pub registered: Instant,
    /// The rival explanation it is tested against.
    pub rival: String,
    /// What it stated about its own diagnostic value.
    pub forecast: Forecast,
    /// What happened.
    pub outcome: Outcome,
}

/// What a prediction stated at registration.
#[derive(Clone, Copy, Debug)]
pub enum Forecast {
    /// The probabilities that it holds under the claim and under the rival, each in (0, 1).
    Stated {
        /// P(held | claim).
        held_if_claim: f64,
        /// P(held | rival).
        held_if_rival: f64,
    },
    /// A ratio on the coarse scale, for a prediction registered before probabilities were asked for. Probabilities
    /// are never written for it afterwards, because they would be written knowing the outcome.
    Unstated(Step),
}

/// The outcome of a prediction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Not yet read.
    Open,
    /// The line held.
    Held,
    /// The line failed.
    Failed,
    /// The line was read on each of several independent runs.
    Runs {
        /// The runs on which it held.
        held: u32,
        /// The runs on which it failed.
        failed: u32,
    },
    /// Two outcomes were written apart, neither seeing the other: held and failed, say, in two copies of a store. A
    /// phase only climbs, so no later write settles it; it moves nothing and is not scored.
    Contested,
}

/// How far a paper's scope is from the claim's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// The claim's own cells.
    Same,
    /// A neighbouring cell: one step toward a ratio of 1.
    Near,
    /// A distant cell or domain: two steps toward 1.
    Far,
}

impl Scope {
    /// The steps of the coarse scale by which a paper's ratio moves toward 1.
    pub fn steps(self) -> u8 {
        match self {
            Scope::Same => 0,
            Scope::Near => 1,
            Scope::Far => 2,
        }
    }
}

/// A concern that lowers GRADE's rating.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Concern {
    /// An asymmetry in the setup: arms on different machines or budgets, a handicapped control, a scorer that
    /// differs between arms.
    Asymmetric,
    /// Selective reporting: arms not run or not explained, a reading chosen among several.
    Selective,
}
