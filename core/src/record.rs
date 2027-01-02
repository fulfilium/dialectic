//! A tree: the claims, their priors, their evidence and the goal, as a store reads at one instant (docs/design.typ,
//! "The kinds of record"). Only `reading::tree` builds one, and it checks what it builds; nothing after it checks
//! the tree again.

use std::collections::{BTreeMap, BTreeSet};
use std::num::{NonZeroU16, NonZeroU64};

use prodrome_data::event::Hash;
use prodrome_declared::Real;
use prodrome_fpl::fpl::Instant;
use prodrome_term::term::Term;

use crate::bounds::Interval;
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
    /// The lineages that two or more groups share at the instant read, each with the names it was declared under.
    pub lineages: Vec<Lineage>,
    /// The pools that two or more cells share at the instant read, each with the names it was declared under.
    pub pools: Vec<Pool>,
    /// The goal, if one is written: a Prodrome term whose `Ref(name)` leaves read each claim's expected delivery.
    pub goal: Option<Term>,
    /// The goal edges, in no order.
    pub serves: Vec<Serve>,
    /// The proposals, by name.
    pub proposals: BTreeMap<String, Proposal>,
    /// The launches of runs, by name.
    pub runs: BTreeMap<String, Run>,
    /// What later records say of a claim, a piece of evidence or a proposal, by its name, the earliest first.
    pub remarks: BTreeMap<String, Vec<Remark>>,
    /// The micropapers, by name.
    pub micropapers: BTreeMap<String, Micropaper>,
    /// For each finding of a micropaper, by its object, what each of its claims was believed at the instant its words
    /// were written.
    pub believed: BTreeMap<Hash, Vec<(String, Interval)>>,
}

/// Who wrote a record, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The actor of the record.
    pub by: String,
    /// The instant its writer gave it.
    pub at: Instant,
}

/// A launch of runs, how it ended and what was measured on it. Its record names the registrations it tests, so it was
/// written after them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// The predictions it tests, by name.
    pub tests: Vec<String>,
    /// The command it ran.
    pub command: String,
    /// Who launched it.
    pub written: Written,
    /// Whether it has ended, and how.
    pub state: State,
    /// The measurements that stand: those that no later one replaces, in the order of their quantities and then of what
    /// they were measured on. Each pair of a quantity and a thing measured on stands once.
    pub measurements: Vec<Measurement>,
    /// The films it made, each once.
    pub films: Vec<Film>,
}

/// A silent film that a run made. Its bytes stay outside the store: a page looks for them at `things/SHA256` beside the
/// store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Film {
    /// The SHA-256 of its bytes, so that a person who holds a file can tell whether it is this one.
    pub sha256: Hash,
    /// How many bytes it is.
    pub bytes: NonZeroU64,
    /// How wide it is to how high, in any unit, so that its place has its shape before it loads or without it.
    pub wide: NonZeroU16,
    /// How high.
    pub high: NonZeroU16,
    /// What it shows, in a sentence.
    pub shows: Said,
}

/// A short story that tells somebody what we found: a question, findings in an order that makes sense, and the words
/// that join them. Its words assert nothing of their own. Its claims are those of its findings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Micropaper {
    /// What it is called.
    pub title: Said,
    /// The question it answers.
    pub asks: Said,
    /// What is told before the first finding.
    pub opening: Vec<Telling>,
    /// Its findings, each with what is told after it.
    pub findings: NonEmpty<Passage>,
    /// The work of others that it builds on, each as a reader would look it up.
    pub builds_on: Vec<Said>,
    /// Who wrote this version of it, and when.
    pub written: Written,
}

/// A finding in its place in a micropaper.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    /// The finding.
    pub finding: Finding,
    /// What is told after it, before the next finding.
    pub after: Vec<Telling>,
}

/// A section of a micropaper.
#[derive(Clone, Copy, Debug)]
pub enum Section<'a> {
    /// One that states something.
    Finding(&'a Finding),
    /// One that only tells.
    Telling(&'a Telling),
}

impl Micropaper {
    /// Its sections, in order.
    pub fn sections(&self) -> impl Iterator<Item = Section<'_>> {
        let passages = self.findings.iter().flat_map(|passage| {
            std::iter::once(Section::Finding(&passage.finding)).chain(passage.after.iter().map(Section::Telling))
        });
        self.opening.iter().map(Section::Telling).chain(passages)
    }

    /// Its findings, in order.
    pub fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter().map(|passage| &passage.finding)
    }

    /// The claims of its findings, each once, in the order the findings name them.
    pub fn claims(&self) -> Vec<&str> {
        let mut claims: Vec<&str> = Vec::new();
        for claim in self.findings().flat_map(|finding| finding.claims.iter()) {
            if !claims.contains(&claim.as_str()) {
                claims.push(claim);
            }
        }
        claims
    }
}

/// One thing that we learned from results: a statement that rests on claims, with the picture that shows it. It asserts
/// nothing of its own: what it says is true as far as its claims are believed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Its object, by which micropapers name it.
    pub object: Hash,
    /// The name it is written under.
    pub name: String,
    /// The statement, in a sentence or two.
    pub says: Said,
    /// The claims it rests on, by name, each once.
    pub claims: NonEmpty<String>,
    /// The picture that shows it.
    pub picture: Picture,
    /// Who wrote it, and when.
    pub written: Written,
}

/// A section of a micropaper that only tells: how it was done, what comes next. It rests on no claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Telling {
    /// Its heading.
    pub heading: Said,
    /// A paragraph.
    pub words: Said,
    /// Its pictures.
    pub pictures: Vec<Picture>,
    /// Who wrote it, and when.
    pub written: Written,
}

/// What a finding shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picture {
    /// Measured numbers, drawn (`finding::draw`).
    View(View),
    /// A film that the run `run` made.
    Film {
        /// The run that made it.
        run: String,
        /// The film.
        film: Film,
    },
}

/// A choice of measurements and a way to show them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    /// A number in a sentence: words, the number, words.
    Number {
        /// The words before the number.
        before: String,
        /// The number.
        of: Named,
        /// The words after it.
        after: String,
    },
    /// One bar for each measurement, all of one quantity in one unit and none below 0.
    Bars(NonEmpty<Bar>),
}

/// One bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bar {
    /// What it is called.
    pub label: Said,
    /// Its measurement.
    pub of: Named,
}

/// A measurement that a view names, as it was written. Where it was corrected, the view is drawn with the number that
/// stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The run it was measured on.
    pub run: String,
    /// What was written.
    pub of: Measure,
    /// Who wrote it.
    pub written: Written,
}

/// One thing or more.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NonEmpty<T> {
    /// The first.
    pub first: T,
    /// The others, in order.
    pub rest: Vec<T>,
}

impl<T> NonEmpty<T> {
    /// `None` for no thing.
    pub fn of(things: impl IntoIterator<Item = T>) -> Option<NonEmpty<T>> {
        let mut things = things.into_iter();
        let first = things.next()?;
        Some(NonEmpty { first, rest: things.collect() })
    }

    /// Each thing, in order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        std::iter::once(&self.first).chain(&self.rest)
    }
}

/// Where a run stands. It is going from its launch until somebody writes its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// It was launched, and nobody has written its end.
    Going,
    /// It has ended.
    Ended {
        /// How.
        end: End,
        /// Who wrote so.
        written: Written,
    },
}

/// How a run ended. Two ends of one run, written by writers who did not see each other, read as the one that says more:
/// `Lost` says that nobody saw the end, `Well` that somebody saw it, and `Failed` that somebody found what broke.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// Nobody saw it end, and it will not go on: its machine died, say. The program that watches the machines writes this,
    /// with what it saw last.
    Lost(Said),
    /// It did what its command says.
    Well,
    /// It stopped before it had done what its command says, or what it made was found broken, with what went wrong.
    Failed(Said),
}

/// A number measured on what a run made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measure {
    /// What was measured, such as "energy". It is the same words on every run that is compared by it.
    pub quantity: Said,
    /// The number. A number that is not finite is not one, so a run that diverged has no measurement of its loss.
    pub value: Real,
    /// Its unit, such as "kWh", and "1" for a number without one.
    pub unit: Said,
    /// What it was measured on, such as "the seven test days".
    pub on: Said,
}

/// A measurement as a reading holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measurement {
    /// What was measured.
    pub of: Measure,
    /// Its object, which names it for good: a measurement never changes, and a corrected one is another object.
    pub object: Hash,
    /// Who wrote it.
    pub written: Written,
    /// The measurements that it replaces, each with those that it had replaced.
    pub replaces: Vec<Measurement>,
}

/// Words that say something: a text that is not blank.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Said(String);

impl Said {
    /// `None` for a blank text.
    pub fn new(words: impl Into<String>) -> Option<Said> {
        let words = words.into();
        (!words.trim().is_empty()).then_some(Said(words))
    }

    /// The words.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What a later record says of an earlier one, with its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remark {
    /// What it says.
    pub mark: Mark,
    /// Why. It is empty for a proposal closed as done.
    pub why: String,
    /// Who wrote it.
    pub written: Written,
}

/// The records that say one thing of an earlier record and carry a reason. What each does to a number is in the
/// record it marks (`Tuning`, `Directness`, `Informativeness`, `Reach`, `Outcome::Void`, `Status`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Of a prediction: its method had been tuned on its cell.
    Tuned,
    /// Of a piece of evidence: its cell stands in for the claim's.
    Indirect,
    /// Of a prediction: its rival would have met it too.
    Uninformative,
    /// Of a prediction: it will never be read.
    Withdrawn,
    /// Of a claim: it speaks of most of its scope.
    Most,
    /// Of a proposal: it is done or dropped.
    Closed,
}

/// A goal edge: `child` is relevant to `parent`, and carries a share of the parent's usefulness.
#[derive(Clone, Debug, PartialEq)]
pub struct Serve {
    /// The claim that serves.
    pub child: String,
    /// The claim served.
    pub parent: String,
    /// The share of the parent's usefulness that the child carries, in (0, 1]. A parent's weights sum to at most 1.
    pub weight: f64,
}

/// An action not yet taken: its cost, what it would test, what it would deliver and what it needs first.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    /// What the action is.
    pub intent: String,
    /// Its cost in hours of the scarce resource.
    pub cost: f64,
    /// The tests it would run.
    pub tests: Vec<Bearing>,
    /// The claims whose delivery it would raise, each with the rise in [0, 1] if it succeeds.
    pub lifts: Vec<(String, f64)>,
    /// The proposals that must be done before it can start.
    pub requires: Vec<String>,
    /// The probability in (0, 1] that it succeeds.
    pub works: f64,
    /// Whether it is still to do.
    pub status: Status,
}

/// A test a proposal would run, as the line it would register: the probabilities in (0, 1) that it holds under the claim
/// and under the claim's rival.
#[derive(Clone, Debug, PartialEq)]
pub struct Bearing {
    /// The claim tested directly.
    pub claim: String,
    /// P(held | claim).
    pub held_if_claim: f64,
    /// P(held | rival).
    pub held_if_rival: f64,
    /// Whether the claim is a method that is adopted if the line holds and left out if it fails (`--adopt`).
    pub adopt: bool,
}

/// Where a proposal stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Still to do.
    Open,
    /// Carried out.
    Done,
    /// Given up.
    Dropped,
    /// Closed as done and as dropped by writers who did not see each other. It leaves the plan.
    Contested,
}

/// Groups of runs declared to be one lineage: made one after another on one question, each informed by the last, so
/// that the later runs are not independent of the earlier ones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lineage {
    /// The names it was declared under: one, or several that a shared group joined.
    pub names: BTreeSet<String>,
    /// Its groups, two or more.
    pub groups: BTreeSet<String>,
}

impl Lineage {
    /// The name its evidence counts under: the least of its groups, so that no lineage shares a name with a group
    /// outside it.
    pub fn representative(&self) -> &str {
        self.groups.first().expect("a lineage has groups")
    }
}

/// Cells declared to be one pool: samples of one system under one learner configuration, such as members drawn from one
/// generator and run with one method, so that evidence on them is one sample and not one per cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pool {
    /// The names it was declared under: one, or several that a shared cell joined.
    pub names: BTreeSet<String>,
    /// Its cells, two or more.
    pub cells: BTreeSet<String>,
}

impl Pool {
    /// The name its evidence counts under: the least of its cells, so that no pool shares a name with a cell outside
    /// it.
    pub fn representative(&self) -> &str {
        self.cells.first().expect("a pool has cells")
    }
}

/// The pool a cell counts in: the pool's representative, and the cell itself where no pool names it.
pub fn pool_of<'a>(pools: &'a [Pool], cell: &'a str) -> &'a str {
    pools.iter().find(|p| p.cells.contains(cell)).map_or(cell, Pool::representative)
}

/// A statement, and what its belief is computed from.
#[derive(Clone, Debug)]
pub struct Claim {
    /// What the claim says.
    pub says: String,
    /// Its first record.
    pub written: Written,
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
    /// How much of its scope it speaks of.
    pub reach: Reach,
    /// What bears on it, in the order of the names.
    pub evidence: Vec<Evidence>,
}

/// How much of its scope a claim speaks of, which decides what a failure in one pool says of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// It holds in the pools where it is tested, and the evidence of every pool bears on that one statement.
    Tested,
    /// It holds in more than half of the pools of its scope, so each pool is one draw (`Most`).
    Most,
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
    /// Its record: a prediction's registration, whose writer its forecast is scored under and whose instant bounds the
    /// evidence it was made from.
    pub written: Written,
    /// The instant of the record its ratio is read from: a prediction's outcome (its registration while it is open),
    /// or the record of a reading or a paper.
    pub at: Instant,
    /// The cell of the claim's scope it was measured in, or the cell it is read into for a paper.
    pub cell: String,
    /// The pool of its cell, named by the pool's least cell, and the cell itself where no pool names it. Evidence from
    /// one pool counts as one sample of one system.
    pub pool: String,
    /// The runs it reads.
    pub group: String,
    /// The lineage of its group, named by the lineage's least group, and the group itself where no lineage names it.
    /// Evidence from one lineage in one pool counts once in each direction.
    pub lineage: String,
    /// The independent units it rests on: seeds, with learners that share data counted as one.
    pub units: u32,
    /// What GRADE would mark against it.
    pub concerns: Vec<Concern>,
    /// Whether its cell is the thing the claim is about.
    pub directness: Directness,
    /// Whether its line tells the claim from its rival.
    pub informativeness: Informativeness,
    /// Where it comes from, and how its ratio is found.
    pub source: Source,
}

impl Evidence {
    /// The steps of the coarse scale by which its ratio moves toward 1: a paper's scope, a tuned method and an
    /// indirect cell each add their own, so that two marks move it twice as far as one.
    pub fn steps(&self) -> u8 {
        let own = match &self.source {
            Source::Reading(_) => 0,
            Source::Paper(_, scope) => scope.steps(),
            Source::Prediction(prediction) => prediction.tuning.steps(),
        };
        own + self.directness.steps()
    }
}

/// Whether a piece of evidence was measured in the thing its claim is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Directness {
    /// Its cell is a cell of the claim's scope, measured with the method the claim is about.
    Direct,
    /// Its cell stands in for the claim's: a control, or a variant of the method the claim is about. It moves the
    /// belief by a ratio one step nearer 1, and its cell is not a tested pool of the claim.
    Indirect,
}

impl Directness {
    /// The steps of the coarse scale by which an indirect piece of evidence moves toward 1.
    pub fn steps(self) -> u8 {
        match self {
            Directness::Direct => 0,
            Directness::Indirect => 1,
        }
    }
}

/// Whether a piece of evidence tells its claim from the rival it was tested against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Informativeness {
    /// The claim and the rival gave the line different chances.
    Informative,
    /// The rival would have met the line as readily as the claim, so the evidence carries a ratio of exactly 1 and
    /// is no trial of the claim. Only a prediction carries it, and its registrant's forecast stays scored.
    Uninformative,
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
    /// The rival explanation it is tested against.
    pub rival: String,
    /// What it stated about its own diagnostic value.
    pub forecast: Forecast,
    /// What happened.
    pub outcome: Outcome,
    /// Who wrote which outcome: nobody while it is open or withdrawn, and each writer where it is contested.
    pub read: Vec<(Written, Outcome)>,
    /// Whether its method was tuned on the cell it tests before it was registered.
    pub tuning: Tuning,
}

/// What the forecaster had seen in the cell a prediction tests, when the prediction was registered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tuning {
    /// Nothing: the method had not been run in the cell.
    Blind,
    /// The method had been tuned on this cell, in response to its results, so that the registered probabilities
    /// favour a claim that the tuning was meant to make hold.
    Tuned,
}

impl Tuning {
    /// The steps of the coarse scale by which a tuned prediction's ratio moves toward 1.
    pub fn steps(self) -> u8 {
        match self {
            Tuning::Blind => 0,
            Tuning::Tuned => 1,
        }
    }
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
    /// Withdrawn before it was read: its runs were invalidated, or were never made. It moves nothing, is not scored
    /// and is no longer an open test. A prediction that was read is never withdrawn: a failure stays a failure.
    Void,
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
