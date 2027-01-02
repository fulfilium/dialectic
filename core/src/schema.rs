//! The store's schema, declared as text, and the records that the commands write as its events (docs/design.typ,
//! "Records in a store").
//!
//! A Prodrome store is opened at a schema, and no object names one, so `dialectic init` writes the schema's text beside
//! the store's objects, and its name is the SHA-256 of that text. Every event names its entity in `name`, says when its
//! writer thought it was in `at`, and who wrote it in `actor`, so no record has a field for its author. An entity is of
//! one kind, the kind of its events: a claim (`Claimed`, then `Most`), a parent claim (`Composed`), a prediction (`Predicted` or
//! `Recalled`, then `Settled`, `Counted`, `Tuned`, `Uninformative` and `Voided`), a reading (`Observed`), a paper (`Cited`), a run (`Launched`, then
//! `Ended`, `Measured` and `Filmed`), a finding (`Quoted` and `Charted`, which are views, and `Found`), a micropaper (`Explained`, which
//! is a section that only tells, and `Micropaper`, which names its sections), a lineage of groups (`Chained`), a pool of cells (`Pooled`), the goal (`Aimed`), a goal edge (`Served`) or a proposal
//! (`Proposed`, then `Closed`). An `Indirect` mark belongs to the prediction, reading or paper it names.
//!
//! A prediction's `phase` only climbs: `registered` below `held`, `failed` and `counted`, which are incomparable, so the
//! store refuses a second outcome and two outcomes written apart read as a conflict. A run's `end` only climbs too, and its
//! values are one chain, by how much each says was seen: `lost` below `well` below `failed`. So two ends written apart read
//! as the one that says more, and never as a conflict. A measurement writes no register, because nothing overwrites it: a
//! corrected one names the objects that it replaces. A view, a finding, a section and a micropaper name one another and a
//! run's measurements and films by their objects. A claim's cells and rivals, an
//! entry's concerns, a lineage's groups and a pool's members are sets that only grow. Every other register takes the last write, and two writes that do not see
//! each other are a conflict until a write that has seen both.
//!
//! The declared types have a real number for the value of a measurement alone, so a prior, a probability, a delivery and a weight are integers
//! in thousandths (0.3 is 300), a cost is an integer in thousandths of an hour, and the goal
//! is the text of a Prodrome term. A proposal's tests and lifts are lists of texts `claim:thousandths[:thousandths]`. The reading checks their ranges and parses the term
//! (`reading::tree`); a command writes only what that check accepts (`store::write`).

use std::sync::LazyLock;

use prodrome_data::event::Hash;
use prodrome_data::instant::{Instant, datetime_of};
use prodrome_data::literal::{Finite, Value};
use prodrome_data::schema::Schema;
use prodrome_declared::{Declaration, Declared, Event, Field, Form, Poset, Register, Type, Write};
use prodrome_fpl::fpl::print_term;
use prodrome_term::term::Term;

use crate::reading::Error;
use crate::record::{Concern, Correlation, End, Film, Measure, NonEmpty, Rule, Said, Scope};

/// The mark after a proposal's test, in its `bears`, of a method adopted if the line holds (`--adopt`).
pub const ADOPT: &str = ":adopt";
use crate::scale::{LABELS, Step};

/// The phases of a prediction, from its registration to its outcome.
pub const PHASES: [&str; 4] = ["counted", "failed", "held", "registered"];

/// The states of a proposal: it is open until it is done or dropped.
pub const STATES: [&str; 3] = ["done", "dropped", "open"];

/// The ends of a run, each said by somebody who saw more than the one before it: nobody saw it end, it was seen to end as it
/// should, it was found broken.
pub const ENDS: [&str; 3] = ["lost", "well", "failed"];

/// The schema as a form: its events, each with its fields in order, and its registers.
pub fn form() -> Form {
    let text = || Type::Text;
    let integer = || Type::Integer;
    let choice = |alternatives: &[&str]| Type::Enum(alternatives.iter().map(|a| (*a).to_owned()).collect());
    let concerns = || Type::List(Box::new(choice(&["asymmetric", "selective"])));
    let ratio = || choice(&LABELS);
    let phase = || choice(&PHASES);
    let state = || choice(&STATES);
    let texts = || Type::List(Box::new(Type::Text));
    let measurement = || Type::ReferenceTo("Measured".to_owned());
    let on = || vec![("claim", text()), ("cell", text()), ("group", text()), ("seeds", integer())];
    let events: Vec<(&str, Vec<(&str, Type)>)> = vec![
        ("Aimed", vec![("term", text())]),
        ("Chained", vec![("groups", Type::List(Box::new(text())))]),
        (
            "Cited",
            [on(), vec![("ratio", ratio()), ("scope", choice(&["far", "near", "same"])), ("concerns", concerns())]]
                .concat(),
        ),
        (
            "Claimed",
            vec![
                ("says", text()),
                ("prior", integer()),
                ("why", text()),
                ("cells", Type::List(Box::new(text()))),
                ("rivals", Type::List(Box::new(text()))),
                ("delivers", integer()),
            ],
        ),
        (
            "Composed",
            vec![
                ("says", text()),
                ("rule", choice(&["all", "any"])),
                ("parts", Type::List(Box::new(text()))),
                ("correlation", choice(&["correlated", "independent", "unmarked"])),
                ("delivers", integer()),
            ],
        ),
        ("Charted", vec![("labels", texts()), ("bars", Type::List(Box::new(measurement())))]),
        ("Closed", vec![("status", state()), ("reason", text())]),
        ("Ended", vec![("end", choice(&ENDS)), ("reason", text())]),
        (
            "Explained",
            vec![("heading", text()), ("words", text()), ("pictures", Type::List(Box::new(Type::Reference)))],
        ),
        (
            "Filmed",
            vec![("sha256", text()), ("bytes", integer()), ("wide", integer()), ("high", integer()), ("shows", text())],
        ),
        ("Found", vec![("finds", text()), ("claims", texts()), ("picture", Type::Reference)]),
        (
            "Micropaper",
            vec![
                ("title", text()),
                ("asks", text()),
                ("sections", Type::List(Box::new(Type::Reference))),
                ("builds_on", texts()),
            ],
        ),
        ("Indirect", vec![("reason", text())]),
        ("Counted", vec![("phase", phase()), ("held", integer()), ("failed", integer()), ("concerns", concerns())]),
        ("Launched", vec![("group", text()), ("tests", Type::List(Box::new(Type::Reference))), ("command", text())]),
        (
            "Measured",
            vec![
                ("quantity", text()),
                ("value", Type::Real),
                ("unit", text()),
                ("on", text()),
                ("replaces", Type::List(Box::new(measurement()))),
            ],
        ),
        ("Most", vec![("reason", text())]),
        ("Observed", [on(), vec![("ratio", ratio()), ("concerns", concerns())]].concat()),
        ("Pooled", vec![("members", Type::List(Box::new(text())))]),
        ("Quoted", vec![("before", text()), ("of", measurement()), ("after", text())]),
        (
            "Proposed",
            vec![
                ("intent", text()),
                ("cost", integer()),
                ("bears", texts()),
                ("lifts", texts()),
                ("requires", texts()),
                ("works", integer()),
                ("status", state()),
            ],
        ),
        (
            "Predicted",
            [
                on(),
                vec![("rival", text()), ("held_if_claim", integer()), ("held_if_rival", integer()), ("phase", phase())],
            ]
            .concat(),
        ),
        (
            "Recalled",
            [on(), vec![("rival", text()), ("ratio", ratio()), ("phase", phase()), ("concerns", concerns())]].concat(),
        ),
        ("Served", vec![("child", text()), ("parent", text()), ("weight", integer())]),
        ("Settled", vec![("phase", phase()), ("concerns", concerns())]),
        ("Tuned", vec![("reason", text())]),
        ("Uninformative", vec![("reason", text())]),
        ("Voided", vec![("reason", text())]),
    ];
    let mut registers: Vec<Register> = Vec::new();
    let mut register = |name: &str, order: Poset, inflationary: bool, field: &str| {
        let writes = events
            .iter()
            .filter(|(_, fields)| fields.iter().any(|(f, _)| *f == field))
            .map(|(event, _)| Write { event: (*event).to_owned(), field: field.to_owned() })
            .collect();
        registers.push(Register { name: name.to_owned(), order, inflationary, writes });
    };
    for field in [
        "asks",
        "bears",
        "cell",
        "child",
        "claim",
        "command",
        "correlation",
        "cost",
        "delivers",
        "group",
        "held_if_claim",
        "held_if_rival",
        "intent",
        "lifts",
        "parent",
        "parts",
        "prior",
        "ratio",
        "requires",
        "rival",
        "rule",
        "says",
        "scope",
        "seeds",
        "term",
        "tests",
        "weight",
        "why",
        "works",
    ] {
        register(field, Poset::Discrete, false, field);
    }
    for field in ["cells", "concerns", "groups", "members", "rivals"] {
        register(field, Poset::Inclusion, true, field);
    }
    let covers = ["counted", "failed", "held"].map(|settled| ("registered".to_owned(), settled.to_owned())).to_vec();
    register("phase", Poset::Machine(covers), true, "phase");
    let closings = ["done", "dropped"].map(|closed| ("open".to_owned(), closed.to_owned())).to_vec();
    register("status", Poset::Machine(closings), true, "status");
    let sees = ENDS.windows(2).map(|pair| (pair[0].to_owned(), pair[1].to_owned())).collect();
    register("end", Poset::Machine(sees), true, "end");
    register("runs_failed", Poset::Discrete, false, "failed");
    register("runs_held", Poset::Discrete, false, "held");
    let stamp = [("name", text()), ("at", Type::Instant), ("actor", text())];
    Form {
        key: "name".to_owned(),
        events: events
            .into_iter()
            .map(|(name, fields)| Event {
                name: name.to_owned(),
                fields: stamp
                    .iter()
                    .cloned()
                    .chain(fields)
                    .map(|(name, ty)| Field { name: name.to_owned(), ty })
                    .collect(),
            })
            .collect(),
        registers,
    }
}

/// The schema, admitted once.
pub fn declaration() -> &'static Declaration {
    static ADMITTED: LazyLock<Declaration> =
        LazyLock::new(|| Declaration::admit(&form().print()).expect("dialectic's schema keeps Prodrome's laws"));
    &ADMITTED
}

/// What a piece of evidence bears on: a claim, the cell it was measured in, the group of runs it reads, and the
/// independent units (seeds) it rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct On {
    /// The claim.
    pub claim: String,
    /// The cell of the claim's scope.
    pub cell: String,
    /// The group of runs it reads; evidence from one group counts once in each direction.
    pub group: String,
    /// The independent units it rests on.
    pub seeds: u32,
}

/// The outcome of a line read as a whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The line held.
    Held,
    /// The line failed.
    Failed,
}

impl Verdict {
    fn phase(self) -> &'static str {
        match self {
            Verdict::Held => "held",
            Verdict::Failed => "failed",
        }
    }
}

/// How a proposal ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closing {
    /// The action was carried out.
    Done,
    /// The action will not be carried out.
    Dropped,
}

/// One record, as a command writes it. Probabilities, priors and deliveries are in thousandths.
#[derive(Clone, Debug)]
pub enum Record {
    /// A claim tested directly (`Claimed`). Writing it again revises it; its cells and rivals only grow.
    Claim {
        /// What it says.
        says: String,
        /// The prior, in thousandths.
        prior: i64,
        /// Why the prior is what it is.
        why: String,
        /// The cells of its scope.
        cells: Vec<String>,
        /// The rival explanations its tests are tested against.
        rivals: Vec<String>,
        /// What the goal gets if it holds, in thousandths; 0 for a claim the goal does not name.
        delivers: i64,
    },
    /// A claim composed of others (`Composed`).
    Parent {
        /// What it says.
        says: String,
        /// How its parts compose.
        rule: Rule,
        /// Its parts.
        parts: Vec<String>,
        /// What is known of how the parts are correlated.
        correlation: Correlation,
        /// What the goal gets if it holds, in thousandths.
        delivers: i64,
    },
    /// A prediction registered before its run, with its two probabilities in thousandths (`Predicted`).
    Prediction {
        /// What it bears on.
        on: On,
        /// The rival it is tested against, one of the claim's rivals.
        rival: String,
        /// P(held | claim).
        held_if_claim: i64,
        /// P(held | rival).
        held_if_rival: i64,
    },
    /// A prediction registered before probabilities were asked for, recorded with its outcome and the coarse ratio
    /// that outcome carries (`Recalled`).
    Recall {
        /// What it bears on.
        on: On,
        /// The rival it was tested against.
        rival: String,
        /// The coarse ratio of its outcome.
        ratio: Step,
        /// Its outcome.
        verdict: Verdict,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// The outcome of a registered prediction, read as a whole (`Settled`).
    Outcome {
        /// The outcome.
        verdict: Verdict,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// The outcome of a registered prediction, read on each of several runs (`Counted`).
    Count {
        /// The runs on which it held.
        held: u32,
        /// The runs on which it failed.
        failed: u32,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// A result read without a registered line, with a coarse ratio (`Observed`).
    Reading {
        /// What it bears on.
        on: On,
        /// Its ratio.
        ratio: Step,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// A paper: its ratio in its own scope, and how far that scope is (`Cited`).
    Paper {
        /// What it bears on.
        on: On,
        /// Its ratio in its own scope.
        ratio: Step,
        /// How far its scope is from the claim's.
        scope: Scope,
        /// What GRADE would mark against it.
        concerns: Vec<Concern>,
    },
    /// Groups of runs that are one lineage: made one after another on one question, each informed by the last
    /// (`Chained`). Writing it again under the same name adds groups.
    Lineage {
        /// The groups. A group named by two lineages joins them (`reading::tree`).
        groups: Vec<String>,
    },
    /// Cells that are one pool: samples of one system under one learner configuration, so that evidence on them is
    /// one sample (`Pooled`). Writing it again under the same name adds cells.
    Pool {
        /// The cells. A cell named by two pools joins them (`reading::tree`).
        cells: Vec<String>,
    },
    /// A mark on a prediction: it was registered after its method was tuned on the cell it tests (`Tuned`).
    Tuning {
        /// What the forecaster had seen in the cell, and what it changed in response.
        reason: String,
    },
    /// A mark on a prediction, a reading or a paper: its cell stands in for the claim's and is not the thing the claim
    /// is about (`Indirect`).
    Indirectness {
        /// What the cell is, and why it only stands in for the claim's.
        reason: String,
    },
    /// A mark on a prediction: its rival would have met its line too, so it does not tell the claim from the rival
    /// (`Uninformative`).
    Uninformativeness {
        /// Why the rival would have met the line.
        reason: String,
    },
    /// A mark on a claim tested directly: it says that it holds in more than half of its scope, so each pool is one draw
    /// from the scope (`Most`).
    Most {
        /// The words of the claim that say so, or why it is read so.
        reason: String,
    },
    /// A withdrawal of a prediction whose test will never be read: its runs were invalidated, or were never made
    /// (`Voided`). It is written only while the prediction has no outcome, and no outcome follows it.
    Void {
        /// Why the test cannot be read.
        reason: String,
    },
    /// A launch of runs (`Launched`).
    Run {
        /// The group its runs belong to.
        group: String,
        /// The registrations of the predictions it tests: their objects' names, so that its record could not have
        /// been written before them.
        tests: Vec<Hash>,
        /// The command it ran.
        command: String,
    },
    /// The end of a run (`Ended`). A run without one is going.
    End(End),
    /// A number measured on what a run made (`Measured`).
    Measurement {
        /// What was measured.
        of: Measure,
        /// The measurements of the same run that it corrects, by their objects' names. Each stays in the store.
        replaces: Vec<Hash>,
    },
    /// A film that a run made (`Filmed`).
    Film(Film),
    /// A view of one number in a sentence (`Quoted`).
    Quote {
        /// The words before the number.
        before: String,
        /// The measurement's object.
        of: Hash,
        /// The words after it.
        after: String,
    },
    /// A view of one bar for each measurement (`Charted`).
    Chart {
        /// Each bar's label and the object of its measurement.
        bars: NonEmpty<(Said, Hash)>,
    },
    /// One thing that we learned (`Found`).
    Finding {
        /// The statement, in a sentence or two.
        says: Said,
        /// The claims it rests on, by name.
        claims: NonEmpty<String>,
        /// The object of the picture that shows it: a view, or a film.
        picture: Hash,
    },
    /// A section of a micropaper that only tells (`Explained`).
    Telling {
        /// Its heading.
        heading: Said,
        /// Its paragraph.
        words: Said,
        /// The objects of its views and films.
        pictures: Vec<Hash>,
    },
    /// A micropaper (`Micropaper`). A later version under the same name takes its place.
    Micropaper {
        /// What it is called.
        title: Said,
        /// The question it answers.
        asks: Said,
        /// The objects of its findings and telling sections, in order.
        sections: NonEmpty<Hash>,
        /// The work of others that it builds on.
        builds_on: Vec<Said>,
    },
    /// The goal: a Prodrome term over the claims (`Aimed`).
    Goal {
        /// The term.
        term: Term,
    },
    /// A goal edge: `child` serves `parent` with a weight (`Served`). Its entity is named by the pair. Writing it again
    /// revises its weight.
    Serve {
        /// The claim that serves.
        child: String,
        /// The claim served.
        parent: String,
        /// The share of the parent's usefulness that the child carries, in thousandths, in (0, 1000].
        weight: i64,
    },
    /// An action not yet taken (`Proposed`). Writing it again revises it.
    Proposal {
        /// What the action is.
        intent: String,
        /// Its cost, in thousandths of an hour of the scarce resource.
        cost: i64,
        /// The tests it would run: a claim, and the probabilities, in thousandths, that the line holds if the claim does
        /// and if its rival does.
        tests: Vec<(String, i64, i64)>,
        /// The tests of methods it would adopt if their lines hold, written as `tests` are.
        adopts: Vec<(String, i64, i64)>,
        /// What it would add to a claim's delivery if it succeeds, in thousandths.
        lifts: Vec<(String, i64)>,
        /// The proposals that must be done before it can start.
        requires: Vec<String>,
        /// The probability, in thousandths, that it succeeds.
        works: i64,
    },
    /// The end of a proposal (`Closed`).
    Close {
        /// How it ended.
        closing: Closing,
        /// Why, for a dropped proposal; empty for a done one.
        reason: String,
    },
}

fn names(objects: &[Hash]) -> Value {
    Value::Tuple(objects.iter().map(|h| Value::str(h.to_hex())).collect())
}

fn texts(items: &[String]) -> Value {
    Value::Tuple(items.iter().map(Value::str).collect())
}

fn concerns(items: &[Concern]) -> Value {
    Value::Tuple(
        items
            .iter()
            .map(|c| match c {
                Concern::Asymmetric => Value::str("asymmetric"),
                Concern::Selective => Value::str("selective"),
            })
            .collect(),
    )
}

fn on(on: &On) -> Vec<(&'static str, Value)> {
    vec![
        ("claim", Value::str(&on.claim)),
        ("cell", Value::str(&on.cell)),
        ("group", Value::str(&on.group)),
        ("seeds", Value::int(on.seeds.into())),
    ]
}

/// The event that writes `record` to the entity `name`, dated `at` and written by `actor`.
///
/// # Errors
///
/// An actor name that is not `^[a-z][a-z0-9_-]*$`, or an instant outside the years 1 to 9999.
pub fn event(name: &str, at: Instant, actor: &str, record: &Record) -> Result<Declared, Error> {
    let (constructor, fields): (&str, Vec<(&str, Value)>) = match record {
        Record::Claim { says, prior, why, cells, rivals, delivers } => (
            "Claimed",
            vec![
                ("says", Value::str(says)),
                ("prior", Value::int(*prior)),
                ("why", Value::str(why)),
                ("cells", texts(cells)),
                ("rivals", texts(rivals)),
                ("delivers", Value::int(*delivers)),
            ],
        ),
        Record::Parent { says, rule, parts, correlation, delivers } => (
            "Composed",
            vec![
                ("says", Value::str(says)),
                (
                    "rule",
                    Value::str(match rule {
                        Rule::All => "all",
                        Rule::Any => "any",
                    }),
                ),
                ("parts", texts(parts)),
                (
                    "correlation",
                    Value::str(match correlation {
                        Correlation::Unmarked => "unmarked",
                        Correlation::Independent => "independent",
                        Correlation::Correlated => "correlated",
                    }),
                ),
                ("delivers", Value::int(*delivers)),
            ],
        ),
        Record::Prediction { on: o, rival, held_if_claim, held_if_rival } => (
            "Predicted",
            [
                on(o),
                vec![
                    ("rival", Value::str(rival)),
                    ("held_if_claim", Value::int(*held_if_claim)),
                    ("held_if_rival", Value::int(*held_if_rival)),
                    ("phase", Value::str("registered")),
                ],
            ]
            .concat(),
        ),
        Record::Recall { on: o, rival, ratio, verdict, concerns: c } => (
            "Recalled",
            [
                on(o),
                vec![
                    ("rival", Value::str(rival)),
                    ("ratio", Value::str(ratio.label())),
                    ("phase", Value::str(verdict.phase())),
                    ("concerns", concerns(c)),
                ],
            ]
            .concat(),
        ),
        Record::Outcome { verdict, concerns: c } => {
            ("Settled", vec![("phase", Value::str(verdict.phase())), ("concerns", concerns(c))])
        }
        Record::Count { held, failed, concerns: c } => (
            "Counted",
            vec![
                ("phase", Value::str("counted")),
                ("held", Value::int((*held).into())),
                ("failed", Value::int((*failed).into())),
                ("concerns", concerns(c)),
            ],
        ),
        Record::Reading { on: o, ratio, concerns: c } => {
            ("Observed", [on(o), vec![("ratio", Value::str(ratio.label())), ("concerns", concerns(c))]].concat())
        }
        Record::Paper { on: o, ratio, scope, concerns: c } => (
            "Cited",
            [
                on(o),
                vec![
                    ("ratio", Value::str(ratio.label())),
                    (
                        "scope",
                        Value::str(match scope {
                            Scope::Same => "same",
                            Scope::Near => "near",
                            Scope::Far => "far",
                        }),
                    ),
                    ("concerns", concerns(c)),
                ],
            ]
            .concat(),
        ),
        Record::Run { group, tests, command } => {
            ("Launched", vec![("group", Value::str(group)), ("tests", names(tests)), ("command", Value::str(command))])
        }
        Record::End(end) => {
            let (word, reason) = match end {
                End::Well => ("well", ""),
                End::Failed(why) => ("failed", why.as_str()),
                End::Lost(why) => ("lost", why.as_str()),
            };
            ("Ended", vec![("end", Value::str(word)), ("reason", Value::str(reason))])
        }
        Record::Measurement { of: Measure { quantity, value, unit, on }, replaces } => (
            "Measured",
            vec![
                ("quantity", Value::str(quantity.as_str())),
                ("value", Value::Float(Finite::new(value.get()).expect("a real is finite"))),
                ("unit", Value::str(unit.as_str())),
                ("on", Value::str(on.as_str())),
                ("replaces", names(replaces)),
            ],
        ),
        Record::Film(Film { sha256, bytes, wide, high, shows }) => (
            "Filmed",
            vec![
                ("sha256", Value::str(sha256.to_hex())),
                ("bytes", Value::int(i64::try_from(bytes.get()).map_err(|e| Error(e.to_string()))?)),
                ("wide", Value::int(wide.get().into())),
                ("high", Value::int(high.get().into())),
                ("shows", Value::str(shows.as_str())),
            ],
        ),
        Record::Quote { before, of, after } => (
            "Quoted",
            vec![("before", Value::str(before)), ("of", Value::str(of.to_hex())), ("after", Value::str(after))],
        ),
        Record::Chart { bars } => {
            let labels = Value::Tuple(bars.iter().map(|(label, _)| Value::str(label.as_str())).collect());
            let measured: Vec<Hash> = bars.iter().map(|(_, of)| *of).collect();
            ("Charted", vec![("labels", labels), ("bars", names(&measured))])
        }
        Record::Finding { says, claims, picture } => (
            "Found",
            vec![
                ("finds", Value::str(says.as_str())),
                ("claims", Value::Tuple(claims.iter().map(Value::str).collect())),
                ("picture", Value::str(picture.to_hex())),
            ],
        ),
        Record::Telling { heading, words, pictures } => (
            "Explained",
            vec![
                ("heading", Value::str(heading.as_str())),
                ("words", Value::str(words.as_str())),
                ("pictures", names(pictures)),
            ],
        ),
        Record::Micropaper { title, asks, sections, builds_on } => (
            "Micropaper",
            vec![
                ("title", Value::str(title.as_str())),
                ("asks", Value::str(asks.as_str())),
                ("sections", names(&sections.iter().copied().collect::<Vec<_>>())),
                ("builds_on", Value::Tuple(builds_on.iter().map(|on| Value::str(on.as_str())).collect())),
            ],
        ),
        Record::Lineage { groups } => ("Chained", vec![("groups", texts(groups))]),
        Record::Pool { cells } => ("Pooled", vec![("members", texts(cells))]),
        Record::Tuning { reason } => ("Tuned", vec![("reason", Value::str(reason))]),
        Record::Indirectness { reason } => ("Indirect", vec![("reason", Value::str(reason))]),
        Record::Uninformativeness { reason } => ("Uninformative", vec![("reason", Value::str(reason))]),
        Record::Most { reason } => ("Most", vec![("reason", Value::str(reason))]),
        Record::Void { reason } => ("Voided", vec![("reason", Value::str(reason))]),
        Record::Goal { term } => ("Aimed", vec![("term", Value::str(print_term(term)))]),
        Record::Serve { child, parent, weight } => (
            "Served",
            vec![("child", Value::str(child)), ("parent", Value::str(parent)), ("weight", Value::int(*weight))],
        ),
        Record::Proposal { intent, cost, tests, adopts, requires, lifts, works } => {
            let bears: Vec<String> = tests
                .iter()
                .map(|(c, a, b)| format!("{c}:{a}:{b}"))
                .chain(adopts.iter().map(|(c, a, b)| format!("{c}:{a}:{b}{ADOPT}")))
                .collect();
            let lifts: Vec<String> = lifts.iter().map(|(c, d)| format!("{c}:{d}")).collect();
            (
                "Proposed",
                vec![
                    ("intent", Value::str(intent)),
                    ("cost", Value::int(*cost)),
                    ("bears", texts(&bears)),
                    ("lifts", texts(&lifts)),
                    ("requires", texts(requires)),
                    ("works", Value::int(*works)),
                    ("status", Value::str("open")),
                ],
            )
        }
        Record::Close { closing, reason } => (
            "Closed",
            vec![
                (
                    "status",
                    Value::str(match closing {
                        Closing::Done => "done",
                        Closing::Dropped => "dropped",
                    }),
                ),
                ("reason", Value::str(reason)),
            ],
        ),
    };
    let at = datetime_of(at).map_err(|e| Error(e.to_string()))?;
    let stamp = [("name", Value::str(name)), ("at", Value::Datetime(at)), ("actor", Value::str(actor))];
    let value = Value::call(
        constructor,
        stamp.into_iter().chain(fields).map(|(field, value)| (field.to_owned(), value)).collect(),
    );
    Declared::from_value(declaration(), value).map_err(|e| Error(e.to_string()))
}
