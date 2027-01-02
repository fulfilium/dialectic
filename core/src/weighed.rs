//! What one reading of a store says of its claims, its open tests and its goal: their numbers and orders, as one value
//! (docs/design.typ, "One reading is one value").
//!
//! A tree is a function of the store, the instant and the writers trusted (`reading::tree`), and `Weighed::of` is a
//! function of the tree. A view looks these numbers up. The plan is a function
//! of this value and of the discount that its reader chooses (`plan::plan`). Nothing invalidates the value, because a
//! reading at another instant, under another trust or of a store that has grown is another value.

use std::collections::BTreeMap;

use prodrome_fpl::fpl::Instant;
use prodrome_term::term::Term;

use crate::belief::{Effect, Moved, course};
use crate::bounds::{Interval, beliefs, next_cells};
use crate::finding::{corrected, newer};
use crate::grade::{Rated, rated};
use crate::plan::{Worth, worth};
use crate::record::{Kind, Section, State, Tree};
use crate::rows::{Of, by_claim};
use crate::words::sure;
use crate::worth::{OpenTest, goal_value, open_tests, usefulness};

/// A tree with its numbers and its orders. Outside this library only `Weighed::of` makes one.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Weighed {
    /// What was read.
    pub tree: Tree,
    /// The numbers of every claim of the tree, by name.
    pub claims: BTreeMap<String, Numbers>,
    /// The claims' names, the most useful first and those equally useful by name.
    pub by_usefulness: Vec<String>,
    /// The claims whose belief has moved, the one that moved last first, each with its steps, the latest first. Evidence
    /// that moved none, such as a second result in one pool, is left out.
    pub latest: Vec<Of<Moved>>,
    /// The claims with an open test, by the most urgent test of each, which stands first among the claim's own.
    pub tests: Vec<Of<OpenTest>>,
    /// The runs that are going, the longest first: of two runs that nobody ended, the older one is the likelier to be dead.
    pub going: Vec<String>,
    /// What each proposal is worth by itself, by name.
    pub worths: BTreeMap<String, Worth>,
    /// The goal with its value at the claims' expected deliveries, if one is written.
    pub goal: Option<(Term, f64)>,
    /// The micropapers, the latest written first.
    pub micropapers: Vec<Dated>,
}

/// A micropaper, and what has been learned since its sections were written.
#[derive(Clone, Debug)]
pub struct Dated {
    /// Its name.
    pub name: String,
    /// What has been learned since each of its sections, in the order of `Micropaper::sections`.
    pub sections: Vec<Since>,
}

impl Dated {
    /// How many of its findings rest on a belief that has fallen.
    pub fn fallen(&self) -> usize {
        self.sections.iter().filter(|since| since.shifted.iter().any(Shifted::fell)).count()
    }
}

/// What has been learned since one section was written.
#[derive(Clone, Debug)]
pub struct Since {
    /// The date of the newest evidence or correction after it, if there is one (`finding::newer`, `finding::corrected`).
    pub newer: Option<Instant>,
    /// The date of the last correction of a number that it shows, if one came after it (`finding::corrected`).
    pub corrected: Option<Instant>,
    /// The claims of a finding that are no longer believed as they were when its words were written, in its order. A
    /// section that only tells rests on none.
    pub shifted: Vec<Shifted>,
}

/// A claim under a finding whose belief reads otherwise than it did when the finding's words were written.
#[derive(Clone, Debug)]
pub struct Shifted {
    /// The claim's name.
    pub claim: String,
    /// The belief when the words were written.
    pub then: Interval,
    /// The belief in this reading.
    pub now: Interval,
}

/// How far a belief falls before the words that rest on it may say too much: five points. That is more than
/// rounding moves it, and less than the weakest ratio of the coarse scale moves a belief of one half.
const FELL: f64 = 0.05;

impl Shifted {
    /// Whether the belief is so much lower than when the words were written that they may say too much. Of an interval it
    /// is the middle that falls.
    pub fn fell(&self) -> bool {
        let middle = |belief: Interval| (belief.low + belief.high) / 2.0;
        middle(self.then) - middle(self.now) >= FELL
    }
}

/// The numbers of one claim.
#[derive(Clone, Debug)]
pub struct Numbers {
    /// The probability that it holds where it was tested.
    pub belief: Interval,
    /// The probability that it holds in the next cell of its scope.
    pub next: Interval,
    /// How much evidence, and how good, stands behind the belief, and in how many settings.
    pub confidence: Rated,
    /// How much its holding adds to the goal, directly and through the claims it serves.
    pub usefulness: f64,
    /// How the belief came about (`belief::course`). A claim composed of others has no step of its own.
    pub course: Vec<Moved>,
}

impl Weighed {
    /// The numbers and orders of `tree`.
    pub fn of(tree: Tree) -> Weighed {
        let (known, next) = (beliefs(&tree), next_cells(&tree));
        let useful = usefulness(&tree, &known);
        let claims: BTreeMap<String, Numbers> = tree
            .claims
            .iter()
            .map(|(name, claim)| {
                let numbers = Numbers {
                    belief: known[name.as_str()],
                    next: next[name.as_str()],
                    confidence: rated(&tree, name),
                    usefulness: useful[name.as_str()],
                    course: match &claim.kind {
                        Kind::Leaf(leaf) => course(leaf),
                        Kind::Parent(_) => Vec::new(),
                    },
                };
                (name.clone(), numbers)
            })
            .collect();
        let mut by_usefulness: Vec<String> = claims.keys().cloned().collect();
        by_usefulness.sort_by(|a, b| claims[b].usefulness.total_cmp(&claims[a].usefulness));
        let steps = claims.iter().flat_map(|(name, n)| n.course.iter().map(move |step| (name, step)));
        let mut latest: Vec<(String, Moved)> = steps
            .filter(|(_, step)| step.effect == Effect::Moved)
            .map(|(name, step)| (name.clone(), step.clone()))
            .collect();
        latest.sort_by(|(_, a), (_, b)| (b.evidence.at, &b.evidence.id).cmp(&(a.evidence.at, &a.evidence.id)));
        let latest = by_claim(latest);
        let tests = by_claim(open_tests(&tree, &useful));
        let mut going: Vec<String> =
            tree.runs.iter().filter(|(_, run)| run.state == State::Going).map(|(name, _)| name.clone()).collect();
        going.sort_by_key(|name| tree.runs[name].written.at);
        let worths = tree.proposals.iter().map(|(name, p)| (name.clone(), worth(&tree, &useful, p))).collect();
        let goal = tree.goal.as_ref().map(|goal| (goal.clone(), goal_value(&tree, goal, &known, None)));
        let since = |section: Section<'_>| match section {
            Section::Telling(telling) => {
                let corrected = corrected(&telling.pictures, telling.written.at, &tree);
                Since { newer: corrected, corrected, shifted: Vec::new() }
            }
            Section::Finding(finding) => {
                let then = tree.believed.get(&finding.object).map_or(&[][..], Vec::as_slice);
                let shifted = then
                    .iter()
                    .map(|(claim, then)| Shifted { claim: claim.clone(), then: *then, now: claims[claim].belief })
                    .filter(|shifted| sure(shifted.then) != sure(shifted.now));
                let corrected = corrected([&finding.picture], finding.written.at, &tree);
                Since { newer: newer(finding, &tree), corrected, shifted: shifted.collect() }
            }
        };
        let mut micropapers: Vec<Dated> = tree
            .micropapers
            .iter()
            .map(|(name, of)| Dated { name: name.clone(), sections: of.sections().map(since).collect() })
            .collect();
        micropapers.sort_by_key(|dated| std::cmp::Reverse(tree.micropapers[&dated.name].written.at));
        Weighed { claims, by_usefulness, latest, tests, going, worths, goal, micropapers, tree }
    }
}
