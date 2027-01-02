//! The one place a tree is built: a store's reading at an instant, under a reader's policy, checked once
//! (docs/design.typ, "Records in a store").
//!
//! A command writes a record only when every reading of the store from the record's instant on still builds
//! (`store::write`), so these checks also hold where a record is written: names, ranges, kinds, references, loops and
//! the goal. A store can still hold what a command would refuse, when two copies are joined or another program writes
//! it; then the reading names the first record that fails, and a later write settles it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::{NonZeroU16, NonZeroU64};

use prodrome_dag::dag::Dag;
use prodrome_dag::fold::{Product, read};
use prodrome_dag::policy::Policy;
use prodrome_dag::registers::{Folded, fold};
use prodrome_data::event::{Envelope, Hash};
use prodrome_data::instant::instant_of;
use prodrome_data::schema::Schema;
use prodrome_data::stamp::Stamp;
use prodrome_declared::{Datum, Declared, Registers};
use prodrome_fpl::fpl::{Instant, mk_ref, parse_term};
use prodrome_term::term::{Term, TermF};

use crate::bounds::{Interval, beliefs, composed};
use crate::record::{
    Bar, Bearing, Claim, Concern, Correlation, Directness, End, Evidence, Film, Finding, Forecast, Informativeness,
    Kind, Leaf, Lineage, Mark, Measure, Measurement, Micropaper, Named, NonEmpty, Outcome, Parent, Passage, Picture,
    Pool, Prediction, Prior, Proposal, Reach, Remark, Rule, Run, Said, Scope, Serve, Source, State, Status, Telling,
    Tree, Tuning, View, Written, pool_of,
};
use crate::scale::Step;
use crate::schema::{ADOPT, declaration};
use crate::words::amount;

/// Why a reading does not build, or a record was refused.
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

/// One entity's events as a reading admits them, and its registers.
struct Entity<'a> {
    name: &'a str,
    admitted: Vec<&'a Stamp<Declared>>,
    registers: Registers<'a>,
}

impl<'a> Entity<'a> {
    /// The register's maximal writes.
    fn reading(&self, register: &str) -> Vec<&'a Stamp<Declared>> {
        self.registers.reading(declaration().register(register).expect("the schema declares every register named here"))
    }

    /// The register's one value, and the write that carries it. Two values are a conflict.
    fn one(&self, register: &str) -> Result<(&'a Datum, &'a Declared), Error> {
        let slot = declaration().register(register).expect("the schema declares every register named here");
        match self.reading(register).as_slice() {
            [stamp] => Ok((stamp.event.written(slot).expect("a register's write carries its value"), &stamp.event)),
            [] => fail(format!("{}: its {register} is not written in this reading", self.name)),
            several => {
                let values: Vec<String> = several
                    .iter()
                    .map(|s| format!("{:?} by {}", s.event.written(slot), s.event.actor().as_str()))
                    .collect();
                fail(format!(
                    "{}: its {register} is in conflict ({}); a write that has seen both settles it",
                    self.name,
                    values.join(", ")
                ))
            }
        }
    }

    fn text(&self, register: &str) -> Result<String, Error> {
        match self.one(register)?.0 {
            Datum::Text(text) | Datum::Alternative(text) => Ok(text.clone()),
            other => fail(format!("{}: its {register} is {other:?}, not a text", self.name)),
        }
    }

    fn integer(&self, register: &str) -> Result<i64, Error> {
        match self.one(register)?.0 {
            Datum::Integer(n) => Ok(*n),
            other => fail(format!("{}: its {register} is {other:?}, not an integer", self.name)),
        }
    }

    /// The union of a set register's maximal values: a set that only grows reads every member written.
    fn set(&self, register: &str) -> BTreeSet<String> {
        let slot = declaration().register(register).expect("the schema declares every register named here");
        self.reading(register)
            .iter()
            .filter_map(|s| match s.event.written(slot) {
                Some(Datum::List(items)) => Some(items),
                _ => None,
            })
            .flatten()
            .filter_map(|d| match d {
                Datum::Text(text) | Datum::Alternative(text) => Some(text.clone()),
                _ => None,
            })
            .collect()
    }

    /// A share in thousandths as a number in [0, 1], refused outside (0, 1) where `open`, and outside [0, 1] otherwise.
    fn share(&self, register: &str, open: bool) -> Result<f64, Error> {
        let n = self.integer(register)?;
        let inside = if open { n > 0 && n < 1000 } else { (0..=1000).contains(&n) };
        if !inside {
            let range = if open { "strictly between 0 and 1000" } else { "from 0 to 1000" };
            return fail(format!("{}: its {register} is {n} thousandths; it must lie {range}", self.name));
        }
        Ok(n as f64 / 1000.0)
    }

    fn concerns(&self) -> Result<Vec<Concern>, Error> {
        self.set("concerns")
            .iter()
            .map(|c| match c.as_str() {
                "asymmetric" => Ok(Concern::Asymmetric),
                "selective" => Ok(Concern::Selective),
                other => fail(format!("{}: concern {other:?} is not asymmetric or selective", self.name)),
            })
            .collect()
    }

    fn step(&self) -> Result<Step, Error> {
        let label = self.text("ratio")?;
        Step::written(&label).ok_or_else(|| Error(format!("{}: ratio {label:?} is off the coarse scale", self.name)))
    }

    fn seeds(&self) -> Result<u32, Error> {
        match u32::try_from(self.integer("seeds")?) {
            Ok(n) if n >= 1 => Ok(n),
            _ => fail(format!("{}: seeds counts at least one", self.name)),
        }
    }

    /// Whether the event `mark` names the record. Twins, one mark written over two histories, are one mark.
    fn marked_once(&self, mark: &str, word: &str) -> Result<bool, Error> {
        let mut marks: Vec<&Declared> = Vec::new();
        for event in self.admitted.iter().map(|s| &*s.event).filter(|e| e.constructor() == mark) {
            if !marks.contains(&event) {
                marks.push(event);
            }
        }
        match marks.len() {
            0 => Ok(false),
            1 => Ok(true),
            _ => fail(format!("{}: marked {word} twice; a mark is written once", self.name)),
        }
    }

    fn directness(&self) -> Result<Directness, Error> {
        Ok(if self.marked_once(INDIRECT, "indirect")? { Directness::Indirect } else { Directness::Direct })
    }

    /// The first record that states it: no mark, and nothing that is said of a run once it is launched.
    fn first(&self) -> Written {
        let later = |constructor: &str| mark(constructor).is_some() || matches!(constructor, ENDED | MEASURED | FILMED);
        let own = self.admitted.iter().filter(|s| !later(s.event.constructor())).map(|s| written(&s.event));
        own.min_by(|a, b| (a.at, &a.by).cmp(&(b.at, &b.by))).expect("a name with marks alone was refused")
    }

    /// What later records say of it with a reason, once for twins, the earliest first.
    fn remarks(&self) -> Vec<Remark> {
        let mut all: Vec<Remark> = Vec::new();
        for event in self.admitted.iter().map(|s| &*s.event) {
            // The schema makes the reason the last field of each of these events, and gives it no register, because
            // nothing overwrites it.
            let (Some(mark), Some(Datum::Text(why))) = (mark(event.constructor()), event.data().last()) else {
                continue;
            };
            let remark = Remark { mark, why: why.clone(), written: written(event) };
            if !all.contains(&remark) {
                all.push(remark);
            }
        }
        all.sort_by_key(|remark| remark.written.at);
        all
    }

    /// The instant of the latest write among `stamps`.
    fn latest(stamps: &[&Stamp<Declared>]) -> Instant {
        stamps.iter().map(|s| instant_of(s.event.at())).max().expect("a reading of a written register has a write")
    }
}

fn written(event: &Declared) -> Written {
    Written { by: event.actor().as_str().to_owned(), at: instant_of(event.at()) }
}

/// What an event says of an earlier record, if that is all it does.
fn mark(constructor: &str) -> Option<Mark> {
    match constructor {
        "Tuned" => Some(Mark::Tuned),
        "Voided" => Some(Mark::Withdrawn),
        "Closed" => Some(Mark::Closed),
        INDIRECT => Some(Mark::Indirect),
        UNINFORMATIVE => Some(Mark::Uninformative),
        MOST => Some(Mark::Most),
        _ => None,
    }
}

/// The event that marks a prediction, a reading or a paper as bearing on its claim only indirectly. It names a record
/// of one of those kinds, so it has no kind of its own.
const INDIRECT: &str = "Indirect";

/// The event that marks a prediction as one its rival would have met too. It names a prediction.
const UNINFORMATIVE: &str = "Uninformative";

/// The event that marks a claim tested directly as said of most of its scope. It names a claim.
const MOST: &str = "Most";

/// The event that ends a run.
pub(crate) const ENDED: &str = "Ended";

/// The event that gives a number measured on a run.
pub(crate) const MEASURED: &str = "Measured";

/// The event that names a film that a run made.
pub(crate) const FILMED: &str = "Filmed";

/// The events that are views, a finding, a section that only tells, and a micropaper.
const QUOTED: &str = "Quoted";
const CHARTED: &str = "Charted";
const FOUND: &str = "Found";
const EXPLAINED: &str = "Explained";
const MICROPAPER: &str = "Micropaper";

/// What one entity contributes to a tree.
enum Built {
    Claim(Claim, BTreeSet<String>, f64),
    Evidence {
        claim: String,
        rival: Option<String>,
        evidence: Evidence,
    },
    Lineage(BTreeSet<String>),
    Pool(BTreeSet<String>),
    Goal(Term),
    Serve(Serve),
    Proposal(Proposal),
    Run(Run),
    /// Every finding written under a name.
    Findings(Vec<Finding>),
    Micropaper(Box<Micropaper>),
    Nothing,
}

/// The kinds of entity, each named by the events that write it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    Claim,
    Parent,
    Prediction,
    Reading,
    Paper,
    Run,
    Lineage,
    Pool,
    Goal,
    Serve,
    Proposal,
    Finding,
    Micropaper,
}

fn entry(constructor: &str) -> Entry {
    match constructor {
        "Claimed" => Entry::Claim,
        "Composed" => Entry::Parent,
        "Predicted" | "Recalled" | "Settled" | "Counted" | "Tuned" | "Voided" => Entry::Prediction,
        "Observed" => Entry::Reading,
        "Cited" => Entry::Paper,
        "Launched" | ENDED | MEASURED | FILMED => Entry::Run,
        QUOTED | CHARTED | FOUND => Entry::Finding,
        EXPLAINED | MICROPAPER => Entry::Micropaper,
        "Chained" => Entry::Lineage,
        "Pooled" => Entry::Pool,
        "Aimed" => Entry::Goal,
        "Served" => Entry::Serve,
        "Proposed" | "Closed" => Entry::Proposal,
        other => unreachable!("the schema has no event {other}"),
    }
}

impl fmt::Display for Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Entry::Claim => "claim",
            Entry::Parent => "parent claim",
            Entry::Prediction => "prediction",
            Entry::Reading => "reading",
            Entry::Paper => "paper",
            Entry::Run => "run",
            Entry::Lineage => "lineage",
            Entry::Pool => "pool",
            Entry::Goal => "goal",
            Entry::Serve => "goal edge",
            Entry::Proposal => "proposal",
            Entry::Finding => "finding",
            Entry::Micropaper => "micropaper",
        })
    }
}

/// The sets that declarations make: each declaration's members, joined with every set that shares a member with them,
/// so that the result does not depend on the order of the declarations. Each result holds the names it was declared
/// under and its members, and a set of one member changes nothing and is left out. The least member comes first.
fn join(declared: Vec<(String, BTreeSet<String>)>) -> Vec<(BTreeSet<String>, BTreeSet<String>)> {
    let mut joined: Vec<(BTreeSet<String>, BTreeSet<String>)> = Vec::new();
    for (name, members) in declared {
        let (sharing, apart): (Vec<_>, Vec<_>) = joined.into_iter().partition(|(_, m)| !m.is_disjoint(&members));
        let mut set = (BTreeSet::from([name]), members);
        for (shared_names, shared_members) in sharing {
            set.0.extend(shared_names);
            set.1.extend(shared_members);
        }
        joined = apart;
        joined.push(set);
    }
    joined.retain(|(_, members)| members.len() >= 2);
    joined.sort_by(|a, b| a.1.first().cmp(&b.1.first()));
    joined
}

/// The tree a store reads at `at` (every write, when `None`) under `policy`, checked.
///
/// # Errors
///
/// An entity written as two kinds; a claim name that is not a Prodrome todo id; a prior, a probability or a delivery
/// out of range; a leaf with no cells; a prediction registered twice, whose phase its event may not write, or marked tuned, indirect or withdrawn with no registration read, or withdrawn with an outcome; a record marked indirect twice, or marked indirect and not a prediction, a reading or a paper; a prediction marked uninformative twice, or a record marked uninformative that is not a prediction; a claim marked twice as said of most of its scope, or that mark on a record that is not a claim tested directly; an
/// outcome over runs without stated probabilities; evidence on a claim that is not a leaf, or a rival the claim does
/// not name; a run that names an object which is not a registration in its group; an end, a measurement or a film of a run whose launch
/// is not read, a film without its SHA-256, size, sides or words, a view that names what is no measurement, bars of two
/// quantities or units or below 0, a finding whose picture is no view and no film, or that rests on no claim or on one
/// that is not there, a micropaper that names what is no finding and no section, or holds no finding, an end without the reason it needs, a measurement that replaces what is not a measurement of its run, or one
/// quantity that stands twice on one thing; parts that name an unknown claim or
/// loop; a lineage with no groups; a pool with no cells; two goals; a goal that names an unknown claim, one that delivers nothing, or one
/// whose belief is only an interval; a register in conflict.
pub fn tree(dag: &Dag<Declared>, at: Option<Instant>, policy: &impl Policy<Declared>) -> Result<Tree, Error> {
    let nodes = dag.nodes().map_err(|e| Error(e.to_string()))?;
    // One fold serves the reading and every earlier one, because it does not depend on the instant.
    let folded = fold(&nodes);
    let mut tree = built(&folded, dag, at, policy, Wanted::Everything)?;
    // What a finding's claims were believed when its words were written is a reading of the store at that instant. Where
    // copies of a store were joined and that earlier reading does not build, nothing is said of it.
    for finding in tree.micropapers.values().flat_map(Micropaper::findings) {
        if tree.believed.contains_key(&finding.object) {
            continue;
        }
        let Ok(then) = built(&folded, dag, Some(finding.written.at), policy, Wanted::Beliefs) else { continue };
        let known = beliefs(&then);
        let believed = finding.claims.iter().filter_map(|claim| Some((claim.clone(), *known.get(claim.as_str())?)));
        tree.believed.insert(finding.object, believed.collect());
    }
    Ok(tree)
}

/// The tree without what was believed before: all that a check of a record reads, and all that a command reads to name a
/// measurement.
///
/// # Errors
///
/// Those of [`tree`].
pub fn checked(dag: &Dag<Declared>, at: Option<Instant>, policy: &impl Policy<Declared>) -> Result<Tree, Error> {
    let nodes = dag.nodes().map_err(|e| Error(e.to_string()))?;
    built(&fold(&nodes), dag, at, policy, Wanted::Everything)
}

/// What a reading builds.
#[derive(Clone, Copy)]
enum Wanted {
    /// All that the store holds.
    Everything,
    /// What a belief is computed from: no run, finding or micropaper, none of which moves one.
    Beliefs,
}

/// The tree of the folded store, as `checked` says it.
fn built(
    folded: &Folded<Declared>,
    dag: &Dag<Declared>,
    at: Option<Instant>,
    policy: &impl Policy<Declared>,
    wanted: Wanted,
) -> Result<Tree, Error> {
    let mut claims = BTreeMap::new();
    let mut rivals = BTreeMap::new();
    let mut delivery = BTreeMap::new();
    let mut evidence = Vec::new();
    let mut declared = Vec::new();
    let mut pooled = Vec::new();
    let mut goals = Vec::new();
    let mut serves = Vec::new();
    let mut proposals = BTreeMap::new();
    let mut runs = BTreeMap::new();
    let mut remarks = BTreeMap::new();
    let mut findings = Vec::new();
    let mut micropapers = BTreeMap::new();
    let mut latest = None;
    for (key, stream) in folded.entities() {
        let admitted: Vec<&Stamp<Declared>> = stream
            .iter()
            .filter(|s| at.is_none_or(|t| instant_of(s.event.at()) <= t) && policy.standing(&s.name, &s.event).binds())
            .collect();
        if admitted.is_empty() {
            continue;
        }
        latest = latest.max(Some(Entity::latest(&admitted)));
        let name = key.as_ref();
        let named: Vec<&Stamp<Declared>> = admitted
            .iter()
            .copied()
            .filter(|s| !matches!(s.event.constructor(), INDIRECT | UNINFORMATIVE | MOST))
            .collect();
        let Some(first) = named.first() else {
            return fail(format!("{name}: it is marked, but no record of it is read here"));
        };
        let kind = entry(first.event.constructor());
        let marked = |mark: &str| admitted.iter().any(|s| s.event.constructor() == mark);
        if marked(INDIRECT) && !matches!(kind, Entry::Prediction | Entry::Reading | Entry::Paper) {
            return fail(format!("{name}: it is marked indirect, but a {kind} names no cell"));
        }
        if marked(UNINFORMATIVE) && !matches!(kind, Entry::Prediction) {
            return fail(format!("{name}: it is marked uninformative, but a {kind} is no prediction"));
        }
        if marked(MOST) && !matches!(kind, Entry::Claim) {
            return fail(format!(
                "{name}: it is marked as said of most of its scope, but a {kind} is not a claim tested directly"
            ));
        }
        if let Some(other) = named.iter().find(|s| entry(s.event.constructor()) != kind) {
            return fail(format!(
                "{name}: written as a {kind} and as a {}; a name is one kind of record",
                entry(other.event.constructor())
            ));
        }
        match (wanted, kind) {
            (Wanted::Beliefs, Entry::Run | Entry::Finding | Entry::Micropaper) => continue,
            (
                Wanted::Beliefs,
                Entry::Claim
                | Entry::Parent
                | Entry::Prediction
                | Entry::Reading
                | Entry::Paper
                | Entry::Lineage
                | Entry::Pool
                | Entry::Goal
                | Entry::Serve
                | Entry::Proposal,
            )
            | (Wanted::Everything, _) => {}
        }
        let entity = Entity { name, admitted, registers: read(stream, at, policy) };
        let said = entity.remarks();
        if !said.is_empty() {
            remarks.insert(name.to_owned(), said);
        }
        match build(&entity, kind, dag)? {
            Built::Claim(claim, claim_rivals, delivers) => {
                mk_ref(name.to_owned()).map_err(|e| Error(format!("{name}: {}", e.0)))?;
                rivals.insert(name.to_owned(), claim_rivals);
                delivery.insert(name.to_owned(), delivers);
                claims.insert(name.to_owned(), claim);
            }
            Built::Evidence { claim, rival, evidence: e } => evidence.push((claim, rival, e)),
            Built::Lineage(groups) => declared.push((name.to_owned(), groups)),
            Built::Pool(cells) => pooled.push((name.to_owned(), cells)),
            Built::Goal(term) => goals.push((name.to_owned(), term)),
            Built::Serve(serve) => serves.push((name.to_owned(), serve)),
            Built::Proposal(proposal) => {
                proposals.insert(name.to_owned(), proposal);
            }
            Built::Run(run) => {
                runs.insert(name.to_owned(), run);
            }
            Built::Findings(found) => findings.extend(found),
            Built::Micropaper(micropaper) => {
                micropapers.insert(name.to_owned(), *micropaper);
            }
            Built::Nothing => {}
        }
    }
    // Each piece of evidence arrives counting in its own group and cell; the lineages and pools that group them into
    // units are known only now.
    let lineages: Vec<Lineage> = join(declared).into_iter().map(|(names, groups)| Lineage { names, groups }).collect();
    let pools: Vec<Pool> = join(pooled).into_iter().map(|(names, cells)| Pool { names, cells }).collect();
    for (claim, rival, mut e) in evidence {
        e.lineage = lineages
            .iter()
            .find(|l| l.groups.contains(&e.group))
            .map_or_else(|| e.group.clone(), |l| l.representative().to_owned());
        e.pool = pool_of(&pools, &e.cell).to_owned();
        let Some(Claim { kind: Kind::Leaf(leaf), .. }) = claims.get_mut(&claim) else {
            return fail(format!("{}: it bears on {claim}, which is not a claim tested directly", e.id));
        };
        if let Some(rival) = rival.filter(|r| !rivals[&claim].contains(r)) {
            return fail(format!("{}: its rival {rival:?} is not one of {claim}'s rivals", e.id));
        }
        leaf.evidence.push(e);
    }
    check_parts(&claims)?;
    let (delivers, goal) = match goals.as_slice() {
        [] => (BTreeMap::new(), None),
        [(name, term)] => (goal(name, term, &claims, &delivery)?, Some(term.clone())),
        [(a, _), (b, _), ..] => return fail(format!("{a} and {b} are both goals; a store has one")),
    };
    let serves = check_serves(serves, &claims)?;
    check_proposals(&proposals, &claims)?;
    // A finding that no micropaper names is checked too, and so is one that a micropaper names before its date.
    let named = micropapers.values().flat_map(Micropaper::findings);
    check_findings(findings.iter().chain(named), &claims)?;
    let tree = Tree {
        at: at.or(latest).unwrap_or(Instant::MIN),
        claims,
        delivers,
        lineages,
        pools,
        goal,
        serves,
        proposals,
        runs,
        remarks,
        micropapers,
        believed: BTreeMap::new(),
    };
    // Whether a belief is one number depends on the correlation marks alone, so no evidence is weighed here.
    let known = composed(&tree, tree.delivers.keys(), None, |_, _| Interval::exact(0.0));
    if let Some(name) = tree.delivers.keys().find(|name| known[name.as_str()].point.is_none()) {
        return fail(format!(
            "{name}: the goal names it, but its belief is only an interval; mark its parts' correlation"
        ));
    }
    Ok(tree)
}

fn build(entity: &Entity<'_>, kind: Entry, dag: &Dag<Declared>) -> Result<Built, Error> {
    let name = entity.name;
    Ok(match kind {
        Entry::Claim => {
            let (_, prior_by) = entity.one("prior")?;
            let cells: Vec<String> = entity.set("cells").into_iter().collect();
            if cells.is_empty() {
                return fail(format!("{name}: a claim tested directly needs the cells of its scope"));
            }
            let prior = Prior {
                p: entity.share("prior", true)?,
                by: prior_by.actor().as_str().to_owned(),
                why: entity.text("why")?,
            };
            let reach =
                if entity.marked_once(MOST, "as said of most of its scope")? { Reach::Most } else { Reach::Tested };
            Built::Claim(
                Claim {
                    says: entity.text("says")?,
                    written: entity.first(),
                    kind: Kind::Leaf(Leaf { prior, cells, reach, evidence: Vec::new() }),
                },
                entity.set("rivals"),
                entity.share("delivers", false)?,
            )
        }
        Entry::Parent => {
            let rule = match entity.text("rule")?.as_str() {
                "all" => Rule::All,
                "any" => Rule::Any,
                other => unreachable!("the schema's rule has no alternative {other}"),
            };
            let correlation = match entity.text("correlation")?.as_str() {
                "unmarked" => Correlation::Unmarked,
                "independent" => Correlation::Independent,
                "correlated" => Correlation::Correlated,
                other => unreachable!("the schema's correlation has no alternative {other}"),
            };
            let parts: Vec<String> = match entity.one("parts")?.0 {
                Datum::List(items) => items
                    .iter()
                    .filter_map(|d| match d {
                        Datum::Text(t) => Some(t.clone()),
                        _ => None,
                    })
                    .collect(),
                other => return fail(format!("{name}: its parts are {other:?}, not a list")),
            };
            if parts.is_empty() || parts.iter().any(|p| p == name) {
                return fail(format!("{name}: a parent needs parts other than itself"));
            }
            Built::Claim(
                Claim {
                    says: entity.text("says")?,
                    written: entity.first(),
                    kind: Kind::Parent(Parent { rule, parts, correlation }),
                },
                BTreeSet::new(),
                entity.share("delivers", false)?,
            )
        }
        Entry::Prediction => prediction(entity)?,
        Entry::Reading | Entry::Paper => {
            let source = match kind {
                Entry::Paper => Source::Paper(
                    entity.step()?,
                    match entity.text("scope")?.as_str() {
                        "same" => Scope::Same,
                        "near" => Scope::Near,
                        "far" => Scope::Far,
                        other => unreachable!("the schema's scope has no alternative {other}"),
                    },
                ),
                _ => Source::Reading(entity.step()?),
            };
            let group = entity.text("group")?;
            Built::Evidence {
                claim: entity.text("claim")?,
                rival: None,
                evidence: Evidence {
                    id: name.to_owned(),
                    written: written(entity.one("ratio")?.1),
                    at: Entity::latest(&entity.reading("ratio")),
                    cell: entity.text("cell")?,
                    pool: entity.text("cell")?,
                    group: group.clone(),
                    lineage: group,
                    units: entity.seeds()?,
                    concerns: entity.concerns()?,
                    directness: entity.directness()?,
                    informativeness: Informativeness::Informative,
                    source,
                },
            }
        }
        Entry::Run => {
            if !entity.admitted.iter().any(|s| s.event.constructor() == "Launched") {
                return fail(format!(
                    "{name}: it has an end, a measurement or a film, but no launch of it is read here"
                ));
            }
            let group = entity.text("group")?;
            let Datum::List(tests) = entity.one("tests")?.0 else {
                return fail(format!("{name}: its tests are not a list"));
            };
            let slot = declaration().register("group").expect("the schema declares it");
            let mut tested_by_it = Vec::new();
            for test in tests {
                let registration = match test {
                    Datum::Reference(hash) => dag.get(hash),
                    _ => None,
                };
                let tested = match registration {
                    Some(Envelope::Change(change)) if change.event.constructor() == "Predicted" => {
                        tested_by_it.push(change.event.key().as_ref().to_owned());
                        change.event.written(slot)
                    }
                    _ => return fail(format!("{name}: it tests {test:?}, which is not a registered prediction here")),
                };
                if tested != Some(&Datum::Text(group.clone())) {
                    return fail(format!("{name}: it runs the group {group}, and tests a prediction of another group"));
                }
            }
            Built::Run(Run {
                tests: tested_by_it,
                command: entity.text("command")?,
                written: entity.first(),
                state: state(entity)?,
                measurements: measurements(entity, dag)?,
                films: films(entity)?,
            })
        }
        Entry::Finding => findings(entity, dag)?,
        Entry::Micropaper => micropaper(entity, dag)?,
        Entry::Lineage => {
            let groups = entity.set("groups");
            if groups.is_empty() {
                return fail(format!("{name}: a lineage needs groups"));
            }
            Built::Lineage(groups)
        }
        Entry::Pool => {
            let cells = entity.set("members");
            if cells.is_empty() {
                return fail(format!("{name}: a pool needs cells"));
            }
            Built::Pool(cells)
        }
        Entry::Serve => {
            let weight = entity.share("weight", false)?;
            if weight == 0.0 {
                return fail(format!("{name}: a goal edge carries a weight above 0"));
            }
            Built::Serve(Serve { child: entity.text("child")?, parent: entity.text("parent")?, weight })
        }
        Entry::Proposal => {
            if !entity.admitted.iter().any(|s| s.event.constructor() == "Proposed") {
                return Ok(Built::Nothing);
            }
            Built::Proposal(proposal(entity)?)
        }
        Entry::Goal => {
            let text = entity.text("term")?;
            Built::Goal(parse_term(&text).map_err(|e| Error(format!("{name}: its term does not parse: {}", e.0)))?)
        }
    })
}

/// Whether a run has ended, and how. The ends are a chain, so the greatest one written is the only one that its register
/// reads; where several writers wrote it apart, the first of them is the one who says it.
fn state(entity: &Entity<'_>) -> Result<State, Error> {
    let name = entity.name;
    let first = entity.reading("end").into_iter().min_by_key(|s| (instant_of(s.event.at()), s.event.actor().as_str()));
    let Some(stamp) = first else { return Ok(State::Going) };
    let [.., Datum::Alternative(word), Datum::Text(reason)] = stamp.event.data() else {
        unreachable!("the schema ends {ENDED} with its end and its reason")
    };
    let end = match (word.as_str(), Said::new(reason.as_str())) {
        ("well", None) => End::Well,
        ("well", Some(_)) => return fail(format!("{name}: it ended well, which takes no reason")),
        ("failed", Some(why)) => End::Failed(why),
        ("lost", Some(why)) => End::Lost(why),
        (word, _) => return fail(format!("{name}: it ended as {word}, which needs its reason")),
    };
    Ok(State::Ended { end, written: written(&stamp.event) })
}

/// What a `Measured` event says: the measurement, and the objects it replaces.
fn measured(event: &Declared) -> Result<(Measure, Vec<Hash>), Error> {
    let [.., Datum::Text(quantity), Datum::Real(value), Datum::Text(unit), Datum::Text(on), Datum::List(replaces)] =
        event.data()
    else {
        unreachable!("the schema ends {MEASURED} with these fields")
    };
    let said = |field: &str, words: &str| {
        Said::new(words).ok_or_else(|| Error(format!("{}: a measurement says its {field}", event.key().as_ref())))
    };
    let replaces = replaces.iter().filter_map(|d| match d {
        Datum::Reference(hash) => Some(*hash),
        _ => None,
    });
    let of = Measure {
        quantity: said("quantity", quantity)?,
        value: *value,
        unit: said("unit", unit)?,
        on: said("thing measured on", on)?,
    };
    Ok((of, replaces.collect()))
}

/// The measurements among `events`, all of the run `run`, that no other among them replaces. Twins, one event written over
/// two histories, are one measurement: it stands once, and what replaces one of them replaces both.
pub(crate) fn stands<'a>(
    run: &str,
    events: Vec<(Hash, &'a Declared)>,
    dag: &'a Dag<Declared>,
) -> Result<Vec<(Hash, Measure)>, Error> {
    let mut replaced: Vec<&Declared> = Vec::new();
    for (_, event) in &events {
        for hash in measured(event)?.1 {
            match dag.get(&hash).and_then(Envelope::event) {
                Some(old) if old.constructor() == MEASURED && old.key().as_ref() == run => replaced.push(old),
                _ => return fail(format!("{run}: a measurement replaces {}, which is not one of it", hash.to_hex())),
            }
        }
    }
    let mut standing: Vec<(Hash, &Declared)> = Vec::new();
    for (hash, event) in events {
        if !replaced.contains(&event) && !standing.iter().any(|(_, other)| *other == event) {
            standing.push((hash, event));
        }
    }
    standing.into_iter().map(|(hash, event)| Ok((hash, measured(event)?.0))).collect()
}

/// The measurements of a run that stand, each with what it replaced. One quantity stands once on one thing.
fn measurements(entity: &Entity<'_>, dag: &Dag<Declared>) -> Result<Vec<Measurement>, Error> {
    let admitted = |hash: &Hash| entity.admitted.iter().find(|s| s.name == *hash);
    fn whole<'a>(
        hash: Hash,
        admitted: &dyn Fn(&Hash) -> Option<&'a &'a Stamp<Declared>>,
    ) -> Option<Result<Measurement, Error>> {
        let event = &admitted(&hash)?.event;
        Some(measured(event).and_then(|(of, replaces)| {
            let replaces = replaces.into_iter().filter_map(|old| whole(old, admitted)).collect::<Result<_, _>>()?;
            Ok(Measurement { of, object: hash, written: written(event), replaces })
        }))
    }
    let events = entity.admitted.iter().filter(|s| s.event.constructor() == MEASURED).map(|s| (s.name, &*s.event));
    let mut standing: Vec<Measurement> = stands(entity.name, events.collect(), dag)?
        .into_iter()
        .filter_map(|(hash, _)| whole(hash, &admitted))
        .collect::<Result<_, _>>()?;
    fn key(m: &Measurement) -> (&Said, &Said) {
        (&m.of.quantity, &m.of.on)
    }
    standing.sort_by(|a, b| (key(a), a.written.at, a.object).cmp(&(key(b), b.written.at, b.object)));
    match standing.windows(2).find(|pair| key(&pair[0]) == key(&pair[1])) {
        Some([a, b]) => fail(format!(
            "{}: {} on {} is measured as {} and as {}; a measurement that replaces what stands settles it",
            entity.name,
            a.of.quantity.as_str(),
            a.of.on.as_str(),
            amount(&a.of),
            amount(&b.of),
        )),
        _ => Ok(standing),
    }
}

/// What a `Filmed` event says.
fn film(event: &Declared) -> Result<Film, Error> {
    let name = event.key().as_ref();
    let [
        ..,
        Datum::Text(sha256),
        Datum::Integer(bytes),
        Datum::Integer(wide),
        Datum::Integer(high),
        Datum::Text(shows),
    ] = event.data()
    else {
        unreachable!("the schema ends {FILMED} with these fields")
    };
    let side = |n: i64| u16::try_from(n).ok().and_then(NonZeroU16::new);
    let sides = side(*wide).zip(side(*high));
    let bytes = u64::try_from(*bytes).ok().and_then(NonZeroU64::new);
    match (Hash::new(sha256.as_str()), bytes, sides, Said::new(shows.as_str())) {
        (Ok(sha256), Some(bytes), Some((wide, high)), Some(shows)) => Ok(Film { sha256, bytes, wide, high, shows }),
        _ => fail(format!(
            "{name}: a film has the SHA-256 of its bytes, at least one byte, sides from 1 to 65535 and what it shows"
        )),
    }
}

/// The films of a run, once for twins.
fn films(entity: &Entity<'_>) -> Result<Vec<Film>, Error> {
    let mut all = Vec::new();
    for event in entity.admitted.iter().map(|s| &*s.event).filter(|e| e.constructor() == FILMED) {
        let film = film(event)?;
        if !all.contains(&film) {
            all.push(film);
        }
    }
    all.sort_by_key(|film| film.sha256);
    Ok(all)
}

/// The event that the object `hash` holds, where the store has it.
fn referred<'a>(finding: &str, hash: &Hash, dag: &'a Dag<Declared>) -> Result<&'a Declared, Error> {
    dag.get(hash)
        .and_then(Envelope::event)
        .ok_or_else(|| Error(format!("{finding}: it names {}, which is not in the store", hash.to_hex())))
}

fn references(data: &Datum) -> impl Iterator<Item = Hash> {
    let Datum::List(items) = data else { unreachable!("the schema types this field as a list") };
    items.iter().filter_map(|d| match d {
        Datum::Reference(hash) => Some(*hash),
        _ => None,
    })
}

fn texts(data: &Datum) -> impl Iterator<Item = &str> {
    let Datum::List(items) = data else { unreachable!("the schema types this field as a list") };
    items.iter().filter_map(|d| match d {
        Datum::Text(text) => Some(text.as_str()),
        _ => None,
    })
}

/// A text of a finding, which says something.
fn words(finding: &str, field: &str, text: &str) -> Result<Said, Error> {
    Said::new(text).ok_or_else(|| Error(format!("{finding}: it says its {field}")))
}

/// The measurement that the object `hash` is, as a view names it.
fn named(finding: &str, hash: &Hash, dag: &Dag<Declared>) -> Result<Named, Error> {
    let event = referred(finding, hash, dag)?;
    if event.constructor() != MEASURED {
        return fail(format!("{finding}: a view names {}, which is no measurement", hash.to_hex()));
    }
    Ok(Named { run: event.key().as_ref().to_owned(), of: measured(event)?.0, written: written(event) })
}

/// The view that a `Quoted` or `Charted` event says. Its checks read the measurements as they were written, which never
/// change, so that a correction cannot make a view that was accepted unreadable.
fn view(finding: &str, event: &Declared, dag: &Dag<Declared>) -> Result<View, Error> {
    if event.constructor() == QUOTED {
        let [.., Datum::Text(before), Datum::Reference(of), Datum::Text(after)] = event.data() else {
            unreachable!("the schema ends {QUOTED} with these fields")
        };
        return Ok(View::Number { before: before.clone(), of: named(finding, of, dag)?, after: after.clone() });
    }
    let [.., labels, bars] = event.data() else { unreachable!("the schema ends {CHARTED} with its labels and bars") };
    let labels = texts(labels).map(|label| words(finding, "labels", label)).collect::<Result<Vec<_>, _>>()?;
    let bars = references(bars).map(|of| named(finding, &of, dag)).collect::<Result<Vec<_>, _>>()?;
    if labels.len() != bars.len() {
        return fail(format!("{finding}: {} labels for {} bars", labels.len(), bars.len()));
    }
    let Some(bars) = NonEmpty::of(labels.into_iter().zip(bars).map(|(label, of)| Bar { label, of })) else {
        return fail(format!("{finding}: a view of bars has at least one"));
    };
    for bar in bars.iter() {
        let (first, of) = (&bars.first.of.of, &bar.of.of);
        if (&of.quantity, &of.unit) != (&first.quantity, &first.unit) {
            return fail(format!(
                "{finding}: its bars are {} in {} and {} in {}; bars are one quantity in one unit",
                first.quantity.as_str(),
                first.unit.as_str(),
                of.quantity.as_str(),
                of.unit.as_str()
            ));
        }
        if of.value.get() < 0.0 {
            return fail(format!("{finding}: a bar is {}; no bar is below 0", amount(of)));
        }
    }
    Ok(View::Bars(bars))
}

/// The picture that the object `hash` is: a view, or a film of a run.
fn picture(of: &str, hash: &Hash, dag: &Dag<Declared>) -> Result<Picture, Error> {
    let event = referred(of, hash, dag)?;
    match event.constructor() {
        QUOTED | CHARTED => Ok(Picture::View(view(of, event, dag)?)),
        FILMED => Ok(Picture::Film { run: event.key().as_ref().to_owned(), film: film(event)? }),
        _ => fail(format!("{of}: it pictures {}, which is no view and no film", hash.to_hex())),
    }
}

/// The finding that the `Found` event `event`, the object `object`, says.
fn finding(object: Hash, event: &Declared, dag: &Dag<Declared>) -> Result<Finding, Error> {
    let name = event.key().as_ref();
    let [.., Datum::Text(says), claims, Datum::Reference(pictured)] = event.data() else {
        unreachable!("the schema ends {FOUND} with these fields")
    };
    let mut named: Vec<String> = Vec::new();
    for claim in texts(claims) {
        if named.iter().any(|other| other == claim) {
            return fail(format!("{name}: it names the claim {claim} twice"));
        }
        named.push(claim.to_owned());
    }
    let Some(claims) = NonEmpty::of(named) else {
        return fail(format!("{name}: a finding rests on a claim"));
    };
    Ok(Finding {
        object,
        name: name.to_owned(),
        says: words(name, "finding", says)?,
        claims,
        picture: picture(name, pictured, dag)?,
        written: written(event),
    })
}

/// Every finding written under a name. Each view is checked too, so that none that a finding could not show is written.
fn findings(entity: &Entity<'_>, dag: &Dag<Declared>) -> Result<Built, Error> {
    let mut all = Vec::new();
    for stamp in &entity.admitted {
        match stamp.event.constructor() {
            QUOTED | CHARTED => _ = view(entity.name, &stamp.event, dag)?,
            FOUND => all.push(finding(stamp.name, &stamp.event, dag)?),
            _ => {}
        }
    }
    Ok(Built::Findings(all))
}

/// The section that an `Explained` event says.
fn telling(event: &Declared, dag: &Dag<Declared>) -> Result<Telling, Error> {
    let name = event.key().as_ref();
    let [.., Datum::Text(heading), Datum::Text(paragraph), pictures] = event.data() else {
        unreachable!("the schema ends {EXPLAINED} with these fields")
    };
    Ok(Telling {
        heading: words(name, "heading", heading)?,
        words: words(name, "words", paragraph)?,
        pictures: references(pictures).map(|hash| picture(name, &hash, dag)).collect::<Result<_, _>>()?,
        written: written(event),
    })
}

/// A micropaper: the version that stands, with its findings and sections. Every section written under the name is
/// checked, so that none that a micropaper could not name is written.
fn micropaper(entity: &Entity<'_>, dag: &Dag<Declared>) -> Result<Built, Error> {
    let name = entity.name;
    for stamp in &entity.admitted {
        if stamp.event.constructor() == EXPLAINED {
            telling(&stamp.event, dag)?;
        }
    }
    if !entity.admitted.iter().any(|s| s.event.constructor() == MICROPAPER) {
        return Ok(Built::Nothing);
    }
    let (_, event) = entity.one("asks")?;
    let [.., Datum::Text(title), Datum::Text(asks), sections, builds_on] = event.data() else {
        unreachable!("the schema ends {MICROPAPER} with these fields")
    };
    let mut opening = Vec::new();
    let mut passages: Vec<Passage> = Vec::new();
    for hash in references(sections) {
        let section = referred(name, &hash, dag)?;
        match section.constructor() {
            FOUND => passages.push(Passage { finding: finding(hash, section, dag)?, after: Vec::new() }),
            EXPLAINED => {
                let told = telling(section, dag)?;
                passages.last_mut().map_or(&mut opening, |passage| &mut passage.after).push(told);
            }
            _ => return fail(format!("{name}: {} is no finding and no section", hash.to_hex())),
        }
    }
    let Some(findings) = NonEmpty::of(passages) else {
        return fail(format!("{name}: a micropaper holds a finding"));
    };
    Ok(Built::Micropaper(Box::new(Micropaper {
        title: words(name, "title", title)?,
        asks: words(name, "question", asks)?,
        opening,
        findings,
        builds_on: texts(builds_on).map(|on| words(name, "sources", on)).collect::<Result<_, _>>()?,
        written: written(event),
    })))
}

/// Refuses a finding that rests on a claim that the reading does not hold.
fn check_findings<'a>(
    findings: impl IntoIterator<Item = &'a Finding>,
    claims: &BTreeMap<String, Claim>,
) -> Result<(), Error> {
    for finding in findings {
        if let Some(claim) = finding.claims.iter().find(|claim| !claims.contains_key(*claim)) {
            return fail(format!("{}: it rests on {claim}, which is not a claim", finding.name));
        }
    }
    Ok(())
}

/// The items of a register that holds a list of texts.
fn items(entity: &Entity<'_>, register: &str) -> Result<Vec<String>, Error> {
    match entity.one(register)?.0 {
        Datum::List(items) => Ok(items
            .iter()
            .filter_map(|d| match d {
                Datum::Text(t) => Some(t.clone()),
                _ => None,
            })
            .collect()),
        other => fail(format!("{}: its {register} is {other:?}, not a list", entity.name)),
    }
}

/// A proposal: what it says and where it stands. Its claims and requirements are checked once all are read.
fn proposal(entity: &Entity<'_>) -> Result<Proposal, Error> {
    let name = entity.name;
    let cost = entity.integer("cost")?;
    if cost <= 0 {
        return fail(format!("{name}: its cost is {cost} thousandths of an hour; it must be above 0"));
    }
    let works = entity.share("works", false)?;
    if works == 0.0 {
        return fail(format!("{name}: its chance of working is above 0"));
    }
    // An item is `claim:a[:b]`, the claim named first and each number in thousandths.
    let numbers = |item: &str, count: usize| -> Result<(String, Vec<f64>), Error> {
        let mut parts = item.rsplitn(count + 1, ':');
        let numbers: Option<Vec<f64>> =
            (0..count).map(|_| parts.next()?.parse::<i64>().ok().map(|n| n as f64 / 1000.0)).collect();
        match (parts.next(), numbers) {
            (Some(claim), Some(mut numbers)) => {
                numbers.reverse();
                Ok((claim.to_owned(), numbers))
            }
            _ => fail(format!("{name}: {item:?} is not a claim and {count} number(s) in thousandths")),
        }
    };
    let mut tests = Vec::new();
    for item in items(entity, "bears")? {
        let (item, adopt) = match item.strip_suffix(ADOPT) {
            Some(rest) => (rest.to_owned(), true),
            None => (item, false),
        };
        let (claim, n) = numbers(&item, 2)?;
        if n.iter().any(|p| *p <= 0.0 || *p >= 1.0) {
            return fail(format!("{name}: the probabilities of its test of {claim} lie strictly between 0 and 1"));
        }
        tests.push(Bearing { claim, held_if_claim: n[0], held_if_rival: n[1], adopt });
    }
    let mut lifts = Vec::new();
    for item in items(entity, "lifts")? {
        let (claim, n) = numbers(&item, 1)?;
        if !(0.0..=1.0).contains(&n[0]) {
            return fail(format!("{name}: its lift of {claim} lies from 0 to 1"));
        }
        lifts.push((claim, n[0]));
    }
    let states: BTreeSet<&str> = entity
        .reading("status")
        .iter()
        .filter_map(|s| match s.event.written(declaration().register("status").expect("the schema declares it")) {
            Some(Datum::Alternative(p)) => Some(p.as_str()),
            _ => None,
        })
        .collect();
    let status = match states.iter().copied().collect::<Vec<_>>().as_slice() {
        ["open"] => Status::Open,
        ["done"] => Status::Done,
        ["dropped"] => Status::Dropped,
        _ => Status::Contested,
    };
    Ok(Proposal {
        intent: entity.text("intent")?,
        cost: cost as f64 / 1000.0,
        tests,
        lifts,
        requires: items(entity, "requires")?,
        works,
        status,
    })
}

/// A prediction: its one registration, the phase its outcome reached, and what it bears on.
fn prediction(entity: &Entity<'_>) -> Result<Built, Error> {
    let name = entity.name;
    let phase = declaration().register("phase").expect("the schema declares it");
    let marked = |mark: &str| entity.admitted.iter().any(|s| s.event.constructor() == mark);
    for stamp in entity
        .admitted
        .iter()
        .filter(|s| !matches!(s.event.constructor(), "Tuned" | "Voided" | INDIRECT | UNINFORMATIVE))
    {
        let written = match stamp.event.written(phase) {
            Some(Datum::Alternative(p)) => p.as_str(),
            _ => "",
        };
        let allowed: &[&str] = match stamp.event.constructor() {
            "Predicted" => &["registered"],
            "Counted" => &["counted"],
            _ => &["held", "failed"],
        };
        if !allowed.contains(&written) {
            return fail(format!("{name}: a {} may not write the phase {written:?}", stamp.event.constructor()));
        }
    }
    // Twins, one event written over two histories, are one registration.
    let mut registrations: Vec<&Declared> = Vec::new();
    for event in entity.admitted.iter().map(|s| &*s.event) {
        if matches!(event.constructor(), "Predicted" | "Recalled") && !registrations.contains(&event) {
            registrations.push(event);
        }
    }
    let registration = match registrations.as_slice() {
        // An outcome whose registration does not bind in this reading is left out of it. A tuned mark and a
        // withdrawal have no such excuse: each names a registration, and is dated at or after it.
        [] if marked("Tuned") => {
            return fail(format!("{name}: it is marked tuned, but no registration of it is read here"));
        }
        [] if marked(INDIRECT) => {
            return fail(format!("{name}: it is marked indirect, but no registration of it is read here"));
        }
        [] if marked(UNINFORMATIVE) => {
            return fail(format!("{name}: it is marked uninformative, but no registration of it is read here"));
        }
        [] if marked("Voided") => {
            return fail(format!("{name}: it is withdrawn, but no registration of it is read here"));
        }
        [] => return Ok(Built::Nothing),
        [one] => *one,
        _ => return fail(format!("{name}: registered twice; a changed line is a new prediction")),
    };
    let field = |register: &str| {
        registration.written(declaration().register(register).expect("the schema declares it")).cloned()
    };
    let integer = |register: &str| match field(register) {
        Some(Datum::Integer(n)) => n,
        _ => unreachable!("the schema types {register} as an integer"),
    };
    let text = |register: &str| match field(register) {
        Some(Datum::Text(t) | Datum::Alternative(t)) => t,
        _ => unreachable!("the schema types {register} as a text"),
    };
    let probability = |register: &str| {
        let n = integer(register);
        if n > 0 && n < 1000 {
            Ok(n as f64 / 1000.0)
        } else {
            fail(format!("{name}: its {register} is {n} thousandths; it must lie strictly between 0 and 1000"))
        }
    };
    let forecast = match registration.constructor() {
        "Predicted" => Forecast::Stated {
            held_if_claim: probability("held_if_claim")?,
            held_if_rival: probability("held_if_rival")?,
        },
        _ => Forecast::Unstated(
            Step::written(&text("ratio")).ok_or_else(|| Error(format!("{name}: its ratio is off the coarse scale")))?,
        ),
    };
    let reached = entity.reading("phase");
    let phases: BTreeSet<&str> = reached
        .iter()
        .filter_map(|s| match s.event.written(phase) {
            Some(Datum::Alternative(p)) => Some(p.as_str()),
            _ => None,
        })
        .collect();
    let outcome = match phases.iter().copied().collect::<Vec<_>>().as_slice() {
        ["registered"] if marked("Voided") => Outcome::Void,
        _ if marked("Voided") => {
            return fail(format!("{name}: it is withdrawn and has an outcome; a test that was read is not withdrawn"));
        }
        ["registered"] => Outcome::Open,
        ["held"] => Outcome::Held,
        ["failed"] => Outcome::Failed,
        ["counted"] => {
            let count = |register: &str| {
                u32::try_from(entity.integer(register)?)
                    .map_err(|_| Error(format!("{name}: its {register} is not a count")))
            };
            let (held, failed) = (count("runs_held")?, count("runs_failed")?);
            if held + failed == 0 {
                return fail(format!("{name}: an outcome over runs counts at least one run"));
            }
            if matches!(forecast, Forecast::Unstated(_)) {
                return fail(format!("{name}: an exact ratio over runs needs the two registered probabilities"));
            }
            Outcome::Runs { held, failed }
        }
        _ => Outcome::Contested,
    };
    let units = match outcome {
        Outcome::Runs { held, failed } => held + failed,
        _ => match u32::try_from(integer("seeds")) {
            Ok(n) if n >= 1 => n,
            _ => return fail(format!("{name}: seeds counts at least one")),
        },
    };
    Ok(Built::Evidence {
        claim: text("claim"),
        rival: Some(text("rival")),
        evidence: Evidence {
            id: name.to_owned(),
            written: written(registration),
            at: match outcome {
                Outcome::Open => instant_of(registration.at()),
                _ => Entity::latest(&reached),
            },
            cell: text("cell"),
            pool: text("cell"),
            group: text("group"),
            lineage: text("group"),
            units,
            concerns: entity.concerns()?,
            directness: entity.directness()?,
            informativeness: if entity.marked_once(UNINFORMATIVE, "uninformative")? {
                Informativeness::Uninformative
            } else {
                Informativeness::Informative
            },
            source: Source::Prediction(Prediction {
                rival: text("rival"),
                forecast,
                outcome,
                read: match outcome {
                    Outcome::Open | Outcome::Void => Vec::new(),
                    Outcome::Held | Outcome::Failed | Outcome::Runs { .. } | Outcome::Contested => {
                        let mut read: Vec<(Written, Outcome)> =
                            reached.iter().filter_map(|s| Some((written(&s.event), settled(&s.event)?))).collect();
                        read.sort_by(|(a, _), (b, _)| (a.at, &a.by).cmp(&(b.at, &b.by)));
                        read.dedup();
                        read
                    }
                },
                tuning: if marked("Tuned") { Tuning::Tuned } else { Tuning::Blind },
            }),
        },
    })
}

/// The outcome that one event writes, if it writes one.
fn settled(event: &Declared) -> Option<Outcome> {
    let value = |register: &str| event.written(declaration().register(register).expect("the schema declares it"));
    let count = |register: &str| match value(register) {
        Some(Datum::Integer(n)) => u32::try_from(*n).ok(),
        _ => None,
    };
    match value("phase") {
        Some(Datum::Alternative(phase)) => match phase.as_str() {
            "held" => Some(Outcome::Held),
            "failed" => Some(Outcome::Failed),
            "counted" => Some(Outcome::Runs { held: count("runs_held")?, failed: count("runs_failed")? }),
            _ => None,
        },
        _ => None,
    }
}

/// The claims a goal names, each with what it delivers. A goal names claims of this store that deliver something.
fn goal(
    name: &str,
    term: &Term,
    claims: &BTreeMap<String, Claim>,
    delivery: &BTreeMap<String, f64>,
) -> Result<BTreeMap<String, f64>, Error> {
    let refs: Vec<Option<String>> = term.cata(|layer| match layer {
        TermF::Ref { store: None, entity } => vec![Some(entity)],
        TermF::Ref { store: Some(_), .. } => vec![None],
        other => other.children().into_iter().flatten().cloned().collect(),
    });
    let mut delivers = BTreeMap::new();
    for r in refs {
        let Some(claim) = r else {
            return fail(format!("{name}: the goal refers to another store's item; it names claims of this one"));
        };
        if !claims.contains_key(&claim) {
            return fail(format!("{name}: the goal names {claim}, which is not a claim"));
        }
        if delivery[&claim] == 0.0 {
            return fail(format!("{name}: the goal names {claim}, which delivers nothing to it"));
        }
        delivers.insert(claim.clone(), delivery[&claim]);
    }
    Ok(delivers)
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

/// A path that loops among `edges` (each name to the names it leads to), as text, if one does.
fn find_loop(edges: &BTreeMap<&str, Vec<&str>>) -> Option<String> {
    fn walk<'a>(
        edges: &BTreeMap<&'a str, Vec<&'a str>>,
        name: &'a str,
        path: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Option<String> {
        if done.contains(name) {
            return None;
        }
        if path.contains(&name) {
            return Some(format!("{} -> {name}", path.join(" -> ")));
        }
        path.push(name);
        for next in edges.get(name).into_iter().flatten() {
            if let Some(found) = walk(edges, next, path, done) {
                return Some(found);
            }
        }
        path.pop();
        done.insert(name);
        None
    }
    let mut done = BTreeSet::new();
    edges.keys().find_map(|name| walk(edges, name, &mut Vec::new(), &mut done))
}

/// Refuses goal edges that name unknown claims or that serve themselves, that give a parent weights above 1 in all, or
/// that loop, and answers the edges.
fn check_serves(serves: Vec<(String, Serve)>, claims: &BTreeMap<String, Claim>) -> Result<Vec<Serve>, Error> {
    let mut shares: BTreeMap<&str, f64> = BTreeMap::new();
    for (name, serve) in &serves {
        for claim in [&serve.child, &serve.parent] {
            if !claims.contains_key(claim) {
                return fail(format!("{name}: {claim} is not a claim"));
            }
        }
        if serve.child == serve.parent {
            return fail(format!("{name}: a claim cannot serve itself"));
        }
        *shares.entry(&serve.parent).or_default() += serve.weight;
    }
    if let Some((parent, total)) = shares.iter().find(|(_, total)| **total > 1.0 + 1e-9) {
        return fail(format!("{parent}: the weights of its serving claims sum to {total:.3}; they sum to at most 1"));
    }
    let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (_, serve) in &serves {
        edges.entry(&serve.parent).or_default().push(&serve.child);
    }
    if let Some(found) = find_loop(&edges) {
        return fail(format!("the goal edges loop: {found}"));
    }
    Ok(serves.into_iter().map(|(_, serve)| serve).collect())
}

/// Refuses proposals that test a claim that is not tested directly, lift a claim that is not one, require a proposal
/// that is not written, or loop.
fn check_proposals(proposals: &BTreeMap<String, Proposal>, claims: &BTreeMap<String, Claim>) -> Result<(), Error> {
    for (name, proposal) in proposals {
        for test in &proposal.tests {
            if !matches!(claims.get(&test.claim), Some(Claim { kind: Kind::Leaf(_), .. })) {
                return fail(format!("{name}: it tests {}, which is not a claim tested directly", test.claim));
            }
        }
        if let Some((claim, _)) = proposal.lifts.iter().find(|(claim, _)| !claims.contains_key(claim)) {
            return fail(format!("{name}: it lifts {claim}, which is not a claim"));
        }
        if let Some(missing) = proposal.requires.iter().find(|r| !proposals.contains_key(*r)) {
            return fail(format!("{name}: it requires {missing}, which is not a proposal"));
        }
    }
    let edges: BTreeMap<&str, Vec<&str>> =
        proposals.iter().map(|(n, p)| (n.as_str(), p.requires.iter().map(String::as_str).collect())).collect();
    match find_loop(&edges) {
        Some(found) => fail(format!("the requirements loop: {found}")),
        None => Ok(()),
    }
}
